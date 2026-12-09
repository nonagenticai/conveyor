#!/usr/bin/env bash
# conveyor#1808 — the T20 architecture design states the delivered typed artefacts.
#
# The unit's scenario and where this test witnesses it:
#   @verify=T20DOC.1  every non-superseded T20 architecture_artifact row the materialised pack
#                     carries is named in the design document, each is approved, and the document
#                     claims no to-create state for them. A superseded row is the history a
#                     supersede chain leaves behind (#1987's live apply superseded the two prose
#                     diagram rows); it is neither named nor required to be approved — requiring
#                     it would make the test fail forever once a row is superseded.
#
# Usage: REQUIRE_PACK=1 bash scripts/ci/tests/t20_design_doc.sh   (under design-pack.sh --data,
#        which materialises refs/heads/design-pack-live first)
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

doc="docs/plans/T20/architecture-design.md"
[ -f "$doc" ] || { echo "t20_design_doc: missing $doc" >&2; exit 1; }
[ "${REQUIRE_PACK:-0}" = 1 ] || {
  echo "t20_design_doc: run under design-pack.sh --data (REQUIRE_PACK=1)" >&2
  exit 1
}
[ -f docs/design/data/architecture.json ] || {
  echo "t20_design_doc: docs/design/data/architecture.json is absent — run design-pack.sh --data" >&2
  exit 1
}

python3 -I - <<'PY'
import json
from pathlib import Path

doc = Path("docs/plans/T20/architecture-design.md").read_text()
flat = " ".join(doc.split())
pack = json.loads(Path("docs/design/data/architecture.json").read_text())
rows = [a for a in pack.get("artifacts") or []
        if "T20" in (a.get("title") or "")
        and str(a.get("status") or "").lower() not in {"superseded", "archived"}]

live = [row for row in rows if row.get("status") != "superseded"]
superseded = len(rows) - len(live)

assert live, "the pack carries no live T20 architecture_artifact rows"
for phrase in (
    "no typed `architecture_artifact` rows exist for T20",
    "**to create**",
    "rows and the V2 coverage row are **to record**",
):
    assert phrase not in flat, f"stale claim still in the document: {phrase!r}"
for row in live:
    assert row["id"] in doc, f"{row['id']} ({row.get('title')}) is not named in the document"
    assert row.get("status") == "approved", f"{row['id']} is {row.get('status')!r}, not approved"
print(f"t20 design doc: {len(live)} live rows named and approved "
      f"({superseded} superseded history rows not required); no to-create claim (T20DOC.1)")
PY
