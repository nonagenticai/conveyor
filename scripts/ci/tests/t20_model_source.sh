#!/usr/bin/env bash
# @verify=T20MODEL.1 — T20's model-source record matches the delivered state: the seed carries T20
#   as an active project (tranche 10) whose expected outputs name model-backed artefacts; the
#   manifest exists at docs/architecture/t20/manifest.json (model-artefacts/v1, project_key T20,
#   project_id 01a249bc-6380-7de8-bf09-8367397aa880) with its two models and two artefacts; and
#   plan §12 records the live project row and the manifest.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

[ "$(jq -r '.projects[] | select(.key=="T20") | .status' seed/programme.json)" = "active" ]
[ "$(jq -r '.projects[] | select(.key=="T20") | .meta.tranche' seed/programme.json)" = "10" ]
jq -e '.projects[] | select(.key=="T20") | .meta.expected_outputs
       | (index("architecture-artifact") != null) and (index("architecture-design") != null)' \
    seed/programme.json > /dev/null

manifest=docs/architecture/t20/manifest.json
[ -f "$manifest" ]
[ "$(jq -r '.schema' "$manifest")" = "model-artefacts/v1" ]
[ "$(jq -r '.project_key' "$manifest")" = "T20" ]
[ "$(jq -r '.project_id' "$manifest")" = "01a249bc-6380-7de8-bf09-8367397aa880" ]
for rel in models/a_psa.archimate.json models/b_hld.archimate.json \
           artefacts/solution_concept.json artefacts/business_capability_map.json; do
  [ -f "docs/architecture/t20/$rel" ]
done

plan=docs/plans/T20-org-charts-and-chain-of-command.md
grep -q '## 12. Model source — the determination' "$plan"
grep -q 'select(.key=="T20")' "$plan"
section12="$(awk '/^## 12\. /{found=1} found' "$plan")"
printf '%s\n' "$section12" | grep -q 'docs/architecture/t20/manifest.json'
printf '%s\n' "$section12" | grep -q '01a249bc-6380-7de8-bf09-8367397aa880'
echo "t20 model source: seed row active (tranche 10, model-backed outputs); the determination is recorded"
