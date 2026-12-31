#!/usr/bin/env bash
# Offline harness for the open-PR programme-board map (issue #4212).
#
# Pure and offline: the deterministic builder `scripts/ci/open_pr_board_map.py` over the
# committed snapshot, the committed A3 plan and the committed REMED proposal, plus tampered
# fixtures for the refusal cases. No network; a fake `gh` on PATH fails loudly if the builder
# ever shells out.
#
# @verify=OPBM.1 the map covers every open PR with a home and the check refuses an unmapped PR
# @verify=OPBM.2 the map names the two stale In Progress items and their derived Blocked state
# @verify=OPBM.3 the proposal names one project and one work package per PR stream with the readable title convention
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "open_pr_board_map.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-all}"
case "$only" in
  all|OPBM.1|OPBM.2|OPBM.3) ;;
  *) echo "open_pr_board_map.sh: unknown scenario $only (want OPBM.1..OPBM.3 or all)" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

M="python3 -I scripts/ci/open_pr_board_map.py"
PLAN="docs/plans/architecture/a3-remediation-plan.json"
INPUTS="docs/evidence/lineage/open-prs-board-map-2026-12-27.inputs.json"
MAP="docs/evidence/lineage/open-prs-board-map-2026-12-27.json"
MD="docs/evidence/lineage/open-prs-board-map-2026-12-27.md"
PROPOSAL="docs/plans/architecture/remed-remediation-project-2026-12-27.json"

tmp=$(mktemp -d "${TMPDIR:-/tmp}/open-pr-board-map.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

fake_bin="$tmp/fake-bin"
mkdir -p "$fake_bin"
cat >"$fake_bin/gh" <<'SH'
#!/usr/bin/env bash
echo "open_pr_board_map.sh: gh was invoked: $*" >&2
exit 99
SH
chmod +x "$fake_bin/gh"
export PATH="$fake_bin:$PATH"

py() { python3 -I - "$@"; }

# --------------------------------------------------------------------------- OPBM.1

if wants OPBM.1; then
  ok1=1
  $M --inputs "$INPUTS" --plan "$PLAN" --proposal "$PROPOSAL" \
    --out-json "$tmp/map.json" --out-md "$tmp/map.md" || ok1=0
  py "$tmp/map.json" <<'PY' || ok1=0
import json, sys
doc = json.load(open(sys.argv[1]))
s = doc["summary"]
assert s["open_prs"] == 24, s["open_prs"]
assert s["named_prs_present"] is True, s["named_prs_missing"]
assert s["homes"] == {"existing_wp": 1, "proposed_remediation_wp": 22, "no_home": 1}, s["homes"]
assert s["unmapped"] == [], s["unmapped"]
rows = {r["number"]: r for r in doc["prs"]}
named = [4204, 4200, 4199, 4191, 4189, 4181, 4180, 4178, 4175, 4174, 4172, 4167,
         4163, 4159, 4152, 3847, 3845, 3841, 3837, 3824]
assert all(n in rows for n in named), [n for n in named if n not in rows]
for row in doc["prs"]:
    home = row["home"]
    assert row["head_branch"], row["number"]
    assert home["kind"] in ("existing_wp", "proposed_remediation_wp", "no_home"), row["number"]
    if home["kind"] == "existing_wp":
        assert home["wp_id"] and home["project_key"], row["number"]
    if home["kind"] == "proposed_remediation_wp":
        assert home["project_key"] == "REMED" and home["wp_index"] is not None, row["number"]
PY
  # the committed evidence reproduces and --check exits 0
  $M --check --inputs "$INPUTS" --plan "$PLAN" --proposal "$PROPOSAL" \
    --out-json "$MAP" --out-md "$MD" >/dev/null 2>&1 || ok1=0
  # an unmapped PR makes --check exit 1 and names it
  py "$INPUTS" "$tmp/tampered.json" <<'PY'
import json, sys
doc = json.load(open(sys.argv[1]))
doc["open_prs"].append({
    "number": 9999, "title": "unmapped probe", "head_ref": "issue/9999-probe",
    "base_ref": "main", "draft": False, "created_at": "2026-12-27T12:00:00Z",
    "closing_issues": [], "labels": [],
})
json.dump(doc, open(sys.argv[2], "w"))
PY
  $M --inputs "$tmp/tampered.json" --plan "$PLAN" --proposal "$PROPOSAL" \
    --out-json "$tmp/tampered-map.json" --out-md "$tmp/tampered-map.md" >/dev/null 2>&1 || ok1=0
  if $M --check --inputs "$tmp/tampered.json" --plan "$PLAN" --proposal "$PROPOSAL" \
      --out-json "$tmp/tampered-map.json" --out-md "$tmp/tampered-map.md" >/dev/null 2>"$tmp/tampered.err"; then
    ok1=0
  fi
  grep -q "unmapped" "$tmp/tampered.err" || ok1=0
  if [ "$ok1" = 1 ]; then ok OPBM.1; else bad OPBM.1; fi
fi

# --------------------------------------------------------------------------- OPBM.2

if wants OPBM.2; then
  ok2=1
  py "$MAP" <<'PY' || ok2=0
import json, sys
doc = json.load(open(sys.argv[1]))
board = doc["board"]
assert board["items_total"] == 297, board["items_total"]
assert board["status_counts"] == {"Todo": 294, "In Progress": 2, "Done": 1}, board["status_counts"]
assert board["state_counts"] == {"Ready": 56, "Blocked": 238, "none": 3}, board["state_counts"]
stale = {i["number"]: i for i in board["stale_in_progress"]}
assert set(stale) == {2042, 3023}, sorted(stale)
for number, wp8 in ((2042, "02aa2910"), (3023, "9ad92de0")):
    item = stale[number]
    assert item["is_work_package_anchor"] is False, number
    assert item["work_package"].startswith(wp8), item["work_package"]
    assert item["derived_state"] == "Blocked", item["derived_state"]
    assert item["recommendation"] == "Todo", item["recommendation"]
    assert item["anchor_issue"], number
PY
  if [ "$ok2" = 1 ]; then ok OPBM.2; else bad OPBM.2; fi
fi

# --------------------------------------------------------------------------- OPBM.3

if wants OPBM.3; then
  ok3=1
  py "$PROPOSAL" "$PLAN" "$INPUTS" <<'PY' || ok3=0
import hashlib, json, re, sys
proposal = json.load(open(sys.argv[1]))
plan_path = sys.argv[2]
plan_sha = hashlib.sha256(open(plan_path, "rb").read()).hexdigest()
project = proposal["project"]
assert project["key"] == "REMED", project["key"]
assert project["tranche"] == 0, project["tranche"]
assert project["capability"] == "C-04", project["capability"]
assert proposal["baseline"]["plan_sha256"] == plan_sha, (
    "the A3 plan on main differs from the proposal baseline — this unit must not modify the plan")
streams = proposal["streams"]
assert len(streams) == 11, len(streams)
assert [s["wp_index"] for s in streams] == list(range(11)), [s["wp_index"] for s in streams]
pattern = re.compile(
    r"^T0 - Foundations and work-package completion - REMED - Programme remediation - "
    r"WP[0-9]+ - .+ - <wp8>$")
for stream in streams:
    assert pattern.match(stream["title_template"]), stream["title_template"]
    assert stream["prs"], stream["stream"]
    assert stream["scenario"].startswith("REMED."), stream["scenario"]
prepared = proposal["prepared_change"]
assert "docs/plans/architecture/a3-remediation-plan.json" in prepared["files"]
assert "docs/plans/architecture/a2-trace-matrix.json" in prepared["files"]
assert prepared["rows"], prepared
assert prepared["owner_decision"], prepared
# every proposed stream's PRs are mapped to that stream in the committed map
doc = json.load(open("docs/evidence/lineage/open-prs-board-map-2026-12-27.json"))
by_pr = {r["number"]: r for r in doc["prs"]}
for stream in streams:
    for number in stream["prs"]:
        home = by_pr[number]["home"]
        assert home["kind"] == "proposed_remediation_wp", (number, home)
        assert home["stream"] == stream["stream"], (number, home)
PY
  if [ "$ok3" = 1 ]; then ok OPBM.3; else bad OPBM.3; fi
fi

exit "$fail"
