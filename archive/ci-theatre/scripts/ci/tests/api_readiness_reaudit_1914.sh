#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1914 (2026-12-25): the readiness API keys are literal
# @verify tags bound to executed passing tests.
#
# @verify=R1914.P1 the three api-readiness keys are literal @verify tags on the readiness tests
# @verify=R1914.P2 the keybind harness binds KBR.SUPERSEDED.1914 and the executed CI receipts pass
#
# Offline: source tags, harness binding and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/api_readiness_reaudit_1914.sh [R1914.P1|R1914.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1914.P1|R1914.P2) ;;
  *) echo "api_readiness_reaudit_1914.sh: unknown scenario $only (want R1914.P1|R1914.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

API="crates/api/tests/keybind_gap_readiness.rs"
ACT="crates/actions/tests/keybind_gap_superseded_fixes.rs"
HARNESS="scripts/ci/tests/keybind_gap_superseded-fixes.sh"
README="docs/evidence/api-readiness-reaudit/2026-12-25/README.md"

if wants R1914.P1; then
  missing=""
  for needle in \
    '@verify=api-readiness-bounded' \
    '@verify=api-readiness-fails-on-a-dead-dependency' \
    '@verify=api-readiness-probe-headroom'; do
    grep -qF "$needle" "$API" || missing="$missing $API:$needle"
    grep -qF "$needle" "$ACT" || missing="$missing $ACT:$needle"
  done
  for fn in \
    readiness_answers_twenty_calls_below_the_latency_budget \
    a_dead_database_fails_readiness \
    repeated_probes_stay_well_inside_the_probe_timeout; do
    grep -qF "async fn $fn()" "$API" || missing="$missing $API:$fn"
  done
  for fn in \
    api_readiness_bounded_answers_twenty_times_under_the_probe_timeout \
    api_readiness_fails_when_the_database_is_a_dead_dependency \
    api_readiness_probe_headroom_answers_with_headroom_under_one_second; do
    grep -qF "async fn $fn()" "$ACT" || missing="$missing $ACT:$fn"
  done
  if [ -z "$missing" ]; then
    ok "R1914.P1 the three api-readiness keys are literal @verify tags on the readiness test functions"
  else
    bad "R1914.P1 readiness key bindings missing:$missing"
  fi
fi

if wants R1914.P2; then
  missing=""
  grep -qF 'KBR.SUPERSEDED.1914' "$HARNESS" || missing="$missing harness-binding"
  for line in \
    'PASS [   2.674s] ( 295/1172) conveyor-actions::integration keybind_gap_superseded_fixes::readiness_endpoints_live_health_and_ready_both_answer_two_hundred' \
    'PASS [   2.805s] ( 583/1172) conveyor-api::integration keybind_gap_readiness::repeated_probes_stay_well_inside_the_probe_timeout' \
    'PASS [   3.479s] ( 290/1172) conveyor-actions::integration keybind_gap_superseded_fixes::api_readiness_probe_headroom_answers_with_headroom_under_one_second' \
    'PASS [   3.459s] ( 286/1160) conveyor-actions::integration keybind_gap_superseded_fixes::api_readiness_bounded_answers_twenty_times_under_the_probe_timeout' \
    'PASS [   2.483s] ( 579/1171) conveyor-api::integration keybind_gap_readiness::a_dead_database_fails_readiness' \
    'PASS [   3.112s] ( 291/1172) conveyor-actions::integration keybind_gap_superseded_fixes::api_readiness_fails_when_the_database_is_a_dead_dependency' \
    'PASS [   3.417s] ( 583/1172) conveyor-api::integration keybind_gap_readiness::readiness_answers_twenty_calls_below_the_latency_budget'; do
    grep -qF "$line" "$README" || missing="$missing receipt-line"
  done
  grep -qF 'run 51706624323' "$README" || missing="$missing run-id"
  grep -qF 'b9b96f9849' "$README" || missing="$missing merge-sha"
  if [ -z "$missing" ]; then
    ok "R1914.P2 the keybind harness binds KBR.SUPERSEDED.1914 and the executed CI receipts pass"
  else
    bad "R1914.P2 readiness receipt evidence missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
