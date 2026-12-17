#!/usr/bin/env python3
"""Controls for the honest Lean verifier (#2649 P3).

Uses a fake Lean executable so the control logic (source scan, `#print axioms` parsing,
standard-axiom whitelist) is tested without a toolchain. The real check runs the same wrapper
with `lake env lean` in proof.yml.
"""

from __future__ import annotations

import hashlib
import importlib.util
import json
import os
import shutil
import stat
import subprocess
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

CERT_SPEC = importlib.util.spec_from_file_location(
    "certificate", ROOT / "scripts" / "proof" / "certificate.py"
)
assert CERT_SPEC and CERT_SPEC.loader
certificate = importlib.util.module_from_spec(CERT_SPEC)
CERT_SPEC.loader.exec_module(certificate)

STD_OUTPUT = "'svc_10_2_holds' depends on axioms: [propext, Classical.choice, Quot.sound]"
COPIED = (
    "proof/Proof.lean",
    "proof/extracted/ProofCore.lean",
    "proof/lean/Conveyor/Domain/Board.lean",
    "proof/lean/Conveyor/Domain/Approval.lean",
    "proof/lean/Conveyor/Rules/VerifyRoute.lean",
    "proof/lean/Conveyor/Scenarios.lean",
    "proof/generated/Spec.lean",
    "proof/lakefile.lean",
    "proof/lean-toolchain",
    "proof/scripts/verify-lean.py",
    "proof/scripts/verify-slice.sh",
    "proof/verify/slice_import.lean",
    "proof/contracts/contracts.json",
    "proof/certificates/svc-10.2.json",
    "proof/verifier/svc_10_2_holds.json",
    "crates/proof-core/src/board.rs",
    "crates/proof-core/src/approval.rs",
    "scripts/proof/certificate.py",
)


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def copy_repo_tree(root: Path) -> None:
    """Copy the committed certificate, proof tree and verifier record into a temp root."""
    for rel in COPIED:
        source = ROOT / rel
        if not source.is_file():
            continue
        dest = root / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, dest)


def write_record(root: Path, axioms: list[str], *, valid: bool | None = None) -> None:
    source = (root / "proof/verify/slice_import.lean").read_text(encoding="utf-8")
    verdict = {
        "valid": True if valid is None else valid,
        "axioms": axioms,
        "reasons": [] if valid is not False else ["non-standard axiom: sorryAx"],
    }
    record = verify_lean.build_record(root, "svc_10_2_holds", verdict, source)
    verify_lean.write_record(root, Path("proof/verifier/svc_10_2_holds.json"), record)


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


class PBCert1AxiomReplay(unittest.TestCase):
    """PBCERT-1 — the axiom list is replayed from a real #print axioms check."""

    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        copy_repo_tree(self.root)
        self.cert_path = self.root / "proof/certificates/svc-10.2.json"
        self.cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        self.lean = fake_lean(self.root, STD_OUTPUT)
        source = (self.root / "proof/verify/slice_import.lean").read_text(encoding="utf-8")
        verdict = verify_lean.verify(source, "svc_10_2_holds", self.lean)
        self.assertTrue(verdict["valid"], verdict)
        self.assertEqual(
            sorted(verdict["axioms"]), ["Classical.choice", "Quot.sound", "propext"]
        )
        write_record(self.root, verdict["axioms"])
        self.cert["axioms"] = verdict["axioms"]
        self.cert_path.write_text(json.dumps(self.cert), encoding="utf-8")

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def errors_for(self, axioms: list[str]) -> list[str]:
        cert = dict(self.cert)
        cert["axioms"] = axioms
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")
        return certificate.verify_certificate(self.root, self.cert_path)

    def test_matching_axiom_list_verifies(self) -> None:
        self.assertEqual(certificate.verify_certificate(self.root, self.cert_path), [])

    def test_extra_missing_or_replaced_axiom_is_refused(self) -> None:
        base = self.cert["axioms"]
        controls = {
            "extra": base + ["sorryAx"],
            "missing": base[:2],
            "replaced": [base[0], base[1], base[0]],
        }
        for name, axioms in controls.items():
            errors = self.errors_for(axioms)
            self.assertTrue(errors, f"{name} axiom control passed: {axioms}")
            self.assertTrue(
                any("axioms" in e or "non-standard" in e for e in errors), errors
            )

    def test_non_standard_record_axiom_is_refused(self) -> None:
        write_record(self.root, ["propext", "sorryAx"], valid=False)
        cert = dict(self.cert)
        cert["axioms"] = self.cert["axioms"]
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")
        errors = certificate.verify_certificate(self.root, self.cert_path)
        self.assertTrue(errors)
        self.assertTrue(
            any("not valid" in e or "sorryAx" in e or "axioms" in e for e in errors),
            errors,
        )


class PBCert2ProofBinding(unittest.TestCase):
    """PBCERT-2 — theorem declaration and proof/theory digests bind the certificate."""

    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        copy_repo_tree(self.root)
        self.cert_path = self.root / "proof/certificates/svc-10.2.json"
        self.proof = self.root / "proof/Proof.lean"

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def errors(self) -> list[str]:
        return certificate.verify_certificate(self.root, self.cert_path)

    def test_committed_certificate_is_green_and_digests_the_proof_files(self) -> None:
        self.assertEqual(self.errors(), [])
        cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        record = json.loads(
            (self.root / "proof/verifier/svc_10_2_holds.json").read_text(encoding="utf-8")
        )
        pairs = {
            "proof_digest": "proof/Proof.lean",
            "theory_digest": "proof/lean/Conveyor/Domain/Board.lean",
            "extracted_digest": "proof/extracted/ProofCore.lean",
        }
        for field, rel in pairs.items():
            expected = sha((ROOT / rel).read_bytes())
            self.assertEqual(cert[field], expected, field)
            self.assertEqual(record["digests"][rel], expected, rel)

    def test_renamed_theorem_is_refused(self) -> None:
        self.proof.write_text(
            self.proof.read_text(encoding="utf-8").replace(
                "theorem svc_10_2_holds", "theorem svc_10_2_holds_renamed"
            ),
            encoding="utf-8",
        )
        errors = self.errors()
        self.assertTrue(errors)
        self.assertTrue(any("proof_digest" in e or "stale" in e or "not declared" in e for e in errors), errors)

    def test_reverted_or_edited_proof_is_refused(self) -> None:
        for content in (
            "import ProofCore\n",
            self.proof.read_text(encoding="utf-8") + "\n-- edited\n",
        ):
            self.proof.write_text(content, encoding="utf-8")
            errors = self.errors()
            self.assertTrue(errors)
            self.assertTrue(any("proof_digest" in e or "stale" in e for e in errors), errors)

    def test_exact_declaration_not_substring_even_with_fresh_digests(self) -> None:
        self.proof.write_text(
            "-- theorem svc_10_2_holds\ntheorem svc_10_2_holds_extra : True := trivial\n",
            encoding="utf-8",
        )
        cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        cert["proof_digest"] = sha(self.proof.read_bytes())
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")
        write_record(self.root, cert["axioms"])
        errors = self.errors()
        self.assertTrue(any("is not declared" in e for e in errors), errors)


class PBCert3OneVerifier(unittest.TestCase):
    """PBCERT-3 — standalone and proof CI checks agree on every control."""

    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        copy_repo_tree(self.root)
        self.cert_path = self.root / "proof/certificates/svc-10.2.json"
        self.proof = self.root / "proof/Proof.lean"
        self.script = self.root / "proof/scripts/verify-slice.sh"

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def standalone(self) -> subprocess.CompletedProcess:
        return subprocess.run(
            [
                "python3",
                "-I",
                str(self.root / "scripts/proof/certificate.py"),
                "--root",
                str(self.root),
                "--all",
                "--check",
            ],
            capture_output=True,
            text=True,
            check=False,
        )

    def ci_verifier(self, stdout: str = STD_OUTPUT) -> subprocess.CompletedProcess:
        lean = fake_lean(self.root, stdout)
        env = dict(os.environ)
        env["VERIFY_SLICE_LOCAL_LEAN_CMD"] = lean
        return subprocess.run(
            ["bash", str(self.script), "svc_10_2_holds"],
            capture_output=True,
            text=True,
            check=False,
            env=env,
        )

    def assert_agree(self, expect_green: bool) -> tuple[subprocess.CompletedProcess, subprocess.CompletedProcess]:
        standalone = self.standalone()
        ci = self.ci_verifier()
        if expect_green:
            self.assertEqual(standalone.returncode, 0, standalone.stderr)
            self.assertEqual(ci.returncode, 0, ci.stderr)
        else:
            self.assertNotEqual(ci.returncode, 0, f"CI verifier accepted control\n{ci.stdout}")
            self.assertNotEqual(
                standalone.returncode, 0, f"standalone accepted control\n{standalone.stdout}"
            )
        return standalone, ci

    def test_green_certificate_passes_both_checks(self) -> None:
        self.assert_agree(True)

    def test_tampered_axiom_list_fails_both_checks(self) -> None:
        cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        cert["axioms"] = ["propext", "Classical.choice"]
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")
        self.assert_agree(False)

    def test_reverted_proof_fails_both_checks(self) -> None:
        self.proof.write_text("import ProofCore\n", encoding="utf-8")
        self.assert_agree(False)

    def test_other_theorem_name_fails_both_checks(self) -> None:
        cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        cert["theorem"] = "other_theorem"
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")
        self.assert_agree(False)


if __name__ == "__main__":
    unittest.main()
