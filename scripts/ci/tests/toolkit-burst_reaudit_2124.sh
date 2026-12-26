#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2124 (2026-12-25): the 1 TOOLKIT-BURST keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2124.P1 the 1 TOOLKIT-BURST keys are literal @verify tags on the keybind_gap_coding_toolkit tests
# @verify=R2124.P2 the executed PASS receipts for all 1 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/toolkit-burst_reaudit_2124.sh [R2124.P1|R2124.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R2124.P1|R2124.P2) ;;
  *) echo "toolkit-burst_reaudit_2124.sh: unknown scenario $only (want R2124.P1|R2124.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_coding_toolkit.rs"
README="docs/evidence/toolkit-burst-reaudit/2026-12-25/README.md"

if wants R2124.P1; then
  missing=""
  for key in \
    TOOL.16 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2124.P1 the 1 TOOLKIT-BURST keys are literal @verify tags on the keybind_gap_coding_toolkit tests"
  else
    bad "R2124.P1 TOOLKIT-BURST literal tags missing:$missing"
  fi
fi

if wants R2124.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      tool_16_burst_above_rate_limit_is_refused_with_429 \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2124.P2 the executed PASS receipts for all 1 TOOLKIT-BURST keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2124.P2 TOOLKIT-BURST executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
