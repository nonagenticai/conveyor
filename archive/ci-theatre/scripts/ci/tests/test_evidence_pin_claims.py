#!/usr/bin/env python3
"""Regression tests for the refreshed LIVE.2 evidence pin and artifact action claims."""

from __future__ import annotations

import json
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def _load(name: str) -> dict:
    return json.loads((ROOT / name).read_text(encoding="utf-8"))


class EvidencePinClaimTests(unittest.TestCase):
    # @verify=EVIDPINS.1
    def test_committed_live_proof_is_the_fresh_live_2_record(self) -> None:
        evidence = _load("docs/evidence/coding-live-proof.json")
        self.assertEqual(evidence["unit"], "conveyor#2785")
        self.assertEqual(evidence["verify"], "LIVE.2")
        self.assertIs(evidence["passed"], True)
        self.assertGreaterEqual(len(evidence["jobs"]), 13)
        self.assertTrue(all(job.get("status") == "succeeded" for job in evidence["jobs"]))
        self.assertIn("duplication", evidence)
        proc = subprocess.run(
            [
                sys.executable,
                "-I",
                "scripts/ci/tests/coding_live_proof.py",
                "--check-evidence",
                "--evidence",
                "docs/evidence/coding-live-proof.json",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertIn("ok: LIVE.2", proc.stdout)

    # @verify=EVIDPINS.2
    def test_coding_jobs_artifacts_read_claim_is_proven(self) -> None:
        claims = {
            row["id"]: row for row in _load("docs/evidence/claims.json")["rows"]
        }
        row = claims["action:coding_jobs.artifacts"]
        self.assertEqual(row["verdict"], "PROVEN")
        detail = row["evidence"]["detail"]
        self.assertEqual(detail["status"], 200)
        self.assertIs(detail["conforms"], True)
        self.assertEqual(detail["input"]["kind"], "duplication_report")
        verifier = (ROOT / "scripts/verify-claims.py").read_text(encoding="utf-8")
        self.assertIn('("coding_jobs.artifacts", "id")', verifier)

    # @verify=EVIDPINS.3
    def test_documents_store_artifact_write_claim_is_proven(self) -> None:
        claims = {
            row["id"]: row for row in _load("docs/evidence/claims.json")["rows"]
        }
        row = claims["action:documents.store_artifact"]
        self.assertEqual(row["verdict"], "PROVEN")
        evidence = row["evidence"]
        self.assertEqual(evidence["test"], "mismatched_artifact_bytes_are_refused")
        self.assertEqual(evidence["run_id"], "50657822260")
        self.assertEqual(
            evidence["revision"], "8a7d8d5ecd007acff98646f8518c4f44538679da"
        )

    # @verify=EVIDPINS.4
    def test_residual_set_has_no_proven_coding_jobs_artifacts_row(self) -> None:
        residuals = _load("scripts/claims/action-residuals.json")["residuals"]
        self.assertNotIn("coding_jobs.artifacts", residuals)
        proc = subprocess.run(
            [sys.executable, "-I", "scripts/claims/action-residuals.py", "--check"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stderr)


if __name__ == "__main__":
    unittest.main()
