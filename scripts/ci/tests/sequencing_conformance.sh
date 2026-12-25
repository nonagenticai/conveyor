#!/usr/bin/env bash
# Scenario harness for the 2026-12-25 remediation U3.2 sequencing conformance rules (#3736).
#
# @verify=SEQCONF.1 active work in a closed tranche fires project_in_unauthorised_tranche; a closed project does not
# @verify=SEQCONF.2 a closed tranche with open or unproven projects fires P0 tranche_closed_with_open_projects
# @verify=SEQCONF.3 an authorised or closed tranche with null authorisation fields fires P0 tranche_authorised_without_review
# @verify=SEQCONF.4 a review recorded after the tranche state change fires P0 tranche_authorised_without_review
# @verify=SEQCONF.5 a started project with an unmet needs prerequisite fires P1 project_started_before_prerequisite_done
# @verify=SEQCONF.6 accepted WBS evidence outside the tree fires P0 wbs_accepted_without_verified_dod
# @verify=SEQCONF.7 an accepted WBS node with no verified scenario run or DoD fires P0 wbs_accepted_without_verified_dod
# @verify=SEQCONF.8 a non-archived project without a work package fires P1 work_package_missing
# @verify=SEQCONF.9 a work package without a complete BDD spec or with an unmet INVEST row fires P1 work_package_dor_unmet
# @verify=SEQCONF.10 a scenario with no succeeded run carrying its key fires P1 scenario_unverified
# @verify=SEQCONF.11 the rule matrix, audit self-test and gate self-test pass with the seven new rules
#
# The audit's own self-test carries the fixture matrix for SEQCONF.1–SEQCONF.10 (base fixture and
# one mutation per rule/severity); this harness runs it with the standard check, the strict-gate
# self-test and the existing conformance audit harness, and prints `ok: <id>` lines that
# scripts/ci/scenario_attest.py harvests. An optional argument selects one id.
# No network, no design pack: every check is offline and reads tracked inputs.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
ids=(
  SEQCONF.1 SEQCONF.2 SEQCONF.3 SEQCONF.4 SEQCONF.5 SEQCONF.6
  SEQCONF.7 SEQCONF.8 SEQCONF.9 SEQCONF.10 SEQCONF.11
)
fail=0
selected=0
for id in "${ids[@]}"; do
  if [ -z "$only" ] || [ "$only" = "$id" ]; then
    selected=$((selected + 1))
  fi
done
if [ "$selected" -eq 0 ]; then
  echo "FAIL: unknown filter: ${only}" >&2
  exit 2
fi

run_check() {
  local label="$1"
  shift
  local out rc=0
  out=$("$@" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: $label (exit $rc)" >&2
    printf '%s\n' "$out" | tail -20 >&2
    fail=1
  fi
  return 0
}

run_check "check-standard" python3 scripts/audit-programme-conformance.py --check-standard
run_check "audit self-test" python3 scripts/audit-programme-conformance.py --self-test

gate_out=""
gate_rc=0
gate_out=$(bash scripts/ci/conformance-gate.sh --self-test 2>&1) || gate_rc=$?
if [ "$gate_rc" -ne 0 ] || ! printf '%s' "$gate_out" | grep -q 'conformance gate self-test: OK'; then
  echo "FAIL: conformance gate self-test (exit $gate_rc)" >&2
  printf '%s\n' "$gate_out" | tail -20 >&2
  fail=1
fi

audit_out=""
audit_rc=0
audit_out=$(bash scripts/ci/tests/conformance_audit.sh 2>&1) || audit_rc=$?
if [ "$audit_rc" -ne 0 ]; then
  echo "FAIL: existing conformance audit harness (exit $audit_rc)" >&2
  printf '%s\n' "$audit_out" | tail -20 >&2
  fail=1
else
  for expected in AUDIT-CORPUS AUDIT-VERDICTS AUDIT-PUBLISH REM.4; do
    if ! printf '%s\n' "$audit_out" | grep -qx "ok: ${expected}"; then
      echo "FAIL: existing conformance audit harness omitted ok: ${expected}" >&2
      fail=1
    fi
  done
fi

if ! python3 -I - <<'PY'
import json
import sys
from pathlib import Path

standard = json.loads(Path("governance/conformance.json").read_text(encoding="utf-8"))
coverage = json.loads(Path("governance/standards-coverage.json").read_text(encoding="utf-8"))
audit_text = Path("scripts/audit-programme-conformance.py").read_text(encoding="utf-8")
states = standard.get("programme", {}).get("tranche_states_authorising_delivery", [])
expected = {
    "tranche_closed_with_open_projects": "P0",
    "tranche_authorised_without_review": "P0",
    "project_started_before_prerequisite_done": "P1",
    "wbs_accepted_without_verified_dod": "P0",
    "work_package_missing": "P1",
    "work_package_dor_unmet": "P1",
    "scenario_unverified": "P1",
}
problems = []
if "closed" in states:
    problems.append(f"closed still authorises delivery: {states}")
for rule, severity in expected.items():
    row = standard.get("rules", {}).get(rule)
    if not isinstance(row, dict):
        problems.append(f"rule {rule} is missing from governance/conformance.json")
        continue
    if row.get("severity") != severity:
        problems.append(f"rule {rule} is {row.get('severity')!r}, expected {severity}")
    if rule not in coverage.get("entries", {}):
        problems.append(f"rule {rule} has no standards-coverage entry")
    if rule not in audit_text:
        problems.append(f"rule {rule} is not implemented in the audit script")
if problems:
    for problem in problems:
        print(problem, file=sys.stderr)
    sys.exit(1)
PY
then
  fail=1
fi

for id in "${ids[@]}"; do
  if [ -n "$only" ] && [ "$only" != "$id" ]; then
    continue
  fi
  if [ "$fail" -eq 0 ]; then
    echo "ok: $id"
  else
    echo "FAIL: $id"
  fi
done
exit "$fail"
