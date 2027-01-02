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
# @verify=WPID.7 a PR belongs to the work package its full id names, never to one its branch start fits
# @verify=WPID.9 the PR contract and the claim read take the full id, never the branch start, when both exist
# @verify=WPPR.7 one conveyor project projects to one GitHub Project board
# @verify=WPPR.8 in-flight legacy work is grandfathered and new work must carry the identity
# @verify=WPL.1 ADR 0043 is superseded by ADR 0044 (history kept) and the design section 6 implemented/deferred list is current
# @verify=WPL.2 a new unit without work-package identity is refused and an anchor is accepted
# @verify=WPL.3 a task claim is refused and pre-2026-12-27 issues are grandfathered
# @verify=WPL.4 a task-owned PR is refused
# @verify=WPL.5 a second open PR for the same work package is refused
# @verify=WPL.6 a pre-2026-12-27 PR is grandfathered and an in-baseline PR is accepted
# @verify=WPL.7 the branch slug and anchor labels resolve the same work package
# @verify=WPL.8 the work-package lineage drift rules are declared in the conformance standard and its coverage register
# @verify=WPL.9 the early gate wires the lineage fixture and the gate-level rules pass
# @verify=REMED.2 one open PR per project at a time (ADR 0044): a second PR for the same
#   project (project/<KEY> or wp/<KEY>-… head) is refused duplicate_work_package_pr at the
#   pure lineage verdict and the PR contract, and a single project PR is accepted
set -uo pipefail
root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "work_package_lineage.sh: not inside a git work tree" >&2
  exit 2
}
cd "$root" || exit 2

only="${1:-}"
case "$only" in
  ""|WPPR.1|WPPR.2|WPPR.3|WPPR.4|WPPR.5|WPPR.6|WPID.7|WPPR.7|WPPR.8|WPL.1|WPL.2|WPL.3|WPL.4|WPL.5|WPL.6|WPL.7|WPL.8|WPL.9) ;;
  *) echo "work_package_lineage.sh: unknown scenario $only (want WPPR.1..WPPR.8, WPID.7 or WPL.1..WPL.9)" >&2; exit 2 ;;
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
        "card_id": None,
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
    head_ref=f"wp/T1-{WPS['ok']}-branch-only-sibling",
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
# A second transitional anchor lane of the same project (different work package).
pr_legacy_anchor_sibling = pr(
    4043, "issue/5011-legacy-anchor", "pre", include_wp=False,
    labels=["T1"], closes=("#5011",), milestone="T2",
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
# A project has one PR (ADR 0044); a second PR for the same project (another project/<KEY> or a wp/<KEY>-… sibling) is
# refused duplicate_work_package_pr.
pr_project = pr(
    4040, "project/T1", None, include_wp=False, labels=["T1"],
    closes=("#5001",), milestone="T2",
)
pr_project_second = pr(
    4041, "project/T1", None, include_wp=False, labels=["T1"],
    closes=("#5001",), milestone="T2",
)
pr_wp_sibling = pr(
    4042, f"wp/T1-{WPS['pre'][:8]}-accepted-prereq", "pre",
    closes=("#5011",), milestone="T2",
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
    "pr_legacy_anchor_sibling.json": pr_legacy_anchor_sibling,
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
    "pr_project.json": pr_project,
    "pr_project_second.json": pr_project_second,
    "pr_wp_sibling.json": pr_wp_sibling,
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
# Another work package whose id has the same first eight characters: the branch fits both.
same_start = json.loads(json.dumps(pr_merged).replace(WPS["ok"], WPS["ok"][:8] + WPS["other"][8:]))
write("prs_same_start.json", [same_start])
write("record_same_start.json", dict(record, wbs_nodes=record["wbs_nodes"] + [
    dict(next(n for n in record["wbs_nodes"] if n["id"] == WPS["ok"]),
         id=WPS["ok"][:8] + WPS["other"][8:])]))
write("prs_same_start_open.json", [pr_merged, dict(same_start, number=4031, state="OPEN",
                                                   merged=False, merged_at=None)])
several = dict(pr_merged, labels=["T1", "wp:" + WPS["ok"], "wp:" + WPS["other"]])
write("prs_several.json", [several])
no_id = dict(pr_merged, labels=["T1"], body=good_body("ok", include_wp=False))
mention = f"\nThis builds on `wp:{WPS['ok']}`.\n\n> | Work package | `wp:{WPS['ok']}` |\n"
elsewhere = dict(pr_merged, head_ref="issue/77-other", labels=["T1"])
write("prs_mention.json", [dict(elsewhere, body=good_body("other") + mention)])
write("prs_mention_open.json", [pr_merged, dict(elsewhere, number=4032, state="OPEN", merged=False,
                                                merged_at=None, body=good_body("other") + mention)])
write("prs_label_only.json", [dict(elsewhere, labels=pr_merged["labels"],
                                   body=good_body("ok", include_wp=False))])
write("prs_other_project_open.json", [pr_merged, dict(
    no_id, number=4033, state="OPEN", merged=False, merged_at=None,
    head_ref=f"wp/T0-{WPS['ok'][:8]}-elsewhere")])
# Work packages with and without scenarios on their card, in one PR.
both = good_body("ok").replace("@verify=LINEAGE.1", "@verify=LINEAGE.1 @verify=LINEAGE.2").replace(
    f"| Work package | `wp:{WPS['ok']}` |",
    f"| Work package | `wp:{WPS['ok']}` |\n| Work package | `wp:{WPS['other']}` |")
both = both.replace("  Then the verdict is ready\n", "  Then the verdict is ready\n\n@verify=LINEAGE.2\n"
                    "Scenario: the second work package\n  Given one\n  When it runs\n  Then it holds\n", 1)
both = both.replace(" @verify=LINEAGE.2", "")
write("prs_both.json", [dict(pr_merged, labels=["T1"], body=both)])
# The record as the service publishes it: the work package names its card in msp.json, and the
# card carries its scenarios in work.json.
def spec(*ids):
    return {"spec": {"feature": "Feature: f", "scenarios": [{"key": i, "verify": i} for i in ids]}}


for label, cards in (("one", [spec("LINEAGE.1")]), ("two", [spec("LINEAGE.1", "LINEAGE.2")]),
                     ("none", [{}]), ("empty", [spec()]), ("absent", [spec("LINEAGE.9")]),
                     ("unreadable", [{"spec_unreadable": True}]), ("untagged", [spec("")]),
                     ("unknown", []), ("unexported", None)):
    os.makedirs(os.path.join(out, f"record_card_{label}"))
    write(f"record_card_{label}/msp.json", dict(record, wbs_nodes=[
        dict(n, card_id="c1") if n["id"] == WPS["ok"] else n for n in record["wbs_nodes"]]))
    if cards is not None:
        write(f"record_card_{label}/work.json", {"cards": [dict(card, id="c1") for card in cards]})
write("record_no_card_field.json", dict(record, wbs_nodes=[
    {k: v for k, v in n.items() if k != "card_id"} for n in record["wbs_nodes"]]))
pr_table = dict(pr_good, body=pr_good["body"].replace(f"| Work package | `wp:{WPS['ok']}` |\n", "")
                + f"\n## Work packages\n\n| Needs | Node |\n|---|---|\n| `{WPS['pre']}` | `{WPS['ok']}` |\n",
                labels=["T1"])
write("pr_table.json", pr_table)
# An open PR on a branch that fits nothing, which lists the work package below some text.
void = pr_table["body"].replace("## Work packages\n\n", "## Work packages\n\nThis delivers:\n\n")
open_void = dict(pr_good, number=4035, labels=["T1"], head_ref="project/T1", body=void)
write("prs_open_void.json", [pr_merged, open_void])
write("prs_only_void.json", [open_void])
write("prs_merged_void.json", [dict(pr_merged, body=void)])
write("prs_open_unknown_id.json", [dict(
    pr_good, number=4034, labels=["T1"],
    body=good_body("ok").replace(WPS["ok"], WPS["ok"][:-4] + "ffff"))])
write("receipts_both.json", {f"LINEAGE.{n}": {"result": "pass", "sha": "abc1234"} for n in (1, 2)})
write("prs_no_id.json", [no_id])
write("prs_board.json", [pr_merged, pr_other])
write("prs_project_duplicate.json", [pr_project, pr_project_second])
write("prs_project_vs_wp.json", [pr_project])
write("prs_same_project_siblings.json", [pr_good, pr_wp_sibling])
write("prs_two_projects.json", [pr_good, pr_other])
write("prs_legacy_anchor_siblings.json", [pr_legacy_anchor, pr_legacy_anchor_sibling])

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
  # A project has one PR (ADR 0044). A single project/<KEY> PR is ready; a
  # second PR for the same project (project head, wp head, or a sibling work package) is
  # refused; PRs in different projects do not collide.
  run_cli "$tmp/o3proj" --record "$tmp/record.json" --pr "$tmp/pr_project.json" \
    --issues "$tmp/issues.json" --head-sha abc1234 --json
  expect_ready "$tmp/o3proj" "WPPR.3 single project PR" || w3=0
  run_cli "$tmp/o3projdup" --record "$tmp/record.json" --pr "$tmp/pr_project.json" \
    --issues "$tmp/issues.json" --prs "$tmp/prs_project_duplicate.json" --head-sha abc1234 --json
  expect_refused "$tmp/o3projdup" duplicate_work_package_pr "WPPR.3 second project PR" || w3=0
  run_cli "$tmp/o3wpvsproj" --record "$tmp/record.json" --pr "$tmp/pr_good.json" \
    --issues "$tmp/issues.json" --prs "$tmp/prs_project_vs_wp.json" --head-sha abc1234 --json
  expect_refused "$tmp/o3wpvsproj" duplicate_work_package_pr "WPPR.3 wp PR where the project has its PR" || w3=0
  run_cli "$tmp/o3siblings" --record "$tmp/record.json" --pr "$tmp/pr_good.json" \
    --issues "$tmp/issues.json" --prs "$tmp/prs_same_project_siblings.json" --head-sha abc1234 --json
  expect_refused "$tmp/o3siblings" duplicate_work_package_pr "WPPR.3 second wp PR for the same project" || w3=0
  run_cli "$tmp/o3diff" --record "$tmp/record.json" --pr "$tmp/pr_good.json" \
    --issues "$tmp/issues.json" --prs "$tmp/prs_two_projects.json" --head-sha abc1234 --json
  expect_ready "$tmp/o3diff" "WPPR.3 PRs of different projects do not collide" || w3=0
  # Transitional anchor lanes (issue/<anchor>-<slug>) of one project are accepted side by side
  # until the project PR path is wired; a project/<KEY> PR of the same project still refuses.
  run_cli "$tmp/o3anchors" --record "$tmp/record.json" --pr "$tmp/pr_legacy_anchor.json" \
    --issues "$tmp/issues.json" --prs "$tmp/prs_legacy_anchor_siblings.json" --head-sha abc1234 --json
  expect_ready "$tmp/o3anchors" "WPPR.3 two transitional anchor lanes of one project" || w3=0
  run_cli "$tmp/o3anchorproj" --record "$tmp/record.json" --pr "$tmp/pr_legacy_anchor.json" \
    --issues "$tmp/issues.json" --prs "$tmp/prs_project_vs_wp.json" --head-sha abc1234 --json
  expect_refused "$tmp/o3anchorproj" duplicate_work_package_pr "WPPR.3 anchor lane where the project PR exists" || w3=0
  [ "$w3" -eq 1 ] && ok "WPPR.3 one PR per project; a second PR (same work package or same project) or a task-owned PR/branch is refused; transitional anchor lanes are accepted side by side"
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
if wants WPPR.6 || wants WPID.7; then
  w6=1
  wp7=1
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
  # slug, with or without a wp: label, must still be caught.
  run_cli "$tmp/o6closed" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_closed_sibling.json" --receipts "$tmp/receipts.json" --json
  expect_ready "$tmp/o6closed" "WPPR.6 closed-unmerged sibling does not block acceptance" || w6=0
  run_cli "$tmp/o6branchsib" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_branch_sibling.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6branchsib" acceptance_open_pr_id_missing "WPPR.6 branch-slug open sibling refused" || w6=0
  run_cli "$tmp/o6reorder" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_reordered_sibling.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6reorder" acceptance_open_pr_id_missing "WPPR.6 open sibling with only a wp: label refused" || w6=0
  # @verify=WPID.7 the full id identifies the work package; the branch start is shared.
  run_cli "$tmp/o6same" --record "$tmp/record_same_start.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_same_start.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6same" acceptance_pr_wrong_wp "WPID.7 PR of a work package with the same start of its id" || wp7=0
  run_cli "$tmp/o6sameopen" --record "$tmp/record_same_start.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_same_start_open.json" --receipts "$tmp/receipts.json" --json
  expect_ready "$tmp/o6sameopen" "WPID.7 its open PR does not block this work package" || wp7=0
  run_cli "$tmp/o6noid" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_no_id.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6noid" acceptance_pr_id_missing "WPID.7 PR without a full id" || wp7=0
  run_cli "$tmp/o6several" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_several.json" --receipts "$tmp/receipts.json" --json
  expect_ready "$tmp/o6several" "WPID.7 a PR that names several work packages" || wp7=0
  # A mention, a quote or a label does not link a PR to a work package.
  run_cli "$tmp/o6mention" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_mention.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6mention" acceptance_pr_wrong_wp "WPID.7 a PR that only mentions the work package" || wp7=0
  run_cli "$tmp/o6mentionopen" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_mention_open.json" --receipts "$tmp/receipts.json" --json
  expect_ready "$tmp/o6mentionopen" "WPID.7 an open PR that only mentions the work package" || wp7=0
  run_cli "$tmp/o6label" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_label_only.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6label" acceptance_pr_wrong_wp "WPID.7 a label the engine does not read" || wp7=0
  run_cli "$tmp/o6project" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_other_project_open.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6project" acceptance_open_pr_id_missing "WPID.7 an open PR without an id, as the engine" || wp7=0
  if ! python3 -I - <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import work_package_lineage as lineage

cases = json.load(open("scripts/ci/tests/fixtures/work_package_identity.json", encoding="utf-8"))
wrong = [
    (case["case"], got)
    for case in cases
    if (got := lineage.read_work_packages(case["body"])) != (case["names"], case.get("unclear", []))
]
assert len(cases) > 10 and not wrong, wrong
PY
  then
    bad "WPID.7 the identity cases shared with the engine"; wp7=0
  fi
  run_cli "$tmp/o6nofield" --record "$tmp/record_no_card_field.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_both.json" --receipts "$tmp/receipts_both.json" --json
  expect_refused "$tmp/o6nofield" acceptance_card_unreadable "WPID.7 a record that does not say which card" || wp7=0
  run_cli "$tmp/o6table" --record "$tmp/record.json" --pr "$tmp/pr_table.json" --issues "$tmp/issues.json" --json
  expect_ready "$tmp/o6table" "WPID.9 a PR that names its work package in a table" || w6=0
  run_cli "$tmp/o6void" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_open_void.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6void" acceptance_open_pr_id_missing "WPID.7 an open PR that lists it unclearly" || wp7=0
  run_cli "$tmp/o6mergedvoid" --record "$tmp/record.json" --acceptance "$tmp/acceptance_good.json" \
    --prs "$tmp/prs_merged_void.json" --receipts "$tmp/receipts.json" --json
  expect_refused "$tmp/o6mergedvoid" acceptance_pr_id_missing "WPID.7 a merged PR that lists it unclearly" || wp7=0
  run_cli "$tmp/o6second" --record "$tmp/record.json" --pr "$tmp/pr_good.json" --issues "$tmp/issues.json" \
    --prs "$tmp/prs_only_void.json" --json
  expect_refused "$tmp/o6second" work_package_pr_id_missing "WPID.7 a second PR that lists it unclearly" || wp7=0
  run_cli "$tmp/o6unknown" --record "$tmp/record.json" --pr "$tmp/pr_good.json" --issues "$tmp/issues.json" \
    --prs "$tmp/prs_open_unknown_id.json" --json
  expect_refused "$tmp/o6unknown" work_package_pr_id_missing "WPID.7 an open PR with an id the record lacks" || wp7=0
  # The card decides which scenarios count; without scenarios on it, the PR does.
  while read -r card receipts want rule; do
    run_cli "$tmp/o6card" --record "$tmp/record_card_$card" --acceptance "$tmp/acceptance_good.json" \
      --prs "$tmp/prs_both.json" --receipts "$tmp/$receipts.json" --json
    if [ "$want" = ready ]; then
      expect_ready "$tmp/o6card" "WPID.7 card $card, $receipts" || wp7=0
    else
      expect_refused "$tmp/o6card" "$want" "WPID.7 card $card, $receipts" || wp7=0
    fi
    expect_field "$tmp/o6card" "p['scenario_rule'] == '$rule'" "WPID.7 card $card names its rule" || wp7=0
  done <<'EOF'
one receipts ready card
one receipts_both acceptance_scenario_not_own card
two receipts scenario_receipt_missing card
two receipts_both ready card
absent receipts acceptance_scenario_not_in_pr card
none receipts scenario_receipt_missing pull_request
none receipts_both ready pull_request
empty receipts_both ready pull_request
unreadable receipts_both acceptance_card_unreadable unreadable
untagged receipts_both acceptance_card_unreadable unreadable
unknown receipts_both acceptance_card_unreadable unreadable
unexported receipts_both acceptance_card_unreadable unreadable
EOF
  [ "$w6" -eq 1 ] && ok "WPPR.6 work-package acceptance requires a merged PR at the merge SHA, bound scenario receipts, a non-accepted node and no open sibling PR (closed-unmerged allowed; branch-slug siblings caught)"
  [ "$wp7" -eq 1 ] && ok "WPID.7 a PR belongs to the work package its full id names, never to one its branch start fits"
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


# ---------------------------------------------------------------- WPL gate-level fixtures
B="python3 scripts/ci/board.py"
P="python3 scripts/ci/pr_contract.py"
SEQ_FIX="scripts/ci/tests/fixtures/sequencing"
SEQ_JSON="$SEQ_FIX/in_sequence.json"
MULTI_JSON="$SEQ_FIX/multi_authorised.json"
WPL_UUID="11111111-1111-4111-8111-111111111111"

write_lineage_claim_body() { # tranche out
  local tranche="$1" out="$2"
  cat >"$out" <<BODY
### Goal
A lineage fixture unit for the claim gate.

### Plan / audit source
\`docs/plans/work-package-pr-lineage.md\` §6.

### Programme

| Field | Value |
|---|---|
| Tranche | ${tranche} |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — no direct benefit |
| Package | #3721 |

### References
| Kind | Reference | Resolves at |
|---|---|---|
| Spec | \`docs/plans/03-DELIVERY.md\` § Issue content contract | main@4b68fda4a1 |

### Baseline
- Code: \`main@4b68fda4a1\`, measured 2026-12-26

### User story
As a delivery session, I want the lineage claim gate enforced, so that work packages stay observable.

### Parts and acceptance criteria
### P1 — claim gate
@verify=WPLG.1
Scenario: the claim gate decides the unit
  Given a programme sequencing record
  When the claim contract check runs
  Then it refuses an unready unit and accepts a ready one
Verify: \`bash scripts/ci/tests/work_package_lineage.sh WPLG.1\`

### Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #3721 | remediation decision record | closed |

### Definition of ready
- [x] **Independent** — a fixture body only; no shared files
- [x] **Negotiable** — the outcome is fixed; the wording is settled at delivery
- [x] **Valuable** — enforces the work-package lineage claim gate
- [x] **Estimable** — baseline main@4b68fda4a1 and the lineage fixtures named
- [x] **Small** — one fixture body and one check
- [x] **Testable** — WPLG.1 runs the lineage harness

### Definition of done
| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| WPLG.1 | to fill | \`bash scripts/ci/tests/work_package_lineage.sh WPLG.1\` |
BODY
}

labels_file() { # out label...
  local out="$1"; shift
  python3 - "$out" "$@" <<'PY'
import json
import sys

json.dump(list(sys.argv[2:]), open(sys.argv[1], "w", encoding="utf-8"))
PY
}

write_snapshot_dir() { # source-combined-json dir
  python3 - "$1" "$2" <<'PY'
import json
import sys
from pathlib import Path

data = json.load(open(sys.argv[1], encoding="utf-8"))
out = Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
msp = {key: value for key, value in data.items() if key != "projects"}
json.dump(msp, open(out / "msp.json", "w", encoding="utf-8"))
json.dump({"projects": data.get("projects", [])},
          open(out / "programme.json", "w", encoding="utf-8"))
PY
}

write_pinned_issue() { # body labels out number createdAt
  python3 - "$1" "$2" "$3" "$4" "$5" <<'PY'
import json
import sys

body = open(sys.argv[1], encoding="utf-8").read()
labels = json.load(open(sys.argv[2], encoding="utf-8"))
json.dump(
    {
        "number": int(sys.argv[4]),
        "labels": [{"name": name} for name in labels],
        "createdAt": sys.argv[5],
        "body": body,
    },
    open(sys.argv[3], "w", encoding="utf-8"),
)
PY
}

write_lineage_issue_body() { # out
  cat >"$1" <<'EOF'
## Goal
A lineage fixture unit for the PR contract.

## Plan / audit source
`docs/plans/03-DELIVERY.md` § Issue content contract.

## Programme

| Field | Value |
|---|---|
| Tranche | 2 |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — no direct benefit |

## References
| Kind | Reference | Resolves at |
|---|---|---|
| Spec | `docs/plans/03-DELIVERY.md` § Issue content contract | main@4b68fda4a1 |

## Baseline
- Code: `main@4b68fda4a1`, measured 2026-12-26

## User story
As a delivery session, I want the PR lineage contract enforced, so that one work package is one PR.

## Parts and acceptance criteria

### P1 — the PR lineage contract

@verify=WPLG.1
Scenario: the PR contract decides the work package
  Given a pull request whose linked issue carries a work-package identity
  When the PR contract runs with the lineage gate enforced
  Then it refuses a task PR and a duplicate work-package PR

Verify: `bash scripts/ci/tests/work_package_lineage.sh WPLG.1`

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #3721 | remediation decision record | closed |

## Definition of ready
- [x] **Independent** — a fixture issue body only
- [x] **Negotiable** — the outcome is fixed; wording settled at delivery
- [x] **Valuable** — enforces one delivery PR at the PR gate
- [x] **Estimable** — baseline main@4b68fda4a1 and one fixture tree
- [x] **Small** — one fixture body and one check
- [x] **Testable** — WPLG.1 runs the lineage harness

## Definition of done
| Scenario | Evidence at completion | Verify: |
|---|---|---|
| WPLG.1 | to fill | `bash scripts/ci/tests/work_package_lineage.sh WPLG.1` |
EOF
}

write_anchor_issue_body() { # tranche out
  local tranche="$1" out="$2"
  cat >"$out" <<EOF
<!-- work-package-anchor: wp:wp-ok -->

## Work-package anchor (ADR 0043)

This issue is the **work-package anchor** for WBS work package \`wp:wp-ok\` (ADR 0043). It is an anchor object, not a \`unit\` delivery issue: the four delivery artefacts (User story, Acceptance criteria Gherkin, Definition of ready, Definition of done) live on the work-package PR body.

## Programme

| Field | Value |
|---|---|
| Project | \`T1\` — Lineage project |
| Tranche | \`${tranche}\` |
| Work package | \`wp:wp-ok\` |
| ADM phase/plateau | \`b\` / \`hld\` |
| Benefits | none |

## Work package

| Field | Value |
|---|---|
| Work package id | \`wp-ok\` |
| Short id (wp8) | \`11111111\` |
| Branch | \`wp/T1-11111111-lineage\` |
EOF
}

write_lineage_pr_body() { # out
  cat >"$1" <<'EOF'
Closes #1233

## What
The PR lineage contract check.

## User story
As a delivery session, I want the PR lineage contract enforced, so that one work package is one PR.

## Acceptance criteria

@verify=WPLG.1
Scenario: the PR contract decides the work package
  Given a pull request whose linked issue carries a work-package identity
  When the PR contract runs with the lineage gate enforced
  Then it refuses a task PR and a duplicate work-package PR

## Definition of ready
- [x] **Independent** — one fixture file, no blocked-by
- [x] **Negotiable** — the outcome is fixed; wording settled at delivery
- [x] **Valuable** — enforces one delivery PR at the PR gate
- [x] **Estimable** — baseline main@4b68fda4a1 and one fixture tree
- [x] **Small** — one issue, one PR
- [x] **Testable** — WPLG.1 runs the lineage harness

## Definition of done
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| WPLG.1 | `bash scripts/ci/tests/work_package_lineage.sh WPLG.1` | pass | abc1234 |
EOF
}

lineage_tree() {
  mkdir -p "$1/scripts/ci/tests"
  cat >"$1/scripts/ci/tests/fixture_ids.sh" <<'EOF'
#!/usr/bin/env bash
# @verify=WPLG.1
EOF
}

run_pr_contract_bodies() { # outfile prbody issuebody prfile prsfile labelsfile issue_created
  local outfile="$1" prbody="$2" issuebody="$3" prfile="$4" prsfile="$5"
  local labelsfile="$6" issue_created="$7"
  local out rc=0
  out=$($P --pr-body "$prbody" --issue-body "$issuebody" \
    --issue-number 1233 --issue-created "$issue_created" \
    --issue-labels "$labelsfile" --tree "$tmp/wpl-tree" --head-sha abc1234 \
    --tranche-table "$SEQ_JSON" --sequencing-table "$SEQ_JSON" \
    --pr-file "$prfile" --prs "$prsfile" 2>&1) || rc=$?
  printf '%s\n' "$out" >"$outfile"
  RC=$rc
}

run_pr_contract() { # outfile prfile prsfile labelsfile issue_created
  run_pr_contract_bodies "$1" "$tmp/wpl-pr.md" "$tmp/wpl-issue.md" "$2" "$3" "$4" "$5"
}

# ---------------------------------------------------------------- WPL.1
if wants WPL.1; then
  wpl1=1
  adr="docs/decisions/0043-work-package-pr-lineage.md"
  design="docs/plans/work-package-pr-lineage.md"
  if ! grep -Fq '**Status:** Superseded' "$adr"; then
    wpl1=0; bad "WPL.1 ADR 0043 is not marked Superseded"
  fi
  if ! grep -Fq 'Superseded by ADR 0044' "$adr"; then
    wpl1=0; bad "WPL.1 ADR 0043 does not name ADR 0044 as its successor"
  fi
  for needle in 'owner direction 2026-12-26' \
                'one Projects v2 board per conveyor project' \
                'Anchor issue — required' \
                'wp/<project-key>-<wp8>-<slug>' \
                'issue/<anchor>-<slug>' \
                'write route' \
                'sibling unit'; do
    if ! grep -Fiq "$needle" "$adr"; then
      wpl1=0; bad "WPL.1 ADR 0043 lacks the adoption decision: $needle"
    fi
  done
  if ! python3 - "$design" <<'PY'
import sys

text = open(sys.argv[1], encoding="utf-8").read()
marker = text.find("## 6.")
assert marker != -1, "design has no section 6"
section = text[marker:]
implemented = section.find("**Implemented enforcement wiring")
deferred = section.find("**Deferred")
assert implemented != -1, "section 6 has no implemented enforcement wiring block"
assert deferred != -1 and deferred > implemented, "section 6 has no deferred block after implemented"
impl_text = section[implemented:deferred]
deferred_text = section[deferred:]
for path in ("issue_contract.py", "pr_contract.py", "board.py", "sequencing.py",
             "conformance.json",
             "standards-coverage.json", "early-gate.sh", "work_package_lineage.sh"):
    assert path in impl_text, f"implemented block lacks {path}"
for path in ("block-unready-claim.py", "preflight.yml", "wbs_update",
             "work_package_lineage.sh"):
    assert path in deferred_text, f"deferred block lacks {path}"
PY
  then
    wpl1=0; bad "WPL.1 design section 6 implemented/deferred is not current"
  fi
  [ "$wpl1" -eq 1 ] && ok "WPL.1 ADR 0043 is Superseded by ADR 0044 with the owner direction and five adoption choices kept as history; design section 6 implemented/deferred is current"
fi

# ---------------------------------------------------------------- WPL.2
if wants WPL.2; then
  wpl2=1
  write_lineage_claim_body 2 "$tmp/wpl-claim.md"
  labels_file "$tmp/wpl-unit.json" unit T1
  rc=0
  out=$($B --contract-body "$tmp/wpl-claim.md" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/wpl-unit.json" \
    --issue-created 2026-12-27 --json 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'"ready": false'* ]] \
     || [[ "$out" != *'no work-package identity'* ]]; then
    wpl2=0
    bad "WPL.2 a new unit without work-package identity was not refused (rc=$rc): $out"
  fi
  labels_file "$tmp/wpl-anchor.json" unit T1 wp:wp-ok
  rc=0
  out=$($B --contract-body "$tmp/wpl-claim.md" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/wpl-anchor.json" \
    --issue-created 2026-12-27 --json 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
    wpl2=0
    bad "WPL.2 a work-package anchor with wp:<uuid> was refused (rc=$rc): $out"
  fi
  labels_file "$tmp/wpl-wplabel.json" work-package T1 wp:wp-ok
  rc=0
  out=$($B --contract-body "$tmp/wpl-claim.md" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/wpl-wplabel.json" \
    --issue-created 2026-12-27 --json 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
    wpl2=0
    bad "WPL.2 a work-package-labelled anchor was refused (rc=$rc): $out"
  fi
  # The real anchor shape (anchor text, none of the unit-issue artefacts) created 2026-12-26 —
  # the date of the 289 anchors — is the claimable WP unit: exempt from the unit content
  # contract, and the lineage gate treats it as new structure, never as a legacy unit.
  write_anchor_issue_body 2 "$tmp/wpl-anchor-body.md"
  rc=0
  out=$($B --contract-body "$tmp/wpl-anchor-body.md" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/wpl-wplabel.json" \
    --issue-created 2026-12-26 --json 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
    wpl2=0
    bad "WPL.2 a work-package anchor body created 2026-12-26 was refused (rc=$rc): $out"
  fi
  # #4290 B6A.3: a record without a unique authorised active tranche fails closed as
  # unprovable (never read as a clean pass); the anchor is refused on the sequencing state,
  # not on the lineage gate.
  rc=0
  out=$($B --contract-body "$tmp/wpl-anchor-body.md" --tranche-table "$MULTI_JSON" \
    --sequencing-table "$MULTI_JSON" --labels "$tmp/wpl-wplabel.json" \
    --issue-created 2026-12-26 --json 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'unprovable'* ]]; then
    wpl2=0
    bad "WPL.2 a work-package anchor under an unprovable sequencing state was not refused as unprovable (rc=$rc): $out"
  fi
  # An anchor with no wp:<uuid> identity (label or Programme Work package row) is refused.
  printf '## Work-package anchor\n\nNo identity here.\n' >"$tmp/wpl-anchor-nowp.md"
  labels_file "$tmp/wpl-anchor-nowp.json" work-package T1
  rc=0
  out=$($B --contract-body "$tmp/wpl-anchor-nowp.md" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/wpl-anchor-nowp.json" \
    --issue-created 2026-12-26 --json 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'no work-package identity'* ]]; then
    wpl2=0
    bad "WPL.2 a work-package anchor without wp:<uuid> was not refused (rc=$rc): $out"
  fi
  [ "$wpl2" -eq 1 ] && ok "WPL.2 a new unit without work-package identity is refused and a work-package anchor (wp:<uuid>) is accepted"
fi

# ---------------------------------------------------------------- WPL.3
if wants WPL.3; then
  wpl3=1
  snap="$tmp/wpl-snap"
  write_snapshot_dir "$SEQ_JSON" "$snap"
  printf 'Task scope: commit on the work-package PR.\n' >"$tmp/wpl-task.md"
  labels_file "$tmp/wpl-task-labels.json" task wp:wp-ok
  write_pinned_issue "$tmp/wpl-task.md" "$tmp/wpl-task-labels.json" \
    "$tmp/wpl-task-claim.json" 9301 "2026-12-27T00:00:00Z"
  rc=0
  out=$(BOARD_CLAIM_ISSUE_JSON="$(cat "$tmp/wpl-task-claim.json")" \
    BOARD_LANE_COUNT_JSON='{"count":0,"cap":50,"lanes":[]}' \
    BOARD_OPEN_UNITS_JSON='[]' \
    $B --repo nonagenticai/conveyor --claim-check 9301 \
    --tranche-table "$snap/msp.json" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'may not own a branch or PR'* ]]; then
    wpl3=0
    bad "WPL.3 a task claim was not refused (rc=$rc): $out"
  fi
  labels_file "$tmp/wpl-task-nowp.json" task
  write_pinned_issue "$tmp/wpl-task.md" "$tmp/wpl-task-nowp.json" \
    "$tmp/wpl-task-nowp-claim.json" 9302 "2026-12-27T00:00:00Z"
  rc=0
  out=$(BOARD_CLAIM_ISSUE_JSON="$(cat "$tmp/wpl-task-nowp-claim.json")" \
    BOARD_LANE_COUNT_JSON='{"count":0,"cap":50,"lanes":[]}' \
    BOARD_OPEN_UNITS_JSON='[]' \
    $B --repo nonagenticai/conveyor --claim-check 9302 \
    --tranche-table "$snap/msp.json" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'must carry a `wp:<uuid>` label'* ]]; then
    wpl3=0
    bad "WPL.3 a task issue without wp:<uuid> was not refused (rc=$rc): $out"
  fi
  # A task is the ADR 0043 structure whatever its creation date: created 2026-12-26 it still
  # may not own a branch or PR (tasks are never grandfathered as legacy units).
  write_pinned_issue "$tmp/wpl-task.md" "$tmp/wpl-task-labels.json" \
    "$tmp/wpl-task-old-claim.json" 9303 "2026-12-26T23:00:00Z"
  rc=0
  out=$(BOARD_CLAIM_ISSUE_JSON="$(cat "$tmp/wpl-task-old-claim.json")" \
    BOARD_LANE_COUNT_JSON='{"count":0,"cap":50,"lanes":[]}' \
    BOARD_OPEN_UNITS_JSON='[]' \
    $B --repo nonagenticai/conveyor --claim-check 9303 \
    --tranche-table "$snap/msp.json" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'may not own a branch or PR'* ]]; then
    wpl3=0
    bad "WPL.3 a task issue created 2026-12-26 was not refused at claim (rc=$rc): $out"
  fi
  # Forward-only: an in-baseline issue created 2026-12-26 without work-package identity is
  # grandfathered (the in-sequence fixture: tranche 2 is the one authorised active tranche).
  write_lineage_claim_body 2 "$tmp/wpl-claim0.md"
  labels_file "$tmp/wpl-old.json" unit T1
  rc=0
  out=$($B --contract-body "$tmp/wpl-claim0.md" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/wpl-old.json" \
    --issue-created 2026-12-26 --json 2>&1) || rc=$?
  # The sequencing gate (in force: tranche 2 is the one authorised active tranche) still
  # requires a wp:<uuid> binding; the lineage gate grandfathers the pre-2026-12-27 issue,
  # so no `no work-package identity` gap is reported.
  if [ "$rc" -ne 1 ] || [[ "$out" == *'no work-package identity'* ]] \
     || [[ "$out" != *'wp:<uuid>'* ]]; then
    wpl3=0
    bad "WPL.3 a pre-2026-12-27 issue was reddened by the lineage gate (rc=$rc): $out"
  fi
  rc=0
  out=$($B --contract-body "$tmp/wpl-claim0.md" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/wpl-old.json" \
    --issue-created 2026-12-27 --json 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'no work-package identity'* ]]; then
    wpl3=0
    bad "WPL.3 the 2026-12-27 boundary did not enforce lineage (rc=$rc): $out"
  fi
  [ "$wpl3" -eq 1 ] && ok "WPL.3 a task claim is refused (with or without wp:<uuid>), pre-2026-12-27 issues are grandfathered and the 2026-12-27 boundary enforces"
fi

# ---------------------------------------------------------------- shared PR fixtures for WPL.4-6
write_lineage_issue_body "$tmp/wpl-issue.md"
write_lineage_pr_body "$tmp/wpl-pr.md"
lineage_tree "$tmp/wpl-tree"
printf '[]\n' >"$tmp/wpl-prs-empty.json"
labels_file "$tmp/wpl-p-labels-task.json" task T1 wp:wp-ok
labels_file "$tmp/wpl-p-labels-anchor.json" work-package T1 wp:wp-ok
labels_file "$tmp/wpl-p-labels-other.json" work-package T1 wp:wp-other
cat >"$tmp/wpl-p-task.json" <<'JSON'
{"number": 4501, "head_ref": "issue/1233-task-slice", "created_at": "2026-12-27T10:00:00Z", "labels": [], "state": "OPEN"}
JSON
cat >"$tmp/wpl-p-anchor.json" <<'JSON'
{"number": 4502, "head_ref": "issue/1233-anchor", "created_at": "2026-12-27T10:00:00Z", "labels": [], "state": "OPEN"}
JSON
cat >"$tmp/wpl-p-legacy.json" <<'JSON'
{"number": 4503, "head_ref": "issue/1233-legacy", "created_at": "2026-12-26T23:59:59Z", "labels": [], "state": "OPEN"}
JSON
cat >"$tmp/wpl-p-boundary.json" <<'JSON'
{"number": 4504, "head_ref": "issue/1233-boundary", "created_at": "2026-12-27T00:00:00Z", "labels": [], "state": "OPEN"}
JSON
cat >"$tmp/wpl-prs-duplicate.json" <<'JSON'
[{"number": 4505, "head_ref": "wp/T1-11111111-second", "state": "OPEN", "labels": ["wp:wp-ok"], "body": ""}]
JSON
cat >"$tmp/wpl-p-project.json" <<'JSON'
{"number": 4509, "head_ref": "project/T1", "created_at": "2026-12-27T10:00:00Z", "labels": [], "state": "OPEN"}
JSON
cat >"$tmp/wpl-prs-anchor-sibling.json" <<'JSON'
[{"number": 4511, "head_ref": "issue/1234-anchor", "state": "OPEN", "labels": ["wp:wp-dep"], "body": ""}]
JSON
cat >"$tmp/wpl-prs-project-sibling.json" <<'JSON'
[{"number": 4506, "head_ref": "wp/T1-22222222-dep", "state": "OPEN", "labels": ["wp:wp-dep"], "body": ""}]
JSON
cat >"$tmp/wpl-prs-project-other.json" <<'JSON'
[{"number": 4507, "head_ref": "wp/T0-77777777-other", "state": "OPEN", "labels": ["wp:wp-other"], "body": ""}]
JSON
cat >"$tmp/wpl-prs-project-head.json" <<'JSON'
[{"number": 4508, "head_ref": "project/T1", "state": "OPEN", "labels": [], "body": ""}]
JSON
cat >"$tmp/wpl-prs-project-self.json" <<'JSON'
[{"number": 4510, "head_ref": "project/T1", "state": "OPEN", "labels": [], "body": ""}]
JSON

# ---------------------------------------------------------------- WPL.4
if wants WPL.4; then
  wpl4=1
  run_pr_contract "$tmp/wpl-o4" "$tmp/wpl-p-task.json" "$tmp/wpl-prs-empty.json" \
    "$tmp/wpl-p-labels-task.json" 2026-12-27
  if [ "$RC" -ne 1 ] || ! grep -Fq 'task_pr_forbidden' "$tmp/wpl-o4"; then
    wpl4=0
    bad "WPL.4 a task-owned PR was not refused (rc=$RC): $(head -c 500 "$tmp/wpl-o4")"
  fi
  [ "$wpl4" -eq 1 ] && ok "WPL.4 a task-owned PR is refused task_pr_forbidden"
fi

# ---------------------------------------------------------------- WPL.5
if wants WPL.5; then
  wpl5=1
  run_pr_contract "$tmp/wpl-o5" "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-duplicate.json" \
    "$tmp/wpl-p-labels-anchor.json" 2026-12-27
  if [ "$RC" -ne 1 ] || ! grep -Fq 'duplicate_work_package_pr' "$tmp/wpl-o5"; then
    wpl5=0
    bad "WPL.5 a second open PR for the same work package was not refused (rc=$RC): $(head -c 500 "$tmp/wpl-o5")"
  fi
  # A project has one PR (ADR 0044). A sibling work package of the same
  # project, a project/<KEY> PR of the same project and a current project/<KEY> PR duplicated
  # are refused; a PR of another project is not.
  run_pr_contract "$tmp/wpl-o5sibling" "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-project-sibling.json" \
    "$tmp/wpl-p-labels-anchor.json" 2026-12-27
  if [ "$RC" -ne 1 ] || ! grep -Fq 'duplicate_work_package_pr' "$tmp/wpl-o5sibling"; then
    wpl5=0
    bad "WPL.5 a second open PR for the same project was not refused (rc=$RC): $(head -c 500 "$tmp/wpl-o5sibling")"
  fi
  run_pr_contract "$tmp/wpl-o5projhead" "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-project-head.json" \
    "$tmp/wpl-p-labels-anchor.json" 2026-12-27
  if [ "$RC" -ne 1 ] || ! grep -Fq 'duplicate_work_package_pr' "$tmp/wpl-o5projhead"; then
    wpl5=0
    bad "WPL.5 a work-package PR where the project has its PR was not refused (rc=$RC): $(head -c 500 "$tmp/wpl-o5projhead")"
  fi
  run_pr_contract "$tmp/wpl-o5proj" "$tmp/wpl-p-project.json" "$tmp/wpl-prs-project-self.json" \
    "$tmp/wpl-p-labels-anchor.json" 2026-12-27
  if [ "$RC" -ne 1 ] || ! grep -Fq 'duplicate_work_package_pr' "$tmp/wpl-o5proj"; then
    wpl5=0
    bad "WPL.5 a second project/<KEY> PR was not refused (rc=$RC): $(head -c 500 "$tmp/wpl-o5proj")"
  fi
  run_pr_contract "$tmp/wpl-o5projok" "$tmp/wpl-p-project.json" "$tmp/wpl-prs-empty.json" \
    "$tmp/wpl-p-labels-anchor.json" 2026-12-27
  if [ "$RC" -ne 0 ] || ! grep -Fq 'the PR carries the delivery contract for issue #1233' "$tmp/wpl-o5projok"; then
    wpl5=0
    bad "WPL.5 a first project/<KEY> PR was refused (rc=$RC): $(head -c 500 "$tmp/wpl-o5projok")"
  fi
  run_pr_contract "$tmp/wpl-o5otherproj" "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-project-other.json" \
    "$tmp/wpl-p-labels-anchor.json" 2026-12-27
  if [ "$RC" -ne 0 ] || ! grep -Fq 'the PR carries the delivery contract for issue #1233' "$tmp/wpl-o5otherproj"; then
    wpl5=0
    bad "WPL.5 a PR of another project was refused (rc=$RC): $(head -c 500 "$tmp/wpl-o5otherproj")"
  fi
  # Transitional anchor lanes of one project are accepted side by side until the project PR
  # path is wired.
  run_pr_contract "$tmp/wpl-o5anchors" "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-anchor-sibling.json" \
    "$tmp/wpl-p-labels-anchor.json" 2026-12-27
  if [ "$RC" -ne 0 ] || ! grep -Fq 'the PR carries the delivery contract for issue #1233' "$tmp/wpl-o5anchors"; then
    wpl5=0
    bad "WPL.5 a transitional anchor sibling was refused (rc=$RC): $(head -c 500 "$tmp/wpl-o5anchors")"
  fi
  # T0 is both a project key and the tranche-0 label: a bare T<n> label is the tranche label
  # on a unit issue and must not key a project.
  if ! python3 -I - <<'PY'
import sys
sys.path.insert(0, "scripts/ci")
import work_package_lineage as lineage

record = {"projects": [{"id": "p0", "key": "T0"}, {"id": "pr", "key": "REMED"}], "wbs_nodes": []}
assert lineage.project_keys_of_labels(["unit", "T0", "REMED"], record) == ["REMED"]
assert lineage.project_keys_of_labels(["work-package", "T0", "wp:x"], record) == ["T0"]
assert lineage.project_keys_of_labels(["unit", "T0"], record) == []
assert lineage.project_keys_of_labels(["project:T0"], record) == ["T0"]

# #4833: sibling issue/ task PRs sharing a wp: label are not duplicate work-package PRs;
# an explicit work-package anchor still owns its wp delivery PR.
wp = "11111111-2222-4333-8444-555500000001"
cur = {"number": 1, "head_ref": "issue/4810-task-slice", "state": "OPEN",
       "labels": [f"wp:{wp}"], "body": "Closes #4810"}
other = {"number": 2, "head_ref": "issue/4777-other-slice", "state": "OPEN",
         "labels": [f"wp:{wp}"], "body": "Closes #4777"}
plain_issues = [{"number": 4810, "labels": ["unit", f"wp:{wp}"]},
                {"number": 4777, "labels": ["unit", f"wp:{wp}"]}]
gaps = lineage.multiplicity_gaps({"wp_id": wp}, cur, plain_issues, [other], None, None)
assert not [g for g in gaps if g.code == "duplicate_work_package_pr"], gaps
anchor_issues = [{"number": 4810, "labels": ["work-package", f"wp:{wp}"]}]
wp_other = {"number": 3, "head_ref": "wp/T1-11111111-deliver", "state": "OPEN",
            "labels": [f"wp:{wp}"], "body": ""}
gaps = lineage.multiplicity_gaps({"wp_id": wp}, cur, anchor_issues, [wp_other], None, None)
assert [g for g in gaps if g.code == "duplicate_work_package_pr"], gaps
PY
  then
    wpl5=0
    bad "WPL.5 a tranche label T<n> on a unit issue keyed a project or sibling issue PRs collided on a shared wp label"
  fi
  [ "$wpl5" -eq 1 ] && ok "WPL.5 a second open PR for the same work package or the same project is refused duplicate_work_package_pr; a lone project PR, another project's PR and two transitional anchor lanes are accepted; a tranche label T<n> is not keyed as a project"
fi

# ---------------------------------------------------------------- WPL.6
if wants WPL.6; then
  wpl6=1
  # In-flight PR created before 2026-12-27T00:00:00Z: grandfathered, even with a task label.
  run_pr_contract "$tmp/wpl-o6legacy" "$tmp/wpl-p-legacy.json" "$tmp/wpl-prs-empty.json" \
    "$tmp/wpl-p-labels-task.json" 2026-12-26
  if [ "$RC" -ne 0 ] || ! grep -Fq 'the PR carries the delivery contract' "$tmp/wpl-o6legacy"; then
    wpl6=0
    bad "WPL.6 a pre-2026-12-27 PR was not grandfathered (rc=$RC): $(head -c 500 "$tmp/wpl-o6legacy")"
  fi
  # The same task PR created exactly at 2026-12-27T00:00:00Z is enforced.
  run_pr_contract "$tmp/wpl-o6boundary" "$tmp/wpl-p-boundary.json" "$tmp/wpl-prs-empty.json" \
    "$tmp/wpl-p-labels-task.json" 2026-12-27
  if [ "$RC" -ne 1 ] || ! grep -Fq 'task_pr_forbidden' "$tmp/wpl-o6boundary"; then
    wpl6=0
    bad "WPL.6 the 2026-12-27T00:00:00Z boundary did not enforce lineage (rc=$RC): $(head -c 500 "$tmp/wpl-o6boundary")"
  fi
  # A new PR whose WP is in the active tranche's accepted scope baseline is accepted.
  run_pr_contract "$tmp/wpl-o6ok" "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-empty.json" \
    "$tmp/wpl-p-labels-anchor.json" 2026-12-27
  if [ "$RC" -ne 0 ] || ! grep -Fq 'the PR carries the delivery contract for issue #1233' "$tmp/wpl-o6ok"; then
    wpl6=0
    bad "WPL.6 an in-baseline work-package PR was refused (rc=$RC): $(head -c 500 "$tmp/wpl-o6ok")"
  fi
  # A WP outside the accepted scope baseline is still refused by sequencing.
  run_pr_contract "$tmp/wpl-o6other" "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-empty.json" \
    "$tmp/wpl-p-labels-other.json" 2026-12-27
  if [ "$RC" -ne 1 ] || ! grep -Fq 'unit_unsequenced' "$tmp/wpl-o6other"; then
    wpl6=0
    bad "WPL.6 an out-of-baseline work-package PR was not refused (rc=$RC): $(head -c 500 "$tmp/wpl-o6other")"
  fi
  # A work-package anchor is not a unit issue: its body carries no story/Gherkin/INVEST/DoD
  # (design G2) and the work-package PR carries the four artefacts itself. A WP PR that names
  # the anchor is accepted; one missing the PR-body artefacts is still refused.
  write_anchor_issue_body 2 "$tmp/wpl-anchor-issue.md"
  run_pr_contract_bodies "$tmp/wpl-o6anchor" "$tmp/wpl-pr.md" "$tmp/wpl-anchor-issue.md" \
    "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-empty.json" "$tmp/wpl-p-labels-anchor.json" 2026-12-26
  if [ "$RC" -ne 0 ] || ! grep -Fq 'the PR carries the delivery contract for issue #1233' "$tmp/wpl-o6anchor"; then
    wpl6=0
    bad "WPL.6 a work-package PR closing a real anchor body was refused (rc=$RC): $(head -c 500 "$tmp/wpl-o6anchor")"
  fi
  cat >"$tmp/wpl-pr-bare.md" <<'EOF'
Closes #1233

## Programme

| Field | Value |
|---|---|
| Project | `T1` |
| Tranche | `2` |
| Work package | `wp:wp-ok` |
EOF
  run_pr_contract_bodies "$tmp/wpl-o6bare" "$tmp/wpl-pr-bare.md" "$tmp/wpl-anchor-issue.md" \
    "$tmp/wpl-p-anchor.json" "$tmp/wpl-prs-empty.json" "$tmp/wpl-p-labels-anchor.json" 2026-12-26
  if [ "$RC" -ne 1 ] || ! grep -Fq '`User story` section' "$tmp/wpl-o6bare"; then
    wpl6=0
    bad "WPL.6 a work-package PR missing the PR-body artefacts was not refused (rc=$RC): $(head -c 500 "$tmp/wpl-o6bare")"
  fi
  [ "$wpl6" -eq 1 ] && ok "WPL.6 a pre-2026-12-27 PR is grandfathered; the boundary is enforced; an in-baseline WP PR is accepted and an out-of-baseline one refused"
fi

# ---------------------------------------------------------------- WPL.7
if wants WPL.7; then
  wpl7=1
  python3 - "$tmp/wpl-record.json" "$WPL_UUID" <<'PY'
import json
import sys

out, wp = sys.argv[1], sys.argv[2]
json.dump(
    {
        "tranches": [
            {"id": "t2", "number": 2, "state": "authorised",
             "authorised_at": "2026-12-21T00:00:00+00:00",
             "authorisation_review_id": "rev2"}
        ],
        "tranche_reviews": [
            {"id": "rev2", "tranche_id": "t2", "decision": "continue",
             "reviewed_at": "2026-12-20T00:00:00+00:00",
             "evidence": {"baselines": {}, "benefit_status": {}, "risk_register": {}}}
        ],
        "projects": [
            {"id": "p1", "key": "T1", "name": "Lineage project", "status": "active",
             "meta": {"tranche": 2}}
        ],
        "wbs_nodes": [
            {"id": wp, "project_id": "p1", "kind": "work_package",
             "title": "Lineage WP", "status": "open"}
        ],
        "project_baselines": [
            {"id": "b1", "project_id": "p1", "kind": "scope",
             "approved_by": "approver", "taken_by": "taker",
             "taken_at": "2026-12-21T00:00:00+00:00",
             "snapshot": {"frozen": True, "wbs": [{"id": wp}]}}
        ],
        "wbs_dependencies": [],
    },
    open(out, "w", encoding="utf-8"),
)
PY
  rc=0
  out=$($B --repo fixture/repo --branch-claim "wp/T1-11111111-lineage" \
    --tranche-table "$tmp/wpl-record.json" --sequencing-table "$tmp/wpl-record.json" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *"$WPL_UUID"* ]] || [[ "$out" != *'ready'* ]]; then
    wpl7=0
    bad "WPL.7 an in-baseline wp branch claim was not accepted (rc=$rc): $out"
  fi
  rc=0
  out=$($B --repo fixture/repo --branch-claim "wp/T1-deadbeef-lineage" \
    --tranche-table "$tmp/wpl-record.json" --sequencing-table "$tmp/wpl-record.json" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'names no unique WBS work_package node'* ]]; then
    wpl7=0
    bad "WPL.7 a wp branch naming no WBS node was not refused (rc=$rc): $out"
  fi
  write_lineage_claim_body 2 "$tmp/wpl-claim2.md"
  if ! python3 -I - "$tmp/wpl-record.json" "$tmp/wpl-claim2.md" "$WPL_UUID" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import board
import sequencing

record_path, claim_path, wp = sys.argv[1:4]
table, error = sequencing.load_sequencing_table(record_path)
assert error is None, error
ids = sequencing.wp_ids_from_labels_and_branch(
    ["unit", "T1"], "wp/T1-11111111-lineage", table
)
assert ids == [wp], ids
tranche = board.tranche_context(record_path)
raw = {
    "number": 9401,
    "labels": [{"name": "unit"}, {"name": "T1"}],
    "createdAt": "2026-12-27T00:00:00Z",
    "body": open(claim_path, encoding="utf-8").read(),
}
code, gaps, _message = board.readiness_verdict(
    "fixture/repo",
    raw,
    tranche=tranche,
    sequencing={
        "sequencing_table": table,
        "sequencing_source": record_path,
        "sequencing_error": None,
    },
    branch_ref="wp/T1-11111111-lineage",
)
assert code == 0, (code, gaps)
PY
  then
    wpl7=0
    bad "WPL.7 the branch slug and anchor labels did not resolve the same work package in readiness"
  fi
  # @verify=WPID.9 the branch short form is not an identity.
  if ! python3 -I - "$tmp/wpl-record.json" "$WPL_UUID" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import pr_contract
import sequencing

path, first = sys.argv[1:3]
record = json.load(open(path, encoding="utf-8"))
second = "22222222-2222-4222-8222-" + "1111" + first[-8:]
branch = f"wp/T1-{first[-8:]}-lineage"
others = [{"number": 2, "head_ref": "issue/2-x", "state": "OPEN", "labels": [f"wp:{first}"], "body": ""}]


def gaps(labels, table, body=""):
    pr = {"number": 1, "head_ref": branch, "state": "OPEN", "labels": [], "body": body}
    return pr_contract.lineage_pr_gaps(labels, 1, pr, table, others)


# The record does not hold the second work package yet: the branch start fits the first only.
labels = ["work-package", "T1", f"wp:{second}"]
assert sequencing.wp_ids_from_labels_and_branch(labels, branch, record) == [second]
assert not any(f"work package {first}" in gap for gap in gaps(labels, record)), gaps(labels, record)
# The body names it, as acceptance requires; a label on the anchor issue alone is not enough.
assert any("work_package_id_missing" in gap for gap in gaps(labels, record)), gaps(labels, record)
row = f"| Work package | `wp:{second}` |"
named = gaps(labels, record, f"## Programme\n\n| Field | Value |\n|---|---|\n{row}")
assert not any("work_package_id_missing" in gap for gap in named), named
# A mention does not name it.
mentioned = gaps(labels, record, f"This builds on `wp:{second}`.\n\n> {row}")
assert any("work_package_id_missing" in gap for gap in mentioned), mentioned
# No full id at all: refused, never linked to the one that fits.
unnamed = gaps(["work-package", "T1"], record)
assert any("work_package_id_missing" in gap and first in gap for gap in unnamed), unnamed
# Two fit: both are named, neither is chosen.
record["wbs_nodes"].append(dict(record["wbs_nodes"][0], id=second))
assert sequencing.branch_work_package(branch, record)["wp_id"] is None
unnamed = gaps(["work-package", "T1"], record)
assert any(first in gap and second in gap for gap in unnamed), unnamed
# A project the record does not hold has no candidates.
assert sequencing.branch_work_package(f"wp/NONE-{first[-8:]}-x", record)["candidates"] == []
PY
  then
    wpl7=0
    bad "WPID.9 the branch start stood in for a full id"
  fi
  [ "$wpl7" -eq 1 ] && ok "WPL.7 the wp/<project-key>-<wp8>-<slug> branch slug and anchor labels resolve the same WBS work package; an in-baseline wp branch is accepted and an unknown wp8 refused"
fi

# ---------------------------------------------------------------- WPL.8
if wants WPL.8; then
  wpl8=1
  if ! python3 -I - <<'PY'
import json
import sys

rules = json.load(open("governance/conformance.json", encoding="utf-8"))["rules"]
coverage = json.load(open("governance/standards-coverage.json", encoding="utf-8"))["entries"]
for rule in ("duplicate_work_package_pr", "task_pr_forbidden", "work_package_pr_missing"):
    assert rule in rules, f"missing conformance rule {rule}"
    assert rule in coverage, f"missing standards coverage entry {rule}"
sys.exit(0)
PY
  then
    wpl8=0; bad "WPL.8 a lineage drift rule or coverage entry is missing"
  fi
  [ "$wpl8" -eq 1 ] && ok "WPL.8 the three work-package lineage drift rules are declared in the conformance standard and its coverage register"
fi

# ---------------------------------------------------------------- WPL.9
if wants WPL.9; then
  wpl9=1
  if ! grep -Fq 'job_fixture work_package_lineage scripts/ci/tests/work_package_lineage.sh' scripts/ci/early-gate.sh; then
    wpl9=0; bad "WPL.9 the early gate does not run scripts/ci/tests/work_package_lineage.sh"
  fi
  if ! grep -q '^    work_package_lineage)' scripts/ci/early-gate.sh; then
    wpl9=0; bad "WPL.9 the early gate does not path-gate the work_package_lineage fixture"
  fi
  if ! grep -Fq 'work_package_lineage.sh' docs/plans/work-package-pr-lineage.md; then
    wpl9=0; bad "WPL.9 the design does not name the work_package_lineage harness wiring"
  fi
  if ! grep -Fq 'job_fixture_optional project_board scripts/ci/tests/project_board.sh' scripts/ci/early-gate.sh; then
    wpl9=0; bad "WPL.9 the early gate does not wire the guarded project_board fixture"
  fi
  rc=0
  eg_out=$(bash scripts/ci/early-gate.sh --self-test 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$eg_out" != *'early-gate self-test: OK'* ]]; then
    wpl9=0; bad "WPL.9 the early-gate self-test failed (rc=$rc): $(printf '%s' "$eg_out" | tail -3)"
  fi
  [ "$wpl9" -eq 1 ] && ok "WPL.9 the early gate lists, path-gates and runs the lineage fixture; its self-test passes and the gate-level WPL.1-WPL.8 rules are wired"
fi

if [ "$fail" -eq 0 ]; then
  exit 0
fi
exit 1
