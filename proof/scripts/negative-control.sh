#!/usr/bin/env bash
# P2 negative control: the proof's link to the shipped code is real.
#
# Rename `pub fn requires` in the shipped crate, re-extract and build. The
# `#check` in proof/Proof.lean must stop elaborating (`Step.requires` no longer
# exists), so `lake build` FAILS. Then restore the crate, re-extract and assert
# the build is green again.
#
# Safety: the crate source is backed up and restored on EXIT/INT/TERM and the
# translation is regenerated from the restored source, so `git diff` on
# `crates/proof-core` must be empty at the end.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SRC="${REPO_ROOT}/crates/proof-core/src/lib.rs"
PROOF="${REPO_ROOT}/proof"
IMAGE="${IMAGE:-conveyor-proof:local}"
LOG="$(mktemp -t proof-negative-control.XXXXXX)"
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
    # Regenerate the committed translation from the restored source.
    bash "${PROOF}/scripts/extract.sh" >/dev/null 2>&1 || true
  fi
  rm -f "${BACKUP}" "${LOG}"
  exit "${rc}"
}
trap restore EXIT INT TERM

echo "== negative control: rename 'pub fn requires' to 'pub fn requires_renamed'"
perl -0pi -e 's/pub fn requires\b/pub fn requires_renamed/' "${SRC}"
if ! grep -q 'pub fn requires_renamed' "${SRC}"; then
  echo "FAIL: the rename did not apply to ${SRC}"
  exit 1
fi

echo "== re-extracting the renamed crate"
bash "${PROOF}/scripts/extract.sh"

echo "== lake build must FAIL: the #check link is gone"
if lake_build >"${LOG}" 2>&1; then
  echo "FAIL: lake build succeeded after the rename; the proof is not linked to the code"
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
echo "PASS: the rename broke the link, and the source was restored byte-for-byte."
