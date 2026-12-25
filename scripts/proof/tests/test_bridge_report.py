#!/usr/bin/env python3
"""Offline controls for the computed classification (#2675, #2720)."""

from __future__ import annotations

import hashlib
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "bridge-report.py"
SPEC = importlib.util.spec_from_file_location("bridge_report", SCRIPT)
bridge_report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bridge_report)


def write_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data), encoding="utf-8")


def make_root(
    tmp: Path,
    *,
    extra_evidence: dict | None = None,
    action: str = "cards.move",
    actions_registry: list[str] | None = None,
    gaps: dict[str, str] | None = None,
) -> Path:
    ids = [f"svc-{i:02d}.1" for i in range(1, 178)]
    gaps = gaps or {}
    contracts = [
        {
            "verify": verify_id,
            "service": "AS-01",
            "action": action,
            "then": [],
        }
        for verify_id in ids
        if verify_id not in gaps
    ]
    write_json(
        tmp / "proof/contracts/contracts.json",
        {
            "schema": "conveyor.acceptance-contracts/v1",
            "sources": [
                {
                    "path": "docs/plans/architecture/services/AS-01-portfolio-and-in-flight.md",
                    "sha256": "0" * 64,
                    "scenarios": len(ids),
                }
            ],
            "contracts": contracts,
            "gaps": [
                {"verify": verify_id, "service": "AS-01", "reason": reason}
                for verify_id, reason in gaps.items()
            ],
        },
    )
    write_json(
        tmp / "docs/design/data/actions.json",
        {"version": 1, "actions": actions_registry if actions_registry is not None else [action]},
    )
    # The witness inputs a probe record digests; the fixture creates them so a record binds.
    for rel in (
        "proof/audit/witnesses/proof_bridge.py",
        "crates/actions/tests/proof_bridge_witnesses.rs",
    ):
        path = tmp / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("// fixture\n", encoding="utf-8")
    source = tmp / "crates/actions/src/cards.rs"
    source.parent.mkdir(parents=True, exist_ok=True)
    source.write_text("// fixture cards source\n", encoding="utf-8")
    registry = actions_registry if actions_registry is not None else [action]
    extraction_wall = {
        verify_id: {
            "blocker": "DB effect boundary",
            "next_leaf": "none: effect boundary in the fixture (crates/actions/src/cards.rs)",
        }
        for verify_id in ids
        if verify_id not in gaps and action in registry
    }
    evidence = {
        "schema": bridge_report.EVIDENCE_SCHEMA,
        "contradicted": {},
        "unimplemented": {},
        "extraction_wall": extraction_wall,
    }
    if extra_evidence:
        for key, value in extra_evidence.items():
            evidence.setdefault(key, {}).update(value)
    write_json(tmp / "proof/classification/evidence.json", evidence)
    return tmp


def probe_record(root: Path, verify: str, **overrides: object) -> None:
    contracts_doc = json.loads((root / "proof/contracts/contracts.json").read_text())
    digests = bridge_report.probe_digests(root, contracts_doc, verify)
    record = {
        "command": f"python3 proof/audit/witnesses/proof_bridge.py {verify}",
        "expect_exit": 1,
        "exit": 1,
        "marker_seen": True,
        "digests": digests,
    }
    record.update(overrides)
    path = root / "proof/classification/probe-results.json"
    write_json(path, {"schema": bridge_report.PROBE_SCHEMA, "probes": {verify: record}})


class ClassificationTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_every_scenario_has_one_status(self) -> None:
        make_root(self.root)
        document, errors = bridge_report.build_classification(self.root)
        self.assertEqual(errors, [])
        self.assertEqual(len(document["scenarios"]), 177)
        self.assertEqual(document["counts"]["extraction-wall"], 177)
        ids = [s["verify"] for s in document["scenarios"]]
        self.assertEqual(ids, sorted(ids))

    def test_gap_is_unformalised(self) -> None:
        make_root(self.root, gaps={"svc-02.1": 'no binding for then step "x"'})
        document, errors = bridge_report.build_classification(self.root)
        self.assertEqual(errors, [])
        entry = next(s for s in document["scenarios"] if s["verify"] == "svc-02.1")
        self.assertEqual(entry["status"], "unformalised")
        self.assertIn("no binding", entry["evidence"]["reason"])

    def test_absent_action_derives_unimplemented(self) -> None:
        make_root(self.root, actions_registry=["other.action"])
        document, errors = bridge_report.build_classification(self.root)
        self.assertEqual(errors, [])
        entry = document["scenarios"][0]
        self.assertEqual(entry["status"], "unimplemented")
        self.assertEqual(entry["evidence"]["absent_actions"], ["cards.move"])

    def test_absent_action_cannot_be_labelled_extraction_wall(self) -> None:
        make_root(self.root, actions_registry=["other.action"])
        document, errors = bridge_report.build_classification(self.root)
        self.assertEqual(errors, [])
        entry = document["scenarios"][0]
        self.assertEqual(entry["status"], "unimplemented", "registry absence overrides the hand label")

    def test_contradicted_requires_a_command(self) -> None:
        make_root(
            self.root,
            extra_evidence={"contradicted": {"svc-01.1": {"required": "409", "observed": "412"}}},
        )
        document, errors = bridge_report.build_classification(self.root)
        self.assertTrue(any("no executable command" in e for e in errors), errors)

    def test_contradicted_without_a_probe_record_fails(self) -> None:
        make_root(
            self.root,
            extra_evidence={
                "contradicted": {
                    "svc-01.1": {
                        "command": "python3 proof/audit/witnesses/proof_bridge.py svc-01.1",
                        "required": "409",
                        "observed": "412",
                    }
                }
            },
        )
        document, errors = bridge_report.build_classification(self.root)
        self.assertTrue(
            any("svc-01.1" in e and "recorded probe result" in e for e in errors), errors
        )
        entry = next(s for s in document["scenarios"] if s["verify"] == "svc-01.1")
        self.assertEqual(entry["status"], "contradicted")

    def test_contradicted_with_a_matching_probe_record_passes(self) -> None:
        make_root(
            self.root,
            extra_evidence={
                "contradicted": {
                    "svc-01.1": {
                        "command": "python3 proof/audit/witnesses/proof_bridge.py svc-01.1",
                        "required": "409",
                        "observed": "412",
                    }
                }
            },
        )
        probe_record(self.root, "svc-01.1")
        document, errors = bridge_report.build_classification(self.root)
        self.assertEqual(errors, [])
        entry = next(s for s in document["scenarios"] if s["verify"] == "svc-01.1")
        self.assertEqual(entry["status"], "contradicted")
        self.assertEqual(entry["evidence"]["required"], "409")

    def test_stale_probe_record_fails(self) -> None:
        make_root(
            self.root,
            extra_evidence={
                "contradicted": {
                    "svc-01.1": {
                        "command": "python3 proof/audit/witnesses/proof_bridge.py svc-01.1",
                        "required": "409",
                        "observed": "412",
                    }
                }
            },
        )
        probe_record(self.root, "svc-01.1", exit=0)
        document, errors = bridge_report.build_classification(self.root)
        self.assertTrue(any("svc-01.1" in e and "does not equal" in e for e in errors), errors)

    def test_declared_unimplemented_for_a_present_action_needs_the_executed_probe(self) -> None:
        make_root(
            self.root,
            extra_evidence={
                "unimplemented": {
                    "svc-01.1": {
                        "command": "python3 scripts/proof/absence.py svc-01.1",
                        "detail": "hand authored",
                    }
                }
            },
        )
        document, errors = bridge_report.build_classification(self.root)
        self.assertTrue(
            any("svc-01.1" in e and "absence probe reports the capability present" in e for e in errors),
            errors,
        )

    def test_extraction_wall_citation_must_resolve(self) -> None:
        make_root(
            self.root,
            extra_evidence={
                "extraction_wall": {
                    "svc-01.1": {"blocker": "b", "next_leaf": "leaf (crates/actions/src/missing.rs:1)"}
                }
            },
        )
        document, errors = bridge_report.build_classification(self.root)
        self.assertTrue(any("svc-01.1" in e and "missing path" in e for e in errors), errors)

    def test_extraction_wall_line_must_be_in_range(self) -> None:
        make_root(
            self.root,
            extra_evidence={
                "extraction_wall": {
                    "svc-01.1": {"blocker": "b", "next_leaf": "leaf (crates/actions/src/cards.rs:99)"}
                }
            },
        )
        document, errors = bridge_report.build_classification(self.root)
        self.assertTrue(any("svc-01.1" in e and "outside the file" in e for e in errors), errors)

    def test_spec_mismatch_needs_the_contract_digest(self) -> None:
        make_root(
            self.root,
            extra_evidence={"spec_mismatch": {"svc-01.1": {"reason": "no model"}}},
        )
        document, errors = bridge_report.build_classification(self.root)
        self.assertTrue(
            any("svc-01.1" in e and "contract digest" in e for e in errors), errors
        )

    def test_tree_digest_binds_the_inputs(self) -> None:
        make_root(self.root)
        first, _ = bridge_report.build_classification(self.root)
        evidence_path = self.root / "proof/classification/evidence.json"
        evidence = json.loads(evidence_path.read_text())
        evidence["extraction_wall"]["svc-01.1"]["blocker"] = "different boundary"
        write_json(evidence_path, evidence)
        second, _ = bridge_report.build_classification(self.root)
        self.assertNotEqual(first["tree_sha256"], second["tree_sha256"])
        self.assertEqual(second["tree_sha256"], bridge_report.tree_digest(Path(self.root)))

    def test_render_is_deterministic(self) -> None:
        make_root(self.root)
        first, _ = bridge_report.build_classification(self.root)
        second, _ = bridge_report.build_classification(self.root)
        self.assertEqual(bridge_report.render(first), bridge_report.render(second))


if __name__ == "__main__":
    unittest.main()
