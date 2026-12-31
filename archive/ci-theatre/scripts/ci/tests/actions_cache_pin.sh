#!/usr/bin/env bash
# actions_cache_pin.sh — actions/cache is pinned to the Node-24 release everywhere.
#
# @verify=actions-cache.1 every actions/cache use in .github/workflows/ pins the v6.1.0 commit
#   whose action.yml declares runs.using: node24.
# @verify=actions-cache.2 no workflow still pins the retired v4.3.0 SHA (node20).
#
# The pin is a full commit SHA (the estate lint forbids tags). This guard fails if a workflow
# reintroduces the retired SHA or drifts to any other commit.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

NEW=55cc8345863c7cc4c66a329aec7e433d2d1c52a9   # v6.1.0 — runs.using: node24
OLD=0057852bfaa89a56745cba8c7296529d2fc39830   # v4.3.0 — node20, forced onto node24

fail() { echo "FAIL: $*" >&2; exit 1; }

# Every actions/cache reference under the workflows must use the new SHA.
refs="$(grep -rhoE 'actions/cache@[0-9a-f]{40}' .github/workflows/ | sort -u || true)"
[ -n "$refs" ] || fail "no actions/cache reference found — the guard is stale"
while IFS= read -r ref; do
  [ "$ref" = "actions/cache@$NEW" ] || fail "unexpected actions/cache pin: $ref"
done <<< "$refs"

# The retired v4.3.0 SHA must appear nowhere under the workflows.
if grep -rqF "actions/cache@$OLD" .github/workflows/; then
  fail "a workflow still pins actions/cache@$OLD (v4.3.0, node20)"
fi

echo "OK: actions/cache pinned to v6.1.0 (node24) in every workflow; v4.3.0 absent"
