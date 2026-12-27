#!/usr/bin/env bash
# Red-before / green-after harness for the work-package PR lineage model (ADR 0043, issue #3800).
#
# Pure and offline: temporary record/PR/issue/acceptance fixtures and the pure resolver
# `scripts/ci/work_package_lineage.py`. No network, git writes, clock or live record.
#
# @verify=WPPR.1 the decision record, design and measured evidence exist and agree
# @verify=WPPR.2 a work-package PR carries the four BDD artefacts and binds to its work package
# @verify=WPPR.3 only one PR delivers a work package and tasks never own a PR
# @verify=WPPR.4 sequencing applies to the work-package PR
# @verify=WPPR.5 the branch convention identifies the work package
# @verify=WPPR.6 accepting a work package requires its merged PR and scenarios at the merge SHA
# @verify=WPPR.7 one conveyor project projects to one GitHub Project board
# @verify=WPPR.8 in-flight legacy work is grandfathered and new work must carry the identity
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "work_package_lineage.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|WPPR.1|WPPR.2|WPPR.3|WPPR.4|WPPR.5|WPPR.6|WPPR.7|WPPR.8) ;;
  *) echo "work_package_lineage.sh: unknown scenario $only (want WPPR.1..WPPR.8)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }

M="python3 scripts/ci/work_package_lineage.py"
WPS_OK="11111111-1111-4111-8111-111111111111"
WPS_OTHER="77777777-7777-4777-8777-777777777777"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

RC=0
run_cli() { # outfile args...
  local outfile="$1"; shift
  local out
  out=$($M "$@" 2>"$outfile.err")
  RC=$?
  printf '%s\n' "$out" >"$outfile"
}

expect_ready() { # outfile label
  local f="$1" label="$2"
  if [ "$RC" -eq 0 ] && grep -Fq '"ready": true' "$f" && grep -Fq '"gaps": []' "$f"; then
    return 0
  fi
  bad "$label: expected ready (rc=$RC): $(head -c 600 "$f")"
  return 1
}

expect_refused() { # outfile code label
  local f="$1" code="$2" label="$3"
  if [ "$RC" -eq 1 ] && grep -Fq "\"code\": \"$code\"" "$f"; then
    return 0
  fi
  bad "$label: expected refusal $code (rc=$RC): $(head -c 600 "$f")"
  return 1
}

expect_field() { # outfile python-expression label
  local f="$1" expr="$2" label="$3"
  if python3 - "$f" "$expr" <<'PY'
import json
import sys

payload = json.load(open(sys.argv[1], encoding="utf-8"))
ok = bool(eval(sys.argv[2], {"p": payload}))  # noqa: S307 — harness assertion over local JSON
raise SystemExit(0 if ok else 1)
PY
  then
    return 0
  fi
  bad "$label: assertion failed: $expr ($(head -c 600 "$f"))"
  return 1
}

# ---------------------------------------------------------------- fixtures
python3 - "$tmp" <<'PY'
import json
import os
import sys

out = sys.argv[1]

WPS = {
    "ok": "11111111-1111-4111-8111-111111111111",
    "pre": "22222222-2222-4222-8222-222222222222",
    "needs_pre": "33333333-3333-4333-8333-333333333333",
    "blocked_pre": "44444444-4444-4444-8444-444444444444",
    "needs_open": "55555555-5555-4555-8555-555555555555",
    "unlisted": "66666666-6666-4666-8666-666666666666",
    "other": "77777777-7777-4777-8777-777777777777",
    "needs_missing": "88888888-8888-4888-8888-888888888888",
}

anchors = {
    "ok": 5001, "pre": 5011, "needs_pre": 5012, "blocked_pre": 5013,
    "needs_open": 5014, "needs_missing": 5015, "unlisted": 5016, "other": 5017,
}


def write(name, payload):
    with open(os.path.join(out, name), "w", encoding="utf-8") as handle:
        json.dump(payload, handle, indent=2)


tranches = [
    {"id": "t0", "number": 0, "state": "closed", "authorised_at": None},
    {"id": "t1", "number": 1, "state": "closed", "authorised_at": "2026-12-01T00:00:00+00:00"},
    {
        "id": "t2",
        "number": 2,
        "state": "authorised",
        "authorised_at": "2026-12-21T00:00:00+00:00",
        "authorisation_review_id": "rev2",
    },
    {"id": "t3", "number": 3, "state": "planned"},
]
projects = [
    {"id": "p1", "key": "T1", "name": "Lineage project", "status": "active", "meta": {"tranche": 2}},
    {"id": "p0", "key": "T0", "name": "Foundation project", "status": "active", "meta": {"tranche": 0}},
]


def node(key, project_id, status, title, meta=None):
    row = {
        "id": WPS[key],
        "project_id": project_id,
        "kind": "work_package",
        "title": title,
        "status": status,
    }
    if meta:
        row["meta"] = meta
    return row


wbs_nodes = [
    node("ok", "p1", "open", "Deliver the lineage resolver"),
    node("pre", "p1", "accepted", "Accepted prerequisite"),
    node("needs_pre", "p1", "open", "Needs an accepted prerequisite",
         {"needs": [WPS["pre"]]}),
    node("blocked_pre", "p1", "open", "Open prerequisite"),
    node("needs_open", "p1", "open", "Needs an open prerequisite",
         {"depends_on": [{"to": WPS["blocked_pre"], "kind": "needs"}]}),
    node("needs_missing", "p1", "open", "Needs an absent prerequisite",
         {"needs": ["99999999-9999-4999-8999-999999999999"]}),
    node("unlisted", "p1", "open", "Not in the accepted baseline"),
    node("other", "p0", "open", "Other project work package"),
]
baselines = [
    {
        "id": "b1",
        "project_id": "p1",
        "kind": "scope",
        "approved_by": "approver-x",
        "taken_by": "taker-y",
        "taken_at": "2026-12-21T00:00:00+00:00",
        "snapshot": {
            "frozen": True,
            "wbs": [
                {"id": WPS[key]}
                for key in ("ok", "pre", "needs_pre", "blocked_pre", "needs_open", "needs_missing")
            ],
        },
    },
    {
        "id": "b0",
        "project_id": "p0",
        "kind": "scope",
        "approved_by": "approver-x",
        "taken_by": "taker-y",
        "taken_at": "2026-12-21T00:00:00+00:00",
        "snapshot": {"frozen": True, "wbs": [{"id": WPS["other"]}]},
    },
]
record = {
    "tranches": tranches,
    "projects": projects,
    "wbs_nodes": wbs_nodes,
    "project_baselines": baselines,
    "wbs_dependencies": [],
}
write("record.json", record)
write("record_no_active.json", dict(record, tranches=[dict(t, state="closed") for t in tranches]))
write(
    "record_multi_active.json",
    dict(record, tranches=tranches + [{"id": "t3", "number": 3, "state": "authorised"}]),
)
write(
    "record_accepted.json",
    dict(
        record,
        wbs_nodes=[
            dict(node, status="accepted") if node["id"] == WPS["ok"] else node
            for node in wbs_nodes
        ],
    ),
)

issues = [
    {"number": 5001, "title": "Deliver the lineage resolver", "state": "OPEN",
     "labels": ["work-package", "wp:" + WPS["ok"], "T1"], "body": ""},
    {"number": 5002, "title": "Oracle scenario and fixtures", "state": "OPEN",
     "labels": ["task", "wp:" + WPS["ok"], "T1"], "body": ""},
]
for key, number in anchors.items():
    if key == "ok":
        continue
    issues.append(
        {
            "number": number,
            "title": f"Anchor for {key}",
            "state": "OPEN",
            "labels": ["work-package", "wp:" + WPS[key], "T0" if key == "other" else "T1"],
            "body": "",
        }
    )
issues.append(
    {
        "number": 5018,
        "title": "Other project task",
        "state": "OPEN",
        "labels": ["task", "wp:" + WPS["other"], "T0"],
        "body": "",
    }
)
issues.append({"number": 6001, "title": "Unlinked T0 issue", "state": "OPEN", "labels": ["T0"], "body": ""})
write("issues.json", issues)


def good_body(wp_key, project="T1", tranche=2, closes=("#5001",), *, include_wp=True,
              story=True, gherkin=True, invest=True, dod=True, dod_unfilled=False):
    lines = [f"Closes {number}" for number in closes]
    lines.append("")
    lines.append("## Programme")
    lines.append("")
    lines.append("| Field | Value |")
    lines.append("|---|---|")
    lines.append(f"| Project | {project} |")
    lines.append(f"| Tranche | {tranche} |")
    if include_wp:
        lines.append(f"| Work package | `wp:{WPS[wp_key]}` |")
    lines.append("| Benefits | enabling — no direct benefit |")
    lines.append("| ADM phase/plateau | none (no architecture change) |")
    lines.append("")
    if story:
        lines.append("## User story")
        lines.append(
            "As a reviewer, I want the work-package lineage rules, so that work stays observable."
        )
        lines.append("")
    else:
        lines.append("## User story")
        lines.append("TBD")
        lines.append("")
    if gherkin:
        lines.append("## Acceptance criteria")
        lines.append("")
        lines.append("```gherkin")
        lines.append("@verify=LINEAGE.1")
        lines.append("Scenario: the work-package PR carries one passing scenario")
        lines.append("  Given a work package in the programme record")
        lines.append("  When the lineage contract runs")
        lines.append("  Then the verdict is ready")
        lines.append("```")
        lines.append("")
        lines.append("Verify: `bash scripts/ci/tests/work_package_lineage.sh LINEAGE.1`")
        lines.append("")
    else:
        lines.append("## Acceptance criteria")
        lines.append("")
        lines.append("No scenario yet.")
        lines.append("")
    if invest:
        lines.append("## Definition of ready")
        lines.append("")
        lines.append("| Criterion | Evidence |")
        lines.append("|---|---|")
        lines.append("| Independent | no blocked-by; one fixture work package |")
        lines.append("| Negotiable | the outcome is fixed; the approach is settled at delivery |")
        lines.append("| Valuable | removes the lineage gap |")
        lines.append("| Estimable | baseline main@f25214670a and one file |")
        lines.append("| Small | one work package, one PR |")
        lines.append("| Testable | LINEAGE.1 runs the harness |")
        lines.append("")
    if dod:
        lines.append("## Definition of done")
        lines.append("")
        lines.append("| Scenario | Command / test | Result | SHA | Verify |")
        lines.append("|---|---|---|---|---|")
        if dod_unfilled:
            lines.append(
                "| `@verify=LINEAGE.1` | to fill | to fill | to fill | "
                "`bash scripts/ci/tests/work_package_lineage.sh LINEAGE.1` |"
            )
        else:
            lines.append(
                "| `@verify=LINEAGE.1` | `bash scripts/ci/tests/work_package_lineage.sh LINEAGE.1` "
                "| pass | `abc1234` | `bash scripts/ci/tests/work_package_lineage.sh LINEAGE.1` |"
            )
        lines.append("")
    return "\n".join(lines) + "\n"


def pr(number, head_ref, wp_key, *,
       body=None, labels=None, created_at="2026-12-27T09:00:00Z",
       state="OPEN", merged_at=None, merge_commit_sha=None,
       milestone=None, head_sha="abc1234", include_wp=True,
       project="T1", tranche=2, closes=("#5001",), story=True, gherkin=True,
       invest=True, dod=True, dod_unfilled=False):
    if labels is None:
        labels = [f"wp:{WPS[wp_key]}", project] if wp_key else [project]
    if body is None:
        body = good_body(
            wp_key, project=project, tranche=tranche, closes=closes,
            include_wp=include_wp, story=story, gherkin=gherkin, invest=invest,
            dod=dod, dod_unfilled=dod_unfilled,
        )
    row = {
        "number": number,
        "head_ref": head_ref,
        "head_sha": head_sha,
        "state": state,
        "body": body,
        "labels": labels,
        "created_at": created_at,
    }
    if merged_at:
        row["merged_at"] = merged_at
    if merge_commit_sha:
        row["merge_commit_sha"] = merge_commit_sha
    if milestone:
        row["milestone"] = milestone
    return row


pr_good = pr(
    4001, f"wp/T1-{WPS['ok'][:8]}-lineage-resolver", "ok",
    closes=("#5001", "#5002"), milestone="T2",
)
pr_merged = pr(
    4001, f"wp/T1-{WPS['ok'][:8]}-lineage-resolver", "ok",
    closes=("#5001", "#5002"), milestone="T2",
    state="MERGED", merged_at="2026-12-27T10:00:00Z", merge_commit_sha="abc1234",
)
pr_other = pr(
    4000, f"wp/T0-{WPS['other'][:8]}-other-project", "other",
    project="T0", tranche=0, closes=("#5017", "#5018"), milestone="T0",
)
pr_unlisted = pr(
    4002, f"wp/T1-{WPS['unlisted'][:8]}-unlisted", "unlisted",
    closes=("#5016",), milestone="T2",
)
pr_needs_pre = pr(
    4003, f"wp/T1-{WPS['needs_pre'][:8]}-needs-pre", "needs_pre",
    closes=("#5012",), milestone="T2",
)
pr_needs_open = pr(
    4004, f"wp/T1-{WPS['needs_open'][:8]}-needs-open", "needs_open",
    closes=("#5014",), milestone="T2",
)
pr_needs_missing = pr(
    4005, f"wp/T1-{WPS['needs_missing'][:8]}-needs-missing", "needs_missing",
    closes=("#5015",), milestone="T2",
)
pr_duplicate = pr(
    4009, f"wp/T1-{WPS['ok'][:8]}-second-attempt", "ok",
    closes=("#5001", "#5002"), milestone="T2",
)
pr_closed_sibling = dict(pr_duplicate, number=4018, state="CLOSED")
pr_branch_sibling = dict(
    pr_duplicate, number=4019,
    head_ref=f"wp/T1-{WPS['ok'][:8]}-branch-only-sibling",
    labels=["T1"], body=good_body("ok", include_wp=False),
)
pr_reordered_sibling = dict(
    pr_duplicate, number=4020,
    labels=[f"wp:{WPS['other']}", f"wp:{WPS['ok']}", "T1"],
    body=good_body("ok", include_wp=False),
)
pr_task = pr(
    4010, "issue/5002-task-slice", "ok",
    closes=("#5001", "#5002"), milestone="T2",
)
pr_task["labels"] = [f"wp:{WPS['ok']}", "T1"]
pr_bad8 = pr(4011, "wp/T1-99999999-lineage-resolver", "ok", closes=("#5001", "#5002"))
pr_badproject = pr(4012, f"wp/T0-{WPS['ok'][:8]}-lineage-resolver", "ok",
                   closes=("#5001", "#5002"))
pr_legacy_anchor = pr(
    4013, "issue/5001-legacy-anchor", "ok", include_wp=False,
    labels=["T1"], closes=("#5001", "#5002"), milestone="T2",
)
pr_legacy_unknown = pr(
    4014, "issue/9999-no-such-issue", None, include_wp=False, labels=["T1"],
    closes=("#9999",),
)
pr_feature = pr(4015, "feature/no-shape", "ok", closes=("#5001", "#5002"))
pr_no_wp = pr(
    4016, f"wp/T1-{WPS['ok'][:8]}-no-wp", "ok", include_wp=False,
    labels=["T1"], closes=("#5001", "#5002"), milestone="T2",
)
pr_new_legacy_unknown = pr(
    4017, "issue/9999-orphan", None, include_wp=False, labels=["T1"],
    closes=("#9999",),
)
pr_no_story = pr(4020, f"wp/T1-{WPS['ok'][:8]}-no-story", "ok", story=False,
                 closes=("#5001", "#5002"))
pr_no_gherkin = pr(4021, f"wp/T1-{WPS['ok'][:8]}-no-gherkin", "ok", gherkin=False,
                   closes=("#5001", "#5002"))
pr_no_invest = pr(4022, f"wp/T1-{WPS['ok'][:8]}-no-invest", "ok", invest=False,
                  closes=("#5001", "#5002"))
pr_unfilled = pr(4023, f"wp/T1-{WPS['ok'][:8]}-unfilled", "ok", dod_unfilled=True,
                 closes=("#5001", "#5002"))
pr_no_anchor_close = pr(4024, f"wp/T1-{WPS['ok'][:8]}-no-anchor", "ok",
                        closes=("#5002",))
pr_no_task_close = pr(4025, f"wp/T1-{WPS['ok'][:8]}-no-task", "ok",
                      closes=("#5001",))
pr_legacy_old = {
    "number": 2168,
    "head_ref": "issue/2167-project-acceptance-reaudit",
    "state": "OPEN",
    "body": "Closes #2167\n\n## What\nLegacy in-flight delivery, no work-package identity.\n",
    "labels": ["unit"],
    "created_at": "2026-12-20T10:00:00Z",
}
pr_wrong_wp = pr(
    4030, f"wp/T0-{WPS['other'][:8]}-other-project", "other",
    project="T0", tranche=0, closes=("#5017",), milestone="T0",
    state="MERGED", merged_at="2026-12-27T10:00:00Z", merge_commit_sha="abc1234",
)
pr_good_no_sha = dict(pr_good)
pr_good_no_sha.pop("head_sha", None)
pr_merged_no_sha = dict(pr_merged)
pr_merged_no_sha.pop("head_sha", None)
# The forward-only boundary: 2026-12-26 is still legacy, 2026-12-27 is enforced.
pr_boundary_legacy = dict(
    pr_legacy_old,
    number=2169,
    head_ref="issue/2167-boundary-legacy",
    created_at="2026-12-26T23:59:59Z",
)
pr_boundary_enforced = dict(
    pr_legacy_old,
    number=2170,
    head_ref="issue/2167-boundary-enforced",
    created_at="2026-12-27T00:00:00Z",
)
# 2026-12-27T01:00:00+02:00 is 2026-12-26T23:00:00Z — the UTC instant, not the date prefix,
# decides the boundary.
pr_boundary_offset_legacy = dict(
    pr_legacy_old,
    number=2171,
    head_ref="issue/2167-boundary-offset",
    created_at="2026-12-27T01:00:00+02:00",
)

for name, payload in {
    "pr_good.json": pr_good,
    "pr_merged.json": pr_merged,
    "pr_other.json": pr_other,
    "pr_unlisted.json": pr_unlisted,
    "pr_needs_pre.json": pr_needs_pre,
    "pr_needs_open.json": pr_needs_open,
    "pr_needs_missing.json": pr_needs_missing,
    "pr_duplicate.json": pr_duplicate,
    "pr_closed_sibling.json": pr_closed_sibling,
    "pr_branch_sibling.json": pr_branch_sibling,
    "pr_reordered_sibling.json": pr_reordered_sibling,
    "pr_task.json": pr_task,
    "pr_bad8.json": pr_bad8,
    "pr_badproject.json": pr_badproject,
    "pr_legacy_anchor.json": pr_legacy_anchor,
    "pr_legacy_unknown.json": pr_legacy_unknown,
    "pr_feature.json": pr_feature,
    "pr_no_wp.json": pr_no_wp,
    "pr_new_legacy_unknown.json": pr_new_legacy_unknown,
    "pr_no_story.json": pr_no_story,
    "pr_no_gherkin.json": pr_no_gherkin,
    "pr_no_invest.json": pr_no_invest,
    "pr_unfilled.json": pr_unfilled,
    "pr_no_anchor_close.json": pr_no_anchor_close,
    "pr_no_task_close.json": pr_no_task_close,
    "pr_legacy_old.json": pr_legacy_old,
    "pr_wrong_wp.json": pr_wrong_wp,
    "pr_good_no_sha.json": pr_good_no_sha,
    "pr_merged_no_sha.json": pr_merged_no_sha,
    "pr_boundary_legacy.json": pr_boundary_legacy,
    "pr_boundary_enforced.json": pr_boundary_enforced,
    "pr_boundary_offset_legacy.json": pr_boundary_offset_legacy,
}.items():
    write(name, payload)

write("prs_one.json", [pr_good])
write("prs_duplicate.json", [pr_good, pr_duplicate])
write("prs_merged.json", [pr_merged])
write("prs_merged_no_sha.json", [pr_merged_no_sha])
write("prs_unmerged.json", [dict(pr_merged, state="OPEN", merged_at=None)])
write("prs_open_sibling.json", [pr_merged, pr_duplicate])
write("prs_closed_sibling.json", [pr_merged, pr_closed_sibling])
write("prs_branch_sibling.json", [pr_merged, pr_branch_sibling])
write("prs_reordered_sibling.json", [pr_merged, pr_reordered_sibling])
write("prs_wrong_wp.json", [pr_wrong_wp])
write("prs_board.json", [pr_merged, pr_other])

write("receipts.json", {"LINEAGE.1": {"result": "pass", "sha": "abc1234"}})
write("receipts_missing.json", {})
write("receipts_fail.json", {"LINEAGE.1": {"result": "fail", "sha": "abc1234"}})
write("receipts_stale.json", {"LINEAGE.1": {"result": "pass", "sha": "oldsha"}})

write(
    "acceptance_good.json",
    {
        "work_package_id": WPS["ok"],
        "status": "accepted",
        "evidence": {"pr_number": 4001, "merge_sha": "abc1234"},
    },
)
write(
    "acceptance_inline_receipts.json",
    {
        "work_package_id": WPS["ok"],
        "status": "accepted",
        "evidence": {
            "pr_number": 4001,
            "merge_sha": "abc1234",
            "scenarios": {"LINEAGE.1": {"result": "pass", "sha": "abc1234"}},
        },
    },
)
write(
    "acceptance_no_evidence.json",
    {"work_package_id": WPS["ok"], "status": "accepted", "evidence": "done"},
)
write(
    "acceptance_no_merge_sha.json",
    {
        "work_package_id": WPS["ok"],
        "status": "accepted",
        "evidence": {"pr_number": 4001},
    },
)
write(
    "acceptance_wrong_sha.json",
    {
        "work_package_id": WPS["ok"],
        "status": "accepted",
        "evidence": {"pr_number": 4001, "merge_sha": "ffffffffffffffff"},
    },
)
write(
    "acceptance_not_found.json",
    {
        "work_package_id": WPS["ok"],
        "status": "accepted",
        "evidence": {"pr_number": 9999, "merge_sha": "abc1234"},
    },
)
write(
    "acceptance_wrong_wp.json",
    {
        "work_package_id": WPS["ok"],
        "status": "accepted",
        "evidence": {"pr_number": 4030, "merge_sha": "abc1234"},
    },
)
PY

# ---------------------------------------------------------------- WPPR.1
if wants WPPR.1; then
  w1=1
  adr="docs/decisions/0043-work-package-pr-lineage.md"
  design="docs/plans/work-package-pr-lineage.md"
  for f in "$adr" "$design"; do
    [ -s "$f" ] || { w1=0; bad "WPPR.1 missing document $f"; }
  done
  if [ "$w1" -eq 1 ]; then
    while IFS= read -r needle; do
      grep -Fq "$needle" "$adr" || { w1=0; bad "WPPR.1 ADR 0043 lacks: $needle"; }
    done <<'EOF'
programme
tranche
project
work package
task
GitHub Project
Source of truth
Alternatives considered
Consequences
Open owner decisions
62,073
49.2%
3.0 h
EOF
    while IFS= read -r needle; do
      grep -Fq "$needle" "$design" || { w1=0; bad "WPPR.1 design doc lacks: $needle"; }
    done <<'EOF'
## 1. Measured evidence
62,073
182
49.2%
35,557
262
683
## 3. GitHub Project board
## 4. Gap list
## 5. Migration and compatibility
one full `ci-public` `pull_request` run
merge_group
@verify
receipt
deferred
WPPR.1
EOF
  fi
  [ "$w1" -eq 1 ] && ok "WPPR.1 ADR 0043 and the design doc carry the mapping, evidence, gap list, migration note and CI budget"
fi

# ---------------------------------------------------------------- WPPR.2
if wants WPPR.2; then
  w2=1
  run_cli "$tmp/o2" --record "$tmp/record.json" --pr "$tmp/pr_good.json" \
    --issues "$tmp/issues.json" --head-sha abc1234 --json
  if expect_ready "$tmp/o2" "WPPR.2 good PR"; then
    expect_field "$tmp/o2" "p['work_package']['id'] == '$WPS_OK'" "WPPR.2 resolves the work package" || w2=0
    expect_field "$tmp/o2" "p['project']['key'] == 'T1'" "WPPR.2 resolves the project" || w2=0
    expect_field "$tmp/o2" "p['tranche'] == 2" "WPPR.2 resolves the tranche" || w2=0
  else
    w2=0
  fi
  for pair in "pr_no_story.json:bdd_story" "pr_no_gherkin.json:bdd_scenarios" \
              "pr_no_invest.json:bdd_invest" "pr_unfilled.json:bdd_dod_evidence_unfilled"; do
    file="${pair%%:*}"; code="${pair##*:}"
    run_cli "$tmp/o2bad" --record "$tmp/record.json" --pr "$tmp/$file" \
      --issues "$tmp/issues.json" --head-sha abc1234 --json
    expect_refused "$tmp/o2bad" "$code" "WPPR.2 $(basename "$file")" || w2=0
  done
  [ "$w2" -eq 1 ] && ok "WPPR.2 a work-package PR binds to its work package and refuses a missing story, Gherkin, INVEST row or filled DoD row"
fi

# ---------------------------------------------------------------- WPPR.3
if wants WPPR.3; then
  w3=1
  run_cli "$tmp/o3" --record "$tmp/record.json" --pr "$tmp/pr_good.json" \
    --issues "$tmp/issues.json" --head-sha abc1234 --json
  expect_ready "$tmp/o3" "WPPR.3 one PR closing anchor and tasks" || w3=0
  run_cli "$tmp/o3dup" --record "$tmp/record.json" --pr "$tmp/pr_good.json" \
    --issues "$tmp/issues.json" --prs "$tmp/prs_duplicate.json" --head-sha abc1234 --json
  expect_refused "$tmp/o3dup" duplicate_work_package_pr "WPPR.3 second PR for the same work package" || w3=0
  run_cli "$tmp/o3task" --record "$tmp/record.json" --pr "$tmp/pr_task.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o3task" task_pr_forbidden "WPPR.3 task-owned PR" || w3=0
  printf 'issue/5002-task-slice\n' >"$tmp/branches_task.txt"
  run_cli "$tmp/o3branch" --record "$tmp/record.json" --pr "$tmp/pr_good.json" \
    --issues "$tmp/issues.json" --prs "$tmp/prs_one.json" --branches "$tmp/branches_task.txt" --json
  expect_refused "$tmp/o3branch" task_branch_forbidden "WPPR.3 task branch" || w3=0
  run_cli "$tmp/o3anchor" --record "$tmp/record.json" --pr "$tmp/pr_no_anchor_close.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o3anchor" anchor_not_closed "WPPR.3 anchor not closed" || w3=0
  run_cli "$tmp/o3taskclose" --record "$tmp/record.json" --pr "$tmp/pr_no_task_close.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o3taskclose" task_not_closed "WPPR.3 task not closed" || w3=0
  [ "$w3" -eq 1 ] && ok "WPPR.3 one PR per work package; a second PR or a task-owned PR/branch is refused"
fi

# ---------------------------------------------------------------- WPPR.4
if wants WPPR.4; then
  w4=1
  run_cli "$tmp/o4ok" --record "$tmp/record.json" --pr "$tmp/pr_needs_pre.json" \
    --issues "$tmp/issues.json" --json
  expect_ready "$tmp/o4ok" "WPPR.4 in-sequence needs accepted" || w4=0
  run_cli "$tmp/o4tranche" --record "$tmp/record.json" --pr "$tmp/pr_other.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o4tranche" sequencing_tranche "WPPR.4 out-of-tranche" || w4=0
  run_cli "$tmp/o4baseline" --record "$tmp/record.json" --pr "$tmp/pr_unlisted.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o4baseline" sequencing_baseline_absent "WPPR.4 absent from baseline" || w4=0
  run_cli "$tmp/o4pre" --record "$tmp/record.json" --pr "$tmp/pr_needs_open.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o4pre" sequencing_prerequisite_not_accepted "WPPR.4 prerequisite not accepted" || w4=0
  run_cli "$tmp/o4missing" --record "$tmp/record.json" --pr "$tmp/pr_needs_missing.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o4missing" sequencing_prerequisite_missing "WPPR.4 prerequisite absent" || w4=0
  run_cli "$tmp/o4none" --record "$tmp/record_no_active.json" --pr "$tmp/pr_other.json" \
    --issues "$tmp/issues.json" --json
  if expect_ready "$tmp/o4none" "WPPR.4 no active tranche"; then
    expect_field "$tmp/o4none" "p['sequencing']['in_force'] is False and p['sequencing']['active_tranche'] is None" "WPPR.4 gate not in force (none)" || w4=0
  else
    w4=0
  fi
  run_cli "$tmp/o4multi" --record "$tmp/record_multi_active.json" --pr "$tmp/pr_other.json" \
    --issues "$tmp/issues.json" --json
  if expect_ready "$tmp/o4multi" "WPPR.4 several active tranches"; then
    expect_field "$tmp/o4multi" "p['sequencing']['in_force'] is False and p['sequencing']['active_tranche'] is None" "WPPR.4 gate not in force (several)" || w4=0
  else
    w4=0
  fi
  [ "$w4" -eq 1 ] && ok "WPPR.4 sequencing refuses out-of-tranche, baseline-absent and unaccepted-prerequisite work; in-sequence ready; not in force with zero/several active tranches"
fi

# ---------------------------------------------------------------- WPPR.5
if wants WPPR.5; then
  w5=1
  run_cli "$tmp/o5ok" --record "$tmp/record.json" --pr "$tmp/pr_good.json" \
    --issues "$tmp/issues.json" --json
  expect_ready "$tmp/o5ok" "WPPR.5 wp branch" || w5=0
  run_cli "$tmp/o5wd8" --record "$tmp/record.json" --pr "$tmp/pr_bad8.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o5wd8" branch_identity_mismatch "WPPR.5 wp8 mismatch" || w5=0
  run_cli "$tmp/o5proj" --record "$tmp/record.json" --pr "$tmp/pr_badproject.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o5proj" branch_identity_mismatch "WPPR.5 branch project mismatch" || w5=0
  run_cli "$tmp/o5leg" --record "$tmp/record.json" --pr "$tmp/pr_legacy_anchor.json" \
    --issues "$tmp/issues.json" --json
  if expect_ready "$tmp/o5leg" "WPPR.5 legacy branch via anchor"; then
    expect_field "$tmp/o5leg" "p['work_package']['id'] == '$WPS_OK' and p['branch']['kind'] == 'legacy_issue'" "WPPR.5 legacy resolved via anchor" || w5=0
  else
    w5=0
  fi
  run_cli "$tmp/o5noanchor" --record "$tmp/record.json" --pr "$tmp/pr_legacy_unknown.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o5noanchor" legacy_branch_without_anchor "WPPR.5 legacy without anchor" || w5=0
  run_cli "$tmp/o5shape" --record "$tmp/record.json" --pr "$tmp/pr_feature.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o5shape" branch_shape "WPPR.5 unknown branch shape" || w5=0
  run_cli "$tmp/o5nowp" --record "$tmp/record.json" --pr "$tmp/pr_no_wp.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o5nowp" no_work_package_identity "WPPR.5 no work-package identity" || w5=0
  [ "$w5" -eq 1 ] && ok "WPPR.5 wp/<project-key>-<wp8>-<slug> identity; legacy issue/<n>-* only via a wp:<uuid> anchor; bad shape or identity refused"
fi

# ---------------------------------------------------------------- WPPR.6
if wants WPPR.6; then
  w6=1
  run_cli "$tmp/o6ok" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_merged.json" --receipts "$tmp/receipts.json" --json
  expect_ready "$tmp/o6ok" "WPPR.6 merged PR at merge SHA" || w6=0
  run_cli "$tmp/o6inline" --record "$tmp/record.json" --acceptance "$tmp/acceptance_inline_receipts.json" \
    --prs "$tmp/prs_merged.json" --json
  expect_ready "$tmp/o6inline" "WPPR.6 inline evidence receipts" || w6=0
  run_cli "$tmp/o6typed" --record "$tmp/record.json" --acceptance "$tmp/acceptance_no_evidence.json" \
    --prs "$tmp/prs_merged.json" --json
  expect_refused "$tmp/o6typed" acceptance_evidence_missing "WPPR.6 untyped evidence" || w6=0
  run_cli "$tmp/o6unmerged" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_unmerged.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6unmerged" acceptance_pr_not_merged "WPPR.6 unmerged PR" || w6=0
  run_cli "$tmp/o6sha" --record "$tmp/record.json" --acceptance "$tmp/acceptance_wrong_sha.json" \
    --prs "$tmp/prs_merged.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6sha" acceptance_merge_sha_mismatch "WPPR.6 wrong merge SHA" || w6=0
  run_cli "$tmp/o6missing" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_merged.json" --receipts "$tmp/receipts_missing.json" --json
  expect_refused "$tmp/o6missing" scenario_receipt_missing "WPPR.6 missing receipt" || w6=0
  run_cli "$tmp/o6fail" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_merged.json" --receipts "$tmp/receipts_fail.json" --json
  expect_refused "$tmp/o6fail" scenario_receipt_failed "WPPR.6 failed receipt" || w6=0
  run_cli "$tmp/o6stale" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_merged.json" --receipts "$tmp/receipts_stale.json" --json
  expect_refused "$tmp/o6stale" scenario_receipt_sha_mismatch "WPPR.6 stale receipt SHA" || w6=0
  run_cli "$tmp/o6wp" --record "$tmp/record.json" --acceptance "$tmp/acceptance_wrong_wp.json" \
    --prs "$tmp/prs_wrong_wp.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6wp" acceptance_pr_wrong_wp "WPPR.6 PR for another work package" || w6=0
  run_cli "$tmp/o6nf" --record "$tmp/record.json" --acceptance "$tmp/acceptance_not_found.json" \
    --prs "$tmp/prs_merged.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6nf" acceptance_pr_not_found "WPPR.6 PR not found" || w6=0
  # Fail-closed SHA binding: no head/merge SHA supplied must refuse, never skip.
  run_cli "$tmp/o6nobind" --record "$tmp/record.json" --pr "$tmp/pr_good_no_sha.json" \
    --issues "$tmp/issues.json" --receipts "$tmp/receipts_stale.json" --json
  expect_refused "$tmp/o6nobind" scenario_receipt_sha_required "WPPR.6 unbound receipt (no head_sha) refused" || w6=0
  run_cli "$tmp/o6nomerge" --record "$tmp/record.json" --acceptance "$tmp/acceptance_no_merge_sha.json" \
    --prs "$tmp/prs_merged_no_sha.json" --receipts "$tmp/receipts_stale.json" --json
  expect_refused "$tmp/o6nomerge" scenario_receipt_sha_required "WPPR.6 unbound acceptance receipt refused" || w6=0
  # Accepted only once, and no open sibling PR.
  run_cli "$tmp/o6accepted" --record "$tmp/record_accepted.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_merged.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6accepted" work_package_already_accepted "WPPR.6 already-accepted work package refused" || w6=0
  run_cli "$tmp/o6open" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_open_sibling.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6open" acceptance_open_work_package_pr "WPPR.6 open sibling PR refused" || w6=0
  # A closed-unmerged sibling is abandoned, not open; a sibling identified only by its branch
  # slug or with the target wp: label not first must still be caught.
  run_cli "$tmp/o6closed" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_closed_sibling.json" --receipts "$tmp/receipts.json" --json
  expect_ready "$tmp/o6closed" "WPPR.6 closed-unmerged sibling does not block acceptance" || w6=0
  run_cli "$tmp/o6branchsib" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_branch_sibling.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6branchsib" acceptance_open_work_package_pr "WPPR.6 branch-slug open sibling refused" || w6=0
  run_cli "$tmp/o6reorder" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_reordered_sibling.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6reorder" acceptance_open_work_package_pr "WPPR.6 non-first wp: label open sibling refused" || w6=0
  [ "$w6" -eq 1 ] && ok "WPPR.6 work-package acceptance requires a merged PR at the merge SHA, bound scenario receipts, a non-accepted node and no open sibling PR (closed-unmerged allowed; branch-slug and non-first wp: label siblings caught)"
fi

# ---------------------------------------------------------------- WPPR.7
if wants WPPR.7; then
  w7=1
  run_cli "$tmp/o7t1" --record "$tmp/record.json" --board T1 \
    --issues "$tmp/issues.json" --prs "$tmp/prs_board.json" --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/o7t1" "p['schema'] == 'work-package-board/v1' and p['project_key'] == 'T1' and p['tranche'] == 2 and p['state'] == 'active'" "WPPR.7 board header" || w7=0
    expect_field "$tmp/o7t1" "p['fields'] == ['Project','Tranche','Work package','State','Status','Delivery PR','Merge SHA','Scenarios','Tasks']" "WPPR.7 board fields" || w7=0
    expect_field "$tmp/o7t1" "len(p['items']) == 7 and all(i['id'] != '$WPS_OTHER' for i in p['items'])" "WPPR.7 only this project's items" || w7=0
    expect_field "$tmp/o7t1" "any(i['id'] == '$WPS_OK' and i['anchor_issue'] == 5001 and i['tasks'] == [{'number': 5002, 'title': 'Oracle scenario and fixtures', 'state': 'OPEN', 'parent': 5001, 'wp_id': '$WPS_OK'}] for i in p['items'])" "WPPR.7 anchor and nested tasks" || w7=0
    expect_field "$tmp/o7t1" "any(i['id'] == '$WPS_OK' and i['delivery']['pr_number'] == 4001 and i['delivery']['merged'] is True and i['delivery']['merge_sha'] == 'abc1234' and i['fields']['Scenarios'] == '1/1' and i['scenarios']['evidenced'] == 1 for i in p['items'])" "WPPR.7 delivery PR and scenario counts" || w7=0
    expect_field "$tmp/o7t1" "p['counts']['delivery_prs'] == 1 and p['counts']['tasks'] == 1" "WPPR.7 board counts" || w7=0
  else
    bad "WPPR.7 T1 board projection failed (rc=$RC): $(head -c 400 "$tmp/o7t1")"; w7=0
  fi
  run_cli "$tmp/o7t0" --record "$tmp/record.json" --board T0 \
    --issues "$tmp/issues.json" --prs "$tmp/prs_board.json" --json
  if [ "$RC" -eq 0 ]; then
    expect_field "$tmp/o7t0" "len(p['items']) == 1 and p['items'][0]['id'] == '$WPS_OTHER' and p['items'][0]['anchor_issue'] == 5017 and p['items'][0]['tasks'][0]['parent'] == 5017" "WPPR.7 other project board isolation" || w7=0
  else
    bad "WPPR.7 T0 board projection failed (rc=$RC): $(head -c 400 "$tmp/o7t0")"; w7=0
  fi
  if [ "$w7" -eq 1 ]; then
    expect_field "$tmp/o7t1" "any(i['id'] == '$WPS_OK' and i['fields']['State'] == 'Blocked' and i['fields']['Status'] == 'QA' for i in p['items'])" "WPPR.7 merged-awaiting-acceptance is Blocked/QA" || w7=0
    expect_field "$tmp/o7t1" "any(i['id'] == '55555555-5555-4555-8555-555555555555' and i['fields']['State'] == 'Blocked' for i in p['items'])" "WPPR.7 unaccepted prerequisite is Blocked" || w7=0
    expect_field "$tmp/o7t1" "any(i['id'] == '22222222-2222-4222-8222-222222222222' and i['fields']['State'] == 'Accepted' and i['fields']['Status'] == 'Done' for i in p['items'])" "WPPR.7 accepted WP state and Status Done" || w7=0
    expect_field "$tmp/o7t1" "any(i['id'] == '66666666-6666-4666-8666-666666666666' and i['fields']['State'] == 'Ready' and i['fields']['Status'] == 'Ready' for i in p['items'])" "WPPR.7 ready WP state and Status Ready" || w7=0
    expect_field "$tmp/o7t0" "p['items'][0]['fields']['State'] == 'In delivery' and p['items'][0]['fields']['Status'] == 'In Progress'" "WPPR.7 open PR is In delivery/In Progress" || w7=0
  fi
  [ "$w7" -eq 1 ] && ok "WPPR.7 one conveyor project projects to one GitHub Project board with its work packages, delivery PRs, anchor and nested tasks only, and Ready/In delivery/Accepted/Blocked/Cancelled states"
fi

# ---------------------------------------------------------------- WPPR.8
if wants WPPR.8; then
  w8=1
  run_cli "$tmp/o8legacy" --record "$tmp/record.json" --pr "$tmp/pr_legacy_old.json" \
    --issues "$tmp/issues.json" --json
  if [ "$RC" -eq 0 ] && grep -Fq '"status": "legacy"' "$tmp/o8legacy" \
     && grep -Fq '"ready": true' "$tmp/o8legacy" && grep -Fq '"gaps": []' "$tmp/o8legacy"; then
    :
  else
    bad "WPPR.8 legacy PR was not grandfathered (rc=$RC): $(head -c 500 "$tmp/o8legacy")"; w8=0
  fi
  run_cli "$tmp/o8flag" --record "$tmp/record.json" --pr "$tmp/pr_good.json" --legacy \
    --issues "$tmp/issues.json" --json
  if [ "$RC" -eq 0 ] && grep -Fq '"status": "legacy"' "$tmp/o8flag"; then
    :
  else
    bad "WPPR.8 explicit --legacy was not honoured (rc=$RC): $(head -c 400 "$tmp/o8flag")"; w8=0
  fi
  run_cli "$tmp/o8new" --record "$tmp/record.json" --pr "$tmp/pr_no_wp.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o8new" no_work_package_identity "WPPR.8 new PR without identity" || w8=0
  run_cli "$tmp/o8orphan" --record "$tmp/record.json" --pr "$tmp/pr_new_legacy_unknown.json" \
    --issues "$tmp/issues.json" --json
  expect_refused "$tmp/o8orphan" legacy_branch_without_anchor "WPPR.8 new legacy branch without anchor" || w8=0
  run_cli "$tmp/o8boundary_legacy" --record "$tmp/record.json" --pr "$tmp/pr_boundary_legacy.json" \
    --issues "$tmp/issues.json" --json
  if [ "$RC" -eq 0 ] && grep -Fq '"status": "legacy"' "$tmp/o8boundary_legacy" \
     && grep -Fq '"ready": true' "$tmp/o8boundary_legacy"; then
    :
  else
    bad "WPPR.8 2026-12-26T23:59:59Z boundary is not legacy (rc=$RC): $(head -c 400 "$tmp/o8boundary_legacy")"; w8=0
  fi
  run_cli "$tmp/o8boundary_offset" --record "$tmp/record.json" --pr "$tmp/pr_boundary_offset_legacy.json" \
    --issues "$tmp/issues.json" --json
  if [ "$RC" -eq 0 ] && grep -Fq '"status": "legacy"' "$tmp/o8boundary_offset" \
     && grep -Fq '"ready": true' "$tmp/o8boundary_offset"; then
    :
  else
    bad "WPPR.8 2026-12-27T01:00:00+02:00 (= 2026-12-26T23:00:00Z) boundary is not legacy (rc=$RC): $(head -c 400 "$tmp/o8boundary_offset")"; w8=0
  fi
  run_cli "$tmp/o8boundary_enforced" --record "$tmp/record.json" --pr "$tmp/pr_boundary_enforced.json" \
    --issues "$tmp/issues.json" --json
  if [ "$RC" -eq 1 ] && ! grep -Fq '"status": "legacy"' "$tmp/o8boundary_enforced" \
     && grep -Fq '"code": "no_work_package_identity"' "$tmp/o8boundary_enforced"; then
    :
  else
    bad "WPPR.8 2026-12-27T00:00:00Z boundary is not enforced (rc=$RC): $(head -c 400 "$tmp/o8boundary_enforced")"; w8=0
  fi
  since=$(python3 - <<'PY'
import sys
sys.path.insert(0, "scripts/ci")
import work_package_lineage
print(work_package_lineage.EFFECTIVE_SINCE)
PY
)
  [ "$since" = "2026-12-27" ] || { w8=0; bad "WPPR.8 effective date is $since, expected 2026-12-27"; }
  [ "$w8" -eq 1 ] && ok "WPPR.8 in-flight legacy PRs are grandfathered with no target-model gap; the full UTC timestamp boundary 2026-12-27T00:00:00Z is pinned; new work must carry the work-package identity from 2026-12-27"
fi

if [ "$fail" -eq 0 ]; then
  exit 0
fi
exit 1
