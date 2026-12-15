#!/usr/bin/env bash
# web_building_directory.sh — scenario binding inventory for #2669 (the building directory).
#
# The three scenarios are Playwright specs (apps/web/e2e/shell.spec.ts), which web.yml executes
# with a list reporter — no JUnit artifact reaches the scenario-attest job. As with
# programme_workspace.sh, this harness is the inventory check the attestation harvests: each
# scenario id is carried by its exercising spec and the spec carries the scenario's test title.
# The live execution is the required `web-gate` run of the full Playwright suite at the PR head.
#
# Run: bash scripts/ci/tests/web_building_directory.sh             # all three
#      bash scripts/ci/tests/web_building_directory.sh U2.2        # one id
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

filter="${1:-}"
SPEC_DIR=apps/web/e2e
specs=(
  "U2.1|shell.spec.ts|every destination has exactly one home room in the building directory"
  "U2.2|shell.spec.ts|a room with no route is named not yet live, and a routed room opens its destination"
  "U2.3|shell.spec.ts|the Gemba Walk link appears only when the server names the game host"
)

fail=0
ran=0
for row in "${specs[@]}"; do
  IFS='|' read -r id spec title <<<"$row"
  if [ -n "$filter" ] && [ "$filter" != "$id" ]; then
    continue
  fi
  ran=$((ran + 1))
  path="$SPEC_DIR/$spec"
  tag="@verify=${id}"
  if [ ! -f "$path" ]; then
    echo "FAIL: $id (spec absent: $path)"
    fail=1
    continue
  fi
  if ! grep -Fq -- "$tag" "$path" || ! grep -Fq -- "$title" "$path"; then
    echo "FAIL: $id (no tagged Playwright test '$title' in $path)"
    fail=1
    continue
  fi
  if ! grep -Fq -- "test(\"$tag $title\"" "$path" && ! grep -Fq -- "test(\"$title\"" "$path"; then
    echo "FAIL: $id (no test(\"$tag $title\") in $path)"
    fail=1
    continue
  fi
  echo "ok: $id"
done

if [ "$ran" -eq 0 ]; then
  echo "FAIL: unknown filter: ${filter}" >&2
  exit 2
fi
exit "$fail"
