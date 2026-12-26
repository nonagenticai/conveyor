#!/usr/bin/env bash
# remediation_plan.sh — issue #3807 A3 re-derived plan, dependency order and WBS skeleton harness.
#
#   bash scripts/ci/tests/remediation_plan.sh REPLAN.1
#   ... REPLAN.1 .. REPLAN.7, or all
#
# REPLAN.1  all 80 traced projects re-baselined; 3 untranched rows dispositioned
# REPLAN.2  one canonical owner per capability/owner subject; duplicates dispositioned
# REPLAN.3  203 typed needs edges; topological tranche sequence, zero inversions
# REPLAN.4  WBS skeleton: phases -> work packages traced to requirement/output/scenario
# REPLAN.5  the check script refuses inversion, untyped edge, cycle, orphan phase, no-WP, trace
# REPLAN.6  open owner decisions recorded pending with the parts they block
# REPLAN.7  existing trace gates green; before/after counts recorded in the plan document
#
# @verify=REPLAN.1
# @verify=REPLAN.2
# @verify=REPLAN.3
# @verify=REPLAN.4
# @verify=REPLAN.5
# @verify=REPLAN.6
# @verify=REPLAN.7
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|REPLAN.1|REPLAN.2|REPLAN.3|REPLAN.4|REPLAN.5|REPLAN.6|REPLAN.7) ;;
  *) echo "usage: bash scripts/ci/tests/remediation_plan.sh [REPLAN.1..7|all]" >&2; exit 2 ;;
esac

exec python3 -I scripts/ci/tests/test_remediation_plan.py "$only"
