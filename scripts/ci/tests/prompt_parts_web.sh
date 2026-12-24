#!/usr/bin/env bash
# prompt_parts_web.sh — the prompt recipe screen shows the three knowledge parts and creates the
# next draft; the Playwright spec covers preparation policy and eval-evidence inputs. @verify=PMP.8
#
# Inventory mode (default) proves the screen and spec artifacts exist and name the required
# behaviour. The browser run itself is a CI/lease step (no local compile here, browser lease):
#   bash scripts/ci/tests/prompt_parts_web.sh          # inventory (no compile, no browser)
#   bash scripts/ci/tests/prompt_parts_web.sh --run    # CI/lease step: the recipes spec
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

SCREEN=apps/web/src/screens/recipes.rs
SPEC=apps/web/e2e/recipes.spec.ts
MODELS=apps/web/src/models.rs

for needle in \
  "System instructions (procedure)" \
  "Knowledge selection (knowledge)" \
  "Memory selection (context)" \
  "fn preparation_text(" \
  "prompt_recipes.update" \
  "Eval run id (optional)"; do
  if ! grep -qF -- "$needle" "$SCREEN"; then
    printf 'prompt_parts_web: REFUSED — %s is missing %s\n' "$SCREEN" "$needle" >&2
    exit 1
  fi
done
if ! grep -qF -- "prepare: Value" "$MODELS"; then
  printf 'prompt_parts_web: REFUSED — %s does not carry the recipe prepare policy\n' "$MODELS" >&2
  exit 1
fi
if [ ! -f "$SPEC" ]; then
  printf 'prompt_parts_web: REFUSED — the recipes spec is absent: %s\n' "$SPEC" >&2
  exit 1
fi
for needle in "Preparation: mode" "New draft from" "Eval run id"; do
  if ! grep -qF -- "$needle" "$SPEC"; then
    printf 'prompt_parts_web: REFUSED — %s is missing the scenario %s\n' "$SPEC" "$needle" >&2
    exit 1
  fi
done

if [ "${1:-}" = "--run" ]; then
  (cd apps/web && npx playwright test e2e/recipes.spec.ts)
  echo "ok: PMP.8 the prompt recipe screen shows the parts/preparation policy and updates"
  exit 0
fi

echo "ok: PMP.8 prompt recipe screen and recipes.spec.ts inventory present (browser run via --run)"
