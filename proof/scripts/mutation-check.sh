#!/usr/bin/env bash
# P4 mutation control: each extracted decision is non-vacuous (#2422 wave 1, #2579 wave 2).
#
# One mutation per new decision function, each flipping the comparison or the verdict the
# generated theorem is about:
#   run      : `RunStatus::may_transition_to`'s wildcard `=> false` becomes `=> true`
#   approval : `decide`'s `approvals >= required` becomes `approvals > required`
#   version  : `tolerated`'s `EmbeddedChecksumChanged => false` becomes `=> true`
#   effect   : `ceiling_permits`'s `<=` becomes `<`
#   scope    : `EvalsApprove`'s literal `Role::Admin => true` becomes `=> false`
#   wip      : `wip_slots`'s capped `Remaining(cap.saturating_sub(busy))` becomes `Remaining(cap)`
#
# For each: mutate the shipped source, re-extract (Charon → Aeneas) and run `lake build`; the
# build MUST FAIL, because the corresponding generated statement is now false. The `step` control
# (`Ci` requires `Merge`) is kept from #2311 so PROOF-ORDER stays covered too.
#
# Safety: the crate source is backed up before the first mutation and restored on EXIT/INT/TERM;
# the translation is regenerated from the restored source; and the script ends with
# `git diff --exit-code -- crates/proof-core proof/extracted/ProofCore.lean`, so the branch's
# source and the Lean TRANSLATION are byte-identical to what was checked out. The `.llbc` binary
# is NOT a reproducibility surface and is not compared: its bytes embed Charon's
# `target_information` (`aarch64` on a developer host, `x86_64` on GitHub's `ubuntu-latest`), so a
# fresh extraction differs across architectures even for identical Rust source. The script
# restores the committed `.llbc` from git after the last re-extraction instead.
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
  # The `.llbc` embeds Charon's `target_information`, so a fresh extraction never matches the
  # committed bytes off-arch; the checked-out artefacts are the restoration truth. Restore both
  # so an interrupt still leaves a clean tree.
  git -C "${REPO_ROOT}" checkout -- proof/extracted/proof_core.llbc proof/extracted/ProofCore.lean 2>/dev/null || true
  rm -f "${BACKUP}" "${LOG}"
  exit "${rc}"
}
trap restore EXIT INT TERM

# name|perl substitution|string that must appear after the substitution
MUTATIONS=(
  "run: may_transition_to wildcard := true|s/            _ => false,/            _ => true,/|_ => true,"
  "approval: decide >= becomes >|s/if approvals >= required \{/if approvals > required {/|if approvals > required {"
  "version: tolerated EmbeddedChecksumChanged := true|s/AppliedVersionCase::EmbeddedChecksumChanged => false,/AppliedVersionCase::EmbeddedChecksumChanged => true,/|AppliedVersionCase::EmbeddedChecksumChanged => true,"
  "order: Ci requires Merge|s/Self::Ci => &\[Self::PullRequest\]/Self::Ci => &[Self::Merge]/|Self::Ci => &[Self::Merge]"
  "effect: ceiling_permits drops equality|s/requested\.rank\(\) <= ceiling\.rank\(\)/requested.rank() < ceiling.rank()/|requested.rank() < ceiling.rank()"
  "scope: granted_to evals:approve denies Admin|s/(Self::EvalsApprove => match role \{\s*)Role::Admin => true,/\$1Role::Admin => false,/|Role::Admin => false,"
  "wip: wip_slots capped returns cap|s/WipSlots::Remaining\(cap\.saturating_sub\(busy\)\)/WipSlots::Remaining(cap)/|WipSlots::Remaining(cap)"
)

for entry in "${MUTATIONS[@]}"; do
  IFS='|' read -r name perl_expr marker <<<"${entry}"
  echo "== mutation control: ${name}"
  # Start every mutation from the pristine source.
  cp -p "${BACKUP}" "${SRC}"
  perl -0pi -e "${perl_expr}" "${SRC}"
  if ! grep -qF -- "${marker}" "${SRC}"; then
    echo "FAIL: the mutation '${name}' did not apply to ${SRC}"
    exit 1
  fi

  echo "== re-extracting the mutated crate"
  bash "${PROOF}/scripts/extract.sh"

  echo "== lake build must FAIL: the statement is now false"
  if lake_build >"${LOG}" 2>&1; then
    echo "FAIL: lake build succeeded on mutation '${name}'; the theorem is vacuous"
    echo "---- build tail ----"
    tail -20 "${LOG}"
    exit 1
  fi
  echo "control fired: the build failed as required."
  echo "---- first error line ----"
  grep -m1 -E "^(error|Error)" "${LOG}" || tail -5 "${LOG}"
done

echo "== restoring the shipped source and re-extracting"
cp -p "${BACKUP}" "${SRC}"
bash "${PROOF}/scripts/extract.sh"

echo "== restoring the committed .llbc (its bytes embed the build target, not the source)"
git -C "${REPO_ROOT}" checkout -- proof/extracted/proof_core.llbc

echo "== lake build must be green again"
lake_build

echo "== the shipped source and the Lean translation must be byte-identical to the branch"
git -C "${REPO_ROOT}" diff --exit-code -- crates/proof-core proof/extracted/ProofCore.lean
echo "PASS: every mutation broke its statement; the source and translation were restored byte-for-byte."
