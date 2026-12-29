#!/usr/bin/env python3
"""#2854 — BLOG-PROGRAMME acceptance: P1 executable manifest, P2 provenance open, P3 live row open.

@verify=BLOG-PROGRAMME.1 — the declared gate is discharged by an executable capability check
@verify=BLOG-PROGRAMME.2 — every closure output names its real gate and commit (OPEN: recorded, not claimed)
@verify=BLOG-PROGRAMME.3 — the live status is corrected to the measured state (held open, gaps recorded)
@verify=BLOGPIN.1 — the pin registry matches every pinned blog seam test file
@verify=BLOGPIN.2 — the gate refuses a recorded pin that drifted from its file

The tags are the PR contract's bindings. Each test runs its scenario positively on the
repository state and negatively on a fixture that must be refused.
"""

from __future__ import annotations

import hashlib
import importlib.util
import json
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
KEY = "BLOG-PROGRAMME"
ISSUE = 2854
PROJECT_ID = "01a24d28-ff17-713e-9270-5e00b83ee86a"
MANIFEST = ROOT / "acceptance" / "programme" / (KEY + ".toml")
RECEIPT = ROOT / "docs" / "evidence" / "rework" / (KEY + ".json")
GAP = ROOT / "docs" / "evidence" / "rework" / KEY / "p2-provenance-gap.json"
LIVE = ROOT / "docs" / "evidence" / "rework" / KEY / "2026-12-16-projects-get.json"
GAPS_MD = ROOT / "docs" / "evidence" / "rework" / KEY / "status-gaps.md"
OUTPUT_PROVENANCE = ROOT / "docs" / "evidence" / "rework" / KEY / "output-provenance.json"
PINS = ROOT / "docs" / "evidence" / "rework" / KEY / "test-pins.json"
GATE = ROOT / "scripts" / "check-blog-programme-gate.py"
PINNED_BLOG_TESTS = (
    "crates/actions/tests/blog_seam.rs",
    "crates/actions/tests/blog_seam_variable.rs",
    "crates/actions/tests/blog_verify_retrieval.rs",
)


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
        """@verify=BLOG-PROGRAMME.1 — the manifest carries an executable check and the receipt is green."""
        manifest = load_toml(MANIFEST)
        project = manifest.get("project", {})
        self.assertEqual(project.get("key"), KEY)
        self.assertTrue(str(project.get("gate") or "").strip())
        # T0 delivery (#4339): the manifest declares evidence_class behavioural and the full
        # gate-check set (including scope coverage); the capability gate is one of its checks.
        gate_checks = project.get("gate_checks") or []
        self.assertIn("BLOG-PROGRAMME-capability-gate", gate_checks)
        self.assertIn("BLOG-PROGRAMME-scope-coverage", gate_checks)
        self.assertEqual(project.get("evidence_class"), "behavioural")
        check = next(r for r in manifest["check"] if r.get("id") == "BLOG-PROGRAMME-capability-gate")
        self.assertEqual(check.get("kind"), "command")
        self.assertIn("scripts/check-", check.get("command", ""))
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts/check-blog-programme-gate.py"), "--self-test"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("project"), KEY)
        # After the T0 delivery (#4339/#4338) the manifest declares the full behavioural
        # check set, so the regenerated receipt is honestly red while the project's P2 gaps
        # stay open; the capability gate (P1) is the check that passes.
        passed = {r["id"]: r["result"] for r in receipt.get("checks", [])}
        self.assertEqual(passed.get("BLOG-PROGRAMME-capability-gate"), "pass")
        failing = [r["id"] for r in receipt.get("checks", []) if r.get("result") != "pass"]
        self.assertEqual(receipt.get("verdict"), "green" if not failing else "red")
        self.assertEqual(len(receipt.get("failures") or []), len(failing))

        verifier = load_verifier()
        required, detail = verifier.gate_problem(
            {"project": {"key": KEY, "gate": "x", "gate_checks": []}}, {"status": "active"}, []
        )
        self.assertTrue(required)
        self.assertIn("no executable checks", detail)
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, [])
        self.assertTrue(required)
        self.assertIn("did not run", detail)
        # The capability-gate receipt alone discharges the capability-gate check; the extended
        # manifest gate also requires the snapshot checks (scope coverage among them), which
        # this receipt does not carry.
        capability_only = {
            "project": {**project, "gate_checks": ["BLOG-PROGRAMME-capability-gate"]},
            "check": manifest["check"],
        }
        self.assertEqual(
            verifier.gate_problem(capability_only, {"status": "active"}, receipt.get("checks", [])),
            (True, None),
        )
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, receipt.get("checks", []))
        self.assertTrue(required)
        self.assertIn("BLOG-PROGRAMME-scope-coverage", detail)


class ProvenanceGapTests(unittest.TestCase):
    def test_p2_provenance_gap_is_recorded_open(self):
        """@verify=BLOG-PROGRAMME.2 — P2 is recorded OPEN, owned by #2918, not falsely closed."""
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
        self.assertIn("#2918", gap["owner"])
        manifest = load_toml(MANIFEST)
        self.assertNotIn("allow", manifest, "an [[allow]] block is refused")
        for row in manifest.get("check", []):
            text = (str(row.get("id")) + " " + str(row.get("description"))).lower()
            self.assertNotIn("provenance", text, "the manifest must not claim P2 discharged")
        provenance = json.loads(OUTPUT_PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(provenance["project"], KEY)
        summary = provenance["summary"]
        self.assertEqual(summary["outputs"], gap["outputs"])
        self.assertEqual(summary["gate_recorded"], gap["gate_recorded"])
        self.assertEqual(summary["commit_recorded"], gap["commit_recorded"])
        self.assertEqual(summary["placeholder_pages"], 0)
        self.assertEqual(summary["thin_pages"], 0)
        self.assertEqual(len(provenance["outputs"]), summary["outputs"])
        shared = [g for g in provenance["gaps"] if g.get("kind") == "shared-code"]
        self.assertTrue(shared)
        self.assertEqual(shared[0]["field"], "provenance.commit")
        self.assertEqual(shared[0]["owner_unit"], "#2918")
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P2", gaps_text)
        self.assertIn("OPEN", gaps_text)
        self.assertIn("#2918", gaps_text)
        self.assertIn("not closed by this lane", gaps_text)


class StatusTruthTests(unittest.TestCase):
    def test_live_status_held_open_with_gaps_recorded(self):
        """@verify=BLOG-PROGRAMME.3 — the live row is not closed while P2 is open; gaps are recorded."""
        self.assertFalse(status_rule("closed", True, False))
        self.assertFalse(status_rule("closed", False, True))
        self.assertTrue(status_rule("closed", True, True))
        self.assertTrue(status_rule("active", True, False))
        self.assertFalse(status_rule("active", False, False, gaps_recorded=False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        passed = {r["id"]: r["result"] for r in receipt.get("checks", [])}
        p1_pass = passed.get("BLOG-PROGRAMME-capability-gate") == "pass"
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
        self.assertGreaterEqual(int(row.get("version") or 0), 5)
        meta = row.get("meta") or {}
        self.assertEqual(meta.get("acceptance_audit_unit"), "2854")
        self.assertIn("#2918", str(meta.get("acceptance_audit_reason") or ""))
        self.assertIn("capability", str(meta.get("acceptance_audit_scope") or ""))
        self.assertEqual(meta.get("gate"), receipt.get("gate"))
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P3", gaps_text)
        self.assertIn("OPEN", gaps_text)
        self.assertIn(status, gaps_text)
        self.assertIn("projects.update", gaps_text)
        self.assertIn("acceptance_audit_unit", gaps_text)
        self.assertIn("version 5", gaps_text)


class PinRegistryTests(unittest.TestCase):
    def test_pin_registry_matches_pinned_files(self):
        """@verify=BLOGPIN.1 — every pinned blog seam test file matches its recorded sha256."""
        pins = json.loads(PINS.read_text(encoding="utf-8"))
        self.assertEqual(pins.get("project"), KEY)
        self.assertEqual(pins.get("schema"), "test-pins/v1")
        files = pins.get("files", {})
        self.assertEqual(set(files), set(PINNED_BLOG_TESTS))
        for relative in PINNED_BLOG_TESTS:
            path = ROOT / relative
            self.assertTrue(path.is_file(), relative)
            actual = hashlib.sha256(path.read_bytes()).hexdigest()
            self.assertEqual(files[relative], actual, f"{relative} pin is stale")
            self.assertRegex(files[relative], r"^[0-9a-f]{64}$")

    def test_tampered_pin_is_refused(self):
        """@verify=BLOGPIN.2 — the gate refuses a recorded pin that drifted from its file."""
        spec = importlib.util.spec_from_file_location("blog_gate_pins", GATE)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        original = json.loads(PINS.read_text(encoding="utf-8"))
        tampered = json.loads(PINS.read_text(encoding="utf-8"))
        relative = PINNED_BLOG_TESTS[0]
        tampered["files"][relative] = "0" * 64
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "test-pins.json"
            bad.write_text(json.dumps(tampered, indent=2) + "\n", encoding="utf-8")
            module.PINS = bad
            with self.assertRaises(SystemExit) as caught:
                module.self_test()
            self.assertIn(f"{relative} changed since it was pinned", str(caught.exception))
        self.assertEqual(json.loads(PINS.read_text(encoding="utf-8")), original)


if __name__ == "__main__":
    unittest.main(verbosity=2)
