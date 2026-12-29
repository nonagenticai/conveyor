#!/usr/bin/env bash
# Offline re-audit contract for conveyor#3047 (2026-12-25): the 3 LSR-ENGINE keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R3047.P1 the 3 LSR-ENGINE keys are literal @verify tags on the keybind_gap_provisioning_lsr tests
# @verify=R3047.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/lsr-engine_reaudit_3047.sh [R3047.P1|R3047.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R3047.P1|R3047.P2) ;;
  *) echo "lsr-engine_reaudit_3047.sh: unknown scenario $only (want R3047.P1|R3047.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_provisioning_lsr.rs"
README="docs/evidence/lsr-engine-reaudit/2026-12-25/README.md"
if wants R3047.P1; then
  missing=""
  for key in \
    LSR-1.1 \
    LSR-1.2 \
    LSR-3.1 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R3047.P1 the 3 LSR-ENGINE keys are literal @verify tags on the keybind_gap_provisioning_lsr tests"
  else
    bad "R3047.P1 LSR-ENGINE literal tags missing:$missing"
  fi
fi
if wants R3047.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      lsr_1_1_duplicate_fingerprint_updates_single_row_to_latest_answer \
      lsr_1_2_schema_unique_per_fingerprint_and_tool_columns \
      lsr_3_1_tool_bearing_request_structured_row_and_successor_contract \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R3047.P2 the executed PASS receipts for all 3 LSR-ENGINE keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R3047.P2 LSR-ENGINE executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
