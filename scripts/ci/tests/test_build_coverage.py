#!/usr/bin/env python3
"""The coverage record's own test — #2167 PROJ.5.

A project that measures no tables, actions or modules must not read `built`: it carries an
explicit disposition (behavioural with an open unit, document-only with its output, or archived)
and the coverage record names the gap. The rule is proved offline by the builder's self-test; the
committed record is checked against the tree by `--check`.

    python3 scripts/ci/tests/test_build_coverage.py
"""

from __future__ import annotations

import datetime as dt
import importlib.util
import json
import pathlib
import subprocess
import sys
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
BUILDER = ROOT / "scripts" / "build-coverage.py"


def run(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, "-I", str(BUILDER), *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )


class ZeroMeasuredProject(unittest.TestCase):
    # @verify=PROJ.5
    def test_a_zero_measured_project_is_disposed_not_built(self) -> None:
        # The builder's self-test proves the zero-measured disposition and the probe window on
        # fixtures; it exits non-zero when either rule regresses.
        result = run("--self-test")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertIn("zero-measured disposition", result.stdout)

    # @verify=PROJ.5
    def test_the_committed_record_is_current(self) -> None:
        # The committed coverage record must agree with the tree; a zero-measured project that
        # still reads `built` reds here with its id named.
        result = run("--check")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)

    # @verify=PRJ.P4.2
    def test_proven_projects_equal_the_green_receipts(self) -> None:
        # #3130 introduced claim truth: a green in-window receipt is NECESSARY but not sufficient
        # for PROVEN, because open acceptance or an open/unpublished closure review withholds it.
        # The receipt half stays strict — every PROVEN project carries a green receipt, no
        # project is PROVEN on a red/absent/expired receipt, and every green receipt that is NOT
        # PROVEN carries its recorded withholding reason. Where the design-pack snapshot is
        # materialised, each green receipt is checked against the full claim-truth rule: a
        # PROVEN row must have no problem and a withheld row must have one.
        ledger = json.loads((ROOT / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8"))
        rows = {row["subject"]: row for row in ledger["rows"] if row.get("kind") == "project"}
        spec = importlib.util.spec_from_file_location("verify_claims", ROOT / "scripts" / "verify-claims.py")
        verify_claims = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(verify_claims)
        now = dt.datetime.now(dt.timezone.utc)
        window = int(ledger.get("evidence_window_days", 30))
        green: list[str] = []
        withheld: list[str] = []
        for key, row in rows.items():
            path = ROOT / "docs" / "evidence" / "rework" / f"{key}.json"
            if not path.is_file():
                self.assertNotEqual(row["verdict"], "PROVEN", f"{key} is PROVEN without a receipt")
                continue
            receipt = json.loads(path.read_text(encoding="utf-8"))
            problem = verify_claims.project_receipt_problem(receipt, key, now, window)
            if problem is None:
                green.append(key)
                if row["verdict"] == "PROVEN":
                    self.assertIsNone(
                        row.get("remediation_issue"),
                        f"{key} is PROVEN with a remediation owner",
                    )
                else:
                    withheld.append(key)
                    self.assertTrue(
                        str(row.get("reason") or "").strip(),
                        f"{key} has a green receipt but is {row['verdict']!r} with no reason",
                    )
            else:
                self.assertNotEqual(
                    row["verdict"], "PROVEN", f"{key} is PROVEN on a non-green receipt: {problem}"
                )
        proven = sum(1 for row in rows.values() if row["verdict"] == "PROVEN")
        self.assertLessEqual(proven, len(green), "PROVEN count exceeds the green in-window receipts")
        self.assertEqual(
            len(withheld),
            len(green) - proven,
            "a green receipt is neither PROVEN nor a withheld UNPROVEN row",
        )
        snapshot = ROOT / "docs" / "design" / "data" / "programme.json"
        if snapshot.is_file():
            claim_truth = verify_claims.load_claim_truth()
            approvals, decisions = claim_truth.load_work_records(ROOT)
            for key in green:
                row = rows[key]
                manifest_path = ROOT / "acceptance" / "programme" / f"{key}.toml"
                if not manifest_path.is_file():
                    self.assertNotEqual(
                        row["verdict"], "PROVEN", f"{key} is PROVEN with no acceptance manifest"
                    )
                    continue
                manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
                receipt_path = ROOT / "docs" / "evidence" / "rework" / f"{key}.json"
                receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
                project_row = claim_truth.load_project_row(ROOT, key)
                seed_row = claim_truth.load_seed_row(ROOT, key)
                project_id = (
                    str(project_row.get("id"))
                    if isinstance(project_row, dict) and project_row.get("id")
                    else None
                )
                problems = claim_truth.project_claim_problems(
                    manifest=manifest,
                    receipt_problem=verify_claims.project_receipt_problem(
                        receipt, key, now, window
                    ),
                    closure_reviews=claim_truth.load_closure_reviews(ROOT, key, project_id),
                    approvals=approvals,
                    decisions=decisions,
                    project_id=project_id,
                    project_row=project_row,
                    seed_row=seed_row,
                )
                if row["verdict"] == "PROVEN":
                    self.assertEqual(problems, [], f"{key} is PROVEN against claim truth: {problems}")
                else:
                    self.assertNotEqual(
                        problems, [], f"{key} is withheld without a claim-truth problem"
                    )
        # A green CI conclusion with no receipt does not earn `built`: the covered status is
        # downgraded unless the claim row is PROVEN and inside the window.
        builder_spec = importlib.util.spec_from_file_location("build_coverage", BUILDER)
        builder = importlib.util.module_from_spec(builder_spec)
        builder_spec.loader.exec_module(builder)
        status, _gap, proof = builder.proven(
            {}, "project:X", "built", window=window, now=now
        )
        self.assertEqual((status, proof), ("unproven", "NONE"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
