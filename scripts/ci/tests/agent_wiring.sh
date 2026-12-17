#!/usr/bin/env bash
# @verify=LIVE.1 — the committed live wiring receipts (#2785) agree with the declarations.
# conveyor#1921 P4 — the committed live receipts for the agent layer's wiring.
#
# @verify=AGWIRE.3.2 (the live run's tool call lands on the agent's own run, asserted from the
# committed receipt), @verify=AGWIRE.3.3 (the declaration + drill reproduce the grant) and
# @verify=AGWIRE.4.2 (the drill reads the committed receipts and is red on a missing or
# contradicting one).
#
# No network: the receipts were recorded through the deployed action surface (the operator path)
# and committed; this test asserts them against the repository declarations. A receipt that is
# absent, or that contradicts seed/agent-grants.json or seed/role-dispositions.json, is a failure.
#
#   bash scripts/ci/tests/agent_wiring.sh                 # the committed evidence
#   SELFTEST=1 bash scripts/ci/tests/agent_wiring.sh      # plus the two negative arms
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

EVIDENCE_DIR="${EVIDENCE_DIR:-docs/evidence/agent-wiring}"
export EVIDENCE_DIR

python3 -I - <<'PY'
import json
import os
import shutil
import sys
import tempfile
from pathlib import Path

FIVE = ["deployments", "events", "flux_status", "logs", "pods"]
CANONICAL = [f"ops.{tool}" for tool in FIVE]
DISPOSITIONS = ("bound", "governance-only", "standby")


def load(path: Path):
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else None


def collect(evidence: Path) -> list[str]:
    errors: list[str] = []
    role_text = load(evidence / "role-text.json")
    grant = load(evidence / "grant.json")
    live = load(evidence / "wiring-live.json")
    bcm = load(evidence / "bcm-wire.json")
    for name, doc in (
        ("role-text.json", role_text),
        ("grant.json", grant),
        ("wiring-live.json", live),
        ("bcm-wire.json", bcm),
    ):
        if doc is None:
            errors.append(f"receipt {name} is missing")
    if errors:
        return errors

    declaration = load(Path("seed/agent-grants.json"))
    sre_grant = next(
        (row for row in declaration.get("grants", []) if row.get("agent_key") == "sre"), None
    )
    if sre_grant is None:
        return ["seed/agent-grants.json declares no sre grant"]
    expected = sorted(sre_grant.get("expected_tools") or [])
    if expected != FIVE:
        errors.append(f"the declaration's expected set {expected} is not the ops read set {FIVE}")

    # The role texts (P2) — the three bound agents carry theirs.
    texts = {row.get("agent_key"): row for row in role_text.get("agents", [])}
    for key in ("cap.project_management.select_type", "cap.kanban_coach.handle_error.v2", "sre"):
        agent = texts.get(key)
        if agent is None or not (agent.get("role_text") or "").strip():
            errors.append(f"role-text.json: {key} carries no role text")
    sre_agent_id = (texts.get("sre") or {}).get("agent_id")

    # The drill half (AGWIRE.3.3): one granted, enabled, agent-targeted binding whose resolved
    # set is the declaration's.
    drills = {row.get("agent_key"): row for row in role_text.get("grants", [])}
    drill = drills.get("sre")
    if drill is None:
        errors.append("role-text.json: the drill recorded no sre grant")
    else:
        if drill.get("toolkit_key") != sre_grant.get("toolkit_key"):
            errors.append("role-text.json: the drill's toolkit differs from the declaration")
        if drill.get("effect_ceiling") != sre_grant.get("effect_ceiling"):
            errors.append("role-text.json: the drill's ceiling differs from the declaration")
        if sorted(drill.get("resolved_tools") or []) != expected:
            errors.append(
                f"role-text.json: the drill resolves {drill.get('resolved_tools')}, "
                f"the declaration expects {expected}"
            )
        if drill.get("enabled") is not True:
            errors.append("role-text.json: the drill's binding is not enabled")
        if drill.get("agent_id") != sre_agent_id:
            errors.append("role-text.json: the drill's binding targets another agent")

    # The live act (AGWIRE.3.2): the new release, the activated binding, the human approval,
    # the retired predecessor, the agent-targeted tool binding and the run's tool call.
    release = grant.get("release") or {}
    release_grants = release.get("grants") or []
    if sorted(row.get("op") for row in release_grants) != sorted(CANONICAL):
        errors.append(
            f"grant.json: the release grants {sorted(row.get('op') for row in release_grants)} "
            f"are not the five canonical reads {sorted(CANONICAL)}"
        )
    for row in release_grants:
        if row.get("max_side_effect") != "read":
            errors.append(f"grant.json: grant {row.get('op')} is not read-only")

    binding = grant.get("binding") or {}
    if binding.get("status") != "active":
        errors.append(f"grant.json: the binding is {binding.get('status')!r}, not active")
    if binding.get("capability_agent_id") != sre_agent_id:
        errors.append("grant.json: the binding does not execute the sre agent")
    if binding.get("release_id") != release.get("id"):
        errors.append("grant.json: the binding does not pin the new release")
    if binding.get("meta_role") != "ops":
        errors.append(f"grant.json: the binding's meta_role is {binding.get('meta_role')!r}, not ops")

    approval = grant.get("approval") or {}
    if approval.get("decision") != "approve":
        errors.append("grant.json: the binding gate was not approved")
    if approval.get("actor_kind") != "user":
        errors.append("grant.json: the approver is not a human actor")
    if approval.get("requested_by") and approval.get("requested_by") == approval.get("decided_by"):
        errors.append("grant.json: the approver is the requester")

    retired = grant.get("retired_binding") or {}
    if retired.get("status") != "retired":
        errors.append("grant.json: the superseded sre binding is not recorded retired")

    tool_binding = grant.get("tool_binding") or {}
    if tool_binding.get("capability_agent_id") != sre_agent_id:
        errors.append("grant.json: the tool binding targets another agent")
    if tool_binding.get("toolkit_key") != "ops":
        errors.append("grant.json: the tool binding names another toolkit")
    if tool_binding.get("effect_ceiling") != "read":
        errors.append("grant.json: the tool binding's ceiling is not read")
    if tool_binding.get("enabled") is not True:
        errors.append("grant.json: the tool binding is not enabled")
    if sorted(tool_binding.get("resolved_tools") or []) != expected:
        errors.append(
            f"grant.json: the tool binding resolves {tool_binding.get('resolved_tools')}, "
            f"the declaration expects {expected}"
        )

    run = grant.get("run") or {}
    if run.get("status") != "succeeded":
        errors.append(f"grant.json: the live run is {run.get('status')!r}, not succeeded")
    if run.get("capability_agent_id") != sre_agent_id:
        errors.append("grant.json: the live run does not carry the sre agent id")
    call = grant.get("tool_call") or {}
    if call.get("run_id") != run.get("id"):
        errors.append("grant.json: the tool call does not belong to the live run")
    if call.get("tool_key") not in CANONICAL:
        errors.append(f"grant.json: the tool call names {call.get('tool_key')!r}, not an ops read")
    if call.get("status") != "ok":
        errors.append(f"grant.json: the tool call is {call.get('status')!r}, not ok")

    # The live capture (P4): every live active role decided, the three bound roles live, the
    # bound meta-roles authorised, and the sre usage row showing the grant.
    for role in live.get("roles", []):
        if role.get("status") == "active" and role.get("disposition") not in DISPOSITIONS:
            errors.append(f"wiring-live.json: live active role {role.get('key')} has no disposition")
    active = {
        row.get("job_key"): row
        for row in live.get("bindings", [])
        if row.get("status") == "active"
    }
    for role in ("pm", "kanban_coach", "sre"):
        if role not in active:
            errors.append(f"wiring-live.json: {role} has no active binding")
    meta_roles = {
        row.get("meta_role")
        for row in active.values()
        if row.get("job_key") in ("pm", "kanban_coach", "sre") and row.get("meta_role")
    }
    for meta_role in sorted(meta_roles):
        if (live.get("authorities") or {}).get(meta_role, 0) <= 0:
            errors.append(f"wiring-live.json: meta-role {meta_role} holds no authority rows")
    usage = [row for row in live.get("usage", []) if row.get("agent_id") == sre_agent_id]
    if not usage:
        errors.append("wiring-live.json: no usage row for the sre agent")
    else:
        row = usage[0]
        # `bound_tools` counts the agent's enabled tool_binding grants (one toolkit grant), not
        # the number of tool keys it resolves; the five-key set is asserted from grant.json.
        if (row.get("bound_tools") or 0) < 1:
            errors.append("wiring-live.json: the sre usage row shows no bound tool grant")
        if not row.get("principal_subject"):
            errors.append("wiring-live.json: the sre usage row carries no principal")

    # The inherited bcm wire: retired, or the one recorded exception with its reason.
    if bcm.get("status_after") not in ("retired", "recorded-exception"):
        errors.append(
            f"bcm-wire.json: status_after is {bcm.get('status_after')!r}, "
            "neither retired nor a recorded exception"
        )
    if bcm.get("status_after") == "recorded-exception" and not (bcm.get("reason") or "").strip():
        errors.append("bcm-wire.json: the exception carries no reason")

    return errors


def selftest(evidence: Path) -> None:
    with tempfile.TemporaryDirectory(prefix="agent-wiring-test.") as tmp:
        missing = Path(tmp) / "missing"
        shutil.copytree(evidence, missing)
        (missing / "grant.json").unlink()
        if not collect(missing):
            print("FAIL: selftest — a missing grant.json stayed green", file=sys.stderr)
            raise SystemExit(1)
        contradicting = Path(tmp) / "contradicting"
        shutil.copytree(evidence, contradicting)
        doc = json.loads((contradicting / "grant.json").read_text(encoding="utf-8"))
        doc["tool_binding"]["effect_ceiling"] = "write"
        (contradicting / "grant.json").write_text(json.dumps(doc), encoding="utf-8")
        if not collect(contradicting):
            print("FAIL: selftest — a contradicting ceiling stayed green", file=sys.stderr)
            raise SystemExit(1)
    print("OK: selftest — both negative arms red, the committed receipts read")


def live1_errors(evidence: Path) -> list[str]:
    """LIVE.1 (#2785): the committed live wiring receipts record the full coding wiring."""
    errors: list[str] = []
    role_text = load(evidence / "role-text.json")
    if not isinstance(role_text, dict):
        return ["LIVE.1: role-text.json is missing"]
    agents = role_text.get("agents") or []
    if len(agents) != 3 or any(not (row.get("role_text") or "").strip() for row in agents):
        errors.append(f"LIVE.1: role-text.json carries {len(agents)} role texts, expected 3")
    process_agents = role_text.get("process_agents") or []
    if len(process_agents) != 38:
        errors.append(
            f"LIVE.1: role-text.json records {len(process_agents)} process agents, expected 38"
        )
    grants = role_text.get("grants") or []
    coding = [row for row in grants if row.get("toolkit_key") == "coding"]
    if len(grants) != 39 or len(coding) != 38:
        errors.append(
            f"LIVE.1: role-text.json records {len(grants)} grants ({len(coding)} coding), "
            "expected 39 (38 coding)"
        )
    toolkit = load(Path("seed/toolkits/coding.json")) or {}
    tools = sorted(tool.get("key") for tool in toolkit.get("tools", []))
    if not tools:
        errors.append("LIVE.1: seed/toolkits/coding.json declares no tools")
    for row in coding:
        if row.get("toolkit_version") != 6 or row.get("enabled") is not True:
            errors.append(
                f"LIVE.1: grant {row.get('agent_key')} is not an enabled coding toolkit v6 binding"
            )
        if sorted(row.get("resolved_tools") or []) != tools:
            errors.append(
                f"LIVE.1: grant {row.get('agent_key')} resolves "
                f"{len(row.get('resolved_tools') or [])} tools, expected the "
                f"{len(tools)}-tool coding toolkit"
            )
    return errors


evidence = Path(os.environ["EVIDENCE_DIR"])
errors = collect(evidence)
if errors:
    for error in errors:
        print(f"FAIL: {error}", file=sys.stderr)
    raise SystemExit(1)
live1 = live1_errors(evidence)
if live1:
    for error in live1:
        print(f"FAIL: {error}", file=sys.stderr)
    raise SystemExit(1)
print("OK: the wiring receipts are present and agree with the declarations")
print(
    "ok: LIVE.1 the live wiring receipts record 3 role texts, 38 process agents and "
    "39 grants (38 coding toolkit v6 bindings)"
)
if os.environ.get("SELFTEST") == "1":
    selftest(evidence)
PY
