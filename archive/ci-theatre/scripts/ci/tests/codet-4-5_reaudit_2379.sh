#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2379 (2026-12-25): the 2 CODET-4-5 keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2379.P1 the 2 CODET-4-5 keys are literal @verify tags on the keybind_gap_coding_toolkit tests
# @verify=R2379.P2 the executed PASS receipts for all 2 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/codet-4-5_reaudit_2379.sh [R2379.P1|R2379.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2379.P1|R2379.P2) ;;
  *) echo "codet-4-5_reaudit_2379.sh: unknown scenario $only (want R2379.P1|R2379.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_coding_toolkit.rs"
README="docs/evidence/codet-4-5-reaudit/2026-12-25/README.md"
if wants R2379.P1; then
  missing=""
  for key in \
    CODET.4 \
    CODET.5 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2379.P1 the 2 CODET-4-5 keys are literal @verify tags on the keybind_gap_coding_toolkit tests"
  else
    bad "R2379.P1 CODET-4-5 literal tags missing:$missing"
  fi
fi
if wants R2379.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      codet_4_coding_toolkit_publishes_above_v2_and_a_fresh_binding_pins_it \
      codet_5_fresh_agent_run_creates_check_job_and_polls_it_to_success \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2379.P2 the executed PASS receipts for all 2 CODET-4-5 keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2379.P2 CODET-4-5 executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
