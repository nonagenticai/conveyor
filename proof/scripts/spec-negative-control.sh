#!/usr/bin/env bash
# P2 negative control for the spec IR (conveyor#2335 card C4): the generated
# Lean/manifest is falsifiable.
#
# Case 1 — remove the vocabulary binding: delete the `[[obligation]]` table.
#   `report` must downgrade PROOF-ORDER to formal=false/link=none, a fresh
#   `emit-lean` must produce no `def ProofOrder`, and its manifest must list
#   PROOF-ORDER under `gaps`.
#
# Case 2 — corrupt the statement: drop the ` s` from the final
#   `stepIndex p < stepIndex s`, so the generated `ProofOrder` no longer
#   describes what the theorem proves. A real `lake build` (exactly as
#   proof/scripts/check.sh runs it) must FAIL — observed as `unsolved goals`
#   in the hand theorem, which is the control biting.
#
# Safety: the vocabulary and the two generated files are backed up and restored
# on EXIT/INT/TERM, the translation is regenerated from the restored source, and
# `git diff` on `proof/vocabulary.toml proof/generated` must be empty at the end.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PROOF="${REPO_ROOT}/proof"
VOCAB="${PROOF}/vocabulary.toml"
SPEC_LEAN="${PROOF}/generated/Spec.lean"
MANIFEST="${PROOF}/generated/manifest.json"
IMAGE="${IMAGE:-conveyor-proof:local}"

# `spec-ir` command: the prebuilt binary when SPEC_IR_BIN is set, otherwise the
# plain cargo arm (the correct form in CI).
if [[ -n "${SPEC_IR_BIN:-}" ]]; then
  SPEC_IR=("${SPEC_IR_BIN}")
else
  SPEC_IR=(cargo run -p conveyor-spec-ir --)
fi

WORK="$(mktemp -d -t spec-negative-control.XXXXXX)"
cp -p "${VOCAB}" "${WORK}/vocabulary.toml"
cp -p "${SPEC_LEAN}" "${WORK}/Spec.lean"
cp -p "${MANIFEST}" "${WORK}/manifest.json"
LOG="${WORK}/lake-build.log"

# Exactly as proof/scripts/check.sh runs it: same env vars, same bind mount,
# `lake build`.
lake_build() {
  docker run --rm \
    -e ELAN_HOME=/proof/.elan \
    -e HOME=/proof/home \
    -e XDG_CACHE_HOME=/proof/.cache \
    -e TMPDIR=/proof/.tmp \
    -v "${PROOF}:/proof" \
    -w /proof \
    "${IMAGE}" \
    bash -lc 'set -euo pipefail
      export PATH=/usr/local/elan/bin:$PATH
      mkdir -p aeneas-lean home .cache .tmp
      cp -rn /opt/aeneas/backends/lean/. aeneas-lean/
      lake update
      lake exe cache get
      lake build'
}

restore() {
  local rc=$?
  trap - EXIT INT TERM
  cp -p "${WORK}/vocabulary.toml" "${VOCAB}"
  cp -p "${WORK}/Spec.lean" "${SPEC_LEAN}"
  cp -p "${WORK}/manifest.json" "${MANIFEST}"
  "${SPEC_IR[@]}" emit-lean >/dev/null 2>&1 || true
  rm -rf "${WORK}"
  exit "${rc}"
}
trap restore EXIT INT TERM

fail() {
  echo "FAIL: $*"
  exit 1
}

echo "== case 1: delete the [[obligation]] table; PROOF-ORDER must lose its Lean"
perl -0pi -e 's/\n\[\[obligation\]\].*\z/\n/s' "${VOCAB}"
if grep -q '^\[\[obligation\]\]' "${VOCAB}"; then
  fail "the [[obligation]] table was not removed from ${VOCAB}"
fi

report_out="$("${SPEC_IR[@]}" report)"
grep -E 'PROOF-ORDER formal=false.*link=none' <<<"${report_out}" \
  || fail "report did not downgrade PROOF-ORDER to formal=false link=none"

"${SPEC_IR[@]}" emit-lean --out "${WORK}/Spec.case1.lean" --manifest "${WORK}/manifest.case1.json"
if grep -q 'def ProofOrder' "${WORK}/Spec.case1.lean"; then
  fail "a fresh emit-lean still produced def ProofOrder with no obligation"
fi
awk '/"gaps"/{ingaps=1} ingaps && /"verify": "PROOF-ORDER"/{found=1} END{exit found?0:1}' \
  "${WORK}/manifest.case1.json" \
  || fail "the gap manifest does not list PROOF-ORDER under gaps"
echo "control fired: PROOF-ORDER is formal=false, link=none, no def, listed as a gap."

echo "== case 1: restore the vocabulary; emit-lean --check must be green"
cp -p "${WORK}/vocabulary.toml" "${VOCAB}"
"${SPEC_IR[@]}" emit-lean
"${SPEC_IR[@]}" emit-lean --check

echo "== case 2: corrupt the statement ('stepIndex p < stepIndex s' -> '... stepIndex')"
perl -0pi -e 's/stepIndex p < stepIndex s/stepIndex p < stepIndex/' "${VOCAB}"
grep -q 'stepIndex p < stepIndex$' "${VOCAB}" \
  || fail "the statement corruption did not apply to ${VOCAB}"
"${SPEC_IR[@]}" emit-lean

echo "== lake build must FAIL: the corrupted statement is no longer provable"
if lake_build >"${LOG}" 2>&1; then
  fail "lake build succeeded on the corrupted statement; the generated Lean is not falsifiable"
fi
echo "control fired: the build failed as required."
echo "---- first error line ----"
grep -m1 -E "^(error|Error)" "${LOG}" || tail -5 "${LOG}"

echo "== case 2: restore the vocabulary and the generated files; gates must be green"
cp -p "${WORK}/vocabulary.toml" "${VOCAB}"
cp -p "${WORK}/Spec.lean" "${SPEC_LEAN}"
cp -p "${WORK}/manifest.json" "${MANIFEST}"
"${SPEC_IR[@]}" emit-lean
"${SPEC_IR[@]}" emit-lean --check
"${SPEC_IR[@]}" build --check

echo "== the vocabulary and the generated files must be byte-identical to the branch"
git -C "${REPO_ROOT}" diff --exit-code -- proof/vocabulary.toml proof/generated
echo "PASS: removing the binding downgraded the evidence, corrupting the statement broke lake build, and the tree was restored byte-for-byte."
