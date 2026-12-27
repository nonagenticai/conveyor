#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2742 (2026-12-25): the 1 DECK-TH keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2742.P1 the 1 DECK-TH keys are literal @verify tags on the keybind_gap_produce_decks tests
# @verify=R2742.P2 the executed PASS receipts for all 1 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/deck-th_reaudit_2742.sh [R2742.P1|R2742.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2742.P1|R2742.P2) ;;
  *) echo "deck-th_reaudit_2742.sh: unknown scenario $only (want R2742.P1|R2742.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_produce_decks.rs"
README="docs/evidence/deck-th-reaudit/2026-12-25/README.md"
if wants R2742.P1; then
  missing=""
  for key in \
    DECK-TH.5.1 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2742.P1 the 1 DECK-TH keys are literal @verify tags on the keybind_gap_produce_decks tests"
  else
    bad "R2742.P1 DECK-TH literal tags missing:$missing"
  fi
fi
if wants R2742.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      deck_th_5_1_registry_and_documentation_mirrors_carry_the_changed_deck_schemas \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2742.P2 the executed PASS receipts for all 1 DECK-TH keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2742.P2 DECK-TH executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
