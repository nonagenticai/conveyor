#!/usr/bin/env python3
"""S5 proof-gate policy controls (#3002 REM.3).

S5 makes the proof gate policy live and visible: the S5 definition names the policy and the
canonical link-grade vocabulary (`assumed < traced < extracted`), trace facts classify as
`traced` without a caller-supplied grade, `extracted` ingestion is refused on the action plane
until an extraction producer record exists, and the proof surfaces classify the policy gap.

Run directly (`python3 scripts/proof/tests/test_proof_policy.py`) or under pytest.
"""

from __future__ import annotations

import importlib.util
import json
import pathlib
import re
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "proof"))

import certificate  # noqa: E402


def _load(name: str, relative: str):
    path = ROOT / relative
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


trace = _load("conveyor_proof_trace", "scripts/proof/trace.py")


class ProofPolicyTests(unittest.TestCase):
    def test_s5_definition_states_policy_and_canonical_vocabulary(self):
        """The S5 plan defines the gate policy, seeding action, ingestion and surface gap."""
        text = (ROOT / "docs/plans/proof-bridge.md").read_text(encoding="utf-8")
        self.assertRegex(text, r"(?m)^## S5\b", "the S5 section is defined")
        self.assertIn("assumed < traced < extracted", text)
        self.assertNotIn(
            "assumed < traced < refined",
            text,
            "the link-grade vocabulary is assumed | traced | extracted",
        )
        for needle in (
            "proof_policy",
            "required_link_grade",
            "development_projects.charter",
            "charter_unit",
            "proof_link_grade_not_produced",
            "proofs.catalogue",
            "PROOF-POLICY",
            "policy_gap",
        ):
            self.assertIn(needle, text, f"S5 definition names {needle}")

    def test_link_grade_vocabulary_matches_store_and_action_plane(self):
        """One canonical link-grade vocabulary and no `extracted` emission on this plane."""
        store = (ROOT / "crates/store/src/proof.rs").read_text(encoding="utf-8")
        enum = re.search(r"pub enum LinkGrade \{(.*?)\n\}", store, re.S)
        self.assertIsNotNone(enum, "the LinkGrade enum exists")
        variants = re.findall(r"(?m)^\s*(Assumed|Traced|Extracted),", enum.group(1))
        self.assertEqual(
            variants,
            ["Assumed", "Traced", "Extracted"],
            "the policy order is assumed < traced < extracted",
        )
        for variant, spelling in (
            ("Assumed", "assumed"),
            ("Traced", "traced"),
            ("Extracted", "extracted"),
        ):
            self.assertIn(f'"{spelling}" => Some(Self::{variant})', store)

        action = (ROOT / "crates/actions/src/proof/mod.rs").read_text(encoding="utf-8")
        start = action.index("fn derived_link_grade")
        body = action[start : action.index("\n}\n", start) + 3]
        self.assertIn("LinkGrade::Traced", body)
        self.assertIn("LinkGrade::Assumed", body)
        self.assertNotIn(
            "LinkGrade::Extracted",
            body,
            "the action plane never derives extracted evidence",
        )
        self.assertIn("fn facts_claim_extracted", action)
        self.assertIn('"proof_link_grade_not_produced"', action)
        for field in (
            'facts.get("link_grade")',
            'facts.get("grade")',
            'facts.get("backend")',
            'facts.pointer("/link/link_grade")',
            'facts.pointer("/link/grade")',
            'facts.pointer("/link/backend")',
        ):
            self.assertIn(field, action, f"the refusal checks {field}")

    def test_policy_gap_surface_is_wired(self):
        """The catalogue classifies a required policy gap from the close gate's evaluation."""
        action = (ROOT / "crates/actions/src/proof/mod.rs").read_text(encoding="utf-8")
        self.assertIn("fn policy_gap_entries", action)
        self.assertIn('"classification": "policy_gap"', action)
        self.assertIn('"verify": "PROOF-POLICY"', action)
        self.assertIn("evaluate_unit_policy", action)
        self.assertIn("list_required_proof_policies_tx", action)
        facts = (ROOT / "crates/actions/src/proof/facts.rs").read_text(encoding="utf-8")
        self.assertIn("pub async fn evaluate_unit_policy", facts)
        self.assertIn("resolve_lean_proof", facts)
        store = (ROOT / "crates/store/src/development.rs").read_text(encoding="utf-8")
        self.assertIn("pub async fn list_required_proof_policies_tx", store)
        self.assertIn("required = true", store)

    def test_trace_facts_classify_as_traced_without_a_caller_grade(self):
        """The trace producer emits `kind: trace` facts and no link-grade claim; the engine
        derives `traced` (#2580, #3002 S5)."""
        pilot_trace = ROOT / "proof/trace/pilot/svc-10.2.jsonl"
        pilot_scenario = ROOT / "proof/trace/pilot/svc-10.2.scenario.json"
        facts, spec_name = trace.build_facts(pilot_trace, pilot_scenario)
        self.assertEqual(facts["kind"], "trace")
        self.assertEqual(spec_name, "docs/SPEC_V2.md")
        canonical = trace.canonical(facts)
        self.assertNotIn('"link_grade"', canonical)
        self.assertNotIn('"extracted"', canonical)
        source = trace.render_lean(facts, trace.DEFAULT_THEOREM)
        self.assertIn(
            f"theorem {trace.DEFAULT_THEOREM} : conforms traceRequirements "
            "traceEvents = true := by decide",
            source,
        )
        self.assertNotIn("native_decide", source)

    def test_trace_producer_refuses_an_uncommitted_verify_id(self):
        """A trace descriptor cannot certify an uncommitted or invented scenario id."""
        pilot_trace = ROOT / "proof/trace/pilot/svc-10.2.jsonl"
        scenario = json.loads(
            (ROOT / "proof/trace/pilot/svc-10.2.scenario.json").read_text(encoding="utf-8")
        )
        scenario["verify"] = "NOT-A-COMMITTED-TAG"
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "scenario.json"
            path.write_text(json.dumps(scenario), encoding="utf-8")
            with self.assertRaises(trace.TraceError):
                trace.build_facts(pilot_trace, path)

    def test_acceptance_certificates_require_a_refined_verifier_record(self):
        """The producer-record path admits only `grade: refined` certificates backed by a valid
        verifier record; an `extracted` grade claim is refused."""
        for path in sorted((ROOT / "proof/certificates").glob("*.json")):
            self.assertEqual(
                certificate.verify_certificate(ROOT, path),
                [],
                f"{path.name} verifies against its producer record",
            )
        original = json.loads(
            (ROOT / "proof/certificates/svc-10.2.json").read_text(encoding="utf-8")
        )
        original["grade"] = "extracted"
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "svc-10.2.json"
            path.write_text(json.dumps(original), encoding="utf-8")
            errors = certificate.verify_certificate(ROOT, path)
        self.assertTrue(
            any("grade must be refined with method aeneas" in error for error in errors),
            errors,
        )


if __name__ == "__main__":
    unittest.main()
