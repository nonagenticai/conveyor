#!/usr/bin/env bash
# The building directory and the Gemba Walk link acceptance harness (issue #2669).
#
#   web_building_directory.sh          run all three scenarios
#   web_building_directory.sh U2.2     run that scenario and print `ok: U2.2` only when it passed
#
# Runs the shell spec's U2 scenarios against the app at BASE_URL (default http://127.0.0.1:8931)
# under the dev transport. Expects the web bundle built for the branch.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
WANT="${1:-}"
cd apps/web
LOG="/tmp/web_building_directory.$$.log"
trap 'rm -f "$LOG"' EXIT
if [ -n "$WANT" ]; then
  grep_re="@verify=${WANT}\\b"
  ids=("$WANT")
else
  grep_re="@verify=U2\\."
  ids=(U2.1 U2.2 U2.3)
fi
if ! npx playwright test e2e/shell.spec.ts --grep "$grep_re" > "$LOG" 2>&1; then
  cat "$LOG"
  echo "FAIL: U2 scenarios" >&2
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
