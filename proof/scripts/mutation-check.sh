#!/usr/bin/env bash
# P4 mutation control: the theorem is not vacuous.
#
# Mutate one arm of `Step::requires` so the proven order is violated, re-extract
# and build. `requires_precedes` must no longer be provable, so `lake build`
# FAILS. Then restore the crate, re-extract and assert green again.
#
# The mutation used is `Ci` requiring `Merge` instead of `PullRequest`: the
# extracted slice then contains a step (index 3) that does not precede `Ci`
# (index 2), which is exactly what the theorem forbids.
#
# Safety: same shape as negative-control.sh — the crate source is backed up and
# restored on EXIT/INT/TERM, the translation is regenerated from the restored
# source, and `git diff` on `crates/proof-core` must be empty at the end.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SRC="${REPO_ROOT}/crates/proof-core/src/lib.rs"
PROOF="${REPO_ROOT}/proof"
IMAGE="${IMAGE:-conveyor-proof:local}"
LOG="$(mktemp -t proof-mutation-check.XXXXXX)"
BACKUP="$(mktemp -t proof-core-lib.XXXXXX)"
cp -p "${SRC}" "${BACKUP}"

lake_build() {
  docker run --rm \
    -e ELAN_HOME=/proof/.elan -e HOME=/proof/home \
    -e XDG_CACHE_HOME=/proof/.cache -e TMPDIR=/proof/.tmp \
    -v "${PROOF}:/proof" -w /proof "${IMAGE}" \
    bash -lc 'set -euo pipefail; export PATH=/usr/local/elan/bin:$PATH; lake build'
}

restore() {
  local rc=$?
  trap - EXIT INT TERM
  if ! cmp -s "${SRC}" "${BACKUP}"; then
    cp -p "${BACKUP}" "${SRC}"
    bash "${PROOF}/scripts/extract.sh" >/dev/null 2>&1 || true
  fi
  rm -f "${BACKUP}" "${LOG}"
  exit "${rc}"
}
trap restore EXIT INT TERM

echo "== mutation control: Ci requires Merge instead of PullRequest"
perl -0pi -e 's/Self::Ci => &\[Self::PullRequest\]/Self::Ci => &[Self::Merge]/' "${SRC}"
if ! grep -q 'Self::Ci => &\[Self::Merge\]' "${SRC}"; then
  echo "FAIL: the mutation did not apply to ${SRC}"
  exit 1
fi

echo "== re-extracting the mutated crate"
bash "${PROOF}/scripts/extract.sh"

echo "== lake build must FAIL: requires_precedes is no longer provable"
if lake_build >"${LOG}" 2>&1; then
  echo "FAIL: lake build succeeded on the mutated requires; the theorem is vacuous"
  echo "---- build tail ----"
  tail -20 "${LOG}"
  exit 1
fi
echo "control fired: the build failed as required."
echo "---- first error line ----"
grep -m1 -E "^(error|Error)" "${LOG}" || tail -5 "${LOG}"

echo "== restoring the shipped source and re-extracting"
cp -p "${BACKUP}" "${SRC}"
bash "${PROOF}/scripts/extract.sh"

echo "== lake build must be green again"
lake_build

echo "== the shipped source must be byte-identical to the branch"
git -C "${REPO_ROOT}" diff --exit-code -- crates/proof-core
echo "PASS: the mutation broke the theorem, and the source was restored byte-for-byte."
