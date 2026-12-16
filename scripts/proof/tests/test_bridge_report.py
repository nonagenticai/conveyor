#!/usr/bin/env python3
"""Offline controls for the computed classification (#2675)."""

from __future__ import annotations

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


def make_root(tmp: Path, *, extra_evidence: dict | None = None, action: str = "cards.move", actions_registry: list[str] | None = None, gaps: dict[str, str] | None = None) -> Path:
    ids = [f"svc-{i:02d}.1" for i in range(1, 58)]
    gaps = gaps or {}
    contracts = [
        {
            "verify": verify_id,
            "service": "AS-01",
            "action": action,
            "then": [],
        }
        for i, verify_id in enumerate(ids)
        if verify_id not in gaps
    ]
    write_json(
        tmp / "proof/contracts/contracts.json",
        {
            "schema": "conveyor.acceptance-contracts/v1",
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
    extraction_wall = {
        verify_id: {"blocker": "DB effect boundary", "next_leaf": "pure leaf"}
        for verify_id in ids
        if verify_id not in gaps
    }
    evidence = {
        "schema": bridge_report.EVIDENCE_SCHEMA,
        "contradicted": {},
        "unimplemented": {},
        "extraction_wall": extraction_wall,
    }
    if extra_evidence:
        for key, value in extra_evidence.items():
            evidence[key].update(value)
    write_json(tmp / "proof/classification/evidence.json", evidence)
    return tmp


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
        self.assertEqual(len(document["scenarios"]), 57)
        self.assertEqual(document["counts"]["extraction-wall"], 57)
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

    def test_contradicted_requires_a_command(self) -> None:
        make_root(
            self.root,
            extra_evidence={"contradicted": {"svc-01.1": {"required": "409", "observed": "412"}}},
        )
        document, errors = bridge_report.build_classification(self.root)
        self.assertTrue(any("no executable command" in e for e in errors), errors)

    def test_contradicted_with_command_is_status(self) -> None:
        make_root(
            self.root,
            extra_evidence={
                "contradicted": {
                    "svc-01.1": {
                        "command": "python3 proof/classification/probes/svc-01.1.py",
                        "required": "409",
                        "observed": "412",
                    }
                }
            },
        )
        document, errors = bridge_report.build_classification(self.root)
        self.assertEqual(errors, [])
        entry = next(s for s in document["scenarios"] if s["verify"] == "svc-01.1")
        self.assertEqual(entry["status"], "contradicted")
        self.assertEqual(entry["evidence"]["required"], "409")

    def test_render_is_deterministic(self) -> None:
        make_root(self.root)
        first, _ = bridge_report.build_classification(self.root)
        second, _ = bridge_report.build_classification(self.root)
        self.assertEqual(bridge_report.render(first), bridge_report.render(second))


if __name__ == "__main__":
    unittest.main()
