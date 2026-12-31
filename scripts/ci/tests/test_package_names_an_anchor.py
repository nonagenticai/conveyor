#!/usr/bin/env python3
"""The Package row can name a work-package anchor (scripts/ci/board.py --contract).

# @verify=PKGANCHOR.1 an open anchor without the label `unit` is accepted
# @verify=PKGANCHOR.2 a closed anchor, another open issue, a pull request or an unreadable issue is refused

Offline: `gh` is a stub. Usage: python3 scripts/ci/tests/test_package_names_an_anchor.py
"""
import contextlib
import io
import json
import os
import stat
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import board  # noqa: E402
import contract_bundle  # noqa: E402

GAP = "`Package` #40 is not an open unit/work package"
UNIT = {"number": 7, "labels": [{"name": "unit"}], "createdAt": "2026-12-31T00:00:00Z",
        "body": "## Programme\n\n| Field | Value |\n|---|---|\n| Package | #40 — the anchor |\n"}
GH = """#!/usr/bin/env python3
import os, sys
from pathlib import Path
Path(os.environ["CALLS"]).open("a").write(" ".join(sys.argv[1:]) + "\\n")
if sys.argv[1:3] == ["api", "repos/o/r/issues/40"] and os.environ["ANSWER"]:
    print(os.environ["ANSWER"]); sys.exit(0)
sys.exit(1)
"""


def answer(state="open", labels=("work-package",), **extra):
    return {"number": 40, "state": state, "labels": [{"name": n} for n in labels], **extra}


class PackageNamesAnAnchor(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        stub = self.dir / "gh"
        stub.write_text(GH)
        stub.chmod(stub.stat().st_mode | stat.S_IXUSR)
        self.calls = self.dir / "calls"

    def refused(self, issue, queue=(), pinned=""):
        self.calls.write_text("")
        env = {"PATH": f"{self.dir}{os.pathsep}{os.environ['PATH']}", "CALLS": str(self.calls),
               "ANSWER": json.dumps(issue) if issue else "", "BOARD_OPEN_UNITS_JSON": pinned}
        with mock.patch.dict(os.environ, env):
            _, gaps, _ = board.readiness_verdict("o/r", UNIT, open_issues=[UNIT, *queue])
        return GAP in gaps

    def package_reads(self):
        return self.calls.read_text().count("issues/40")

    def test_an_open_anchor_is_accepted(self):  # PKGANCHOR.1
        self.assertFalse(self.refused(answer()))

    def test_an_open_unit_needs_no_lookup(self):  # PKGANCHOR.1
        self.assertFalse(self.refused(None, queue=[{**UNIT, "number": 40}]))
        self.assertEqual(self.package_reads(), 0)

    def test_anything_else_is_refused(self):  # PKGANCHOR.2
        for name, issue in {
            "closed": answer(state="closed"), "neither": answer(labels=["bug"]),
            "pull request": answer(pull_request={"url": "x"}), "unreadable": None,
        }.items():
            with self.subTest(name):
                self.assertTrue(self.refused(issue))

    def test_a_pinned_queue_reads_nothing(self):  # PKGANCHOR.2
        self.assertTrue(self.refused(answer(), pinned="[]"))
        self.assertEqual(self.package_reads(), 0)

    def test_the_bundle_answers_from_its_file(self):  # PKGANCHOR.1, PKGANCHOR.2
        def refused(issues):
            bundle = contract_bundle.Bundle({
                "schema": contract_bundle.SCHEMA, "repo": "o/r", "issues": issues})
            _, gaps, _ = board.readiness_verdict(
                "o/r", UNIT, open_issues=[UNIT], issue_state=bundle.issue_state,
                issue_labels=bundle.issue_labels)
            return GAP in gaps

        self.assertFalse(refused({"40": answer()}))
        self.assertTrue(refused({"40": answer(state="closed")}))
        with self.assertRaises(contract_bundle.MissingFact):
            refused({})

    def test_the_dor_command_passes_the_bundle_facts(self):  # PKGANCHOR.1
        row = {**UNIT, "state": "open", "title": "t"}
        path = self.dir / "bundle.json"
        path.write_text(json.dumps({
            "schema": contract_bundle.SCHEMA, "repo": "o/r", "issue": row, "open_units": [row],
            "open_units_complete": True, "issues": {"40": answer()}}))
        out = io.StringIO()
        with contextlib.redirect_stdout(out), mock.patch.object(board, "gh", side_effect=AssertionError):
            board.check_dor("o/r", 7, bundle_path=str(path))
        self.assertIn("#7: not ready", out.getvalue())
        self.assertNotIn(GAP, out.getvalue())


if __name__ == "__main__":
    unittest.main()
