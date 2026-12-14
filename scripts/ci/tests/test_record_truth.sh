#!/usr/bin/env bash
# The record-truth evidence: the four stale items stay closed and the plans agree with the register.
#
# @verify=DOC.TRUTH.1 S00's Loki sample states its signed completion (no "time-gated" row)
# @verify=DOC.TRUTH.2 PLATFORM #783 states its closure (no "decision on #783")
# @verify=DOC.TRUTH.3 the P0 tranche review states its recorded outcome (no "20 are published")
# @verify=DOC.TRUTH.4 the RM card ledger states its re-home (no "One OPEN")
# @verify=DOC.TRUTH.5 the slice statuses agree with the measured register
# @verify=DOC.TRUTH.6 the stale 00-INDEX statements are corrected and cannot return
# @verify=DOC.TRUTH.7 the S15 TODO and T17 publish-time sentences are corrected
# @verify=DOC.TRUTH.8 the deferred ADR directory keeps no duplicate register row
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
# #2592 DOC.TRUTH.6 — the stale 00-INDEX statements stay corrected
check_absent '20 of its 21' docs/plans/00-INDEX.md
check_absent 'remain gated by M2' docs/plans/00-INDEX.md
check_absent 'procedure_gate_unimplemented' docs/plans/00-INDEX.md
check_absent 'remaining: #' docs/plans/00-INDEX.md
check_absent 'Steps 4–7 not started' docs/plans/00-INDEX.md
# #2592 DOC.TRUTH.7 — the S15 TODO and the T17 publish-time sentence stay corrected
check_absent 'TODO(s15-runtime)' docs/plans/slices/S15-capability-knowledge-memory.md
check_absent 'no publish-time check is claimed' docs/plans/T17/evidence.md
check_absent 'sandbox_live.rs` is absent' docs/plans/slices/S17-benchmark-harness.md
# #2592 DOC.TRUTH.8 — the ADR register sees each live ADR (0029-0031) once
python3 -I scripts/seed-adr-register.py --check >/dev/null

python3 scripts/ci/record-freshness.py --check-plans

if [ "$fail" -ne 0 ]; then
  echo "FAIL: DOC.TRUTH.6 the stale 00-INDEX statements are not all corrected"
  echo "FAIL: DOC.TRUTH.7 the S15/T17 stale sentences are not corrected"
  echo "FAIL: DOC.TRUTH.8 an ADR register check failed"
  echo "record-truth: FAILED" >&2
  exit 1
fi
echo "ok: DOC.TRUTH.6 the stale 00-INDEX statements are corrected and guarded"
echo "ok: DOC.TRUTH.7 the S15 TODO and T17 publish-time sentences are corrected"
echo "ok: DOC.TRUTH.8 the ADR register sees each live ADR (0029-0031) once"
echo "record-truth: OK"
