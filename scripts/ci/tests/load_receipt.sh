#!/usr/bin/env bash
# load_receipt.sh — the 1k-card load receipt gate (package C, UI.16).
#
# @verify=UI.16 bash scripts/ci/tests/load_receipt.sh
#
# Runs the checked-in k6 script tests/load/board.js at 1k cards and writes a receipt under
# docs/evidence/load/ carrying the p95 assertion. k6's threshold
# `http_req_duration{name:board_cards}: p(95)<=120` is the assertion; a threshold breach makes
# k6 exit non-zero and the receipt records FAIL with that exit.
#
# `--check` verifies offline that the script and its p95 <= 120 ms threshold exist; a missing
# threshold exits 1. The local host has no k6/harness, so --check is its gate; the recorded run
# happens where k6 and BASE_URL/BOARD_ID/DEV_AUTH_TOKEN exist.
#
#   bash scripts/ci/tests/load_receipt.sh --check
#   bash scripts/ci/tests/load_receipt.sh
set -euo pipefail

ROOT="${LOAD_RECEIPT_ROOT:-$(git rev-parse --show-toplevel)}"
cd "$ROOT"

fail() { echo "FAIL: $*" >&2; exit 1; }

LOAD_SCRIPT="tests/load/board.js"
THRESHOLD="p(95)<=120"
# Numeric boundary: `p(95)<=1200` must not satisfy the 120 ms threshold.
THRESHOLD_RE='p\(95\)<=120([^0-9]|$)'

check() {
  [ -f "$LOAD_SCRIPT" ] || fail "missing load script: $LOAD_SCRIPT"
  grep -Eq "$THRESHOLD_RE" "$LOAD_SCRIPT" \
    || fail "p95 threshold '$THRESHOLD' missing from $LOAD_SCRIPT"
  echo "OK: $LOAD_SCRIPT carries the $THRESHOLD threshold"
}

run() {
  local missing=() var log receipt stamp p95 rc
  command -v k6 >/dev/null 2>&1 || missing+=(k6)
  for var in BASE_URL BOARD_ID DEV_AUTH_TOKEN; do
    [ -n "${!var:-}" ] || missing+=("$var")
  done
  [ "${#missing[@]}" -eq 0 ] \
    || fail "load harness incomplete: missing ${missing[*]} (the documented command is in $LOAD_SCRIPT)"

  receipt_dir="$ROOT/docs/evidence/load"
  mkdir -p "$receipt_dir"
  stamp="$(date -u +%Y%m%dT%H%M%SZ)"
  receipt="$receipt_dir/board-1k-$stamp.md"
  log="$(mktemp "${TMPDIR:-/tmp}/board-load.XXXXXX")"

  echo "== k6 run -e BASE_URL=... -e BOARD_ID=... -e DEV_AUTH_TOKEN=*** $LOAD_SCRIPT"
  set +e
  k6 run -e BASE_URL="$BASE_URL" -e BOARD_ID="$BOARD_ID" \
    -e DEV_AUTH_TOKEN="$DEV_AUTH_TOKEN" "$LOAD_SCRIPT" 2>&1 | tee "$log"
  rc=${PIPESTATUS[0]}
  set -e

  p95="$(grep -oE 'p\(95\)=[0-9.]+m?s' "$log" | head -1 || true)"
  {
    echo "# Load receipt — board first page at 1k cards"
    echo
    echo "- date: $stamp"
    echo "- git head: $(git rev-parse HEAD 2>/dev/null || echo unknown)"
    echo "- command: k6 run -e BASE_URL=\$BASE_URL -e BOARD_ID=\$BOARD_ID -e DEV_AUTH_TOKEN=*** $LOAD_SCRIPT"
    echo "- threshold: http_req_duration{name:board_cards} p(95)<=120 ms"
    echo "- observed: ${p95:-not parsed from the summary}"
    echo "- k6 exit: $rc"
    echo "- verdict: $([ "$rc" -eq 0 ] && echo PASS || echo FAIL)"
    echo
    echo '```'
    grep -E 'p\(95\)|five_page_ms|http_req_failed|checks|threshold' "$log" | tail -40 || true
    echo '```'
  } > "$receipt"

  echo "receipt: $receipt"
  [ "$rc" -eq 0 ] || exit 1
}

for arg in "$@"; do
  case "$arg" in
    --check) check; exit 0 ;;
    -h|--help)
      echo "usage: load_receipt.sh [--check]" >&2
      exit 0 ;;
    *) fail "unknown option: $arg" ;;
  esac
done

run
