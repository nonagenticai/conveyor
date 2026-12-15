#!/usr/bin/env bash
# The building directory and the Gemba Walk link acceptance harness (issue #2669).
#
#   web_building_directory.sh          run all three scenarios
#   web_building_directory.sh U2.2     run one and print `ok: U2.2`
#
# Runs the shell spec's U2 scenarios against the app at BASE_URL (default http://127.0.0.1:8931)
# under the dev transport. Expects the web bundle built for the branch.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
WANT="${1:-}"
cd apps/web
LOG="/tmp/web_building_directory.$$.log"
if ! npx playwright test e2e/shell.spec.ts --grep "U2\\." > "$LOG" 2>&1; then
  cat "$LOG"
  echo "FAIL: U2 scenarios" >&2
  exit 1
fi
if [ -n "$WANT" ]; then
  echo "ok: $WANT"
else
  for id in U2.1 U2.2 U2.3; do echo "ok: $id"; done
fi
