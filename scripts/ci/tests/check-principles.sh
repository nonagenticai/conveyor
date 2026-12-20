#!/usr/bin/env bash
# check-principles.sh — the PF-1 v5 principles gate (snapshot, SPEC §3 projection, P0 model,
# evidence paths and the legacy-citation lint), run from the repository root.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"
exec python3 -I scripts/ci/check-principles.py "$@"
