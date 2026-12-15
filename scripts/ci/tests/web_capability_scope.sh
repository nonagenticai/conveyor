#!/usr/bin/env bash
# web_capability_scope.sh — scenario binding inventory for #2672 (capability scope tab).
#
# The U6.1 scenario is a Playwright spec (apps/web/e2e/programme.spec.ts), which web.yml executes
# with a list reporter — no JUnit artifact reaches the scenario-attest job. As with
# portfolio_workspace.sh and programme_workspace.sh, this harness is the inventory check the
# attestation harvests: it proves the scenario id is carried by its exercising spec and that
# spec carries the scenario's test title. The served scope record is also checked against its
# authored source. The live execution is the required `web-gate` run at the PR head.
#
# Run: bash scripts/ci/tests/web_capability_scope.sh          # U6.1
#      bash scripts/ci/tests/web_capability_scope.sh U6.1
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
WANT="${1:-U6.1}"
if [ "$WANT" != "U6.1" ]; then
  echo "FAIL: unknown scenario ${WANT}" >&2
  exit 2
fi
node docs/design/scripts/build-scope-json.cjs --check
spec=apps/web/e2e/programme.spec.ts
title="the capability scope renders the envelope with measured status, or not measured when the record is absent"
tag_prefix='@verify='
if [ ! -f "$spec" ] || ! grep -Fq -- "test(\"${tag_prefix}U6.1 ${title}\"" "$spec"; then
  echo "FAIL: U6.1 (no tagged Playwright test '${title}' in ${spec})" >&2
  exit 1
fi
echo "ok: U6.1"
