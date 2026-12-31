#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2345 (2026-12-25): the 3 VOICES-TOOLKIT keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2345.P1 the 3 VOICES-TOOLKIT keys are literal @verify tags on the keybind_gap_coding_toolkit tests
# @verify=R2345.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/voices-toolkit_reaudit_2345.sh [R2345.P1|R2345.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2345.P1|R2345.P2) ;;
  *) echo "voices-toolkit_reaudit_2345.sh: unknown scenario $only (want R2345.P1|R2345.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_coding_toolkit.rs"
README="docs/evidence/voices-toolkit-reaudit/2026-12-25/README.md"
if wants R2345.P1; then
  missing=""
  for key in \
    VOICES.1 \
    VOICES.2 \
    VOICES.3 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2345.P1 the 3 VOICES-TOOLKIT keys are literal @verify tags on the keybind_gap_coding_toolkit tests"
  else
    bad "R2345.P1 VOICES-TOOLKIT literal tags missing:$missing"
  fi
fi
if wants R2345.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      voices_1_catalogue_returns_one_default \
      voices_2_every_voice_carries_language_and_gender \
      voices_3_unknown_member_is_refused_before_run \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2345.P2 the executed PASS receipts for all 3 VOICES-TOOLKIT keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2345.P2 VOICES-TOOLKIT executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
