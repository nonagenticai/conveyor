#!/usr/bin/env bash
# The four acceptance scenarios of conveyor#2311, executed in order.
#
# Each tag below is the binding the PR contract resolves: the scenario's `Verify:` line runs the
# same script this test runs. The controls are the point of the unit — a green build alone proves
# nothing, so the run is only a pass when a renamed function and a mutated prerequisite both
# turn the proof red, and the shipped source is restored byte-for-byte afterwards.
#
# @verify=PROOF-TOOLCHAIN
# @verify=PROOF-LINK
# @verify=PROOF-ORDER
# @verify=PROOF-MUTATION
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

run() {
  local name="$1" script="$2"
  echo "== ${name}: bash ${script}"
  bash "${REPO_ROOT}/${script}"
  echo "PASS ${name}"
}

run PROOF-TOOLCHAIN proof/scripts/build.sh
run PROOF-ORDER proof/scripts/check.sh
run PROOF-LINK proof/scripts/negative-control.sh
run PROOF-MUTATION proof/scripts/mutation-check.sh

echo "all four scenarios passed"
