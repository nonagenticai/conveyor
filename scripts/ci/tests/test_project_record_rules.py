#!/usr/bin/env python3
"""The rules in scripts/ci/project_record_rules.py accept a good record and name each fault.

Every test writes a small snapshot, runs the command a manifest runs, and reads its exit code and
its findings. Each fault is one change to a record that passes, so a rule that stops looking fails.

    python3 -I scripts/ci/tests/test_project_record_rules.py
"""

from __future__ import annotations

import copy
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "project_record_rules.py"
INVEST = ("independent", "negotiable", "valuable", "estimable", "small", "testable")


def good_record() -> dict:
    scenario = {"key": "a-thing-works", "verify": "FIX-1"}
    spec = {
        "story": {"persona": "a manager", "action": "a check", "benefit": "a fault is seen"},
        "scenarios": [scenario],
        "dor": {name: {"met": True, "evidence": "stated"} for name in INVEST},
        "dod": [{"scenario": "a-thing-works", "verified": True, "evidence": ["run-1"]}],
    }
    package = {"project_id": "p1", "kind": "work_package", "status": "open"}
    phase = {"project_id": "p1", "kind": "phase", "status": "open", "evidence": []}
    return {
        "programme": {"projects": [{"key": "FIX", "id": "p1"}, {"key": "OTHER", "id": "p2"}]},
        "msp": {
            "wbs_nodes": [
                {**package, "id": "wp-1", "title": "FIX — the model", "card_id": "c1"},
                {**package, "id": "wp-2", "title": "FIX — the gate", "card_id": "c2",
                 "status": "accepted"},
                {**phase, "id": "ph-a", "title": "Phase a", "status": "accepted",
                 "evidence": {"artifacts": ["art-a"], "contract": None,
                              "compliance_review": None, "approval": "ap-1"}},
                {**phase, "id": "ph-g", "title": "Phase g",
                 "status": "accepted",
                 "evidence": {"artifacts": ["art-g"], "contract": "dc-1",
                              "compliance_review": "rv-1", "approval": "ap-2"}},
                {**phase, "id": "ph-b", "title": "Phase b"},
                {**phase, "id": "ph-x", "title": "FIX — Delivery and closure"},
            ],
            "benefit_profiles": [{
                "id": "b1", "project_id": "p1",
                "baseline": {"value": 0.0, "unit": "packages", "measured_at": "2026-12-29",
                             "method": "a count of the live rows",
                             "evidence": {"value": 0.0, "instrument": "wbs.list"}},
            }],
        },
        "work": {"cards": [{"id": "c1", "spec": spec}, {"id": "c2", "spec": copy.deepcopy(spec)}]},
        "architecture": {
            "contracts": [{
                "id": "dc-1", "project_id": "p1", "kind": "delivery_contract", "status": "live",
                "title": "FIX delivery contract",
                "body": {"scope": ["FIX —  the model", "package wp-2"]},
            }],
            "artifacts": [
                {"id": "art-a", "project_id": "p1", "phase_code": "a", "status": "approved"},
                {"id": "art-g", "project_id": "p1", "phase_code": "g", "status": "approved"},
                {"id": "art-b", "project_id": "p1", "phase_code": "b", "status": "draft"},
                {"id": "art-c", "project_id": "p2", "phase_code": "c", "status": "approved"},
            ],
        },
    }


class RuleTest(unittest.TestCase):
    rule = ""

    def setUp(self) -> None:
        self.record = good_record()
        self.nodes = {node["id"]: node for node in self.record["msp"]["wbs_nodes"]}
        self.contract = self.record["architecture"]["contracts"][0]
        self.specs = [card["spec"] for card in self.record["work"]["cards"]]
        self.baseline = self.record["msp"]["benefit_profiles"][0]["baseline"]

    def run_rule(self, project: str = "FIX") -> tuple[int, list[str]]:
        with tempfile.TemporaryDirectory(prefix="record-rules-") as directory:
            for name, document in self.record.items():
                Path(directory, f"{name}.json").write_text(json.dumps(document), encoding="utf-8")
            done = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), self.rule, "--project", project,
                 "--snapshot", directory],
                capture_output=True, text=True, check=False,
            )
        return done.returncode, [
            line.removeprefix(f"{self.rule}: ") for line in done.stderr.splitlines()
        ]

    def assert_follows(self) -> None:
        self.assertEqual(self.run_rule(), (0, []))

    def assert_faults(self, *faults: str) -> None:
        self.assertEqual(self.run_rule(), (1, list(faults)))

    def assert_unjudgeable(self, reason: str, project: str = "FIX") -> None:
        self.assertEqual(self.run_rule(project), (2, [reason]))


class ContractNamesPackages(RuleTest):
    """@verify=CTR-5"""

    rule = "contract-packages"

    def test_a_package_named_by_title_and_one_named_by_id(self) -> None:
        self.assert_follows()

    def test_a_package_the_contract_leaves_out(self) -> None:
        self.contract["body"]["scope"].pop()
        self.assert_faults("the live delivery contract does not name wp-2 (FIX — the gate)")

    def test_part_of_a_title_does_not_name_a_package(self) -> None:
        self.contract["body"]["scope"][0] = "FIX"
        self.assert_faults("the live delivery contract does not name wp-1 (FIX — the model)")

    def test_a_cancelled_package_needs_no_mention(self) -> None:
        self.contract["body"]["scope"].pop()
        self.nodes["wp-2"]["status"] = "cancelled"
        self.assert_follows()

    def test_a_superseded_or_other_contract_does_not_count(self) -> None:
        for field, value in (
            ("status", "superseded"), ("kind", "statement_of_intent"), ("project_id", "p2")
        ):
            with self.subTest(field=field):
                self.setUp()
                self.contract[field] = value
                self.assert_faults("FIX has no live delivery contract")

    def test_a_project_without_packages_is_not_a_pass(self) -> None:
        self.assert_unjudgeable("OTHER has no open or accepted work package", "OTHER")


class ClaimedPhasesWentThroughTheGate(RuleTest):
    """@verify=ADM-5"""

    rule = "phase-evidence"

    def test_accepted_phases_with_their_evidence(self) -> None:
        self.assert_follows()

    def test_an_accepted_phase_with_empty_evidence(self) -> None:
        self.nodes["ph-a"]["evidence"] = []
        self.assert_faults(
            "phase a is accepted and cites no artefact", "phase a is accepted and cites no approval"
        )

    def test_approved_artefacts_for_a_phase_that_is_still_open(self) -> None:
        self.nodes["ph-a"].update(status="open", evidence=[])
        self.assert_faults("phase a has approved artefacts and is still open")

    def test_approved_artefacts_for_a_phase_without_a_node(self) -> None:
        self.nodes["ph-a"]["status"] = "cancelled"
        self.assert_faults("phase a has approved artefacts and no phase node")

    def test_a_cited_artefact_that_is_not_approved_for_the_phase(self) -> None:
        self.nodes["ph-a"]["evidence"]["artifacts"].append("art-b")
        self.assert_faults("phase a cites art-b, which is not its approved artefact")

    def test_phase_g_needs_its_contract_and_its_review(self) -> None:
        self.nodes["ph-g"]["evidence"].update(contract=None, compliance_review=None)
        self.assert_faults(
            "phase g is accepted and cites no contract",
            "phase g is accepted and cites no compliance_review",
        )

    def test_a_project_that_claims_no_phase_is_not_a_pass(self) -> None:
        self.record["architecture"]["artifacts"] = []
        for node in ("ph-a", "ph-g"):
            self.nodes[node]["status"] = "open"
        self.assert_unjudgeable("FIX claims no ADM phase")


class PackagesAreDeliveryItems(RuleTest):
    """@verify=DI-OWN"""

    rule = "delivery-items"

    def test_an_open_and_an_accepted_package_that_follow_the_standard(self) -> None:
        self.assert_follows()

    def test_an_open_package_needs_no_verified_row_yet(self) -> None:
        self.specs[0]["dod"] = []
        self.assert_follows()

    def test_a_package_without_a_spec(self) -> None:
        del self.record["work"]["cards"][0]["spec"]
        self.assert_faults("wp-1 (FIX — the model) has no valid spec")

    def test_a_package_without_a_card(self) -> None:
        self.nodes["wp-1"]["card_id"] = None
        self.assert_faults("wp-1 (FIX — the model) has no valid spec")

    def test_a_blank_story_part_and_an_untagged_scenario(self) -> None:
        self.specs[0]["story"]["benefit"] = " "
        self.specs[0]["scenarios"][0]["verify"] = ""
        self.assert_faults(
            "wp-1 (FIX — the model) has an incomplete story",
            "wp-1 (FIX — the model) has a scenario without a @verify id",
        )

    def test_no_scenario_and_an_unmet_readiness_criterion(self) -> None:
        self.specs[0]["scenarios"] = []
        self.specs[0]["dor"]["independent"]["met"] = False
        del self.specs[0]["dor"]["small"]
        self.assert_faults(
            "wp-1 (FIX — the model) has no scenario",
            "wp-1 (FIX — the model) is not ready: independent, small",
        )

    def test_an_accepted_package_whose_scenario_is_not_verified(self) -> None:
        fault = "wp-2 (FIX — the gate) is accepted and scenario a-thing-works is not verified"
        for change in ({"verified": False}, {"evidence": []}, {"scenario": "another"}):
            with self.subTest(change=change):
                self.setUp()
                self.specs[1]["dod"][0].update(change)
                self.assert_faults(fault)


class BenefitBaselineIsMeasured(RuleTest):
    """@verify=BEN-OWN"""

    rule = "benefit-baseline"

    def test_a_zero_that_an_instrument_read(self) -> None:
        self.assert_follows()

    def test_an_invented_zero(self) -> None:
        for evidence in (None, "not measured", {}, {"value": 0.0}):
            with self.subTest(evidence=evidence):
                self.baseline["evidence"] = evidence
                self.assert_faults("benefit b1 baseline 0 names no instrument that read it")

    def test_a_value_the_evidence_did_not_record(self) -> None:
        self.baseline["value"] = 3
        self.assert_faults("benefit b1 baseline 3 is not the value its evidence recorded")

    def test_a_baseline_without_a_date_or_a_number(self) -> None:
        del self.baseline["measured_at"]
        self.assert_faults("benefit b1 baseline lacks measured_at")
        self.baseline["value"] = "none"
        self.assert_faults("benefit b1 has no numeric baseline value")

    def test_a_sentence_in_place_of_a_baseline(self) -> None:
        self.record["msp"]["benefit_profiles"][0]["baseline"] = "zero today"
        self.assert_faults("benefit b1 has no structured baseline")

    def test_a_project_without_a_profile(self) -> None:
        self.record["msp"]["benefit_profiles"][0]["project_id"] = "p2"
        self.assert_faults("FIX has no benefit profile")


del RuleTest  # the shared base has no test of its own; an empty class is refused as evidence


if __name__ == "__main__":
    unittest.main()
