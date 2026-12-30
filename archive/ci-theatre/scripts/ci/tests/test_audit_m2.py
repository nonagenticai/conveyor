#!/usr/bin/env python3
"""#2859 — M2 acceptance: P1 executable manifest, P2 provenance open, P3 live row reconciled.

@verify=M2.1 — the declared gate is discharged by an executable capability check
@verify=M2.2 — every closure output names its real gate and commit (OPEN: recorded, not claimed)
@verify=M2.3 — the live status is corrected to the measured state (held open, gaps recorded)

The tags are the PR contract's bindings. Each test runs its scenario positively on the
repository state and negatively on a fixture that must be refused.
"""

from __future__ import annotations

import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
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
KEY = "M2"
ISSUE = 2859
PROJECT_ID = "01a260f9-567f-7bf9-a803-d62df315f434"
MANIFEST = ROOT / "acceptance" / "programme" / (KEY + ".toml")
RECEIPT = ROOT / "docs" / "evidence" / "rework" / (KEY + ".json")
GAP = ROOT / "docs" / "evidence" / "rework" / KEY / "p2-provenance-gap.json"
LIVE = ROOT / "docs" / "evidence" / "rework" / KEY / "2026-12-16-projects-get.json"
GAPS_MD = ROOT / "docs" / "evidence" / "rework" / KEY / "status-gaps.md"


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
        """@verify=M2.1 — the manifest carries an executable check and the receipt is green."""
        manifest = load_toml(MANIFEST)
        project = manifest.get("project", {})
        self.assertEqual(project.get("key"), KEY)
        self.assertTrue(str(project.get("gate") or "").strip())
        self.assertEqual(
            project.get("gate_checks"),
            ["M2.1", "M2.2", "M2.3", "M2.4", "M2.5", "M2-design-gate"],
        )
        gate = next(r for r in manifest["check"] if r.get("id") == "M2-design-gate")
        self.assertEqual(gate.get("kind"), "command")
        self.assertIn("scripts/check-m2-design-gate.py --self-test", gate.get("command", ""))
        m22 = next(r for r in manifest["check"] if r.get("id") == "M2.2")
        self.assertEqual(m22.get("kind"), "command")
        self.assertIn(
            "scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2/architecture-design.md --require-model",
            m22.get("command", ""),
        )
        brief = (ROOT / "docs/plans/merqi/M0/briefs/M2-target-architecture.md").read_text(
            encoding="utf-8"
        )
        self.assertIn(
            "check-modelling-skills.py --plan docs/plans/merqi/M2/architecture-design.md --require-model",
            brief,
        )
        self.assertNotIn("--plan docs/plans/merqi/M2-target-architecture.md", brief)
        completed = subprocess.run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts/ci/check-modelling-skills.py"),
                "--plan",
                "docs/plans/merqi/M2/architecture-design.md",
                "--require-model",
            ],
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
        for check_id in ("M2.1", "M2.2", "M2.3", "M2.4", "M2.5", "M2-design-gate"):
            self.assertEqual(passed.get(check_id), "pass", check_id)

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
        """@verify=M2.2 — P2 is recorded OPEN, owned by #2918, not falsely closed."""
        gap = json.loads(GAP.read_text(encoding="utf-8"))
        self.assertEqual(gap["project"], KEY)
        self.assertEqual(gap["state"], "OPEN")
        self.assertGreater(gap["outputs"], 0)
        # Consistency of the recorded measurement: an OPEN gap means not every output carries
        # its commit; a CLOSED one would mean every output does.
        if gap["state"] == "OPEN":
            self.assertLess(gap["commit_recorded"], gap["outputs"])
        else:
            self.assertEqual(gap["commit_recorded"], gap["outputs"])
        self.assertLessEqual(gap["gate_recorded"], gap["outputs"])
        self.assertEqual(gap["retrospective_outputs"], 0)
        self.assertEqual(gap["placeholder_or_todo_pages"], 0)
        self.assertEqual(gap["rendered_svg_attachment_pages"], 3)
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
        """@verify=M2.3 — the live row is not closed while P2 is open; gaps are recorded."""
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
        reconciliation = meta.get("acceptance_reconciliation") or {}
        self.assertEqual(reconciliation.get("issue"), ISSUE)
        self.assertIn("green", str(reconciliation.get("p1")))
        self.assertIn("OPEN", str(reconciliation.get("p2")))
        self.assertIn("paused", str(reconciliation.get("p3")))
        self.assertTrue(reconciliation.get("remaining_gaps"))
        self.assertGreaterEqual(int(row.get("version") or 0), 7)
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P3", gaps_text)
        self.assertIn("RECONCILED", gaps_text)
        self.assertIn(status, gaps_text)
        self.assertIn("projects.update", gaps_text)
        self.assertIn("2026-12-16-status-reconciliation.md", gaps_text)


class DesignGateScriptTests(unittest.TestCase):
    def test_gate_script_binds_clauses_and_refuses_a_draft_contract(self):
        """@verify=M2.1 — the gate script exits 0 on the live record and refuses a draft contract."""
        script = ROOT / "scripts" / "check-m2-design-gate.py"
        completed = subprocess.run(
            [sys.executable, "-I", str(script), "--self-test"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
        self.assertIn("4 clauses mapped", completed.stdout)

        with tempfile.TemporaryDirectory() as tmp:
            data = Path(tmp) / "data"
            docs = Path(tmp) / "docs"
            data.mkdir()
            docs.mkdir()
            for name in ("programme.json", "architecture.json"):
                shutil.copy2(ROOT / "docs" / "design" / "data" / name, data / name)
            shutil.copy2(
                ROOT / "docs" / "design" / "docs" / "outputs.js", docs / "outputs.js"
            )
            architecture = json.loads((data / "architecture.json").read_text(encoding="utf-8"))
            for contract in architecture.get("contracts", []):
                if contract.get("project_id") == PROJECT_ID:
                    contract["status"] = "draft"
            (data / "architecture.json").write_text(
                json.dumps(architecture), encoding="utf-8"
            )
            env = dict(os.environ, VERIFY_SNAPSHOT=str(data))
            refused = subprocess.run(
                [sys.executable, "-I", str(script), "--self-test"],
                cwd=str(ROOT),
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(refused.returncode, 0)
            self.assertIn("not live", refused.stderr + refused.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
