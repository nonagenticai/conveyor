#!/usr/bin/env bash
# owner_decisions_record.sh — issue #4157/#4229/#4457: the owner decisions recorded in-tree.
#
#   bash scripts/ci/tests/owner_decisions_record.sh ODREC.1
#   ... ODREC.1 .. ODREC.8, or all
#
# ODREC.1  the A1 register §3, the A4 request and the A3 plan carry all 29 owner decisions (OD-50 dated 2026-12-31, the rest 2026-12-27)
# ODREC.2  the A3 plan owner decisions are decided and the structural consequences hold under the checker
# ODREC.3  the capability model and trace matrix carry C-23/C-24, C-11 active and the reversed OD-42
# ODREC.4  remediation_plan, architecture_trace_matrix, owner_direction_register and
#          programme_rebaseline_record harnesses and the early gate exit 0
# ODREC.5  OD-49 (REMED, 2026-12-27) is recorded in the owner-decisions record, the register,
#          the truth pass and the trace matrix (49 rows: 32 folded, 17 decided)
# ODREC.6  REMED is a traced tranche 0 project under C-04 with 11 deterministic work packages
#          and both checkers exit 0
# ODREC.7  the A4 acceptance dossier 2026-12-29 addendum carries the remeasured A3 plan counts
#          and the corrected current-state count statements
# ODREC.8  the remediation-plan and trace checkers and the A4REC.6 fixture cross-check exit 0
#          at 29 owner decisions
#
# @verify=ODREC.1
# @verify=ODREC.2
# @verify=ODREC.3
# @verify=ODREC.4
# @verify=ODREC.5
# @verify=ODREC.6
# @verify=ODREC.7
# @verify=ODREC.8
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|ODREC.1|ODREC.2|ODREC.3|ODREC.4|ODREC.5|ODREC.6|ODREC.7|ODREC.8) ;;
  *) echo "usage: bash scripts/ci/tests/owner_decisions_record.sh [ODREC.1..8|all]" >&2; exit 2 ;;
esac

exec python3 -I scripts/ci/tests/test_owner_decisions_record.py "$only"
