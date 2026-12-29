#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1725 (2026-12-25): the 18 M5T keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R1725.P1 the 18 M5T keys are literal @verify tags on the keybind_gap_content_estate tests
# @verify=R1725.P2 the executed PASS receipts for all 18 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/m5t_reaudit_1725.sh [R1725.P1|R1725.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1725.P1|R1725.P2) ;;
  *) echo "m5t_reaudit_1725.sh: unknown scenario $only (want R1725.P1|R1725.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_content_estate.rs"
README="docs/evidence/m5t-reaudit/2026-12-25/README.md"

if wants R1725.P1; then
  missing=""
  for key in \
    M5T.P1.1 \
    M5T.P1.2 \
    M5T.P2.1 \
    M5T.P2.2 \
    M5T.P3.1 \
    M5T.P3.2 \
    M5T.P4.1 \
    M5T.P4.2 \
    M5T.P5.1 \
    M5T.P5.2 \
    M5T.P6.1 \
    M5T.P6.2 \
    M5T.P7.1 \
    M5T.P7.2 \
    M5T.P8.1 \
    M5T.P8.2 \
    M5T.P9.1 \
    M5T.P9.2 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R1725.P1 the 18 M5T keys are literal @verify tags on the keybind_gap_content_estate tests"
  else
    bad "R1725.P1 M5T literal tags missing:$missing"
  fi
fi

if wants R1725.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      m5t_p1_1_d10_supersedes_d6_for_m5t_only_and_d7_d8_point_at_it \
      m5t_p1_2_the_m5t_adr_register_passes_the_register_verifier \
      m5t_p2_1_the_inception_documents_satisfy_the_published_artefact_standard \
      m5t_p2_2_the_typed_architecture_artefact_validates \
      m5t_p3_1_the_wbs_baseline_registers_and_change_control_are_published \
      m5t_p3_2_the_contract_request_and_phase_g_review_are_prepared_and_pending \
      m5t_p4_1_the_seed_and_the_programme_carry_the_m5t_row \
      m5t_p4_2_the_design_pack_covers_the_registered_project \
      m5t_p5_1_the_tts_and_asr_health_routes_answer_publicly \
      m5t_p5_2_a_conveyor_tenant_token_authorises_a_service_call \
      m5t_p6_1_the_endpoint_row_is_tenant_isolated_and_its_secret_is_write_only \
      m5t_p6_2_resolution_prefers_the_tenant_row_and_the_settings_page_drives_it \
      m5t_p7_1_the_new_actions_are_registered_in_every_mirror \
      m5t_p7_2_the_asset_qc_and_delivery_phases_execute \
      m5t_p8_1_the_video_transport_submits_and_polls_against_a_stub \
      m5t_p8_2_the_blueprint_reconciliation_closes \
      m5t_p9_1_the_gates_and_one_pr_contract_hold \
      m5t_p9_2_the_deployed_unit_answers_on_the_public_platform \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R1725.P2 the executed PASS receipts for all 18 M5T keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R1725.P2 M5T executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
