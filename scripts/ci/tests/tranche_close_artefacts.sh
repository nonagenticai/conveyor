#!/usr/bin/env bash
# #1449 — the tranche-review artefacts name the terminal close the application supports.
#
# `close` is offered only on the last tranche (#1391 / PR #1397); the programme's model record
# still described a three-decision review. These checks read the SOURCE OF RECORD, the BPMN and
# JSON artefacts; the live apply that supersedes the approved rows is the follow-up unit split
# from this one, because it runs after the merge and the deploy.
#
# @verify=TCR.1 — the SPEC-V2 decision task names continue, pause, stop and close, and the
#   no-continue task states close only on the last tranche.
# @verify=TCR.2 — the SPEC-V2 process purpose names the four decisions, close terminal on the
#   last tranche.
# @verify=TCR.3 — the T10 cadence task and both purposes (BPMN, binding, solution concept) name
#   close.
# @verify=TCR.4 — every affected P0/T10 model documentation string names close, and no
#   three-decision string remains.
#
# Fail-closed: a missing file or directory fails before any grep can pass vacuously.
# Run: bash scripts/ci/tests/tranche_close_artefacts.sh
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

spec_bpmn="docs/architecture/spec-v2/processes/tranche_review.bpmn"
spec_json="docs/architecture/spec-v2/processes/tranche_review.json"
t10_bpmn="docs/architecture/t10/processes/programme_cadence_lifecycle.bpmn"
t10_json="docs/architecture/t10/processes/programme_cadence_lifecycle.json"
solution="docs/architecture/t10/artefacts/solution_concept.json"

for f in "$spec_bpmn" "$spec_json" "$t10_bpmn" "$t10_json" "$solution" \
         docs/architecture/p0/manifest.json docs/architecture/t10/manifest.json; do
  test -f "$f" || { echo "tranche_close_artefacts: $f is missing" >&2; exit 1; }
done
for d in docs/architecture/p0/models docs/architecture/t10/models; do
  test -d "$d" || { echo "tranche_close_artefacts: $d is missing" >&2; exit 1; }
done

# TCR.1 — the SPEC-V2 decision task and its last-tranche condition.
grep -q 'Record continue, pause, stop or close' "$spec_bpmn" || {
  echo "tranche_close_artefacts [TCR.1]: the SPEC-V2 task does not name close" >&2; exit 1; }
grep -q 'close only on the last tranche' "$spec_bpmn" || {
  echo "tranche_close_artefacts [TCR.1]: the SPEC-V2 task omits the last-tranche condition" >&2; exit 1; }

# TCR.2 — the SPEC-V2 process purpose.
grep -q 'continue, pause, stop or close' "$spec_json" || {
  echo "tranche_close_artefacts [TCR.2]: the SPEC-V2 purpose does not name the four decisions" >&2; exit 1; }
grep -q 'only on the last tranche' "$spec_json" || {
  echo "tranche_close_artefacts [TCR.2]: the SPEC-V2 purpose omits the last-tranche condition" >&2; exit 1; }

# TCR.3 — the T10 cadence task (BPMN), its binding, and the solution concept.
grep -q 'decides continue, pause, stop or close' "$t10_bpmn" || {
  echo "tranche_close_artefacts [TCR.3]: the T10 task does not name close" >&2; exit 1; }
grep -q 'continues, pauses, stops or closes' "$t10_json" || {
  echo "tranche_close_artefacts [TCR.3]: the T10 binding does not name close" >&2; exit 1; }
grep -q 'continues, pauses, stops or closes' "$solution" || {
  echo "tranche_close_artefacts [TCR.3]: the solution concept does not name close" >&2; exit 1; }

# TCR.4 — the P0/T10 model documentation: the three-decision string is gone everywhere, and the
# four-decision wording is present in both model sets.
matches=$(grep -rn 'continue, pause or stop' \
    docs/architecture/p0/models docs/architecture/p0/manifest.json \
    docs/architecture/t10/models docs/architecture/t10/manifest.json || true)
if [ -n "$matches" ]; then
  echo "tranche_close_artefacts [TCR.4]: a three-decision string remains:" >&2
  echo "$matches" >&2
  exit 1
fi
grep -rq 'continue, pause, stop or close' docs/architecture/p0/models || {
  echo "tranche_close_artefacts [TCR.4]: the P0 models do not name close" >&2; exit 1; }
grep -rq 'continue, pause, stop or close' docs/architecture/t10/models || {
  echo "tranche_close_artefacts [TCR.4]: the T10 models do not name close" >&2; exit 1; }

echo "tranche_close_artefacts: TCR.1–TCR.4 pass"
