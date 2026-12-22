#!/usr/bin/env bash
# meetings_suites.sh — the meeting suites and the /meetings console pass at the head. @verify=UI.11
#
# Inventory mode (default) proves the suites exist and names the exact run. The run itself is a
# CI/lease step: the Rust targets compile through preflight.yml (no local compile on this host),
# and meetings.spec.ts needs the machine-wide browser lease.
#
# Run: bash scripts/ci/tests/meetings_suites.sh          # inventory (no compile, no browser)
#      bash scripts/ci/tests/meetings_suites.sh --run    # CI/lease step: nextest + Playwright
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

REQUIRED=8
mapfile -t TARGETS < <(
  find crates/api/tests -maxdepth 1 -type f -name 'meetings_*.rs' -exec basename {} .rs \; | sort
)
SPEC=apps/web/e2e/meetings.spec.ts

if [ "${#TARGETS[@]}" -lt "$REQUIRED" ]; then
  printf 'meetings_suites: REFUSED — %d meeting suite(s) found, %d required.\n' \
    "${#TARGETS[@]}" "$REQUIRED" >&2
  exit 1
fi
if [ ! -f "$SPEC" ]; then
  printf 'meetings_suites: REFUSED — the /meetings console spec is absent: %s\n' "$SPEC" >&2
  exit 1
fi

if [ "${1:-}" = "--run" ]; then
  echo "meetings_suites: RUN — cargo nextest (preflight's compile) + the leased browser spec."
  for target in "${TARGETS[@]}"; do
    cargo nextest run -p conveyor-api --test integration "${target}::"
  done
  (cd apps/web && npx playwright test e2e/meetings.spec.ts)
  echo "meetings_suites: OK — ${#TARGETS[@]} suites and meetings.spec.ts passed."
  exit 0
fi

printf 'meetings_suites: OK (inventory) — %d meeting suites + %s present.\n' "${#TARGETS[@]}" "$SPEC"
printf '  %s\n' "${TARGETS[@]}"
echo "meetings_suites: RUN STEP — bash scripts/ci/tests/meetings_suites.sh --run (CI/lease)."
