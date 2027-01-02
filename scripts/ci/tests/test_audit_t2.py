#!/usr/bin/env python3
"""Acceptance tests for issue #2901 — T2 Decision ladder executable acceptance.

Run: python3 scripts/ci/tests/test_audit_t2.py
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import json
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GATE_SCRIPT = ROOT / "scripts" / "check-t2-decision-ladder-gate.py"
MANIFEST = ROOT / "acceptance" / "programme" / "T2.toml"
T2_PROJECT_ID = "01a1d039-0d33-7282-b7b0-6dde32c38ab1"
PLACEHOLDER = re.compile(r"\b(TODO|TBD|placeholder|FIXME|Lorem ipsum)\b", re.IGNORECASE)
BAD_OWNERS = {"fr test", "conveyor-e2e"}


def load_gate_module():
    spec = importlib.util.spec_from_file_location("check_t2_decision_ladder_gate", GATE_SCRIPT)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def capability_check_discharges_gate(manifest: dict) -> bool:
    """The manifest binds an executable capability check for the declared gate."""
    checks = {
        str(check.get("id")): check
        for check in manifest.get("check", [])
        if check.get("id")
    }
    for check_id in manifest.get("project", {}).get("gate_checks", []):
        check = checks.get(str(check_id))
        if not check:
            continue
        if check.get("kind") != "command":
            continue
        if check.get("severity") != "P0":
            continue
        if "scripts/check-t2-decision-ladder-gate.py --check" in str(
            check.get("command", "")
        ):
            return True
    return False


def output_problems(outputs: list[dict], page_text=None) -> list[str]:
    """P2: every output carries recorded gate+commit, a real owner, and no placeholder body."""
    problems: list[str] = []
    for entry in outputs:
        label = entry.get("id") or entry.get("path") or "<output>"
        provenance = entry.get("provenance")
        if not isinstance(provenance, dict):
            problems.append(f"{label}: no provenance object")
            continue
        if not isinstance(provenance.get("gate"), str) or not provenance["gate"].strip():
            problems.append(f"{label}: no recorded gate")
        if not isinstance(provenance.get("commit"), str) or not provenance["commit"].strip():
            problems.append(f"{label}: no recorded commit")
        owner = provenance.get("owner") or entry.get("owner")
        if not isinstance(owner, str) or not owner.strip():
            problems.append(f"{label}: no owner")
        elif owner.strip().casefold() in BAD_OWNERS:
            problems.append(f"{label}: placeholder owner {owner!r}")
        body = entry.get("body")
        if body is None and page_text is not None and entry.get("path"):
            body = page_text(entry["path"])
        if isinstance(body, str) and PLACEHOLDER.search(body):
            problems.append(f"{label}: placeholder/TODO content")
    return problems


def status_action(status: str, p1_green: bool, p2_green: bool) -> str:
    """P3: closed only when P1 and P2 pass; otherwise reopen or hold open."""
    if status == "closed":
        return "none" if (p1_green and p2_green) else "reopen"
    if status in {"active", "open"}:
        return "eligible_to_close" if (p1_green and p2_green) else "hold_open"
    return "unknown_status"


def html_text(html: str) -> str:
    text = re.sub(r"<[^>]+>", " ", html)
    return " ".join(text.split())


class T2Acceptance(unittest.TestCase):
    """@verify=T2.1 the declared gate is discharged by an executable check."""

    def test_t2_1_capability_check_discharges_declared_gate(self):
        """@verify=T2.1 the declared gate is discharged by an executable check."""
        completed = subprocess.run(
            [sys.executable, "-I", str(GATE_SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("4 clauses", completed.stdout)

        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        self.assertTrue(
            capability_check_discharges_gate(manifest),
            "T2.toml does not bind an executable capability check for the declared gate",
        )

        module = load_gate_module()
        # Positive fixture: every clause maps to a defined test.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "tests").mkdir()
            (root / "tests" / "a.rs").write_text(
                "#[tokio::test(flavor = \"multi_thread\")]\nasync fn proves_clause() {}\n",
                encoding="utf-8",
            )
            clauses = {"a rule holds": (("tests/a.rs", "proves_clause"),)}
            self.assertEqual(module.validate_mapping("a rule holds", clauses, root), [])
            # Negative fixture: an unmapped clause and a non-test helper both fail.
            (root / "tests" / "a.rs").write_text(
                "async fn helper_only() {}\n", encoding="utf-8"
            )
            problems = module.validate_mapping("a rule holds; another clause", clauses, root)
            self.assertTrue(any("another clause" in p for p in problems), problems)
            self.assertTrue(any("proves_clause" in p for p in problems), problems)
            # Negative manifest fixture: dropping the capability check stops discharge.
            broken = json.loads(json.dumps(manifest))
            broken["project"]["gate_checks"] = [
                i for i in broken["project"]["gate_checks"] if i != "T2-decision-ladder-gate"
            ]
            self.assertFalse(capability_check_discharges_gate(broken))

        # --check validates content-bound evidence: matching digests pass regardless of commit;
        # a stale test or source digest is refused.
        with tempfile.TemporaryDirectory() as tmp:
            evidence = Path(tmp) / "run.json"
            good = {
                "schema": "gate-evidence/v1",
                "slice": "T2",
                "gate": "decision-ladder",
                "commit": "0" * 40,
                "filters": list(module.REFS),
                "exit": 0,
                "tests_passed": list(module.REFS),
                "test_files": module.test_file_digests(ROOT),
                "source_files": module.source_file_digests(ROOT),
                "output_digest": "sha256:" + "0" * 64,
            }
            evidence.write_text(json.dumps(good), encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(
                io.StringIO()
            ):
                self.assertEqual(module.check(evidence, ROOT), 0)
            test_key = next(iter(good["test_files"]))
            source_key = next(iter(good["source_files"]))
            for broken in (
                dict(
                    good,
                    test_files={**good["test_files"], test_key: "sha256:" + "a" * 64},
                ),
                dict(
                    good,
                    source_files={**good["source_files"], source_key: "sha256:" + "b" * 64},
                ),
                dict(good, commit="f" * 40, exit=1),
            ):
                evidence.write_text(json.dumps(broken), encoding="utf-8")
                with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(
                    io.StringIO()
                ):
                    self.assertEqual(module.check(evidence, ROOT), 1)

        # The refreshed T2-gate evidence binds the current tested source and test-file digests
        # and all 22 named decision-ladder tests passed: the receipt's capability row passes.
        receipt_path = ROOT / "docs" / "evidence" / "rework" / "T2.json"
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
        self.assertEqual(
            (receipt.get("snapshot") or {}).get("git_sha"),
            "0233ef455da561b144e34d4ec137709d4d5d0cf8",
        )
        row = next(
            check
            for check in receipt.get("checks", [])
            if check.get("id") == "T2-decision-ladder-gate"
        )
        self.assertEqual(row.get("result"), "pass")
        binding = module.gate_evidence.binding_from_script(ROOT, GATE_SCRIPT)
        self.assertEqual(
            module.gate_evidence.content_block_problems(
                row,
                filters=binding["filters"],
                test_files=binding["test_files"],
                source_files=binding["source_files"],
                expected_snapshot_sha=(receipt.get("snapshot") or {}).get("git_sha"),
            ),
            [],
        )

    def test_t2_2_outputs_carry_recorded_provenance(self):
        """@verify=T2.2 every closure output names its real gate and commit."""
        good = {
            "id": "o-good",
            "path": "docs/output-o-good.html",
            "provenance": {
                "gate": "gate-1",
                "commit": "a" * 40,
                "owner": "georgiedekker",
            },
            "body": "A complete closure output body with real content.",
        }
        self.assertEqual(output_problems([good]), [])
        self.assertEqual(
            output_problems([good], page_text=lambda _p: "A real rendered page"),
            [],
        )
        cases = [
            ({"provenance": {**good["provenance"], "gate": ""}}, "recorded gate"),
            ({"provenance": {**good["provenance"], "commit": " "}}, "recorded commit"),
            ({"provenance": {**good["provenance"], "owner": "FR Test"}}, "placeholder owner"),
            ({"provenance": {**good["provenance"], "owner": "conveyor-e2e"}}, "placeholder owner"),
            ({"body": "TODO: write the closure review later"}, "placeholder/TODO"),
        ]
        for patch, expected in cases:
            broken = {**good, **patch}
            problems = output_problems([broken])
            self.assertTrue(
                any(expected in problem for problem in problems),
                f"{expected!r} not reported: {problems}",
            )

        index_path = ROOT / "docs" / "design" / "docs" / "outputs.js"
        if index_path.is_file():
            text = index_path.read_text(encoding="utf-8")
            code = re.sub(r"(?m)^\s*//.*$", "", text)
            start = code.rfind("window.CONVEYOR_OUTPUTS")
            body = code[code.index("=", start) + 1 :]
            end = body.rfind(";")
            if end >= 0:
                body = body[:end]
            outputs = [
                entry
                for entry in json.loads(body.strip()).get("outputs", [])
                if entry.get("project_id") == T2_PROJECT_ID
            ]
            self.assertGreater(len(outputs), 0)
            docs_root = ROOT / "docs" / "design"

            def page(path):
                target = docs_root / path
                return html_text(target.read_text(encoding="utf-8")) if target.is_file() else ""

            self.assertEqual(output_problems(outputs, page_text=page), [])

    def test_t2_3_status_matches_measured_truth(self):
        """@verify=T2.3 the live status is corrected to the measured state."""
        # Positive: closed is correct only when both P1 and P2 pass.
        self.assertEqual(status_action("closed", True, True), "none")
        # Negative: a closed row with either part failing requires a reopen.
        self.assertEqual(status_action("closed", False, True), "reopen")
        self.assertEqual(status_action("closed", True, False), "reopen")
        self.assertEqual(status_action("closed", False, False), "reopen")
        # An open row with gaps recorded is held open; with both green it may close.
        self.assertEqual(status_action("active", False, True), "hold_open")
        self.assertEqual(status_action("active", True, True), "eligible_to_close")

        evidence = json.loads(
            (ROOT / "docs" / "evidence" / "rework" / "T2.json").read_text(encoding="utf-8")
        )
        # After the 2026-12-26 programme record reset T2 is reopened (active, its manifest pin
        # still reads closed) and tranche 2 is planned, so the receipt re-run at the post-reset
        # snapshot is honestly red: T2-project names the reopened status drift and the
        # artefact-standard/rework checks name project_in_unauthorised_tranche:T2.
        self.assertEqual(evidence.get("verdict"), "red")
        failures = " ".join(evidence.get("failures") or [])
        self.assertIn("project_in_unauthorised_tranche:T2", failures)
        self.assertEqual(
            evidence.get("snapshot", {}).get("git_sha"),
            "0233ef455da561b144e34d4ec137709d4d5d0cf8",
        )
        readback = json.loads(
            (ROOT / "docs" / "evidence" / "rework" / "T2-status-readback.json").read_text(
                encoding="utf-8"
            )
        )
        self.assertEqual(readback["project"]["status"], "closed")
        self.assertEqual(readback["measured"]["p1_verifier"], "green")
        self.assertEqual(readback["measured"]["p2_outputs"], "green")
        self.assertEqual(
            status_action(
                readback["project"]["status"],
                readback["measured"]["p1_verifier"] == "green",
                readback["measured"]["p2_outputs"] == "green",
            ),
            "none",
        )


class T2EOFAcceptance(unittest.TestCase):
    """@verify=T2EOF.1 and @verify=T2EOF.2 — the T2 receipt ends with one newline."""

    def test_t2eof_1_t2_json_parses_and_ends_with_one_newline(self):
        """@verify=T2EOF.1 the file parses as valid JSON and ends with exactly one newline."""
        path = ROOT / "docs" / "evidence" / "rework" / "T2.json"
        raw = path.read_bytes()
        # The fix removed the trailing blank line; the file must end with exactly one newline.
        self.assertTrue(
            raw.endswith(b"}\n"),
            "T2.json must end with }\\n (one newline, not two)",
        )
        self.assertFalse(
            raw.endswith(b"}\n\n"),
            "T2.json must not end with a blank line at EOF (the fix was not applied)",
        )
        # The parsed JSON content is unchanged: the same keys are present.
        obj = json.loads(raw)
        self.assertIn("verdict", obj, "T2.json must carry a verdict field")
        self.assertIn("failures", obj, "T2.json must carry a failures field")
        self.assertIn("gate", obj, "T2.json must carry a gate field")

    def test_t2eof_2_no_blank_line_at_eof_so_gate_diff_check_is_clean(self):
        """@verify=T2EOF.2 git diff --check reports nothing for T2.json at the branch head."""
        # gate-affected.sh runs git diff --check; a trailing blank line would cause it to
        # report "new blank line at EOF" and exit non-zero. Verify the file has no trailing
        # blank line so the gate passes.
        path = ROOT / "docs" / "evidence" / "rework" / "T2.json"
        raw = path.read_bytes()
        self.assertFalse(
            raw.endswith(b"\n\n"),
            "T2.json ends with a blank line at EOF; git diff --check would report "
            "'new blank line at EOF' and gate-affected.sh would exit non-zero",
        )


if __name__ == "__main__":
    unittest.main()
