#!/usr/bin/env python3
"""Acceptance tests of project REMED: branches, pull requests, board, titles, plan and queue.

Each test runs the shipped function or command on temporary records. Offline: no network, no
database, no live record. One test proves one work package.
"""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import project_board  # noqa: E402
import work_package_lineage as lineage  # noqa: E402
import wp_titles  # noqa: E402

READY = "11111111-1111-4111-8111-111111111111"
DELIVERY = "22222222-2222-4222-8222-222222222222"
MERGED = "33333333-3333-4333-8333-333333333333"
WAITING = "44444444-4444-4444-8444-444444444444"
ACCEPTED = "55555555-5555-4555-8555-555555555555"
CANCELLED = "66666666-6666-4666-8666-666666666666"
ELSEWHERE = "77777777-7777-4777-8777-777777777777"

Row = dict[str, Any]


def package(wp_id: str, project: str = "p1", status: str = "open", **more: Any) -> Row:
    return {
        "id": wp_id, "project_id": project, "kind": "work_package", "status": status,
        "title": f"Package {wp_id[:1]}", **more,
    }


def record() -> Row:
    """Two projects in two live tranches, each with an approved scope baseline."""
    nodes = [
        package(READY, owner="alice", acceptance=["the smoke scenario passes"]),
        package(DELIVERY),
        package(MERGED),
        package(WAITING, needs=[READY]),
        package(ACCEPTED, status="accepted"),
        package(CANCELLED, status="cancelled"),
        package(ELSEWHERE, project="p0"),
    ]
    return {
        "tranches": [
            {"id": "t0", "number": 0, "name": "Foundations", "state": "authorised"},
            {"id": "t2", "number": 2, "name": "Delivery", "state": "authorised"},
        ],
        "projects": [
            {"id": "p1", "key": "T1", "name": "First project", "status": "active", "meta": {"tranche": 2}},
            {"id": "p0", "key": "T0", "name": "Other project", "status": "active", "meta": {"tranche": 0}},
        ],
        "wbs_nodes": nodes,
        "wbs_dependencies": [],
        "project_baselines": [
            {
                "id": f"baseline-{project}", "project_id": project, "kind": "scope",
                "approved_by": "approver", "taken_by": "taker", "taken_at": "2026-12-21T00:00:00Z",
                "snapshot": {"frozen": True, "wbs": [
                    {"id": node["id"]} for node in nodes if node["project_id"] == project
                ]},
            }
            for project in ("p1", "p0")
        ],
    }


def body(wp_id: str, project: str, tranche: int, *closes: int) -> str:
    """A pull request body that meets the whole contract, so only the rule under test can refuse."""
    command = "`bash scripts/ci/tests/example.sh FIX.1`"
    invest = ("Independent", "Negotiable", "Valuable", "Estimable", "Small", "Testable")
    return "\n".join([
        *(f"Closes #{number}" for number in closes),
        "", "## Programme", "", "| Field | Value |", "|---|---|",
        f"| Project | {project} |", f"| Tranche | {tranche} |", f"| Work package | `wp:{wp_id}` |",
        "| Benefits | enabling — no direct benefit |",
        "| ADM phase/plateau | none (no architecture change) |",
        "", "## User story", "As a reviewer, I want one pull request, so that work stays observable.",
        "", "## Acceptance criteria", "", "```gherkin", "@verify=FIX.1", "Scenario: it works",
        "  Given a package", "  When it runs", "  Then it works", "```", "", f"Verify: {command}",
        "", "## Definition of ready", "", "| Criterion | Evidence |", "|---|---|",
        *(f"| {name} | one package, one file and one scenario, FIX.1 |" for name in invest),
        "", "## Definition of done", "", "| Scenario | Command / test | Result | SHA | Verify |",
        "|---|---|---|---|---|", f"| `@verify=FIX.1` | {command} | pass | `abc1234` | {command} |", "",
    ])


def pull(number: int, head: str, text: str, **more: Any) -> Row:
    return {
        "number": number, "head_ref": head, "head_sha": "abc1234", "state": "OPEN", "body": text,
        "labels": [], "created_at": "2026-12-27T09:00:00Z", "user": {"login": "bob"}, **more,
    }


def load(name: str, path: Path) -> Any:
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class RemedLineage(unittest.TestCase):
    maxDiff = None

    def setUp(self) -> None:
        scratch = tempfile.TemporaryDirectory(prefix="remed-lineage-")
        self.addCleanup(scratch.cleanup)
        self.tmp = Path(scratch.name)

    def write(self, name: str, document: Any) -> str:
        path = self.tmp / name
        path.write_text(json.dumps(document), encoding="utf-8")
        return str(path)

    def script(self, name: str, *args: str, **env: str) -> tuple[int, str, str]:
        done = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "ci" / name), *args],
            cwd=ROOT, capture_output=True, text=True, check=False, env={**os.environ, **env},
        )
        return done.returncode, done.stdout, done.stderr

    def test_a_branch_resolves_to_its_level_and_others_are_refused(self) -> None:
        """@verify=REMED-BRANCH.1"""
        for ref, level in {
            "main": {"kind": "main"},
            "tranche/2-delivery": {"kind": "tranche", "number": 2},
            "project/T1": {"kind": "project", "project_key": "T1"},
            "wp/T1-11111111-smoke": {"kind": "wp", "project_key": "T1", "wp8": "11111111"},
        }.items():
            with self.subTest(ref):
                code, out, err = self.script("branch_model.py", "parse", ref, "--json")
                self.assertEqual(code, 0, out + err)
                branch = json.loads(out)["branch"]
                self.assertEqual({key: branch.get(key) for key in level}, level)

        code, out, _ = self.script("branch_model.py", "parse", "feature/anything", "--json")
        self.assertEqual(code, 1, out)
        self.assertIn("unknown_branch_shape", out)

        known = self.write("record.json", record())
        for head, want, refusal in (
            ("project/T1", 0, None),
            ("task/do-a-thing", 1, "task_branch_forbidden"),
            ("feature/anything", 1, "unknown_branch_shape"),
        ):
            with self.subTest(head):
                code, out, err = self.script(
                    "branch_model.py", "target", "--record", known,
                    "--head", head, "--base", "tranche/2-delivery", "--json",
                )
                self.assertEqual(code, want, out + err)
                codes = [gap["code"] for gap in json.loads(out)["gaps"]]
                self.assertEqual(codes, [refusal] if refusal else [])

    def test_one_pull_request_delivers_a_package(self) -> None:
        """@verify=REMED-LINEAGE.1"""
        issues = [
            {"number": 1, "title": "anchor", "state": "OPEN", "body": "",
             "labels": ["work-package", f"wp:{READY}", "T1"]},
            {"number": 2, "title": "task", "state": "OPEN", "body": "",
             "labels": ["task", f"wp:{READY}", "T1"]},
        ]
        text = body(READY, "T1", 2, 1, 2)
        first = pull(10, "wp/T1-11111111-first", text)
        second = pull(11, "wp/T1-11111111-second", text)

        def codes(pr: Row, *others: Row) -> list[str]:
            return lineage.lineage_verdict(record(), pr, issues, others)["gap_codes"]

        self.assertEqual(codes(first), [])
        self.assertEqual(codes(first, first), [], "a pull request is no duplicate of itself")
        self.assertEqual(codes(second, first), ["duplicate_work_package_pr"])
        refusal = lineage.lineage_verdict(record(), second, issues, [first])["gaps"][0]
        self.assertIn(f"PR #10 (wp/T1-11111111-first) already delivers work package {READY}", str(refusal))
        self.assertEqual(codes(second, {**first, "state": "CLOSED"}), [], "an abandoned one is free")
        elsewhere = pull(12, "wp/T0-77777777-other", body(ELSEWHERE, "T0", 0, 3))
        self.assertEqual(codes(first, elsewhere), [], "another project's pull request is no duplicate")
        self.assertEqual(codes(pull(13, "issue/2-task", text)), ["task_pr_forbidden"])

    def test_a_project_has_one_board_with_its_packages_and_their_states(self) -> None:
        """@verify=REMED-BOARD.1"""
        pulls = [
            pull(20, "wp/T1-22222222-open", body(DELIVERY, "T1", 2, 4), html_url="https://example.invalid/20"),
            pull(21, "wp/T1-33333333-merged", body(MERGED, "T1", 2, 5), state="MERGED",
                 merged_at="2026-12-27T10:00:00Z", merge_commit_sha="def5678"),
        ]
        bundle = project_board.project_board_bundle(record(), (), pulls, keys=["T1"], repo="o/r")
        self.assertEqual(len(bundle["boards"]), 1)
        board = bundle["boards"][0]
        self.assertEqual((board["project_key"], board["tranche"]), ("T1", 2))
        fields = {item["id"]: item["fields"] for item in board["items"]}
        self.assertEqual(
            {wp_id: (row["State"], row["Status"]) for wp_id, row in fields.items()},
            {
                READY: ("Ready", "Ready"),
                DELIVERY: ("In delivery", "In Progress"),
                MERGED: ("Blocked", "QA"),
                WAITING: ("Blocked", "Todo"),
                ACCEPTED: ("Accepted", "Done"),
                CANCELLED: ("Cancelled", "Todo"),
            },
        )
        required = {"Project", "Tranche", "Work package", "Delivery PR", "PR link", "State", "Status",
                    "Owner", "Acceptance", "Merge SHA", "Scenarios", "Tasks"}
        for wp_id, row in fields.items():
            self.assertEqual(set(row), required, wp_id)
            self.assertEqual((row["Project"], row["Tranche"]), ("T1", 2), wp_id)
        self.assertEqual(fields[READY]["Owner"], "alice")
        self.assertIn("the smoke scenario passes", fields[READY]["Acceptance"])
        self.assertIsNone(fields[READY]["Delivery PR"])
        self.assertEqual(
            (fields[DELIVERY]["Delivery PR"], fields[DELIVERY]["PR link"], fields[DELIVERY]["Owner"]),
            (20, "https://example.invalid/20", "bob"),
        )
        self.assertEqual(fields[MERGED]["Merge SHA"], "def5678")
        with self.assertRaisesRegex(ValueError, "unknown project"):
            project_board.project_board_bundle(record(), (), pulls, keys=["NONE"])

    def test_an_anchor_title_names_tranche_project_package_and_id(self) -> None:
        """@verify=REMED-TITLES.1"""
        plan = {
            "tranches": [{"number": 2, "name": "Foundations"}, {"number": 3, "name": "Delivery"}],
            "projects": [
                {"id": "p1", "key": "T1", "name": "T1 — First project", "tranche": 2},
                {"id": "p2", "key": "T2", "name": "Second project", "tranche": 3},
            ],
            "wbs_nodes": [
                {"id": "ph0", "kind": "phase", "position": 0, "project_id": "p1", "project_key": "T1"},
                {"id": "ph1", "kind": "phase", "position": 1, "project_id": "p1", "project_key": "T1"},
                # Listed out of order: the phase and the position decide the number.
                package(DELIVERY, project_key="T1", parent_id="ph1", position=0, title="T1 — the delivery"),
                package(READY, project_key="T1", parent_id="ph0", position=0, title="T1 — the contract"),
                package(ELSEWHERE, "p2", project_key="T2", position=0, title="T2 — another contract"),
            ],
        }
        titles = wp_titles.build_title_model(plan)
        self.assertEqual(
            [titles.anchor_title(wp_id) for wp_id in (READY, DELIVERY, ELSEWHERE)],
            [
                "T2 - Foundations - T1 - First project - WP0 - the contract - 11111111",
                "T2 - Foundations - T1 - First project - WP1 - the delivery - 22222222",
                "T3 - Delivery - T2 - Second project - WP0 - another contract - 77777777",
            ],
        )

    def test_a_package_is_ready_when_every_need_is_accepted(self) -> None:
        """@verify=REMED-PLAN.1"""
        builder = load("build_programme_plan", ROOT / "scripts" / "build-programme-plan.py")

        def state(need_status: str | None, own_status: str = "open") -> tuple[str, list[str]]:
            plan = record()
            plan["wbs_nodes"] = [package(WAITING, status=own_status)]
            plan["wbs_dependencies"] = [{"from": WAITING, "to": READY, "kind": "needs"}]
            if need_status:
                plan["wbs_nodes"].append(package(READY, status=need_status))
            rows = builder.build_projection(plan, "plan.json", "0" * 64)["work_packages"]
            row = next(row for row in rows if row["id"] == WAITING)
            return row["state"], row["blocked_by"]

        self.assertEqual(state("open"), ("Blocked", [READY]))
        self.assertEqual(state("cancelled"), ("Blocked", [READY]))
        self.assertEqual(state(None), ("Blocked", [READY]), "a need the plan lacks is not accepted")
        self.assertEqual(state("accepted"), ("Ready", []))
        self.assertEqual(state("accepted", "accepted"), ("Accepted", []))

    def test_no_queue_run_is_cancelled_without_a_proven_ruleset(self) -> None:
        """@verify=REMED-QUEUE.1"""
        older, newer = "a" * 40, "b" * 40

        def queue_run(number: int, head: str, minute: int) -> Row:
            return {
                "id": number, "event": "merge_group", "name": "ci", "head_sha": head,
                "head_branch": f"gh-readonly-queue/main/pr-{number}-{older[:12]}",
                "status": "in_progress", "conclusion": None,
                "created_at": f"2026-12-16T01:{minute:02}:00Z",
            }

        self.write("runs", {"workflow_runs": [queue_run(1, older, 0), queue_run(2, newer, 5)]})
        self.write("compare", {
            "status": "ahead", "ahead_by": 1, "behind_by": 0, "merge_base_commit": {"sha": older},
            "base_commit": {"sha": older}, "commits": [{"sha": newer}],
        })
        (self.tmp / "bin").mkdir()
        gh = self.tmp / "bin" / "gh"
        gh.write_text(
            f'#!/bin/sh\ncd "{self.tmp}"\necho "$*" >> calls\ncase "$*" in\n'
            "  */cancel*) echo '{}' ;;\n  */rulesets/*) cat ruleset ;;\n"
            "  */compare/*) cat compare ;;\n  */actions/runs*) cat runs ;;\n  *) exit 9 ;;\nesac\n",
            encoding="utf-8",
        )
        gh.chmod(0o755)

        def sweep(rules: Any) -> tuple[int, str, list[str]]:
            """The command with --apply: exit code, output, and the cancel calls it made."""
            for name in ("calls", "ruleset"):
                (self.tmp / name).unlink(missing_ok=True)
            if rules is not None:
                self.write("ruleset", rules)
            code, out, err = self.script(
                "queue_sweep.py", "--repo", "o/r", "--run-id", "9", "--apply",
                PATH=f"{gh.parent}{os.pathsep}{os.environ['PATH']}",
            )
            calls = (self.tmp / "calls").read_text(encoding="utf-8").splitlines()
            return code, out + err, [call for call in calls if "/cancel" in call]

        def ruleset(strategy: str, build: int) -> Row:
            parameters = {"grouping_strategy": strategy, "max_entries_to_build": build}
            return {"rules": [{"type": "merge_queue", "parameters": parameters}]}

        code, said, cancels = sweep(ruleset("HEADGREEN", 1))
        self.assertEqual((code, len(cancels)), (0, 1), said)
        self.assertIn("/actions/runs/1/cancel", cancels[0])
        for rules in (ruleset("ALLGREEN", 1), ruleset("HEADGREEN", 3), {"rules": []}):
            with self.subTest(rules):
                code, said, cancels = sweep(rules)
                self.assertEqual((code, cancels), (0, []), said)
                self.assertIn("gated", said)
        code, said, cancels = sweep(None)
        self.assertEqual((code, cancels), (2, []), said)
        self.assertIn("cannot read live ruleset", said)

    def test_the_ci_check_links_by_the_full_id_as_the_engine_does(self) -> None:
        """@verify=WPID.7"""
        # The engine's own unit test reads the same file (crates/domain/src/work_package_identity.rs).
        shared = ROOT / "scripts" / "ci" / "tests" / "fixtures" / "work_package_identity.json"
        cases = json.loads(shared.read_text(encoding="utf-8"))
        self.assertGreater(len(cases), 10)
        for case in cases:
            with self.subTest(case["case"]):
                self.assertEqual(
                    lineage.read_work_packages(case["body"]), (case["names"], case.get("unclear", []))
                )

        twin = READY[:8] + "-9999-4999-8999-999999999999"  # the same first eight characters
        known = record()
        known["cards"] = []
        known["wbs_nodes"] = [
            {**node, "card_id": None} for node in [*known["wbs_nodes"], package(twin)]
        ]
        merged = {"state": "MERGED", "merged_at": "2026-12-27T10:00:00Z", "merge_commit_sha": "abc1234"}
        claim = {
            "work_package_id": READY, "status": "accepted",
            "evidence": {
                "pr_number": 30, "merge_sha": "abc1234",
                "scenarios": {"FIX.1": {"result": "pass", "sha": "abc1234"}},
            },
        }

        def codes(text: str) -> list[str]:
            pr = pull(30, "wp/T1-11111111-work", text, **merged)
            return lineage.acceptance_verdict(known, claim, [pr])["gap_codes"]

        named = body(READY, "T1", 2, 1)
        self.assertEqual(codes(named), [])
        self.assertEqual(codes(named.replace(READY, twin)), ["acceptance_pr_wrong_wp"])
        self.assertEqual(codes(named.replace(f"`wp:{READY}`", "`wp:11111111`")), ["acceptance_pr_id_missing"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
