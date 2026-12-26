#!/usr/bin/env bash
# architecture_trace_matrix.sh — issue #3787 A2 architecture truth pass, machine-checked trace
# matrix and findings register harness.
#
#   bash scripts/ci/tests/architecture_trace_matrix.sh ARCHTRACE.1
#   ... ARCHTRACE.1 .. ARCHTRACE.7, or all
#
# ARCHTRACE.1  truth pass complete (Preliminary -> D) and stale capability-model corrections applied
# ARCHTRACE.2  one canonical owner per component/service/interface; duplicate owner fails
# ARCHTRACE.3  committed trace matrix resolves every chain with zero orphans
# ARCHTRACE.4  orphan requirement, output, benefit, project and duplicate owner each fail
# ARCHTRACE.5  12 benefit profiles re-linked to real outputs with pre-transition baselines
# ARCHTRACE.6  stale published P0 outputs corrected; manifest hashes match
# ARCHTRACE.7  findings register dispositioned; 32 A1 directions folded, 16 pending-owner
# A2FIX.1      F-01 counts corrected (42/75 named, 33 absent) and drift refused
# A2FIX.2      A1 owner-direction cross-check fail-closed (presence, digest, row content)
# A2FIX.3      benefit docs state the measured record (11 of 12; only seed B8 unmeasured)
# A2FIX.4      dead no-op gone; an unlinked trace-row requirement fails
#
# @verify=ARCHTRACE.1
# @verify=ARCHTRACE.2
# @verify=ARCHTRACE.3
# @verify=ARCHTRACE.4
# @verify=ARCHTRACE.5
# @verify=ARCHTRACE.6
# @verify=ARCHTRACE.7
# @verify=A2FIX.1
# @verify=A2FIX.2
# @verify=A2FIX.3
# @verify=A2FIX.4
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|ARCHTRACE.1|ARCHTRACE.2|ARCHTRACE.3|ARCHTRACE.4|ARCHTRACE.5|ARCHTRACE.6|ARCHTRACE.7|A2FIX.1|A2FIX.2|A2FIX.3|A2FIX.4) ;;
  *) echo "usage: bash scripts/ci/tests/architecture_trace_matrix.sh [ARCHTRACE.1..7|A2FIX.1..4|all]" >&2; exit 2 ;;
esac

exec python3 -I scripts/ci/tests/test_architecture_trace.py "$only"
