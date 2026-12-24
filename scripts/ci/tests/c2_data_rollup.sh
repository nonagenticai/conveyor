#!/usr/bin/env bash
# conveyor#2796 — C2-DATA chunk acceptance harness.
#
# One scenario per RUP-C2 id:
#   RUP-C2.1 governance rows and the quality gate        -> data_governance.sh
#   RUP-C2.2 quality measures and incidents              -> data_governance_quality.sh
#   RUP-C2.3 lineage provenance query                    -> data_lineage.sh
#   RUP-C2.4 master entities and identity crosswalk      -> master_data.sh
#   RUP-C2.5 C2 registration and seed/count gates        -> seed, plan, labels
#   RUP-C2.6 served data surface                         -> data_app_surface.sh + registry check
#
# Usage: bash scripts/ci/tests/c2_data_rollup.sh [RUP-C2.1|...|RUP-C2.6]
# Reads committed files and runs the offline sub-harnesses; no network, database or clock.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|RUP-C2.1|RUP-C2.2|RUP-C2.3|RUP-C2.4|RUP-C2.5|RUP-C2.6) ;;
  *) echo "c2_data_rollup: unknown scenario $only" >&2; exit 2 ;;
esac

fail=0
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }
step() {
  local id="$1"; shift
  if ! runs "$id"; then return 0; fi
  if "$@"; then
    echo "ok: $id"
  else
    echo "FAIL: $id"
    fail=1
  fi
}

step RUP-C2.1 bash scripts/ci/tests/data_governance.sh
step RUP-C2.2 bash scripts/ci/tests/data_governance_quality.sh
step RUP-C2.3 bash scripts/ci/tests/data_lineage.sh
step RUP-C2.4 bash scripts/ci/tests/master_data.sh

check_c25() {
  python3 -I - <<'PY'
import json
import pathlib
import sys

seed = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
definition = json.loads(pathlib.Path("seed/programme-definition.json").read_text(encoding="utf-8"))
projects = {p.get("key"): p for p in seed.get("projects", []) if isinstance(p, dict)}
c2 = projects.get("C2")
problems = []
if c2 is None:
    problems.append("seed/programme.json has no C2 project")
else:
    meta = c2.get("meta", {})
    if meta.get("tranche") != 15:
        problems.append(f"C2 tranche is {meta.get('tranche')!r}, expected 15")
    if meta.get("track") != "maturity":
        problems.append(f"C2 track is {meta.get('track')!r}, expected maturity")
    for rel in (
        meta.get("plan", ""),
        "docs/plans/inception/C2/00-project-brief.md",
        "docs/plans/inception/C2/01-inception-analysis.md",
        "docs/plans/inception/C2/02-architecture-design.md",
    ):
        if not rel or not pathlib.Path(rel).is_file():
            problems.append(f"C2 registration artefact missing: {rel!r}")
if definition.get("projects", {}).get("C2") != {
    "adm_phase": "G",
    "programme_stage": "capability",
}:
    problems.append("seed/programme-definition.json lacks C2's adm_phase/stage row")
issues_doc = json.loads(pathlib.Path("docs/design/data/issues.json").read_text(encoding="utf-8"))
rows = issues_doc["issues"] if isinstance(issues_doc, dict) else issues_doc
by_num = {row.get("number"): row for row in rows if isinstance(row, dict)}
for number in (2781, 2782, 2783, 2784, 2796):
    row = by_num.get(number)
    if row is None:
        problems.append(f"issues snapshot lacks C2 unit #{number}")
        continue
    names = {label.get("name") for label in row.get("labels", []) if isinstance(label, dict)}
    if "C2" not in names:
        problems.append(f"C2 unit #{number} lacks the C2 label")
if problems:
    for problem in problems:
        print("FAIL:", problem)
    sys.exit(1)
PY
}
step RUP-C2.5 check_c25

step RUP-C2.6 bash scripts/ci/tests/data_app_surface.sh

[ "$fail" -eq 0 ] || exit 1
echo "c2_data_rollup: OK"
