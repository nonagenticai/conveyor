#!/usr/bin/env python3
"""Controls for the honest Lean verifier (#2649 P3, @verify=BRIDGE-VERIFIER-1).

Uses a fake Lean executable so the control logic (source scan, `#print axioms` parsing,
standard-axiom whitelist) is tested without a toolchain. The real check runs the same wrapper
with `lake env lean` in proof.yml.
"""

from __future__ import annotations

import importlib.util
import os
import stat
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "verify_lean", ROOT / "proof" / "scripts" / "verify-lean.py"
)
assert SPEC and SPEC.loader
verify_lean = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(verify_lean)


def fake_lean(directory: Path, stdout: str, stderr: str = "", code: int = 0) -> str:
    script = directory / "fake-lean"
    payload = (
        "#!/bin/sh\n"
        f"printf '%s\\n' {stdout!r}\n"
        f"printf '%s\\n' {stderr!r} >&2\n"
        f"exit {code}\n"
    )
    script.write_text(payload, encoding="utf-8")
    script.chmod(script.stat().st_mode | stat.S_IXUSR)
    return str(script)


class VerifierControls(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.source = "theorem t : True := by trivial\n"

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_clean_theorem_is_valid(self) -> None:
        lean = fake_lean(self.dir, "'t' does not depend on any axioms")
        verdict = verify_lean.verify(self.source, "t", lean)
        self.assertTrue(verdict["valid"], verdict)
        self.assertEqual(verdict["axioms"], [])

    def test_standard_kernel_axioms_are_valid(self) -> None:
        lean = fake_lean(
            self.dir,
            "'t' depends on axioms: [propext, Classical.choice, Quot.sound]",
        )
        verdict = verify_lean.verify(self.source, "t", lean)
        self.assertTrue(verdict["valid"], verdict)
        self.assertEqual(
            verdict["axioms"], ["propext", "Classical.choice", "Quot.sound"]
        )

    def test_sorry_axiom_is_refused_and_named(self) -> None:
        lean = fake_lean(self.dir, "'t' depends on axioms: [sorryAx]")
        verdict = verify_lean.verify(self.source, "t", lean)
        self.assertFalse(verdict["valid"])
        self.assertIn("sorryAx", verdict["axioms"])
        self.assertTrue(any("sorryAx" in r for r in verdict["reasons"]))

    def test_custom_axiom_is_refused_and_named(self) -> None:
        source = "axiom cheat : False\ntheorem t : False := cheat\n"
        lean = fake_lean(self.dir, "'t' depends on axioms: [cheat]")
        verdict = verify_lean.verify(source, "t", lean)
        self.assertFalse(verdict["valid"])
        self.assertIn("cheat", verdict["axioms"])

    def test_source_sorry_and_native_decide_are_refused_even_if_lean_says_clean(self) -> None:
        lean = fake_lean(self.dir, "'t' does not depend on any axioms")
        for body in (
            "theorem t : True := by sorry\n",
            "theorem t : True := by native_decide\n",
            "theorem t : True := by admit\n",
        ):
            verdict = verify_lean.verify(body, "t", lean)
            self.assertFalse(verdict["valid"], body)

    def test_comment_mention_is_not_a_use(self) -> None:
        source = "-- no sorry here\n/- native_decide -/\ntheorem t : True := by trivial\n"
        lean = fake_lean(self.dir, "'t' does not depend on any axioms")
        verdict = verify_lean.verify(source, "t", lean)
        self.assertTrue(verdict["valid"], verdict)

    def test_nonzero_exit_is_refused(self) -> None:
        lean = fake_lean(self.dir, "", "error: unknown identifier", code=1)
        verdict = verify_lean.verify(self.source, "t", lean)
        self.assertFalse(verdict["valid"])
        self.assertTrue(any("exited 1" in r for r in verdict["reasons"]))

    def test_missing_axiom_report_is_refused(self) -> None:
        lean = fake_lean(self.dir, "no report here")
        verdict = verify_lean.verify(self.source, "t", lean)
        self.assertFalse(verdict["valid"])
        self.assertTrue(any("#print axioms" in r for r in verdict["reasons"]))


if __name__ == "__main__":
    unittest.main()
