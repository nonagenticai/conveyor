#!/usr/bin/env bash
# Offline harness for the in-flight PR rework tool (ADR 0043, issue #3851).
#
# Pure and offline: temporary plan/PR/issue/branch fixtures and the tool
# `scripts/ci/in_flight_pr_rework.py`. A fake `gh` shim records every write call; no network.
#
# @verify=IFPR.1 open PRs resolve to their project, tranche and candidate A3 work package
# @verify=IFPR.2 duplicate work-package PRs and stale PRs are flagged without being closed
# @verify=IFPR.3 dangerous active-branch overlaps and migration collisions are reported
# @verify=IFPR.4 the committed report accounts for every open PR and reproduces offline
# @verify=IFPR.5 apply edits labels, retitles and comments once and never closes
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "in_flight_pr_rework.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-all}"
case "$only" in
  all|IFPR.1|IFPR.2|IFPR.3|IFPR.4|IFPR.5) ;;
  *) echo "in_flight_pr_rework.sh: unknown scenario $only (want IFPR.1..IFPR.5 or all)" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

M="python3 -I scripts/ci/in_flight_pr_rework.py"
REPORT="docs/evidence/lineage/in-flight-pr-rework-2026-12-27.json"
W1="11111111-1111-4111-8111-111111111111"
W2="22222222-2222-4222-8222-222222222222"
W3="33333333-3333-4333-8333-333333333333"
W4="44444444-4444-4444-8444-444444444444"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/in-flight-pr-rework.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# EVERY scenario runs with a fake `gh` first in PATH: no scenario may ever reach real GitHub.
fake_bin="$tmp/fake-bin"
mkdir -p "$fake_bin"
cat >"$fake_bin/gh" <<'SH'
#!/usr/bin/env python3
import json, os, sys
with open(os.environ["FAKE_GH_LOG"], "a", encoding="utf-8") as handle:
    handle.write(json.dumps(sys.argv[1:]) + "\n")
SH
chmod +x "$fake_bin/gh"
export PATH="$fake_bin:$PATH"
export FAKE_GH_LOG="$tmp/fake-gh.log"
: >"$FAKE_GH_LOG"
if [ "$(command -v gh 2>/dev/null || true)" != "$fake_bin/gh" ]; then
  echo "in_flight_pr_rework.sh: fake gh is not first in PATH (got '$(command -v gh 2>/dev/null || true)')" >&2
  exit 2
fi

fixture_plan() { # DIR
  python3 - "$1/plan.json" "$W1" "$W2" "$W3" "$W4" <<'PY'
import json, sys
path, w1, w2, w3, w4 = sys.argv[1:6]
plan = {
    "schema": "conveyor-remediation-plan/v1",
    "measured_at": "2026-12-26",
    "projects": [
        {"id": "proj-t0", "key": "T0", "name": "Tranche zero", "tranche": 0,
         "status": "active", "declared_outputs": []},
        {"id": "proj-t1", "key": "T1", "name": "First project", "tranche": 2,
         "status": "active", "declared_outputs": ["T1:alpha", "T1:beta", "T1:delta"]},
        {"id": "proj-t2", "key": "T2", "name": "Second project", "tranche": 3,
         "status": "active", "declared_outputs": ["T2:gamma"]},
    ],
    "wbs_nodes": [
        {"id": w1, "kind": "work_package", "project_id": "proj-t1", "project_key": "T1",
         "title": "T1 — alpha architecture contract", "outputs": ["T1:alpha"],
         "status": "open"},
        {"id": w2, "kind": "work_package", "project_id": "proj-t1", "project_key": "T1",
         "title": "T1 — beta delivery ledger", "outputs": ["T1:beta"], "status": "open"},
        {"id": w4, "kind": "work_package", "project_id": "proj-t1", "project_key": "T1",
         "title": "T1 — delta verification harness", "outputs": ["T1:delta"], "status": "open"},
        {"id": w3, "kind": "work_package", "project_id": "proj-t2", "project_key": "T2",
         "title": "T2 — gamma seam contract", "outputs": ["T2:gamma"], "status": "open"},
    ],
    "tranches": [
        {"number": 0, "name": "Genesis"},
        {"number": 2, "name": "Foundations"},
        {"number": 3, "name": "Delivery"},
    ],
    "wbs_dependencies": [],
}
json.dump(plan, open(path, "w"))
PY
}

fixture_issues() { # DIR
  python3 - "$1/issues.json" "$W1" <<'PY'
import json, sys
path, w1 = sys.argv[1], sys.argv[2]
issues = [
    {"number": 101, "title": "record: refresh ledger", "state": "OPEN", "labels": ["unit", "T0"]},
    {"number": 102, "title": "T1: alpha work", "state": "OPEN", "labels": ["unit", "T1", f"wp:{w1}"]},
    {"number": 103, "title": "T2: gamma work", "state": "OPEN", "labels": ["unit", "T2"]},
    {"number": 104, "title": "T1: another alpha", "state": "OPEN", "labels": ["unit", "T1"]},
    {"number": 105, "title": "needs human record", "state": "OPEN",
     "labels": ["unit", "T0", "status:needs-human"]},
    {"number": 106, "title": "old closed record", "state": "CLOSED", "labels": ["unit", "T0"]},
]
json.dump(issues, open(path, "w"))
PY
}

py_assert() { # file python-expression message
  if ! python3 - "$1" "$2" "$3" <<'PY'
import json, sys
path, expr, message = sys.argv[1], sys.argv[2], sys.argv[3]
data = json.load(open(path))
if not eval("(" + expr.strip() + ")", {"data": data, "d": data}):
    print(f"assertion failed: {message}", file=sys.stderr)
    sys.exit(1)
PY
  then
    bad "$3"
    return 1
  fi
}

# ── IFPR.1 — resolution of open PRs and the legacy boundary ──────────────────────────────────
run_ifpr1() {
  local d="$tmp/ifpr1" rep="$tmp/ifpr1.json"
  mkdir -p "$d"
  fixture_plan "$d"
  fixture_issues "$d"
  cat >"$d/prs.json" <<JSON
[
  {"number": 1, "title": "T1 — alpha work contract", "head_ref": "wp/T1-11111111-alpha-contract",
   "url": "https://example/1", "created_at": "2026-12-27T01:00:00Z", "updated_at": "2026-12-27T01:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": ["wp:$W1"], "closing_issues": [102], "has_rework_comment": false},
  {"number": 2, "title": "#101 record: refresh ledger", "head_ref": "issue/101-refresh-ledger",
   "url": "https://example/2", "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": [], "closing_issues": [101], "has_rework_comment": false},
  {"number": 3, "title": "multi project PR", "head_ref": "issue/200-multi",
   "url": "https://example/3", "created_at": "2026-12-26T11:00:00Z", "updated_at": "2026-12-26T11:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": [], "closing_issues": [103, 104], "has_rework_comment": false},
  {"number": 4, "title": "registry: refresh", "head_ref": "automation/issue-registry-20261226T224816Z",
   "url": "https://example/4", "created_at": "2026-12-26T12:00:00Z", "updated_at": "2026-12-26T12:00:00Z",
   "state": "OPEN", "mergeable": "UNKNOWN", "merge_state_status": "UNKNOWN", "is_draft": false,
   "labels": [], "closing_issues": [], "has_rework_comment": false}
]
JSON
  echo '[]' >"$d/branches.json"
  : >"$FAKE_GH_LOG"
  if ! $M --plan "$d/plan.json" --prs "$d/prs.json" --issues "$d/issues.json" \
      --branches "$d/branches.json" --main-sha deadbeef --as-of 2026-12-27T02:00:00Z \
      --report "$rep" >/dev/null; then
    bad "IFPR.1 tool exited non-zero"; return
  fi
  if [ -s "$FAKE_GH_LOG" ]; then bad "IFPR.1 dry-run made a gh call"; return; fi
  py_assert "$rep" '
    len(data["open_prs"]) == 4
    and data["open_prs"][0]["project"] == "T1"
    and data["open_prs"][0]["tranche"] == 2
    and data["open_prs"][0]["work_package"] == "11111111-1111-4111-8111-111111111111"
    and data["open_prs"][0]["work_package_status"] == "matched"
    and data["open_prs"][0]["timing"] == "enforced"
    and data["open_prs"][0]["branch"]["kind"] == "wp"
    and data["open_prs"][0]["disposition"] == "single_wp_pr"
  ' "IFPR.1 post-boundary PR resolves T1/tranche 2/work package with branch kind wp" || return
  py_assert "$rep" '
    data["open_prs"][1]["project"] == "T0"
    and data["open_prs"][1]["tranche"] == 0
    and data["open_prs"][1]["timing"] == "legacy_grandfathered"
    and data["open_prs"][1]["work_package"] is None
    and data["open_prs"][1]["work_package_status"] == "unmatched"
    and data["open_prs"][1]["branch"]["kind"] == "legacy_issue"
    and data["open_prs"][1]["branch_convention_gap"].startswith("legacy_issue_branch:")
    and data["open_prs"][1]["disposition"] == "legacy_in_flight"
  ' "IFPR.1 legacy PR is grandfathered with a branch convention gap and no work package" || return
  py_assert "$rep" '
    data["open_prs"][2]["project_status"] == "ambiguous"
    and data["open_prs"][2]["project_candidates"] == ["T1", "T2"]
    and data["open_prs"][2]["work_package"] is None
  ' "IFPR.1 multi-project PR is ambiguous with candidate keys" || return
  py_assert "$rep" '
    data["open_prs"][3]["disposition"] == "automation_exempt"
    and data["open_prs"][3]["project_status"] == "unmatched"
  ' "IFPR.1 automation registry PR is exempt" || return
  ok "IFPR.1"
}

# ── IFPR.2 — duplicates and stale/conflicting flags, never closed ────────────────────────────
run_ifpr2() {
  local d="$tmp/ifpr2" rep="$tmp/ifpr2.json"
  mkdir -p "$d"
  fixture_plan "$d"
  fixture_issues "$d"
  cat >"$d/prs.json" <<JSON
[
  {"number": 10, "title": "alpha duplicate one", "head_ref": "issue/102-alpha-one",
   "url": "https://example/10", "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": ["wp:$W1"], "closing_issues": [102], "has_rework_comment": false},
  {"number": 11, "title": "alpha duplicate two", "head_ref": "wp/T1-11111111-alpha-two",
   "url": "https://example/11", "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": [], "closing_issues": [104], "has_rework_comment": false},
  {"number": 12, "title": "conflicting PR", "head_ref": "issue/105-needs-human",
   "url": "https://example/12", "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z",
   "state": "OPEN", "mergeable": "CONFLICTING", "merge_state_status": "DIRTY", "is_draft": false,
   "labels": [], "closing_issues": [105], "has_rework_comment": false}
]
JSON
  echo '[]' >"$d/branches.json"
  if ! $M --plan "$d/plan.json" --prs "$d/prs.json" --issues "$d/issues.json" \
      --branches "$d/branches.json" --main-sha deadbeef --as-of 2026-12-27T02:00:00Z \
      --report "$rep" >/dev/null; then
    bad "IFPR.2 tool exited non-zero"; return
  fi
  py_assert "$rep" '
    data["open_prs"][0]["work_package"] == "11111111-1111-4111-8111-111111111111"
    and data["open_prs"][0]["disposition"] == "duplicate_work_package_pr"
    and data["open_prs"][0]["duplicate_of"] == [11]
    and data["open_prs"][1]["disposition"] == "duplicate_work_package_pr"
    and data["open_prs"][1]["duplicate_of"] == [10]
    and data["open_prs"][1]["work_package"] == "11111111-1111-4111-8111-111111111111"
  ' "IFPR.2 two open PRs naming one A3 work package are flagged duplicates of each other" || return
  py_assert "$rep" '
    "merge_conflict" in data["open_prs"][2]["stale_flags"]
    and "closing_issue_needs_human" in data["open_prs"][2]["stale_flags"]
    and data["open_prs"][2]["owner_confirmation_required"]
    and data["open_prs"][2]["disposition"] == "legacy_in_flight"
  ' "IFPR.2 conflicting PR records merge_conflict and needs-human and needs owner confirmation" || return
  py_assert "$rep" '
    all(set(row["proposed"]) == {"add_labels", "title", "comment"} for row in data["open_prs"])
    and data["summary"]["duplicates"] == [10, 11]
    and data["summary"]["single_wp_prs"] == []
  ' "IFPR.2 no close or merge edit is proposed for a duplicate or stale PR" || return
  ok "IFPR.2"
}

# ── IFPR.3 — dangerous active-branch overlaps and migration collisions ───────────────────────
run_ifpr3() {
  local d="$tmp/ifpr3" rep="$tmp/ifpr3.json"
  mkdir -p "$d"
  fixture_plan "$d"
  fixture_issues "$d"
  cat >"$d/prs.json" <<JSON
[
  {"number": 20, "title": "#102 alpha work", "head_ref": "issue/102-alpha-work",
   "url": "https://example/20", "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": [], "closing_issues": [102], "has_rework_comment": false}
]
JSON
  cat >"$d/branches.json" <<'JSON'
[
  {"name": "issue/a", "sha": "aaa", "last_commit": "2026-12-26T12:00:00Z", "open_pr": null,
   "files": ["crates/x.rs", "crates/y.rs", "migrations/0332_alpha.sql"], "migration_files": ["migrations/0332_alpha.sql"], "ancestors": []},
  {"name": "issue/b", "sha": "bbb", "last_commit": "2026-12-26T12:00:00Z", "open_pr": null,
   "files": ["crates/x.rs", "crates/y.rs", "migrations/0332_beta.sql"], "migration_files": ["migrations/0332_beta.sql"], "ancestors": []},
  {"name": "issue/c", "sha": "ccc", "last_commit": "2026-12-26T12:00:00Z", "open_pr": null,
   "files": ["scripts/ci/early-gate.sh"], "migration_files": [], "ancestors": []},
  {"name": "issue/d", "sha": "ddd", "last_commit": "2026-12-26T12:00:00Z", "open_pr": null,
   "files": ["crates/z.rs", "scripts/ci/early-gate.sh"], "migration_files": [], "ancestors": []},
  {"name": "issue/old", "sha": "eee", "last_commit": "2026-12-26T12:00:00Z", "open_pr": null,
   "files": ["a.txt", "b.txt"], "migration_files": [], "ancestors": []},
  {"name": "issue/new", "sha": "fff", "last_commit": "2026-12-26T12:00:00Z", "open_pr": null,
   "files": ["a.txt", "b.txt"], "migration_files": [], "ancestors": ["issue/old"]},
  {"name": "issue/102-alpha-work", "sha": "ggg", "last_commit": "2026-12-26T12:00:00Z", "open_pr": 20,
   "files": ["crates/x.rs", "crates/y.rs"], "migration_files": [], "ancestors": []}
]
JSON
  if ! $M --plan "$d/plan.json" --prs "$d/prs.json" --issues "$d/issues.json" \
      --branches "$d/branches.json" --main-sha deadbeef --as-of 2026-12-27T02:00:00Z \
      --report "$rep" >/dev/null; then
    bad "IFPR.3 tool exited non-zero"; return
  fi
  py_assert "$rep" '
    any(o["kind"] == "file_overlap+migration_collision"
        and o["a_branch"] == "issue/a" and o["b_branch"] == "issue/b"
        and o["shared_count"] >= 2
        and any(c["version"] == "0332" and not c["same_file"] for c in o["migration_collisions"])
        for o in data["overlaps"])
  ' "IFPR.3 shared files and a 0332 migration collision are reported" || return
  py_assert "$rep" '
    any(o["kind"] == "file_overlap" and o["a_branch"] == "issue/c" and o["b_branch"] == "issue/d"
        and o["key_files"] == ["scripts/ci/early-gate.sh"] for o in data["overlaps"])
  ' "IFPR.3 a shared key gate file is reported as file_overlap" || return
  py_assert "$rep" '
    any(o["kind"] == "superseded_by_ancestor" and o["a_branch"] == "issue/old"
        and o["b_branch"] == "issue/new" for o in data["overlaps"])
  ' "IFPR.3 a contained branch is reported as superseded_by_ancestor" || return
  py_assert "$rep" '
    data["summary"]["branch_convention_gaps"].get("20", "").startswith("legacy_issue_branch:")
    and data["summary"]["overlaps"]["migration_collisions"]
  ' "IFPR.3 the report records a branch convention gap for an open legacy-branch PR" || return
  ok "IFPR.3"
}

# ── IFPR.4 — the committed report accounts for every open PR and reproduces offline ──────────
run_ifpr4() {
  if [ ! -f "$REPORT" ]; then
    bad "IFPR.4 committed report $REPORT is missing"; return
  fi
  if ! $M --plan docs/plans/architecture/a3-remediation-plan.json --report-check "$REPORT" >/dev/null; then
    bad "IFPR.4 committed report failed its own report-check"; return
  fi
  python3 - "$REPORT" <<'PY' || { bad "IFPR.4 committed report row accounting is incomplete"; return; }
import json, sys
d = json.load(open(sys.argv[1]))
rows = d.get("open_prs") or []
assert d["schema"] == "in-flight-pr-rework/v1"
assert rows, "committed report has no open PR rows"
for row in rows:
    for key in ("number", "disposition", "project_status", "project", "tranche",
                "work_package_status", "work_package", "duplicate_of", "stale_flags",
                "branch_convention_gap", "proposed", "applied"):
        assert key in row, f"row {row.get('number')} lacks {key}"
    assert row["disposition"] in {
        "single_wp_pr", "duplicate_work_package_pr", "duplicate_closing_issue",
        "legacy_in_flight", "automation_exempt"}
    assert set(row["proposed"]) == {"add_labels", "title", "comment"}
s = d["summary"]
assert s["open_prs"] == len(rows)
for disp in ("single_wp_pr", "duplicate_work_package_pr", "duplicate_closing_issue",
             "legacy_in_flight", "automation_exempt"):
    assert s["dispositions"][disp] == [r["number"] for r in rows if r["disposition"] == disp]
assert d["plan"]["projects"] == 87
assert d["plan"]["work_packages"] == 323
assert d["inputs"]["snapshot"]["open_prs"], "snapshot must embed the enumerated open PRs"
PY
  # Tampered dispositions and tampered counts must be refused.
  python3 - "$REPORT" "$tmp/tampered_disposition.json" "$tmp/tampered_count.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
d1 = json.loads(json.dumps(d))
d1["open_prs"][0]["disposition"] = "single_wp_pr" if d1["open_prs"][0]["disposition"] != "single_wp_pr" else "legacy_in_flight"
json.dump(d1, open(sys.argv[2], "w"))
d2 = json.loads(json.dumps(d))
d2["summary"]["open_prs"] = d2["summary"]["open_prs"] + 1
json.dump(d2, open(sys.argv[3], "w"))
PY
  if $M --plan docs/plans/architecture/a3-remediation-plan.json --report-check "$tmp/tampered_disposition.json" >/dev/null 2>&1; then
    bad "IFPR.4 report-check accepted a tampered disposition"; return
  fi
  if $M --plan docs/plans/architecture/a3-remediation-plan.json --report-check "$tmp/tampered_count.json" >/dev/null 2>&1; then
    bad "IFPR.4 report-check accepted a tampered summary count"; return
  fi
  ok "IFPR.4"
}

# ── IFPR.5 — safe, idempotent edits: labels, titles, one comment, never close/merge ──────────
run_ifpr5() {
  local d="$tmp/ifpr5" rep="$tmp/ifpr5.json"
  mkdir -p "$d"
  fixture_plan "$d"
  fixture_issues "$d"
  cat >"$d/prs.json" <<JSON
[
  {"number": 30, "title": "#102 alpha contract", "head_ref": "wp/T1-11111111-alpha-contract",
   "url": "https://example/30", "created_at": "2026-12-27T01:00:00Z", "updated_at": "2026-12-27T01:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": [], "closing_issues": [102], "has_rework_comment": false},
  {"number": 31, "title": "#101 refresh ledger", "head_ref": "issue/101-refresh-ledger",
   "url": "https://example/31", "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": [], "closing_issues": [101], "has_rework_comment": false},
  {"number": 32, "title": "multi work", "head_ref": "issue/200-multi",
   "url": "https://example/32", "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z",
   "state": "OPEN", "mergeable": "MERGEABLE", "merge_state_status": "BLOCKED", "is_draft": false,
   "labels": [], "closing_issues": [103, 104], "has_rework_comment": false},
  {"number": 33, "title": "registry: refresh", "head_ref": "automation/issue-registry-20261226T224816Z",
   "url": "https://example/33", "created_at": "2026-12-26T10:00:00Z", "updated_at": "2026-12-26T10:00:00Z",
   "state": "OPEN", "mergeable": "UNKNOWN", "merge_state_status": "UNKNOWN", "is_draft": false,
   "labels": [], "closing_issues": [], "has_rework_comment": false}
]
JSON
  echo '[]' >"$d/branches.json"
  # Dry run first: a report without --apply makes zero gh calls.
  : >"$FAKE_GH_LOG"
  if ! $M --plan "$d/plan.json" --prs "$d/prs.json" --issues "$d/issues.json" \
      --branches "$d/branches.json" --main-sha deadbeef --as-of 2026-12-27T02:00:00Z >/dev/null; then
    bad "IFPR.5 dry-run exited non-zero"; return
  fi
  if [ -s "$FAKE_GH_LOG" ]; then bad "IFPR.5 dry-run made a gh call"; return; fi
  # First apply.
  : >"$FAKE_GH_LOG"
  if ! $M --plan "$d/plan.json" --prs "$d/prs.json" --issues "$d/issues.json" \
      --branches "$d/branches.json" --main-sha deadbeef --as-of 2026-12-27T02:00:00Z \
      --apply --report "$rep" >/dev/null; then
    bad "IFPR.5 first --apply exited non-zero"; return
  fi
  python3 - "$FAKE_GH_LOG" "$rep" "$W1" <<'PY' || { bad "IFPR.5 first --apply calls differ from the specification"; return; }
import json, sys
calls = [json.loads(l) for l in open(sys.argv[1]).read().splitlines() if l.strip()]
w1 = sys.argv[3]
edits = [c for c in calls if c[:3] == ["pr", "edit", c[2] if len(c) > 2 else ""]]
comments = [c for c in calls if len(c) > 1 and c[:2] == ["pr", "comment"]]
edits = [c for c in calls if len(c) > 2 and c[:2] == ["pr", "edit"]]
assert len(calls) == 6, f"expected 6 calls, got {len(calls)}: {calls}"
assert len(edits) == 2, f"expected 2 edit calls, got {edits}"
assert len(comments) == 4, f"expected 4 comment calls, got {comments}"
edit30 = next(c for c in edits if c[2] == "30")
assert "--title" in edit30 and "T2 - Foundations - T1 - First project - WP0 - alpha architecture contract - alpha contract - 11111111" in edit30, edit30
assert f"T1,wp:{w1}" in edit30, edit30
edit31 = next(c for c in edits if c[2] == "31")
assert "--title" not in edit31, edit31
assert "T0" in edit31, edit31
# Only `gh pr edit` (title/labels) and `gh pr comment` are issued; no close, merge, body edit
# or branch mutation call can appear.
for c in calls:
    assert c[:2] in (["pr", "edit"], ["pr", "comment"]), f"unexpected call {c}"
for c in edits:
    assert "--body" not in c and "--body-file" not in c, c
    for arg in c[3:]:
        assert arg in ("--repo", "--title", "--add-label") or arg not in (
            "--body", "--body-file", "--remove-label", "--base", "--state",
        ), f"unexpected edit arg {arg} in {c}"
for c in comments:
    assert any("<!-- wp-lineage-rework 2026-12-27 -->" in arg for arg in c), c
PY
  # Build the post-apply state (labels/title/comment flag) and re-run: zero gh writes (idempotent).
  python3 - "$d/prs.json" "$tmp/ifpr5-after.json" "$W1" <<'PY'
import json, sys
prs = json.load(open(sys.argv[1]))
w1 = sys.argv[3]
for pr in prs:
    if pr["number"] == 30:
        pr["title"] = "T2 - Foundations - T1 - First project - WP0 - alpha architecture contract - alpha contract - 11111111"
        pr["labels"] = ["T1", f"wp:{w1}"]
        pr["has_rework_comment"] = True
    elif pr["number"] == 31:
        pr["labels"] = ["T0"]
        pr["has_rework_comment"] = True
    else:
        pr["has_rework_comment"] = True
json.dump(prs, open(sys.argv[2], "w"))
PY
  : >"$FAKE_GH_LOG"
  if ! $M --plan "$d/plan.json" --prs "$tmp/ifpr5-after.json" --issues "$d/issues.json" \
      --branches "$d/branches.json" --main-sha deadbeef --as-of 2026-12-27T02:00:00Z \
      --apply >/dev/null; then
    bad "IFPR.5 second --apply exited non-zero"; return
  fi
  if [ -s "$FAKE_GH_LOG" ]; then
    bad "IFPR.5 second --apply made a gh call: $(head -1 "$FAKE_GH_LOG")"; return
  fi
  # The applied report checks against its own snapshot.
  if ! $M --plan "$d/plan.json" --report-check "$rep" >/dev/null; then
    bad "IFPR.5 applied report failed report-check"; return
  fi
  ok "IFPR.5"
}

wants IFPR.1 && run_ifpr1
wants IFPR.2 && run_ifpr2
wants IFPR.3 && run_ifpr3
wants IFPR.4 && run_ifpr4
wants IFPR.5 && run_ifpr5

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "in_flight_pr_rework.sh: ok"
exit 0
