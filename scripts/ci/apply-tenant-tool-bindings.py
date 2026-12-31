#!/usr/bin/env python3
"""conveyor#3178 — apply `seed/tenant-tool-bindings.json` to the conveyor tenant.

Idempotent: for each declared toolkit binding and each named capability agent the script ensures
an enabled agent-targeted `tool_binding` pinned to the latest published toolkit version, with the
declared effect ceiling and credential alias, and ensures the agent declares `tools.call`. An alias
of null means the binding names no credential, which only `github` and `coding` may do. An existing binding at the latest version is kept;
one whose credential alias differs is updated, or cleared, through `tool_bindings.update`; a stale
version or wrong ceiling is retired and recreated. Every entry is checked before the first write, so
a mistake in the declaration changes nothing.

The deployed action surface is the only transport — the operator path recorded for this estate:

    kubectl -n conveyor exec -i deploy/conveyor -c conveyor -- \
      conveyor admin action invoke --tenant <slug> --name <action> \
      --input /dev/stdin --actor-id <member-uuid>

Usage:
    TENANT=nonagentic ACTOR_ID=<member-uuid> python3 -I scripts/ci/apply-tenant-tool-bindings.py
    python3 -I scripts/ci/apply-tenant-tool-bindings.py --self-test

Environment:
    CONVEYOR_KUBECTL   override the kubectl command (e.g. an ssh wrapper)
    EVIDENCE_OUT       optional path for the JSON receipt of the applied bindings
"""

from __future__ import annotations

import contextlib
import copy
import io
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DECLARATION = ROOT / "seed" / "tenant-tool-bindings.json"

# The projection's own order (`SideEffect::rank`): a tool above the binding's ceiling is skipped.
EFFECT_RANK = {"read": 0, "write": 1, "spend": 2, "destructive": 3}

# The toolkits whose binding may name no credential. The coding service serves both and reads no
# credential of ours on its in-cluster address. If CONVEYOR_EXTERNAL_CODING_URL ever points at a
# gateway, that gateway needs a token, and these bindings have to name one again.
NO_CREDENTIAL_TOOLKITS = frozenset({"github", "coding"})


def fail(message: str) -> None:
    print(f"FAILED: {message}", file=sys.stderr)
    raise SystemExit(1)


def invoke(action: str, payload: dict, tenant: str, actor: str) -> dict:
    kubectl = os.environ.get("CONVEYOR_KUBECTL", "kubectl").split()
    proc = subprocess.run(
        kubectl
        + [
            "-n",
            "conveyor",
            "exec",
            "-i",
            "deploy/conveyor",
            "-c",
            "conveyor",
            "--",
            "conveyor",
            "admin",
            "action",
            "invoke",
            "--tenant",
            tenant,
            "--name",
            action,
            "--input",
            "/dev/stdin",
            "--actor-id",
            actor,
        ],
        input=json.dumps(payload),
        text=True,
        capture_output=True,
    )
    if proc.returncode != 0:
        fail(f"{action} exited {proc.returncode}: {proc.stderr.strip()}")
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError:
        fail(f"{action} did not print JSON: {proc.stdout.strip()[:400]}")
    return {}


def rows(body) -> list[dict]:
    out = body.get("output", body) if isinstance(body, dict) else body
    if isinstance(out, list):
        return out
    if isinstance(out, dict):
        for key in ("items", "rows"):
            if isinstance(out.get(key), list):
                return out[key]
    return []


def field(body: dict, name: str):
    out = body.get("output", body)
    return out.get(name) if isinstance(out, dict) else None


def _list_all_tools(invoke_fn) -> list[dict]:
    collected: list[dict] = []
    cursor = None
    while True:
        page_in: dict = {"limit": 200}
        if cursor is not None:
            page_in["cursor"] = cursor
        body = invoke_fn("tools.list", {"page": page_in})
        collected.extend(rows(body))
        out = body.get("output", body) if isinstance(body, dict) else body
        cursor = out.get("next_cursor") if isinstance(out, dict) else None
        if not cursor:
            break
    return collected


def _toolkit_tools_by_version(tool_rows: list[dict]) -> dict[tuple[str, int], dict[str, str]]:
    by_version: dict[tuple[str, int], dict[str, str]] = {}
    for row in tool_rows:
        toolkit = row.get("toolkit")
        version = row.get("toolkit_version")
        tool = row.get("tool")
        if toolkit is None or version is None or tool is None:
            continue
        by_version.setdefault((toolkit, int(version)), {})[tool] = row.get("effect")
    return by_version


def _latest_toolkit_versions(
    by_version: dict[tuple[str, int], dict[str, str]],
) -> dict[str, int]:
    latest: dict[str, int] = {}
    for toolkit, version in by_version:
        if toolkit not in latest or version > latest[toolkit]:
            latest[toolkit] = version
    return latest


def _ensure_tools_call(invoke_fn, agent: dict, key: str) -> list[str]:
    agent_id = agent["id"]
    read = invoke_fn("capability_agents.get", {"agent_id": agent_id})
    out = read.get("output", read)
    allowed = list(out.get("allowed_actions") or [])
    if "tools.call" not in allowed:
        allowed.append("tools.call")
        invoke_fn(
            "capability_agents.update",
            {
                "agent_id": agent_id,
                "_version": out.get("version"),
                "allowed_actions": allowed,
            },
        )
        read = invoke_fn("capability_agents.get", {"agent_id": agent_id})
        out = read.get("output", read)
        allowed = list(out.get("allowed_actions") or [])
    if "tools.call" not in allowed:
        fail(f"{key}: tools.call did not round-trip on allowed_actions")
    return allowed


def _enabled_binding_for(invoke_fn, agent_id: str, toolkit: str) -> dict | None:
    matching = [
        row
        for row in rows(
            invoke_fn("tool_bindings.list", {"capability_agent_id": agent_id, "enabled": True})
        )
        if row.get("toolkit_key") == toolkit
    ]
    if len(matching) > 1:
        fail(
            f"agent {agent_id}: {len(matching)} enabled {toolkit} bindings; "
            "the unique key allows exactly one"
        )
    if matching and matching[0].get("version") is None:
        fail(f"agent {agent_id}: the {toolkit} binding carries no version; cannot change it")
    return matching[0] if matching else None


def _create_binding(
    invoke_fn,
    key: str,
    agent_id: str,
    toolkit: str,
    ceiling: str,
    alias: str | None,
    latest_version: int,
) -> dict:
    payload = {
        "capability_agent_id": agent_id,
        "toolkit_key": toolkit,
        "toolkit_version": latest_version,
        "effect_ceiling": ceiling,
    }
    if alias is not None:
        payload["credential_alias"] = alias
    created = invoke_fn("tool_bindings.create", payload)
    binding = created.get("output", created)
    if not binding.get("id"):
        fail(f"{key}: tool_bindings.create returned no id: {created}")
    if binding.get("toolkit_version") != latest_version:
        fail(
            f"{key}: tool_bindings.create pinned {toolkit} to version "
            f"{binding.get('toolkit_version')!r}, expected the latest published "
            f"version {latest_version!r}"
        )
    return binding


def plan_bindings(invoke_fn, declaration: dict, agents: dict[str, dict]) -> list[dict]:
    """Check every entry of the declaration against the tenant. Reads only.

    A mistake in a later entry has to stop the script before the first entry is written.
    """
    by_version = _toolkit_tools_by_version(_list_all_tools(invoke_fn))
    latest = _latest_toolkit_versions(by_version)
    planned: list[dict] = []
    seen: set[tuple[str, str]] = set()
    for entry in declaration.get("bindings", []):
        toolkit = entry["toolkit_key"]
        ceiling = entry.get("effect_ceiling", "read")
        alias = entry.get("credential_alias")
        if ceiling not in EFFECT_RANK:
            fail(f"{toolkit}: unknown effect ceiling {ceiling!r}")
        if alias is None and "credential_alias" in entry:
            if toolkit not in NO_CREDENTIAL_TOOLKITS:
                fail(f"{toolkit}: a seeded tenant binding must name its sealed credential alias")
        elif not isinstance(alias, str) or not alias.strip():
            # A missing member or an empty name is a mistake, not a decision for no credential.
            fail(f"{toolkit}: credential_alias must be a sealed secret's name, or null for none")
        latest_version = latest.get(toolkit)
        if latest_version is None:
            fail(f"{toolkit}: the published catalogue has no tools")
        effects = by_version.get((toolkit, latest_version), {})
        resolved = sorted(
            tool
            for tool, effect in effects.items()
            if EFFECT_RANK.get(effect, 99) <= EFFECT_RANK[ceiling]
        )
        expected = sorted(entry.get("expected_tools") or [])
        if not expected:
            fail(f"{toolkit}: the declaration names no expected_tools")
        if resolved != expected:
            fail(
                f"{toolkit}: the {ceiling} ceiling at version {latest_version} resolves "
                f"{resolved}, the declaration expects {expected}"
            )
        agent_keys = entry.get("agent_keys") or []
        if not agent_keys:
            fail(f"{toolkit}: the declaration names no agent_keys")
        for key in agent_keys:
            agent = agents.get(key)
            if agent is None:
                fail(f"{key}: the declaration names an agent this tenant does not have")
            if (toolkit, key) in seen:
                fail(f"{key}: the declaration names the {toolkit} toolkit twice")
            seen.add((toolkit, key))
            # Refuses a tenant state that the write pass could not reconcile.
            _enabled_binding_for(invoke_fn, agent["id"], toolkit)
        planned.append(
            {
                "toolkit": toolkit,
                "ceiling": ceiling,
                "alias": alias,
                "latest_version": latest_version,
                "resolved": resolved,
                "agent_keys": agent_keys,
            }
        )
    return planned


def apply_bindings(invoke_fn, declaration: dict, agents: dict[str, dict]) -> list[dict]:
    """Reconcile every declared toolkit binding for its listed agents.

    Nothing is written until the whole declaration has been checked. The writes are separate calls,
    so one that the server refuses still leaves the earlier ones; running again finishes the rest.
    """
    recorded: list[dict] = []
    for entry in plan_bindings(invoke_fn, declaration, agents):
        toolkit, ceiling, alias = entry["toolkit"], entry["ceiling"], entry["alias"]
        latest_version, resolved = entry["latest_version"], entry["resolved"]
        for key in entry["agent_keys"]:
            agent = agents[key]
            agent_id = agent["id"]
            allowed = _ensure_tools_call(invoke_fn, agent, key)
            binding = _enabled_binding_for(invoke_fn, agent_id, toolkit)
            outcome = "created"
            if binding is None:
                binding = _create_binding(
                    invoke_fn, key, agent_id, toolkit, ceiling, alias, latest_version
                )
            elif (
                binding.get("effect_ceiling") == ceiling
                and binding.get("toolkit_version") == latest_version
            ):
                current_alias = binding.get("credential_alias") or None
                if current_alias != alias:
                    # The action keeps the stored alias when the member is null or absent, so
                    # clearing one has its own flag.
                    change = (
                        {"clear_credential_alias": True}
                        if alias is None
                        else {"credential_alias": alias}
                    )
                    invoke_fn(
                        "tool_bindings.update",
                        {"id": binding["id"], "_version": binding["version"], **change},
                    )
                    binding = _enabled_binding_for(invoke_fn, agent_id, toolkit)
                    outcome = "alias_cleared" if alias is None else "alias_updated"
                else:
                    outcome = "unchanged"
            else:
                invoke_fn(
                    "tool_bindings.retire", {"id": binding["id"], "_version": binding["version"]}
                )
                binding = _create_binding(
                    invoke_fn, key, agent_id, toolkit, ceiling, alias, latest_version
                )
                outcome = "replaced"
            if binding is None:
                fail(f"{key}: the {toolkit} binding disappeared after reconcile")
            if not binding.get("enabled") or binding.get("effect_ceiling") != ceiling:
                fail(f"{key}: the {toolkit} binding is not enabled at {ceiling}: {binding}")
            if binding.get("toolkit_version") != latest_version:
                fail(
                    f"{key}: the {toolkit} binding pinned "
                    f"{binding.get('toolkit_version')!r}, expected {latest_version!r}"
                )
            if (binding.get("credential_alias") or None) != alias:
                fail(
                    f"{key}: the {toolkit} binding alias is "
                    f"{binding.get('credential_alias')!r}, expected {alias!r}"
                )
            recorded.append(
                {
                    "agent_key": key,
                    "agent_id": agent_id,
                    "toolkit_key": toolkit,
                    "toolkit_version": binding.get("toolkit_version"),
                    "effect_ceiling": binding.get("effect_ceiling"),
                    "credential_alias": binding.get("credential_alias"),
                    "enabled": binding.get("enabled"),
                    "binding_id": binding.get("id"),
                    "outcome": outcome,
                    "allowed_actions": allowed,
                    "resolved_tools": resolved,
                }
            )
    return recorded


# ── self-test ──────────────────────────────────────────────────────────────────────────────


# The actions of this script that change nothing.
READS = frozenset({"tools.list", "capability_agents.get", "tool_bindings.list"})


class FakeConveyor:
    def __init__(self, tools, agents, bindings):
        self.tools = tools
        self.agents = {row["id"]: copy.deepcopy(row) for row in agents.values()}
        self.bindings = copy.deepcopy(bindings)
        self.calls: list[tuple[str, dict]] = []
        self.next_id = 1

    def __call__(self, action: str, payload: dict) -> dict:
        self.calls.append((action, copy.deepcopy(payload)))
        if action == "tools.list":
            page = payload.get("page") or {}
            cursor = page.get("cursor")
            limit = page.get("limit", 50)
            offset = int(cursor) if cursor is not None else 0
            chunk = self.tools[offset : offset + limit]
            next_offset = offset + len(chunk)
            next_cursor = str(next_offset) if next_offset < len(self.tools) else None
            return {"output": {"items": chunk, "next_cursor": next_cursor}}
        if action == "capability_agents.get":
            return {"output": copy.deepcopy(self.agents[payload["agent_id"]])}
        if action == "capability_agents.update":
            agent = self.agents[payload["agent_id"]]
            if payload.get("_version") != agent["version"]:
                raise AssertionError("stale _version on capability_agents.update")
            if "allowed_actions" in payload:
                agent["allowed_actions"] = list(payload["allowed_actions"])
            agent["version"] += 1
            return {"output": copy.deepcopy(agent)}
        if action == "tool_bindings.list":
            items = [
                row
                for row in self.bindings
                if row.get("capability_agent_id") == payload.get("capability_agent_id")
                and (payload.get("enabled") is None or row.get("enabled") is payload.get("enabled"))
            ]
            return {"output": {"items": copy.deepcopy(items)}}
        if action == "tool_bindings.create":
            toolkit = payload["toolkit_key"]
            versions = [row["toolkit_version"] for row in self.tools if row["toolkit"] == toolkit]
            version = payload.get("toolkit_version", max(versions))
            binding = {
                "id": f"binding-{self.next_id}",
                "capability_agent_id": payload["capability_agent_id"],
                "toolkit_key": toolkit,
                "toolkit_version": version,
                "effect_ceiling": payload.get("effect_ceiling", "read"),
                "credential_alias": payload.get("credential_alias"),
                "enabled": True,
                "version": 1,
            }
            self.next_id += 1
            self.bindings.append(binding)
            return {"output": copy.deepcopy(binding)}
        if action == "tool_bindings.update":
            binding = next(row for row in self.bindings if row["id"] == payload["id"])
            if payload.get("_version") != binding["version"]:
                raise AssertionError("stale _version on tool_bindings.update")
            # The action's own rule: null or absent keeps the alias, the flag clears it.
            if payload.get("clear_credential_alias"):
                binding["credential_alias"] = None
            elif payload.get("credential_alias") is not None:
                binding["credential_alias"] = payload["credential_alias"] or None
            if "effect_ceiling" in payload:
                binding["effect_ceiling"] = payload["effect_ceiling"]
            if "enabled" in payload:
                binding["enabled"] = payload["enabled"]
            binding["version"] += 1
            return {"output": copy.deepcopy(binding)}
        if action == "tool_bindings.retire":
            binding = next(row for row in self.bindings if row["id"] == payload["id"])
            if payload.get("_version") != binding["version"]:
                raise AssertionError("stale _version on tool_bindings.retire")
            binding["enabled"] = False
            binding["version"] += 1
            return {"output": copy.deepcopy(binding)}
        raise AssertionError(f"unexpected action {action}")

    def actions(self) -> list[str]:
        return [action for action, _ in self.calls]


def tools_for(toolkit: str, version: int, tools: dict[str, str]) -> list[dict]:
    return [
        {"toolkit": toolkit, "toolkit_version": version, "tool": tool, "effect": effect}
        for tool, effect in sorted(tools.items())
    ]


def self_test() -> int:
    failures = 0

    def check(name: str, condition: bool, detail: str = "") -> None:
        nonlocal failures
        if condition:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}{': ' + detail if detail else ''}")

    tools = tools_for("coding", 1, {"jobs_get": "read", "jobs_create": "write"}) + tools_for(
        "github", 1, {"issues_get": "read", "issues_create": "write"}
    ) + tools_for("coding", 2, {"jobs_get": "read", "jobs_create": "write"})
    declaration = {
        "version": 1,
        "tenant": "nonagentic",
        "bindings": [
            {
                "toolkit_key": "github",
                "effect_ceiling": "write",
                "credential_alias": "github.token",
                "agent_keys": ["backend_engineer", "qa_engineer"],
                "expected_tools": ["issues_create", "issues_get"],
            },
            {
                "toolkit_key": "coding",
                "effect_ceiling": "write",
                "credential_alias": "licence.token",
                "agent_keys": ["backend_engineer"],
                "expected_tools": ["jobs_create", "jobs_get"],
            },
        ],
    }
    agents = {
        "backend_engineer": {"id": "agent-be", "key": "backend_engineer", "allowed_actions": [], "version": 1},
        "qa_engineer": {"id": "agent-qa", "key": "qa_engineer", "allowed_actions": ["tools.call"], "version": 1},
    }
    stale = {
        "id": "binding-old",
        "capability_agent_id": "agent-be",
        "toolkit_key": "coding",
        "toolkit_version": 1,
        "effect_ceiling": "write",
        "credential_alias": None,
        "enabled": True,
        "version": 4,
    }
    same_version_no_alias = {
        "id": "binding-same",
        "capability_agent_id": "agent-qa",
        "toolkit_key": "github",
        "toolkit_version": 1,
        "effect_ceiling": "write",
        "credential_alias": None,
        "enabled": True,
        "version": 2,
    }
    fake = FakeConveyor(tools, agents, [stale, same_version_no_alias])
    recorded = apply_bindings(fake, declaration, agents)
    check("a fresh binding is created with its sealed credential alias", any(
        action == "tool_bindings.create"
        and payload.get("credential_alias") == "github.token"
        and payload.get("agent_id", payload.get("capability_agent_id")) == "agent-be"
        for action, payload in fake.calls
    ), str(fake.calls))
    check("a stale binding is retired and recreated at the latest version", any(
        action == "tool_bindings.retire" and payload["id"] == "binding-old"
        for action, payload in fake.calls
    ) and any(
        action == "tool_bindings.create"
        and payload.get("capability_agent_id") == "agent-be"
        and payload.get("toolkit_key") == "coding"
        and payload.get("toolkit_version") == 2
        and payload.get("credential_alias") == "licence.token"
        for action, payload in fake.calls
    ), str(fake.calls))
    check("an existing latest binding gains its alias through update", any(
        action == "tool_bindings.update"
        and payload["id"] == "binding-same"
        and payload.get("credential_alias") == "github.token"
        for action, payload in fake.calls
    ), str(fake.calls))
    check("an agent without tools.call is granted it", any(
        action == "capability_agents.update"
        and payload["agent_id"] == "agent-be"
        and "tools.call" in payload.get("allowed_actions", [])
        for action, payload in fake.calls
    ), str(fake.calls))
    check("every recorded binding is enabled, pinned to latest and aliased", all(
        row["enabled"] and row["toolkit_version"] in (1, 2) and row["credential_alias"] in ("github.token", "licence.token")
        for row in recorded
    ) and len(recorded) == 3, str(recorded))
    check("the expected tool set resolves under the ceiling",
          any(row["resolved_tools"] == ["issues_create", "issues_get"] for row in recorded)
          and any(row["resolved_tools"] == ["jobs_create", "jobs_get"] for row in recorded))

    # Second run: no create/update/retire; every row is unchanged.
    fake.calls.clear()
    second = apply_bindings(fake, declaration, agents)
    check("a second run is idempotent", all(
        row["outcome"] == "unchanged" for row in second
    ) and not any(action in ("tool_bindings.create", "tool_bindings.update", "tool_bindings.retire") for action in fake.actions()),
          str(fake.calls))

    # A declaration that names no credential clears the stored alias on the same rows.
    unaliased = copy.deepcopy(declaration)
    for entry in unaliased["bindings"]:
        entry["credential_alias"] = None
    before = {row["id"] for row in fake.bindings if row["enabled"]}
    fake.calls.clear()
    cleared = apply_bindings(fake, unaliased, agents)
    check("a null alias clears the stored one in place", all(
        row["outcome"] == "alias_cleared" and row["credential_alias"] is None for row in cleared
    ) and {row["binding_id"] for row in cleared} == before
      and all(row["credential_alias"] is None for row in fake.bindings if row["enabled"]),
          str(cleared))
    fake.calls.clear()
    check("clearing is idempotent", all(
        row["outcome"] == "unchanged" for row in apply_bindings(fake, unaliased, agents)
    ) and "tool_bindings.update" not in fake.actions(), str(fake.calls))
    fresh = FakeConveyor(tools, agents, [])
    apply_bindings(fresh, unaliased, agents)
    check("a fresh binding without an alias names none", all(
        "credential_alias" not in payload
        for action, payload in fresh.calls if action == "tool_bindings.create"
    ) and len(fresh.bindings) == 3, str(fresh.calls))

    # A missing or empty alias is a mistake, and no other toolkit may go without; neither writes.
    for name, mutate in (
        ("missing", lambda entry: entry.pop("credential_alias")),
        ("empty", lambda entry: entry.update(credential_alias=" ")),
        ("null for another toolkit", lambda entry: entry.update(
            toolkit_key="webscraper", credential_alias=None, expected_tools=["scrape"])),
    ):
        unclear = copy.deepcopy(declaration)
        mutate(unclear["bindings"][0])
        clean = FakeConveyor(
            tools + tools_for("webscraper", 1, {"scrape": "read"}), agents, []
        )
        try:
            apply_bindings(clean, unclear, agents)
        except SystemExit:
            check(f"an alias that is {name} fails closed", not clean.bindings)
        else:
            check(f"an alias that is {name} fails closed", False)

    # The committed declaration: the coding service serves both toolkits and takes no credential.
    seeded = json.loads(DECLARATION.read_text(encoding="utf-8"))["bindings"]
    check("the seeded github and coding bindings name no credential", {
        entry["toolkit_key"] for entry in seeded
    } == {"github", "coding"} and all(
        "credential_alias" in entry and entry["credential_alias"] is None for entry in seeded
    ), str(seeded))

    # Missing agent fails closed.
    bad_agents = {"backend_engineer": agents["backend_engineer"]}
    bad = FakeConveyor(tools, bad_agents, [])
    try:
        apply_bindings(bad, declaration, bad_agents)
    except SystemExit:
        check("a declaration naming an absent agent fails closed", True)
    else:
        check("a declaration naming an absent agent fails closed", False)

    # A wrong expected set fails closed before any binding is written.
    wrong = copy.deepcopy(declaration)
    wrong["bindings"] = [wrong["bindings"][0]]
    wrong["bindings"][0]["expected_tools"] = ["issues_get"]
    clean = FakeConveyor(tools, agents, [])
    try:
        apply_bindings(clean, wrong, agents)
    except SystemExit:
        check("a mismatched expected tool set fails closed", True)
    else:
        check("a mismatched expected tool set fails closed", False)

    # A mistake in the LAST entry, or a tenant state the last agent cannot be reconciled from, stops
    # the script before the first entry is written. The first entry alone would write three times.
    last = declaration["bindings"][1]
    twin = [{**stale, "id": name, "toolkit_version": 2} for name in ("twin-1", "twin-2")]
    unversioned = [{key: value for key, value in stale.items() if key != "version"}]
    for name, change, existing in (
        ("ceiling", {"effect_ceiling": "all"}, []),
        ("alias", {"credential_alias": ""}, []),
        ("toolkit", {"toolkit_key": "nowhere"}, []),
        ("expected tool set", {"expected_tools": ["jobs_get"]}, []),
        ("empty tool set", {"expected_tools": []}, []),
        ("empty agent list", {"agent_keys": []}, []),
        ("agent", {"agent_keys": ["backend_engineer", "nobody"]}, []),
        ("repeated agent", {"agent_keys": ["backend_engineer", "backend_engineer"]}, []),
        ("agent with two enabled bindings", {}, twin),
        ("binding without a version", {}, unversioned),
    ):
        late = {**declaration, "bindings": [declaration["bindings"][0], {**last, **change}]}
        untouched = FakeConveyor(tools, agents, existing)
        try:
            apply_bindings(untouched, late, agents)
        except SystemExit:
            stopped = True
        else:
            stopped = False
        written = [action for action in untouched.actions() if action not in READS]
        check(f"a mistake in the last entry leaves nothing written ({name})",
              stopped and not written, str(written))

    if failures:
        print(f"FAILED: {failures} self-test case(s)")
        return 1
    print("ok: apply-tenant-tool-bindings self-test passed")
    return 0


def main(argv: list[str]) -> int:
    if "--self-test" in argv:
        # Most cases expect a refusal; its message would read as a failure in a CI log.
        with contextlib.redirect_stderr(io.StringIO()):
            return self_test()
    declaration = json.loads(DECLARATION.read_text(encoding="utf-8"))
    tenant = os.environ.get("TENANT", declaration.get("tenant", "nonagentic"))
    actor = os.environ.get("ACTOR_ID", "").strip()
    if not actor:
        fail("ACTOR_ID is required: the member uuid the operator path acts as")

    def call(action: str, payload: dict) -> dict:
        return invoke(action, payload, tenant, actor)

    agents = {row.get("key"): row for row in rows(call("capability_agents.list", {"limit": 200}))}
    recorded = apply_bindings(call, declaration, agents)
    payload = {
        "unit": "conveyor#3178",
        "tenant": tenant,
        "bindings": recorded,
    }
    evidence = os.environ.get("EVIDENCE_OUT")
    if evidence:
        Path(evidence).parent.mkdir(parents=True, exist_ok=True)
        Path(evidence).write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(payload))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
