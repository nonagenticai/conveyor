#!/usr/bin/env bash
# Run the Lean check with the repo's proof/ directory bind-mounted, so the Lean
# toolchain, the mathlib checkout, its package cache and every build artifact
# live on the HOST disk. The Docker Desktop VM is only 36.6 GB with ~4-9 GB
# free: decompressing mathlib's 9,117-file cache inside it exhausted the disk
# (`No space left on device`, 4,631 failures), and even materialising the Lean
# toolchain as an image layer ran the VM out of space. Nothing Lean-related is
# built into the image.
#
# ELAN_HOME, HOME, the XDG cache and TMPDIR are all redirected under /proof, so
# elan installs the pinned toolchain into proof/.elan and mathlib's `.ltar`
# download lands in proof/.cache on first run; later runs reuse them. The image
# supplies the Rust/OCaml toolchains and the elan binary, the Charon and Aeneas
# binaries, and the Aeneas Lean backend sources at /opt/aeneas/backends/lean,
# which are copied into proof/aeneas-lean.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
IMAGE="${IMAGE:-conveyor-proof:local}"

docker run --rm \
  -e ELAN_HOME=/proof/.elan \
  -e HOME=/proof/home \
  -e XDG_CACHE_HOME=/proof/.cache \
  -e TMPDIR=/proof/.tmp \
  -v "${REPO_ROOT}/proof:/proof" \
  -w /proof \
  "${IMAGE}" \
  bash -lc 'set -euo pipefail
    export PATH=/usr/local/elan/bin:$PATH
    mkdir -p aeneas-lean home .cache .tmp
    cp -rn /opt/aeneas/backends/lean/. aeneas-lean/
    lake update
    lake exe cache get
    lake build'
