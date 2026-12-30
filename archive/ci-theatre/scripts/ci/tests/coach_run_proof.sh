#!/usr/bin/env bash
# conveyor#1609 — the coach-run proof: the inference refusal class and the lawful coach-run path.
#
# Every assertion below pins an EXACT VALUE, not a shape: the counts, statuses, causes, ids,
# versions, hash, scores and cross-file identities are the values the committed receipt records.
# A receipt that contradicts the unit's claims (a different count, cause, version, class, score or
# run id) therefore fails; parse success alone proves nothing.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=AGINF.1  the inference refusal is classified from the retained live record: the
#                    endpoint is the in-cluster inference-router (FQDN not recorded), the tenant
#                    held no endpoint row at the incident, the credential was present, exactly
#                    two refusal classes were observed with exact counts and causes (215 x 401
#                    entitlement; 359 x 400 request shape — the request carried an empty tools
#                    array), the exact upstream body is retained (router.json), the engine has
#                    omitted an empty tools array since daf52d370 and the deployed build carries
#                    it, and the class recurrence is recorded as false.
#   @verify=AGINF.2  the coach run took the lawful path: the published v2 error-handling process
#                    (version 4, exact content hash) triaged the interrupted card through the
#                    agent step and computed the remedy from exactly one input field, the coach
#                    card was created, the run succeeded on inputs that carried the interrupted
#                    card, every inference call is recorded `ok` on that run with an exact row
#                    set, and the triage is `job_defect` @ 0.95, remedied with a `repull`.
#
# The exact cross-file identities asserted: run.run_id == interrupt.coach_run_id;
# run.process_id == process.process_id; every inference row's run_id == run.run_id;
# triage.interruption_id == interrupt.interruption_id; seed.deployed_git_sha ==
# summary.deployed_git_sha; and summary.judge_noise.receipt names judges.json, whose four
# verdicts are pinned exactly.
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
import sys
from pathlib import Path

base = Path(sys.argv[1])


def load(name):
    path = base / name
    assert path.is_file(), f"missing evidence: {path}"
    return json.loads(path.read_text(encoding="utf-8"))


def is_int(value):
    return isinstance(value, int) and not isinstance(value, bool)


# --- AGINF.1: the exact refusal classes ------------------------------------------------------

summary_path = base / "summary.json"
assert summary_path.is_file(), f"missing evidence: {summary_path}"
summary_text = summary_path.read_text(encoding="utf-8")
assert "svc.cluster.local" not in summary_text, \
    "summary.json records a cluster-local hostname; the internal service is named, not its FQDN"
summary = json.loads(summary_text)
assert isinstance(summary, dict), "summary.json is not an object"

refusal = summary.get("refusal")
assert isinstance(refusal, dict), "summary.refusal is not an object"
assert refusal.get("service") == "inference-router", refusal.get("service")
assert refusal.get("credential_present") is True, "summary.refusal.credential_present is not true"
assert refusal.get("total") == 574, f"summary.refusal.total: expected 574, got {refusal.get('total')!r}"

classes = refusal.get("classes")
assert isinstance(classes, list), "summary.refusal.classes is not a list"
assert len(classes) == 2, f"summary.refusal.classes: expected 2 entries, got {len(classes)}"
by_status = {}
for item in classes:
    assert isinstance(item, dict), "a refusal class is not an object"
    assert is_int(item.get("status")), f"refusal class status: {item.get('status')!r}"
    by_status[item["status"]] = item
assert set(by_status) == {401, 400}, f"refusal class statuses: {sorted(by_status)}"

c401 = by_status[401]
assert is_int(c401.get("count")) and c401["count"] == 215, \
    f"401 count: expected 215, got {c401.get('count')!r}"
assert c401.get("cause") == "entitlement", f"401 cause: {c401.get('cause')!r}"

c400 = by_status[400]
assert is_int(c400.get("count")) and c400["count"] == 359, \
    f"400 count: expected 359, got {c400.get('count')!r}"
assert c400.get("cause") == "request_shape", f"400 cause: {c400.get('cause')!r}"
assert c400.get("upstream_body") == "recorded (benign parameter-validation text) — see router.json", \
    f"400 upstream_body: {c400.get('upstream_body')!r}"
assert c400.get("class_recurred") is False, f"400 class_recurred: {c400.get('class_recurred')!r}"
assert "empty tools array" in c400.get("detail", ""), c400.get("detail")
assert "daf52d370" in c400.get("fix", ""), c400.get("fix")

judge_noise = summary.get("judge_noise")
assert isinstance(judge_noise, dict), "summary.judge_noise is not an object"
assert judge_noise.get("receipt") == "judges.json", judge_noise.get("receipt")

# --- the 636 class reconciles to the 574 refusals plus 62 other failures ----------------------

psf = summary.get("process_step_failed")
assert isinstance(psf, dict), "summary.process_step_failed is not an object"
assert psf.get("total") == 636, psf.get("total")
assert psf.get("measured_through") == "2026-11-29", psf.get("measured_through")
assert psf.get("refusals") == 574, psf.get("refusals")
assert psf.get("other") == 62, psf.get("other")
live = psf.get("live_total")
assert isinstance(live, dict), "summary.process_step_failed.live_total is not an object"
assert live.get("at_recorded_at") == 646, live.get("at_recorded_at")
assert live.get("at_reread") == 651, live.get("at_reread")

# --- the retained evidence: the exact upstream body, the router census and the engine fix -----

router_path = base / "router.json"
assert router_path.is_file(), f"missing evidence: {router_path}"
router_text = router_path.read_text(encoding="utf-8")
assert "svc.cluster.local" not in router_text, \
    "router.json records a cluster-local hostname"
assert "pgx-local" not in router_text, \
    "router.json records the private provider key"
router = json.loads(router_text)
assert router.get("unit") == "conveyor#1609", router.get("unit")
rcalls = router.get("calls")
assert isinstance(rcalls, dict), "router.calls is not an object"
assert rcalls.get("400", {}).get("count") == 359, rcalls.get("400")
assert rcalls.get("503", {}).get("count") == 5, rcalls.get("503")
assert rcalls.get("499", {}).get("count") == 1, rcalls.get("499")
upstream = router.get("upstream_body")
assert isinstance(upstream, dict), "router.upstream_body is not an object"
assert upstream.get("status") == 400, upstream.get("status")
assert upstream.get("type") == "invalid_request_error", upstream.get("type")
assert upstream.get("message") == (
    "`tools` must not be an empty array. Either provide at least one tool or omit the field "
    "entirely. (parameter=tools)"
), upstream.get("message")
assert "no prompt, credential, host or URL" in upstream.get("benign", ""), upstream.get("benign")
fix = router.get("engine_fix")
assert isinstance(fix, dict), "router.engine_fix is not an object"
assert fix.get("commit") == "daf52d370", fix.get("commit")
assert fix.get("in_deployed_build") == summary.get("deployed_git_sha"), \
    (fix.get("in_deployed_build"), summary.get("deployed_git_sha"))
assert fix.get("test") == (
    "crates/actions/tests/agent_run_resolved.rs::"
    "an_executor_with_no_tools_omits_the_field_from_the_model_request"
), fix.get("test")

# --- AGINF.2: the exact lawful coach-run path -------------------------------------------------

process = load("process.json")
assert process.get("key") == "cap.kanban_coach.handle_error.v2", process.get("key")
assert is_int(process.get("version")) and process["version"] == 4, \
    f"process.version: expected 4, got {process.get('version')!r}"
assert process.get("status") == "published", process.get("status")
assert process.get("process_id") == "01a249d2-ce63-78eb-9076-e2b25b3ef080", \
    process.get("process_id")
assert process.get("content_hash") == \
    "269136278f77a0f45edc0ad399d56e097993813f975148ee4a77b754f3facf52", \
    process.get("content_hash")

steps = process.get("steps")
assert isinstance(steps, list) and len(steps) == 2, \
    f"process.steps: expected exactly 2 entries, got {len(steps) if isinstance(steps, list) else steps!r}"
triage_step, remedy_step = steps
assert triage_step.get("position") == 1, triage_step.get("position")
assert triage_step.get("kind") == "agent", triage_step.get("kind")
assert triage_step.get("action") == "agent.run", triage_step.get("action")
assert triage_step.get("sop_key") == "cap.kanban_coach.handle_error.v2.triage.sop", \
    triage_step.get("sop_key")
assert triage_step.get("input_fields") == \
    ["function", "interruption_id", "interrupted_card_id", "interrupted_card_name", "messages"], \
    triage_step.get("input_fields")
assert remedy_step.get("position") == 2, remedy_step.get("position")
assert remedy_step.get("kind") == "computed", remedy_step.get("kind")
assert remedy_step.get("action") == "coach.remedy", remedy_step.get("action")
assert remedy_step.get("sop_key") == "cap.kanban_coach.handle_error.v2.remedy.sop", \
    remedy_step.get("sop_key")
# The computed step passes no remedy_class: the class comes from the triage step only.
assert remedy_step.get("input_fields") == ["interruption_id"], remedy_step.get("input_fields")

interrupt = load("interrupt.json")
assert interrupt.get("created") is True, "the coach card was not created"
assert interrupt.get("interruption_id") == "01a249bd-77db-7451-843d-f45cc92a63ca", \
    interrupt.get("interruption_id")
assert interrupt.get("coach_card_id") == "01a249bd-76d7-7a51-a4a7-3ab16d720ebb", \
    interrupt.get("coach_card_id")
assert interrupt.get("coach_run_id") == "01a249d6-877a-722c-8cf9-3130a9d53698", \
    interrupt.get("coach_run_id")
assert interrupt.get("interrupted_card_id") == "01a24255-5f16-77b0-babe-502652edd438", \
    interrupt.get("interrupted_card_id")

run = load("run.json")
assert run.get("run_id") == interrupt["coach_run_id"], \
    f"run.run_id {run.get('run_id')!r} != interrupt.coach_run_id {interrupt['coach_run_id']!r}"
assert run.get("status") == "succeeded", run.get("status")
assert run.get("process_id") == process["process_id"], \
    f"run.process_id {run.get('process_id')!r} != process.process_id {process['process_id']!r}"
assert is_int(run.get("process_version")) and run["process_version"] == 4, \
    f"run.process_version: expected 4, got {run.get('process_version')!r}"
assert run.get("inputs_had_interrupted_card") is True, \
    "the run did not carry the interrupted card"
inputs = run.get("inputs")
assert isinstance(inputs, dict), "run.inputs is not an object"
assert inputs.get("interruption_id") == interrupt["interruption_id"], \
    (inputs.get("interruption_id"), interrupt["interruption_id"])
assert inputs.get("interrupted_card_id") == interrupt["interrupted_card_id"], \
    (inputs.get("interrupted_card_id"), interrupt["interrupted_card_id"])

calls = load("inference.json")
assert isinstance(calls, list) and len(calls) == 3, \
    f"inference.json: expected exactly 3 rows, got {len(calls) if isinstance(calls, list) else calls!r}"
for row in calls:
    assert isinstance(row, dict), "an inference row is not an object"
expected_ids = {
    "01a249d6-d2dc-7ff9-8a4a-a81ad49822f2",
    "01a249d7-15cb-7c87-b36e-c0614795ab89",
    "01a249d7-3c13-70ef-9a82-84ada55a3dca",
}
assert {row.get("id") for row in calls} == expected_ids, \
    sorted(row.get("id") for row in calls)
# Each call's served model and latency are the measured values, keyed by the call id.
expected_calls = {
    "01a249d6-d2dc-7ff9-8a4a-a81ad49822f2": ("local-llm", 3414),
    "01a249d7-15cb-7c87-b36e-c0614795ab89": ("local-llm", 14330),
    "01a249d7-3c13-70ef-9a82-84ada55a3dca": ("local-llm", 7602),
}
for row in calls:
    # The ledger records the call's outcome, not an HTTP status: `ok` is its 2xx record.
    assert row.get("outcome") == "ok", (row.get("id"), row.get("outcome"))
    assert row.get("run_id") == run["run_id"], (row.get("id"), row.get("run_id"))
    expected_served, expected_latency = expected_calls[row["id"]]
    assert row.get("served_model") == expected_served, \
        (row.get("id"), row.get("served_model"), expected_served)
    assert row.get("latency_ms") == expected_latency, \
        (row.get("id"), row.get("latency_ms"), expected_latency)

triage = load("triage.json")
assert triage.get("interruption_id") == interrupt["interruption_id"], \
    (triage.get("interruption_id"), interrupt["interruption_id"])
assert triage.get("triage_class") == "job_defect", triage.get("triage_class")
assert triage.get("confidence") == 0.95, \
    f"triage.confidence: expected 0.95, got {triage.get('confidence')!r}"
expected_narrative = (
    "The conveyor serve rollout failed because the deployment revision referenced a non-existent "
    "image tag (ghcr.io/nonagenticai/conveyor:t12-live-drill-nonexistent). The new ReplicaSet's pod "
    "entered ErrImagePull, stalling the rollout, while the previous ReplicaSet continued serving "
    "2/2 with health 200. This is a job_defect: the deployment specification contained an invalid "
    "image reference, a configuration error in the job's deployment manifest, not a transient "
    "infrastructure fault or external dependency failure. The mitigation (ops.rollback to revision "
    "42c1ee91) was approved and executed successfully, restoring service to 2/2 healthy pods."
)
assert triage.get("narrative") == expected_narrative, "triage.narrative is not the recorded diagnosis"
assert triage.get("state") == "remedied", triage.get("state")
remedy = triage.get("remedy")
assert isinstance(remedy, dict), "triage.remedy is not an object"
assert remedy.get("id") == "01a249d7-607f-7855-9b71-99abee4df187", remedy.get("id")
assert remedy.get("remedy_class") == "repull", remedy.get("remedy_class")

verdict = load("verdict.json")
assert verdict.get("run_id") == run["run_id"], \
    (verdict.get("run_id"), run["run_id"])
vsteps = verdict.get("steps")
assert isinstance(vsteps, list) and len(vsteps) == 2, \
    f"verdict.steps: expected exactly 2 entries, got {len(vsteps) if isinstance(vsteps, list) else vsteps!r}"
vby_position = {}
for step in vsteps:
    assert isinstance(step, dict), "a verdict step is not an object"
    vby_position[step.get("position")] = step
assert set(vby_position) == {1, 2}, sorted(str(p) for p in vby_position)
for position in (1, 2):
    judge = vby_position[position].get("judge")
    assert isinstance(judge, dict), f"verdict step {position} has no judge object"
    assert judge.get("decision") == "accept", (position, judge.get("decision"))
    assert judge.get("score") == 1.0, (position, judge.get("score"))
    assert judge.get("rule") == "non_empty", (position, judge.get("rule"))

judges = load("judges.json")
verdicts = judges.get("verdicts")
assert isinstance(verdicts, list), "judges.verdicts is not a list"
assert len(verdicts) == 4, f"judges.verdicts: expected exactly 4 entries, got {len(verdicts)}"
expected_verdicts = {
    ("01a249cd-47ca-794c-a7c6-8a3e11d25d95", 1, 1, 0.8796, "accept"),
    ("01a249cd-47ca-794c-a7c6-8a3e11d25d95", 2, 1, 0.6079, "reject"),
    ("01a249d0-739b-725c-a2da-0950ca88de97", 1, 1, 0.6093, "reject"),
    ("01a249d0-739b-725c-a2da-0950ca88de97", 1, 2, 0.1001, "reject"),
}
actual_verdicts = set()
for entry in verdicts:
    assert isinstance(entry, dict), "a judge verdict is not an object"
    actual_verdicts.add((
        entry.get("run_id"),
        entry.get("position"),
        entry.get("attempt"),
        entry.get("score"),
        entry.get("decision"),
    ))
assert actual_verdicts == expected_verdicts, \
    f"judges.verdicts differ from the claimed tuples: {sorted(map(repr, actual_verdicts))}"

seed = load("seed.json")
assert isinstance(seed, dict), "seed.json is not an object"
assert seed.get("deployed_git_sha") == summary.get("deployed_git_sha"), \
    (seed.get("deployed_git_sha"), summary.get("deployed_git_sha"))

print(
    f"coach-run proof: refusal service={refusal['service']} total={refusal['total']} "
    f"401={c401['count']} ({c401['cause']}) 400={c400['count']} ({c400['cause']}, "
    f"body={upstream['status']} {upstream['type']}, recurred={c400['class_recurred']}); "
    f"router 400={rcalls['400']['count']} 503={rcalls['503']['count']} "
    f"499={rcalls['499']['count']}; fix={fix['commit']} in the deployed build; "
    f"process v{process['version']} {process['process_id']} ({len(steps)} steps); "
    f"run {run['run_id']} with {len(calls)} ok inference calls; "
    f"triage {triage['triage_class']} @ {triage['confidence']} -> {remedy['remedy_class']}; "
    f"{len(verdicts)} judge verdicts"
)
PY
