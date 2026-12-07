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
if state != "ok":
    raise SystemExit("FAIL: T20 manifest_state is %r" % state)
missing = want - authored
if missing:
    raise SystemExit("FAIL: T20 does not author %s" % sorted(missing))
unbound = sorted(key for key in row["approved"] if key not in authored | backed)
if unbound:
    raise SystemExit("FAIL: T20 approved but unbound: %s" % unbound)
print("ok: T20 authored %s; backed %s" % (", ".join(sorted(authored)),
                                          ", ".join(sorted(backed)) or "(apply outstanding)"))
'
