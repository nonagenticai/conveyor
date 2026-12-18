#!/usr/bin/env bash
# @verify=SEEDCLEAN.1.1 — the seedproof receipt, validator and design-pack entry are retired.
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$root"

test ! -e scripts/ci/tests/seed_proof.sh
test ! -d docs/evidence/seedproof
if grep -q "seed_proof" scripts/ci/design-pack.sh; then
  echo "seed_scaffolding_retired: design-pack.sh still names seed_proof" >&2
  exit 1
fi
bash scripts/ci/design-pack.sh --self-test
echo "ok: SEEDCLEAN.1.1 the seedproof receipt, validator and design-pack entry are retired"
