#!/usr/bin/env python3
"""The project key on the linked issue counts (pr_contract.py, work_package_lineage.py).

# @verify=DUPKEY.1 a lane whose issue names the project is refused beside that project's open pull request
# @verify=DUPKEY.2 two ordinary issue lanes of one project are not refused for each other

Offline. Usage: python3 scripts/ci/tests/test_duplicate_project_pr.py
"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import pr_contract  # noqa: E402

RECORD = {"projects": [{"id": "p", "key": "S15", "meta": {"tranche": 7}},
                       {"id": "q", "key": "S16", "meta": {"tranche": 7}}],
          "tranches": [], "wbs_nodes": [], "project_baselines": []}


def gaps(other_ref, other_labels=(), **other):
    pr = {"number": 1, "head_ref": "issue/7-x", "state": "OPEN", "labels": [], "body": "Closes #7"}
    row = {"number": 2, "head_ref": other_ref, "state": "OPEN", "labels": list(other_labels),
           "body": "", **other}
    return " ".join(pr_contract.lineage_pr_gaps(["unit", "S15"], 7, pr, RECORD, [row]))


class DuplicateProjectPr(unittest.TestCase):
    def test_the_project_pull_request_is_open(self):  # DUPKEY.1
        self.assertIn("`duplicate_work_package_pr`: PR #2 (project/S15)", gaps("project/S15"))

    def test_other_pull_requests_do_not_count(self):  # DUPKEY.2
        self.assertEqual(gaps("issue/8-y", ["S15"]), "")
        self.assertEqual(gaps("project/S16"), "")
        # A package pull request goes to the project branch, this lane to main.
        self.assertEqual(gaps("wp/S15-01a2cafc-y"), "")
        # The project is delivered; a later repair is ordinary work.
        self.assertEqual(gaps("project/S15", state="MERGED", merged_at="2026-12-30T00:00:00Z"), "")


if __name__ == "__main__":
    unittest.main()
