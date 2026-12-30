#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2070 (2026-12-25): the 1 BUG0157 keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2070.P1 the 1 BUG0157 keys are literal @verify tags on the keybind_gap_connections tests
# @verify=R2070.P2 the executed PASS receipts for all 1 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/bug0157_reaudit_2070.sh [R2070.P1|R2070.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R2070.P1|R2070.P2) ;;
  *) echo "bug0157_reaudit_2070.sh: unknown scenario $only (want R2070.P1|R2070.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_connections.rs"
README="docs/evidence/bug0157-reaudit/2026-12-25/README.md"

if wants R2070.P1; then
  missing=""
  for key in \
    bug0157.3 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2070.P1 the 1 BUG0157 keys are literal @verify tags on the keybind_gap_connections tests"
  else
    bad "R2070.P1 BUG0157 literal tags missing:$missing"
  fi
fi

if wants R2070.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      bug0157_3_the_write_path_refuses_a_plaintext_destination_and_writes_nothing \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2070.P2 the executed PASS receipts for all 1 BUG0157 keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2070.P2 BUG0157 executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
