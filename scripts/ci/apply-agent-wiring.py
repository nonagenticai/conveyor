#!/usr/bin/env python3
"""conveyor#1921 — apply `seed/role-agents.json` to a live tenant.

Idempotent: a declared role agent that does not exist is created, and every declared role text is
written to the agent's `params.role` (the compiled `agent@1` role section reads it). The manager
convener right (`seed/role-agents.json` `convener_meeting_types`) is reconciled onto each manager
job's active binding through `job_bindings.create` (the action surface has no binding-meta
update): a binding that already convenes the declared types is untouched, otherwise a successor
binding carrying the existing pin and the merged meta opens its activation gate for a human
approver. The resulting rows are written to the evidence directory for
`scripts/ci/tests/agent_wiring.sh` (P4) to assert.

The deployed action surface is the only transport — the operator path recorded for this estate:

    kubectl -n conveyor exec -i deploy/conveyor -c conveyor -- \
      conveyor admin action invoke --tenant <slug> --name <action> \
      --input /dev/stdin --actor-id <member-uuid>

Usage:
    TENANT=nonagentic ACTOR_ID=<member-uuid> python3.14 -I scripts/ci/apply-agent-wiring.py

Environment:
    CONVEYOR_KUBECTL   override the kubectl command (e.g. an ssh wrapper for the control plane)
    EVIDENCE_DIR       evidence directory (default docs/evidence/agent-wiring)
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DECLARATION = ROOT / "seed" / "role-agents.json"
GRANTS = ROOT / "seed" / "agent-grants.json"

# The projection's own order (`SideEffect::rank`): a tool above the binding's ceiling is skipped.
EFFECT_RANK = {"read": 0, "write": 1, "spend": 2, "destructive": 3}

# conveyor#3061: the code_duplication_analysis process agent is a report-only writer. Its
# declaration names the coding tools it must never reach (jobs_get, jobs_artifacts) and the
# process YAML excludes tools.call, so the wiring must not re-add tools.call or leave a coding
# toolkit binding enabled for it. The writer only calls documents.* and cards.* actions.
REPORT_ONLY_AGENTS = {"code_duplication_analysis"}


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
    """The action output's row list (a page envelope, a bare array, or an output envelope)."""
    out = body.get("output", body) if isinstance(body, dict) else body
    if isinstance(out, list):
        return out
    if isinstance(out, dict):
        for key in ("items", "rows"):
            if isinstance(out.get(key), list):
                return out[key]
        if isinstance(out.get("agents"), list):
            return out["agents"]
    return []


def field(body: dict, name: str):
    out = body.get("output", body)
    return out.get(name) if isinstance(out, dict) else None


def _parse_scalar(value: str) -> str:
    return value.strip().strip("'\"")


def _parse_flow_list(value: str) -> list[str]:
    value = value.strip()
    if not (value.startswith("[") and value.endswith("]")):
        return []
    inner = value[1:-1].strip()
    if not inner:
        return []
    return [
        item.strip().strip("'\"")
        for item in inner.split(",")
        if item.strip().strip("'\"")
    ]


def process_agents(root: Path) -> list[dict]:
    """The top-level `agent:` block of each seed/processes/types/*.yaml, as declarations."""
    agents: list[dict] = []
    for path in sorted((root / "seed" / "processes" / "types").glob("*.yaml")):
        inside = False
        key = None
        model = None
        allowed: list[str] = []
        for raw in path.read_text(encoding="utf-8").splitlines():
            if not inside:
                if raw.strip() == "agent:" and not raw[:1].isspace():
                    inside = True
                continue
            stripped = raw.strip()
            if not stripped or stripped.startswith("#"):
                continue
            if not raw[:1].isspace():
                inside = False
                continue
            name, _, value = stripped.partition(":")
            if name == "key":
                key = _parse_scalar(value)
            elif name == "model":
                model = _parse_scalar(value)
            elif name == "allowed_actions":
                allowed = _parse_flow_list(value)
        if key is None:
            continue
        agents.append(
            {
                "key": key,
                "model": model,
                "allowed_actions": allowed,
                "tools_call": "tools.call" in allowed,
                "source": f"seed/processes/types/{path.name}",
            }
        )
    return agents


def _toolkit_tools_by_version(tool_rows: list[dict]) -> dict[tuple[str, int], dict[str, str]]:
    """Each published toolkit version's tools: {(toolkit, toolkit_version): {tool: effect}}."""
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
    """The newest published version of each toolkit in the catalogue."""
    latest: dict[str, int] = {}
    for toolkit, version in by_version:
        if toolkit not in latest or version > latest[toolkit]:
            latest[toolkit] = version
    return latest


def _list_all_tools(invoke_fn) -> list[dict]:
    """Every page of `tools.list` (the catalogue carries all published toolkit versions)."""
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


def _create_binding(
    invoke_fn,
    key: str,
    agent_id: str,
    grant: dict,
    toolkit: str,
    ceiling: str,
    latest_version: int,
) -> dict:
    created = invoke_fn(
        "tool_bindings.create",
        {
            "capability_agent_id": agent_id,
            "toolkit_key": toolkit,
            "toolkit_version": latest_version,
            "effect_ceiling": ceiling,
            "namespace": grant.get("namespace"),
        },
    )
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


def apply_grants(invoke_fn, agents: dict[str, dict], grant_declaration: dict) -> list[dict]:
    """The declaration's agent->toolkit grants (conveyor#1921 P3).

    A binding pins one published toolkit version. A stale enabled binding (pinned to an older
    version than the latest published in `tools.list`) is retired and recreated at the latest;
    an already-latest binding with the declared ceiling is kept untouched. Tools resolve from
    the binding's pinned version only, so a stale binding can never false-pass against a newer
    toolkit's catalogue.
    """
    by_version = _toolkit_tools_by_version(_list_all_tools(invoke_fn))
    latest = _latest_toolkit_versions(by_version)
    recorded_grants: list[dict] = []
    for grant in grant_declaration.get("grants", []):
        key = grant["agent_key"]
        # #2935 P1: a `pending_live` grant names an internal toolkit whose manifest is still
        # draft (no dated live serve-route receipt yet). `tool_bindings.create` refuses an
        # unpublished toolkit, so the declaration is recorded as pending rather than failing.
        if grant.get("pending_live") is True:
            recorded_grants.append(
                {
                    "agent_key": key,
                    "agent_id": (agents.get(key) or {}).get("id"),
                    "toolkit_key": grant.get("toolkit_key"),
                    "effect_ceiling": grant.get("effect_ceiling", "read"),
                    "expected_tools": sorted(grant.get("expected_tools") or []),
                    "pending_live": True,
                    "skipped": "the toolkit is draft until its dated live serve-route receipt exists",
                }
            )
            continue
        agent = agents.get(key)
        if agent is None:
            fail(f"{key}: the grant declaration names an agent this tenant does not have")
        agent_id = agent["id"]

        if key in REPORT_ONLY_AGENTS:
            read = invoke_fn("capability_agents.get", {"agent_id": agent_id})
            out = read.get("output", read)
            allowed = list(out.get("allowed_actions") or [])
            if "tools.call" in allowed:
                allowed = [action for action in allowed if action != "tools.call"]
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
            if "tools.call" in (out.get("allowed_actions") or []):
                fail(f"{key}: report-only writer still holds tools.call")
            toolkit = grant["toolkit_key"]
            for binding in rows(
                invoke_fn(
                    "tool_bindings.list", {"capability_agent_id": agent_id, "enabled": True}
                )
            ):
                if binding.get("toolkit_key") != toolkit:
                    continue
                if binding.get("version") is None:
                    fail(f"{key}: enabled {toolkit} binding carries no version; cannot retire")
                invoke_fn(
                    "tool_bindings.retire",
                    {"id": binding["id"], "_version": binding.get("version")},
                )
            recorded_grants.append(
                {
                    "agent_key": key,
                    "agent_id": agent_id,
                    "toolkit_key": toolkit,
                    "effect_ceiling": grant.get("effect_ceiling", "write"),
                    "expected_tools": sorted(grant.get("expected_tools") or []),
                    "allowed_actions": out.get("allowed_actions"),
                    "report_only": True,
                    "binding_id": None,
                    "toolkit_version": None,
                    "enabled": False,
                    "resolved_tools": [],
                    "skipped": "report-only writer: no broker tool surface",
                }
            )
            continue

        read = invoke_fn("capability_agents.get", {"agent_id": agent_id})
        out = read.get("output", read)
        allowed = list(out.get("allowed_actions") or [])
        if "tools.call" not in allowed:
            allowed.append("tools.call")
            invoke_fn(
                "capability_agents.update",
                {"agent_id": agent_id, "_version": out.get("version"), "allowed_actions": allowed},
            )
            read = invoke_fn("capability_agents.get", {"agent_id": agent_id})
            out = read.get("output", read)
        if "tools.call" not in (out.get("allowed_actions") or []):
            fail(f"{key}: tools.call did not round-trip on allowed_actions")

        toolkit = grant["toolkit_key"]
        ceiling = grant.get("effect_ceiling", "read")
        if ceiling not in EFFECT_RANK:
            fail(f"{key}: unknown effect ceiling {ceiling!r}")
        latest_version = latest.get(toolkit)
        if latest_version is None:
            fail(f"{toolkit}: the published catalogue has no tools")

        matching = [
            row
            for row in rows(
                invoke_fn("tool_bindings.list", {"capability_agent_id": agent_id, "enabled": True})
            )
            if row.get("toolkit_key") == toolkit
        ]
        if len(matching) > 1:
            fail(
                f"{key}: {len(matching)} enabled agent-targeted {toolkit} bindings; "
                "the unique key allows exactly one"
            )
        if matching:
            binding = matching[0]
            if binding.get("effect_ceiling") != ceiling:
                fail(
                    f"{key}: the existing {toolkit} binding ceiling is "
                    f"{binding.get('effect_ceiling')!r}, declared {ceiling!r}"
                )
            if binding.get("toolkit_version") != latest_version:
                version = binding.get("version")
                if version is None:
                    fail(
                        f"{key}: the existing {toolkit} binding (pinned to version "
                        f"{binding.get('toolkit_version')!r}) carries no version; cannot retire"
                    )
                retire_input = {"id": binding["id"], "_version": version}
                invoke_fn("tool_bindings.retire", retire_input)
                binding = _create_binding(
                    invoke_fn, key, agent_id, grant, toolkit, ceiling, latest_version
                )
        else:
            binding = _create_binding(
                invoke_fn, key, agent_id, grant, toolkit, ceiling, latest_version
            )

        pinned_version = binding.get("toolkit_version")
        if pinned_version != latest_version:
            fail(
                f"{key}: the {toolkit} binding is pinned to version {pinned_version!r}, "
                f"the latest published version is {latest_version!r}"
            )
        effects = by_version.get((toolkit, pinned_version), {})
        if not effects:
            fail(f"{toolkit}: the published toolkit version {pinned_version} has no tools")
        resolved = sorted(
            tool
            for tool, effect in effects.items()
            if EFFECT_RANK.get(effect, 99) <= EFFECT_RANK[ceiling]
        )
        expected = sorted(grant.get("expected_tools") or [])
        if resolved != expected:
            fail(f"{key}: the {ceiling} ceiling resolves {resolved}, the declaration expects {expected}")
        recorded_grants.append(
            {
                "agent_key": key,
                "agent_id": agent_id,
                "binding_id": binding.get("id"),
                "toolkit_key": toolkit,
                "toolkit_version": binding.get("toolkit_version"),
                "effect_ceiling": binding.get("effect_ceiling"),
                "enabled": binding.get("enabled"),
                "resolved_tools": resolved,
                "expected_tools": expected,
                "allowed_actions": out.get("allowed_actions"),
            }
        )
    return recorded_grants


def convener_declaration(role_agents: dict[str, dict]) -> dict[str, list[str]]:
    """The per-agent `convener_meeting_types` declarations of `seed/role-agents.json`."""
    declared: dict[str, list[str]] = {}
    for key, agent in sorted(role_agents.items()):
        raw = agent.get("convener_meeting_types")
        if raw is None:
            continue
        values = [raw] if isinstance(raw, str) else raw
        if not isinstance(values, list):
            fail(f"{key}: convener_meeting_types must be a list of meeting-type keys")
        types = [
            value.strip() for value in values if isinstance(value, str) and value.strip()
        ]
        if not types:
            fail(f"{key}: convener_meeting_types is declared empty")
        declared[key] = types
    return declared


def _meta_named_types(raw) -> set[str] | None:
    """The meeting-type names a store meta field carries (`*` is a wildcard, kept as-is).

    Names are compared trimmed (CD-5.7): stored entries are stripped and blanks dropped.
    """
    if isinstance(raw, str):
        stripped = raw.strip()
        return {stripped} if stripped else set()
    if isinstance(raw, list):
        return {
            value.strip() for value in raw if isinstance(value, str) and value.strip()
        }
    return None


def _legacy_meeting_type_names(raw) -> list[str]:
    """The meeting-type names a legacy `meta.authority` field encodes, in stored order.

    `meta.authority` is the run action allowlist, whose entries are namespaced actions
    (`cards.create`, `project_requests.definition_start`); the legacy convening right was spelled
    as a bare meeting-type key (`project_definition`) or the `*` wildcard. The legacy names are
    trimmed, dropped when they look like an action (contain a dot) or are blank, and deduped.
    """
    if isinstance(raw, str):
        values = [raw]
    elif isinstance(raw, list):
        values = raw
    else:
        return []
    names: list[str] = []
    for value in values:
        if not isinstance(value, str):
            continue
        name = value.strip()
        if (
            not name
            or "." in name
            or not all(ch.isalnum() or ch in "_-*" for ch in name)
            or name in names
        ):
            continue
        names.append(name)
    return names


def meta_convenes(meta, types: list[str]) -> bool:
    """Whether a binding meta names every `types` meeting type (store::meetings::binding_convenes).

    `meta.convener_meeting_types` is canonical. Only when that key is absent does the store fall
    back to the legacy `meta.authority` spelling (a string/array naming the meeting type too);
    once `convener_meeting_types` is present it is authoritative and `authority` is ignored for
    convening. Meeting-type names are compared trimmed on both sides (CD-5.7), and a blank or
    non-string looked-up kind never convenes — not even under the `*` wildcard (the store rejects
    it before the wildcard check).
    """
    if not isinstance(meta, dict):
        return False
    if "convener_meeting_types" in meta:
        named = _meta_named_types(meta.get("convener_meeting_types"))
    else:
        named = _meta_named_types(meta.get("authority"))
    if named is None:
        return False
    for kind in types:
        if not isinstance(kind, str):
            return False
        key = kind.strip()
        if not key:
            return False
        if key not in named and "*" not in named:
            return False
    return True


def merged_convener_meta(meta, types: list[str]) -> dict:
    """The binding's existing meta with the declared convener right unioned in.

    Other meta keys (including the run-action `authority` allowlist) are preserved untouched.
    The canonical `convener_meeting_types` list unions, in deterministic order and without
    duplicates: the existing `convener_meeting_types` (string or list shape, trimmed) and the
    declared `types`.

    Authority alignment with the store (`binding_convenes`): a present canonical
    `convener_meeting_types` key is authoritative, so the legacy meeting-type names spelled in
    `meta.authority` are harvested (CD-5.8) only when the canonical key is absent. A dual-key
    binding keeps exactly its canonical list and is never widened by `meta.authority` (which
    stays untouched in the meta).
    """
    merged = dict(meta) if isinstance(meta, dict) else {}
    unioned: list[str] = []

    def add(value) -> None:
        if not isinstance(value, str):
            return
        name = value.strip()
        if name and name not in unioned:
            unioned.append(name)

    raw = merged.get("convener_meeting_types")
    if "convener_meeting_types" in merged and not isinstance(raw, (str, list)):
        # Present but malformed (neither string nor list): the store's `binding_convenes`
        # treats that as non-convening. Preserve it untouched and do NOT widen it with the
        # declared types — a canonical key that exists is authoritative even when malformed.
        return merged
    if isinstance(raw, str):
        add(raw)
    elif isinstance(raw, list):
        for value in raw:
            add(value)
    if "convener_meeting_types" not in merged:
        for name in _legacy_meeting_type_names(merged.get("authority")):
            add(name)
    if isinstance(types, str):
        add(types)
    elif isinstance(types, list):
        for kind in types:
            add(kind)
    merged["convener_meeting_types"] = unioned
    return merged


def _all_approvals(call) -> list[dict]:
    """Every approval the action surface exposes, newest first.

    `approvals.list` flattens `PageIn`, so the cursor and limit ride at the top level (a nested
    `page` object is ignored and the default limit of 50 would silently truncate the scan).
    """
    collected: list[dict] = []
    cursor = None
    while True:
        payload: dict = {"limit": 200}
        if cursor is not None:
            payload["cursor"] = cursor
        body = call("approvals.list", payload)
        collected.extend(row for row in rows(body) if isinstance(row, dict))
        out = body.get("output", body) if isinstance(body, dict) else body
        cursor = out.get("next_cursor") if isinstance(out, dict) else None
        if not cursor:
            break
    return collected


def binding_gate(call, binding_id: str) -> dict | None:
    """The newest `job_bindings.create` activation gate naming `binding_id`, any status.

    The gate records the binding id in `meta.job_binding_id`; `approvals.list` projects
    `meta.description` (`Activate job binding <id> — ...`), which is how the binding is matched.
    """
    if not binding_id:
        return None
    for row in _all_approvals(call):
        if row.get("gate") != "job_bindings.create":
            continue
        description = row.get("description")
        if isinstance(description, str) and binding_id in description.split():
            return row
    return None


def apply_convener_wiring(call, role_agents: dict[str, dict], jobs: list[dict]) -> list[dict]:
    """Reconcile each declared manager convener right onto its active job binding.

    The deployed action surface has no `job_bindings.update` (only create/retire/get/list), and
    a binding is never born live: the convention-consistent write is a successor binding through
    `job_bindings.create` carrying the active binding's pin and the merged meta. The activation
    gate that create opens is left for a human approver — this script never decides it. An
    active binding whose newest active row already convenes every declared type is untouched;
    a successor draft whose activation gate is terminal (rejected/expired/voided) is reported as
    `binding_gate_<status>` and not re-matched or respawned.
    """
    jobs_by_key = {row["key"]: row for row in jobs if row.get("key")}
    recorded: list[dict] = []
    for key, types in convener_declaration(role_agents).items():
        job = jobs_by_key.get(key)
        if job is None:
            fail(f"{key}: the convener declaration names a job this tenant does not have")
        bindings = rows(call("job_bindings.list", {"job_id": job["id"]}))
        active = [row for row in bindings if row.get("status") == "active"]
        # `active_role_binding_tx` resolves the newest active binding (list order is created_at
        # DESC), so that is the binding the definition orchestration will check.
        newest_active = active[0] if active else None
        if newest_active is not None and meta_convenes(newest_active.get("meta"), types):
            recorded.append(
                {
                    "agent_key": key,
                    "job_key": key,
                    "status": "active",
                    "binding_id": newest_active.get("id"),
                    "convener_meeting_types": types,
                }
            )
            continue
        base_created = (newest_active or {}).get("created_at") or ""
        pending = next(
            (
                row
                for row in bindings
                if row.get("status") == "draft"
                and meta_convenes(row.get("meta"), types)
                and (row.get("created_at") or "") >= base_created
            ),
            None,
        )
        if pending is not None:
            gate = binding_gate(call, pending.get("id") or "")
            gate_status = gate.get("status") if isinstance(gate, dict) else None
            gate_id = gate.get("id") if isinstance(gate, dict) else None
            if gate_status in (None, "pending"):
                recorded.append(
                    {
                        "agent_key": key,
                        "job_key": key,
                        "status": "pending_activation",
                        "binding_id": pending.get("id"),
                        "supersedes": (newest_active or {}).get("id"),
                        "approval_id": gate_id,
                        "convener_meeting_types": types,
                    }
                )
            else:
                # The successor draft's activation gate is terminal (e.g. rejected, expired,
                # voided). Record the refusal and leave the draft untouched: this script never
                # decides a gate, and it does not respawn a fresh successor on every run after a
                # human rejection.
                recorded.append(
                    {
                        "agent_key": key,
                        "job_key": key,
                        "status": f"binding_gate_{gate_status}",
                        "binding_id": pending.get("id"),
                        "supersedes": (newest_active or {}).get("id"),
                        "approval_id": gate_id,
                        "convener_meeting_types": types,
                    }
                )
            continue
        if newest_active is None:
            # No executor configuration exists to carry forward; a binding is never invented.
            recorded.append(
                {
                    "agent_key": key,
                    "job_key": key,
                    "status": "no_active_binding",
                    "binding_id": None,
                    "convener_meeting_types": types,
                }
            )
            continue
        payload = {
            "job_id": newest_active["job_id"],
            "release_id": newest_active["release_id"],
            "executor_kind": newest_active["executor_kind"],
            "meta": merged_convener_meta(newest_active.get("meta"), types),
        }
        for field in ("process_id", "capability_agent_id", "capability_id"):
            if newest_active.get(field):
                payload[field] = newest_active[field]
        created = call("job_bindings.create", payload)
        successor = created.get("output", created)
        successor_id = successor.get("id")
        if not successor_id:
            fail(f"{key}: job_bindings.create returned no successor binding id: {created}")
        gate = binding_gate(call, successor_id)
        recorded.append(
            {
                "agent_key": key,
                "job_key": key,
                "status": "pending_activation",
                "binding_id": successor_id,
                "supersedes": newest_active["id"],
                "approval_id": gate.get("id") if isinstance(gate, dict) else None,
                "convener_meeting_types": types,
            }
        )
    return recorded


def main() -> None:
    tenant = os.environ.get("TENANT", "nonagentic")
    actor = os.environ.get("ACTOR_ID", "").strip()
    if not actor:
        fail("ACTOR_ID is required: the member uuid the operator path acts as")

    def call(action: str, payload: dict) -> dict:
        return invoke(action, payload, tenant, actor)

    evidence_dir = Path(os.environ.get("EVIDENCE_DIR", ROOT / "docs/evidence/agent-wiring"))
    declaration = json.loads(DECLARATION.read_text(encoding="utf-8"))
    role_text = declaration.get("role_text", {})
    role_agents = {agent["key"]: agent for agent in declaration.get("agents", [])}
    if not role_text:
        fail("seed/role-agents.json declares no role_text")

    # The tenant's agents by key, and the capability ids by code, read through the action surface.
    agents = {row.get("key"): row for row in rows(call("capability_agents.list", {"limit": 200}))}
    capabilities = {
        row.get("code"): row
        for row in rows(call("capabilities.list", {"limit": 200}))
    }

    recorded: list[dict] = []
    for key, text in sorted(role_text.items()):
        agent = agents.get(key)
        if agent is None:
            declared = role_agents.get(key)
            if declared is None:
                fail(f"{key} has role text but no agent declaration; a fresh tenant cannot be wired")
            capability = capabilities.get(declared["capability"])
            if capability is None:
                fail(f"{key}: capability {declared['capability']!r} is not in this tenant (migrate --seed?)")
            created = call(
                "capability_agents.create",
                {
                    "capability_id": capability["id"],
                    "key": key,
                    "status": "active",
                    "model_ref": declared["model_ref"],
                    "prompt_ref": declared.get("prompt_ref"),
                    "params": {"role": text},
                    "allowed_actions": declared.get("allowed_actions", []),
                    "max_iterations": declared.get("max_iterations"),
                    "timeout_secs": declared.get("timeout_secs"),
                },
            )
            agent_id = field(created, "id")
            if not agent_id:
                fail(f"{key}: capability_agents.create returned no id: {created}")
        else:
            agent_id = agent["id"]
            # The admin CLI has no --if-match flag; the precondition rides in the input as
            # `_version` (the documented internal-step form, measured on this estate).
            version = agent.get("version")
            if version is None:
                read = call("capability_agents.get", {"agent_id": agent_id})
                version = (read.get("output", read) or {}).get("version")
            call(
                "capability_agents.update",
                {"agent_id": agent_id, "_version": version, "params": {"role": text}},
            )

        read = call("capability_agents.get", {"agent_id": agent_id})
        out = read.get("output", read)
        stored = (out.get("params") or {}).get("role") if isinstance(out, dict) else None
        if stored != text:
            fail(f"{key}: params.role did not round-trip (read back {stored!r})")
        recorded.append(
            {
                "agent_key": key,
                "agent_id": agent_id,
                "role_text": stored,
                "allowed_actions": out.get("allowed_actions"),
                "model_ref": out.get("model_ref"),
                "prompt_ref": out.get("prompt_ref"),
            }
        )

    # S5.2: the manager convener right (`seed/role-agents.json` `convener_meeting_types`) is
    # reconciled onto each manager job's active binding through the deployed action surface.
    jobs = rows(call("job_catalogue.list", {"limit": 200}))
    recorded_convener = apply_convener_wiring(call, role_agents, jobs)

    # conveyor#2591/#2658: the repository-touching process agents of `seed/processes/types/*.yaml` that declare
    # `tools.call` reconcile the declaration's allowed_actions onto the live process agent. The
    # grants loop below also ensures `tools.call` on every granted agent.
    recorded_process_agents: list[dict] = []
    for declared_agent in process_agents(ROOT):
        if not declared_agent["tools_call"]:
            continue
        key = declared_agent["key"]
        agent = agents.get(key)
        if agent is None:
            fail(f"{key}: declared process agent is not in this tenant (install the catalogue first)")
        agent_id = agent["id"]
        read = call("capability_agents.get", {"agent_id": agent_id})
        out = read.get("output", read)
        allowed = list(out.get("allowed_actions") or [])
        desired = list(declared_agent["allowed_actions"])
        if "tools.call" not in desired:
            desired.append("tools.call")
        changed = False
        for action in desired:
            if action not in allowed:
                allowed.append(action)
                changed = True
        if changed:
            call(
                "capability_agents.update",
                {
                    "agent_id": agent_id,
                    "_version": out.get("version"),
                    "allowed_actions": allowed,
                },
            )
            read = call("capability_agents.get", {"agent_id": agent_id})
            out = read.get("output", read)
            allowed = list(out.get("allowed_actions") or [])
        missing = [action for action in desired if action not in allowed]
        if missing:
            fail(f"{key}: allowed_actions did not round-trip; missing {missing}")
        recorded_process_agents.append(
            {
                "agent_key": key,
                "agent_id": agent_id,
                "allowed_actions": allowed,
                "declared_allowed_actions": desired,
                "source": declared_agent["source"],
            }
        )

    # #1921 P3: the declaration's agent→toolkit grants. The action surface cannot name `tool_keys`
    # (`'{}'` = every tool), so the ceiling is the narrowing the projection applies; the drill
    # asserts the ceiling's resolved set equals the declaration's expected set.
    grant_declaration = (
        json.loads(GRANTS.read_text(encoding="utf-8")) if GRANTS.exists() else {"grants": []}
    )
    recorded_grants = apply_grants(call, agents, grant_declaration)

    # #1921 P4: the live capture the committed drill test asserts — every live ACTIVE role has a
    # disposition, each role's bindings, each bound meta-role's authority count, and the bound
    # agents' usage rows. Read-only; no action is applied by this block.
    disposition_doc = json.loads((ROOT / "seed" / "role-dispositions.json").read_text(encoding="utf-8"))
    dispositions = disposition_doc.get("roles", {})
    live_roles: list[dict] = []
    live_bindings: list[dict] = []
    for job in jobs:
        key = job.get("key")
        row = dispositions.get(key)
        if job.get("status") == "active" and row is None:
            fail(f"live active role {key} has no disposition in seed/role-dispositions.json")
        live_roles.append(
            {"key": key, "status": job.get("status"), "disposition": (row or {}).get("disposition")}
        )
        for binding in rows(call("job_bindings.list", {"job_id": job["id"]})):
            meta = binding.get("meta")
            meta_role = meta.get("meta_role") if isinstance(meta, dict) else None
            live_bindings.append(
                {
                    "job_key": key,
                    "binding_id": binding.get("id"),
                    "status": binding.get("status"),
                    "executor_kind": binding.get("executor_kind"),
                    "capability_agent_id": binding.get("capability_agent_id"),
                    "meta_role": meta_role,
                }
            )

    authorities: dict[str, int] = {}
    for meta_role in sorted({b["meta_role"] for b in live_bindings if b.get("meta_role")}):
        read = call("job_authorities.get", {"meta_role": meta_role})
        out = read.get("output", read)
        cells = out.get("effective") if isinstance(out, dict) else None
        authorities[meta_role] = sum(1 for cell in (cells or []) if cell.get("allowed"))

    bound_agent_ids = {b["capability_agent_id"] for b in live_bindings if b.get("capability_agent_id")}
    usage = [
        row
        for row in rows(call("capability_agents.usage", {"window_days": 30}))
        if row.get("agent_id") in bound_agent_ids
    ]

    evidence_dir.mkdir(parents=True, exist_ok=True)
    recorded_at = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    payload = {
        "unit": "conveyor#1921",
        "tenant": tenant,
        "recorded_at": recorded_at,
        "declaration": str(DECLARATION.relative_to(ROOT)),
        "agents": recorded,
        "convener_bindings": recorded_convener,
        "process_agents": recorded_process_agents,
        "grant_declaration": str(GRANTS.relative_to(ROOT)),
        "grants": recorded_grants,
    }
    (evidence_dir / "role-text.json").write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    (evidence_dir / "wiring-live.json").write_text(
        json.dumps(
            {
                "unit": "conveyor#1921",
                "tenant": tenant,
                "recorded_at": recorded_at,
                "roles": live_roles,
                "bindings": live_bindings,
                "authorities": authorities,
                "usage": usage,
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    applied_grants = [row for row in recorded_grants if row.get("pending_live") is not True]
    pending_grants = [row for row in recorded_grants if row.get("pending_live") is True]
    wired_convener = sum(1 for row in recorded_convener if row.get("status") == "active")
    pending_convener = sum(
        1 for row in recorded_convener if row.get("status") == "pending_activation"
    )
    closed_convener = sum(
        1
        for row in recorded_convener
        if str(row.get("status") or "").startswith("binding_gate_")
    )
    print(
        f"OK: {len(recorded)} role texts applied, {len(recorded_process_agents)} process agents "
        f"reconciled, {len(applied_grants)} grants applied"
        + (f", {len(pending_grants)} pending_live" if pending_grants else "")
        + f", {wired_convener} convener binding(s) wired"
        + (f", {pending_convener} convener successor(s) pending activation" if pending_convener else "")
        + (
            f", {closed_convener} convener successor(s) activation gate closed"
            if closed_convener
            else ""
        )
        + f"; evidence {evidence_dir}"
    )


if __name__ == "__main__":
    main()
