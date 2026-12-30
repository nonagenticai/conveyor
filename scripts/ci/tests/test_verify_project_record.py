#!/usr/bin/env python3
"""@verify=S08-ADM-4 @verify=T20-ADM-4 @verify=T20.ROLES @verify=T20.DECISIONS

Fixtures for three record checks in `scripts/verify-project.py`: `phase_evidence`,
`role_reporting_lines` and `decision_accountability`. Each refusal must name what it refuses. The
projects' own state is judged by the same checks in `acceptance/programme/{S08,T20}.toml`.

    python3 -I scripts/ci/tests/test_verify_project_record.py
"""

from __future__ import annotations

import copy
import importlib.util
import json
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location(
    "verify_project_record", ROOT / "scripts" / "verify-project.py"
)
VP = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(VP)

KEY = "FIXTURE"
PROJECT = "project-1"


class RecordCase(unittest.TestCase):
    def snapshot(self, *, architecture=None, approvals=(), organisation=None):
        directory = tempfile.TemporaryDirectory(prefix="verify-record-")
        self.addCleanup(directory.cleanup)
        data = Path(directory.name) / "data"
        docs = Path(directory.name) / "docs"
        data.mkdir()
        docs.mkdir()
        documents = {
            "programme": {"projects": [{"key": KEY, "id": PROJECT, "status": "active"}]},
            "architecture": architecture or {},
            "work": {"approvals": list(approvals)},
            "msp": {},
            "artefacts": {},
            "manifest": {},
        }
        if organisation is not None:
            documents["organisation"] = organisation
        for name, document in documents.items():
            (data / f"{name}.json").write_text(json.dumps(document), encoding="utf-8")
        (docs / "outputs.js").write_text('{"outputs": []}', encoding="utf-8")
        return VP.Snapshot(data)

    def assert_refused(self, result, *reasons: str) -> None:
        passed, detail = result
        self.assertFalse(passed, detail)
        self.assertEqual(detail, "; ".join(reasons))


class PhaseEvidence(RecordCase):
    """S08-ADM-4 and T20-ADM-4."""

    def setUp(self) -> None:
        kinds = {"a": "statement_of_architecture_work", "g": "statement_of_intent"}
        self.architecture = {
            "standard": [
                {"id": f"type-{p}", "key": f"key-{p}", "phase_code": p, "mandatory": True}
                for p in VP.ADM_PHASES
            ],
            "profiles": [
                {
                    "status": "adopted",
                    "contract_kinds": kinds,
                    "artifact_requirements": {"b": {"psa": ["key-b"], "hld": ["key-b", "extra"]}},
                }
            ],
            "contracts": [
                {"id": "soaw", "project_id": PROJECT, "kind": "statement_of_architecture_work"},
                {"id": "soi", "project_id": PROJECT, "kind": "statement_of_intent"},
                {"id": "delivery", "project_id": PROJECT, "kind": "delivery_contract"},
            ],
            "compliance_reviews": [
                {"id": "review", "contract_id": "delivery", "outcome": {"kind": "change"}}
            ],
            "artifacts": [
                {
                    "id": f"art-{p}",
                    "project_id": PROJECT,
                    "phase_code": p,
                    "artifact_type_id": f"type-{p}",
                    "status": "approved",
                }
                for p in VP.ADM_PHASES
            ],
            "phase_nodes": [
                {
                    "project_id": PROJECT,
                    "title": f"Phase {p}",
                    "phase_code": None,
                    "status": "accepted",
                    "evidence": {
                        "artifacts": [f"art-{p}"],
                        "approval": f"approval-{p}",
                        "contract": {"a": "soaw", "g": "delivery"}.get(p),
                        "compliance_review": "review" if p in "gh" else None,
                    },
                }
                for p in VP.ADM_PHASES
            ]
            + [
                {
                    "project_id": PROJECT,
                    "title": "Delivery and closure",
                    "status": "accepted",
                    "evidence": ["the closure review"],
                }
            ],
        }
        self.approvals = [
            {
                "id": f"approval-{p}",
                "gate": "architecture.phases_advance",
                "status": "approved",
                "project_id": PROJECT,
                "meta": {"proposed_input": {"phase_code": p, "project_id": PROJECT}},
            }
            for p in VP.ADM_PHASES
        ]

    def node(self, phase: str) -> dict:
        return self.architecture["phase_nodes"][VP.ADM_PHASES.index(phase)]

    def judge(self):
        snapshot = self.snapshot(architecture=self.architecture, approvals=self.approvals)
        return VP.check_phase_evidence(snapshot, KEY, {})

    def test_every_phase_passed_the_gate(self) -> None:
        passed, detail = self.judge()
        self.assertTrue(passed, detail)

    def test_an_open_phase_is_named(self) -> None:
        self.node("c")["status"] = "open"
        self.assert_refused(self.judge(), "phase c: open, not accepted")

    def test_an_absent_phase_is_named(self) -> None:
        self.architecture["phase_nodes"].remove(self.node("h"))
        self.assert_refused(self.judge(), "phase h: no phase node")

    def test_a_phase_accepted_without_the_gate_is_named(self) -> None:
        self.node("d")["evidence"] = []
        self.assert_refused(self.judge(), "phase d: it records no gate evidence")

    def test_only_an_approved_review_of_this_phase_and_project_counts(self) -> None:
        approval = self.approvals[VP.ADM_PHASES.index("e")]
        for field, value in (
            ("status", "pending"),
            ("gate", "charter"),
            ("project_id", "project-2"),
            ("meta", {"proposed_input": {"phase_code": "f"}}),
        ):
            with self.subTest(field=field):
                saved = copy.deepcopy(approval)
                approval[field] = value
                self.assert_refused(
                    self.judge(), "phase e: it names no approved review of this phase"
                )
                approval.clear()
                approval.update(saved)

    def test_a_missing_or_draft_mandatory_artefact_is_named(self) -> None:
        artefact = self.architecture["artifacts"][VP.ADM_PHASES.index("b")]
        for field, value in (("status", "draft"), ("project_id", "project-2"), ("id", "other")):
            with self.subTest(field=field):
                saved = dict(artefact)
                artefact[field] = value
                self.assert_refused(self.judge(), "phase b: its evidence lacks key-b")
                artefact.clear()
                artefact.update(saved)

    def test_an_artefact_superseded_later_still_counts(self) -> None:
        self.architecture["artifacts"][0]["status"] = "superseded"
        self.assertTrue(self.judge()[0])

    def test_a_missing_contract_is_named(self) -> None:
        self.node("a")["evidence"]["contract"] = "delivery"
        self.node("g")["evidence"]["contract"] = "soi"
        self.assert_refused(
            self.judge(),
            "phase a: its evidence lacks contract statement_of_architecture_work",
            "phase g: it names no delivery contract of this project",
        )

    def test_a_missing_compliance_review_is_named(self) -> None:
        self.node("g")["evidence"]["compliance_review"] = None
        self.architecture["compliance_reviews"][0]["outcome"] = None
        self.assert_refused(
            self.judge(),
            "phase g: it names no compliance review of this project",
            "phase h: it names no compliance review with an outcome of this project",
        )

    def test_another_phase_node_needs_acceptance_and_evidence(self) -> None:
        other = self.architecture["phase_nodes"][-1]
        other["evidence"] = []
        self.assert_refused(self.judge(), "'Delivery and closure': it records no evidence")
        other["status"] = "open"
        self.assert_refused(self.judge(), "'Delivery and closure': open, not accepted")


def seat(identifier: str, title: str, scope: str, parent: str | None, **fields) -> dict:
    return {
        "id": identifier,
        "chain": "change",
        "title": title,
        "scope_kind": scope,
        "parent_position_id": parent,
        "status": "active",
        **fields,
    }


class RoleReportingLines(RecordCase):
    """T20.ROLES."""

    def setUp(self) -> None:
        self.seats = [
            seat("s1", "Sponsor", "portfolio", None),
            seat("s2", "Programme manager", "programme", "s1"),
            seat("s3", "Project manager", "project", "s2"),
        ]
        self.roles = ["Sponsor", "Programme manager", "Project manager"]

    def judge(self, **organisation):
        snapshot = self.snapshot(organisation=organisation or {"positions": self.seats})
        return VP.check_role_reporting_lines(snapshot, KEY, {"roles": self.roles})

    def test_every_role_reaches_the_top(self) -> None:
        passed, detail = self.judge()
        self.assertTrue(passed, detail)

    def test_a_role_without_an_open_seat_is_named(self) -> None:
        self.seats[2]["status"] = "closed"
        self.roles.append("Business change manager")
        self.assert_refused(
            self.judge(),
            "Project manager: no open seat",
            "Business change manager: no open seat",
        )

    def test_a_line_that_stops_below_the_top_is_named(self) -> None:
        self.seats[1]["parent_position_id"] = None
        reason = "its line ends at 'Programme manager', not at a portfolio seat"
        self.assert_refused(
            self.judge(), f"Programme manager: {reason}", f"Project manager: {reason}"
        )

    def test_a_broken_line_is_named(self) -> None:
        self.roles = ["Project manager"]
        for index, field, value, reason in (
            (2, "parent_position_id", "gone", "its line names the unknown seat gone"),
            (1, "parent_position_id", "s3", "its line loops"),
            (1, "status", "closed", "its line passes the closed seat 'Programme manager'"),
            (1, "chain", "line", "its line leaves its chain"),
        ):
            with self.subTest(reason=reason):
                saved = self.seats[index][field]
                self.seats[index][field] = value
                self.assert_refused(self.judge(), f"Project manager: {reason}")
                self.seats[index][field] = saved

    def test_a_role_with_two_reporting_lines_is_named(self) -> None:
        self.seats.append(seat("s4", "Project Manager", "project", "s1"))
        self.assert_refused(self.judge(), "Project manager: more than one reporting line")

    def test_no_roles_or_no_record_is_refused(self) -> None:
        self.assert_refused(self.judge(jobs=[]), "the snapshot carries no positions")
        self.roles = []
        self.assert_refused(
            self.judge(), "the manifest names no roles, so none is shown to have a reporting line"
        )


class DecisionAccountability(RecordCase):
    """T20.DECISIONS."""

    def setUp(self) -> None:
        self.seats = [seat(f"s{n}", f"Seat {n}", "project", None) for n in range(1, 6)]
        self.rows = [
            {
                "subject_kind": "project",
                "subject_id": PROJECT,
                "letter": letter,
                "position_id": f"s{number}",
            }
            for number, letter in enumerate("ARCI", start=1)
        ]
        self.decisions = [
            {"name": "Accept the charts", "subject_kind": "project", "subject_id": PROJECT}
        ]

    def judge(self):
        snapshot = self.snapshot(
            organisation={"positions": self.seats, "raci_assignments": self.rows}
        )
        return VP.check_decision_accountability(snapshot, KEY, {"decisions": self.decisions})

    def test_a_complete_decision_passes(self) -> None:
        passed, detail = self.judge()
        self.assertTrue(passed, detail)

    def test_a_decision_without_an_accountable_seat_is_named(self) -> None:
        for field, value in (("letter", "R"), ("subject_id", "project-2"), ("position_id", "x")):
            with self.subTest(field=field):
                saved = self.rows[0][field]
                self.rows[0][field] = value
                self.assert_refused(
                    self.judge(), "Accept the charts: 0 accountable seats, not one"
                )
                self.rows[0][field] = saved

    def test_two_accountable_seats_are_named(self) -> None:
        self.rows.append(dict(self.rows[0], position_id="s5"))
        self.assert_refused(self.judge(), "Accept the charts: 2 accountable seats, not one")

    def test_a_closed_seat_and_a_missing_letter_are_named(self) -> None:
        self.seats[1]["status"] = "closed"
        del self.rows[3]
        self.assert_refused(self.judge(), "Accept the charts: no R, I seat")

    def test_no_decisions_or_no_record_is_refused(self) -> None:
        self.rows = None
        self.assert_refused(
            self.judge(), "the snapshot carries no positions or no RACI assignments"
        )
        self.decisions = []
        self.assert_refused(
            self.judge(),
            "the manifest names no decisions, so none is shown to have an accountable seat",
        )


class Manifests(unittest.TestCase):
    """The checks judge the real projects only while the manifests run them at P0."""

    def test_the_projects_run_the_checks(self) -> None:
        expected = {
            "S08": {"phase_evidence"},
            "T20": {"phase_evidence", "role_reporting_lines", "decision_accountability"},
        }
        for key, names in expected.items():
            path = ROOT / "acceptance" / "programme" / f"{key}.toml"
            rows = tomllib.loads(path.read_text(encoding="utf-8"))["check"]
            run = {row.get("check") for row in rows if row.get("severity") == "P0"}
            self.assertLessEqual(names, run & set(VP.CHECKS), key)


if __name__ == "__main__":
    unittest.main()
