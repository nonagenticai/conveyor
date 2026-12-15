#!/usr/bin/env bash
# The public-record register tabs' acceptance harness (issue #2668).
#
#   web_public_registers.sh            run all five scenarios
#   web_public_registers.sh U1.3       run that scenario, and print `ok: U1.3` only when it passed
#
# Runs the three Playwright specs' U1 scenarios against the app at BASE_URL (default
# http://127.0.0.1:8931) under the dev transport. The specs stub the three pack JSON endpoints,
# so no published record is needed.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WANT="${1:-}"
cd apps/web
LOG="/tmp/web_public_registers.$$.log"
trap 'rm -f "$LOG"' EXIT
if [ -n "$WANT" ]; then
  grep_re="@verify=${WANT}\\b"
  ids=("$WANT")
else
  grep_re="@verify=U1\\."
  ids=(U1.1 U1.2 U1.3 U1.4 U1.5)
fi
if ! npx playwright test e2e/documents.spec.ts e2e/plan.spec.ts e2e/validation.spec.ts --grep "$grep_re" > "$LOG" 2>&1; then
  cat "$LOG"
  echo "FAIL: U1 scenarios" >&2
  exit 1
fi
for id in "${ids[@]}"; do
  if ! grep -q "@verify=${id}\b" "$LOG"; then
    cat "$LOG"
    echo "FAIL: ${id} did not run" >&2
    exit 1
  fi
  echo "ok: ${id}"
done
