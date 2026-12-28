#!/usr/bin/env bash
# Offline harness for the in-flight work lineage map (ADR 0043, issue #3852).
#
# Pure and offline: fixture plan/snapshot under a temp dir, the deterministic builder
# `scripts/ci/in_flight_map.py`, and the committed evidence for the reproducibility check.
# No network; a fake `gh` on PATH fails loudly if the builder ever shells out.
#
# @verify=IFM.1 the map inventories every in-flight class and all A3 work packages honestly
# @verify=IFM.2 the collector command plan is read-only and mutating gh/git calls are refused
# @verify=IFM.3 project and tranche resolve deterministically; conflicts are ambiguous
# @verify=IFM.4 work-package matching signals resolve, report ambiguity, or stay unmatched with candidates
# @verify=IFM.5 the five dispositions are assigned deterministically
# @verify=IFM.6 compliance is grandfathered before 2026-12-27, non-compliant after; gaps and duplicates fire
# @verify=IFM.7 the five explicit lists are emitted, internally consistent and summarised in Markdown
# @verify=IFM.8 the committed report reproduces from the committed snapshot and tampering fails --check
# @verify=IFM.9 the lineage evidence carries no absolute home-directory path; a home-path snapshot renders repo-relative worktrees
# @verify=IFM.10 the collector records a repo-relative worktree path and no absolute home-directory path
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "in_flight_map.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-all}"
case "$only" in
  all|IFM.1|IFM.2|IFM.3|IFM.4|IFM.5|IFM.6|IFM.7|IFM.8|IFM.9|IFM.10) ;;
  *) echo "in_flight_map.sh: unknown scenario $only (want IFM.1..IFM.10 or all)" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

M="python3 -I scripts/ci/in_flight_map.py"
PLAN_COMMITTED="docs/plans/architecture/a3-remediation-plan.json"
SNAP_COMMITTED="docs/evidence/lineage/in-flight-snapshot-2026-12-27.json"
MAP_COMMITTED="docs/evidence/lineage/in-flight-map-2026-12-27.json"
MD_COMMITTED="docs/evidence/lineage/in-flight-map-2026-12-27.md"

tmp=$(mktemp -d "${TMPDIR:-/tmp}/in-flight-map.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# A fake `gh` proves the builder/check path never shells out to GitHub.
fake_bin="$tmp/fake-bin"
mkdir -p "$fake_bin"
cat >"$fake_bin/gh" <<'SH'
#!/usr/bin/env bash
echo "in_flight_map.sh: gh was invoked: $*" >&2
exit 99
SH
chmod +x "$fake_bin/gh"
export PATH="$fake_bin:$PATH"

py() { python3 -I - "$@"; }

# --------------------------------------------------------------------------- fixtures

cat >"$tmp/plan.json" <<'JSON'
{
  "schema": "conveyor-remediation-plan/v1",
  "measured_at": "2026-12-26",
  "projects": [
    {"id": "p1", "key": "T1", "name": "First project", "meta": {"tranche": 2}, "declared_outputs": ["T1:alpha", "T1:beta"]},
    {"id": "p2", "key": "T2", "name": "Second project", "meta": {"tranche": 3}, "declared_outputs": ["T2:gamma"]},
    {"id": "p3", "key": "GEM", "name": "Blocked project", "meta": {"tranche": 0}, "declared_outputs": ["GEM:zeta"]}
  ],
  "tranches": [
    {"number": 0, "name": "Tranche 0", "state": "planned", "projects": ["GEM"]},
    {"number": 2, "name": "Tranche 2", "state": "planned", "projects": ["T1"]},
    {"number": 3, "name": "Tranche 3", "state": "planned", "projects": ["T2"]}
  ],
  "wbs_nodes": [
    {"id": "11111111-1111-4111-8111-111111111111", "kind": "work_package", "project_id": "p1", "project_key": "T1",
     "title": "T1 — alpha delivery topic", "outputs": ["T1:alpha"], "status": "open", "parent_id": "ph1"},
    {"id": "22222222-2222-4222-8222-222222222222", "kind": "work_package", "project_id": "p1", "project_key": "T1",
     "title": "T1 — beta delivery topic", "outputs": ["T1:beta"], "status": "open", "parent_id": "ph1"},
    {"id": "33333333-3333-4333-8333-333333333333", "kind": "work_package", "project_id": "p2", "project_key": "T2",
     "title": "T2 — gamma delivery topic", "outputs": ["T2:gamma"], "status": "open", "parent_id": "ph2"},
    {"id": "44444444-4444-4444-8444-444444444444", "kind": "work_package", "project_id": "p1", "project_key": "T1",
     "title": "T1 — shared topic phrase here", "outputs": ["T1:delta"], "status": "open", "parent_id": "ph1"},
    {"id": "55555555-5555-4555-8555-555555555555", "kind": "work_package", "project_id": "p1", "project_key": "T1",
     "title": "T1 — shared topic phrase here", "outputs": ["T1:epsilon"], "status": "open", "parent_id": "ph1"}
  ],
  "wbs_dependencies": [
    {"from": "11111111-1111-4111-8111-111111111111", "to": "22222222-2222-4222-8222-222222222222", "kind": "needs"},
    {"from": "22222222-2222-4222-8222-222222222222", "to": "33333333-3333-4333-8333-333333333333", "kind": "needs"}
  ],
  "dependencies": {"edges": [{"from": "T1", "to": "T2", "kind": "needs"}]},
  "owner_decisions": [
    {"id": "OD-1", "topic": "blocked project", "status": "pending-owner",
     "blocks": {"projects": ["GEM"], "skeleton": [], "summary": "blocks projects GEM in tranche(s) 0", "tranches": [0]}}
  ]
}
JSON

cat >"$tmp/snapshot.json" <<'JSON'
{
  "schema": "in-flight-snapshot/v1",
  "repository": "example/repo",
  "collected_at": "2026-12-26T23:59:00Z",
  "main_sha": "abc123def456",
  "window_hours": 48,
  "stale_hours": 24,
  "effective_since": "2026-12-27T00:00:00Z",
  "open_unit_total": 30,
  "open_issue_total": 35,
  "recent_created_unit_issues": 20,
  "excluded_branches": {"rescue_archive": 3, "gh_readonly_queue": 1},
  "open_prs": [
    {"number": 10, "title": "T1 — alpha delivery topic PR", "head_ref": "issue/10-alpha", "base_ref": "main",
     "is_draft": false, "created_at": "2026-12-26T20:00:00Z", "updated_at": "2026-12-26T20:00:00Z",
     "labels": [], "body": "Closes #10", "closing_issue_numbers": [10]},
    {"number": 11, "title": "batch PR", "head_ref": "issue/11-batch", "base_ref": "main",
     "is_draft": false, "created_at": "2026-12-26T20:00:00Z", "updated_at": "2026-12-26T20:00:00Z",
     "labels": [], "body": "Closes #11\nCloses #12", "closing_issue_numbers": [11, 12]},
    {"number": 12, "title": "registry: refresh the published issue registry (x)", "head_ref": "automation/issue-registry-x",
     "base_ref": "main", "is_draft": false, "created_at": "2026-12-26T20:00:00Z", "updated_at": "2026-12-26T20:00:00Z",
     "labels": [], "body": "", "closing_issue_numbers": []},
    {"number": 13, "title": "#13 beta work", "head_ref": "issue/13-beta", "base_ref": "main",
     "is_draft": false, "created_at": "2026-12-27T00:10:00Z", "updated_at": "2026-12-27T00:10:00Z",
     "labels": [], "body": "Closes #13", "closing_issue_numbers": [13]},
    {"number": 14, "title": "T1 — alpha delivery topic second", "head_ref": "issue/15-alpha-two", "base_ref": "main",
     "is_draft": false, "created_at": "2026-12-26T20:00:00Z", "updated_at": "2026-12-26T20:00:00Z",
     "labels": [], "body": "Closes #15", "closing_issue_numbers": [15]},
    {"number": 16, "title": "T1 — task PR", "head_ref": "issue/31-task", "base_ref": "main",
     "is_draft": false, "created_at": "2026-12-26T20:00:00Z", "updated_at": "2026-12-26T20:00:00Z",
     "labels": [], "body": "Closes #31", "closing_issue_numbers": [31]}
  ],
  "open_issues": [
    {"number": 10, "title": "T1 — alpha delivery topic", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 11, "title": "task one", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 12, "title": "T2 — gamma delivery topic", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T2"], "milestone": "T3", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `3` |"},
    {"number": 13, "title": "T1 — beta delivery topic", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-27T00:05:00Z",
     "updated_at": "2026-12-27T00:05:00Z", "body": "| Tranche | `2` |"},
    {"number": 14, "title": "T1 — shared topic phrase here", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 15, "title": "T1 — alpha delivery topic", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 16, "title": "T1 — stale wp item", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1", "wp:99999999-9999-4999-8999-999999999999"], "milestone": "T2",
     "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 17, "title": "GEM blocked item", "state": "OPEN",
     "labels": ["unit", "status:claimed", "GEM"], "milestone": "T0", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `0` |"},
    {"number": 18, "title": "no project signal item", "state": "OPEN",
     "labels": ["unit", "status:claimed"], "milestone": null, "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": ""},
    {"number": 19, "title": "T1 — claimed no branch", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 21, "title": "T1 — queued issue", "state": "OPEN",
     "labels": ["unit", "status:ready", "T1"], "milestone": "T2", "created_at": "2026-12-20T10:00:00Z",
     "updated_at": "2026-12-20T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 22, "title": "two project labels", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1", "T2"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": ""},
    {"number": 24, "title": "T1 — umbrella issue", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 25, "title": "T1 — member issue", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 26, "title": "T2: gamma prefix title", "state": "OPEN",
     "labels": ["unit", "status:claimed"], "milestone": null, "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": ""},
    {"number": 27, "title": "do T1:alpha work", "state": "OPEN",
     "labels": ["unit", "status:claimed"], "milestone": null, "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": ""},
    {"number": 28, "title": "T1 — wrong milestone", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T3", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `5` |"},
    {"number": 29, "title": "T1 — label matched", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1", "wp:11111111-1111-4111-8111-111111111111"], "milestone": "T2",
     "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 30, "title": "T1 — unassigned item", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"},
    {"number": 31, "title": "T1 — task work item", "state": "OPEN",
     "labels": ["unit", "status:claimed", "T1", "task"], "milestone": "T2", "created_at": "2026-12-26T10:00:00Z",
     "updated_at": "2026-12-26T10:00:00Z", "body": "| Tranche | `2` |"}
  ],
  "issue_facts": {
    "20": {"number": 20, "state": "CLOSED", "state_reason": "completed", "closed_at": "2026-12-26T20:00:00Z",
           "title": "old merged issue", "labels": ["unit", "T1"], "milestone": "T2",
           "closing_prs": [{"number": 90, "state": "MERGED", "merged_at": "2026-12-26T20:00:00Z"}]}
  },
  "branches": [
    {"name": "issue/10-alpha", "sha": "a1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 2,
     "merged_into_main": false, "linked_issue": 10, "linked_prs": [{"number": 10, "state": "OPEN", "merged_at": null, "created_at": "2026-12-26T20:00:00Z"},
      {"number": 7, "state": "CLOSED", "merged_at": null, "created_at": "2026-12-25T20:00:00Z"}], "worktree": null, "contains": []},
    {"name": "issue/11-batch", "sha": "b1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 2,
     "merged_into_main": false, "linked_issue": 11, "linked_prs": [{"number": 11, "state": "OPEN", "merged_at": null, "created_at": "2026-12-26T20:00:00Z"}], "worktree": null, "contains": []},
    {"name": "issue/13-beta", "sha": "c1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 13, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "issue/14-ambiguous", "sha": "d1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 14, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "issue/15-alpha-two", "sha": "e1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 15, "linked_prs": [{"number": 14, "state": "OPEN", "merged_at": null, "created_at": "2026-12-26T20:00:00Z"}], "worktree": null, "contains": []},
    {"name": "issue/16-stale-wp", "sha": "f1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 16, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "issue/17-gem", "sha": "g1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 17, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "issue/20-old", "sha": "h1", "committed_at": "2026-12-26T10:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 20, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "issue/24-umbrella", "sha": "i1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 3,
     "merged_into_main": false, "linked_issue": 24, "linked_prs": [], "worktree": null, "contains": ["issue/25-member"]},
    {"name": "issue/25-member", "sha": "j1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 2,
     "merged_into_main": false, "linked_issue": 25, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "issue/29-wp-label", "sha": "k1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 29, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "issue/30-unassigned", "sha": "l1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 30, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "issue/31-task", "sha": "m1", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": 31, "linked_prs": [{"number": 16, "state": "OPEN", "merged_at": null, "created_at": "2026-12-26T20:00:00Z"}], "worktree": null, "contains": []},
    {"name": "lane/active-lane", "sha": "n1", "committed_at": "2026-12-26T20:00:00Z", "in_window": true, "ahead_of_main": 4,
     "merged_into_main": false, "linked_issue": null, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "lane/stale-lane", "sha": "o1", "committed_at": "2026-12-20T10:00:00Z", "in_window": false, "ahead_of_main": 5,
     "merged_into_main": false, "linked_issue": null, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "automation/issue-registry-old", "sha": "p1", "committed_at": "2026-12-20T10:00:00Z", "in_window": false, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": null, "linked_prs": [], "worktree": null, "contains": []},
    {"name": "automation/issue-registry-x", "sha": "p2", "committed_at": "2026-12-26T22:00:00Z", "in_window": true, "ahead_of_main": 1,
     "merged_into_main": false, "linked_issue": null, "linked_prs": [{"number": 12, "state": "OPEN", "merged_at": null, "created_at": "2026-12-26T20:00:00Z"}], "worktree": null, "contains": []}
  ],
  "worktrees": [],
  "live_record": {"source": "fixture", "projects": 2, "tranches": 2, "work_packages": 1,
                  "project_tranches": {"T1": 5, "T2": 3, "GEM": 0}}
}
JSON

build() { # out map md
  local out="$1" md="$2"
  $M --plan "$tmp/plan.json" --snapshot "$tmp/snapshot.json" --out "$out" --md "$md" >"$tmp/build.out" 2>"$tmp/build.err"
  RC=$?
}

run_build_once() {
  build "$tmp/map.json" "$tmp/map.md"
}

# expect SCRIPT — run a python assertion over the fixture map ($MAP) and markdown ($MD).
expect() { # python-expression label
  local expr="$1" label="$2"
  if MAP="$tmp/map.json" MD="$tmp/map.md" SNAP="$tmp/snapshot.json" PLAN="$tmp/plan.json" python3 -I - "$expr" <<'PY'
import json
import os
import sys

expr = sys.argv[1]
m = json.load(open(os.environ["MAP"], encoding="utf-8"))
md = open(os.environ["MD"], encoding="utf-8").read()
snap = json.load(open(os.environ["SNAP"], encoding="utf-8"))
plan = json.load(open(os.environ["PLAN"], encoding="utf-8"))
items = {row["key"]: row for row in m["items"]}
if not eval(expr, {"m": m, "md": md, "snap": snap, "plan": plan, "items": items}):  # noqa: S307
    raise SystemExit(1)
PY
  then
    ok "$label"
  else
    bad "$label (assertion: $expr)"
  fi
}

# --------------------------------------------------------------------------- IFM.1

if wants IFM.1; then
  run_build_once
  if [ "$RC" -ne 0 ]; then
    bad "IFM.1 fixture build exited $RC: $(head -c 400 "$tmp/build.err")"
  else
    expect 'm["summary"]["items_total"] == len(m["items"]) == len(snap["open_prs"]) + len(snap["open_issues"]) + (len(snap["branches"]) - len(snap["open_prs"]))' \
      "IFM.1 item count equals PRs + issues + non-PR-head branches"
    expect 'm["summary"]["inventory"]["open_prs"] == len(snap["open_prs"]) and m["summary"]["inventory"]["issues_in_scope"] == len(snap["open_issues"]) and m["summary"]["inventory"]["remote_branches_total"] == len(snap["branches"])' \
      "IFM.1 inventory counts equal the snapshot inputs"
    expect 'm["summary"]["a3"]["projects"] == len(plan["projects"]) and m["summary"]["a3"]["tranches"] == len(plan["tranches"]) and len(m["a3_work_packages"]) == 5 and all(wp["anchor_issue"] is None for wp in m["a3_work_packages"]) and m["summary"]["a3"]["work_packages_anchored"] == 0' \
      "IFM.1 all A3 work packages are listed and 0 are anchored"
    expect 'm["summary"]["items_by_kind"] == {"pr": 6, "issue": 20, "branch": 11}' \
      "IFM.1 items_by_kind counts the fixture classes"
    expect 'all(item["anchor_issue"] is None and item["delivery_prs"] == [] for item in m["a3_work_packages"])' \
      "IFM.1 no anchor or delivery PR is invented for any work package"
    # determinism: a second build from the same snapshot is byte-identical
    build "$tmp/map2.json" "$tmp/map2.md"
    if cmp -s "$tmp/map.json" "$tmp/map2.json" && cmp -s "$tmp/map.md" "$tmp/map2.md"; then
      ok "IFM.1 the builder is deterministic from the snapshot"
    else
      bad "IFM.1 second build differs"
    fi
    expect '[(i["kind"], i["number"] if i["number"] is not None else 0, i.get("branch") or "") for i in m["items"]] == sorted([(i["kind"], i["number"] if i["number"] is not None else 0, i.get("branch") or "") for i in m["items"]], key=lambda t: ({"pr":0,"issue":1,"branch":2}[t[0]], t[1], t[2]))' \
      "IFM.1 item rows are deterministically ordered"
  fi
fi

# --------------------------------------------------------------------------- IFM.2

if wants IFM.2; then
  $M --print-collect-plan >"$tmp/collect-plan.json" 2>"$tmp/collect-plan.err"
  if [ $? -ne 0 ]; then
    bad "IFM.2 --print-collect-plan failed: $(head -c 300 "$tmp/collect-plan.err")"
  else
    if python3 -I - "$tmp/collect-plan.json" <<'PY'
import json
import sys
plan = json.load(open(sys.argv[1], encoding="utf-8"))
assert isinstance(plan, list) and plan, "empty collect plan"
import importlib.util
spec = importlib.util.spec_from_file_location("in_flight_map", "scripts/ci/in_flight_map.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
assert all(mod.argv_is_read_only(argv) for argv in plan), "a collect command is not read-only"
for bad in (
    ["gh", "issue", "edit", "1", "--add-label", "x"],
    ["gh", "pr", "merge", "1", "--auto"],
    ["gh", "issue", "comment", "1", "--body", "x"],
    ["gh", "pr", "create", "--title", "x"],
    ["git", "push", "origin", "branch"],
    ["git", "commit", "-m", "x"],
    ["git", "worktree", "add", "-b", "issue/1-x", ".worktrees/issue-1"],
    ["git", "reset", "--hard"],
):
    assert not mod.argv_is_read_only(bad), f"mutating argv accepted: {bad}"
calls = []
try:
    mod.guarded_run(["gh", "issue", "edit", "1"], runner=lambda argv: calls.append(argv) or "")
    raise AssertionError("guarded_run accepted a mutating gh call")
except mod.GuardError:
    pass
assert calls == [], "a mutating command reached the runner"
print("ok")
PY
    then
      ok "IFM.2 the collector command plan is read-only and mutating gh/git argv is refused"
    else
      bad "IFM.2 read-only collector assertion failed"
    fi
  fi
fi

# --------------------------------------------------------------------------- IFM.3

if wants IFM.3; then
  run_build_once
  expect 'items["issue:10"]["project"] == "T1" and items["issue:10"]["project_signal"] == "project_label" and items["issue:10"]["tranche"] == 2' \
    "IFM.3 a project-key label resolves the project and the A3 tranche"
  expect 'items["issue:26"]["project"] == "T2" and items["issue:26"]["project_signal"] == "title_prefix" and items["issue:26"]["tranche"] == 3 and "missing_milestone" in items["issue:26"]["gaps"]' \
    "IFM.3 a title prefix resolves the project and reports the missing milestone"
  expect 'items["issue:27"]["project"] == "T1" and items["issue:27"]["project_signal"] == "wbs_output_ref"' \
    "IFM.3 an output reference resolves the project"
  expect 'items["issue:22"]["project"] is None and items["issue:22"]["project_status"] == "ambiguous" and sorted(items["issue:22"]["project_candidates"]) == ["T1", "T2"] and items["issue:22"]["disposition"] == "needs_owner"' \
    "IFM.3 two project-key labels are ambiguous, with candidates, and needs_owner"
  expect 'items["issue:18"]["project"] is None and items["issue:18"]["project_status"] == "unmatched" and items["issue:18"]["disposition"] == "needs_owner"' \
    "IFM.3 no project signal is reported unmatched"
  expect 'items["pr:11"]["project_status"] == "ambiguous" and sorted(items["pr:11"]["project_candidates"]) == ["T1", "T2"] and items["pr:11"]["disposition"] == "needs_owner" and items["pr:11"]["disposition_reason"] == "multi_project_batch" and "multi_project_batch" in items["pr:11"]["gaps"]' \
    "IFM.3 a PR closing issues of two projects is a multi-project batch -> needs_owner"
  expect ' "milestone_mismatch" in items["issue:28"]["gaps"] and "programme_tranche_mismatch" in items["issue:28"]["gaps"] and items["issue:28"]["tranche"] == 2' \
    "IFM.3 a wrong milestone and wrong Programme Tranche are gaps against the A3 tranche"
  expect 'items["issue:22"]["disposition"] == "needs_owner" and items["issue:18"]["disposition"] == "needs_owner"' \
    "IFM.3 ambiguous and unmatched items need an owner"
fi

# --------------------------------------------------------------------------- IFM.4

if wants IFM.4; then
  run_build_once
  expect 'items["issue:10"]["work_package"] == "11111111-1111-4111-8111-111111111111" and items["issue:10"]["work_package_signal"] == "wp_topic_phrase" and items["issue:10"]["work_package_status"] == "matched"' \
    "IFM.4 a title topic phrase resolves the exact work package"
  expect 'items["issue:13"]["work_package"] == "22222222-2222-4222-8222-222222222222" and items["issue:13"]["work_package_signal"] == "wp_topic_phrase"' \
    "IFM.4 a second project topic resolves its own work package"
  expect 'items["issue:27"]["work_package"] == "11111111-1111-4111-8111-111111111111" and "wp_output_ref:T1:alpha" in items["issue:27"]["work_package_signals"]' \
    "IFM.4 an output reference resolves the work package"
  expect 'items["issue:29"]["work_package"] == "11111111-1111-4111-8111-111111111111" and items["issue:29"]["work_package_signal"] == "wp_label"' \
    "IFM.4 a wp:<uuid> label resolves the work package"
  expect 'items["issue:14"]["work_package"] is None and items["issue:14"]["work_package_status"] == "ambiguous" and items["issue:14"]["work_package_reason"] == "multiple_work_packages" and len(items["issue:14"]["work_package_candidates"]) == 2' \
    "IFM.4 two matching work packages are ambiguous, not guessed"
  expect 'items["issue:16"]["work_package"] is None and items["issue:16"]["work_package_reason"] == "stale_wp_label"' \
    "IFM.4 a stale wp label is reported and never re-pointed"
  expect 'items["issue:30"]["work_package"] is None and items["issue:30"]["work_package_reason"] == "no_work_package_signal" and sorted(items["issue:30"]["work_package_candidates"]) == sorted(["11111111-1111-4111-8111-111111111111","22222222-2222-4222-8222-222222222222","44444444-4444-4444-8444-444444444444","55555555-5555-4555-8555-555555555555"])' \
    "IFM.4 an unmatched item lists its project's candidate work packages"
  expect 'all(item["work_package"] is None for item in m["items"] if item["work_package_status"] != "matched")' \
    "IFM.4 no work package id is invented for unmatched or ambiguous items"
fi

# --------------------------------------------------------------------------- IFM.5

if wants IFM.5; then
  run_build_once
  expect 'items["pr:10"]["disposition"] == "in_flight_wp_pr"' \
    "IFM.5 an open single-project delivery PR is in_flight_wp_pr"
  expect 'items["issue:11"]["disposition"] == "task_issue" and "batch" in items["issue:11"]["disposition_reason"]' \
    "IFM.5 an issue closed by a batch PR is a task_issue"
  expect 'items["branch:issue/20-old"]["disposition"] == "superseded" and items["branch:issue/20-old"]["disposition_reason"] == "issue_closed_by_merged_pr"' \
    "IFM.5 a branch for an already-merged closed issue is superseded"
  expect 'items["pr:12"]["disposition"] == "non_programme" and items["branch:automation/issue-registry-old"]["disposition"] == "non_programme"' \
    "IFM.5 automation PRs and branches are non_programme"
  expect 'items["pr:11"]["disposition"] == "needs_owner" and items["issue:17"]["disposition"] == "needs_owner" and items["issue:17"]["disposition_reason"] == "owner_decision_pending" and items["issue:17"]["blocking_owner_decisions"] == ["OD-1"]' \
    "IFM.5 ambiguous items and pending owner decisions are needs_owner"
  expect 'items["branch:lane/active-lane"]["disposition"] == "needs_owner" and items["branch:lane/stale-lane"]["disposition"] == "superseded" and items["branch:lane/stale-lane"]["disposition_reason"] == "stale_lane_no_open_pr"' \
    "IFM.5 unlinked active lane is needs_owner; an old lane is superseded"
  expect 'items["issue:21"]["disposition"] == "task_issue" and items["issue:19"]["disposition"] == "superseded" and items["issue:19"]["disposition_reason"] == "stale_claim_without_branch"' \
    "IFM.5 unclaimed queue issue is task_issue; a claimed issue with no branch is a stale claim"
  expect 'set(m["summary"]["dispositions"]) == {"in_flight_wp_pr", "task_issue", "superseded", "non_programme", "needs_owner"} and sum(m["summary"]["dispositions"].values()) == m["summary"]["items_total"]' \
    "IFM.5 every item carries exactly one of the five dispositions"
fi

# --------------------------------------------------------------------------- IFM.6

if wants IFM.6; then
  run_build_once
  expect 'items["pr:10"]["compliance"] == "grandfathered" and items["pr:10"]["created_before_effective"] is True and "legacy_branch_name" in items["pr:10"]["gaps"] and "no_anchor_issue" in items["pr:10"]["gaps"] and "no_wp_label" in items["pr:10"]["gaps"]' \
    "IFM.6 a pre-2026-12-27 PR is grandfathered with its target gaps"
  expect 'items["issue:13"]["compliance"] == "non_compliant" and items["pr:13"]["compliance"] == "non_compliant"' \
    "IFM.6 a post-2026-12-27 item with gaps is non_compliant"
  expect 'items["pr:12"]["compliance"] == "compliant" and items["pr:12"]["gaps"] == []' \
    "IFM.6 an item with no target gaps is compliant"
  expect 'any(g["kind"] == "duplicate_work_package_pr" and g["work_package"] == "11111111-1111-4111-8111-111111111111" and sorted(x["key"] for x in g["members"]) == ["pr:10", "pr:14"] for g in m["lists"]["c_duplicate_wp_or_lane"])' \
    "IFM.6 two active PRs on the same work package are reported duplicate_work_package_pr"
  expect 'any(g["kind"] == "branch_contains_open_lane" and sorted(x["key"] for x in g["members"]) == ["branch:issue/24-umbrella", "branch:issue/25-member"] for g in m["lists"]["c_duplicate_wp_or_lane"])' \
    "IFM.6 a branch containing another open lane's tip is a duplicate-lane group"
  expect 'any(g["kind"] == "branch_reused_by_multiple_prs" and "pr:10" in [x["key"] for x in g["members"]] for g in m["lists"]["c_duplicate_wp_or_lane"])' \
    "IFM.6 a branch reused by a second PR is reported"
  expect '"task_pr_forbidden" in items["pr:16"]["gaps"] and items["pr:16"]["disposition"] == "needs_owner" and items["issue:31"]["disposition"] == "task_issue" and "task_pr_forbidden" in items["issue:31"]["gaps"]' \
    "IFM.6 a task issue with its own PR is refused task_pr_forbidden"
  expect '"claimed_without_branch" in items["issue:19"]["gaps"] and "stale_claim_without_branch" in items["issue:19"]["gaps"]' \
    "IFM.6 a claimed issue with no branch is named"
  expect 'items["issue:16"]["work_package_reason"] == "stale_wp_label" and "work_package_ambiguous" in items["issue:14"]["gaps"]' \
    "IFM.6 stale and ambiguous work-package gaps are named"
  # anchor issues: a compliant anchor resolves the WP and clears no_anchor_issue on its items
  python3 -I - "$tmp/snapshot.json" "$tmp/snapshot-anchor.json" "$tmp/snapshot-anchor-bad.json" <<'PY'
import json
import sys
snap = json.load(open(sys.argv[1], encoding="utf-8"))
one = dict(snap)
one["work_package_anchors"] = [
    {"number": 500, "title": "T2 - Foundations - T1 - First project - WP0 - alpha delivery topic - 11111111", "state": "OPEN",
     "labels": ["work-package", "T1", "wp:11111111-1111-4111-8111-111111111111"], "milestone": "T2",
     "created_at": "2026-12-26T23:59:00Z", "updated_at": "2026-12-26T23:59:00Z"},
    {"number": 501, "title": "T2 - Foundations - T1 - First project - WP0 - stale anchor - 99999999", "state": "OPEN",
     "labels": ["work-package", "T1", "wp:99999999-9999-4999-8999-999999999999"], "milestone": "T2",
     "created_at": "2026-12-26T23:59:00Z", "updated_at": "2026-12-26T23:59:00Z"},
]
json.dump(one, open(sys.argv[2], "w", encoding="utf-8"), indent=1, sort_keys=True)
bad = dict(snap)
bad["work_package_anchors"] = [
    {"number": 502, "title": "T3 - Delivery - T2 - Second project - WP0 - gamma delivery topic - 22222222", "state": "OPEN",
     "labels": ["work-package", "wp:22222222-2222-4222-8222-222222222222"], "milestone": "T9",
     "created_at": "2026-12-26T23:59:00Z", "updated_at": "2026-12-26T23:59:00Z"},
]
json.dump(bad, open(sys.argv[3], "w", encoding="utf-8"), indent=1, sort_keys=True)
PY
  $M --plan "$tmp/plan.json" --snapshot "$tmp/snapshot-anchor.json" --out "$tmp/map-anchor.json" --md "$tmp/map-anchor.md" >/dev/null 2>"$tmp/build-anchor.err"
  $M --plan "$tmp/plan.json" --snapshot "$tmp/snapshot-anchor-bad.json" --out "$tmp/map-anchor-bad.json" --md "$tmp/map-anchor-bad.md" >/dev/null 2>"$tmp/build-anchor-bad.err"
  if python3 -I - "$tmp/map-anchor.json" "$tmp/map-anchor-bad.json" <<'PY'
import json
import sys
m = json.load(open(sys.argv[1], encoding="utf-8"))
bad = json.load(open(sys.argv[2], encoding="utf-8"))
items = {row["key"]: row for row in m["items"]}
a3 = m["summary"]["a3"]
wps = {wp["id"]: wp for wp in m["a3_work_packages"]}
wp1 = "11111111-1111-4111-8111-111111111111"
wp2 = "22222222-2222-4222-8222-222222222222"
assert a3["work_packages_anchored"] == 1 and a3["anchor_issues_total"] == 2, a3
assert a3["anchor_issues_compliant"] == 1 and a3["anchor_issues_unlinked"] == 1, a3
assert wps[wp1]["anchor_issue"] == 500 and wps[wp1]["anchor_gaps"] == []
assert wps[wp2]["anchor_issue"] is None
assert items["pr:10"]["anchor_issue"] == 500 and "no_anchor_issue" not in items["pr:10"]["gaps"]
assert items["issue:10"]["anchor_issue"] == 500 and "no_anchor_issue" not in items["issue:10"]["gaps"]
assert items["pr:13"]["anchor_issue"] is None and "no_anchor_issue" in items["pr:13"]["gaps"]
assert m["anchor_issues_unlinked"][0]["number"] == 501 and m["anchor_issues_unlinked"][0]["reason"] == "stale_wp_label"
bad_wps = {wp["id"]: wp for wp in bad["a3_work_packages"]}
assert bad_wps[wp2]["anchor_issue"] == 502
assert sorted(bad_wps[wp2]["anchor_gaps"]) == ["anchor_milestone_mismatch", "anchor_missing_project_label"]
assert bad["summary"]["a3"]["anchor_issues_compliant"] == 0
print("ok")
PY
  then
    ok "IFM.6 a compliant anchor resolves its work package and an anchor with gaps is reported, never re-pointed"
  else
    bad "IFM.6 anchor resolution assertion failed"
  fi
fi

# --------------------------------------------------------------------------- IFM.7

if wants IFM.7; then
  run_build_once
  expect 'any(r["pr"] == 10 for r in m["lists"]["a_reterm_as_wp_pr"]) and all(r["pr"] != 12 for r in m["lists"]["a_reterm_as_wp_pr"])' \
    "IFM.7 list (a) names a programme PR and excludes the automation PR"
  expect 'any(r["issue"] == 10 for r in m["lists"]["b_need_anchor_or_rework"]) and any(r["issue"] == 19 for r in m["lists"]["b_need_anchor_or_rework"])' \
    "IFM.7 list (b) names issues needing an anchor or rework"
  expect 'any(g["kind"] == "duplicate_work_package_pr" for g in m["lists"]["c_duplicate_wp_or_lane"]) and any(member["key"] == "pr:10" for g in m["lists"]["c_duplicate_wp_or_lane"] for member in g["members"])' \
    "IFM.7 list (c) names the duplicate work-package group"
  expect 'any(r.get("branch") == "issue/20-old" for r in m["lists"]["d_stale_superseded_lanes"]) and any(r.get("branch") == "lane/stale-lane" for r in m["lists"]["d_stale_superseded_lanes"]) and any(r.get("issue") == 19 for r in m["lists"]["d_stale_superseded_lanes"])' \
    "IFM.7 list (d) names stale/superseded branches and stale claims"
  expect 'any(r["key"] == "pr:11" and r["category"] == "multi_project_batch" for r in m["lists"]["e_unmatched_needs_owner"]) and any(r["key"] == "issue:17" and r["category"] == "owner_decision_pending" for r in m["lists"]["e_unmatched_needs_owner"]) and any(r["key"] == "issue:18" and r["category"] == "project_unmatched" for r in m["lists"]["e_unmatched_needs_owner"])' \
    "IFM.7 list (e) names unmatched items needing an owner decision"
  expect 'set(r["key"] for r in m["lists"]["a_reterm_as_wp_pr"]) <= set(items) and all(r["key"] in items for g in m["lists"]["c_duplicate_wp_or_lane"] for r in g["members"]) and all(r["key"] in items for r in m["lists"]["e_unmatched_needs_owner"])' \
    "IFM.7 every listed key exists in the items"
  expect 'all(("| " + label + " | " + str(m["summary"]["list_counts"][key]) + " |") in md for label, key in [("(a) PRs to reterm/relabel as work-package PRs", "a_reterm_as_wp_pr"), ("(b) issues needing an anchor or rework", "b_need_anchor_or_rework"), ("(c) duplicate work-package / lane groups", "c_duplicate_wp_or_lane"), ("(d) stale/superseded lanes and claims", "d_stale_superseded_lanes"), ("(e) unmatched items needing an owner decision", "e_unmatched_needs_owner")])' \
    "IFM.7 the Markdown list counts equal the JSON counts"
  expect '"## (a) PRs that should be retermed / relabelled as work-package PRs" in md and "## (e) Unmatched items needing an owner decision" in md' \
    "IFM.7 the Markdown summary carries the explicit list sections"
fi

# --------------------------------------------------------------------------- IFM.8

if wants IFM.8; then
  # the committed report reproduces from the committed snapshot and A3 plan with no gh call
  $M --plan "$PLAN_COMMITTED" --snapshot "$SNAP_COMMITTED" --check "$MAP_COMMITTED" --md "$MD_COMMITTED" \
    >"$tmp/check.out" 2>"$tmp/check.err"
  rc=$?
  if [ "$rc" -eq 0 ] && grep -Fq "report matches" "$tmp/check.out"; then
    ok "IFM.8 the committed report matches a fresh build from the committed snapshot"
  else
    bad "IFM.8 committed --check exited $rc: $(head -c 400 "$tmp/check.err")"
  fi
  if python3 -I - "$MAP_COMMITTED" "$PLAN_COMMITTED" "$SNAP_COMMITTED" <<'PY'
import json
import sys
report = json.load(open(sys.argv[1], encoding="utf-8"))
plan = json.load(open(sys.argv[2], encoding="utf-8"))
snap = json.load(open(sys.argv[3], encoding="utf-8"))
wps = [n for n in plan.get("wbs_nodes") or [] if n.get("kind") == "work_package"]
assert report["schema"] == "in-flight-lineage-map/v1"
assert len(report["a3_work_packages"]) == len(wps) == 310
a3 = report["summary"]["a3"]
anchors = snap.get("work_package_anchors") or []
anchor_wps = {l[3:] for a in anchors for l in a.get("labels") or [] if l.startswith("wp:")}
assert a3["work_packages_anchored"] == len(anchor_wps) == sum(1 for wp in report["a3_work_packages"] if wp["anchor_issue"])
assert a3["work_packages_anchored"] > 0 and a3["anchor_issues_total"] == len(anchors)
assert a3["anchor_issues_compliant"] == len(anchors) == a3["work_packages_anchored"]
assert all(wp["anchor_gaps"] == [] for wp in report["a3_work_packages"] if wp["anchor_issue"])
assert all(isinstance(wp["anchor_issue"], int) for wp in report["a3_work_packages"] if wp["anchor_issue"] is not None)
anchored_ids = {wp["id"] for wp in report["a3_work_packages"] if wp["anchor_issue"]}
for item in report["items"]:
    if item.get("work_package_status") == "matched" and item.get("work_package") in anchored_ids:
        assert "no_anchor_issue" not in item["gaps"], item["key"]
        assert item["anchor_issue"] in anchors and isinstance(item["anchor_issue"], int)
assert a3["work_packages"] == 310
assert a3["projects"] == 85 and a3["tranches"] == 14
assert report["summary"]["items_total"] == len(report["items"]) > 0
assert set(report["summary"]["dispositions"]) == {"in_flight_wp_pr", "task_issue", "superseded", "non_programme", "needs_owner"}
assert set(report["lists"]) == {"a_reterm_as_wp_pr", "b_need_anchor_or_rework", "c_duplicate_wp_or_lane", "d_stale_superseded_lanes", "e_unmatched_needs_owner"}
print("ok")
PY
  then
    ok "IFM.8 the committed map carries 310 A3 work packages, 85 projects, 14 tranches and resolves every anchor issue"
  else
    bad "IFM.8 committed map structure assertion failed"
  fi
  # a tampered copy fails --check (exit 1) naming the drifted section
  cp "$MAP_COMMITTED" "$tmp/tampered.json"
  python3 -I - "$tmp/tampered.json" <<'PY'
import json
import sys
path = sys.argv[1]
data = json.load(open(path, encoding="utf-8"))
data["summary"]["items_total"] = int(data["summary"]["items_total"]) + 1
json.dump(data, open(path, "w", encoding="utf-8"), indent=1, sort_keys=True)
PY
  $M --plan "$PLAN_COMMITTED" --snapshot "$SNAP_COMMITTED" --check "$tmp/tampered.json" \
    >"$tmp/tamper.out" 2>"$tmp/tamper.err"
  rc2=$?
  if [ "$rc2" -eq 1 ] && grep -Fq "section summary differs" "$tmp/tamper.err"; then
    ok "IFM.8 a tampered report fails --check with exit 1 naming the drifted section"
  else
    bad "IFM.8 tampered --check exited $rc2: $(head -c 400 "$tmp/tamper.err")"
  fi
  # the builder/check path never touches gh (fake gh on PATH exits 99 if called)
  if [ ! -s "$tmp/tamper.out" ] || ! grep -Fq "gh was invoked" "$tmp/tamper.err"; then
    ok "IFM.8 the map build and check never invoke gh"
  else
    bad "IFM.8 gh was invoked during the offline build/check"
  fi
fi

# --------------------------------------------------------------------------- IFM.9

if wants IFM.9; then
  # No file under docs/evidence/lineage/ may carry an absolute home-directory path.
  if grep -rEl -e '/Users/[A-Za-z0-9]' -e '/home/[A-Za-z0-9]' docs/evidence/lineage/ \
    >"$tmp/home-hits.txt" 2>/dev/null; then
    bad "IFM.9 lineage evidence carries an absolute home-directory path: $(tr '\n' ' ' <"$tmp/home-hits.txt")"
  else
    ok "IFM.9 no file under docs/evidence/lineage/ carries an absolute home-directory path"
  fi
  # Rebuilding from a snapshot captured under an absolute home directory emits repo-relative paths.
  python3 -I - "$tmp/snapshot.json" "$tmp/snapshot-home.json" <<'PY'
import json
import sys
snap = json.load(open(sys.argv[1], encoding="utf-8"))
snap["worktrees"] = [
    {"path": "/Users/someone/repo/.worktrees/issue-1", "branch": "issue/1-x", "sha": "a1",
     "detached": False, "in_repo": True, "committed_at": "2026-12-26T22:00:00Z"},
    {"path": "/Users/someone/repo", "branch": "main", "sha": "b1",
     "detached": False, "in_repo": True, "committed_at": "2026-12-26T22:00:00Z"},
]
for branch in snap.get("branches") or []:
    if branch.get("name") == "issue/14-ambiguous":
        branch["worktree"] = "/Users/someone/repo/.worktrees/issue-14"
json.dump(snap, open(sys.argv[2], "w", encoding="utf-8"), indent=1, sort_keys=True)
PY
  $M --plan "$tmp/plan.json" --snapshot "$tmp/snapshot-home.json" \
    --out "$tmp/map-home.json" --md "$tmp/map-home.md" >/dev/null 2>"$tmp/build-home.err"
  if python3 -I - "$tmp/map-home.json" "$tmp/map-home.md" <<'PY'
import json
import sys
m = json.load(open(sys.argv[1], encoding="utf-8"))
md = open(sys.argv[2], encoding="utf-8").read()
items = {row["key"]: row for row in m["items"]}
assert items["branch:issue/1-x"]["worktree"] == ".worktrees/issue-1", items["branch:issue/1-x"]["worktree"]
assert items["branch:issue/1-x"]["worktrees"] == [".worktrees/issue-1"]
assert items["branch:issue/14-ambiguous"]["worktree"] == ".worktrees/issue-14", items["branch:issue/14-ambiguous"]["worktree"]
text = json.dumps(m) + "\n" + md
assert "/Users/" not in text and "/home/" not in text, "absolute home path leaked"
print("ok")
PY
  then
    ok "IFM.9 an absolute-home snapshot renders repo-relative worktree paths and no home path reaches the map"
  else
    bad "IFM.9 absolute-home worktree path assertion failed"
  fi
fi

# --------------------------------------------------------------------------- IFM.10

if wants IFM.10; then
  # The collector records a repo-relative path for an in-repo worktree and no home path.
  repo="$tmp/collector-repo"
  clean_git() {
    env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_PREFIX \
        -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES git "$@"
  }
  clean_git init -q -b main "$repo"
  clean_git -C "$repo" config user.email "test@example.invalid"
  clean_git -C "$repo" config user.name "Test"
  echo x >"$repo/README.md"
  clean_git -C "$repo" add README.md
  clean_git -C "$repo" commit -q -m "base"
  clean_git -C "$repo" worktree add -q -b issue/1-x "$repo/.worktrees/issue-1"
  if python3 -I - "$repo" <<'PY'
import importlib.util
import os
import subprocess
import sys

spec = importlib.util.spec_from_file_location("in_flight_map", "scripts/ci/in_flight_map.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
repo = sys.argv[1]
env = {
    key: value
    for key, value in os.environ.items()
    if key not in (
        "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR",
        "GIT_PREFIX", "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    )
}


def git(*args):
    return subprocess.run(
        ["git", "-C", repo, *args], capture_output=True, text=True, check=True, env=env
    ).stdout


worktrees = mod._collect_worktrees(git, repo)
by_branch = {w["branch"]: w for w in worktrees}
assert by_branch["issue/1-x"]["in_repo"] is True, by_branch["issue/1-x"]
assert by_branch["issue/1-x"]["path"] == ".worktrees/issue-1", by_branch["issue/1-x"]["path"]
assert any(w["path"] == "." for w in worktrees), worktrees
assert not any("/Users/" in w["path"] or "/home/" in w["path"] for w in worktrees), worktrees
print("ok")
PY
  then
    ok "IFM.10 the collector records a repo-relative worktree path and no absolute home path"
  else
    bad "IFM.10 collector worktree path assertion failed"
  fi
fi

if [ "$fail" -eq 0 ]; then
  exit 0
fi
exit 1
