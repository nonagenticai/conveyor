#!/usr/bin/env bash
# Scenario harness for conveyor#3026 — the studio Proofs destination.
#
#   @verify=PROOFSTUDIO.1  the Proofs destination renders every certificate newest first and
#                          lists named gaps in a separate section, never as a proof
#   @verify=PROOFSTUDIO.2  Proofs is routed, in both sidebars, deep-linkable (#proofs) and
#                          loads proofs.js before v2.js
#   @verify=PROOFSTUDIO.3  the offline proof-studio check and harness pass with the ok lines
#
# Usage: bash scripts/ci/tests/proof_studio.sh
# Exits 0 and prints ok: PROOFSTUDIO.1, ok: PROOFSTUDIO.2 and ok: PROOFSTUDIO.3 when the pure
# check passes; exits non-zero naming the failure otherwise.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT"

rc=0
node docs/design/scripts/check-proofs.cjs || rc=$?
if [ "$rc" -ne 0 ]; then
  printf 'FAIL: PROOFSTUDIO.1/2/3 — check-proofs.cjs exited %s\n' "$rc" >&2
  exit "$rc"
fi

printf 'ok: PROOFSTUDIO.1 — the Proofs destination renders certificates newest first and lists named gaps separately, never as proofs\n'
printf 'ok: PROOFSTUDIO.2 — Proofs is registered in the studio router, both sidebars and the console page map, and loads proofs.js before v2.js\n'
printf 'ok: PROOFSTUDIO.3 — the offline proof-studio check and harness pass\n'
