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

# The inherent `Step` items the proof is about. An item that is absent (renamed)
# is skipped rather than making Charon refuse the whole extraction; the Lean
# `#check` in Proof.lean then fails the build, which is the control we want.
START_FROM=()
for item in requires ALL REQUIRED_FOR_CLOSURE as_str; do
  if grep -qE "pub (fn|const) ${item}[^A-Za-z0-9_]" "${SRC}"; then
    START_FROM+=("conveyor_proof_core::Step::${item}")
  else
    echo "note: ${item} is absent from ${SRC}; skipping its --start-from" >&2
  fi
done
if [ "${#START_FROM[@]}" -eq 0 ]; then
  echo "error: none of the Step items are present in ${SRC}" >&2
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
