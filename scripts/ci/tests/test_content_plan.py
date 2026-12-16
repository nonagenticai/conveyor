#!/usr/bin/env python3
"""The CONTENT design pack's executable acceptance (issue #2914).

Each test binds one scenario id of the design issue to the repository command that proves it.
Offline only: no network, no database, no build.
"""

from __future__ import annotations

import shutil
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
    @unittest.skipUnless(shutil.which("xmllint"), "xmllint is required for BPMN schema validation")
    def test_bpmn_processes_validate_cleanly(self) -> None:
        sources = sorted((ROOT / "docs/architecture/content/processes").glob("*.bpmn"))
        args = ["scripts/ci/bpmn-validate.py"]
        for source in sources:
            args += ["--source", str(source.relative_to(ROOT))]
        result = run(*args)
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
        result = run("scripts/ci/check-content-plan.py", "--issues")
        self.assertEqual(result.returncode, 0, result.stderr)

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
