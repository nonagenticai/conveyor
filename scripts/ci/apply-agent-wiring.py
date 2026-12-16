#!/usr/bin/env python3
"""conveyor#1921 — apply `seed/role-agents.json` to a live tenant.

Idempotent: a declared role agent that does not exist is created, and every declared role text is
written to the agent's `params.role` (the compiled `agent@1` role section reads it). The resulting
rows are written to the evidence directory for `scripts/ci/tests/agent_wiring.sh` (P4) to assert.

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


def fail(message: str) -> None:
    print(f"FAILED: {message}", file=sys.stderr)
    raise SystemExit(1)


def invoke(action: str, payload: dict) -> dict:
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


tenant = os.environ.get("TENANT", "nonagentic")
actor = os.environ.get("ACTOR_ID", "").strip()
if not actor:
    fail("ACTOR_ID is required: the member uuid the operator path acts as")
evidence_dir = Path(os.environ.get("EVIDENCE_DIR", ROOT / "docs/evidence/agent-wiring"))
declaration = json.loads(DECLARATION.read_text(encoding="utf-8"))
role_text = declaration.get("role_text", {})
role_agents = {agent["key"]: agent for agent in declaration.get("agents", [])}
if not role_text:
    fail("seed/role-agents.json declares no role_text")

# The tenant's agents by key, and the capability ids by code, read through the action surface.
agents = {row.get("key"): row for row in rows(invoke("capability_agents.list", {"limit": 200}))}
capabilities = {
    row.get("code"): row
    for row in rows(invoke("capabilities.list", {"limit": 200}))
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
        created = invoke(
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
            read = invoke("capability_agents.get", {"agent_id": agent_id})
            version = (read.get("output", read) or {}).get("version")
        invoke(
            "capability_agents.update",
            {"agent_id": agent_id, "_version": version, "params": {"role": text}},
        )

    read = invoke("capability_agents.get", {"agent_id": agent_id})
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

# conveyor#2591: the engineering process agents of `seed/processes/types/*.yaml` that declare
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
    read = invoke("capability_agents.get", {"agent_id": agent_id})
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
        invoke(
            "capability_agents.update",
            {
                "agent_id": agent_id,
                "_version": out.get("version"),
                "allowed_actions": allowed,
            },
        )
        read = invoke("capability_agents.get", {"agent_id": agent_id})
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
tools_by_toolkit: dict[str, dict[str, str]] = {}
for row in rows(invoke("tools.list", {"page": {"limit": 200}})):
    tools_by_toolkit.setdefault(row.get("toolkit"), {})[row.get("tool")] = row.get("effect")

recorded_grants: list[dict] = []
for grant in grant_declaration.get("grants", []):
    key = grant["agent_key"]
    # #2935 P1: a `pending_live` grant names an internal toolkit whose manifest is still draft
    # (no dated live serve-route receipt yet). `tool_bindings.create` refuses an unpublished
    # toolkit, so the declaration is recorded as pending rather than failing the whole apply.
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

    read = invoke("capability_agents.get", {"agent_id": agent_id})
    out = read.get("output", read)
    allowed = list(out.get("allowed_actions") or [])
    if "tools.call" not in allowed:
        allowed.append("tools.call")
        invoke(
            "capability_agents.update",
            {"agent_id": agent_id, "_version": out.get("version"), "allowed_actions": allowed},
        )
        read = invoke("capability_agents.get", {"agent_id": agent_id})
        out = read.get("output", read)
    if "tools.call" not in (out.get("allowed_actions") or []):
        fail(f"{key}: tools.call did not round-trip on allowed_actions")

    toolkit = grant["toolkit_key"]
    ceiling = grant.get("effect_ceiling", "read")
    if ceiling not in EFFECT_RANK:
        fail(f"{key}: unknown effect ceiling {ceiling!r}")
    matching = [
        row
        for row in rows(
            invoke("tool_bindings.list", {"capability_agent_id": agent_id, "enabled": True})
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
    else:
        created = invoke(
            "tool_bindings.create",
            {
                "capability_agent_id": agent_id,
                "toolkit_key": toolkit,
                "effect_ceiling": ceiling,
                "namespace": grant.get("namespace"),
            },
        )
        binding = created.get("output", created)
        if not binding.get("id"):
            fail(f"{key}: tool_bindings.create returned no id: {created}")

    effects = tools_by_toolkit.get(toolkit, {})
    if not effects:
        fail(f"{toolkit}: the published catalogue has no tools")
    resolved = sorted(
        tool for tool, effect in effects.items() if EFFECT_RANK.get(effect, 99) <= EFFECT_RANK[ceiling]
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

# #1921 P4: the live capture the committed drill test asserts — every live ACTIVE role has a
# disposition, each role's bindings, each bound meta-role's authority count, and the bound
# agents' usage rows. Read-only; no action is applied by this block.
disposition_doc = json.loads((ROOT / "seed" / "role-dispositions.json").read_text(encoding="utf-8"))
dispositions = disposition_doc.get("roles", {})
live_roles: list[dict] = []
live_bindings: list[dict] = []
for job in rows(invoke("job_catalogue.list", {"page": {"limit": 200}})):
    key = job.get("key")
    row = dispositions.get(key)
    if job.get("status") == "active" and row is None:
        fail(f"live active role {key} has no disposition in seed/role-dispositions.json")
    live_roles.append(
        {"key": key, "status": job.get("status"), "disposition": (row or {}).get("disposition")}
    )
    for binding in rows(invoke("job_bindings.list", {"job_id": job["id"]})):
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
    read = invoke("job_authorities.get", {"meta_role": meta_role})
    out = read.get("output", read)
    cells = out.get("effective") if isinstance(out, dict) else None
    authorities[meta_role] = sum(1 for cell in (cells or []) if cell.get("allowed"))

bound_agent_ids = {b["capability_agent_id"] for b in live_bindings if b.get("capability_agent_id")}
usage = [
    row
    for row in rows(invoke("capability_agents.usage", {"window_days": 30}))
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
print(
    f"OK: {len(recorded)} role texts applied, {len(recorded_process_agents)} process agents "
    f"reconciled, {len(recorded_grants)} grants applied; evidence {evidence_dir}"
)
