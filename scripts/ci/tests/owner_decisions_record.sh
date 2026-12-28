#!/usr/bin/env bash
# owner_decisions_record.sh — issue #4157: the owner's 27 decisions (2026-12-27) recorded in-tree.
#
#   bash scripts/ci/tests/owner_decisions_record.sh ODREC.1
#   ... ODREC.1 .. ODREC.4, or all
#
# ODREC.1  the A1 register §3, the A4 request and the A3 plan carry all 27 owner answers dated 2026-12-27
# ODREC.2  the A3 plan owner decisions are decided and the structural consequences hold under the checker
# ODREC.3  the capability model and trace matrix carry C-23/C-24, C-11 active and the reversed OD-42
# ODREC.4  remediation_plan, architecture_trace_matrix, owner_direction_register and
#          programme_rebaseline_record harnesses and the early gate exit 0
#
# @verify=ODREC.1
# @verify=ODREC.2
# @verify=ODREC.3
# @verify=ODREC.4
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|ODREC.1|ODREC.2|ODREC.3|ODREC.4) ;;
  *) echo "usage: bash scripts/ci/tests/owner_decisions_record.sh [ODREC.1..4|all]" >&2; exit 2 ;;
esac

exec python3 -I scripts/ci/tests/test_owner_decisions_record.py "$only"
