#!/usr/bin/env bash
# The trace tier's schema and control scenarios (conveyor#2580).
#
# @verify=TRACE-SCHEMA
# @verify=TRACE-CONTROLS
#
# TRACE-SCHEMA — a JSON-Lines trace is checked against a scenario's requirements by the pure
# core Lean model `proof/trace/TraceModel.lean`: a trace carrying every required event is
# accepted, while a trace missing a required event or carrying a tampered field is rejected by
# the kernel, and malformed JSONL is refused by the producer before it reaches Lean.
#
# TRACE-CONTROLS — the pilot `svc-10.2` trace recorded from the shipped board path certifies
# green; dropping the 409 refusal event or tampering a field turns the check red; and a wrong
# verify id is refused by the producer's runtime path.
#
# Lean is the authority: the script discovers a Lean binary from $LEAN, PATH, or the toolchain
# installed into proof/.elan by proof/scripts/check.sh (CI). It FAILS if none is present rather
# than skipping the kernel check.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TRACE_PY="${REPO_ROOT}/scripts/proof/trace.py"
PILOT_TRACE="${REPO_ROOT}/proof/trace/pilot/svc-10.2.jsonl"
PILOT_SCENARIO="${REPO_ROOT}/proof/trace/pilot/svc-10.2.scenario.json"
TRACE_MODEL="${REPO_ROOT}/proof/trace/TraceModel.lean"

say() { printf '== %s\n' "$*"; }
fail() { printf 'FAIL %s\n' "$*" >&2; exit 1; }

resolve_lean() {
  if [[ -n "${LEAN:-}" ]]; then
    printf '%s\n' "${LEAN}"
    return 0
  fi
  if command -v lean >/dev/null 2>&1; then
    command -v lean
    return 0
  fi
  if [[ -d "${REPO_ROOT}/proof/.elan/toolchains" ]]; then
    find "${REPO_ROOT}/proof/.elan/toolchains" -path '*/bin/lean' -type f 2>/dev/null \
      | sort | head -n 1
    return 0
  fi
  return 0
}

LEAN_BIN="$(resolve_lean)"
if [[ -z "${LEAN_BIN}" || ! -x "${LEAN_BIN}" ]]; then
  fail "no Lean binary found; set LEAN or run proof/scripts/check.sh (proof image installs proof/.elan)"
fi

TMP="$(mktemp -d "${TMPDIR:-/tmp}/conveyor-trace-test.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

trace() {
  python3 -I "${TRACE_PY}" "$@"
}

expect_lean_accept() {
  local file="$1" label="$2"
  if ! "${LEAN_BIN}" "${file}" >"${TMP}/lean.out" 2>&1; then
    cat "${TMP}/lean.out" >&2
    fail "${label}: Lean rejected a conforming source"
  fi
}

expect_lean_reject() {
  local file="$1" label="$2"
  if "${LEAN_BIN}" "${file}" >"${TMP}/lean.out" 2>&1; then
    cat "${TMP}/lean.out" >&2
    fail "${label}: Lean accepted a non-conforming source"
  fi
  if ! grep -Fq 'Tactic `decide` proved' "${TMP}/lean.out" \
    || ! grep -Fq 'is false' "${TMP}/lean.out"; then
    cat "${TMP}/lean.out" >&2
    fail "${label}: rejection was not the kernel decide false verdict"
  fi
}

expect_refused() {
  local label="$1"
  shift
  if "$@" >"${TMP}/refused.out" 2>&1; then
    cat "${TMP}/refused.out" >&2
    fail "${label}: expected a refusal, got exit 0"
  fi
}

# ── TRACE-SCHEMA ───────────────────────────────────────────────────────────────────────────

say "TRACE-SCHEMA: pilot trace facts and canonical JSON"
trace facts --trace "${PILOT_TRACE}" --scenario "${PILOT_SCENARIO}" --out "${TMP}/facts.json"
python3 -I - "${TMP}/facts.json" "${TRACE_MODEL}" "${PILOT_SCENARIO}" <<'PY'
import hashlib, json, pathlib, sys

facts = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
model_sha = hashlib.sha256(pathlib.Path(sys.argv[2]).read_bytes()).hexdigest()
scenario = json.loads(pathlib.Path(sys.argv[3]).read_text(encoding="utf-8"))
assert facts["kind"] == "trace", facts
assert facts["verify"] == "svc-10.2", facts
assert facts["model_sha256"] == model_sha, (facts["model_sha256"], model_sha)
assert facts["requirements"] == scenario["requirements"], "requirements carried verbatim"
assert [event["seq"] for event in facts["events"]] == [1, 2, 3], facts["events"]
PY
echo "PASS TRACE-SCHEMA facts"

say "TRACE-SCHEMA: clean trace accepted by pure-core Lean conforms"
trace render \
  --trace "${PILOT_TRACE}" --scenario "${PILOT_SCENARIO}" \
  --out "${TMP}/clean.lean"
expect_lean_accept "${TMP}/clean.lean" "clean trace"
trace check \
  --trace "${PILOT_TRACE}" --scenario "${PILOT_SCENARIO}" \
  --lean-cmd "${LEAN_BIN}" >/dev/null
echo "PASS TRACE-SCHEMA clean accepted"

say "TRACE-SCHEMA: requirement vocabulary on a synthetic trace"
cat >"${TMP}/synthetic.jsonl" <<'JSONL'
{"seq":1,"kind":"card.created","fields":{"card_id":"c1"}}
{"seq":2,"kind":"state","fields":{"subject":"card","before":"active","after":"active"}}
JSONL
cat >"${TMP}/synthetic.scenario.json" <<'JSON'
{
  "verify": "svc-10.2",
  "requirements": [
    {"predicate": "event_recorded", "seq": 1, "kind": "card.created"},
    {"predicate": "one_event_recorded", "kind": "card.created"},
    {"predicate": "zero_events_recorded", "kind": "card.moved"},
    {"predicate": "state_unchanged", "seq": 2, "subject": "card", "state": "active"}
  ]
}
JSON
trace render \
  --trace "${TMP}/synthetic.jsonl" --scenario "${TMP}/synthetic.scenario.json" \
  --out "${TMP}/synthetic.lean"
expect_lean_accept "${TMP}/synthetic.lean" "synthetic vocabulary trace"
echo "PASS TRACE-SCHEMA vocabulary"

say "TRACE-SCHEMA: malformed JSONL refused before Lean"
printf '{"seq":1,"kind":"request","fields":{"action":"cards.move"}}\nnot-json\n' >"${TMP}/malformed.jsonl"
expect_refused "malformed JSONL" trace facts \
  --trace "${TMP}/malformed.jsonl" --scenario "${PILOT_SCENARIO}"
echo "PASS TRACE-SCHEMA malformed refused"

say "TRACE-SCHEMA: missing required event rejected by the kernel"
grep -v '"kind":"refusal"' "${PILOT_TRACE}" >"${TMP}/missing.jsonl"
trace render \
  --trace "${TMP}/missing.jsonl" --scenario "${PILOT_SCENARIO}" \
  --out "${TMP}/missing.lean"
expect_lean_reject "${TMP}/missing.lean" "missing refusal event"
echo "PASS TRACE-SCHEMA missing event rejected"

say "TRACE-SCHEMA: tampered field rejected by the kernel"
python3 -I - "${PILOT_TRACE}" "${TMP}/tampered.jsonl" <<'PY'
import pathlib, sys
lines = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
out = []
for line in lines:
    if '"card-move-not-allowed"' in line:
        line = line.replace('"card-move-not-allowed"', '"card-move-allowed"')
    out.append(line)
pathlib.Path(sys.argv[2]).write_text("\n".join(out) + "\n", encoding="utf-8")
PY
trace render \
  --trace "${TMP}/tampered.jsonl" --scenario "${PILOT_SCENARIO}" \
  --out "${TMP}/tampered.lean"
expect_lean_reject "${TMP}/tampered.lean" "tampered refusal code"
echo "PASS TRACE-SCHEMA tampered field rejected"

say "TRACE-SCHEMA: empty requirement string arguments are refused"
cat >"${TMP}/one-event.jsonl" <<'JSONL'
{"seq":1,"kind":"request","fields":{}}
JSONL
for case in \
  'zero_events_recorded_kind|{"predicate":"zero_events_recorded","kind":""}' \
  'one_event_recorded_kind|{"predicate":"one_event_recorded","kind":""}' \
  'event_recorded_kind|{"predicate":"event_recorded","seq":1,"kind":""}' \
  'refused_with_code|{"predicate":"refused_with","seq":1,"status":409,"code":""}' \
  'state_unchanged_subject|{"predicate":"state_unchanged","seq":1,"subject":"","state":"waiting"}' \
  'state_unchanged_state|{"predicate":"state_unchanged","seq":1,"subject":"card","state":""}'
do
  label="${case%%|*}"
  requirement="${case#*|}"
  printf '{"verify":"svc-10.2","requirements":[%s]}\n' "${requirement}" \
    >"${TMP}/empty-req.scenario.json"
  expect_refused "empty requirement argument ${label}" trace facts \
    --trace "${TMP}/one-event.jsonl" --scenario "${TMP}/empty-req.scenario.json"
  if ! grep -q "is empty" "${TMP}/refused.out"; then
    cat "${TMP}/refused.out" >&2
    fail "empty requirement argument ${label}: refusal did not name the empty argument"
  fi
done
printf '{"verify":"svc-10.2","requirements":[{"predicate":"zero_events_recorded","kind":""}]}\n' \
  >"${TMP}/empty-kind.scenario.json"
expect_refused "empty requirement kind render" trace render \
  --trace "${TMP}/one-event.jsonl" --scenario "${TMP}/empty-kind.scenario.json"
{
  cat "${TRACE_MODEL}"
  cat <<'LEAN'
def traceEvents : List Event := [
  { seq := 1, kind := "request", fields := [] }
]

def traceRequirements : List Requirement := [
  Requirement.zeroEventsRecorded ""
]

theorem trace_ok : conforms traceRequirements traceEvents = true := by decide
LEAN
} >"${TMP}/empty-kind.lean"
expect_lean_reject "${TMP}/empty-kind.lean" "empty requirement kind in the model"
echo "PASS TRACE-SCHEMA empty requirement strings refused"

# ── TRACE-CONTROLS ─────────────────────────────────────────────────────────────────────────

say "TRACE-CONTROLS: clean svc-10.2 trace certifies green"
trace check \
  --trace "${PILOT_TRACE}" --scenario "${PILOT_SCENARIO}" \
  --lean-cmd "${LEAN_BIN}" >/dev/null
echo "PASS TRACE-CONTROLS clean accepted"

say "TRACE-CONTROLS: dropping the 409 refusal event turns the check red"
expect_refused "dropped refusal event" trace check \
  --trace "${TMP}/missing.jsonl" --scenario "${PILOT_SCENARIO}" \
  --lean-cmd "${LEAN_BIN}"
echo "PASS TRACE-CONTROLS dropped event red"

say "TRACE-CONTROLS: tampering a field turns the check red"
expect_refused "tampered field" trace check \
  --trace "${TMP}/tampered.jsonl" --scenario "${PILOT_SCENARIO}" \
  --lean-cmd "${LEAN_BIN}"
echo "PASS TRACE-CONTROLS tampered field red"

say "TRACE-CONTROLS: a wrong verify id is refused by the producer"
python3 -I - "${PILOT_SCENARIO}" "${TMP}/wrong-verify.scenario.json" <<'PY'
import json, pathlib, sys
scenario = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
scenario["verify"] = "svc-10.999"
pathlib.Path(sys.argv[2]).write_text(json.dumps(scenario, indent=2) + "\n", encoding="utf-8")
PY
expect_refused "wrong verify id" trace facts \
  --trace "${PILOT_TRACE}" --scenario "${TMP}/wrong-verify.scenario.json"
if ! grep -q "verify id" "${TMP}/refused.out"; then
  cat "${TMP}/refused.out" >&2
  fail "wrong verify id refusal did not name the verify id"
fi
expect_refused "wrong verify id on the check path" trace check \
  --trace "${PILOT_TRACE}" --scenario "${TMP}/wrong-verify.scenario.json" \
  --lean-cmd "${LEAN_BIN}"
echo "PASS TRACE-CONTROLS wrong verify id refused"

echo "all trace scenarios passed"
