#!/usr/bin/env bash
# The capability-scope tab acceptance harness (issue #2672).
#
#   web_capability_scope.sh          run the U6.1 scenario
#   web_capability_scope.sh U6.1     run it and print `ok: U6.1` only when it passed
#
# Runs the programme spec's U6.1 scenario against the app at BASE_URL (default
# http://127.0.0.1:8931) under the dev transport. Expects the web bundle built for the branch.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
WANT="${1:-}"
if [ -n "$WANT" ] && [ "$WANT" != "U6.1" ]; then
  echo "FAIL: unknown scenario ${WANT}" >&2
  exit 2
fi
# The served scope record is generated from the authored scope.js; a stale record fails here.
node docs/design/scripts/build-scope-json.cjs --check
cd apps/web
LOG="/tmp/web_capability_scope.$$.log"
trap 'rm -f "$LOG"' EXIT
if ! npx playwright test e2e/programme.spec.ts --grep "@verify=U6\.1\\b" > "$LOG" 2>&1; then
  cat "$LOG"
  echo "FAIL: U6.1 scenario" >&2
  exit 1
fi
if ! grep -q "@verify=U6\.1\b" "$LOG"; then
  cat "$LOG"
  echo "FAIL: U6.1 did not run" >&2
  exit 1
fi
echo "ok: U6.1"
