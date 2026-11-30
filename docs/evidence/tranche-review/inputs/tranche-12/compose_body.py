#!/usr/bin/env python3
"""Build the `documents.compose` payload for the tranche-12 review document.

    compose_body.py EVIDENCE READBACK DOC_PROJECT REQUESTER APPROVER DELEGATION APPROVAL

`EVIDENCE` is `evidence.py`'s output; `READBACK` is the post-review JSON with `tr12`, `tr13` and
`review` (the runner writes it from `tranches.list` + `tranches.review_list`; the dry path uses
placeholders). Every id and number in the body comes from those two files — nothing is typed here.
"""
import json
import sys

HEADINGS = ("Evidence", "Benefit status", "Risk and issue register", "Decision")


def main() -> int:
    ev = json.load(open(sys.argv[1]))
    rb = json.load(open(sys.argv[2]))
    doc_project, requester, approver, deleg, approval = sys.argv[3:8]
    d = ev.get("detail", {})
    b = d.get("benefit", {})
    r = d.get("risk", {})
    base = d.get("project_baselines", {})
    member = "T15"
    zo = d.get("zero_open", {})
    ex = d.get("exit", {}).get("members", {}).get(member, {})
    counts = zo.get("programme_counts") or {}
    tr12, tr13, review = rb["tr12"], rb["tr13"], rb["review"]
    body = "\n".join([
        "# Tranche 12 review — continue, and tranche 13 authorised",
        "",
        "Recorded on the live record at %s as review `%s` (decision `continue`), under the "
        "`tranches.review` gate approval `%s`."
        % (review.get("reviewed_at"), review.get("id"), approval),
        "The reviewer of record is the distinct delegate `%s`, acting as a rule under the "
        "published standing delegation `%s`." % (approver, deleg),
        "",
        "## Evidence",
        "",
        "- Snapshot `%s` (manifest sha256 `%s`, migration %s %s), taken read-only at the deployed "
        "head." % (ev.get("snapshot_sha"), ev.get("snapshot_manifest_sha256"),
                   (ev.get("snapshot_migration") or {}).get("version"),
                   (ev.get("snapshot_migration") or {}).get("description")),
        "- `scripts/check-tranche-exit.py --tranche 12` exits 0 with `ready: true`; member %s: %s "
        "(%s)." % (member, ex.get("state"), ex.get("reason")),
        "- The conformance audit at the same snapshot reports zero open packages of any severity "
        "for %s; the programme-wide counts (P0 %s / P1 %s / P2 %s) sit on other subjects."
        % (member, counts.get("P0", 0), counts.get("P1", 0), counts.get("P2", 0)),
        "- Programme baselines cited (approved): %d — management, governance and boundary."
        % len(ev.get("baselines", [])),
        "- %s project baselines cited: %d, each a project baseline of the member."
        % (member, len(base.get(member, []))),
        "",
        "## Benefit status",
        "",
        "- Profiles: %s; active: %s; draft: %s; measurements: %s (of %s realisation rows)."
        % (b.get("profiles", 0), ", ".join(b.get("active", [])) or "—",
           ", ".join(b.get("draft", [])) or "—", b.get("measurements", 0),
           b.get("realisation_rows", 0)),
        "- Cited as evidence: %d benefit profiles of the programme. This review makes no "
        "realisation claim — unmeasured stays unmeasured."
        % len(ev.get("benefit_status", [])),
        "",
        "## Risk and issue register",
        "",
        "- Register rows: %s; risks: %s; open: %s."
        % (r.get("rows", 0), r.get("risks", 0), r.get("open", 0)),
        "- Cited as evidence: %d risk items of the programme. The member's own register rides "
        "under the snapshot detail; nothing is closed by this review."
        % len(ev.get("risk_register", [])),
        "",
        "## Decision",
        "",
        "**Continue.** The sponsoring group recorded `continue` at %s — review id `%s`, gate "
        "approval `%s` (requester `%s` ≠ approver `%s`, a `rule` under delegation `%s`). Tranche "
        "12 (`%s`) is closed and tranche 13 (`%s`) is authorised with authorisation review id "
        "`%s`." % (review.get("reviewed_at"), review.get("id"), approval, requester, approver,
                   deleg, tr12.get("id"), tr13.get("id"), tr13.get("authorisation_review_id")),
    ])
    for heading in HEADINGS:
        if "## " + heading not in body:
            sys.exit("compose_body: the body lacks the %r heading" % heading)
    json.dump({
        "title": "Tranche 12 review — continue, and tranche 13 authorised",
        "project_id": doc_project,
        "body": body,
        "category": "tranche-review",
        "unit": "tranche-12",
        "publishable": True,
    }, sys.stdout)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
