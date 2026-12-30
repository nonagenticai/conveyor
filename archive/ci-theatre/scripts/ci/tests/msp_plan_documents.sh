#!/usr/bin/env bash
# conveyor#2033 — the four plan documents carry their categories and their plan categories are due.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=PLANDOC.1  the four plan documents are published on P0 with their categories — the
#                 committed live receipts (compose + publish under the _version precondition).
#   @verify=PLANDOC.2  each published plan body carries the template's required H2 headings with
#                 a non-empty body, witnessed from the committed live receipts.
#   @verify=PLANDOC.3  the materialised design-pack record lists at least one artefact row for
#                 each of the four plan categories.
#   @verify=PLANDOC.4  the four templates are in scope (their due:false is gone) and the coverage
#                 gate is green over the record.
#   @verify=PLANDOC.5  the flip grows no evidence-ratchet baseline and the data gate is green —
#                 witnessed by scripts/ci/gate-affected.sh, whose exit and head the DoD records.
#   @verify=PLANDOC.6  the study derivation, the page and the evidence agree — the offline re-measure
#                 fixture; the live --live parity runs at delivery.
#
# The live runs behind PLANDOC.1/PLANDOC.3 executed at delivery (2026-12-10T08:24-08:35Z): four
# documents.compose + documents.publish calls and the design-pack-live install; their receipts
# are committed under docs/evidence/asset-authoring/p0/, so this fixture witnesses them offline.
#
# Usage: bash scripts/ci/tests/msp_plan_documents.sh [--receipts|--record]
#   (no flag = both halves; the record half needs the built pack, as in the design-pack list)
set -euo pipefail
root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

stamp=20261210T082445Z
ev="docs/evidence/asset-authoring/p0/$stamp"
mode="${1:-both}"
case "$mode" in
  --receipts) run_receipts=1; run_record=0 ;;
  --record)   run_receipts=0; run_record=1 ;;
  both)       run_receipts=1; run_record=1 ;;
  *) echo "msp_plan_documents: unknown argument: $mode" >&2; exit 2 ;;
esac

if [ "$run_receipts" = 1 ]; then
  "$py" -I - "$ev" <<'PY'
import json, pathlib, sys
ev = pathlib.Path(sys.argv[1])
std = json.loads(pathlib.Path("seed/output-standard.json").read_text())
plans = ("information-plan", "communications-plan", "quality-plan", "resource-plan")
ids = json.loads((ev / "ids.json").read_text())
assert sorted(ids) == sorted(plans), ids
for cat in plans:
    template = std["templates"][cat]
    body = next(ev.glob(f"*-{cat}.md")).read_text()
    created = json.loads(next(ev.glob(f"*documents.compose-{cat}.json")).read_text())
    published = json.loads(next(ev.glob(f"*documents.publish-{cat}.json")).read_text())
    assert created["id"] == ids[cat] == published["id"], cat
    assert created["category"] == cat, (cat, created["category"])
    assert created["project_id"] == "01a1dcb8-d24b-76de-b901-56fd56e001bc", cat
    assert created["kind"] == "document", (cat, created["kind"])
    assert created["published_at"] is None and published["published_at"], cat
    lines = [line.rstrip() for line in body.splitlines()]
    for heading in template["required"]:
        assert f"## {heading}" in lines, (cat, heading)
        at = lines.index(f"## {heading}")
        following = []
        for line in lines[at + 1:]:
            if line.startswith("#"):
                break
            if line.strip():
                following.append(line)
        assert following, (cat, heading, "empty body")
print("PLANDOC.2 pass — four categorised plan documents, every required heading covered")
PY
fi

if [ "$run_record" = 1 ]; then
  package="docs/design/data/standards.json"
  [ -f "$package" ] || {
    echo "msp_plan_documents: $package is absent; materialise it with scripts/ci/fetch-design-pack.sh" >&2
    exit 2
  }
  "$py" -I - "$package" <<'PY'
import json, sys
record = json.loads(open(sys.argv[1], encoding="utf-8").read())
counts = {}
for row in record.get("artefacts") or []:
    counts[row.get("category")] = counts.get(row.get("category"), 0) + 1
plans = ("information-plan", "communications-plan", "quality-plan", "resource-plan")
missing = [cat for cat in plans if counts.get(cat, 0) < 1]
assert not missing, f"the record carries no row for {missing}: {counts}"
print("PLANDOC.3 pass — the record carries at least one row per plan category")
PY
  "$py" -I scripts/ci/standards_coverage.py --self-test >/dev/null
  "$py" -I scripts/ci/standards_coverage.py >/dev/null
  "$py" -I - <<'PY'
import json
std = json.loads(open("seed/output-standard.json", encoding="utf-8").read())
for cat in ("information-plan", "communications-plan", "quality-plan", "resource-plan"):
    template = std["templates"][cat]
    assert template["mandatory"] is True and template.get("due") is not False, cat
print("PLANDOC.4 pass — the four plan categories are in scope")
PY
  # @verify=PLANDOC.6 — the offline re-measure fixture (page ↔ evidence) and the freshness checker's
  # parity/drift cases; the live --live parity against the served record runs at delivery.
  bash scripts/ci/tests/study_remeasure.sh >/dev/null
  bash scripts/ci/tests/check_study_freshness.sh >/dev/null
  echo "PLANDOC.6 pass — the study page, the evidence and the checker agree offline"
fi

echo "msp_plan_documents: pass — four plan documents categorised, recorded and due"
