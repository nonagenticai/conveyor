#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2167 (2026-12-25): the 4 PROJECT-ACCEPTANCE keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2167.P1 the 4 PROJECT-ACCEPTANCE keys are literal @verify tags on the keybind_gap_provisioning_lsr tests
# @verify=R2167.P2 the executed PASS receipts for all 4 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/project-acceptance_reaudit_2167.sh [R2167.P1|R2167.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R2167.P1|R2167.P2) ;;
  *) echo "project-acceptance_reaudit_2167.sh: unknown scenario $only (want R2167.P1|R2167.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_provisioning_lsr.rs"
README="docs/evidence/project-acceptance-reaudit/2026-12-25/README.md"

if wants R2167.P1; then
  missing=""
  for key in \
    PROJ.1 \
    PROJ.2 \
    PROJ.3 \
    PROJ.4 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2167.P1 the 4 PROJECT-ACCEPTANCE keys are literal @verify tags on the keybind_gap_provisioning_lsr tests"
  else
    bad "R2167.P1 PROJECT-ACCEPTANCE literal tags missing:$missing"
  fi
fi

if wants R2167.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      proj_1_behavioural_project_claim_names_manifest_gate_checks_and_plan_path \
      proj_2_manifestless_project_is_honest_empty_with_output_and_gate \
      proj_3_manifest_command_executes_and_writes_receipt \
      proj_4_failing_acceptance_is_not_built_and_names_failing_check \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2167.P2 the executed PASS receipts for all 4 PROJECT-ACCEPTANCE keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2167.P2 PROJECT-ACCEPTANCE executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
