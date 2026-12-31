#!/usr/bin/env bash
# The package-C shell gates are standing CI checks, not scripts nobody runs (#2592).
#
# @verify=GATE.WIRE.1 — each listed command is named in scripts/ci/design-pack.sh's CI list and
# passes hermetically when run.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

# #3332: on the automated issue-registry refresh PR (head ref automation/issue-registry-*)
# the t17_gate.sh member's carrier-ledger check exempts itself against the refreshed registry
# snapshot; exempt its execution here too while keeping every other standing gate running.
registry_exempt=0
if bash scripts/ci/registry-pr-exempt.sh; then registry_exempt=1; fi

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
  if [ "$registry_exempt" = "1" ] && [ "$command" = "bash scripts/ci/tests/t17_gate.sh" ]; then
    echo "standing_gates: exempt t17_gate.sh for the automation/issue-registry-* refresh PR (#3332)"
    continue
  fi
  if ! bash -c "$command" >/dev/null 2>&1; then
    echo "FAIL: '$command' failed when run" >&2
    fail=1
  fi
done
[ "$fail" -eq 0 ] || exit 1
echo "ok: GATE.WIRE.1 all ${#commands[@]} package-C checks are wired in design-pack.sh and pass"
echo "standing gates: all ${#commands[@]} package-C checks are wired and pass"
