#!/usr/bin/env bash
# @verify=SEEDCLEAN.1.1 — the seedproof receipt, validator and design-pack entry are retired.
# @verify=PLANDEL.4.2 — this guard is wired into the design-pack data list and its self-test passes.
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$root"

test ! -e scripts/ci/tests/seed_proof.sh
test ! -d docs/evidence/seedproof
if grep -q "seed_proof" scripts/ci/design-pack.sh; then
  echo "seed_scaffolding_retired: design-pack.sh still names seed_proof" >&2
  exit 1
fi
if ! grep -q "scripts/ci/tests/seed_scaffolding_retired.sh" scripts/ci/design-pack.sh; then
  echo "seed_scaffolding_retired: design-pack.sh does not list this guard" >&2
  exit 1
fi
bash scripts/ci/design-pack.sh --self-test
echo "ok: SEEDCLEAN.1.1 the seedproof receipt, validator and design-pack entry are retired"
echo "ok: PLANDEL.4.2 seed_scaffolding_retired.sh is wired into design-pack and design-pack --self-test passes"
