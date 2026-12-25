#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1802 (2026-12-25): the 11 W1802 keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R1802.P1 the 11 W1802 keys are literal @verify tags on the keybind_gap_content_estate tests
# @verify=R1802.P2 the executed PASS receipts for all 11 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/walkthrough_reaudit_1802.sh [R1802.P1|R1802.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1802.P1|R1802.P2) ;;
  *) echo "walkthrough_reaudit_1802.sh: unknown scenario $only (want R1802.P1|R1802.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_content_estate.rs"
README="docs/evidence/walkthrough-reaudit/2026-12-25/README.md"

if wants R1802.P1; then
  missing=""
  for key in \
    W1802.P1.1 \
    W1802.P1.2 \
    W1802.P2.1 \
    W1802.P2.2 \
    W1802.P3.1 \
    W1802.P3.2 \
    W1802.P3.3 \
    W1802.P4.1 \
    W1802.P4.2 \
    W1802.P5.1 \
    W1802.P5.2 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R1802.P1 the 11 W1802 keys are literal @verify tags on the keybind_gap_content_estate tests"
  else
    bad "R1802.P1 W1802 literal tags missing:$missing"
  fi
fi

if wants R1802.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      w1802_p1_1_a_tenant_session_is_applied_to_the_recording \
      w1802_p1_2_a_bad_session_is_a_typed_refusal_and_no_session_keeps_the_path \
      w1802_p2_1_one_invocation_produces_a_stored_video \
      w1802_p2_2_a_failing_step_is_typed_and_claims_nothing \
      w1802_p3_1_upload_scope_and_consent_are_declared_and_an_upload_completes \
      w1802_p3_2_the_publish_phase_binds_the_upload \
      w1802_p3_3_a_missing_channel_is_a_typed_refusal \
      w1802_p4_1_narration_is_muxed_into_the_video \
      w1802_p4_2_media_mux_declares_its_inputs_and_output \
      w1802_p5_1_a_two_slide_deck_is_stored_as_a_pptx_document \
      w1802_p5_2_an_empty_deck_or_unknown_layout_is_refused_and_stores_nothing \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R1802.P2 the executed PASS receipts for all 11 W1802 keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R1802.P2 W1802 executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
