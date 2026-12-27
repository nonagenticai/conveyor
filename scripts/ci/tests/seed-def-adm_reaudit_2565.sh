#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2565 (2026-12-25): the 3 SEED-DEF-ADM keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2565.P1 the 3 SEED-DEF-ADM keys are literal @verify tags on the keybind_gap_spec_evidence tests
# @verify=R2565.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/seed-def-adm_reaudit_2565.sh [R2565.P1|R2565.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2565.P1|R2565.P2) ;;
  *) echo "seed-def-adm_reaudit_2565.sh: unknown scenario $only (want R2565.P1|R2565.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_spec_evidence.rs"
README="docs/evidence/seed-def-adm-reaudit/2026-12-25/README.md"
if wants R2565.P1; then
  missing=""
  for key in \
    seed-def-adm-phase-optional \
    seed-def-adm-phase-present \
    seed-def-embedded-parses \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2565.P1 the 3 SEED-DEF-ADM keys are literal @verify tags on the keybind_gap_spec_evidence tests"
  else
    bad "R2565.P1 SEED-DEF-ADM literal tags missing:$missing"
  fi
fi
if wants R2565.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      seed_def_adm_phase_optional \
      seed_def_adm_phase_present \
      seed_def_embedded_parses \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2565.P2 the executed PASS receipts for all 3 SEED-DEF-ADM keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2565.P2 SEED-DEF-ADM executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
