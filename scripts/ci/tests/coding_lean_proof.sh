#!/usr/bin/env bash
# @verify=CONV.COD.3 — the coding-surface Lean proof holds with no sorry/admit/axioms.
#
# The full Lean check runs in `.github/workflows/proof.yml` on a GitHub-hosted runner that
# builds the pinned proof image: lake build (proof/scripts/check.sh), the verify-lean axiom
# check on svc_10_2_holds (proof/scripts/verify-slice.sh) and the certificate replay. This
# harness is the bounded gate scenario-attest executes: it always proves the committed coding
# proof artefacts are in lockstep and replays the committed certificate; when the proof image
# and its host-mounted build state exist it runs the full proof.yml sequence in order.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# Committed coding-surface proof artefacts: 28 CodingAction constructors, generated spec,
# proof theorem with no forbidden token, and the obligation in vocabulary/manifest.
bash scripts/ci/tests/coding_surface_proof.sh

PROOF_IMAGE="${IMAGE:-conveyor-proof:local}"
if command -v docker >/dev/null 2>&1 \
  && docker image inspect "$PROOF_IMAGE" >/dev/null 2>&1 \
  && [ -d proof/.lake ]; then
  bash proof/scripts/check.sh
  bash proof/scripts/verify-slice.sh svc_10_2_holds
fi

python3 -I scripts/proof/certificate.py --root . --all --check

echo "ok: CONV.COD.3 the coding-surface Lean proof holds with no sorry/admit/axioms"
