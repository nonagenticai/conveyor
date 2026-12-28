#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2959 (2026-12-25): the 3 MED-MUX keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2959.P1 the 3 MED-MUX keys are literal @verify tags on the keybind_gap_media tests
# @verify=R2959.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/med-mux_reaudit_2959.sh [R2959.P1|R2959.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2959.P1|R2959.P2) ;;
  *) echo "med-mux_reaudit_2959.sh: unknown scenario $only (want R2959.P1|R2959.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="apps/media/tests/keybind_gap_media.rs"
README="docs/evidence/med-mux-reaudit/2026-12-25/README.md"
if wants R2959.P1; then
  missing=""
  for key in \
    MED.MUX.1 \
    MED.MUX.2 \
    MED.MUX.3 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2959.P1 the 3 MED-MUX keys are literal @verify tags on the keybind_gap_media tests"
  else
    bad "R2959.P1 MED-MUX literal tags missing:$missing"
  fi
fi
if wants R2959.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      mux_lifts_quiet_narration_to_minus_fourteen_lufs \
      mux_attenuates_loud_narration_to_minus_fourteen_lufs \
      subtitle_only_mux_copies_video_audio_and_adds_mov_text_track \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2959.P2 the executed PASS receipts for all 3 MED-MUX keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2959.P2 MED-MUX executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
