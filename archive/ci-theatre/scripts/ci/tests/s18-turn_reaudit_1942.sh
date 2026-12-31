#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1942 (2026-12-25): the 3 S18-TURN keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R1942.P1 the 3 S18-TURN keys are literal @verify tags on the keybind_gap_superseded_fixes tests
# @verify=R1942.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/s18-turn_reaudit_1942.sh [R1942.P1|R1942.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1942.P1|R1942.P2) ;;
  *) echo "s18-turn_reaudit_1942.sh: unknown scenario $only (want R1942.P1|R1942.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_superseded_fixes.rs"
README="docs/evidence/s18-turn-reaudit/2026-12-25/README.md"

if wants R1942.P1; then
  missing=""
  for key in \
    SESSRETRY.2 \
    TURNLEVER.1 \
    TURNLEVER.2 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R1942.P1 the 3 S18-TURN keys are literal @verify tags on the keybind_gap_superseded_fixes tests"
  else
    bad "R1942.P1 S18-TURN literal tags missing:$missing"
  fi
fi

if wants R1942.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      sessretry_2_concurrency_six_shows_no_start_timeout_withholding \
      turnlever_1_withheld_reasons_are_counted_with_their_denominator \
      turnlever_2_higher_turn_probe_is_measured_against_the_threshold \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R1942.P2 the executed PASS receipts for all 3 S18-TURN keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R1942.P2 S18-TURN executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
