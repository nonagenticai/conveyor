#!/usr/bin/env bash
# Verify one acceptance scenario theorem in the proof image (#2665).
#
# Runs the honest verifier (`proof/scripts/verify-lean.py`) inside the pinned proof image,
# against `proof/verify/slice_import.lean` which imports the built `Proof` library. It requires
# exit 0 with only the standard kernel axioms: no sorry, no custom axiom, no native_decide.
#
# Expects `proof/scripts/check.sh` to have populated the host build directory first.
set -euo pipefail

THEOREM="${1:?usage: verify-slice.sh <theorem-name>}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PROOF="${REPO_ROOT}/proof"
IMAGE="${IMAGE:-conveyor-proof:local}"

docker run --rm \
  -e ELAN_HOME=/proof/.elan -e HOME=/proof/home \
  -e XDG_CACHE_HOME=/proof/.cache -e TMPDIR=/proof/.tmp \
  -v "${PROOF}:/proof" -w /proof "${IMAGE}" \
  bash -lc "set -euo pipefail
    export PATH=/usr/local/elan/bin:\$PATH
    python3 scripts/verify-lean.py --theorem '${THEOREM}' --lean-cmd 'lake env lean' verify/slice_import.lean"
