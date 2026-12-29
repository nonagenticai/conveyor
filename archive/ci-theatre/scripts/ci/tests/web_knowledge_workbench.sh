#!/usr/bin/env bash
# web_knowledge_workbench.sh — scenario binding inventory for #2670 (knowledge workbench).
#
# The three scenarios of #2670 are Playwright specs (apps/web/e2e/knowledge.spec.ts), which
# web.yml executes with a list reporter — no JUnit artifact reaches the scenario-attest job. As
# with portfolio_workspace.sh and programme_workspace.sh, this harness is the inventory check
# the attestation harvests: it proves each scenario id is carried by its exercising spec and
# that spec carries the scenario's test title. The live execution is the required `web-gate`
# run of the full Playwright suite at the PR head.
#
# Run: bash scripts/ci/tests/web_knowledge_workbench.sh          # all three
#      bash scripts/ci/tests/web_knowledge_workbench.sh U3.2     # one id
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

filter="${1:-}"
spec=apps/web/e2e/knowledge.spec.ts
rows=(
  "U3.1|the workbench URL names the flow and survives reload and back"
  "U3.2|the run's Context panel shows the recorded fields and names the gate"
  "U3.3|an object opens evaluation filtered to its subject"
)

fail=0
ran=0
for row in "${rows[@]}"; do
  IFS='|' read -r id title <<<"$row"
  if [ -n "$filter" ] && [ "$filter" != "$id" ]; then
    continue
  fi
  ran=$((ran + 1))
  if [ ! -f "$spec" ] || ! grep -Fq -- "test(\"@verify=${id} ${title}\"" "$spec"; then
    echo "FAIL: $id (no tagged Playwright test '$title' in $spec)"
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
