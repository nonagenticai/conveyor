#!/usr/bin/env bash
# load_receipt.sh — the 1k-card load run carries a receipt at p95 <= 120 ms. @verify=UI.16
#
# The profile is scripts/load/board-1k.profile.json; the script is tests/load/board.js, whose own
# thresholds already carry `p(95)<=120` and the five-page walk `max<=500`. This script runs the
# profile against the release acceptance harness and writes the summary receipt. No k6 on the host
# is a recorded residual with its reason, never a green.
#
# Run: BASE_URL=... BOARD_ID=... DEV_AUTH_TOKEN=... bash scripts/ci/tests/load_receipt.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

PROFILE=scripts/load/board-1k.profile.json
SCRIPT=tests/load/board.js
RECEIPT_DIR=docs/evidence/load

for file in "$PROFILE" "$SCRIPT"; do
  if [ ! -f "$file" ]; then
    printf 'load_receipt: REFUSED — missing %s\n' "$file" >&2
    exit 1
  fi
done

if ! command -v k6 >/dev/null 2>&1; then
  echo "load_receipt: RESIDUAL — k6 is not installed on this host; the 1k-card run and its receipt are the release-acceptance CI step (tests/load/board.js, profile $PROFILE)." >&2
  exit 77
fi
if [ -z "${BASE_URL:-}" ] || [ -z "${BOARD_ID:-}" ] || [ -z "${DEV_AUTH_TOKEN:-}" ]; then
  echo "load_receipt: RESIDUAL — k6 is present but the release acceptance harness is not configured (BASE_URL, BOARD_ID, DEV_AUTH_TOKEN); the 1k-card run and its receipt are the release-acceptance CI step." >&2
  exit 77
fi

mkdir -p "$RECEIPT_DIR"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
receipt="$RECEIPT_DIR/board-1k-$stamp.json"

k6 run --summary-export "$receipt" \
  -e BASE_URL="$BASE_URL" -e BOARD_ID="$BOARD_ID" -e DEV_AUTH_TOKEN="$DEV_AUTH_TOKEN" \
  "$SCRIPT"

python3 -I - "$receipt" <<'PY'
import json
import sys

receipt = sys.argv[1]
with open(receipt, encoding="utf-8") as handle:
    summary = json.load(handle)
metric = summary["metrics"]["http_req_duration{name:board_cards}"]
p95 = metric["p(95)"]
if p95 > 120:
    raise SystemExit(f"load_receipt: REFUSED — p95 {p95} ms exceeds 120 ms ({receipt})")
print(f"load_receipt: OK — p95 {p95} ms <= 120 ms; receipt {receipt}")
PY
