#!/usr/bin/env bash
# conveyor#1609 — the coach-run proof: the inference refusal class and the lawful coach-run path.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=AGINF.1  the inference refusal is classified from the recorded live receipt set: the
#                    endpoint is the internal inference-router, the credential was present, both
#                    refusal statuses were observed, the cause is a named class, the upstream body
#                    is unrecoverable, the class recurrence is recorded, and the receipt names the
#                    40-hex deployed commit.
#   @verify=AGINF.2  the coach run took the lawful path: the published v2 error-handling process
#                    triaged the interrupted card through the agent step and computed the remedy,
#                    the coach card was created, the run succeeded on inputs that carried the
#                    interrupted card, every inference call is recorded `ok` (the ledger's 2xx)
#                    on that run, and the
#                    triage is a closed-set class with a confidence, a narrative and a state.
#
# The live measurement that recorded the receipts is on the issue; this test reads the committed
# evidence under docs/evidence/coach-run-proof/ and asserts over it.  It never touches the network.
#
# Usage: bash scripts/ci/tests/coach_run_proof.sh
#   EVIDENCE_DIR  overrides the evidence directory (relative values resolve against the repo root).
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

evidence="${EVIDENCE_DIR:-docs/evidence/coach-run-proof}"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

"$py" -I - "$evidence" <<'PY'
import json
import re
import sys
from pathlib import Path

base = Path(sys.argv[1])

CAUSES = {"configuration", "entitlement", "request_shape"}
TRIAGE_CLASSES = {"transient", "conveyor_defect", "job_defect", "project_decision", "external"}


def load(name):
    path = base / name
    assert path.is_file(), f"missing evidence: {path}"
    return json.loads(path.read_text(encoding="utf-8"))


def is_int(value):
    return isinstance(value, int) and not isinstance(value, bool)


# --- AGINF.1: the inference refusal is classified, not guessed -------------------------------

summary = load("summary.json")
assert isinstance(summary, dict), "summary.json is not an object"
assert isinstance(summary.get("recorded_at"), str) and summary["recorded_at"].strip(), \
    "summary.recorded_at is empty"
assert summary.get("tenant") == "nonagentic", summary.get("tenant")
sha = summary.get("deployed_git_sha")
assert isinstance(sha, str) and re.fullmatch(r"[0-9a-f]{40}", sha), f"deployed_git_sha: {sha!r}"

refusal = summary.get("refusal")
assert isinstance(refusal, dict), "summary.refusal is not an object"
assert "inference-router" in str(refusal.get("endpoint")), refusal.get("endpoint")
assert refusal.get("credential_present") is True, "the credential was not present"
counts = refusal.get("status_counts")
assert isinstance(counts, dict), "refusal.status_counts is not an object"
for code in ("400", "401"):
    seen = counts.get(code)
    assert is_int(seen) and seen > 0, f"status_counts[{code}]={seen!r}"
assert refusal.get("cause") in CAUSES, refusal.get("cause")
assert refusal.get("upstream_body") == "unrecoverable", refusal.get("upstream_body")
assert isinstance(refusal.get("class_recurred"), bool), refusal.get("class_recurred")
assert isinstance(summary.get("scenarios"), dict), "summary.scenarios is not an object"

# --- AGINF.2: the coach run took the lawful path ----------------------------------------------

process = load("process.json")
assert isinstance(process, dict), "process.json is not an object"
version = process.get("version")
assert is_int(version) and version >= 2, f"process.version: {version!r}"
assert process.get("status") == "published", process.get("status")
assert process.get("key") == "cap.kanban_coach.handle_error.v2", process.get("key")
assert isinstance(process.get("content_hash"), str) and process["content_hash"].strip(), \
    "process.content_hash is empty"

steps = process.get("steps")
assert isinstance(steps, list) and len(steps) >= 2, "process.steps needs two steps"
triage_step, remedy_step = steps[0], steps[1]
assert triage_step.get("position") == 1, triage_step.get("position")
assert triage_step.get("kind") == "agent", triage_step.get("kind")
assert triage_step.get("action") == "agent.run", triage_step.get("action")
assert triage_step.get("sop_key") == "cap.kanban_coach.handle_error.v2.triage.sop", \
    triage_step.get("sop_key")
assert "interrupted_card_id" in (triage_step.get("input_fields") or []), \
    triage_step.get("input_fields")
assert remedy_step.get("position") == 2, remedy_step.get("position")
assert remedy_step.get("kind") == "computed", remedy_step.get("kind")
assert remedy_step.get("action") == "coach.remedy", remedy_step.get("action")
assert remedy_step.get("sop_key") == "cap.kanban_coach.handle_error.v2.remedy.sop", \
    remedy_step.get("sop_key")

interrupt = load("interrupt.json")
assert isinstance(interrupt, dict), "interrupt.json is not an object"
assert interrupt.get("created") is True, "the coach card was not created"
for field in ("interruption_id", "coach_card_id", "coach_run_id"):
    value = interrupt.get(field)
    assert isinstance(value, str) and value.strip(), f"interrupt.{field}: {value!r}"

run = load("run.json")
assert isinstance(run, dict), "run.json is not an object"
assert run.get("status") == "succeeded", run.get("status")
assert run.get("inputs_had_interrupted_card") is True, \
    "the run did not carry the interrupted card"
run_id = run.get("run_id")
assert isinstance(run_id, str) and run_id.strip(), f"run.run_id: {run_id!r}"

calls = load("inference.json")
assert isinstance(calls, list) and calls, "inference.json carries no rows"
for row in calls:
    assert isinstance(row, dict), "an inference row is not an object"
    # The ledger records the call's outcome, not an HTTP status: `ok` is its 2xx record.
    assert row.get("outcome") == "ok", (row.get("id"), row.get("outcome"))
    assert isinstance(row.get("served_model"), str) and row["served_model"].strip(), \
        (row.get("id"), row.get("served_model"))
    assert is_int(row.get("latency_ms")) and row["latency_ms"] > 0, (row.get("id"), row.get("latency_ms"))
    assert row.get("run_id") == run_id, (row.get("id"), row.get("run_id"))

triage = load("triage.json")
assert isinstance(triage, dict), "triage.json is not an object"
assert triage.get("triage_class") in TRIAGE_CLASSES, triage.get("triage_class")
confidence = triage.get("confidence")
assert isinstance(confidence, (int, float)) and not isinstance(confidence, bool), \
    f"triage.confidence: {confidence!r}"
assert 0 <= confidence <= 1, confidence
assert isinstance(triage.get("narrative"), str) and triage["narrative"].strip(), \
    "triage.narrative is empty"
assert isinstance(triage.get("state"), str) and triage["state"].strip(), \
    f"triage.state: {triage.get('state')!r}"

# The judge's verdict and the seed summary are part of the receipt set; each must parse as an
# object even though the proof above does not read a field from them.
verdict = load("verdict.json")
assert isinstance(verdict, dict), "verdict.json is not an object"
seed = load("seed.json")
assert isinstance(seed, dict), "seed.json is not an object"

print(
    f"coach-run proof: refusal cause={refusal['cause']} "
    f"400={counts['400']} 401={counts['401']} recurred={refusal['class_recurred']}; "
    f"process v{version} ({len(steps)} steps); run {run_id} with {len(calls)} ok inference calls; "
    f"triage {triage['triage_class']} @ {confidence}"
)
PY
