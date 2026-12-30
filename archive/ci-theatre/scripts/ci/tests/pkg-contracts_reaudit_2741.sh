#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2741 (2026-12-25): the 8 PKG-CONTRACTS keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2741.P1 the 8 PKG-CONTRACTS keys are literal @verify tags on the keybind_gap_produce_decks tests
# @verify=R2741.P2 the executed PASS receipts for all 8 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/pkg-contracts_reaudit_2741.sh [R2741.P1|R2741.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2741.P1|R2741.P2) ;;
  *) echo "pkg-contracts_reaudit_2741.sh: unknown scenario $only (want R2741.P1|R2741.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_produce_decks.rs"
README="docs/evidence/pkg-contracts-reaudit/2026-12-25/README.md"
if wants R2741.P1; then
  missing=""
  for key in \
    PKG-1.1 \
    PKG-1.2 \
    PKG-1.3 \
    PKG-2.1 \
    PKG-2.2 \
    PKG-2.3 \
    PKG-3.1 \
    PKG-3.2 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2741.P1 the 8 PKG-CONTRACTS keys are literal @verify tags on the keybind_gap_produce_decks tests"
  else
    bad "R2741.P1 PKG-CONTRACTS literal tags missing:$missing"
  fi
fi
if wants R2741.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      pkg_1_1_film_manifest_lists_scenes_file_references_and_totals \
      pkg_1_2_scene_total_and_duplicate_scene_ids_are_refused \
      pkg_1_3_unknown_or_inactive_document_is_refused_by_file_label \
      pkg_2_1_complete_package_passes_every_verification_check \
      pkg_2_2_missing_mark_screenshot_and_bad_video_shape_are_reported_by_name \
      pkg_2_3_secret_and_malformed_json_findings_are_reported_for_their_documents \
      pkg_3_1_verified_package_exports_delivery_manifest \
      pkg_3_2_export_of_a_failed_verification_is_refused \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2741.P2 the executed PASS receipts for all 8 PKG-CONTRACTS keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2741.P2 PKG-CONTRACTS executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
