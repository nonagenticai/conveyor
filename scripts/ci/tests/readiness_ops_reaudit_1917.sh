#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1917 (2026-12-25): the readiness operational keys are
# literal @verify tags bound to executed passing tests.
#
# @verify=R1917.P1 the three readiness keys are literal @verify tags on the readiness test functions
# @verify=R1917.P2 the keybind harness binds KBR.SUPERSEDED.1917 and the executed CI receipts pass
#
# Offline: source tags, harness binding and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/readiness_ops_reaudit_1917.sh [R1917.P1|R1917.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1917.P1|R1917.P2) ;;
  *) echo "readiness_ops_reaudit_1917.sh: unknown scenario $only (want R1917.P1|R1917.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_superseded_fixes.rs"
HARNESS="scripts/ci/tests/keybind_gap_superseded-fixes.sh"
README="docs/evidence/readiness-ops-reaudit/2026-12-25/README.md"

if wants R1917.P1; then
  missing=""
  for needle in \
    '@verify=readiness-probe-budget' \
    '@verify=readiness-endpoints-live' \
    '@verify=readiness-cause-recorded'; do
    grep -qF "$needle" "$ACT" || missing="$missing $ACT:$needle"
  done
  for fn in \
    readiness_probe_budget_answers_inside_one_second_after_cache_expiry \
    readiness_endpoints_live_health_and_ready_both_answer_two_hundred \
    readiness_cause_recorded_postmortem_refuses_until_a_mitigation_exists; do
    grep -qF "async fn $fn()" "$ACT" || missing="$missing $ACT:$fn"
  done
  if [ -z "$missing" ]; then
    ok "R1917.P1 the three readiness keys are literal @verify tags on the readiness test functions"
  else
    bad "R1917.P1 readiness key bindings missing:$missing"
  fi
fi

if wants R1917.P2; then
  missing=""
  grep -qF 'KBR.SUPERSEDED.1917' "$HARNESS" || missing="$missing harness-binding"
  grep -qF 'readiness-endpoints-live' "$HARNESS" || missing="$missing endpoints-harness-tag"
  grep -qF 'readiness-cause-recorded' "$HARNESS" || missing="$missing cause-harness-tag"
  for line in \
    'PASS [   2.674s] ( 295/1172) conveyor-actions::integration keybind_gap_superseded_fixes::readiness_endpoints_live_health_and_ready_both_answer_two_hundred' \
    'PASS [   3.309s] ( 293/1173) conveyor-actions::integration keybind_gap_superseded_fixes::readiness_probe_budget_answers_inside_one_second_after_cache_expiry' \
    'PASS [   4.246s] ( 293/1172) conveyor-actions::integration keybind_gap_superseded_fixes::readiness_cause_recorded_postmortem_refuses_until_a_mitigation_exists'; do
    grep -qF "$line" "$README" || missing="$missing receipt-line"
  done
  grep -qF 'run 51706624323' "$README" || missing="$missing run-id"
  grep -qF 'b9b96f9849' "$README" || missing="$missing merge-sha"
  if [ -z "$missing" ]; then
    ok "R1917.P2 the keybind harness binds KBR.SUPERSEDED.1917 and the executed CI receipts pass"
  else
    bad "R1917.P2 readiness receipt evidence missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
