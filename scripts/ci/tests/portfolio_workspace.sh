#!/usr/bin/env bash
# portfolio_workspace.sh — scenario binding inventory for #2598 (portfolio workspace).
#
# The eight scenarios of #2598 are Playwright specs (apps/web/e2e/portfolio.spec.ts), which
# web.yml executes with a list reporter — no JUnit artifact reaches the scenario-attest job. As
# with programme_workspace.sh, web_bindings.sh and meetings_suites.sh, this harness is the
# inventory check the attestation harvests: it proves each scenario id is carried by its
# exercising spec and that spec carries the scenario's test title. The live execution is the
# required `web-gate` run of the full Playwright suite at the PR head.
#
# Run: bash scripts/ci/tests/portfolio_workspace.sh                     # all eight
#      bash scripts/ci/tests/portfolio_workspace.sh portfolio-tabs-3   # one id
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

filter="${1:-}"
SPEC_DIR=apps/web/e2e
specs=(
  "portfolio-tabs-1|portfolio.spec.ts|the selected tab follows the URL and defaults to Overview"
  "portfolio-tabs-2|portfolio.spec.ts|all six tabs render their rows or their named empty state"
  "portfolio-tabs-3|portfolio.spec.ts|typed dependency edges render from to and kind scoped to the programme"
  "portfolio-tabs-4|portfolio.spec.ts|a project with no dependency edge names the empty set"
  "portfolio-tabs-5|portfolio.spec.ts|the level selector narrows the delivery view to a programme and a project"
  "portfolio-tabs-6|portfolio.spec.ts|the portfolio level names the recorded dates honestly and draws no Gantt"
  "portfolio-tabs-7|portfolio.spec.ts|the existing panels render in the Programme and Backlog tabs"
  "portfolio-tabs-8|portfolio.spec.ts|the existing empty error and refusal states remain honest"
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
  if ! grep -Fq -- "test(\"$title\"" "$path" && ! grep -Fq -- "test(\"$tag $title\"" "$path"; then
    echo "FAIL: $id (no test(\"$title\") in $path)"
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
