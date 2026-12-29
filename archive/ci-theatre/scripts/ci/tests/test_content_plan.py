#!/usr/bin/env python3
"""The CONTENT design pack's executable acceptance (issue #2914).

Each test binds one scenario id of the design issue to the repository command that proves it.
Offline only: no network, no database, no build.
"""

from __future__ import annotations

import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def run(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )


class ContentDesignPlanTest(unittest.TestCase):
    # @verify=content.1
    def test_definition_set_is_substantive(self) -> None:
        result = run("scripts/ci/check-content-plan.py", "--definition")
        self.assertEqual(result.returncode, 0, result.stderr)

    # @verify=content.2
    def test_ownership_and_adoption_are_recorded(self) -> None:
        result = run("scripts/ci/check-content-plan.py", "--continuity")
        self.assertEqual(result.returncode, 0, result.stderr)

    # @verify=content.3
    def test_register_passes_the_offline_model_check(self) -> None:
        result = run("-I", "scripts/model-artefacts.py", "--check", "--project", "CONTENT")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)

    # @verify=content.4
    def test_bpmn_processes_validate_cleanly(self) -> None:
        result = run("scripts/ci/check-content-plan.py", "--bpmn")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)

    # @verify=content.5
    def test_modelling_skills_agree_with_the_profile(self) -> None:
        result = run("-I", "scripts/ci/check-modelling-skills.py", "--all")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)

    # @verify=content.6
    def test_issue_map_groups_the_plan_into_work_packages(self) -> None:
        result = run("scripts/ci/check-content-plan.py", "--issue-map")
        self.assertEqual(result.returncode, 0, result.stderr)

    # @verify=content.7
    def test_draft_bodies_pass_the_issue_contract(self) -> None:
        # The five draft bodies declare Tranche 15, which the committed tranche fixture marks
        # review_missing (its real state): the contract preview correctly fails closed, naming
        # each body and the review-missing tranche. Do not weaken the tranche check.
        failed = run("scripts/ci/check-content-plan.py", "--issues")
        self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
        bodies = (
            "wp1-content-contract-evidence.md",
            "wp2-figures-checks.md",
            "wp3-qa-build-verify.md",
            "wp4-delivery-adapters-governance.md",
            "wp5-orchestration-ui-proof.md",
        )
        for name in bodies:
            self.assertIn(
                f"docs/plans/content-production/issues/{name}: contract preview failed: "
                "not ready — missing `Programme` Tranche 15 is authorised and "
                "review-missing (review_missing flag)",
                failed.stderr,
            )
        # With a fixture whose Tranche 15 carries a recorded review, the same bodies pass the
        # contract preview: the bodies are complete and only the missing review blocks them.
        passed = run(
            "scripts/ci/check-content-plan.py",
            "--issues",
            "--tranche-table",
            "scripts/ci/tests/fixtures/tranches-reviewed.json",
        )
        self.assertEqual(passed.returncode, 0, passed.stderr)

    # @verify=content.8
    def test_requirements_and_scenarios_trace_through_the_design(self) -> None:
        result = run("scripts/ci/check-content-plan.py", "--traceability")
        self.assertEqual(result.returncode, 0, result.stderr)

    # @verify=content.9
    def test_independent_verification_record_is_pass(self) -> None:
        result = run("scripts/ci/check-content-plan.py", "--verification")
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
