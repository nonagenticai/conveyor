#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2440 (2026-12-25): the 9 PROVISIONING-LSR keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2440.P1 the 9 PROVISIONING-LSR keys are literal @verify tags on the keybind_gap_provisioning_lsr tests
# @verify=R2440.P2 the executed PASS receipts for all 9 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/provisioning-lsr_reaudit_2440.sh [R2440.P1|R2440.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2440.P1|R2440.P2) ;;
  *) echo "provisioning-lsr_reaudit_2440.sh: unknown scenario $only (want R2440.P1|R2440.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_provisioning_lsr.rs"
README="docs/evidence/provisioning-lsr-reaudit/2026-12-25/README.md"
if wants R2440.P1; then
  missing=""
  for key in \
    PRV.P1.1 \
    PRV.P1.2 \
    PRV.P1.3 \
    PRV.P2.1 \
    PRV.P2.2 \
    PRV.P2.3 \
    PRV.P3.1 \
    PRV.P3.2 \
    PRV.P3.3 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2440.P1 the 9 PROVISIONING-LSR keys are literal @verify tags on the keybind_gap_provisioning_lsr tests"
  else
    bad "R2440.P1 PROVISIONING-LSR literal tags missing:$missing"
  fi
fi
if wants R2440.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      prv_p1_1_signup_intake_records_pending_without_creating_anything \
      prv_p1_2_telegram_approve_records_approver_and_moves_to_approved \
      prv_p1_3_telegram_reject_closes_request_without_provisioning \
      prv_p2_1_approved_request_provisions_tenant_first_user_and_admin \
      prv_p2_2_one_time_licence_token_is_served_once_and_sealed \
      prv_p2_3_retried_provisioning_does_not_duplicate \
      prv_p3_1_removal_schema_contract_and_absent_route_refusal \
      prv_p3_2_removal_retry_refusal_and_no_double_deletion \
      prv_p3_3_stuck_request_visibility_and_resolve_refusal \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2440.P2 the executed PASS receipts for all 9 PROVISIONING-LSR keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2440.P2 PROVISIONING-LSR executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
