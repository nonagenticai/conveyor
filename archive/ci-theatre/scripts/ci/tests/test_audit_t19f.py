#!/usr/bin/env python3
"""T19F audit acceptance tests (issue #2900).

@verify=T19F.1 — the declared gate is discharged by an executable check.
@verify=T19F.2 — every closure output names its real gate and commit.
@verify=T19F.3 — the live status matches measured delivery.

Run: python3 scripts/ci/tests/test_audit_t19f.py
"""

from __future__ import annotations

import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MANIFEST = ROOT / "acceptance" / "programme" / "T19F.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T19F.json"
SNAPSHOT_DATA = ROOT / "docs" / "design" / "data"
OUTPUTS_INDEX = ROOT / "docs" / "design" / "docs" / "outputs.js"
CHECK_OUTPUTS = ROOT / "docs" / "design" / "scripts" / "check-outputs.cjs"
READBACK = ROOT / "docs" / "evidence" / "t19f" / "acceptance-fix" / "05-live-project-readback.json"
PLACEHOLDER = re.compile(
    r"\b(TBD|TODO|FIXME|placeholder|lorem ipsum|to be written|coming soon)\b", re.I
)


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def manifest_data() -> dict:
    return tomllib.loads(MANIFEST.read_text(encoding="utf-8"))


def parse_index(text: str) -> dict:
    start = text.find("{")
    end = text.rfind("}")
    if start < 0 or end < start:
        raise AssertionError("outputs.js carries no JSON object")
    return json.loads(text[start : end + 1])


def body_text(html: str) -> str:
    body = re.sub(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", " ", html, flags=re.S | re.I)
    body = re.sub(r"<[^>]+>", " ", body)
    return re.sub(r"\s+", " ", body).strip()


def output_problems(entry: dict, page_text: str) -> list[str]:
    problems: list[str] = []
    provenance = entry.get("provenance")
    if not isinstance(provenance, dict):
        return ["no provenance"]
    if not str(provenance.get("gate") or "").strip():
        problems.append("no recorded gate")
    if not str(provenance.get("commit") or "").strip():
        problems.append("no recorded commit")
    owner = str(provenance.get("owner") or "").strip()
    if not owner or owner in ("FR Test", "conveyor-e2e"):
        problems.append(f"not a real owner: {owner!r}")
    text = body_text(page_text)
    if PLACEHOLDER.search(text):
        problems.append("placeholder body")
    if len(text.split()) < 20:
        problems.append(f"thin body ({len(text.split())} words)")
    return problems


def t19f_outputs() -> tuple[dict, list[dict]]:
    index = parse_index(OUTPUTS_INDEX.read_text(encoding="utf-8"))
    if not SNAPSHOT_DATA.joinpath("programme.json").is_file():
        raise AssertionError("the snapshot programme.json is not materialized")
    programme = json.loads(SNAPSHOT_DATA.joinpath("programme.json").read_text(encoding="utf-8"))
    row = next(p for p in programme.get("projects", []) if p.get("key") == "T19F")
    outputs = [
        o for o in index.get("outputs", [])
        if o.get("project_key") == "T19F" or o.get("project_id") == row["id"]
    ]
    return index, outputs


def status_decision(status: str, p1_pass: bool, p2_pass: bool) -> str:
    """The T19F.3 rule: closed is supported only while both parts pass."""
    if status == "closed":
        return "closed-supported" if (p1_pass and p2_pass) else "reopen-required"
    if status == "active":
        return "open" if not (p1_pass and p2_pass) else "close-available"
    return "unknown"


class AuditT19FOne(unittest.TestCase):
    """@verify=T19F.1 — the declared gate is discharged by an executable check."""

    def test_declared_gate_has_an_executable_check(self):
        manifest = manifest_data()
        gate_checks = manifest["project"]["gate_checks"]
        rows = {row["id"]: row for row in manifest["check"]}
        # Positive fixture: the manifest binds the executable gate checks.
        self.assertIn("T19F-live-gate", gate_checks)
        self.assertIn("T19F-forum-gate", gate_checks)
        self.assertEqual(rows["T19F-live-gate"].get("kind"), "command")
        self.assertIn("t19f-live-gate-check.py --check", rows["T19F-live-gate"]["command"])
        self.assertEqual(rows["T19F-forum-gate"].get("kind"), "command")
        self.assertIn(
            "check-t19f-forum-gate.py --self-test", rows["T19F-forum-gate"]["command"]
        )
        # The binding check exits 0 against the checked-in manifest and test files.
        completed = subprocess.run(
            [sys.executable, "-I", "scripts/check-t19f-forum-gate.py", "--self-test"],
            cwd=ROOT, capture_output=True, text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
        # Positive and negative fixtures through verify-project's own gate_problem.
        verify_project = load("verify_project", ROOT / "scripts" / "verify-project.py")
        row = {"status": "closed"}
        passing = [{"id": cid, "result": "pass"} for cid in gate_checks]
        required, detail = verify_project.gate_problem(manifest, row, passing)
        self.assertTrue(required)
        self.assertIsNone(detail)
        failing = [
            {"id": cid, "result": "fail" if cid == "T19F-forum-gate" else "pass"}
            for cid in gate_checks
        ]
        required, detail = verify_project.gate_problem(manifest, row, failing)
        self.assertTrue(required)
        self.assertIsNotNone(detail)
        self.assertIn("T19F-forum-gate", detail)
        # Negative fixture: a manifest whose gate clause lost its binding is refused.
        gate_module = load(
            "check_t19f_forum_gate", ROOT / "scripts" / "check-t19f-forum-gate.py"
        )
        original = gate_module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            broken = Path(tmp) / "T19F.toml"
            text = MANIFEST.read_text(encoding="utf-8").replace(
                "the direct architecture.board_decide path is unchanged",
                "the direct architecture.board_decide path was removed",
                1,
            )
            broken.write_text(text, encoding="utf-8")
            gate_module.MANIFEST = broken
            try:
                problems = gate_module.mapping_problems()
            finally:
                gate_module.MANIFEST = original
        self.assertTrue(any("maps to no evidence" in p for p in problems), problems)
        # The recorded acceptance receipt shows the executable checks passing.
        if EVIDENCE.is_file():
            evidence = json.loads(EVIDENCE.read_text(encoding="utf-8"))
            checks = {c.get("id"): c.get("result") for c in evidence.get("checks", [])}
            self.assertEqual(checks.get("T19F-live-gate"), "pass")
            self.assertEqual(checks.get("T19F-forum-gate"), "pass")


class AuditT19FTwo(unittest.TestCase):
    """@verify=T19F.2 — every closure output names its real gate and commit."""

    def test_outputs_carry_gate_commit_and_real_content(self):
        # Positive fixture: the real check-outputs script accepts a recorded gate and commit.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "design"
            (root / "scripts").mkdir(parents=True)
            (root / "docs").mkdir(parents=True)
            script = root / "scripts" / "check-outputs.cjs"
            shutil.copy2(CHECK_OUTPUTS, script)
            (root / "docs" / "output-fixture.html").write_text("<html>ok</html>", encoding="utf-8")

            def run_index(entry: dict) -> subprocess.CompletedProcess:
                text = "window.CONVEYOR_OUTPUTS = " + json.dumps({"outputs": [entry]}) + ";\n"
                (root / "docs" / "outputs.js").write_text(text, encoding="utf-8")
                return subprocess.run(
                    ["node", str(script)], capture_output=True, text=True
                )

            positive = {
                "path": "docs/output-fixture.html",
                "provenance": {"gate": "g-1", "commit": "abc123"},
            }
            result = run_index(positive)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            # Negative fixtures: a missing gate or a missing commit is refused.
            for field in ("gate", "commit"):
                broken = {
                    "path": "docs/output-fixture.html",
                    "provenance": {"gate": "g-1", "commit": "abc123"},
                }
                broken["provenance"].pop(field)
                result = run_index(broken)
                self.assertNotEqual(result.returncode, 0, f"a missing {field} was accepted")
                self.assertIn(f"no recorded {field}", result.stdout)
        # The real script's own refusal/acceptance fixtures pass.
        self_test = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"], capture_output=True, text=True
        )
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        # Every published T19F output carries provenance and real content.
        _index, outputs = t19f_outputs()
        self.assertGreater(len(outputs), 0)
        for entry in outputs:
            path = ROOT / "docs" / "design" / entry["path"]
            self.assertTrue(path.is_file(), f"missing page {entry.get('path')}")
            problems = output_problems(entry, path.read_text(encoding="utf-8"))
            self.assertEqual(problems, [], f"{entry.get('id')}: {problems}")
        # Negative fixture: the same validator rejects a stripped provenance/placeholder.
        sample = json.loads(json.dumps(outputs[0]))
        sample["provenance"].pop("gate")
        self.assertIn("no recorded gate", output_problems(sample, "enough words " * 30))
        sample = json.loads(json.dumps(outputs[0]))
        sample["provenance"]["owner"] = "FR Test"
        self.assertIn("not a real owner: 'FR Test'", output_problems(sample, "enough words " * 30))
        self.assertIn("placeholder body", output_problems(outputs[0], "<p>TODO</p>" * 10))


class AuditT19FThree(unittest.TestCase):
    """@verify=T19F.3 — the live status matches measured delivery."""

    def test_status_matches_measured_delivery(self):
        manifest = manifest_data()
        pin = next(c for c in manifest["check"] if c["id"] == "T19F-project")
        self.assertEqual(pin.get("status"), "closed")
        if SNAPSHOT_DATA.joinpath("programme.json").is_file():
            programme = json.loads(
                SNAPSHOT_DATA.joinpath("programme.json").read_text(encoding="utf-8")
            )
            row = next(p for p in programme["projects"] if p.get("key") == "T19F")
            self.assertEqual(row.get("status"), pin["status"])
        # The recorded live read-back of the project row.
        self.assertTrue(READBACK.is_file(), f"missing live read-back {READBACK}")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        live = readback.get("project", readback)
        self.assertEqual(live.get("key"), "T19F")
        self.assertEqual(live.get("status"), "closed")
        self.assertEqual((live.get("meta") or {}).get("closure_deferred_to_tranche"), 6)
        # P1 and P2 are measured on the current tree.
        evidence = json.loads(EVIDENCE.read_text(encoding="utf-8"))
        checks = {c.get("id"): c.get("result") for c in evidence.get("checks", [])}
        p1_pass = (
            evidence.get("verdict") == "green"
            and checks.get("T19F-review") == "pass"
            and checks.get("T19F-live-gate") == "pass"
            and checks.get("T19F-forum-gate") == "pass"
        )
        _index, outputs = t19f_outputs()
        p2_pass = bool(outputs) and all(
            not output_problems(
                entry,
                (ROOT / "docs" / "design" / entry["path"]).read_text(encoding="utf-8"),
            )
            for entry in outputs
        )
        self.assertTrue(p1_pass, "P1 did not pass")
        self.assertTrue(p2_pass, "P2 did not pass")
        self.assertEqual(status_decision(live["status"], p1_pass, p2_pass), "closed-supported")
        # Negative fixtures: closed on a failing P1 or P2 is not allowed.
        self.assertEqual(status_decision("closed", False, True), "reopen-required")
        self.assertEqual(status_decision("closed", True, False), "reopen-required")
        self.assertEqual(status_decision("active", False, False), "open")
        # verify-project refuses a closed pin against an active row (negative) and accepts
        # a closed pin against the closed row (positive).
        verify_project = load("verify_project", ROOT / "scripts" / "verify-project.py")

        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)

            class _Snapshot:
                def __init__(self, status: str, with_closure: bool = True) -> None:
                    self.status = status
                    self.path = tmp / "data"
                    self.path.mkdir(parents=True, exist_ok=True)
                    self.outputs: list[dict] = []
                    self.work: dict = {"approvals": [], "approval_decisions": []}
                    if not with_closure:
                        return
                    page = tmp / "docs" / "output-closure-t19f.html"
                    page.parent.mkdir(parents=True, exist_ok=True)
                    page.write_text(
                        "<html><body><h1>Closure Review — T19F</h1>"
                        "<h2>Decision</h2><p>Closed on the measured record.</p>"
                        "<h2>Open items</h2><p>None.</p></body></html>",
                        encoding="utf-8",
                    )
                    self.outputs = [
                        {
                            "id": "out-closure-t19f",
                            "category": "closure-review",
                            "project_key": "T19F",
                            "project_id": "p-t19f",
                            "path": "docs/output-closure-t19f.html",
                            "published_at": "2026-12-06T00:00:00Z",
                            "status": "approved",
                            "provenance": {"status": "approved"},
                        }
                    ]
                    self.work = {
                        "approvals": [
                            {
                                "id": "gate-t19f",
                                "gate": "closure",
                                "status": "approved",
                                "project_id": "p-t19f",
                                "created_at": "2026-12-06T00:00:00Z",
                                "requested_by": "u-requester",
                                "meta": {"target": "project/p-t19f/close"},
                            }
                        ],
                        "approval_decisions": [
                            {
                                "approval_id": "gate-t19f",
                                "decision": "approve",
                                "approver_id": "u-approver",
                            }
                        ],
                    }

                def project(self, key: str) -> dict:
                    return {"id": "p-t19f", "key": key, "status": self.status}

            ok, detail = verify_project.check_project(
                _Snapshot("closed"), "T19F", {"status": "closed"}
            )
            self.assertTrue(ok, detail)
            # A status pin alone proves the row only: without a published closure review and a
            # distinct-approver closure gate the closed claim is refused (T0-CLAIM.2).
            ok, detail = verify_project.check_project(
                _Snapshot("closed", with_closure=False), "T19F", {"status": "closed"}
            )
            self.assertFalse(ok)
            self.assertIn("no published closure review", detail)
            ok, detail = verify_project.check_project(
                _Snapshot("active"), "T19F", {"status": "closed"}
            )
            self.assertFalse(ok)
            self.assertIn("expected 'closed'", detail)


if __name__ == "__main__":
    unittest.main(verbosity=2)
