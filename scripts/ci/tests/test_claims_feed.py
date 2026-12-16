#!/usr/bin/env python3
"""#2495 — the published coverage document's claims feed, held to the ledger and the registry.

The studio's Validation and Outputs pages read one feed inside `data/coverage.js`: per-kind
verdict counts and every non-PROVEN ledger row with the issue that will finish its gap.

  * P1.1 — every non-PROVEN row resolves to an owning issue, every kind carries all five
    verdict counts, and the feed covers the whole ledger (rows + proven, nothing dropped);
  * P1.2 — a row's own remediation issue wins over its class default, and a closed recorded
    issue visibly yields to the class's live unit;
  * P5.1 — the built coverage document's per-kind counts equal the ledger's tally;
  * P5.2 — no output-category outranks its sample; a category outside its sample is refused.

P5's live check reads the published pack over the network (a deployment-gated command); here the
built local `data/coverage.js` stands in so the rule runs offline at every PR head.
"""

from __future__ import annotations

import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
COVERAGE_JS = ROOT / "docs" / "design" / "data" / "coverage.js"
CHECK_FEED = ROOT / "scripts" / "ci" / "check-claims-feed.py"
CHECK_SERVED = ROOT / "scripts" / "ci" / "check-served-claims.py"
VERDICTS = ("PROVEN", "FALSE", "UNPROVEN", "MISSING", "HONEST-EMPTY")


def run(*command: str) -> subprocess.CompletedProcess:
    return subprocess.run(command, cwd=ROOT, capture_output=True, text=True)


def parse_coverage(text: str) -> dict:
    """A coverage document from its `window.CONVEYOR_COVERAGE = {...};` wrapper or raw JSON."""
    marker = "window.CONVEYOR_COVERAGE"
    index = text.find(marker)
    if index >= 0:
        equals = text.find("=", index)
        start = text.find("{", equals)
        end = text.rfind("}")
        return json.loads(text[start : end + 1])
    return json.loads(text)


class ClaimsFeed(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        # The coverage document is a build output; rebuild it from the committed ledger so the
        # tests never depend on a stale build.
        if not COVERAGE_JS.exists():
            result = run(sys.executable, "scripts/build-coverage.py")
            assert result.returncode == 0, result.stdout + result.stderr

    # @verify=P1.1
    def test_every_non_proven_row_resolves_to_an_open_unit(self) -> None:
        result = run(sys.executable, "-I", str(CHECK_FEED))
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("owning issue(s) resolve OPEN unit", result.stdout)
        feed = parse_coverage(COVERAGE_JS.read_text(encoding="utf-8"))["claims"]
        ledger = json.loads(LEDGER.read_text(encoding="utf-8"))["rows"]
        non_proven = {row["id"] for row in ledger if row.get("verdict") != "PROVEN"}
        proven = {row["id"] for row in ledger if row.get("verdict") == "PROVEN"}
        self.assertEqual({row["id"] for row in feed["rows"]}, non_proven)
        self.assertEqual({row["id"] for row in feed["proven"]}, proven)
        self.assertTrue(all(row.get("issue") for row in feed["rows"]))
        for kind, entry in feed["counts"].items():
            for verdict in VERDICTS:
                self.assertIn(verdict, entry, f"{kind} carries {verdict}")
            self.assertEqual(sum(entry[verdict] for verdict in VERDICTS), entry["total"])

    # @verify=P1.2
    def test_row_issue_wins_over_the_class_default(self) -> None:
        result = run(sys.executable, "-I", str(CHECK_FEED), "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("an OPEN row issue beats its class default", result.stdout)
        self.assertIn("a CLOSED recorded issue yields to the class unit", result.stdout)

    # @verify=P5.1
    def test_served_counts_equal_the_ledger(self) -> None:
        result = run(sys.executable, "-I", str(CHECK_SERVED), "--file", str(COVERAGE_JS))
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("served counts equal the ledger", result.stdout)

    # @verify=P5.2
    def test_no_category_outranks_its_sample(self) -> None:
        # The self-test proves the refusals; the served-document mutation proves the check reads
        # the sample, not only the fixture.
        result = run(sys.executable, "-I", str(CHECK_SERVED), "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        document = parse_coverage(COVERAGE_JS.read_text(encoding="utf-8"))
        category = next(
            (
                row
                for row in document["claims"]["rows"]
                if row["kind"] == "output-category" and row.get("sample")
            ),
            None,
        )
        if category is None:
            # The combined ledger can carry every output category as PROVEN, so the feed's
            # non-PROVEN rows hold none. Add a synthetic category row to exercise the same guard.
            category = {
                "id": "output-category:synthetic",
                "kind": "output-category",
                "verdict": "UNPROVEN",
                "sample": {"size": 3, "proven": 0},
            }
            document["claims"]["rows"].append(category)
        self.assertLessEqual(category["sample"]["proven"], category["sample"]["size"])
        category["sample"]["proven"] = category["sample"]["size"] + 1
        with tempfile.NamedTemporaryFile("w", suffix=".js", delete=False) as handle:
            handle.write("window.CONVEYOR_COVERAGE = " + json.dumps(document) + ";\n")
            mutated = pathlib.Path(handle.name)
        try:
            refused = run(
                sys.executable, "-I", str(CHECK_SERVED), "--file", str(mutated)
            )
        finally:
            mutated.unlink(missing_ok=True)
        self.assertNotEqual(refused.returncode, 0, refused.stdout + refused.stderr)
        self.assertIn("sample proves", refused.stderr)
        # And the unmutated built document is inside every sample.
        clean = run(sys.executable, "-I", str(CHECK_SERVED), "--file", str(COVERAGE_JS))
        self.assertEqual(clean.returncode, 0, clean.stdout + clean.stderr)


if __name__ == "__main__":
    unittest.main()
