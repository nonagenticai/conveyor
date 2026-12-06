#!/usr/bin/env bash
# conveyor#1661 — the merged coach seed is proven on a fresh tenant.
#
# The unit's scenario and where this test witnesses it:
#   @verify=SEEDPROOF.1  a scratch tenant with no coach v2 process applies the repository's
#                        process catalogue: the coach v2 process is created and published from
#                        the seed, its two steps name the triage and remedy SOPs the seed
#                        carries, and one coach interruption on a failed run reaches succeeded
#                        there.
#
# The receipt was recorded on the live deployment against a scratch tenant; this test reads the
# committed evidence and makes no network call.
#
# Usage: bash scripts/ci/tests/seed_proof.sh [evidence-dir]
#   evidence-dir  the receipt directory (default: the newest directory under
#                 docs/evidence/seedproof, relative to the repository root)
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

if [[ $# -gt 0 ]]; then
  evidence_dir="$1"
else
  shopt -s nullglob
  candidates=(docs/evidence/seedproof/*/)
  shopt -u nullglob
  if [[ ${#candidates[@]} -eq 0 ]]; then
    echo "seed proof: no receipt under docs/evidence/seedproof/" >&2
    exit 1
  fi
  evidence_dir="$(printf '%s\n' "${candidates[@]}" | sort | tail -n 1)"
fi

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

"$py" -I - "$evidence_dir" <<'PY'
import json
import re
import sys
from pathlib import Path

base = Path(sys.argv[1])
assert base.is_dir(), f"evidence directory not found: {base}"


def load(name):
    path = base / name
    assert path.is_file(), f"missing evidence file: {path}"
    return json.loads(path.read_text(encoding="utf-8"))


def is_str(value):
    return isinstance(value, str) and bool(value)


def is_pos_int(value):
    return isinstance(value, int) and not isinstance(value, bool) and value > 0


HEX40 = re.compile(r"[0-9a-fA-F]{40}")
PROCESS_KEY = "cap.kanban_coach.handle_error.v2"
TRIAGE_SOP = "cap.kanban_coach.handle_error.v2.triage.sop"
REMEDY_SOP = "cap.kanban_coach.handle_error.v2.remedy.sop"
TRIAGE_CLASSES = {"transient", "conveyor_defect", "job_defect", "project_decision", "external"}

# ---------------------------------------------------------------------------------------------
# Every receipt file exists and parses.

names = [
    "seed.json",
    "licence.json",
    "install.json",
    "process.json",
    "sops.json",
    "interrupt.json",
    "run.json",
    "inference.json",
    "triage.json",
    "failing_run.json",
    "cleanup.json",
    "verdict.json",
    "summary.json",
]
receipt = {name: load(name) for name in names}

# ---------------------------------------------------------------------------------------------
# The receipt names the seed it applied: the pod's commit and the merged commit.

seed = receipt["seed.json"]
for field in ("pod_git_sha", "merge_sha"):
    value = seed.get(field)
    assert isinstance(value, str) and HEX40.fullmatch(value), f"seed {field} is not 40-hex: {value}"
assert seed.get("seed_contains_coach_v2") is True, "the applied seed does not contain coach v2"

# ---------------------------------------------------------------------------------------------
# The coach v2 process was created and published from the seed, with the seed's two SOPs.

process = receipt["process.json"]
assert process.get("key") == PROCESS_KEY, process.get("key")
assert process.get("status") == "published", f"the coach v2 process is {process.get('status')}"
steps = process.get("steps")
assert isinstance(steps, list) and len(steps) == 2, "the coach v2 process does not hold two steps"


def sop_ref(step):
    # The landed receipts spell the SOP key `sop_key`; accept the shorter name too.
    return step.get("sop", step.get("sop_key"))


by_position = {}
for step in steps:
    position = step.get("position")
    assert position in (1, 2), f"unexpected step position: {position}"
    assert position not in by_position, f"step position repeated: {position}"
    by_position[position] = step
assert sorted(by_position) == [1, 2], sorted(by_position)

triage_step = by_position[1]
assert triage_step.get("kind") == "agent", triage_step.get("kind")
assert triage_step.get("action") == "agent.run", triage_step.get("action")
assert sop_ref(triage_step) == TRIAGE_SOP, sop_ref(triage_step)
remedy_step = by_position[2]
assert remedy_step.get("kind") == "computed", remedy_step.get("kind")
assert remedy_step.get("action") == "coach.remedy", remedy_step.get("action")
assert sop_ref(remedy_step) == REMEDY_SOP, sop_ref(remedy_step)

# ---------------------------------------------------------------------------------------------
# Both seed SOPs are published, with a version.

sops = receipt["sops.json"]
if isinstance(sops, dict) and isinstance(sops.get("sops"), list):
    sops = sops["sops"]
if isinstance(sops, list):
    sops = {row["key"]: row for row in sops}
assert isinstance(sops, dict), "sops.json is not a keyed collection"
for key in (TRIAGE_SOP, REMEDY_SOP):
    assert key in sops, f"{key} is missing from sops.json"
    row = sops[key]
    assert isinstance(row, dict), f"{key}: sops.json entry is not an object"
    assert row.get("status") == "published", f"{key}: {row.get('status')}"
    assert is_pos_int(row.get("version")), f"{key}: version is not a positive integer"

# ---------------------------------------------------------------------------------------------
# One coach run on a failed run reached succeeded, and every inference call succeeded.

run = receipt["run.json"]
run_id = run.get("run_id", run.get("id"))
assert is_str(run_id), "run.json carries no run id"
assert run.get("status") == "succeeded", f"the coach run is {run.get('status')}"

calls = receipt["inference.json"]
if isinstance(calls, dict):
    calls = calls.get("calls")
assert isinstance(calls, list) and calls, "inference.json is empty"
for call in calls:
    assert call.get("outcome") == "ok", f"inference call {call.get('id')}: {call.get('outcome')}"
    assert call.get("run_id") == run_id, (
        f"inference call {call.get('id')} belongs to {call.get('run_id')}, not {run_id}")

# ---------------------------------------------------------------------------------------------
# The triage names one closed class, its confidence and its narrative.

triage = receipt["triage.json"]
assert triage.get("triage_class") in TRIAGE_CLASSES, triage.get("triage_class")
confidence = triage.get("confidence")
assert (isinstance(confidence, (int, float)) and not isinstance(confidence, bool)
        and 0 <= confidence <= 1), f"confidence is not in [0,1]: {confidence}"
assert is_str(triage.get("narrative")), "the triage narrative is empty"

# ---------------------------------------------------------------------------------------------
# The run that triggered the coach failed; the tenant was installed and cleaned up.

assert receipt["failing_run.json"].get("status") == "failed", (
    f"the failing run is {receipt['failing_run.json'].get('status')}")

licence = receipt["licence.json"]
assert licence.get("plan") == "standard", licence.get("plan")
assert licence.get("tenant_name") == f"{receipt['install.json'].get('slug')}-conveyor", licence.get("tenant_name")
cleanup = licence.get("cleanup")
assert isinstance(cleanup, dict) and cleanup.get("licence_revoked") is True, (
    "the licence was not revoked")

# ---------------------------------------------------------------------------------------------
# The verdict and the summary.

verdict = receipt["verdict.json"]
assert verdict.get("scenario") == "SEEDPROOF.1", verdict.get("scenario")
assert verdict.get("result") == "PASS", verdict.get("result")

summary = receipt["summary.json"]
assert is_str(summary.get("sentence")), "the summary sentence is empty"

print(f"ok seedproof: {len(names)} receipt files parsed; {PROCESS_KEY} published from the seed "
      f"with 2 steps on {TRIAGE_SOP} and {REMEDY_SOP}; run {run_id} succeeded on a failed run "
      f"with {len(calls)} inference calls ok; triage {triage['triage_class']} "
      f"{confidence}; verdict SEEDPROOF.1 PASS")
PY
