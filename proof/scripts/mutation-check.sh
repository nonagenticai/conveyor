#!/usr/bin/env bash
# P4 mutation control: each extracted decision is non-vacuous (#2422 wave 1, #2579 wave 2,
# #2665 S1 board kernel, #2912 S4 approval kernel).
#
# Wave 1/2 mutations (crates/proof-core/src/lib.rs):
#   run      : `RunStatus::may_transition_to`'s wildcard `=> false` becomes `=> true`
#   approval : `decide`'s `approvals >= required` becomes `approvals > required`
#   version  : `tolerated`'s `EmbeddedChecksumChanged => false` becomes `=> true`
#   effect   : `ceiling_permits`'s `<=` becomes `<`
#   scope    : `EvalsApprove`'s literal `Role::Admin => true` becomes `=> false`
#   wip      : `wip_slots`'s capped `Remaining(cap.saturating_sub(busy))` becomes `Remaining(cap)`
# S1 (#2665) board controls:
#   board-kernel   : `decide_move` allows a disallowed destination (returns Allowed)
#   board-theory   : `Domain.Board.refusalStatus` maps refusals to 422 instead of 409
#   board-contract : the generated `svc-10.2` acceptance expects refusedStatus 422
# S4 (#2912) approval controls (`crates/proof-core/src/approval.rs`,
# `proof/lean/Conveyor/Domain/Approval.lean`, generated `svc_08_2` contract):
#   approval-kernel   : `decide_separation` lets a requester decide their own gate
#   approval-theory   : `Domain.Approval` refusal status maps 409 -> 422
#   approval-contract : the generated `svc_08_2` acceptance expects 422 instead of 409
#
# For each source mutation the crate is re-extracted (Charon → Aeneas) and `lake build` MUST
# FAIL, because the corresponding generated statement is now false. Theory/contract mutations
# edit the Lean obligation directly and must also fail the build.
#
# Safety: every mutated file is backed up and restored on EXIT/INT/TERM; the translation is
# regenerated from the restored source; and the script ends with `git diff --exit-code` on the
# source, theory, contracts and the Lean translation, so the branch is byte-identical to what
# was checked out. The `.llbc` binary is restored from git (its bytes embed the host target).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SRC="${REPO_ROOT}/crates/proof-core/src/lib.rs"
BOARD_SRC="${REPO_ROOT}/crates/proof-core/src/board.rs"
APPROVAL_SRC="${REPO_ROOT}/crates/proof-core/src/approval.rs"
DOMAIN="${REPO_ROOT}/proof/lean/Conveyor/Domain/Board.lean"
APPROVAL_DOMAIN="${REPO_ROOT}/proof/lean/Conveyor/Domain/Approval.lean"
SCENARIOS="${REPO_ROOT}/proof/lean/Conveyor/Scenarios.lean"
PROOF="${REPO_ROOT}/proof"
IMAGE="${IMAGE:-conveyor-proof:local}"
LOG="$(mktemp -t proof-mutation-check.XXXXXX)"
WORK="$(mktemp -d -t proof-mutation-backup.XXXXXX)"
cp -p "${SRC}" "${WORK}/lib.rs"
cp -p "${BOARD_SRC}" "${WORK}/board.rs"
cp -p "${APPROVAL_SRC}" "${WORK}/approval.rs"
cp -p "${DOMAIN}" "${WORK}/Board.lean"
cp -p "${APPROVAL_DOMAIN}" "${WORK}/Approval.lean"
cp -p "${SCENARIOS}" "${WORK}/Scenarios.lean"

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
  if ! cmp -s "${SRC}" "${WORK}/lib.rs"; then cp -p "${WORK}/lib.rs" "${SRC}"; changed=1; fi
  if ! cmp -s "${BOARD_SRC}" "${WORK}/board.rs"; then cp -p "${WORK}/board.rs" "${BOARD_SRC}"; changed=1; fi
  if ! cmp -s "${APPROVAL_SRC}" "${WORK}/approval.rs"; then cp -p "${WORK}/approval.rs" "${APPROVAL_SRC}"; changed=1; fi
  if ! cmp -s "${DOMAIN}" "${WORK}/Board.lean"; then cp -p "${WORK}/Board.lean" "${DOMAIN}"; fi
  if ! cmp -s "${APPROVAL_DOMAIN}" "${WORK}/Approval.lean"; then cp -p "${WORK}/Approval.lean" "${APPROVAL_DOMAIN}"; fi
  if ! cmp -s "${SCENARIOS}" "${WORK}/Scenarios.lean"; then cp -p "${WORK}/Scenarios.lean" "${SCENARIOS}"; fi
  if [ "${changed}" -eq 1 ]; then
    bash "${PROOF}/scripts/extract.sh" >/dev/null 2>&1 || true
  fi
  # The `.llbc` embeds Charon's `target_information`, so a fresh extraction never matches the
  # committed bytes off-arch; the checked-out artefacts are the restoration truth. Restore both
  # so an interrupt still leaves a clean tree.
  git -C "${REPO_ROOT}" checkout -- proof/extracted/proof_core.llbc proof/extracted/ProofCore.lean 2>/dev/null || true
  rm -rf "${WORK}" "${LOG}"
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

expect_red() {
  local name="$1"
  echo "== lake build must FAIL: ${name}"
  if lake_build >"${LOG}" 2>&1; then
    echo "FAIL: lake build succeeded on mutation '${name}'; the theorem is vacuous"
    echo "---- build tail ----"
    tail -20 "${LOG}"
    exit 1
  fi
  echo "control fired: the build failed as required."
  echo "---- first error line ----"
  grep -m1 -E "^(error|Error)" "${LOG}" || tail -5 "${LOG}"
}

for entry in "${MUTATIONS[@]}"; do
  IFS='|' read -r name perl_expr marker <<<"${entry}"
  echo "== mutation control: ${name}"
  cp -p "${WORK}/lib.rs" "${SRC}"
  cp -p "${WORK}/board.rs" "${BOARD_SRC}"
  perl -0pi -e "${perl_expr}" "${SRC}"
  if ! grep -qF -- "${marker}" "${SRC}"; then
    echo "FAIL: the mutation '${name}' did not apply to ${SRC}"
    exit 1
  fi
  echo "== re-extracting the mutated crate"
  bash "${PROOF}/scripts/extract.sh"
  expect_red "${name}"
done

echo "== mutation control: board-kernel decide_move allows a disallowed destination"
cp -p "${WORK}/lib.rs" "${SRC}"
cp -p "${WORK}/board.rs" "${BOARD_SRC}"
perl -0pi -e 's/return MoveDecision::NotAllowed;/return MoveDecision::Allowed;/' "${BOARD_SRC}"
if ! grep -qF 'return MoveDecision::Allowed;' "${BOARD_SRC}"; then
  echo "FAIL: the board-kernel mutation did not apply to ${BOARD_SRC}"
  exit 1
fi
bash "${PROOF}/scripts/extract.sh"
expect_red "board-kernel"

echo "== mutation control: board-theory refusalStatus 409 -> 422"
cp -p "${WORK}/lib.rs" "${SRC}"
cp -p "${WORK}/board.rs" "${BOARD_SRC}"
cp -p "${WORK}/Board.lean" "${DOMAIN}"
perl -0pi -e 's/=> 409/=> 422/g' "${DOMAIN}"
if ! grep -qF '=> 422' "${DOMAIN}"; then
  echo "FAIL: the board-theory mutation did not apply to ${DOMAIN}"
  exit 1
fi
expect_red "board-theory"
cp -p "${WORK}/Board.lean" "${DOMAIN}"

echo "== mutation control: board-contract refusedStatus 409 -> 422"
perl -0pi -e 's/refusedStatus := 409/refusedStatus := 422/' "${SCENARIOS}"
if ! grep -qF 'refusedStatus := 422' "${SCENARIOS}"; then
  echo "FAIL: the board-contract mutation did not apply to ${SCENARIOS}"
  exit 1
fi
expect_red "board-contract"
cp -p "${WORK}/Scenarios.lean" "${SCENARIOS}"

echo "== mutation control: approval-kernel decide_separation lets a requester decide"
cp -p "${WORK}/lib.rs" "${SRC}"
cp -p "${WORK}/board.rs" "${BOARD_SRC}"
cp -p "${WORK}/approval.rs" "${APPROVAL_SRC}"
perl -0pi -e 's/return Separation::RequesterCannotDecide;/return Separation::Allowed;/' "${APPROVAL_SRC}"
if ! grep -qF 'return Separation::Allowed;' "${APPROVAL_SRC}"; then
  echo "FAIL: the approval-kernel mutation did not apply to ${APPROVAL_SRC}"
  exit 1
fi
bash "${PROOF}/scripts/extract.sh"
expect_red "approval-kernel"

echo "== mutation control: approval-theory refusal status 409 -> 422"
cp -p "${WORK}/lib.rs" "${SRC}"
cp -p "${WORK}/board.rs" "${BOARD_SRC}"
cp -p "${WORK}/approval.rs" "${APPROVAL_SRC}"
cp -p "${WORK}/Approval.lean" "${APPROVAL_DOMAIN}"
perl -0pi -e 's/=> 409/=> 422/g' "${APPROVAL_DOMAIN}"
if ! grep -qF '=> 422' "${APPROVAL_DOMAIN}"; then
  echo "FAIL: the approval-theory mutation did not apply to ${APPROVAL_DOMAIN}"
  exit 1
fi
expect_red "approval-theory"
cp -p "${WORK}/Approval.lean" "${APPROVAL_DOMAIN}"

echo "== mutation control: approval-contract refused status 403/409 -> 422"
cp -p "${WORK}/lib.rs" "${SRC}"
cp -p "${WORK}/board.rs" "${BOARD_SRC}"
cp -p "${WORK}/approval.rs" "${APPROVAL_SRC}"
cp -p "${WORK}/Scenarios.lean" "${SCENARIOS}"
if ! python3 - "${SCENARIOS}" <<'PY'
from pathlib import Path
import re
import sys

path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
match = re.search(
    r"def svc_08_2_\w*[Aa]cceptance\b.*?(?=\ndef |\nend )", text, re.S
)
if match is None:
    sys.exit(1)
block = match.group(0)
mutated, count = re.subn(r"\b(403|409)\b", "422", block, count=1)
if count == 0:
    sys.exit(1)
path.write_text(
    text[: match.start()] + mutated + text[match.end():], encoding="utf-8"
)
PY
then
  echo "FAIL: the approval-contract mutation did not apply to ${SCENARIOS}"
  exit 1
fi
expect_red "approval-contract"
cp -p "${WORK}/Scenarios.lean" "${SCENARIOS}"

echo "== restoring the shipped source and re-extracting"
cp -p "${WORK}/lib.rs" "${SRC}"
cp -p "${WORK}/board.rs" "${BOARD_SRC}"
cp -p "${WORK}/approval.rs" "${APPROVAL_SRC}"
cp -p "${WORK}/Board.lean" "${DOMAIN}"
cp -p "${WORK}/Approval.lean" "${APPROVAL_DOMAIN}"
cp -p "${WORK}/Scenarios.lean" "${SCENARIOS}"
bash "${PROOF}/scripts/extract.sh"

echo "== restoring the committed .llbc (its bytes embed the build target, not the source)"
git -C "${REPO_ROOT}" checkout -- proof/extracted/proof_core.llbc

echo "== lake build must be green again"
lake_build

echo "== the shipped source, theory, contract and Lean translation must be byte-identical to the branch"
git -C "${REPO_ROOT}" diff --exit-code -- \
  crates/proof-core proof/extracted/ProofCore.lean \
  proof/lean/Conveyor/Domain/Board.lean proof/lean/Conveyor/Domain/Approval.lean \
  proof/lean/Conveyor/Scenarios.lean
echo "PASS: every mutation broke its statement; the source and translation were restored byte-for-byte."
