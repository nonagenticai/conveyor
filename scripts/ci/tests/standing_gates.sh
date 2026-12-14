#!/usr/bin/env bash
# The package-C shell gates are standing CI checks, not scripts nobody runs (#2592).
#
# @verify=GATE.WIRE.1 — each listed command is named in scripts/ci/design-pack.sh's CI list and
# passes hermetically when run.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

fail=0
commands=(
  "bash scripts/ci/tests/no_second_vector_store.sh"
  "bash scripts/ci/tests/seed_workflows.sh"
  "bash scripts/ci/tests/seed_workflows.sh --bus-proof"
  "bash scripts/ci/tests/seed_workflows.sh --rls"
  "bash scripts/ci/tests/seed_workflows.sh --retention"
  "bash scripts/ci/tests/seed_workflows.sh --decisions"
  "bash scripts/ci/tests/package_c_review.sh"
  "bash scripts/ci/tests/t17_gate.sh"
)
for command in "${commands[@]}"; do
  if ! grep -Fq "\"$command\"" scripts/ci/design-pack.sh; then
    echo "FAIL: '$command' is not named in scripts/ci/design-pack.sh" >&2
    fail=1
  fi
  if ! bash -c "$command" >/dev/null 2>&1; then
    echo "FAIL: '$command' failed when run" >&2
    fail=1
  fi
done
[ "$fail" -eq 0 ] || exit 1
echo "ok: GATE.WIRE.1 all ${#commands[@]} package-C checks are wired in design-pack.sh and pass"
echo "standing gates: all ${#commands[@]} package-C checks are wired and pass"
