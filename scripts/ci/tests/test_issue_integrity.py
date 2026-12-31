#!/usr/bin/env python3
"""Offline fixture matrix for the issue integrity gate (`scripts/ci/issue_integrity.py`).

Covers the owner decisions of 2026-12-22:
- closure classification: merged PR, adoption/record/supersede/decision evidence, unknown,
  NOT_PLANNED dispositions, post-contract DoD gaps, rollup/non-unit ignored;
- hierarchy binding: project key, tranche equality, wp:<uuid> validation, milestone;
- forward-only exemption for older issues;
- idempotent marker comments;
- `--reopen-premature` dry-run vs apply with an injected gh runner and second-run idempotence;
- CLI offline fixture runs;
- static workflow contract (permissions, triggers, env usage, no interpolation).
No network, no clock. Run with `python3 -I scripts/ci/tests/test_issue_integrity.py`.
"""

from __future__ import annotations

import datetime as dt
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCRIPTS = ROOT / "scripts" / "ci"
sys.path.insert(0, str(SCRIPTS))
import issue_integrity as ii  # noqa: E402
import issue_contract  # noqa: E402

failures: list[str] = []


def check(condition: bool, message: str) -> None:
    if condition:
        print(f"ok: {message}")
    else:
        failures.append(message)
        print(f"FAIL: {message}", file=sys.stderr)


def contract_body(*, include_dod: bool = True, include_story: bool = True) -> str:
    story = (
        "## User story\n"
        "As a delivery session, I want the gate to check the closure, so that the record is honest.\n\n"
        if include_story
        else ""
    )
    dod = (
        "## Definition of done\n\n"
        "| Acceptance scenario | Evidence at completion | Verify: |\n"
        "|---|---|---|\n"
        "| P1.1 | `python3 scripts/ci/issue_integrity.py --self-test` passed at PR head | "
        "`python3 scripts/ci/issue_integrity.py --self-test` |\n\n"
        if include_dod
        else ""
    )
    return (
        "## Goal\nOne outcome.\n\n"
        "## Programme\n\n"
        "| Field | Value |\n|---|---|\n"
        "| Tranche | 1 |\n"
        "| Brief | `docs/plans/03-DELIVERY.md` |\n"
        "| ADM phase/plateau | none (no architecture change) |\n"
        "| Benefits | enabling |\n\n"
        "## References\n| Kind | Reference | Resolves at |\n|---|---|---|\n"
        "| Spec | `docs/plans/03-DELIVERY.md` | main@abc1234 |\n\n"
        "## Baseline\n- Code: `main@abc1234`, measured 2026-12-10\n\n"
        f"{story}"
        "## Parts and acceptance criteria\n\n"
        "### P1 — the part\n\n"
        "@verify=P1.1\n"
        "Scenario: the gate classifies a closure\n"
        "  Given a closed unit issue\n"
        "  When the gate runs\n"
        "  Then the verdict is recorded\n"
        "Verify: `python3 scripts/ci/issue_integrity.py --self-test`\n\n"
        "## Dependencies\n| Relation | Issue | Why | State |\n|---|---|---|---|\n"
        "| related | #1 | context | open |\n\n"
        "## Definition of ready\n"
        "- [x] **Independent** — lands without another unit's files\n"
        "- [x] **Negotiable** — the verdict shape is fixed; implementation at delivery\n"
        "- [x] **Valuable** — removes the premature-closure gap\n"
        "- [x] **Estimable** — baseline main@abc1234 and the files named\n"
        "- [x] **Small** — one issue and one PR; five files named in References\n"
        "- [x] **Testable** — P1.1 runs the self-test\n\n"
        f"{dod}"
    )


def issue(number: int, **overrides):
    node = {
        "number": number,
        "title": f"unit: issue {number}",
        "body": "## Goal\nx\n",
        "state": "CLOSED",
        "stateReason": "COMPLETED",
        "createdAt": "2026-11-10T00:00:00Z",
        "closedAt": "2026-12-21T00:00:00Z",
        "labels": [{"name": "unit"}],
        "comments": [],
    }
    node.update(overrides)
    return node


# ---------------------------------------------------------------- closure classification


def test_closure_matrix() -> None:
    # Non-unit and rollup are never touched.
    for labels in (["programme"], ["rollup"], ["unit", "rollup"]):
        result = ii.classify_closure(issue(1, labels=[{"name": n} for n in labels]))
        check(
            result["valid"] and result["class"] == "not_unit",
            f"non-unit labels {labels} ignored",
        )

    # Completed + merged closing PR (body keyword).
    merged = ii.classify_closure(
        issue(10),
        [{"number": 90, "body": "Fixes #10", "merged": True, "state": "MERGED"}],
    )
    check(
        merged["valid"] and merged["class"] == "merged_pr",
        "completed with a merged Closes/Fixes PR is valid",
    )
    # Merged closedByPullRequestsReferences entry.
    refs = ii.classify_closure(
        issue(11, closedByPullRequestsReferences=[{"number": 91, "state": "MERGED", "merged": True}])
    )
    check(
        refs["valid"] and refs["class"] == "merged_pr",
        "completed with a merged closedByPullRequestsReferences is valid",
    )
    # Unmerged closing ref is not merged evidence.
    unmerged = ii.classify_closure(
        issue(12, closedByPullRequestsReferences=[{"number": 92, "state": "CLOSED", "merged": False}])
    )
    check(
        not unmerged["valid"] and unmerged["class"] == "unknown",
        "unmerged closing PR is not completion evidence",
    )

    # Completed no PR + recorded completion classes (pre-contract issues).
    adopted = ii.classify_closure(
        issue(20),
        adopted={"adopted": {"70": {"issue": 20, "merged": "abc1234"}}},
    )
    check(adopted["valid"] and adopted["class"] == "adopted", "adopted.json record is valid")
    record = ii.classify_closure(issue(21, title="record: a recorded act"))
    check(record["valid"] and record["class"] == "record", "record title is valid completion evidence")
    supersede = ii.classify_closure(
        issue(22, comments=[{"body": "Closed as superseded by #23."}])
    )
    check(
        supersede["valid"] and supersede["class"] == "supersede",
        "recorded supersede text is valid completion evidence",
    )
    supersede_record = ii.classify_closure(
        issue(24), superseded={24: {"by": "nonagenticai/conveyor#25", "reason": "historical"}}
    )
    check(
        supersede_record["valid"] and supersede_record["class"] == "supersede",
        "superseded.json entry is valid completion evidence",
    )
    decision = ii.classify_closure(
        issue(25, comments=[{"body": "<!-- decision --> owner decision recorded"}])
    )
    check(decision["valid"] and decision["class"] == "decision", "decision marker is valid evidence")

    # Completed no PR + unknown -> premature.
    unknown = ii.classify_closure(issue(30))
    check(
        not unknown["valid"] and unknown["class"] == "unknown",
        "completed with no evidence is premature unknown",
    )

    # Post-contract completed merged but DoD missing -> premature contract_incomplete.
    missing_dod = ii.classify_closure(
        issue(
            40,
            createdAt="2026-12-10T00:00:00Z",
            body=contract_body(include_dod=False),
        ),
        [{"number": 140, "body": "Closes #40", "merged": True, "state": "MERGED"}],
    )
    check(
        not missing_dod["valid"] and missing_dod["class"] == "contract_incomplete",
        "post-contract merged delivery missing the DoD is premature",
    )
    check(
        any("Definition of done" in gap for gap in missing_dod["reasons"]),
        "contract_incomplete reasons name the missing DoD",
    )
    # Same issue with the complete contract passes.
    full_body = contract_body()
    check(
        issue_contract.contract_gaps(
            full_body,
            require_invest=True,
            require_story=True,
            require_evidence=True,
            require_routes=True,
            require_produced_gates=True,
            strict_programme_values=False,
        )
        == [],
        "synthetic full contract body has no contract gaps",
    )
    complete = ii.classify_closure(
        issue(
            41,
            createdAt="2026-12-20T00:00:00Z",
            body=full_body,
        ),
        [{"number": 141, "body": "Closes #41", "merged": True, "state": "MERGED"}],
    )
    check(
        complete["valid"] and complete["class"] == "merged_pr",
        "post-contract merged delivery with a complete DoD is valid",
    )
    # Pre-2026-11-28 merged delivery is not reopened for missing DoD.
    old = ii.classify_closure(
        issue(42, createdAt="2026-11-20T00:00:00Z", body="## Goal\nlegacy body\n"),
        [{"number": 142, "body": "Closes #42", "merged": True, "state": "MERGED"}],
    )
    check(old["valid"] and old["class"] == "merged_pr", "pre-2026-11-28 merged delivery is exempt")

    # NOT_PLANNED with recorded supersede is valid.
    np_supersede = ii.classify_closure(
        issue(
            50,
            stateReason="NOT_PLANNED",
            comments=[{"body": "Superseded by #55: replaced by the combined unit."}],
        )
    )
    check(
        np_supersede["valid"] and np_supersede["class"] == "supersede",
        "NOT_PLANNED with recorded supersede is valid",
    )
    np_replaced = ii.classify_closure(
        issue(51, stateReason="NOT_PLANNED", body="Replaced by #56.")
    )
    check(
        np_replaced["valid"] and np_replaced["class"] == "supersede",
        "NOT_PLANNED with `replaced by #N` is valid",
    )
    np_dup = ii.classify_closure(
        issue(52, stateReason="NOT_PLANNED", comments=[{"body": "Duplicate of #57."}])
    )
    check(
        np_dup["valid"] and np_dup["class"] == "duplicate",
        "NOT_PLANNED with `duplicate of #N` is valid",
    )
    np_owner = ii.classify_closure(
        issue(53, stateReason="NOT_PLANNED", comments=[{"body": "Closed by owner decision."}])
    )
    check(np_owner["valid"] and np_owner["class"] == "decision", "owner decision disposition valid")
    # A passing mention of "owner decision" in requirement prose is not a disposition.
    prose = ii.classify_closure(
        issue(
            56,
            stateReason="NOT_PLANNED",
            body="The requirement says an owner decision is taken elsewhere in the flow.",
        )
    )
    check(
        not prose["valid"] and prose["class"] == "not_planned_unexplained",
        "prose mentioning owner decision is not a recorded disposition",
    )
    np_decision = ii.classify_closure(
        issue(54, stateReason="NOT_PLANNED", body="decision #58")
    )
    check(np_decision["valid"] and np_decision["class"] == "decision", "decision #N valid")
    np_because = ii.classify_closure(
        issue(55, stateReason="NOT_PLANNED", body="Not planned because #59 covers it.")
    )
    check(np_because["valid"] and np_because["class"] == "decision", "not planned because #N valid")

    # NOT_PLANNED bare is premature.
    bare = ii.classify_closure(issue(60, stateReason="NOT_PLANNED"))
    check(
        not bare["valid"] and bare["class"] == "not_planned_unexplained",
        "bare NOT_PLANNED is premature not_planned_unexplained",
    )
    # NOT_PLANNED with only a merged PR and no recorded disposition is still premature.
    np_merged = ii.classify_closure(
        issue(61, stateReason="NOT_PLANNED"),
        [{"number": 161, "body": "Closes #61", "merged": True, "state": "MERGED"}],
    )
    check(
        not np_merged["valid"] and np_merged["class"] == "not_planned_unexplained",
        "NOT_PLANNED needs the explicit disposition even with a merged PR",
    )


# ---------------------------------------------------------------- hierarchy binding

RECORD = {
    "projects": [
        {"key": "T0", "id": "proj-0", "meta": {"tranche": 0}},
        {"key": "P1", "id": "proj-1", "meta": {"tranche": 1}},
        {"key": "P2", "id": "proj-2", "meta": {"tranche": 2}},
        {"key": "P3", "id": "proj-3", "meta": {"tranche": 3}},
    ],
    "wbs_nodes": [
        {
            "id": "11111111-1111-1111-1111-111111111111",
            "kind": "work_package",
            "project_id": "proj-1",
        },
        {
            "id": "22222222-2222-2222-2222-222222222222",
            "kind": "work_package",
            "project_id": "proj-2",
        },
        {
            "id": "33333333-3333-3333-3333-333333333333",
            "kind": "deliverable",
            "project_id": "proj-1",
        },
    ],
    "tranches": [{"number": 0}, {"number": 1}, {"number": 2}, {"number": 3}],
}


def hierarchy_issue(**overrides):
    node = {
        "number": 100,
        "title": "unit: new hierarchy-bound unit",
        "body": "## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | 1 |\n",
        "state": "OPEN",
        "createdAt": "2026-12-22T09:00:00Z",
        "labels": [
            {"name": "unit"},
            {"name": "P1"},
            {"name": "wp:11111111-1111-1111-1111-111111111111"},
        ],
        "milestone": {"title": "T1"},
    }
    node.update(overrides)
    return node


def test_hierarchy_matrix() -> None:
    normalised = {**ii._normalise_record(RECORD), "_normalised_record": True}

    good_gaps = ii.hierarchy_gaps(hierarchy_issue(), normalised)
    check(good_gaps == [], f"good hierarchy issue passes (gaps: {good_gaps})")

    # A project without work_package WBS nodes does not require a wp: label.
    no_wp_project = hierarchy_issue(
        body="## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | 3 |\n",
        labels=[{"name": "unit"}, {"name": "P3"}],
        milestone={"title": "T3"},
    )
    check(
        ii.hierarchy_gaps(no_wp_project, normalised) == [],
        "project without WBS work packages needs no wp: label",
    )

    cases = [
        ("missing project", hierarchy_issue(labels=[{"name": "unit"}]), "project-key"),
        (
            "multiple projects",
            hierarchy_issue(labels=[{"name": "unit"}, {"name": "P1"}, {"name": "P2"}]),
            "more than one project-key",
        ),
        (
            "tranche mismatch",
            hierarchy_issue(body="## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | 2 |\n"),
            "Programme Tranche says 2, project P1 is in tranche 1",
        ),
        (
            "missing wp on a project with WBS work packages",
            hierarchy_issue(labels=[{"name": "unit"}, {"name": "P1"}]),
            "carries no wp:<uuid> label",
        ),
        (
            "foreign wp",
            hierarchy_issue(
                labels=[
                    {"name": "unit"},
                    {"name": "P1"},
                    {"name": "wp:22222222-2222-2222-2222-222222222222"},
                ]
            ),
            "belongs to project proj-2, not proj-1",
        ),
        (
            "malformed wp",
            hierarchy_issue(labels=[{"name": "unit"}, {"name": "P1"}, {"name": "wp:nope"}]),
            "not a WBS node UUID",
        ),
        (
            "unknown wp",
            hierarchy_issue(
                labels=[
                    {"name": "unit"},
                    {"name": "P1"},
                    {"name": "wp:99999999-9999-9999-9999-999999999999"},
                ]
            ),
            "names no work_package node",
        ),
        (
            "non-work-package wp",
            hierarchy_issue(
                labels=[
                    {"name": "unit"},
                    {"name": "P1"},
                    {"name": "wp:33333333-3333-3333-3333-333333333333"},
                ]
            ),
            "names no work_package node",
        ),
        (
            "missing milestone",
            hierarchy_issue(milestone={"title": ""}),
            "no milestone T1",
        ),
        (
            "milestone mismatch",
            hierarchy_issue(milestone={"title": "T2"}),
            "does not match project P1 tranche 1",
        ),
        (
            "unresolvable tranche value",
            hierarchy_issue(
                body="## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | retrospective |\n"
            ),
            "does not resolve to a tranche number",
        ),
    ]
    for label, node, expected in cases:
        gaps = ii.hierarchy_gaps(node, normalised)
        check(any(expected in gap for gap in gaps), f"hierarchy {label}: {gaps}")

    # Old issues are exempt from the gate.
    old = hierarchy_issue(
        createdAt="2026-12-21T23:59:59Z",
        labels=[{"name": "unit"}],
        milestone={"title": ""},
    )
    check(ii.hierarchy_gaps(old, normalised) == [], "old issue is exempt (forward-only)")
    # Non-unit ignored.
    non_unit = hierarchy_issue(labels=[{"name": "P1"}], milestone={"title": ""})
    check(ii.hierarchy_gaps(non_unit, normalised) == [], "non-unit hierarchy ignored")

    # @verify=HGREC.2 a real project-key label resolves; an empty record fails closed.
    t0 = hierarchy_issue(
        body="## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | 0 |\n",
        labels=[{"name": "unit"}, {"name": "T0"}],
        milestone={"title": "T0"},
    )
    check(ii.hierarchy_gaps(t0, normalised) == [], "T0 label resolves with no project gap")
    empty = {**ii._normalise_record({}), "_normalised_record": True}
    try:
        ii.hierarchy_gaps(hierarchy_issue(), empty)
        check(False, "empty record must raise InstrumentFailure")
    except ii.InstrumentFailure:
        check(True, "empty record fails closed with InstrumentFailure")
    try:
        check(ii.hierarchy_gaps(old, empty) == [], "old issue exempt without a record")
        check(ii.hierarchy_gaps(non_unit, empty) == [], "non-unit ignored without a record")
    except ii.InstrumentFailure:
        check(False, "an exempt issue must not require the programme record")


# ---------------------------------------------------------------- comments / actions


def test_comments_and_actions() -> None:
    result = {
        "valid": False,
        "kind": "completed",
        "class": "unknown",
        "reasons": ["no evidence"],
    }
    body = ii.closure_comment(7, result)
    check(ii.CLOSURE_MARKER in body, "closure comment carries its marker")
    check(
        ii.comment_already_posted([{"body": body}], ii.CLOSURE_MARKER, ii._marker_hash(body)),
        "identical closure comment is detected (idempotent)",
    )
    check(
        not ii.comment_already_posted(
            [{"body": body}], ii.CLOSURE_MARKER, "0" * 64
        ),
        "different body hash is not treated as identical",
    )
    calls: list[list[str]] = []

    def fake_gh(args: list[str]):
        calls.append(args)
        return subprocess.CompletedProcess(args, 0, "", "")

    posted = ii.post_marker_comment(
        "owner/repo",
        7,
        body,
        [{"body": body}],
        ii.CLOSURE_MARKER,
        apply=True,
        gh_runner=fake_gh,
    )
    check(posted is False and calls == [], "no duplicate marker comment is posted")
    posted = ii.post_marker_comment(
        "owner/repo",
        7,
        body,
        [],
        ii.CLOSURE_MARKER,
        apply=True,
        gh_runner=fake_gh,
    )
    check(
        posted is True
        and len(calls) == 1
        and calls[0][:2] == ["issue", "comment"]
        and "--body" in calls[0],
        "marker comment posts through the injected gh runner",
    )
    calls.clear()
    hierarchy_body = ii.hierarchy_comment(8, ["missing project"])
    check(ii.HIERARCHY_MARKER in hierarchy_body, "hierarchy comment carries its marker")
    did = ii.post_marker_comment(
        "owner/repo", 8, hierarchy_body, [], ii.HIERARCHY_MARKER, apply=False, gh_runner=fake_gh
    )
    check(did is True and calls == [], "dry-run hierarchy comment makes no gh call")


# ---------------------------------------------------------------- reopen-premature


def test_reopen_premature() -> None:
    fixture_issues = [
        issue(1),  # premature completed unknown
        issue(
            2,
            closedByPullRequestsReferences=[{"number": 200, "state": "MERGED", "merged": True}],
        ),
        issue(3, stateReason="NOT_PLANNED"),  # premature bare NOT_PLANNED
        issue(
            4,
            stateReason="NOT_PLANNED",
            comments=[{"body": "Superseded by #9."}],
        ),
        issue(5, labels=[{"name": "rollup"}]),  # ignored
        issue(6, state="OPEN"),  # already reopened
        issue(7, title="record: historical record"),  # valid record
        issue(8, comments=[{"body": f"{ii.CLOSURE_MARKER}\n<!-- issue-integrity:hash:abc -->"}]),
        # Delivered with a merged PR but its post-2026-11-28 closure body lacks the contract:
        # historical reopen leaves it alone (delivered), reports it, and --include-contract-gaps
        # opts into reopening it.
        issue(
            9,
            createdAt="2026-12-10T00:00:00Z",
            closedByPullRequestsReferences=[{"number": 900, "state": "MERGED", "merged": True}],
        ),
    ]
    calls: list[list[str]] = []

    def fake_gh(args: list[str]):
        calls.append(args)
        return subprocess.CompletedProcess(args, 0, "", "")

    dry = ii.reopen_premature(
        fixture_issues,
        [],
        adopted={},
        superseded={},
        repo="owner/repo",
        apply=False,
        gh_runner=fake_gh,
    )
    check(dry["summary"]["premature"] == 2, "dry-run finds the two premature closures")
    check(
        sorted(entry["issue"] for entry in dry["premature"]) == [1, 3],
        "premature set is exactly the unexplained completions and bare NOT_PLANNED",
    )
    check(
        dry["summary"]["skipped"].get("not_unit") == 1
        and dry["summary"]["skipped"].get("already_open") == 1
        and dry["summary"]["skipped"].get("already_marked") == 1
        and dry["summary"]["skipped"].get("contract_incomplete_delivered") == 1,
        f"rollup/open/marked/contract-incomplete-delivered are skipped: {dry['summary']['skipped']}",
    )
    check(
        [entry["issue"] for entry in dry.get("contract_incomplete_not_reopened", [])] == [9]
        and dry["contract_incomplete_not_reopened"][0].get("evidence_class") == "merged_pr",
        f"the delivered contract-incomplete closure is reported, not silently dropped: "
        f"{dry.get('contract_incomplete_not_reopened')}",
    )
    with_contract = ii.reopen_premature(
        fixture_issues,
        [],
        adopted={},
        superseded={},
        repo="owner/repo",
        apply=False,
        config={"include_contract_gaps": True},
    )
    check(
        sorted(entry["issue"] for entry in with_contract["premature"]) == [1, 3, 9],
        "include_contract_gaps opts into reopening contract-incomplete delivered closures",
    )
    check(calls == [], "dry-run makes no gh calls")

    applied = ii.reopen_premature(
        fixture_issues,
        [],
        adopted={},
        superseded={},
        repo="owner/repo",
        apply=True,
        gh_runner=fake_gh,
    )
    check(applied["summary"]["premature"] == 2, "apply classifies the same two")
    comment_calls = [call for call in calls if call[:2] == ["issue", "comment"]]
    reopen_calls = [call for call in calls if call[:2] == ["issue", "reopen"]]
    check(len(comment_calls) == 2, f"two marker comments posted: {comment_calls}")
    check(len(reopen_calls) == 2, f"two reopen calls made: {reopen_calls}")
    check(
        sorted(call[2] for call in reopen_calls) == ["1", "3"],
        "reopen called only for the premature issues",
    )
    check(
        all("--repo" in call and "owner/repo" in call for call in calls),
        "every gh call targets the repo",
    )
    check(
        all(ii.CLOSURE_MARKER in call[call.index("--body") + 1] for call in comment_calls),
        "posted comment carries the closure marker",
    )

    calls.clear()
    second = ii.reopen_premature(
        fixture_issues,
        [],
        adopted={},
        superseded={},
        repo="owner/repo",
        apply=True,
        gh_runner=fake_gh,
    )
    check(
        second["summary"]["premature"] == 0,
        f"second apply run reports no premature issues: {second['summary']}",
    )
    check(calls == [], "second apply run makes no gh calls (idempotent)")

    # since-closure filter.
    older = [issue(10, closedAt="2026-12-21T00:00:00Z")]
    newer = [issue(11, closedAt="2026-12-23T00:00:00Z")]
    filtered = ii.reopen_premature(
        older + newer,
        [],
        adopted={},
        superseded={},
        apply=False,
        since_closure="2026-12-22T00:00:00Z",
    )
    check(
        [entry["issue"] for entry in filtered["premature"]] == [11],
        "since-closure filters historical closures",
    )


# ---------------------------------------------------------------- CLI fixtures


def run_cli(*args: str, path: str | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(
        [
            sys.executable,
            "-I",
            str(SCRIPTS / "issue_integrity.py"),
            *args,
        ],
        capture_output=True,
        text=True,
        check=False,
        cwd=str(ROOT),
        env={**os.environ, "PATH": path or os.environ["PATH"]},
    )


def test_cli_offline() -> None:
    with tempfile.TemporaryDirectory() as tmp_name:
        tmp = Path(tmp_name)
        fixtures = tmp / "fixtures"
        fixtures.mkdir()
        (fixtures / "issues.json").write_text(
            json.dumps(
                [
                    issue(1),
                    issue(
                        2,
                        closedByPullRequestsReferences=[
                            {"number": 200, "state": "MERGED", "merged": True}
                        ],
                    ),
                    issue(3, stateReason="NOT_PLANNED"),
                ]
            ),
            encoding="utf-8",
        )
        (fixtures / "pulls.json").write_text(json.dumps([]), encoding="utf-8")
        (fixtures / "adopted.json").write_text(json.dumps({"adopted": {}}), encoding="utf-8")
        (fixtures / "superseded.json").write_text(
            json.dumps({"superseded": {}}), encoding="utf-8"
        )
        out_json = tmp / "report.json"
        out_md = tmp / "report.md"
        result = run_cli(
            "--reopen-premature",
            "--fixtures",
            str(fixtures),
            "--json",
            str(out_json),
            "--markdown",
            str(out_md),
        )
        check(result.returncode == 1, f"CLI dry-run exits 1 on premature set: {result.stderr}")
        report = json.loads(out_json.read_text(encoding="utf-8"))
        check(report["summary"]["premature"] == 2, "CLI dry-run report counts two premature")
        check(out_md.exists() and "# Issue integrity" in out_md.read_text(encoding="utf-8"),
              "CLI writes the markdown report")
        check(
            "premature" in result.stdout.lower(),
            "CLI prints the summary",
        )
        # Single-event closure CLI over fixtures.
        closed = run_cli("--fixtures", str(fixtures), "--issue", "1", "--event", "closed")
        check(closed.returncode == 1, "single closed event exits 1 for premature issue")
        valid = run_cli("--fixtures", str(fixtures), "--issue", "2", "--event", "closed")
        check(valid.returncode == 0, "single closed event exits 0 for a valid issue")

        # Single-event hierarchy CLI over fixtures.
        hierarchy_fixtures = tmp / "hierarchy"
        hierarchy_fixtures.mkdir()
        (hierarchy_fixtures / "issues.json").write_text(
            json.dumps(
                [
                    {
                        "number": 100,
                        "title": "unit: new",
                        "body": "## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | 1 |\n",
                        "state": "OPEN",
                        "createdAt": "2026-12-22T09:00:00Z",
                        "labels": ["unit", "P1", "wp:11111111-1111-1111-1111-111111111111"],
                        "milestone": {"title": "T1"},
                    },
                    {
                        "number": 101,
                        "title": "unit: bad",
                        "body": "## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | 2 |\n",
                        "state": "OPEN",
                        "createdAt": "2026-12-22T09:00:00Z",
                        "labels": ["unit", "P1"],
                        "milestone": {"title": "T2"},
                    },
                ]
            ),
            encoding="utf-8",
        )
        (hierarchy_fixtures / "record.json").write_text(json.dumps(RECORD), encoding="utf-8")
        good = run_cli(
            "--fixtures", str(hierarchy_fixtures), "--issue", "100", "--event", "opened"
        )
        check(good.returncode == 0, f"hierarchy good issue exits 0: {good.stdout} {good.stderr}")
        bad = run_cli(
            "--fixtures", str(hierarchy_fixtures), "--issue", "101", "--event", "opened"
        )
        check(bad.returncode == 1, "hierarchy bad issue exits 1")
        check(
            "Programme Tranche says 2, project P1 is in tranche 1" in bad.stdout,
            "hierarchy CLI prints the tranche mismatch gap",
        )
        empty_record = tmp / "empty-record.json"
        empty_record.write_text("{}", encoding="utf-8")
        empty = run_cli(
            "--fixtures", str(hierarchy_fixtures), "--issue", "100", "--event", "opened",
            "--record", str(empty_record),
        )
        check(
            empty.returncode == 2,
            f"hierarchy CLI exits 2 (instrument failure) on an empty record: "
            f"{empty.stdout} {empty.stderr}",
        )


# ---------------------------------------------------------------- live proof


def test_live_proof() -> None:
    """A unit whose merge is not proven live is not done; the check says so and writes nothing."""
    merge = "c" * 40
    ref = {"number": 200, "state": "MERGED", "merged": True, "mergedAt": "2026-12-29T00:00:00Z",
           "mergeCommit": {"oid": merge}, "baseRefName": "main"}
    delivered = {"closedAt": "2026-12-29T00:00:00Z", "closedByPullRequestsReferences": [ref]}
    asked: list[str] = []

    def prove(answer: bool):
        def call(_repo: str, sha: str) -> tuple[bool, str]:
            asked.append(sha)
            return answer, "the last version with a complete green live run does not contain it"
        return call

    def refusal(answer: bool, pulls: list | None = None, **overrides) -> str | None:
        subject = ii.normalise_issue(issue(9, **{**delivered, **overrides}))
        loaded = [ii.normalise_pull(pull) for pull in pulls or []]
        return ii.live_proof_refusal("o/r", subject, loaded, prove=prove(answer))

    check(refusal(True) is None and asked == [merge], "a merge that is proven live is done")
    text = refusal(False)
    check(text is not None and "PR #200" in text and "does not contain" in text,
          f"an unproven merge is refused with the PR and the reason: {text}")
    unread = ii.normalise_issue(issue(9, **{
        **delivered, "closedByPullRequestsReferences": [{**ref, "mergeCommit": None}]}))
    check(ii.live_proof_refusal("o/r", unread, []) is not None,
          "an unknown merge commit is not proven")
    asked.clear()
    by_body = [{"number": 201, "body": "Closes #9", "state": "MERGED", "mergedAt": "2026-12-29T00:00:00Z",
                "mergeCommit": {"oid": "d" * 40}, "baseRefName": "main"}]
    check(refusal(False, by_body, closedByPullRequestsReferences=[]) is not None and asked == ["d" * 40],
          "a PR that closes the issue only in its body is judged by its merge commit")
    check(refusal(False, closedAt="2026-12-21T00:00:00Z") is None, "a closure before the owner's decision is exempt")
    check(refusal(False, stateReason="NOT_PLANNED", title="duplicate of #3") is None,
          "a closure that delivers no merge has nothing to prove")

    for title in ("Superseded by #77", "dropped"):
        check(refusal(False, stateReason="NOT_PLANNED", title=title, closedByPullRequestsReferences=[]) is None
              and refusal(False, title=title, closedByPullRequestsReferences=[]) is not None,
              f"closed as not planned has nothing to prove, closed as completed has: {title}")

    # A work package's anchor carries `work-package`, not `unit` (#4043): it needs the same proof.
    check(refusal(False, labels=[{"name": "work-package"}]) is not None
          and refusal(True, labels=[{"name": "work-package"}]) is None,
          "a work-package anchor is done only when its merge is proven live")
    check("no merged closing PR" in (refusal(True, labels=[{"name": "work-package"}],
                                             closedByPullRequestsReferences=[]) or ""),
          "a work-package anchor closed without any evidence is not done")
    check(refusal(False, labels=[{"name": "documentation"}]) is None
          and refusal(False, labels=[{"name": "work-package"}, {"name": "rollup"}]) is None,
          "an issue that delivers nothing, and a rollup, have nothing to prove")

    # Evidence other than a closing PR: the PR it names is proven, or the issue is not done.
    others = {77: ii.normalise_pull({"number": 77, "state": "MERGED", "mergeCommit": {"oid": "e" * 40},
                                  "baseRefName": "main"}),
              78: ii.normalise_pull({"number": 78, "state": "OPEN"})}

    def elsewhere(answer: bool, comment: str, adopted: dict | None = None, superseded: dict | None = None,
                  **overrides) -> str | None:
        subject = ii.normalise_issue(issue(9, **{
            "closedAt": "2026-12-29T00:00:00Z", "comments": [{"body": comment}], **overrides}))
        return ii.live_proof_refusal("o/r", subject, [], adopted, superseded, prove(answer),
                                     lambda _repo, number: others.get(number))

    for label, comment, records in (
        ("adopted", "", {"adopted": {9: {"pr": 77, "merged": "2026-12-28"}}}),
        ("superseded", "", {"superseded": {9: {"by": "PR #77", "date": "", "reason": ""}}}),
        ("supersede", "Superseded by #77", {}),
        ("already", "Already done in #77", {}),
        ("covered_by", "Covered by #77", {}),
        ("record", "Merged as PR #77", {}),
    ):
        asked.clear()
        check(elsewhere(False, comment, **records) is not None and asked == ["e" * 40],
              f"{label}: the PR it names must be proven live")
        check(elsewhere(True, comment, **records) is None, f"{label}: done when that PR is proven live")
    for label, comment in (("an open PR", "Covered by #78"), ("an issue or an unreadable PR", "Covered by #79"),
                           ("no number", "<!-- completion -->")):
        text = elsewhere(True, comment)
        check(text is not None and "names no merged PR" in text, f"evidence that names {label} is not proven: {text}")
    check(elsewhere(False, "Duplicate of #79") is None and elsewhere(False, "decision: #79") is None,
          "a duplicate and a decision deliver nothing")

    # ADR 0044: a work package is squashed into project/<KEY>; only the roll-up's commit reaches main.
    def pr(number: int, base: str, head: str, day: int, oid: str) -> dict:
        return {"number": number, "state": "MERGED", "merged": True, "mergeCommit": {"oid": oid * 40},
                "mergedAt": f"2026-12-{day}T00:00:00Z", "baseRefName": base, "headRefName": head,
                "isCrossRepository": False}

    work = pr(300, "project/T0", "wp/T0-1", 28, "1")
    up = [pr(299, "tranche/0-x", "project/T0", 27, "8"), pr(301, "tranche/0-x", "project/T0", 29, "2"),
          pr(310, "tranche/0-x", "project/T0", 30, "9"), pr(302, "main", "tranche/0-x", 30, "3")]

    def rolled(answer: bool, refs: list[dict], merged: list[dict]) -> str | None:
        asked.clear()
        subject = ii.normalise_issue(issue(9, **{**delivered, "closedByPullRequestsReferences": refs}))
        return ii.live_proof_refusal(
            "o/r", subject, [], prove=prove(answer),
            rollups=lambda _repo, head: [ii.normalise_pull(row) for row in merged if row["headRefName"] == head])

    check(rolled(True, [work], up) is None and asked == ["3" * 40],
          f"a work package is judged by the roll-up commit on main: {asked}")
    text = rolled(False, [work], up)
    check(text is not None and "PR #300 (on main with PR #302)" in text, f"the refusal names both PRs: {text}")
    for merged, where in (([], "project/T0"), (up[:3], "tranche/0-x")):
        text = rolled(True, [work], merged)
        check(text is not None and "not on main yet" in text and where in text and not asked,
              f"without the roll-up it is not on main yet, and the branch is named: {text}")
    check("not on main yet" in (rolled(True, [work], up[:1]) or ""),
          "a roll-up from before the merge did not carry it")
    earlier = pr(298, "main", "project/T0", 27, "7")
    check("not on main yet" in (rolled(True, [work], [earlier]) or "") and not asked,
          "a roll-up to main from before the merge did not carry it either")
    fork = {**pr(303, "main", "project/T0", 29, "6"), "isCrossRepository": True}
    check("not on main yet" in (rolled(True, [work], [fork]) or "") and not asked,
          "a fork's branch called project/T0 is no roll-up")
    check("not on main yet" in (rolled(True, [work], [{**fork, "isCrossRepository": None}]) or ""),
          "a PR whose repository is unknown is no roll-up")
    check(rolled(True, [work], [fork, *up]) is None and asked == ["3" * 40],
          "a fork's PR does not stand in the way of the real roll-up")
    check("isCrossRepository" in ii.PULL_FIELDS and "isCrossRepository" in ii.RECENTLY_MERGED_QUERY,
          "both reads of roll-ups ask whether a PR comes from a fork")
    check(rolled(True, [work, ref], []) is None and asked == [merge],
          "an issue closed by a project PR and by a PR on main (#4276) is judged by the one on main")
    check("base branch" in (rolled(True, [{**work, "baseRefName": None}], up) or ""),
          "an unknown base branch is not proven")

    with tempfile.TemporaryDirectory() as tmp_name:
        tmp = Path(tmp_name)
        (tmp / "bin").mkdir()
        log = tmp / "gh.log"
        gh = tmp / "bin" / "gh"
        gh.write_text(f"#!/bin/sh\necho \"$*\" >> '{log}'\necho 'HTTP 404' >&2\nexit 1\n", encoding="utf-8")
        gh.chmod(0o755)
        (tmp / "issues.json").write_text(json.dumps([issue(9, **delivered)]), encoding="utf-8")
        path = f"{tmp / 'bin'}{os.pathsep}{os.environ['PATH']}"
        arguments = ("--fixtures", str(tmp), "--issue", "9", "--event", "closed")
        dry = run_cli(*arguments, path=path)
        check(dry.returncode == 1 and "NOT DONE: not proven live" in dry.stdout
              and "could not be read" in dry.stdout, f"the closure check refuses with the reason: {dry.stdout}")
        applied = run_cli(*arguments, "--apply", path=path)
        calls = log.read_text(encoding="utf-8").splitlines()
        check(applied.returncode == 1 and "NOT DONE" in applied.stdout
              and calls and all(line.startswith("api ") for line in calls),
              f"the closed event says it too, and neither comments on nor reopens the issue: {calls}")


def test_unproven_closures() -> None:
    """The scheduled list of closed issues that are not proven live: complete, inert, and quiet."""
    now = dt.datetime(2026, 12, 30, 12, tzinfo=dt.timezone.utc)

    def closed(number: int, at: str, label: str = "unit", **more) -> dict:
        return ii.normalise_issue({**issue(number, closedAt=at, labels=[{"name": label}]), **more})

    def merged(number: int, body: str, oid: str, base: str = "main", head: str = "x") -> dict:
        return ii.normalise_pull({"number": number, "state": "MERGED", "mergedAt": "2026-12-29T01:00:00Z",
                                  "mergeCommit": {"oid": oid * 40}, "body": body, "baseRefName": base,
                                  "headRefName": head, "isCrossRepository": False})

    late, asked = "2026-12-30T08:59:00Z", []

    def listed(issues: list[dict], merges: list[dict], found: list[dict] | None = None):
        asked.clear()
        rows, fresh = ii.unproven_closures(
            "o/r", issues, merges, now, lambda _repo, sha: (sha[0] == "a", "not in it"),
            search=lambda _repo, subject: asked.append(subject["number"]) or found or [],
            read_pull=lambda _repo, _number: None, rollups=lambda _repo, _head: [])
        return [subject["number"] for subject, _ in rows], fresh

    pulls = [merged(1, "Closes #11", "a"), merged(2, "Closes #12", "b"), merged(3, "Closes #13", "b"),
             merged(4, "Closes #14", "c", "project/T0"), merged(5, "", "a", "main", "project/T0")]
    check(listed([closed(11, late), closed(12, late), closed(13, late, "work-package"), closed(14, late)], pulls)
          == ([12, 13], 0) and not asked,
          "the list holds the units and work packages whose merge, or roll-up, is not proven live")
    check(listed([closed(12, "2026-12-30T09:01:00Z")], pulls) == ([], 1), "a closure of the last 3 hours is too fresh")
    check(listed([closed(12, "2026-12-27T23:00:00Z")], pulls) == ([], 0), "a closure before the decision is exempt")
    check(listed([closed(15, late)], pulls, [merged(6, "Closes #15", "a")]) == ([], 0) and asked == [15]
          and listed([closed(15, late)], pulls) == ([15], 0),
          "an issue without a PR in the bulk read is searched for before it is listed")

    rows = [(closed(12, late, title="@everyone `x` #77\nsee"), "PR #2: not in it")]
    body = ii.unproven_body(rows, "Proven: none.")
    outside = "".join(body.split("`")[::2])
    check("issue 12: @everyone" in body and "@" not in outside and "#" not in outside,
          f"the list mentions and links nothing: {body}")
    many = ii.unproven_body(rows * 5000, "Proven: none.")
    check(len(many) < 65_536 and " more\n" in many, "a long list fits in an issue and says what it left out")

    calls: list[list[str]] = []

    def kept(rows: list, issues: list[dict], apply: bool = True) -> tuple[str, list[str]]:
        calls.clear()

        def gh(args: list[str]) -> str:
            calls.append(args)
            return json.dumps(issues) if args[:2] == ["issue", "list"] else "url"
        said = ii.keep_unproven_list("o/r", rows, "Proven: none.", apply, gh)
        return said, [" ".join(args[:3]) for args in calls[1:]]

    def ours(state: str, text: str = body) -> list[dict]:
        return [{"number": 90, "state": state, "body": text}]

    check([row.rsplit(" ", 1)[0] for row in kept(rows, [])[1]] == ["label create", "issue create"],
          "the first finding makes the one tracking issue")
    check(kept(rows, ours("OPEN"))[1] == [] and kept([], [])[1] == [] and kept([], ours("CLOSED"))[1] == [],
          "nothing is written when nothing changed")
    check(kept(rows, ours("OPEN", ii.UNPROVEN_MARKER))[1] == ["issue edit 90"], "a changed list is updated in place")
    check(kept(rows, ours("CLOSED"))[1] == ["issue edit 90", "issue reopen 90"]
          and kept([], ours("OPEN"))[1] == ["issue edit 90", "issue close 90"],
          "the tracking issue, and no other, is closed and opened again")
    check(all(kept(rows, state, False)[1] == [] and "dry run" in kept(rows, state, False)[0]
              for state in ([], ours("CLOSED"))), "without --apply nothing is written")

    real = ii.walk_live.published_record, ii.walk_live.published_version

    def no_record(message: str):
        def read(_repo: str):
            raise ii.walk_live.GitHubError(message)
        return read

    try:
        ii.walk_live.published_record = no_record("gh: Not Found (HTTP 404)")
        check(ii.local_prover("o/r")[0]("o/r", "a" * 40)[0] is False, "without any published run nothing is proven")
        ii.walk_live.published_record = no_record("HTTP 502")
        try:
            ii.local_prover("o/r")
            check(False, "a failed read is no verdict")
        except ii.InstrumentFailure:
            check(True, "a failed read is no verdict")
        head = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=True,
                              cwd=str(ROOT)).stdout.strip()
        ii.walk_live.published_record = lambda _repo: {}
        ii.walk_live.published_version = lambda _repo, _record: (head, "")
        prove, _ = ii.local_prover("o/r")
        check(prove("o/r", head)[0] and not prove("o/r", "f" * 40)[0], "a commit is proven when that version holds it")
    finally:
        ii.walk_live.published_record, ii.walk_live.published_version = real

    pages = [[{"updatedAt": "2026-12-30"}], [{"updatedAt": "2026-12-27T00:00:00Z"}], [{"updatedAt": "2026-12-26"}]]
    real_json, left = ii._gh_json, list(pages)
    ii._gh_json = lambda _args: {"data": {"repository": {"pullRequests": {
        "nodes": [{"number": 1, **node} for node in left.pop(0)],
        "pageInfo": {"hasNextPage": bool(left), "endCursor": "x"}}}}}
    try:
        check(len(ii.fetch_recent_merges_live("o/r")) == 2 and len(left) == 1, "older merges are not read")
    finally:
        ii._gh_json = real_json


def main() -> int:
    test_closure_matrix()
    test_hierarchy_matrix()
    test_comments_and_actions()
    test_reopen_premature()
    test_cli_offline()
    test_live_proof()
    test_unproven_closures()
    self_test = subprocess.run(
        [sys.executable, "-I", str(SCRIPTS / "issue_integrity.py"), "--self-test"],
        capture_output=True,
        text=True,
        check=False,
        cwd=str(ROOT),
    )
    check(
        self_test.returncode == 0 and "self-test passed" in self_test.stdout,
        f"script --self-test passes: {self_test.stdout} {self_test.stderr}",
    )
    if failures:
        print(f"\nissue_integrity tests: {len(failures)} FAILED", file=sys.stderr)
        for failure in failures:
            print(f"  - {failure}", file=sys.stderr)
        return 1
    print("issue_integrity tests: all passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
