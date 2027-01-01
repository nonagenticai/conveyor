#!/usr/bin/env python3
"""The sample ideas that measure the project type question, checked offline (conveyor#4714).

    python3 -I scripts/ci/tests/test_measure_type_options.py

@verify=ASKTYPE.10 — every sample idea has its type among the proposed choices, at least
COVERED_TODAY of them also have it among today's choices, and the self-test sends nothing.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import socket
import sys
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).resolve().parents[2] / "measure-type-options.py"
# Measured on 2027-01-01: of the 24 ideas, 17 name a type that today's five choices offer. The
# other seven expect research (3), media, blog_article, blog_programme or py2rust. Raise this when
# today's choices cover more; lowering it hides a loss.
COVERED_TODAY = 17
IDEAS = 24


def script():
    spec = importlib.util.spec_from_file_location("measure_type_options", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class MeasureTypeOptions(unittest.TestCase):
    def setUp(self) -> None:
        self.script = script()

    def covered(self, variant: str) -> int:
        options, _ = self.script.variants()[variant]
        return sum(expected in options for _, expected in self.script.IDEAS)

    def test_the_ideas_keep_their_number(self) -> None:
        self.assertGreaterEqual(len(self.script.IDEAS), IDEAS)

    def test_todays_choices_cover_no_fewer_ideas_than_measured(self) -> None:
        self.assertGreaterEqual(self.covered("today"), COVERED_TODAY)

    def test_the_proposed_choices_cover_every_idea(self) -> None:
        found = self.covered("clear text, no codes, all startable types")
        self.assertEqual(found, len(self.script.IDEAS))

    def test_the_self_test_sends_nothing(self) -> None:
        refuse = mock.Mock(side_effect=AssertionError("the self-test opened a connection"))
        said = io.StringIO()
        with (
            mock.patch.object(socket, "socket", refuse),
            mock.patch.object(socket, "create_connection", refuse),
            mock.patch.object(urllib.request, "urlopen", refuse),
            mock.patch.object(sys, "argv", [str(SCRIPT), "--self-test"]),
            contextlib.redirect_stdout(said),
        ):
            self.assertEqual(self.script.main(), 0)
        refuse.assert_not_called()
        self.assertIn("self-test ok", said.getvalue())


if __name__ == "__main__":
    unittest.main()
