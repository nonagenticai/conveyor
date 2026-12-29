#!/usr/bin/env python3
"""#2861 — PLATFORM acceptance: P1 executable manifest, P2 provenance open, P3 live row open.

@verify=PLATFORM.1 — the declared gate is discharged by an executable capability check
@verify=PLATFORM.2 — every closure output names its real gate and commit (OPEN: recorded, not claimed)
@verify=PLATFORM.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings. Each test runs its scenario positively on the
repository state and negatively on a fixture that must be refused.
"""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]


def ensure_design_pack() -> None:
    """Materialise the published design-pack bundle in a clean checkout.

    The scenario-attest job checks out only the head commit; docs/design/data and
    docs/design/docs are build outputs and absent there. Install the published
    pinned design-pack bundle (docs/evidence/design-pack-snapshot-pin.json) so the assertions read the real index and pages instead
    of failing on a missing build artefact.
    """
    pack = ROOT / "docs" / "design"
    if (pack / "docs" / "outputs.js").is_file() and (pack / "data" / "manifest.json").is_file():
        return
    installer = ROOT / "scripts" / "ci" / "install-design-pack-pin.sh"
    completed = subprocess.run(
        ["bash", str(installer)],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        raise AssertionError(
            "materialise the design pack failed (exit %s): %s"
            % (completed.returncode, (completed.stderr or completed.stdout)[-800:])
        )


def setUpModule() -> None:
    ensure_design_pack()
KEY = "PLATFORM"
ISSUE = 2861
PROJECT_ID = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
CHECK_ID = "PLATFORM-standing-gate"
MANIFEST = ROOT / "acceptance" / "programme" / (KEY + ".toml")
RECEIPT = ROOT / "docs" / "evidence" / "rework" / (KEY + ".json")
GAP = ROOT / "docs" / "evidence" / "rework" / KEY / "p2-provenance-gap.json"
LIVE = ROOT / "docs" / "evidence" / "rework" / KEY / "2026-12-16-projects-get.json"
GAPS_MD = ROOT / "docs" / "evidence" / "rework" / KEY / "status-gaps.md"
REOPEN_MD = ROOT / "docs" / "evidence" / "rework" / KEY / "2026-12-16-status-reopen.md"
PINS = ROOT / "docs" / "evidence" / "rework" / KEY / "test-pins.json"


def load_toml(path: Path) -> dict:
    import tomllib

    return tomllib.loads(path.read_text(encoding="utf-8"))


def load_verifier():
    """The repository's own verifier, so the negative fixture is its real gate rule."""
    spec = importlib.util.spec_from_file_location(
        "verify_project", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool = True) -> bool:
    """Closed only when P1 and P2 pass; otherwise the row stays held open with gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status in ("active", "draft", "paused"):
        return bool(gaps_recorded)
    return False


class CapabilityManifestTests(unittest.TestCase):
    def test_manifest_discharges_the_gate(self):
        """@verify=PLATFORM.1 — the manifest carries an executable check and the receipt is green."""
        manifest = load_toml(MANIFEST)
        project = manifest.get("project", {})
        self.assertEqual(project.get("key"), KEY)
        self.assertTrue(str(project.get("gate") or "").strip())
        self.assertIn(CHECK_ID, project.get("gate_checks") or [])
        check = next(r for r in manifest["check"] if r.get("id") == CHECK_ID)
        self.assertEqual(check.get("kind"), "command")
        self.assertIn("scripts/check-", check.get("command", ""))
        self.assertIn("--self-test", check.get("command", ""))
        pins = json.loads(PINS.read_text(encoding="utf-8"))
        self.assertEqual(pins.get("project"), KEY)
        self.assertTrue(pins.get("files"), "the pin file pins no files")
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts/check-platform-standing-gate.py"), "--self-test"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("project"), KEY)
        self.assertEqual(receipt.get("verdict"), "green")
        self.assertEqual(receipt.get("failures"), [])
        passed = {r["id"]: r["result"] for r in receipt.get("checks", [])}
        self.assertEqual(passed.get(CHECK_ID), "pass")

        verifier = load_verifier()
        required, detail = verifier.gate_problem(
            {"project": {"key": KEY, "gate": "x", "gate_checks": []}}, {"status": "active"}, []
        )
        self.assertTrue(required)
        self.assertIn("no executable checks", detail)
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, [])
        self.assertTrue(required)
        self.assertIn("did not run", detail)
        self.assertEqual(
            verifier.gate_problem(manifest, {"status": "active"}, receipt.get("checks", [])),
            (True, None),
        )


class ProvenanceGapTests(unittest.TestCase):
    def test_p2_provenance_gap_is_recorded_open(self):
        """@verify=PLATFORM.2 — P2 is recorded OPEN, owned by #2918, not falsely closed."""
        gap = json.loads(GAP.read_text(encoding="utf-8"))
        self.assertEqual(gap["project"], KEY)
        self.assertEqual(gap["issue"], ISSUE)
        self.assertEqual(gap["state"], "OPEN")
        self.assertGreater(gap["outputs"], 0)
        if gap["state"] == "OPEN":
            self.assertLess(gap["commit_recorded"], gap["outputs"])
        else:
            self.assertEqual(gap["commit_recorded"], gap["outputs"])
        self.assertLessEqual(gap["gate_recorded"], gap["outputs"])
        self.assertIn("#2918", gap["owner"])
        manifest = load_toml(MANIFEST)
        self.assertNotIn("allow", manifest, "an [[allow]] block is refused")
        for row in manifest.get("check", []):
            text = (str(row.get("id")) + " " + str(row.get("description"))).lower()
            self.assertNotIn("provenance", text, "the manifest must not claim P2 discharged")
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P2", gaps_text)
        self.assertIn("OPEN", gaps_text)
        self.assertIn("#2918", gaps_text)
        self.assertIn("not closed by this lane", gaps_text)


class StatusTruthTests(unittest.TestCase):
    def test_live_status_held_open_with_gaps_recorded(self):
        """@verify=PLATFORM.3 — the live row is not closed while P2 is open; gaps are recorded."""
        self.assertFalse(status_rule("closed", True, False))
        self.assertFalse(status_rule("closed", False, True))
        self.assertTrue(status_rule("closed", True, True))
        self.assertTrue(status_rule("active", True, False))
        self.assertFalse(status_rule("active", False, False, gaps_recorded=False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        p1_pass = receipt.get("verdict") == "green"
        gap = json.loads(GAP.read_text(encoding="utf-8"))
        p2_pass = gap.get("state") == "CLOSED"
        self.assertTrue(p1_pass, "P1 receipt is not green")
        self.assertFalse(p2_pass, "P2 must be open in this lane")

        readback = json.loads(LIVE.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), PROJECT_ID)
        self.assertEqual(row.get("key"), KEY)
        status = str(row.get("status"))
        self.assertNotEqual(status, "closed", "the live row is closed while P2 is open")
        self.assertIn(status, ("draft", "active", "paused"))
        self.assertTrue(status_rule(status, p1_pass, p2_pass, gaps_recorded=True))
        meta = row.get("meta") or {}
        for key in (
            "reopen_reason",
            "reopen_decision_ref",
            "reopen_cost",
            "reopen_scope",
            "reopened_at",
        ):
            self.assertTrue(meta.get(key), f"the reopened row records no meta.{key}")
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P3", gaps_text)
        self.assertIn("OPEN", gaps_text)
        self.assertIn(status, gaps_text)
        self.assertIn("projects.reopen", gaps_text)
        reopen_text = REOPEN_MD.read_text(encoding="utf-8")
        self.assertIn("reopened (read-back verified)", reopen_text)
        self.assertIn("version 22", reopen_text)


if __name__ == "__main__":
    unittest.main(verbosity=2)
