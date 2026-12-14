#!/usr/bin/env bash
# conveyor#2503 — ensure_all_links resolves each binding's own artefact by `authoring_key`.
#
# @verify=LINKFIX.1 — two process flows of one project each receive their derivation edge:
#   both from_artifact_ids are distinct, both target the type-keyed row, and the idempotency
#   keys are derived from authoring_key so the two writes do not collide.
# @verify=LINKFIX.2 — a second run writes nothing while link targets still resolve by type.
#
# The fixture and the fake Live live in `scripts/model-artefacts.py --self-test`, which the
# design-pack list already runs; this pins the evidence lines the issue counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

out="$(python3 -I scripts/model-artefacts.py --self-test)"
printf '%s\n' "$out" | grep -qF "LINKFIX.1 two process flows each receive their derivation edge"
printf '%s\n' "$out" | grep -qF "LINKFIX.2 a re-run writes nothing, and the target still resolves by type"
echo "ok: every artefact of a repeated type receives its own edge; a re-run is a no-op"
