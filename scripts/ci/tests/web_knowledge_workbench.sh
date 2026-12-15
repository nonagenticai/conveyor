#!/usr/bin/env bash
# The knowledge workbench acceptance harness (issue #2670).
#
#   web_knowledge_workbench.sh          run all three scenarios
#   web_knowledge_workbench.sh U3.1     run that scenario and print `ok: U3.1` only when it passed
#
# Runs the knowledge spec's U3 scenarios against the app at BASE_URL (default
# http://127.0.0.1:8931) under the dev transport. Expects the web bundle built for the branch.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
WANT="${1:-}"
cd apps/web
LOG="/tmp/web_knowledge_workbench.$$.log"
trap 'rm -f "$LOG"' EXIT
if [ -n "$WANT" ]; then
  grep_re="@verify=${WANT}\\b"
  ids=("$WANT")
else
  grep_re="@verify=U3\\."
  ids=(U3.1 U3.2 U3.3)
fi
if ! npx playwright test e2e/knowledge.spec.ts --grep "$grep_re" > "$LOG" 2>&1; then
  cat "$LOG"
  echo "FAIL: U3 scenarios" >&2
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
