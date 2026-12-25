#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2064 (2026-12-25): the 1 PRODUCE-BLUEPRINTS keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2064.P1 the 1 PRODUCE-BLUEPRINTS keys are literal @verify tags on the keybind_gap_produce_decks tests
# @verify=R2064.P2 the executed PASS receipts for all 1 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/produce-blueprints_reaudit_2064.sh [R2064.P1|R2064.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R2064.P1|R2064.P2) ;;
  *) echo "produce-blueprints_reaudit_2064.sh: unknown scenario $only (want R2064.P1|R2064.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_produce_decks.rs"
README="docs/evidence/produce-blueprints-reaudit/2026-12-25/README.md"

if wants R2064.P1; then
  missing=""
  for key in \
    PRB.3.1 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2064.P1 the 1 PRODUCE-BLUEPRINTS keys are literal @verify tags on the keybind_gap_produce_decks tests"
  else
    bad "R2064.P1 PRODUCE-BLUEPRINTS literal tags missing:$missing"
  fi
fi

if wants R2064.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      prb_3_1_walk_studio_lists_console_panes_and_opens_captions \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2064.P2 the executed PASS receipts for all 1 PRODUCE-BLUEPRINTS keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2064.P2 PRODUCE-BLUEPRINTS executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
