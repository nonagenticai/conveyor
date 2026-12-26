#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2030 (2026-12-25): the 4 CONNECTIONS-PROBE keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2030.P1 the 4 CONNECTIONS-PROBE keys are literal @verify tags on the keybind_gap_connections tests
# @verify=R2030.P2 the executed PASS receipts for all 4 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/connections-probe_reaudit_2030.sh [R2030.P1|R2030.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R2030.P1|R2030.P2) ;;
  *) echo "connections-probe_reaudit_2030.sh: unknown scenario $only (want R2030.P1|R2030.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_connections.rs"
README="docs/evidence/connections-probe-reaudit/2026-12-25/README.md"

if wants R2030.P1; then
  missing=""
  for key in \
    CONN.10 \
    CONN.7 \
    CONN.8 \
    CONN.9 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2030.P1 the 4 CONNECTIONS-PROBE keys are literal @verify tags on the keybind_gap_connections tests"
  else
    bad "R2030.P1 CONNECTIONS-PROBE literal tags missing:$missing"
  fi
fi

if wants R2030.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      conn_10_produce_speech_stores_the_audio_document_and_never_returns_the_credential \
      conn_7_only_the_allowlisted_transport_calls_an_http_client \
      conn_8_services_screen_tests_saves_a_voice_setting_and_clears_the_credential \
      conn_9_tts_asr_and_image_gen_are_probed_and_the_live_receipt_records_reachable \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2030.P2 the executed PASS receipts for all 4 CONNECTIONS-PROBE keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2030.P2 CONNECTIONS-PROBE executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
