#!/usr/bin/env bash
# Offline harness for the readable work-package / task title convention (owner direction
# 2026-12-27, issue #4164).
#
#   @verify=WPT.1 an anchor title is tranche, project, WP index, WP name and the uuid last
#   @verify=WPT.2 a task title adds the IS index and issue name before the uuid
#   @verify=WPT.3 the builders emit the readable convention and the A3 plan carries readable tranche names
#   @verify=WPT.4 dry-run plans only retitles, apply writes only titles, a rerun writes nothing
#   @verify=WPT.5 the committed live report records every retitled anchor and task issue
#   @verify=WPT.6 the affected harnesses and the offline early gate pass
# Offline: no network, no real gh, no clock.
# Usage: bash scripts/ci/tests/wp_titles.sh [WPT.1|WPT.2|WPT.3|WPT.4|WPT.5|WPT.6]
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "wp_titles.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|WPT.1|WPT.2|WPT.3|WPT.4|WPT.5|WPT.6) ;;
  *) echo "wp_titles.sh: unknown scenario $only (want WPT.1..WPT.6)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }

M_REWORK="python3 -I scripts/ci/wp_title_rework.py"
M_ANCHOR="python3 -I scripts/ci/wp_anchor_issues.py"
M_IFPR="python3 -I scripts/ci/in_flight_pr_rework.py"
PLAN_REAL="docs/plans/architecture/a3-remediation-plan.json"
REPORT_REAL="docs/evidence/lineage/wp-title-rework-2026-12-27.json"

tmp=$(mktemp -d "${TMPDIR:-/tmp}/wp-titles-harness.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { printf 'ok: %s\n' "$1"; }
bad() { printf 'FAIL: %s\n' "$1"; fail=1; }

# --------------------------------------------------------------------------- fixture plan

W0="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
W1="bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"
W2="cccccccc-cccc-4ccc-8ccc-cccccccccccc"
W3="dddddddd-dddd-4ddd-8ddd-dddddddddddd"
export W0 W1 W2 W3

python3 - "$tmp" "$W0" "$W1" "$W2" "$W3" <<'PY'
import json
import sys
from pathlib import Path

tmp = Path(sys.argv[1])
W0, W1, W2, W3 = sys.argv[2:6]

def project(pid, key, name, tranche, outputs):
    return {
        "id": pid, "key": key, "name": name, "tranche": tranche,
        "meta": {"tranche": tranche}, "status": "active",
        "capability": "C-01", "capability_name": "Portfolio",
        "outcome": f"{key} outcome", "boundary": f"owns {key}",
        "requirements": ["RQ-01"], "benefits": ["B1"], "declared_outputs": outputs,
        "architecture_contract": {"adm_phase": "g", "plateau": "hld"},
    }

def wp(uid, pid, key, parent, position, title, outputs):
    return {
        "id": uid, "kind": "work_package", "parent_id": parent, "position": position,
        "project_id": pid, "project_key": key, "status": "open", "title": title,
        "outputs": outputs, "requirements": ["RQ-01"], "scenarios": [],
    }

plan = {
    "schema": "conveyor-remediation-plan/v1",
    "measured_at": "2026-12-27",
    "tranches": [
        {"number": 2, "name": "Foundations", "projects": ["T1"]},
        {"number": 3, "name": "Delivery", "projects": ["T2"]},
    ],
    "projects": [
        project("p-t1", "T1", "T1 — First project", 2, ["T1:alpha", "T1:beta"]),
        project("p-t2", "T2", "Second project", 3, ["T2:gamma"]),
    ],
    "wbs_nodes": [
        {"id": "ph-0", "kind": "phase", "parent_id": None, "position": 0,
         "project_id": "p-t1", "project_key": "T1", "title": "T1 — Contract", "status": "open"},
        {"id": "ph-1", "kind": "phase", "parent_id": None, "position": 1,
         "project_id": "p-t1", "project_key": "T1", "title": "T1 — Delivery", "status": "open"},
        wp(W0, "p-t1", "T1", "ph-0", 0, "T1 — architecture contract", ["T1:alpha"]),
        wp(W1, "p-t1", "T1", "ph-1", 0, "T1 — delivery package one", ["T1:beta"]),
        wp(W2, "p-t1", "T1", "ph-1", 1, "T1 — delivery package two", ["T1:beta"]),
        wp(W3, "p-t2", "T2", None, 0, "T2 — second project contract", ["T2:gamma"]),
    ],
    "wbs_dependencies": [],
    "benefit_schedule": [],
    "scenario_inventory": [],
}
(tmp / "plan.json").write_text(json.dumps(plan, indent=2) + "\n", encoding="utf-8")

issues = [
    {"number": 30, "title": "T1 — third task", "state": "OPEN", "labels": ["unit", "T1", f"wp:{W1}"]},
    {"number": 10, "title": "T1 — first task", "state": "OPEN", "labels": ["unit", "T1", f"wp:{W1}"]},
    {"number": 20, "title": "T1 — second task", "state": "OPEN", "labels": ["unit", "T1", f"wp:{W1}"]},
    {"number": 40, "title": "Task #500 T1 — legacy prefixed task", "state": "OPEN",
     "labels": ["unit", "T1", f"wp:{W1}"]},
    {"number": 50, "title": "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS4 - retitled task - bbbbbbbb",
     "state": "OPEN", "labels": ["unit", "T1", f"wp:{W1}"]},
    {"number": 60, "title": "closed task", "state": "CLOSED", "labels": ["unit", "T1", f"wp:{W1}"]},
    {"number": 70, "title": "anchor", "state": "OPEN", "labels": ["work-package", "T1", f"wp:{W0}"]},
]
(tmp / "issues.json").write_text(json.dumps(issues, indent=2) + "\n", encoding="utf-8")

rework_issues = [
    {"number": 900, "title": "Off convention anchor", "state": "OPEN",
     "labels": ["work-package", f"wp:{W0}"]},
    {"number": 901, "title": "WP 11111111 T1 — another anchor", "state": "OPEN",
     "labels": ["work-package", f"wp:{W1}"]},
    {"number": 902, "title": "T1 — first task", "state": "OPEN",
     "labels": ["unit", "T1", f"wp:{W1}"]},
    {"number": 903, "title": "T1 — second task", "state": "OPEN",
     "labels": ["unit", "T1", f"wp:{W1}"]},
    {"number": 904, "title": "closed anchor", "state": "CLOSED",
     "labels": ["work-package", f"wp:{W0}"]},
    {"number": 905, "title": "stale label issue", "state": "OPEN",
     "labels": ["unit", "wp:ffffffff-ffff-4fff-8fff-ffffffffffff"]},
    {"number": 906, "title": "plain issue", "state": "OPEN", "labels": ["unit", "T1"]},
]
(tmp / "rework-issues.json").write_text(json.dumps(rework_issues, indent=2) + "\n", encoding="utf-8")
PY

# Fake gh: records argv and exits 0 (for --apply scenarios only).
mkdir -p "$tmp/bin"
cat > "$tmp/bin/gh" <<'PY'
#!/usr/bin/env python3
import json, os, sys
with open(os.environ["FAKE_GH_LOG"], "a", encoding="utf-8") as handle:
    handle.write(json.dumps(sys.argv[1:]) + "\n")
PY
chmod +x "$tmp/bin/gh"
export FAKE_GH_LOG="$tmp/gh.log"
: > "$FAKE_GH_LOG"

# --------------------------------------------------------------------------- WPT.1

if wants WPT.1; then
  if python3 -I - "$tmp/plan.json" "$W0" "$W1" "$W2" "$W3" <<'PY'
import json, sys
sys.path.insert(0, "scripts/ci")
import wp_titles
plan = json.load(open(sys.argv[1]))
W0, W1, W2, W3 = sys.argv[2:6]
m = wp_titles.build_title_model(plan)
assert m.anchor_title(W0) == "T2 - Foundations - T1 - First project - WP0 - architecture contract - aaaaaaaa", m.anchor_title(W0)
assert m.anchor_title(W1) == "T2 - Foundations - T1 - First project - WP1 - delivery package one - bbbbbbbb", m.anchor_title(W1)
assert m.anchor_title(W2) == "T2 - Foundations - T1 - First project - WP2 - delivery package two - cccccccc", m.anchor_title(W2)
assert m.anchor_title(W3) == "T3 - Delivery - T2 - Second project - WP0 - second project contract - dddddddd", m.anchor_title(W3)
assert m.wp_index(W0) == 0 and m.wp_index(W1) == 1 and m.wp_index(W2) == 2 and m.wp_index(W3) == 0
assert m.project_name(W0) == "First project"
PY
  then ok "WPT.1 anchor title is T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <wp8> with the WP index ordered per project"
  else bad "WPT.1 anchor title assertion failed"; fi
fi

# --------------------------------------------------------------------------- WPT.2

if wants WPT.2; then
  if python3 -I - "$tmp/plan.json" "$tmp/issues.json" "$tmp/rework.json" <<'PY'
import json, subprocess, sys
plan, issues, report = sys.argv[1:4]
subprocess.run(
    ["python3", "-I", "scripts/ci/wp_title_rework.py", "--plan", plan,
     "--issues", issues, "--report", report, "--json"],
    check=True, capture_output=True, text=True,
)
data = json.load(open(report))
by = {row["number"]: row for row in data["issues"]}
assert by[10]["title_after"] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS0 - T1 — first task - bbbbbbbb", by[10]
assert by[20]["title_after"] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS1 - T1 — second task - bbbbbbbb", by[20]
assert by[30]["title_after"] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS2 - T1 — third task - bbbbbbbb", by[30]
assert by[40]["title_after"] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS3 - legacy prefixed task - bbbbbbbb", by[40]
assert by[50]["title_after"] == by[50]["title_before"] and by[50]["action"] == "unchanged", by[50]
assert 60 not in by, "closed issue must not be planned"
assert by[70]["kind"] == "anchor" and by[70]["title_after"] == "T2 - Foundations - T1 - First project - WP0 - architecture contract - aaaaaaaa", by[70]
assert [by[n]["is_index"] for n in (10, 20, 30, 40, 50)] == [0, 1, 2, 3, 4]
PY
  then ok "WPT.2 task title is ... - WP<n> - <WPName> - IS<n> - <IssueName> - <wp8>, IS index ordered by issue number"
  else bad "WPT.2 task title assertion failed"; fi
fi

# --------------------------------------------------------------------------- WPT.3

if wants WPT.3; then
  s=0
  out=$($M_ANCHOR --plan "$tmp/plan.json" --seed "$tmp/no-seed.json" --render-json 2>"$tmp/anchor.err")
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPT.3 anchor render failed (rc=$rc): $(head -c 300 "$tmp/anchor.err")"; s=1
  else
    printf '%s' "$out" > "$tmp/anchors.json"
    python3 -I - "$tmp/anchors.json" "$W0" <<'PY' || s=1
import json, sys
rows = json.load(open(sys.argv[1]))
w0 = next(r for r in rows if r["wp_uuid"] == sys.argv[2])
assert w0["title"] == "T2 - Foundations - T1 - First project - WP0 - architecture contract - aaaaaaaa", w0["title"]
PY
  fi

  # in-flight PR rework proposes the readable PR title
  cat > "$tmp/prs.json" <<JSON
[{"number": 30, "title": "#102 alpha contract", "head_ref": "wp/T1-aaaaaaaa-architecture-contract",
  "url": "https://example/30", "created_at": "2026-12-27T01:00:00Z", "updated_at": "2026-12-27T01:00:00Z",
  "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
  "labels": [], "closing_issues": [102], "has_rework_comment": false}]
JSON
  cat > "$tmp/pr-issues.json" <<'JSON'
[{"number": 102, "title": "T1 — work", "state": "OPEN", "labels": ["unit", "T1"]}]
JSON
  echo '[]' > "$tmp/branches.json"
  $M_IFPR --plan "$tmp/plan.json" --prs "$tmp/prs.json" --issues "$tmp/pr-issues.json" \
    --branches "$tmp/branches.json" --main-sha deadbeef --as-of 2026-12-27T02:00:00Z \
    --report "$tmp/ifpr.json" >/dev/null 2>"$tmp/ifpr.err"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPT.3 IFPR build failed (rc=$rc): $(head -c 300 "$tmp/ifpr.err")"; s=1
  else
    python3 -I - "$tmp/ifpr.json" <<'PY' || s=1
import json, sys
report = json.load(open(sys.argv[1]))
row = next(r for r in report["open_prs"] if r["number"] == 30)
assert row["disposition"] == "single_wp_pr", row["disposition"]
assert row["proposed"]["title"] == "T2 - Foundations - T1 - First project - WP0 - architecture contract - alpha contract - aaaaaaaa", row["proposed"]
PY
  fi

  # the real A3 plan carries readable canonical tranche names
  python3 -I - "$PLAN_REAL" <<'PY' || s=1
import json, re, sys
plan = json.load(open(sys.argv[1]))
tranches = plan.get("tranches") or []
assert len(tranches) == 14, len(tranches)
for row in tranches:
    name = str(row.get("name") or "").strip()
    assert name and not re.fullmatch(r"Tranche \d+", name), (row.get("number"), name)
PY
  [ "$s" = "0" ] && ok "WPT.3 anchor, PR builders and the A3 plan tranche names carry the readable convention" || true
fi

# --------------------------------------------------------------------------- WPT.4

if wants WPT.4; then
  s=0
  : > "$FAKE_GH_LOG"
  out=$(PATH="$tmp/bin:$PATH" $M_REWORK --plan "$tmp/plan.json" --issues "$tmp/rework-issues.json" \
    --report "$tmp/dry.json" --json 2>"$tmp/dry.err")
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPT.4 dry-run failed (rc=$rc): $(head -c 300 "$tmp/dry.err")"; s=1
  else
    [ -s "$FAKE_GH_LOG" ] && { bad "WPT.4 dry-run made a gh call"; s=1; }
    python3 -I - "$tmp/dry.json" <<'PY' || s=1
import json, sys
data = json.load(open(sys.argv[1]))
summary = data["summary"]
assert summary["anchors_total"] == 2 and summary["anchors_retitled"] == 2, summary
assert summary["tasks_total"] == 3 and summary["tasks_retitled"] == 2 and summary["tasks_skipped"] == 1, summary
assert summary["planned_retitles"] == 4, summary
by = {row["number"]: row for row in data["issues"]}
assert 904 not in by and 906 not in by, sorted(by)
assert by[905]["action"] == "skip" and by[905]["reason"] == "unknown_wp_label", by[905]
assert by[900]["title_after"] == "T2 - Foundations - T1 - First project - WP0 - architecture contract - aaaaaaaa", by[900]
assert by[901]["title_after"] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - bbbbbbbb", by[901]
assert by[902]["title_after"] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS0 - T1 — first task - bbbbbbbb", by[902]
assert by[903]["title_after"] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS1 - T1 — second task - bbbbbbbb", by[903]
PY
  fi

  # first apply: only `gh issue edit <n> --repo ... --title ...` calls
  : > "$FAKE_GH_LOG"
  PATH="$tmp/bin:$PATH" $M_REWORK --plan "$tmp/plan.json" --issues "$tmp/rework-issues.json" \
    --apply --report "$tmp/apply.json" >/dev/null 2>"$tmp/apply.err"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPT.4 apply failed (rc=$rc): $(head -c 300 "$tmp/apply.err")"; s=1
  else
    python3 -I - "$FAKE_GH_LOG" "$tmp/apply.json" <<'PY' || s=1
import json, sys
calls = [json.loads(line) for line in open(sys.argv[1]) if line.strip()]
report = json.load(open(sys.argv[2]))
assert len(calls) == 4, f"expected 4 gh calls, got {len(calls)}: {calls}"
titles = {}
for argv in calls:
    assert argv[:2] == ["issue", "edit"], argv
    assert "--title" in argv and "--repo" in argv, argv
    assert "--body" not in argv and "--body-file" not in argv, argv
    number = int(argv[2])
    titles[number] = argv[argv.index("--title") + 1]
assert set(titles) == {900, 901, 902, 903}, titles
assert titles[900] == "T2 - Foundations - T1 - First project - WP0 - architecture contract - aaaaaaaa"
assert titles[901] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - bbbbbbbb"
assert titles[902] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS0 - T1 — first task - bbbbbbbb"
assert titles[903] == "T2 - Foundations - T1 - First project - WP1 - delivery package one - IS1 - T1 — second task - bbbbbbbb"
assert report["apply"]["applied_count"] == 4 and report["apply"]["failed"] == []
assert report["apply"]["idempotence_rerun"]["planned_retitles"] == 0
PY
  fi

  # second apply on the updated state: zero gh writes
  python3 -I - "$tmp/rework-issues.json" "$tmp/apply.json" "$tmp/rework-after.json" <<'PY'
import json, sys
issues = json.load(open(sys.argv[1]))
report = json.load(open(sys.argv[2]))
by = {row["number"]: row for row in report["issues"]}
for issue in issues:
    row = by.get(issue["number"])
    if row and row.get("title_after") and row.get("action") == "retitle":
        issue["title"] = row["title_after"]
json.dump(issues, open(sys.argv[3], "w"), indent=1)
PY
  : > "$FAKE_GH_LOG"
  PATH="$tmp/bin:$PATH" $M_REWORK --plan "$tmp/plan.json" --issues "$tmp/rework-after.json" \
    --apply --report "$tmp/apply2.json" >/dev/null 2>"$tmp/apply2.err"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "WPT.4 second apply failed (rc=$rc): $(head -c 300 "$tmp/apply2.err")"; s=1
  else
    [ -s "$FAKE_GH_LOG" ] && { bad "WPT.4 second apply made a gh call"; s=1; }
    python3 -I - "$tmp/apply2.json" <<'PY' || s=1
import json, sys
report = json.load(open(sys.argv[1]))
assert report["summary"]["planned_retitles"] == 0, report["summary"]
assert report["apply"]["applied_count"] == 0 and report["apply"]["write_calls"] == 0
PY
  fi
  [ "$s" = "0" ] && ok "WPT.4 dry-run plans only retitles, apply writes only titles, a rerun writes nothing, closed/unlabelled untouched" || true
fi

# --------------------------------------------------------------------------- WPT.5

if wants WPT.5; then
  s=0
  if [ ! -f "$REPORT_REAL" ]; then
    bad "WPT.5 committed report $REPORT_REAL is missing"; s=1
  else
    if ! $M_REWORK --plan "$PLAN_REAL" --report-check "$REPORT_REAL" >/dev/null 2>"$tmp/check.err"; then
      bad "WPT.5 committed report check failed: $(head -c 300 "$tmp/check.err")"; s=1
    fi
    python3 -I - "$REPORT_REAL" "$tmp/tampered.json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1]))
for row in report["issues"]:
    if row.get("action") == "retitle":
        row["title_after"] = "tampered title"
        break
json.dump(report, open(sys.argv[2], "w"), indent=1)
PY
    if $M_REWORK --plan "$PLAN_REAL" --report-check "$tmp/tampered.json" >/dev/null 2>&1; then
      bad "WPT.5 tampered report was accepted"; s=1
    fi
  fi
  [ "$s" = "0" ] && ok "WPT.5 the committed live report records every retitled anchor and task issue and a tampered copy is refused" || true
fi

# --------------------------------------------------------------------------- WPT.6

if wants WPT.6; then
  s=0
  for h in wp_anchor_issues.sh issue_structure_rework.sh in_flight_pr_rework.sh in_flight_map.sh work_package_lineage.sh; do
    if ! out="$(bash "scripts/ci/tests/$h" 2>&1)"; then
      bad "WPT.6 $h exited non-zero: $(printf '%s' "$out" | tail -2 | tr '\n' ' ')"; s=1
      continue
    fi
    printf '%s\n' "$out" | grep -q '^ok: ' || { bad "WPT.6 $h printed no ok line"; s=1; }
  done
  if ! out="$(bash scripts/ci/early-gate.sh 2>&1)"; then
    bad "WPT.6 early-gate.sh exited non-zero: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"; s=1
  fi
  [ "$s" = "0" ] && ok "WPT.6 the affected harnesses and the offline early gate pass" || true
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
exit 0
