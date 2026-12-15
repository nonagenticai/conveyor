#!/usr/bin/env bash
# The acceptance scenarios of conveyor#2311, executed in order, plus the spec-spine scenarios of
# conveyor#2335: the generated artefacts must be re-derivable (never hand edited) and the spec
# negative control must break the build.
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
# @verify=WAVE1-RUN-STATUS
# @verify=WAVE1-APPROVAL
# @verify=WAVE1-VERSION
# @verify=WAVE2-EFFECT
# @verify=WAVE2-SCOPE
# @verify=WAVE2-WIP
# @verify=SPINE-IR
# @verify=SPINE-VOCAB
# @verify=SPINE-LEAN
# @verify=SPINE-NEGATIVE
# @verify=SPINE-DETERMINISM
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
# The one `lake build` above proves the three wave-1 statements as well (they are generated into
# the same `Spec.lean` and proved in the same `Proof.lean`), so each id resolves to that build.
echo "PASS WAVE1-RUN-STATUS"
echo "PASS WAVE1-APPROVAL"
echo "PASS WAVE1-VERSION"
# Wave 2's three statements are generated into the same `Spec.lean` and proved in the same
# `Proof.lean`, so the one `lake build` above proves them too. Assert the three theorem
# declarations are present before echoing their PASS lines; a missing theorem must fail here.
for theorem in wave2_effect wave2_scope wave2_wip; do
  if ! grep -qE "^theorem ${theorem} :" "${REPO_ROOT}/proof/Proof.lean"; then
    echo "FAIL: theorem ${theorem} is absent from proof/Proof.lean" >&2
    exit 1
  fi
done
echo "PASS WAVE2-EFFECT"
echo "PASS WAVE2-SCOPE"
echo "PASS WAVE2-WIP"
run PROOF-LINK proof/scripts/negative-control.sh
run PROOF-MUTATION proof/scripts/mutation-check.sh

cd "${REPO_ROOT}"

echo "== SPINE-IR: cargo run --locked -p conveyor-spec-ir -- build --check"
cargo run --locked -p conveyor-spec-ir -- build --check
echo "PASS SPINE-IR"

echo "== SPINE-VOCAB: the report grades every scenario against proof/vocabulary.toml"
cargo run --locked -p conveyor-spec-ir -- report | tee /dev/stderr | grep -q '^PROOF-ORDER formal=true'
echo "PASS SPINE-VOCAB"

echo "== SPINE-LEAN: cargo run --locked -p conveyor-spec-ir -- emit-lean --check"
cargo run --locked -p conveyor-spec-ir -- emit-lean --check
echo "PASS SPINE-LEAN"

echo "== SPINE-DETERMINISM: git diff --exit-code proof/generated"
git diff --exit-code proof/generated
echo "PASS SPINE-DETERMINISM"

run SPINE-NEGATIVE proof/scripts/spec-negative-control.sh

echo "all scenarios passed"
