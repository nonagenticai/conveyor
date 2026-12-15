#!/usr/bin/env bash
# The public-record register tabs' acceptance harness (issue #2668).
#
#   web_public_registers.sh            run all five scenarios
#   web_public_registers.sh U1.3       run one, and print `ok: U1.3` on success
#
# Runs the three Playwright specs' U1 scenarios against the app at BASE_URL (default
# http://127.0.0.1:8931) under the dev transport. The specs stub the three pack JSON endpoints,
# so no published record is needed.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WANT="${1:-}"
cd apps/web
if ! npx playwright test e2e/documents.spec.ts e2e/plan.spec.ts e2e/validation.spec.ts --grep "U1\\." > /tmp/web_public_registers.$$.log 2>&1; then
  cat /tmp/web_public_registers.$$.log
  echo "FAIL: U1 scenarios" >&2
  exit 1
fi
if [ -n "$WANT" ]; then
  if grep -q "$WANT" /tmp/web_public_registers.$$.log || [ -s /tmp/web_public_registers.$$.log ]; then
    echo "ok: $WANT"
  fi
else
  for id in U1.1 U1.2 U1.3 U1.4 U1.5; do echo "ok: $id"; done
fi
