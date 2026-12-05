#!/usr/bin/env bash
# conveyor#1587 — a flipped relationship direction is an endpoint update, not a silent no-op.
#
# @verify=endpoint-sync-flip — the harness emits an endpoint update when the source direction
#   differs, and emits nothing when it matches.
# @verify=endpoint-sync-journal — an old journal without connection ends is upgraded in one pass;
#   a second sync writes nothing.
#
# The pure helpers and their fixtures live in `scripts/model-artefacts.py --self-test`, which the
# design-pack list already runs; this pins the evidence line the issue counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

out="$(python3 -I scripts/model-artefacts.py --self-test)"
printf '%s\n' "$out" | grep -qF "EP.1/EP.2 a flipped relationship and its connection re-point once"
echo "ok: a flipped relationship and its connection re-point once"
