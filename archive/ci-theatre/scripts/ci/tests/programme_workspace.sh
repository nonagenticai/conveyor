#!/usr/bin/env bash
# programme_workspace.sh — scenario binding inventory for #2444 (programme workspace).
#
# The eleven scenarios of #2444 are Playwright specs (apps/web/e2e/programme.spec.ts and
# outputs.spec.ts), which web.yml executes with a list reporter — no JUnit artifact reaches the
# scenario-attest job. As with web_bindings.sh and meetings_suites.sh, this harness is the
# inventory check the attestation harvests: it proves each scenario id is carried by its
# exercising spec and that spec carries the scenario's test title. The live execution is the
# required `web-gate` run of the full Playwright suite at the PR head.
#
# Run: bash scripts/ci/tests/programme_workspace.sh                     # all eleven
#      bash scripts/ci/tests/programme_workspace.sh programme-workspace-3   # one id
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

filter="${1:-}"
SPEC_DIR=apps/web/e2e
specs=(
  "programme-workspace-1|programme.spec.ts|the workspace header names its path and its Outputs link carries the programme"
  "programme-workspace-2|programme.spec.ts|a programme row opens that programme's workspace"
  "programme-workspace-3|programme.spec.ts|each tab renders its rows or its named empty state"
  "programme-workspace-4|programme.spec.ts|the overview renders the measured metrics projects and pending approvals"
  "programme-workspace-5|programme.spec.ts|a programme without a definition-set project says so"
  "programme-workspace-6|programme.spec.ts|a tranche and its reviews panel render in one tab"
  "programme-workspace-7|programme.spec.ts|a benefit shows its target and latest measurement and a stakeholder its fields"
  "programme-workspace-8|programme.spec.ts|the outputs tab lists the programmes deliverables and its link carries the facet"
  "programme-workspace-9|programme.spec.ts|programme-level and project register rows group by kind"
  "programme-workspace-10|programme.spec.ts|an absent register read names itself"
  "programme-workspace-11|outputs.spec.ts|a request inside the scope appears and one outside does not"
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
