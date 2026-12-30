#!/usr/bin/env python3
"""@verify=SCOPECOVER.1 — the latest approved scope baseline lists every open or accepted work package.

Each test writes a small temporary record and calls `check_scope_covers_open_packages` in
`scripts/verify-project.py` on it. A refusal must name exactly the packages it refuses. These are
its only fixtures; `verify_project_behavioural_checks.sh SCOPECOVER.1` runs this class too. This tests a
checking script behind T0's T0-scope-packages check, not conveyor, so it is no scenario of T0.

    python3 -I scripts/ci/tests/test_scope_covers_open_packages.py
"""

from __future__ import annotations

import importlib.util
import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]


def load_verify_project(path: Path):
    spec = importlib.util.spec_from_file_location("verify_project_scope_cover", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


VP = load_verify_project(ROOT / "scripts" / "verify-project.py")

KEY = "FIXTURE"
OLD, NEW = "baseline-old", "baseline-new"


def package(number: int, **fields) -> dict:
    return {
        "id": f"wp-{number}",
        "project_id": "project-1",
        "kind": "work_package",
        "status": "open",
        "title": f"Package {number}",
        **fields,
    }


def baseline(identifier: str, day: int, listed: list, **fields) -> dict:
    return {
        "id": identifier,
        "project_id": "project-1",
        "kind": "scope",
        "approved_by": "approver-1",
        "taken_by": "taker-1",
        "taken_at": f"2026-12-{day:02d}T00:00:00+00:00",
        "snapshot": {"frozen": True, "wbs": listed, "register": []},
        **fields,
    }


DELIVERABLE = {"id": "out-1", "kind": "deliverable", "title": "The model", "status": "open"}
FOUR = [package(number) for number in range(1, 5)]
EVERY = {"wp-1", "wp-2", "wp-3", "wp-4"}
# T0's real shape: its first approved baseline (01a1ff47) listed one deliverable and none of its
# four packages; the second (01a2c54e) lists all four.
BEFORE = baseline(OLD, 1, [DELIVERABLE])
AFTER = baseline(NEW, 30, [DELIVERABLE, *FOUR])
# An approved change that names every package, and its approved gate.
CHANGE = {
    "id": "change-1",
    "project_id": "project-1",
    "kind": "change",
    "status": "approved",
    "baseline_ref": OLD,
    "title": "Add Package 1, Package 2, Package 3 and Package 4 to the scope",
    "body": "Adds wp-1, wp-2, wp-3 and wp-4.",
    "meta": {"impact": {"scope": "adds wp-1, wp-2, wp-3 and wp-4"}},
}
CHANGE_GATE = {
    "id": "approval-1",
    "project_id": "project-1",
    "gate": "change",
    "status": "approved",
    "meta": {"change_id": "change-1"},
}


class ScopeCoversOpenPackagesTests(unittest.TestCase):
    def snapshot(self, nodes, baselines, *, changed=False, without=""):
        msp = {
            "wbs_nodes": nodes,
            "project_baselines": baselines,
            "register_items": [CHANGE] if changed else [],
        }
        msp.pop(without, None)
        directory = tempfile.TemporaryDirectory(prefix="scope-cover-")
        self.addCleanup(directory.cleanup)
        data = Path(directory.name) / "data"
        docs = Path(directory.name) / "docs"
        data.mkdir()
        docs.mkdir()
        documents = {
            "programme": {"projects": [{"key": KEY, "id": "project-1", "status": "active"}]},
            "architecture": {},
            "work": {"approvals": [CHANGE_GATE] if changed else [], "approval_decisions": []},
            "msp": msp,
            "artefacts": {},
            "manifest": {},
        }
        for name, document in documents.items():
            (data / f"{name}.json").write_text(json.dumps(document), encoding="utf-8")
        (docs / "outputs.js").write_text('{"outputs": []}', encoding="utf-8")
        return VP.Snapshot(data)

    def assert_covered(self, snapshot, by: str, count: int) -> None:
        passed, detail = VP.check_scope_covers_open_packages(snapshot, KEY, {})
        self.assertTrue(passed, detail)
        self.assertIn(f"{by} lists all {count} open or accepted", detail)

    def assert_refused(self, snapshot, named: set[str], reason: str) -> None:
        """Refused for `reason`, naming exactly the packages in `named`, by id and by title."""
        passed, detail = VP.check_scope_covers_open_packages(snapshot, KEY, {})
        self.assertFalse(passed, detail)
        self.assertEqual(set(re.findall(r"wp-\d+", detail)), named, detail)
        titles = {f"wp-{number}" for number in re.findall(r"Package (\d+)", detail)}
        self.assertEqual(titles, named, detail)
        self.assertIn(reason, detail)

    # ── covered ──

    def test_the_latest_baseline_lists_every_package(self) -> None:
        self.assert_covered(self.snapshot(FOUR, [AFTER, BEFORE]), NEW, 4)

    def test_an_accepted_package_in_the_baseline(self) -> None:
        nodes = [package(1, status="accepted"), *FOUR[1:]]
        self.assert_covered(self.snapshot(nodes, [AFTER]), NEW, 4)

    def test_a_cancelled_package_needs_no_cover(self) -> None:
        nodes = [*FOUR, package(5, status="cancelled")]
        self.assert_covered(self.snapshot(nodes, [AFTER]), NEW, 4)

    def test_an_approved_change_followed_by_a_new_approved_baseline(self) -> None:
        self.assert_covered(self.snapshot(FOUR, [BEFORE, AFTER], changed=True), NEW, 4)

    def test_only_this_projects_work_packages_are_counted(self) -> None:
        nodes = [*FOUR, package(5, project_id="project-2"), package(6, kind="deliverable")]
        self.assert_covered(self.snapshot(nodes, [AFTER]), NEW, 4)

    # ── a package the latest approved scope baseline does not list ──

    def test_t0_before_its_new_baseline(self) -> None:
        snapshot = self.snapshot(FOUR, [BEFORE])
        self.assert_refused(
            snapshot,
            EVERY,
            f"4 of 4 work package(s) are not in the latest approved scope baseline {OLD}",
        )
        # The gap this check closes: the older check passes the same record.
        passed, detail = VP.check_project_baseline(snapshot, KEY, {"require_approved": True})
        self.assertTrue(passed, detail)

    def test_one_package_the_baseline_does_not_list(self) -> None:
        snapshot = self.snapshot([*FOUR, package(5)], [BEFORE, AFTER])
        self.assert_refused(snapshot, {"wp-5"}, "1 of 5")

    def test_a_listed_node_with_the_same_title_is_another_package(self) -> None:
        listed = [*FOUR[:3], package(4, id="another-node")]
        self.assert_refused(self.snapshot(FOUR, [baseline(NEW, 30, listed)]), {"wp-4"}, "1 of 4")

    def test_an_accepted_package_the_baseline_does_not_list(self) -> None:
        snapshot = self.snapshot([*FOUR, package(5, status="accepted")], [AFTER])
        self.assert_refused(snapshot, {"wp-5"}, "wp-5 (Package 5, accepted)")

    def test_the_latest_baseline_dropped_a_package_an_older_one_lists(self) -> None:
        baselines = [baseline(OLD, 1, FOUR), baseline(NEW, 30, FOUR[:3])]
        self.assert_refused(self.snapshot(FOUR, baselines), {"wp-4"}, NEW)

    def test_of_two_baselines_taken_at_one_time_the_higher_id_counts(self) -> None:
        baselines = [baseline("baseline-a", 30, FOUR), baseline("baseline-b", 30, FOUR[:3])]
        self.assert_refused(self.snapshot(FOUR, baselines), {"wp-4"}, "baseline-b")

    def test_an_approved_change_with_no_new_baseline_after_it(self) -> None:
        self.assert_refused(self.snapshot(FOUR, [BEFORE], changed=True), EVERY, OLD)

    def test_a_schedule_baseline_is_not_scope(self) -> None:
        baselines = [BEFORE, baseline(NEW, 30, FOUR, kind="schedule")]
        self.assert_refused(self.snapshot(FOUR, baselines), EVERY, OLD)

    def test_another_projects_baseline(self) -> None:
        baselines = [BEFORE, baseline(NEW, 30, FOUR, project_id="project-2")]
        self.assert_refused(self.snapshot(FOUR, baselines), EVERY, OLD)

    # ── no usable approved scope baseline ──

    def test_no_baseline(self) -> None:
        self.assert_refused(self.snapshot(FOUR, []), set(), "has no approved scope baseline")

    def test_an_unapproved_baseline(self) -> None:
        baselines = [baseline(NEW, 30, FOUR, approved_by=None)]
        self.assert_refused(self.snapshot(FOUR, baselines), set(), "has no approved scope baseline")

    def test_a_baseline_its_taker_approved(self) -> None:
        baselines = [baseline(NEW, 30, FOUR, taken_by="approver-1")]
        self.assert_refused(self.snapshot(FOUR, baselines), set(), "approved by its own taker")

    def test_a_baseline_that_is_not_frozen(self) -> None:
        for document in ({"wbs": FOUR}, *({"frozen": value, "wbs": FOUR} for value in (False, 1, "true"))):
            with self.subTest(frozen=document.get("frozen")):
                snapshot = self.snapshot(FOUR, [baseline(NEW, 30, FOUR, snapshot=document)])
                self.assert_refused(snapshot, set(), "is not a frozen snapshot")

    # ── the latest baseline is unusable and an older one lists every package ──

    def test_an_unusable_latest_approved_baseline_is_not_replaced_by_an_older_one(self) -> None:
        for fields, reason in (
            ({"taken_by": "approver-1"}, "was approved by its own taker"),
            ({"snapshot": {"wbs": FOUR}}, "is not a frozen snapshot"),
            ({"snapshot": {"frozen": True}}, "carries no `wbs` list"),
        ):
            with self.subTest(reason):
                snapshot = self.snapshot(FOUR, [baseline(OLD, 1, FOUR), baseline(NEW, 30, FOUR, **fields)])
                self.assert_refused(snapshot, set(), f"scope baseline {NEW} {reason}")

    def test_an_unapproved_later_baseline_does_not_replace_the_approved_one(self) -> None:
        """An unapproved baseline is a proposal: the engine too reads the latest approved one."""
        for listed in (FOUR, FOUR[:3]):
            later = baseline(NEW, 30, listed, approved_by=None)
            self.assert_covered(self.snapshot(FOUR, [baseline(OLD, 1, FOUR), later]), OLD, 4)
            self.assert_refused(self.snapshot(FOUR, [BEFORE, later]), EVERY, OLD)

    # ── missing data ──

    def test_a_baseline_with_no_wbs_list(self) -> None:
        baselines = [baseline(NEW, 30, FOUR, snapshot={"frozen": True})]
        self.assert_refused(self.snapshot(FOUR, baselines), set(), "carries no `wbs` list")

    def test_a_baseline_with_no_date(self) -> None:
        baselines = [baseline(NEW, 30, FOUR, taken_at=None)]
        self.assert_refused(self.snapshot(FOUR, baselines), set(), "no readable `taken_at`")

    def test_no_work_package_recorded(self) -> None:
        self.assert_refused(self.snapshot([], [AFTER]), set(), "nothing was measured")

    def test_a_work_package_with_no_id(self) -> None:
        snapshot = self.snapshot([*FOUR, package(5, id=None)], [AFTER])
        self.assert_refused(snapshot, set(), "a work package of project FIXTURE carries no id")

    def test_no_wbs_nodes_list(self) -> None:
        snapshot = self.snapshot(FOUR, [AFTER], without="wbs_nodes")
        self.assert_refused(snapshot, set(), "no `wbs_nodes` list")

    def test_no_project_baselines_list(self) -> None:
        snapshot = self.snapshot(FOUR, [AFTER], without="project_baselines")
        self.assert_refused(snapshot, set(), "no `project_baselines` list")

    # ── a manifest can name the check ──

    def test_the_check_kind_is_registered(self) -> None:
        self.assertIs(
            VP.CHECKS.get("scope_covers_open_packages"), VP.check_scope_covers_open_packages
        )


if __name__ == "__main__":
    unittest.main()
