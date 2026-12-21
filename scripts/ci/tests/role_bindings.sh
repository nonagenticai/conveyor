#!/usr/bin/env bash
# conveyor#1607 — pm, kanban_coach and sre bound to releases, and an unbound action refused.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=AGROLE.3.1  three active role bindings, one per pm/kanban_coach/sre, each bound to a
#                       release whose executor kind matches; pm and kanban_coach bind to a
#                       process, sre to the operations capability agent; every role binding has
#                       the approver's decision.
#   @verify=AGROLE.4.1  the probe SOP and process were published when the run executed (and are
#                       retired after the receipt), the probe binding is retired, and the
#                       attempted projects.create is refused 403 job_authority_forbidden with no
#                       project created.
#
# The receipts were recorded on the live deployment; this test reads the committed evidence and
# makes no network call.
#
# Usage: bash scripts/ci/tests/role_bindings.sh
#   EVIDENCE_DIR=<dir>  read the evidence from <dir> (default docs/evidence/role-bindings,
#                       relative to the repository root)
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

evidence_dir="${EVIDENCE_DIR:-docs/evidence/role-bindings}"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

"$py" -I - "$evidence_dir" <<'PY'
import json
import re
import sys
import uuid
from pathlib import Path

base = Path(sys.argv[1])
assert base.is_dir(), f"evidence directory not found: {base}"


def load(name):
    path = base / name
    assert path.is_file(), f"missing evidence file: {path}"
    return json.loads(path.read_text(encoding="utf-8"))


def is_uuid(value):
    if not isinstance(value, str):
        return False
    try:
        uuid.UUID(value)
    except ValueError:
        return False
    return True


def is_str(value):
    return isinstance(value, str) and bool(value)


HEX64 = re.compile(r"[0-9a-fA-F]{64}")
HEX40 = re.compile(r"[0-9a-fA-F]{40}")
ROLES = {"pm", "kanban_coach", "sre"}
META_ROLE = {"pm": "pm", "kanban_coach": "coach", "sre": "ops"}

# ---------------------------------------------------------------------------------------------
# AGROLE.3.1 — the three roles are bound, released and approved.

definitions = load("definitions.json")
assert isinstance(definitions, list) and len(definitions) == 3, "definitions.json is not 3 rows"
definition = {}
for row in definitions:
    definition[row["job_key"]] = row
assert set(definition) == ROLES, sorted(definition)
for job_key, row in definition.items():
    assert isinstance(row["version"], int) and row["version"] >= 2, f"{job_key}: version < 2"
    assert row["limits_object"] is True, f"{job_key}: limits_object is not true"
    assert row["grants_typed"] is True, f"{job_key}: grants_typed is not true"
    assert row["prompt_recipe"] == "agent@1", f"{job_key}: prompt recipe"
    assert row["procedure_ref"] is None or isinstance(row["procedure_ref"], str), job_key
    assert is_str(row["executor_kind"]), f"{job_key}: executor_kind"

bindings = load("bindings.json")
roles = bindings["roles"]
assert isinstance(roles, list) and len(roles) == 3, "bindings.json does not hold 3 role bindings"
role = {}
for row in roles:
    job_key = row["job_key"]
    assert job_key in ROLES, f"unknown role binding: {job_key}"
    assert job_key not in role, f"duplicate role binding: {job_key}"
    role[job_key] = row
assert set(role) == ROLES, sorted(role)

releases = load("releases.json")
assert isinstance(releases, list) and len(releases) == 3, "releases.json is not 3 rows"
release = {}
for row in releases:
    release_id = row["release_id"]
    assert is_uuid(release_id), f"release_id is not a uuid: {release_id}"
    assert release_id not in release, f"release repeated: {release_id}"
    assert isinstance(row["release_hash"], str) and HEX64.fullmatch(row["release_hash"]), (
        f"{release_id}: release_hash is not 64-hex")
    assert is_str(row["model_ref"]), f"{release_id}: model_ref is empty"
    assert row["prompt_recipe"] == "agent@1", f"{release_id}: prompt recipe"
    assert row["procedure_ref"] is None or isinstance(row["procedure_ref"], str), release_id
    assert is_str(row["executor_kind"]), f"{release_id}: executor_kind"
    release[release_id] = row

procedure_refs = {}
for row in releases:
    job_key = row["job_key"]
    assert job_key in ROLES, f"release for unknown job_key: {job_key}"
    assert job_key not in procedure_refs, f"release repeated for job_key: {job_key}"
    procedure_refs[job_key] = row["procedure_ref"]
assert set(procedure_refs) == ROLES, sorted(procedure_refs)
assert procedure_refs == {
    "pm": "cap.project_management.select_type.sop",
    "kanban_coach": "cap.kanban_coach.handle_error.v2.triage.sop",
    "sre": None,
}, procedure_refs

for job_key, row in role.items():
    assert row["status"] == "active", f"{job_key}: binding is not active"
    assert is_uuid(row["binding_id"]), f"{job_key}: binding_id is not a uuid"
    assert is_uuid(row["release_id"]), f"{job_key}: release_id is not a uuid"
    assert row["meta_role"] == META_ROLE[job_key], f"{job_key}: meta_role"
    assert row["release_id"] in release, f"{job_key}: release_id is not in releases.json"
    assert release[row["release_id"]]["executor_kind"] == row["executor_kind"], (
        f"{job_key}: release and binding executor kinds differ")

for job_key in ("pm", "kanban_coach"):
    assert is_uuid(role[job_key]["process_id"]), f"{job_key}: process_id is not a uuid"
assert is_uuid(role["sre"]["capability_agent_id"]), "sre: capability_agent_id is not a uuid"

agent = load("agent.json")
assert agent["key"] == "sre", agent["key"]
assert agent["capability"] == "operations", agent["capability"]
assert agent["status"] == "active", "the sre capability agent is not active"
assert is_str(agent["model_ref"]), "the sre capability agent has no model_ref"
assert role["sre"]["capability_agent_id"] == agent["id"], (
    "the sre binding does not pin the capability agent the receipt describes")

approvals = load("approvals.json")
assert isinstance(approvals, list) and len(approvals) == 4, "approvals.json is not 4 rows"
approved = {}
for row in approvals:
    assert is_uuid(row["approval_id"]), "approval_id is not a uuid"
    assert is_uuid(row["binding_id"]), "an approval binding_id is not a uuid"
    assert row["decision"] == "approve", f"approval is not approve: {row['approval_id']}"
    assert row["decided_by"] == "conveyor-approver", (
        f"approval decided_by: {row['decided_by']}")
    assert row["decided_actor_kind"] == "human", (
        f"approval decided_actor_kind: {row['decided_actor_kind']}")
    assert row["binding_id"] not in approved, "a binding is approved twice"
    approved[row["binding_id"]] = row
for job_key, row in role.items():
    assert row["binding_id"] in approved, f"AGROLE.3.1: {job_key} binding has no approval"

# ---------------------------------------------------------------------------------------------
# AGROLE.4.1 — the unbound action is refused and nothing is created.

probe_binding = bindings["probe"]
assert probe_binding["status"] == "retired", "the probe binding is not retired"
assert is_uuid(probe_binding["binding_id"]), "probe binding_id is not a uuid"
assert is_uuid(probe_binding["process_id"]), "probe process_id is not a uuid"

probe = load("probe.json")
assert probe["sop_key"] == "role_authority_probe.sop", probe["sop_key"]
# The probe is published to run and retired after the receipt; both states are lawful, but the
# run cannot have executed on an unpublished artefact, so the record must say it was published.
assert probe["sop_status"] in ("published", "retired"), probe["sop_status"]
assert probe.get("sop_published_at_run") is True, "the probe SOP was not published at run time"
assert probe["process_key"] == "role_authority_probe", probe["process_key"]
assert probe["process_status"] in ("published", "retired"), probe["process_status"]
assert probe.get("process_published_at_run") is True, "the probe process was not published at run time"
assert is_uuid(probe["run_id"]), "probe run_id is not a uuid"
assert probe["run_status"] == "failed", f"the probe run is {probe['run_status']}"
assert probe["refusal_status"] == 403, f"refusal status {probe['refusal_status']}"
assert probe["refusal_code"] == "job_authority_forbidden", probe["refusal_code"]
assert probe["action"] == "projects.create", probe["action"]
assert probe["projects_created"] == 0, f"the probe created {probe['projects_created']} projects"
assert isinstance(probe["project_count_before"], int), "project_count_before is not an int"
assert probe["project_count_before"] == probe["project_count_after"], "the project count changed"
assert probe_binding["binding_id"] in approved, "AGROLE.4.1: probe binding has no approval"
expected_bindings = {row["binding_id"] for row in roles} | {probe_binding["binding_id"]}
assert set(approved) == expected_bindings, "approvals do not cover exactly the four bindings"

# ---------------------------------------------------------------------------------------------
# The authority matrix the bindings were granted from.

authorities = load("authorities.json")
assert isinstance(authorities, list) and authorities, "authorities.json is empty"
matrix = {}
for row in authorities:
    assert row["allowed"] is True, f"{row['meta_role']}/{row['action']} is not allowed"
    assert is_str(row["updated_by"]), f"{row['meta_role']}/{row['action']}: updated_by"
    matrix[(row["meta_role"], row["action"])] = row
expected_authorities = {
    ("pm", "projects.create"),
    ("pm", "projects.baseline"),
    ("pm", "wbs.update"),
    ("pm", "approvals.request"),
    ("coach", "cards.create"),
    ("coach", "cards.move"),
    ("coach", "coach.triage"),
    ("coach", "coach.remedy"),
    ("ops", "ops.incident"),
    ("ops", "ops.triage"),
    ("ops", "ops.mitigate"),
    ("ops", "ops.k8s_restart"),
    ("ops", "ops.k8s_scale"),
    ("ops", "ops.k8s_rollback"),
    ("ops", "ops.k8s_flag_flip"),
    ("ops", "ops.postmortem"),
    ("ops", "ops.resolve"),
}
assert set(matrix) == expected_authorities, (
    f"authority matrix mismatch: missing={sorted(expected_authorities - set(matrix))} "
    f"extra={sorted(set(matrix) - expected_authorities)}")

# ---------------------------------------------------------------------------------------------
# The receipt's own identity.

summary = load("summary.json")
assert is_str(summary.get("recorded_at")), "summary recorded_at is missing"
assert isinstance(summary.get("deployed_git_sha"), str) and HEX40.fullmatch(
    summary["deployed_git_sha"]), "summary deployed_git_sha is not 40-hex"
assert is_str(summary.get("tenant")), "summary tenant is missing"
assert isinstance(summary.get("scenarios"), dict), "summary scenarios is not an object"

print(f"role bindings: {len(role)} active roles, {len(release)} releases, "
      f"{len(approved)} approver decisions, {len(authorities)} authority rows; "
      f"probe refused {probe['refusal_status']} {probe['refusal_code']} with "
      f"{probe['projects_created']} projects created")
PY
