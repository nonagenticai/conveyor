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


def rows(body: dict) -> list[dict]:
    """The action output's row list (a page envelope or a bare array)."""
    out = body.get("output", body)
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

evidence_dir.mkdir(parents=True, exist_ok=True)
payload = {
    "unit": "conveyor#1921",
    "tenant": tenant,
    "recorded_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "declaration": str(DECLARATION.relative_to(ROOT)),
    "agents": recorded,
}
(evidence_dir / "role-text.json").write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
print(f"OK: {len(recorded)} role texts applied; evidence {evidence_dir / 'role-text.json'}")
