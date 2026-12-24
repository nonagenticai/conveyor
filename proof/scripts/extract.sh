#!/usr/bin/env bash
# Regenerate proof/extracted/ProofCore.lean from crates/proof-core.
#
# Two steps, both in the pinned image with the worktree bind-mounted (nothing
# Lean- or Rust-related is built into the image; no Rust is compiled on the
# host):
#   1. Charon: Rust -> LLBC, scoped to the items named by the link descriptors
#      under `proof/links/*.toml` (a whole-crate extraction does not elaborate
#      against the pinned Aeneas Lean library; see README "Dropped / opaque").
#   2. Aeneas: LLBC -> Lean, written beside the `.llbc` on the host mount.
#
# `scripts/proof/links.py --start-from` is the single source of the start-from
# list: descriptors in filename order, items in declared order. It validates
# that every item's last `::` segment is declared as `pub fn|const|enum|struct`
# in its descriptor's source file and exits non-zero (naming the descriptor,
# item and source) when one is absent — no item is skipped. Data only needs a
# descriptor, never a hand edit to this script.
#
# Idempotent: running it on an unchanged crate reproduces the committed file.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
IMAGE="${IMAGE:-conveyor-proof:local}"
mkdir -p "${REPO_ROOT}/proof/extracted"

# Fail fast: a renamed or absent item is a named error here, before any Docker
# call or Lean build. Command substitution propagates the non-zero exit under
# `set -e`.
ITEM_LIST="$(python3 -I "${REPO_ROOT}/scripts/proof/links.py" --root "${REPO_ROOT}" --start-from)"
START_FROM=()
while IFS= read -r item; do
  [ -n "${item}" ] && START_FROM+=("${item}")
done <<< "${ITEM_LIST}"

if [ "${#START_FROM[@]}" -eq 0 ]; then
  echo "error: no extraction items are declared under ${REPO_ROOT}/proof/links" >&2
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
