#!/usr/bin/env bash
# Verify one acceptance scenario theorem in the proof image (#2665, #2721).
#
# Runs the honest verifier (`proof/scripts/verify-lean.py`) inside the pinned proof image,
# against `proof/verify/slice_import.lean` which imports the built `Proof` library. It requires
# exit 0 with only the standard kernel axioms: no sorry, no custom axiom, no native_decide,
# and records the verdict plus the tree digests in `proof/verifier/<theorem>.json`.
#
# The standalone certificate check (`scripts/proof/certificate.py --all --check`) then runs
# against that fresh record — the same check a user runs locally — so the certificate's
# axiom list is replayed from a real `#print axioms` run and cannot be hand-edited.
#
# Expects `proof/scripts/check.sh` to have populated the host build directory first.
#
# Offline controls may set VERIFY_SLICE_LOCAL_LEAN_CMD to a fake Lean executable; it runs the
# same verifier script on the host instead of Docker. proof.yml never sets it.
set -euo pipefail

THEOREM="${1:?usage: verify-slice.sh <theorem-name>}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PROOF="${REPO_ROOT}/proof"
IMAGE="${IMAGE:-conveyor-proof:local}"
RECORD="proof/verifier/${THEOREM}.json"

if [ -n "${VERIFY_SLICE_LOCAL_LEAN_CMD:-}" ]; then
  python3 "${PROOF}/scripts/verify-lean.py" --root "${REPO_ROOT}" \
    --theorem "${THEOREM}" --lean-cmd "${VERIFY_SLICE_LOCAL_LEAN_CMD}" \
    --record "${RECORD}" "${PROOF}/verify/slice_import.lean"
else
  docker run --rm \
    -e ELAN_HOME=/proof/.elan -e HOME=/proof/home \
    -e XDG_CACHE_HOME=/proof/.cache -e TMPDIR=/proof/.tmp \
    -v "${PROOF}:/proof" -w /proof "${IMAGE}" \
    bash -lc "set -euo pipefail
      export PATH=/usr/local/elan/bin:\$PATH
      python3 scripts/verify-lean.py --theorem '${THEOREM}' --lean-cmd 'lake env lean' \
        --record '${RECORD}' verify/slice_import.lean"
fi

# The standalone certificate check and proof CI share this one check over the fresh record.
python3 "${REPO_ROOT}/scripts/proof/certificate.py" --root "${REPO_ROOT}" --all --check
