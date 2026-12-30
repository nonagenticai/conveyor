#!/usr/bin/env bash
# web_public_registers.sh — scenario binding inventory for #2668 (the public-record registers).
#
# The five scenarios are Playwright specs (apps/web/e2e/documents.spec.ts, plan.spec.ts and
# validation.spec.ts), which web.yml executes with a list reporter — no JUnit artifact reaches
# the scenario-attest job. As with programme_workspace.sh, this harness is the inventory check
# the attestation harvests: each scenario id is carried by its exercising spec and the spec
# carries the scenario's test title. The live execution is the required `web-gate` run of the
# full Playwright suite at the PR head.
#
# Run: bash scripts/ci/tests/web_public_registers.sh             # all five
#      bash scripts/ci/tests/web_public_registers.sh U1.3       # one id
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

filter="${1:-}"
SPEC_DIR=apps/web/e2e
specs=(
  "U1.1|documents.spec.ts|the standards tab renders the served record and filters from the URL"
  "U1.2|documents.spec.ts|an unpublished standards record is named, never an empty table"
  "U1.3|plan.spec.ts|open issues are grouped by readiness and owning project"
  "U1.4|validation.spec.ts|checks collapse to the latest run and a cancelled run is not a failure"
  "U1.5|validation.spec.ts|a stale snapshot and an unknown coverage reading are labelled"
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
