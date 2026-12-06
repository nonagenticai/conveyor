#!/usr/bin/env bash
# @verify=T20MODEL.1 — T20's model-source determination matches the record: the seed carries T20 as
#   an active project (tranche 10) whose expected outputs name model-backed artefacts, the live
#   programme carries no T20 row (measured at claim; the pack is a build output, absent at HEAD),
#   and the T20 plan records the determination with the condition that creates the manifest.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

[ "$(jq -r '.projects[] | select(.key=="T20") | .status' seed/programme.json)" = "active" ]
[ "$(jq -r '.projects[] | select(.key=="T20") | .meta.tranche' seed/programme.json)" = "10" ]
jq -e '.projects[] | select(.key=="T20") | .meta.expected_outputs
       | (index("architecture-artifact") != null) and (index("architecture-design") != null)' \
    seed/programme.json > /dev/null
grep -q '## 12. Model source — the determination' docs/plans/T20-org-charts-and-chain-of-command.md
grep -q 'select(.key=="T20")' docs/plans/T20-org-charts-and-chain-of-command.md
echo "t20 model source: seed row active (tranche 10, model-backed outputs); the determination is recorded"
