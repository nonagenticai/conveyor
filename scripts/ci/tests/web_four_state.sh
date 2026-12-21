#!/usr/bin/env bash
# web_four_state.sh — every destination spec names all four states. @verify=UI.5
# @verify=DEBT.5 — the Procedures destination joins the four-state set (#2284).
#
# A destination is covered only when its Playwright spec asserts the empty, error, happy and one
# refusal state. The convention is literal and machine-readable: each state's test title carries
# `[empty]`, `[error]`, `[happy]` or `[refusal]`. A spec missing one is refused by name.
#
# Run: bash scripts/ci/tests/web_four_state.sh                  # the five destination specs
#      bash scripts/ci/tests/web_four_state.sh <spec> [...]     # named specs (the refusal proof)
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

DEFAULT_SPECS=(
  apps/web/e2e/organisation.spec.ts
  apps/web/e2e/processes.spec.ts
  apps/web/e2e/authoring.spec.ts
  apps/web/e2e/improve.spec.ts
  apps/web/e2e/procedures.spec.ts
  apps/web/e2e/data-governance.spec.ts
  apps/web/e2e/execution.spec.ts
)
if [ "$#" -gt 0 ]; then
  SPECS=("$@")
else
  SPECS=("${DEFAULT_SPECS[@]}")
fi

STATES=(empty error happy refusal)
problems=0
for spec in "${SPECS[@]}"; do
  if [ ! -f "$spec" ]; then
    printf 'web_four_state: REFUSED — no such spec: %s\n' "$spec" >&2
    problems=$((problems + 1))
    continue
  fi
  # Only real declarations: a line that opens `test(` / `test.skip(` / `test.only(`.
  titles="$(grep -E '^[[:space:]]*test(\.(skip|only|fixme))?\("' "$spec" || true)"
  for state in "${STATES[@]}"; do
    if ! printf '%s\n' "$titles" | grep -qF "[$state]"; then
      printf 'web_four_state: REFUSED — %s is missing the %s-state case (no test title carries [%s])\n' \
        "$spec" "$state" "$state" >&2
      problems=$((problems + 1))
    fi
  done
done

if [ "$problems" -ne 0 ]; then
  printf 'web_four_state: %d missing state case(s); a destination must assert empty, error, happy and one refusal.\n' \
    "$problems" >&2
  exit 1
fi
printf 'web_four_state: OK — %s spec(s) name all four states (empty, error, happy, refusal).\n' \
  "${#SPECS[@]}"
