#!/usr/bin/env bash
# Regenerate proof/extracted/ProofCore.lean from crates/proof-core.
#
# Two steps, both in the pinned image with the worktree bind-mounted (nothing
# Lean- or Rust-related is built into the image; no Rust is compiled on the
# host):
#   1. Charon: Rust -> LLBC, scoped to the inherent `Step` items the proof is
#      about (a whole-crate extraction does not elaborate against the pinned
#      Aeneas Lean library; see README "Dropped / opaque").
#   2. Aeneas: LLBC -> Lean, written beside the `.llbc` on the host mount.
#
# Idempotent: running it on an unchanged crate reproduces the committed file.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
IMAGE="${IMAGE:-conveyor-proof:local}"
SRC="${REPO_ROOT}/crates/proof-core/src/lib.rs"
mkdir -p "${REPO_ROOT}/proof/extracted"

# The inherent items the proof is about, per type (and the two free functions). An item that is
# absent (renamed) is skipped rather than making Charon refuse the whole extraction; the Lean
# `#check` in the generated `Spec.lean` then fails the build, which is the control we want
# (PROOF-LINK / the negative control scripts).
START_FROM=()

add_items() {
  local module="$1"
  shift
  local item
  for item in "$@"; do
    if grep -qE "pub (fn|const) ${item}[^A-Za-z0-9_]" "${SRC}"; then
      START_FROM+=("${module}${item}")
    else
      echo "note: ${item} is absent from ${SRC}; skipping its --start-from" >&2
    fi
  done
}

# The original delivery-step leaf (PROOF-ORDER, #2311).
add_items "conveyor_proof_core::Step::" requires ALL REQUIRED_FOR_CLOSURE as_str
# The run lifecycle (WAVE1-RUN-STATUS, #2422).
add_items "conveyor_proof_core::RunStatus::" may_transition_to ALL TERMINAL is_terminal
# The approval decision (WAVE1-APPROVAL, #2422). The free `decide` pulls in its two enums; the
# ALL constants are started explicitly so the generated statement can quantify over them.
add_items "conveyor_proof_core::ApprovalStatus::" ALL
add_items "conveyor_proof_core::DecisionKind::" ALL
add_items "conveyor_proof_core::" decide
# The applied-version tolerance (WAVE1-VERSION, #2422); `tolerated` pulls in its case enum.
add_items "conveyor_proof_core::" tolerated
# Wave 2 (#2579): the effect scale and binding ceiling; `ceiling_permits` pulls `Effect` and
# `Effect::rank`. `Role::parse` and `Scope::parse` are deliberately not started: both call
# `Iterator::find`, which the pinned Aeneas Lean model does not carry (the same reason
# `Step`'s `FromStr` is not translated).
add_items "conveyor_proof_core::Effect::" rank
add_items "conveyor_proof_core::" ceiling_permits
# The role/scope authorisation table (WAVE2-SCOPE): `granted_to` pulls `Scope` and `Role`.
add_items "conveyor_proof_core::Role::" ALL as_str is_admin is_kata_executor
add_items "conveyor_proof_core::Scope::" granted_to
# WIP admission (WAVE2-WIP); `wip_slots` pulls `WipLimit` and `WipSlots`.
add_items "conveyor_proof_core::" wip_slots
# The coding action surface (#2780): the enum and its route/method/write decisions.
add_items "conveyor_proof_core::CodingAction::" ALL action_name method path is_write
# Board move decision leaf (S1, #2665): `cards.move` / svc-10.2. The function lives in the
# board module, so check that file rather than lib.rs before adding the start-from item.
if grep -qE "pub fn decide_move[^A-Za-z0-9_]" "${REPO_ROOT}/crates/proof-core/src/board.rs"; then
  START_FROM+=("conveyor_proof_core::board::decide_move")
else
  echo "note: decide_move is absent from crates/proof-core/src/board.rs; skipping its --start-from" >&2
fi

if [ "${#START_FROM[@]}" -eq 0 ]; then
  echo "error: none of the extraction items are present in ${SRC}" >&2
  exit 1
fi

# 1. Charon: extract the shipped crate to `.llbc`.
docker run --rm -v "${REPO_ROOT}:/work" -w /work "${IMAGE}" \
  bash -lc 'set -euo pipefail
    cd /work
    args=()
    for p in "$@"; do args+=(--start-from "$p"); done
    charon cargo --preset=aeneas \
      --dest-file /work/proof/extracted/proof_core.llbc \
      "${args[@]}" \
      -- -p conveyor-proof-core' bash "${START_FROM[@]}"

# 2. Aeneas: translate the `.llbc` into Lean, beside it on the host mount.
docker run --rm \
  -e HOME=/proof/home -e XDG_CACHE_HOME=/proof/.cache -e TMPDIR=/proof/.tmp \
  -v "${REPO_ROOT}/proof:/proof" -w /proof "${IMAGE}" \
  bash -lc 'set -euo pipefail
    mkdir -p home .cache .tmp
    aeneas -backend lean extracted/proof_core.llbc'
