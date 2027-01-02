#!/usr/bin/env python3
"""The strategy artefacts hold sourced content or a named open question (conveyor#3116).

python3 -m unittest scripts/ci/tests/test_strategy_artefacts.py
"""

from __future__ import annotations

import copy
import importlib.util
import json
import unittest
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location(
    "strategy_artefacts", ROOT / "scripts" / "strategy-artefacts.py"
)
assert SPEC and SPEC.loader
TOOL = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(TOOL)


class StrategyArtefacts(unittest.TestCase):
    def setUp(self) -> None:
        self.document = json.loads((ROOT / TOOL.CONTENT).read_text(encoding="utf-8"))

    def cell(self, document: dict[str, Any], category: str, name: str) -> dict[str, Any]:
        artefact = next(a for a in document["artefacts"] if a["category"] == category)
        section = next(s for s in artefact["sections"] if s["section"] == name)
        return section["cells"][0]

    def test_every_field_has_sourced_content_or_a_named_question(self) -> None:
        """@verify=ARCHPK.112"""
        self.assertEqual(TOOL.errors(self.document), [])

        # Each break of the rule is reported.
        def emptied(cell: dict[str, Any]) -> None:
            cell["content"] = []

        def gap(cell: dict[str, Any]) -> None:
            cell["content"][0]["text"] = "GAP"

        def unsourced(cell: dict[str, Any]) -> None:
            cell["content"][0]["sources"] = []

        def misquoted(cell: dict[str, Any]) -> None:
            cell["content"][0]["sources"][0]["quote"] = "words that the file does not say"

        def unknown_question(cell: dict[str, Any]) -> None:
            cell["content"].append({"question": "SQ-99"})

        for change, message in [
            (emptied, "neither content nor an open question"),
            (gap, "a statement without content"),
            (unsourced, "a statement without a source"),
            (misquoted, "does not say"),
            (unknown_question, "unknown question"),
        ]:
            with self.subTest(change.__name__):
                broken = copy.deepcopy(self.document)
                change(self.cell(broken, "swot-balanced-scorecard", "Financial"))
                found = TOOL.errors(broken)
                self.assertEqual(len(found), 1, found)
                self.assertIn(message, found[0])

    def test_the_recorded_markdown_is_the_checked_content(self) -> None:
        """@verify=ARCHPK.113"""
        for category, body in TOOL.bodies(self.document).items():
            stored = (ROOT / TOOL.FOLDER / f"{category}.md").read_text(encoding="utf-8")
            self.assertEqual(stored, body, category)


if __name__ == "__main__":
    unittest.main()
