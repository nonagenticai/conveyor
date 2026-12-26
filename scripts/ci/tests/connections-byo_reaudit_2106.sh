#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2106 (2026-12-25): the 5 CONNECTIONS-BYO keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2106.P1 the 5 CONNECTIONS-BYO keys are literal @verify tags on the keybind_gap_connections tests
# @verify=R2106.P2 the executed PASS receipts for all 5 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/connections-byo_reaudit_2106.sh [R2106.P1|R2106.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R2106.P1|R2106.P2) ;;
  *) echo "connections-byo_reaudit_2106.sh: unknown scenario $only (want R2106.P1|R2106.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_connections.rs"
README="docs/evidence/connections-byo-reaudit/2026-12-25/README.md"

if wants R2106.P1; then
  missing=""
  for key in \
    CONN.P3.1 \
    CONN.P4.1 \
    CONN.P4.2 \
    CONN.P5.1 \
    CONN.P5.2 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2106.P1 the 5 CONNECTIONS-BYO keys are literal @verify tags on the keybind_gap_connections tests"
  else
    bad "R2106.P1 CONNECTIONS-BYO literal tags missing:$missing"
  fi
fi

if wants R2106.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      conn_p3_1_the_tenant_row_beats_the_environment_and_reports_source_tenant \
      conn_p4_1_the_probe_is_bounded_typed_and_secret_free \
      conn_p4_2_clearing_the_credential_keeps_the_destination \
      conn_p5_1_the_services_screen_renders_one_row_per_registrable_service \
      conn_p5_2_the_live_probe_receipt_is_typed_and_matched_to_the_screen \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2106.P2 the executed PASS receipts for all 5 CONNECTIONS-BYO keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2106.P2 CONNECTIONS-BYO executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
