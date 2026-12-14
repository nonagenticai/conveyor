#!/usr/bin/env bash
# The record-truth evidence: the four stale items stay closed and the plans agree with the register.
#
# @verify=DOC.TRUTH.1 S00's Loki sample states its signed completion (no "time-gated" row)
# @verify=DOC.TRUTH.2 PLATFORM #783 states its closure (no "decision on #783")
# @verify=DOC.TRUTH.3 the P0 tranche review states its recorded outcome (no "20 are published")
# @verify=DOC.TRUTH.4 the RM card ledger states its re-home (no "One OPEN")
# @verify=DOC.TRUTH.5 the slice statuses agree with the measured register
#
# A docs-only unit still binds its scenarios: this script is the test the PR contract reads, and
# it fails if any corrected sentence or status is reverted.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../../.."

fail=0

check_absent() {
  local phrase="$1" path="$2"
  if git grep -n -- "$phrase" -- "$path"; then
    echo "FAIL: '$phrase' is still present in $path" >&2
    fail=1
  fi
}

check_absent 'time-gated' docs/plans/00-INDEX.md
check_absent 'decision on #783' docs/plans/00-INDEX.md
check_absent '20 are published' docs/plans/P0-programme-definition.md
check_absent 'One OPEN' docs/plans/00-INDEX.md

python3 scripts/ci/record-freshness.py --check-plans

if [ "$fail" -ne 0 ]; then
  echo "record-truth: FAILED" >&2
  exit 1
fi
echo "record-truth: OK"
