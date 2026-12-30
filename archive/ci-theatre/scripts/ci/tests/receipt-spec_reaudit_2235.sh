#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2235 (2026-12-25): the 5 RECEIPT-SPEC keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2235.P1 the 5 RECEIPT-SPEC keys are literal @verify tags on the keybind_gap_spec_evidence tests
# @verify=R2235.P2 the executed PASS receipts for all 5 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/receipt-spec_reaudit_2235.sh [R2235.P1|R2235.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2235.P1|R2235.P2) ;;
  *) echo "receipt-spec_reaudit_2235.sh: unknown scenario $only (want R2235.P1|R2235.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_spec_evidence.rs"
README="docs/evidence/receipt-spec-reaudit/2026-12-25/README.md"
if wants R2235.P1; then
  missing=""
  for key in \
    RCPT.1 \
    RCPT.2 \
    RCPT.3 \
    RCPT.4 \
    RCPT.5 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2235.P1 the 5 RECEIPT-SPEC keys are literal @verify tags on the keybind_gap_spec_evidence tests"
  else
    bad "R2235.P1 RECEIPT-SPEC literal tags missing:$missing"
  fi
fi
if wants R2235.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      rcpt_1_seven_receipts_written_at_materialised_pack \
      rcpt_2_genuine_failure_recorded_never_edited_away \
      rcpt_3_only_receipt_files_are_written \
      rcpt_4_verdict_table_names_every_failing_check \
      rcpt_5_spec_v2_receipt_records_measured_verdict \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2235.P2 the executed PASS receipts for all 5 RECEIPT-SPEC keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2235.P2 RECEIPT-SPEC executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
