#!/usr/bin/env python3
"""scripts/check-remediation-plan.py --links reports each link that names no used result (#4749).

  python3 -I scripts/ci/tests/test_dependency_reasons.py
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PLAN = "docs/plans/architecture/a3-remediation-plan.json"


class DependencyReasons(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="dependency-reasons-")
        self.addCleanup(folder.cleanup)
        self.plan = Path(folder.name) / PLAN
        self.plan.parent.mkdir(parents=True)
        self.root = folder.name

    def links(self, project, package):
        """Run the check on a plan with one link of each kind; its text must stay as it was."""
        self.plan.write_text(json.dumps({
            "wbs_nodes": [{"id": "wp-a", "title": "The ledger"}, {"id": "wp-b", "title": "The report"}],
            "dependencies": {"edges": [{"from": "B", "to": "A", "kind": "needs", **project}]},
            "wbs_dependencies": [{"from": "wp-b", "to": "wp-a", "kind": "needs", **package}],
        }))
        before = self.plan.read_bytes()
        done = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-remediation-plan.py"), "--links",
             "--root", self.root],
            capture_output=True, text=True, timeout=60,
        )
        self.assertEqual(self.plan.read_bytes(), before, "the check removed or changed a link")
        return done.returncode, done.stdout

    def test_every_link_names_what_is_used(self):
        """@verify=DEPREAL.1"""
        named = {"result": "the recorded cost of each call"}
        code, out = self.links(named, named)
        self.assertEqual((code, out), (0, "0 of 2 link(s) name no result\n"))

        project = "project link: B needs A: names no result; it stays in force until it is decided"
        package = (
            "work package link: The report (wp-b) needs The ledger (wp-a): names no result; "
            "it stays in force until it is decided"
        )
        code, out = self.links({}, named)
        self.assertEqual(code, 1)
        self.assertIn(project, out)
        self.assertNotIn("work package link", out)
        code, out = self.links(named, {"result": "  "})
        self.assertEqual(code, 1)
        self.assertIn(package, out)
        self.assertNotIn("project link", out)
        code, out = self.links({}, {})
        self.assertEqual(code, 1)
        self.assertIn(project, out)
        self.assertIn(package, out)
        self.assertIn("2 of 2 link(s) name no result", out)


if __name__ == "__main__":
    unittest.main()
