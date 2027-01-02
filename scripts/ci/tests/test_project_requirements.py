#!/usr/bin/env python3
"""The per-project requirement checks of scripts/verify-project.py, run on temporary records.

  python3 -I scripts/ci/tests/test_project_requirements.py [ProjectRequirements.<test>]
"""

import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
PROJECT, OTHER = "project-1", "project-2"
SNAPSHOT = {"git_sha": "a" * 40, "generated_at": "2026-12-30T09:00:00+00:00"}


def spec(*scenarios, story=True):
    told = {"persona": "a planner", "action": "see the work", "benefit": "nothing is missed"}
    return {
        "story": told if story else {"persona": "", "action": "", "benefit": ""},
        "scenarios": [{"key": name.lower(), "verify": name} for name in scenarios],
    }


def package(number, **fields):
    return {
        "id": f"wp-{number}", "title": f"Package {number}", "project_id": PROJECT,
        "kind": "work_package", "status": "open", "card_id": f"card-{number}", **fields,
    }


class ProjectRequirements(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="project-requirements-")
        self.addCleanup(folder.cleanup)
        self.base = Path(folder.name)
        loader = importlib.util.spec_from_file_location(
            "verify_project_requirements", ROOT / "scripts" / "verify-project.py"
        )
        self.verifier = importlib.util.module_from_spec(loader)
        loader.loader.exec_module(self.verifier)
        # Only the temporary record counts, never a register that the repository may carry.
        self.register = sys.modules["rework_register"]
        self.addCleanup(setattr, self.register, "LEDGER", self.register.LEDGER)
        self.register.LEDGER = self.base / "no-ledger.json"

    def check(self, name, **record):
        """Run `verify-project.py` with a manifest that holds this one check; (passed, detail)."""
        data = self.base / "design" / "data"
        data.mkdir(parents=True, exist_ok=True)
        (self.base / "design" / "docs").mkdir(exist_ok=True)
        (self.base / "design" / "docs" / "outputs.js").write_text('{"outputs": []}')
        project = {"id": PROJECT, "key": "ONE", "status": "active", "meta": {}}
        files = {
            "programme": {"projects": [project]}, "architecture": {}, "work": {}, "msp": {},
            "artefacts": {}, "manifest": dict(SNAPSHOT), **record,
        }
        for stem, document in files.items():
            (data / f"{stem}.json").write_text(json.dumps(document))
        manifest = self.base / "ONE.toml"
        manifest.write_text(
            f'[project]\nkey = "ONE"\n\n[[check]]\nid = "the-check"\ncheck = "{name}"\n'
        )
        receipt = self.verifier.run_project("ONE", data, manifest, self.base / "out", quiet=True)
        (row,) = [row for row in receipt["checks"] if row["id"] == "the-check"]
        named = any(line.startswith("the-check ") for line in receipt["failures"])
        self.assertEqual(named, row["result"] == "fail", "a failed check makes the project red")
        return row["result"] == "pass", row["detail"]

    def stories(self, packages, cards):
        return self.check("package_stories", msp={"wbs_nodes": packages}, work={"cards": cards})

    def test_packages_have_own_story_and_scenarios(self):
        """@verify=PROJREQ.1"""
        packages = [package(1), package(2), package(3)]
        passed, detail = self.stories(packages, [
            {"id": "card-1", "spec": spec("A.1", "SHARED.1")},
            {"id": "card-2", "spec": spec("SHARED.1")},
            {"id": "card-3", "spec": spec("C.1", story=False)},
        ])
        self.assertFalse(passed)
        self.assertIn(
            "scenario SHARED.1 is shared by Package 1 (wp-1) and Package 2 (wp-2)", detail
        )
        self.assertIn("Package 3 (wp-3): has no story", detail)
        self.assertNotIn("A.1", detail)

        own = [
            {"id": "card-1", "spec": spec("A.1")},
            {"id": "card-2", "spec": spec("B.1")},
            {"id": "card-3", "spec": spec("C.1")},
        ]
        passed, detail = self.stories(packages, own)
        self.assertTrue(passed, detail)
        self.assertIn("3 work package(s)", detail)

        own[1]["spec"] = spec()
        passed, detail = self.stories(packages, own)
        self.assertFalse(passed)
        self.assertEqual(detail, "Package 2 (wp-2): has no scenario")

    def test_unreadable_packages_fail(self):
        """@verify=PROJREQ.2"""
        card = {"id": "card-1", "spec": spec("A.1")}
        cases = {
            "project ONE has no work package": ([package(1, project_id=OTHER)], [card]),
            "Package 2 (wp-2): its card card-2 could not be read": ([package(1), package(2)], [card]),
            "its card None could not be read": ([package(1, card_id=None)], [card]),
            "carries no spec that could be read": ([package(1)], [{"id": "card-1", "spec": None}]),
            "the snapshot carries no wbs_nodes": (None, [card]),
            "the cards of the work packages could not be read": ([package(1)], None),
        }
        for reason, (packages, cards) in cases.items():
            passed, detail = self.stories(packages, cards)
            self.assertFalse(passed, reason)
            self.assertIn(reason, detail)
        passed, detail = self.stories([package(1)], [card])
        self.assertTrue(passed, detail)

    def test_closed_phase_mandatory_documents_approved(self):
        """@verify=PROJREQ.3"""

        def phases(document, node="accepted", **missing):
            record = {
                "phase_nodes": [
                    {"project_id": PROJECT, "phase_code": "b", "status": node, "title": "Phase b"},
                    {"project_id": PROJECT, "phase_code": "c", "status": "open", "title": "Phase c"},
                ],
                "standard": [
                    {"id": "type-map", "key": "capability_map", "phase_code": "b",
                     "plateau": "hld", "mandatory": True},
                    {"id": "type-data", "key": "data_catalog", "phase_code": "c",
                     "plateau": "hld", "mandatory": True},
                ],
                "profiles": [
                    {"id": "profile", "status": "adopted", "version": 1, "adopted_at": "2026-12-01",
                     "artifact_requirements": {"b": {"hld": ["capability_map"]}}},
                ],
                "artifacts": [
                    {"project_id": PROJECT, "phase_code": "b", "artifact_type_id": "type-map",
                     "status": document},
                    # Somebody else's approved document proves nothing here.
                    {"project_id": OTHER, "phase_code": "b", "artifact_type_id": "type-map",
                     "status": "approved"},
                ],
            }
            return self.check("phase_documents", architecture={**record, **missing})

        passed, detail = phases("draft")
        self.assertFalse(passed)
        self.assertEqual(detail, "phase b is closed without an approved capability_map (draft)")
        passed, detail = phases("approved")
        self.assertTrue(passed, detail)
        self.assertIn("closed phase(s) b", detail)
        passed, detail = phases("draft", node="open")
        self.assertTrue(passed, detail)
        self.assertEqual(detail, "no closed phase (2 phase row(s) read)")
        for name in ("phase_nodes", "artifacts"):
            passed, detail = phases("approved", **{name: None})
            self.assertFalse(passed)
            self.assertIn(f"the snapshot carries no {name}", detail)

    def repairs(self, *packages):
        """The list of open repairs as its producer writes it."""
        document = {
            "schema": "conveyor-rework/v1", **SNAPSHOT,
            "covers": {"projects": ["ONE"], "excluded": []}, "packages": list(packages),
            "summary": {"packages": len(packages), "open": len(packages)},
            "audit": {"ran": True, "found": len(packages)}, "derivation": {"inputs": None},
        }
        document["derivation"]["content"] = self.register.content_digest(document)
        return document

    def test_missing_open_repairs_list_is_error(self):
        """@verify=PROJREQ.7"""
        using = ("product_findings", "artefact_standard", "rework_resolution")

        def results(**record):
            out = {}
            for name in using:
                self.verifier._REWORK_CACHE = self.verifier._REWORK_ERROR = None
                out[name] = self.check(name, **record)
            return out

        without_a_list = {k: v for k, v in self.repairs().items() if k != "packages"}
        for record, why in (({}, "no register"), ({"rework": without_a_list}, "no package list")):
            for name, (passed, detail) in results(**record).items():
                self.assertFalse(passed, f"{name} passed without the list: {detail}")
                self.assertIn(why, detail, name)
                self.assertNotRegex(detail, r"(?i)\bno (open|unresolved|due)\b", name)

        for name, (passed, detail) in results(rework=self.repairs()).items():
            self.assertTrue(passed, f"{name}: {detail}")
        repair = {
            "key": "repair-1", "status": "open", "severity": "P0", "standard": "PMP",
            "owner_project": "ONE",
        }
        for name, (passed, detail) in results(rework=self.repairs(repair)).items():
            self.assertFalse(passed, name)
            self.assertIn("repair-1", detail)

    def calls(self, runs, steps=(), by_run=()):
        inference = {"by_project": []} if by_run is None else {"by_run": list(by_run)}
        work = {"runs": runs, "run_steps": None if steps is None else list(steps)}
        return self.check("model_calls", work=work, measure={"inference": inference})

    def test_model_calls_recorded_with_budget(self):
        """@verify=PROJREQ.5"""
        runs = [{"id": f"run-{n}", "project_id": PROJECT} for n in (1, 2, 3)]
        steps = [
            {"run_id": "run-1", "action": "agent.run", "status": "succeeded"},
            {"run_id": "run-2", "action": "agent.run", "status": "succeeded"},
            {"run_id": "run-3", "action": "cards.move", "status": "succeeded"},
        ]
        good = [
            {"run_id": "run-1", "calls": 2, "budget_usd": "1.50"},
            {"run_id": "run-2", "calls": 1, "budget_usd": 2},
        ]
        passed, detail = self.calls(runs, steps, good)
        self.assertTrue(passed, detail)
        self.assertIn("3 run(s) counted with 3 model call(s)", detail)

        passed, detail = self.calls(runs, steps, [good[0], {**good[1], "calls": 0}])
        self.assertFalse(passed)
        self.assertEqual(detail, "run run-2 called a model without a record")
        for budget in (None, 0, "", True):
            passed, detail = self.calls(runs, steps, [{**good[0], "budget_usd": budget}, good[1]])
            self.assertFalse(passed, budget)
            self.assertEqual(detail, "run run-1 called a model without a budget")
        # A recorded call counts also when no step of the run says so.
        passed, detail = self.calls(runs, steps, [*good, {"run_id": "run-3", "calls": 1}])
        self.assertFalse(passed)
        self.assertEqual(detail, "run run-3 called a model without a budget")

    def test_zero_model_calls_counted(self):
        """@verify=PROJREQ.6"""
        passed, detail = self.calls([{"id": "run-9", "project_id": OTHER}])
        self.assertTrue(passed, detail)
        self.assertIn("0 runs counted", detail)

        passed, detail = self.calls(None)
        self.assertFalse(passed)
        self.assertIn("the runs could not be read", detail)
        runs = [{"id": "run-1", "project_id": PROJECT}]
        passed, detail = self.calls(runs, steps=None)
        self.assertFalse(passed)
        self.assertIn("the steps of the runs could not be read", detail)
        passed, detail = self.calls(runs, by_run=None)
        self.assertFalse(passed)
        self.assertIn("the model calls of 1 run(s) were not counted", detail)


if __name__ == "__main__":
    unittest.main()
