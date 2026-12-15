#!/usr/bin/env bash
# web_bindings.sh — a web binding resolves to the live record. @verify=UI.14 / @verify=UI.15
#
#   governance_body    the governance body the /meetings console reads (UI.14)
#   programme_cadence  the cadence rows the Portfolio tab reads (UI.15)
#
# The live run is a CI/lease step: it drives the browser against the tenant's own rows. Default
# mode proves the binding's exercising spec is present and names the run, so a missing spec is
# refused here rather than discovered in CI.
#
# Run: bash scripts/ci/tests/web_bindings.sh governance_body
#      RUN_LIVE=1 bash scripts/ci/tests/web_bindings.sh governance_body
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

binding="${1:-}"
case "$binding" in
  governance_body)
    spec=apps/web/e2e/meetings.spec.ts
    grep_pattern="Meetings destination|owner seat"
    ;;
  programme_cadence)
    spec=apps/web/e2e/portfolio.spec.ts
    grep_pattern="cadences render"
    ;;
  *)
    echo "usage: web_bindings.sh <governance_body|programme_cadence>" >&2
    exit 2
    ;;
esac

if [ ! -f "$spec" ]; then
  printf 'web_bindings: REFUSED — %s has no exercising spec: %s\n' "$binding" "$spec" >&2
  exit 1
fi
if ! grep -Eq "$grep_pattern" "$spec"; then
  printf 'web_bindings: REFUSED — %s no longer exercises its live read in %s\n' "$binding" "$spec" >&2
  exit 1
fi

if [ "${RUN_LIVE:-0}" = "1" ]; then
  (cd apps/web && npx playwright test "e2e/$(basename "$spec")" --grep "$grep_pattern")
  printf 'web_bindings: OK — %s resolved to the live record.\n' "$binding"
  exit 0
fi

printf 'web_bindings: OK (inventory) — %s is exercised by %s.\n' "$binding" "$spec"
echo "web_bindings: RUN STEP — RUN_LIVE=1 bash scripts/ci/tests/web_bindings.sh $binding (CI/lease)."
