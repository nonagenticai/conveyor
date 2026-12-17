#!/usr/bin/env bash
# P2 negative control: the proof's link to the shipped code is real.
#
# Rename a kernel item in the shipped crate, then run `extract.sh`. With the
# declared link descriptors, an absent item is a named error: extraction must
# exit non-zero with `<descriptor>: item <item> is absent from <source>` BEFORE
# any Charon/Aeneas call or `lake build`. Then restore the source, re-extract
# and assert `lake build` is green again.
#
# Controls:
#   requires          -> legacy.toml            (crates/proof-core/src/lib.rs)
#   decide_move       -> svc-10.2.toml          (crates/proof-core/src/board.rs)
#   decide_separation -> svc-08.2.toml          (crates/proof-core/src/approval.rs)
#
# Safety: every crate source is backed up and restored on EXIT/INT/TERM and the
# translation is regenerated from the restored source, so `git diff` on
# `crates/proof-core` must be empty at the end.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SRC="${REPO_ROOT}/crates/proof-core/src/lib.rs"
BOARD_SRC="${REPO_ROOT}/crates/proof-core/src/board.rs"
APPROVAL_SRC="${REPO_ROOT}/crates/proof-core/src/approval.rs"
PROOF="${REPO_ROOT}/proof"
IMAGE="${IMAGE:-conveyor-proof:local}"
LOG="$(mktemp -t proof-negative-control.XXXXXX)"
BACKUP="$(mktemp -t proof-core-lib.XXXXXX)"
BOARD_BACKUP="$(mktemp -t proof-core-board.XXXXXX)"
APPROVAL_BACKUP="$(mktemp -t proof-core-approval.XXXXXX)"
cp -p "${SRC}" "${BACKUP}"
cp -p "${BOARD_SRC}" "${BOARD_BACKUP}"
cp -p "${APPROVAL_SRC}" "${APPROVAL_BACKUP}"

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
  local changed=0
  if ! cmp -s "${SRC}" "${BACKUP}"; then cp -p "${BACKUP}" "${SRC}"; changed=1; fi
  if ! cmp -s "${BOARD_SRC}" "${BOARD_BACKUP}"; then cp -p "${BOARD_BACKUP}" "${BOARD_SRC}"; changed=1; fi
  if ! cmp -s "${APPROVAL_SRC}" "${APPROVAL_BACKUP}"; then cp -p "${APPROVAL_BACKUP}" "${APPROVAL_SRC}"; changed=1; fi
  if [ "${changed}" -eq 1 ]; then
    # Regenerate the committed translation from the restored source.
    bash "${PROOF}/scripts/extract.sh" >/dev/null 2>&1 || true
  fi
  rm -f "${BACKUP}" "${BOARD_BACKUP}" "${APPROVAL_BACKUP}" "${LOG}"
  exit "${rc}"
}
trap restore EXIT INT TERM

# expect_extract_refusal <label> <source-file> <source-rel> <perl-substitution>
#                         <renamed-marker> <descriptor> <item>
expect_extract_refusal() {
  local label="$1" file="$2" source_rel="$3" expr="$4" marker="$5" descriptor="$6" item="$7"
  echo "== negative control: ${label}"
  perl -0pi -e "${expr}" "${file}"
  if ! grep -qF -- "${marker}" "${file}"; then
    echo "FAIL: the ${label} rename did not apply to ${file}"
    exit 1
  fi

  echo "== extract.sh must FAIL naming the descriptor and item (before lake build)"
  local output="" rc=0
  output="$(bash "${PROOF}/scripts/extract.sh" 2>&1)" || rc=$?
  if [ "${rc}" -eq 0 ]; then
    echo "FAIL: extract.sh succeeded after the rename; the link does not drive extraction"
    exit 1
  fi
  local expected="${descriptor}: item ${item} is absent from ${source_rel}"
  if ! grep -qF -- "${expected}" <<<"${output}"; then
    echo "FAIL: extract.sh failed without the named error '${expected}'"
    echo "---- extract output ----"
    printf '%s\n' "${output}"
    exit 1
  fi
  echo "control fired: ${expected}"
}

restore_and_verify() {
  local label="$1" file="$2" backup="$3"
  echo "== restoring the shipped source (${label}) and re-extracting"
  cp -p "${backup}" "${file}"
  bash "${PROOF}/scripts/extract.sh"
  echo "== lake build must be green again (${label})"
  lake_build
}

# 1. requires (legacy.toml, lib.rs)
expect_extract_refusal \
  "requires" \
  "${SRC}" \
  "crates/proof-core/src/lib.rs" \
  's/pub fn requires\b/pub fn requires_renamed/' \
  'pub fn requires_renamed' \
  "proof/links/legacy.toml" \
  "conveyor_proof_core::Step::requires"
restore_and_verify "requires" "${SRC}" "${BACKUP}"

# 2. decide_move (svc-10.2.toml, board.rs)
expect_extract_refusal \
  "decide_move" \
  "${BOARD_SRC}" \
  "crates/proof-core/src/board.rs" \
  's/pub fn decide_move\b/pub fn decide_move_renamed/' \
  'pub fn decide_move_renamed' \
  "proof/links/svc-10.2.toml" \
  "conveyor_proof_core::board::decide_move"
restore_and_verify "decide_move" "${BOARD_SRC}" "${BOARD_BACKUP}"

# 3. decide_separation (svc-08.2.toml, approval.rs)
expect_extract_refusal \
  "decide_separation" \
  "${APPROVAL_SRC}" \
  "crates/proof-core/src/approval.rs" \
  's/pub fn decide_separation\b/pub fn decide_separation_renamed/' \
  'pub fn decide_separation_renamed' \
  "proof/links/svc-08.2.toml" \
  "conveyor_proof_core::approval::decide_separation"
restore_and_verify "decide_separation" "${APPROVAL_SRC}" "${APPROVAL_BACKUP}"

echo "== the shipped source must be byte-identical to the branch"
git -C "${REPO_ROOT}" diff --exit-code -- crates/proof-core
echo "PASS: every rename failed extraction with its named error, and the source was restored byte-for-byte."
