#!/usr/bin/env bash
# conveyor#1828 — the T20 local pack carries its two approved artefacts.
#
# @verify=T20PACK.1 — the pack validates offline, the coverage matrix reports
#   solution_concept and business_capability_map authored for T20, and every approved T20 key is
#   bound (authored in the pack or backed in the record).
#
# Run under `scripts/ci/design-pack.sh --data`, which materialises docs/design/data first.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I scripts/model-artefacts.py --check --project T20
python3 -I scripts/model-artefacts.py --coverage --check

report="$(python3 -I scripts/model-artefacts.py --coverage --report --format json)"
printf '%s' "$report" | python3 -I -c '
import json, sys
matrix = json.load(sys.stdin)
rows = [row for row in matrix["rows"] if row["project_key"] == "T20"]
if len(rows) != 1:
    raise SystemExit("FAIL: expected one T20 row, found %d" % len(rows))
row = rows[0]
want = {"solution_concept", "business_capability_map"}
state = row["manifest_state"]
authored = set(row["authored"])
backed = set(row["backed"])
approved = set(row["approved"])
if state != "ok":
    raise SystemExit("FAIL: T20 manifest_state is %r" % state)
missing = want - approved
if missing:
    raise SystemExit("FAIL: T20 approved set does not contain %s" % sorted(missing))
missing = want - authored
if missing:
    raise SystemExit("FAIL: T20 does not author %s" % sorted(missing))
unbound = sorted(key for key in approved if key not in authored | backed)
if unbound:
    raise SystemExit("FAIL: T20 approved but unbound: %s" % unbound)

# The authored entries are the drawn objects of each bound view (ensure_artefact); a view with
# no objects would author an empty entries list, so assert the objects exist.
from pathlib import Path
pack = Path("docs/architecture/T20")
manifest = json.loads((pack / "manifest.json").read_text(encoding="utf-8"))
models = {m["path"]: json.loads((pack / m["path"]).read_text(encoding="utf-8"))
          for m in manifest["models"]}
for rel in manifest["artefacts"]:
    binding = json.loads((pack / rel).read_text(encoding="utf-8"))
    view = next(v for v in models[binding["model"]]["views"] if v["key"] == binding["view"])
    if not view.get("objects"):
        raise SystemExit("FAIL: %s draws no objects; entries would be empty" % rel)
print("ok: T20 authored %s; backed %s" % (", ".join(sorted(authored)),
                                          ", ".join(sorted(backed)) or "(apply outstanding)"))
'
