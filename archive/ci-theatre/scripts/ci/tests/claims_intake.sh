#!/usr/bin/env bash
# claims_intake.sh — the executed per-scenario proof for the design-pack claims self-heal (#3523).
#
# Usage:
#   bash scripts/ci/tests/claims_intake.sh DPPUB.1
#   bash scripts/ci/tests/claims_intake.sh DPPUB.2
#   bash scripts/ci/tests/claims_intake.sh DPPUB.3
#
# Offline only: no gh, no network, no cargo. Each scenario runs the targeted unit tests in
# scripts/ci/tests/test_verify_claims.py and prints `ok: <ID>` on pass; the exit is 0 only when
# the requested scenario passed.
#
# @verify=DPPUB.1
# @verify=DPPUB.2
# @verify=DPPUB.3
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

id="${1:-}"

fail() {
  echo "FAIL: $id — $1"
  exit 1
}

run_case() {
  local log rc=0
  log="$(mktemp "${TMPDIR:-/tmp}/claims-intake.XXXXXX")"
  "$@" >"$log" 2>&1 || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: $id —  exit $rc: $(tail -3 "$log" 2>/dev/null | tr '\n' ' ')"
    rm -f "$log"
    exit 1
  fi
  rm -f "$log"
}

case "$id" in
  DPPUB.1)
    # A published output with no ledger row is derived UNPROVEN with its open owner; existing
    # rows are untouched and a second run adds nothing.
    run_case python3 -I scripts/ci/tests/test_verify_claims.py \
      Claims.test_missing_output_rows_are_derived_unproven_and_recorded
    echo "ok: $id"
    ;;
  DPPUB.2)
    # The design-pack build and --precheck run the intake after fetch/materialise and before
    # build-coverage.py reads docs/evidence/claims.json; the design-pack self-test stays green.
    run_case python3 -I scripts/ci/tests/test_verify_claims.py \
      Claims.test_build_runs_claims_intake_before_the_ledger_is_read
    echo "ok: $id"
    ;;
  DPPUB.3)
    # --check still refuses a missing output by id and the intake refuses to refill a ledger
    # that carries no output rows (a whole-ledger prune of #2549).
    run_case python3 -I scripts/ci/tests/test_verify_claims.py \
      Claims.test_check_stays_strict_and_a_pruned_ledger_is_not_refilled
    echo "ok: $id"
    ;;
  *)
    echo "FAIL: ${id:-<none>} — unknown scenario (expected DPPUB.1, DPPUB.2 or DPPUB.3)"
    exit 1
    ;;
esac
