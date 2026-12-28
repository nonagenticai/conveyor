#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2770 (2026-12-25): the 3 WS-SEARCH keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2770.P1 the 3 WS-SEARCH keys are literal @verify tags on the keybind_gap_connections tests
# @verify=R2770.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/ws-search_reaudit_2770.sh [R2770.P1|R2770.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2770.P1|R2770.P2) ;;
  *) echo "ws-search_reaudit_2770.sh: unknown scenario $only (want R2770.P1|R2770.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_connections.rs"
README="docs/evidence/ws-search-reaudit/2026-12-25/README.md"
if wants R2770.P1; then
  missing=""
  for key in \
    WS-SEARCH-BING-1 \
    WS-SEARCH-FALLBACK-2 \
    WS-SEARCH-REFUSAL-3 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2770.P1 the 3 WS-SEARCH keys are literal @verify tags on the keybind_gap_connections tests"
  else
    bad "R2770.P1 WS-SEARCH literal tags missing:$missing"
  fi
fi
if wants R2770.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      ws_search_bing_1_primary_html_provider_returns_titled_deduplicated_http_results \
      ws_search_fallback_2_a_failed_primary_falls_back_once_and_all_failures_are_a_named_502 \
      ws_search_refusal_3_invalid_query_or_limit_is_refused_before_any_fetch \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2770.P2 the executed PASS receipts for all 3 WS-SEARCH keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2770.P2 WS-SEARCH executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
