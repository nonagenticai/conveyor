#!/usr/bin/env bash
# Scenario harness for the #2581 conformance audit (AUDIT-CORPUS, AUDIT-VERDICTS, AUDIT-PUBLISH)
# and the #3002 strict conformance gate.
#
# @verify=REM.4 — the strict programme-conformance gate runs in CI; a new or worsened P0/P1 gap
#   fails, and an unaccepted baseline is named rather than waived.
#
# Runs each scenario's acceptance command in this checkout and prints `ok: <ID>` lines that
# scripts/ci/scenario_attest.py harvests. An optional argument selects one id.
# No network, no design pack: the commands read the committed audit data and static witnesses.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

filter="${1:-}"
fail=0
ran=0

run_one() {
  local id="$1"
  shift
  if [ -n "$filter" ] && [ "$filter" != "$id" ]; then
    return 0
  fi
  ran=$((ran + 1))
  local out rc=0
  out=$("$@" 2>&1) || rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "ok: $id"
  else
    echo "FAIL: $id (exit $rc)"
    printf '%s\n' "$out" | tail -20 >&2
    fail=1
  fi
}

run_one AUDIT-CORPUS python3 scripts/proof/conformance-corpus.py --check
run_one AUDIT-VERDICTS bash proof/scripts/audit-witnesses.sh
run_one AUDIT-PUBLISH python3 scripts/proof/tests/test_conformance.py
run_one REM.4 bash scripts/ci/conformance-gate.sh --self-test

if [ "$ran" -eq 0 ]; then
  echo "FAIL: unknown filter: ${filter}" >&2
  exit 2
fi
exit "$fail"
