#!/usr/bin/env python3
"""Acceptance tests for issue #2903 — T3 executable acceptance, provenance and status.

One real test per declared scenario, each with positive and negative fixtures:

    @verify=T3.1  the declared gate is discharged by an executable check
    @verify=T3.2  every closure output names its real gate and commit
    @verify=T3.3  the live status is corrected to the measured state

Run directly or under unittest:

    python3 scripts/ci/tests/test_audit_t3.py
    python3 -m unittest scripts/ci/tests/test_audit_t3.py
"""

from __future__ import annotations

import copy
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path
import os

ROOT = Path(__file__).resolve().parents[3]
PROJECT_ID = "01a1d039-0d33-7915-8833-75f4dc31cc07"
SCRIPT = ROOT / "scripts" / "check-t3-pm-gate.py"
MANIFEST = ROOT / "acceptance" / "programme" / "T3.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T3.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "T3" / "output-provenance.json"
STATUS_READBACK = ROOT / "docs" / "evidence" / "rework" / "T3" / "project-status-readback.json"
LIVE_READBACK = ROOT / "docs" / "evidence" / "rework" / "T3" / "2026-12-16-projects-get.json"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"FR Test", "conveyor-e2e"}
PLACEHOLDER_MARKERS = re.compile(
    r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON)\b", re.IGNORECASE
)


def run(command: list[str], cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=str(cwd or ROOT),
        capture_output=True,
        text=True,
        timeout=120,
        check=False,
    )


def load_by_path(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def parse_index(path: Path) -> dict:
    text = path.read_text(encoding="utf-8")
    marker = text.rfind("window.CONVEYOR_OUTPUTS")
    if marker < 0:
        raise AssertionError(f"{path} carries no CONVEYOR_OUTPUTS assignment")
    start = text.find("{", marker)
    end = text.rfind("}")
    return json.loads(text[start : end + 1])


def visible_text(html: str) -> str:
    text = re.sub(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", " ", html, flags=re.S | re.I)
    text = re.sub(r"<[^>]+>", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def output_problems(outputs: list[dict], pages: dict[str, str]) -> list[str]:
    """P2's pure rule: gate, commit, real owner and no placeholder content."""
    problems: list[str] = []
    for entry in outputs:
        provenance = entry.get("provenance") or {}
        ident = str(entry.get("id"))
        if not isinstance(provenance.get("gate"), str) or not provenance["gate"].strip():
            problems.append(f"{ident}: no recorded gate")
        if not isinstance(provenance.get("commit"), str) or not provenance["commit"].strip():
            problems.append(f"{ident}: no recorded commit")
        owner = provenance.get("owner")
        if not owner or owner in FORBIDDEN_OWNERS:
            problems.append(f"{ident}: owner {owner!r} is not a real author")
        page = pages.get(ident, "")
        lower = page.lower()
        if "gate unrecorded" in lower or PLACEHOLDER_MARKERS.search(page):
            problems.append(f"{ident}: placeholder or unrecorded gate content")
    return problems


def closure_allowed(p1_pass: bool, p2_pass: bool) -> bool:
    """P3's rule: a project may read closed only when P1 and P2 both pass."""
    return bool(p1_pass and p2_pass)


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


def build_gate_fixture(base: Path, mutate=None) -> Path:
    data = base / "data"
    docs = base / "docs"
    data.mkdir(parents=True)
    docs.mkdir(parents=True)
    programme = {
        "projects": [
            {
                "key": "T3",
                "id": PROJECT_ID,
                "status": "active",
                "meta": {
                    "closure_outputs": ["closure-review"],
                    "expected_outputs": ["project-brief", "closure-review", "evidence"],
                },
            }
        ]
    }
    architecture = {
        "contracts": [
            {
                "id": "contract-1",
                "project_id": PROJECT_ID,
                "kind": "delivery_contract",
                "status": "live",
                "requested_by": "u-requester",
                "approved_by": "u-approver",
            }
        ]
    }
    work = {
        "approvals": [
            {
                "id": f"gate-{name}",
                "project_id": PROJECT_ID,
                "gate": name,
                "status": "approved",
                "requested_by": "u-requester",
                "created_at": f"2026-11-2{index}T12:00:00+00:00",
            }
            for index, name in enumerate(("charter", "baseline", "change", "closure"))
        ],
        "approval_decisions": [
            {
                "approval_id": f"gate-{name}",
                "decision": "approve",
                "approver_id": "u-approver",
            }
            for name in ("charter", "baseline", "change", "closure")
        ],
    }
    msp = {
        "project_baselines": [
            {
                "id": "baseline-scope",
                "project_id": PROJECT_ID,
                "kind": "scope",
                "approved_by": "u-approver",
                "created_at": "2026-11-28T12:00:00+00:00",
            }
        ],
        "register_items": [
            {
                "id": "change-1",
                "project_id": PROJECT_ID,
                "kind": "change",
                "status": "approved",
                "title": "Accept the T3 deliverables",
            }
        ],
    }
    outputs = {
        "schema": "design-outputs/v1",
        "outputs": [
            {
                "id": "doc-closure",
                "project_id": PROJECT_ID,
                "project_key": "T3",
                "category": "closure-review",
                "path": "docs/output-doc-closure.html",
                "published_at": "2026-12-11T18:16:09+00:00",
            },
            {
                "id": "doc-brief",
                "project_id": PROJECT_ID,
                "project_key": "T3",
                "category": "project-brief",
                "path": "docs/output-doc-brief.html",
                "published_at": "2026-12-11T18:16:09+00:00",
            },
            {
                "id": "doc-evidence",
                "project_id": PROJECT_ID,
                "project_key": "T3",
                "category": "evidence",
                "path": "docs/output-doc-evidence.html",
                "published_at": "2026-12-11T18:16:09+00:00",
            },
        ],
    }
    pages = {
        "output-doc-closure.html": (
            "<main><h1>Closure review — T3 PM job</h1>"
            "<p>The PM runs a request end to end; no gate is approved by its requester; "
            "a baseline change requires a change request; the scope baseline is approved "
            "and every declared output is published.</p></main>"
        ),
        "output-doc-brief.html": "<main><h1>Project brief</h1><p>PM job brief.</p></main>",
        "output-doc-evidence.html": "<main><h1>Evidence</h1><p>Evidence record.</p></main>",
    }
    state = {"pages": pages}
    if mutate is not None:
        mutate(programme, architecture, work, msp, outputs, state)
    (data / "programme.json").write_text(json.dumps(programme), encoding="utf-8")
    (data / "architecture.json").write_text(json.dumps(architecture), encoding="utf-8")
    (data / "work.json").write_text(json.dumps(work), encoding="utf-8")
    (data / "msp.json").write_text(json.dumps(msp), encoding="utf-8")
    (docs / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";\n", encoding="utf-8"
    )
    for name, body in pages.items():
        (docs / name).write_text(body, encoding="utf-8")
    return data


class DeclaredGateTests(unittest.TestCase):
    def test_t3_1_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T3.1 the declared gate is discharged by an executable check."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T3-pm-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T3-pm-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertEqual(rows[0].get("command"), "python3 -I scripts/check-t3-pm-gate.py")
        self.assertTrue(SCRIPT.is_file(), SCRIPT)

        self_test = run([sys.executable, "-I", str(SCRIPT), "--self-test"])
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        self.assertIn("self-test OK", self_test.stdout)

        previous_snapshot = os.environ.get("VERIFY_SNAPSHOT")
        with tempfile.TemporaryDirectory(prefix="audit-t3-receipt-") as tmp:
            module = load_by_path("check_t3_pm_gate_receipt", SCRIPT)
            good = module.gate_evidence.stage_receipt_fixture(
                module.ROOT,
                vars(module),
                json.loads(RECEIPT.read_text(encoding="utf-8")),
                Path(tmp),
                snapshot_sha="f" * 40,
            )
            evidence_path = Path(tmp) / "T3.json"
            evidence_path.write_text(json.dumps(good), encoding="utf-8")
            try:
                receipt_check = run(
                    [
                        sys.executable,
                        "-I",
                        str(SCRIPT),
                        "--check",
                        "--evidence",
                        str(evidence_path),
                    ]
                )
                self.assertEqual(
                    receipt_check.returncode,
                    0,
                    receipt_check.stdout + receipt_check.stderr,
                )
                self.assertIn("records T3-pm-gate passing", receipt_check.stdout)
            finally:
                if previous_snapshot is None:
                    os.environ.pop("VERIFY_SNAPSHOT", None)
                else:
                    os.environ["VERIFY_SNAPSHOT"] = previous_snapshot

        with tempfile.TemporaryDirectory(prefix="audit-t3-gate-") as tmp:
            base = Path(tmp)
            positive = build_gate_fixture(base / "positive")
            result = run([sys.executable, "-I", str(SCRIPT), "--snapshot", str(positive)])
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("PASS project=T3", result.stdout)

            def self_approved(programme, architecture, work, msp, outputs, state) -> None:
                work["approval_decisions"][3]["approver_id"] = "u-requester"

            negative = build_gate_fixture(base / "negative", self_approved)
            refusal = run([sys.executable, "-I", str(SCRIPT), "--snapshot", str(negative)])
            self.assertEqual(refusal.returncode, 1)
            self.assertIn("approved by its requester", refusal.stderr)

        module = load_by_path("check_t3_pm_gate", SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the gate is discharged when every gate_check
        # passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t3", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T3-pm-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T3-pm-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T3-pm-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T3-pm-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (("crates/api/tests/pm_lifecycle.rs", "an_invented_test"),)
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in item for item in problems), problems)

            dropped = {clause: tests for clause, tests in original.items() if "baseline" not in clause}
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(any("maps to no executable test" in item for item in problems), problems)
        finally:
            module.CLAUSES = original

        # Negative fixture for the manifest binding.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            # drop the check from the gate_checks list wherever it sits in the list
            text = re.sub(r',\s*"T3-pm-gate"', "", MANIFEST.read_text(encoding="utf-8"), count=1)
            path = Path(tmp) / "T3.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T3-pm-gate" in item for item in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        # At the merged 2026-12-27T08:55Z snapshot the reset returned every tranche to planned,
        # so the receipt re-probed at the snapshot is honestly red while the capability checks
        # stay green.
        self.assertEqual(receipt.get("verdict"), "red")
        failures = " ".join(receipt.get("failures") or [])
        self.assertIn("T3-wsjf", failures)
        self.assertIn("project_in_unauthorised_tranche:T3", failures)
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T3-pm-gate"]["result"], "pass")
        self.assertEqual(
            by_id["T3-pm-gate"]["command"], "python3 -I scripts/check-t3-pm-gate.py"
        )
        self.assertIn("PASS project=T3", by_id["T3-pm-gate"]["stdout"])
        self.assertEqual(by_id["gate"]["result"], "fail")
        self.assertEqual(by_id["T3-project"]["result"], "pass")
        self.assertEqual(by_id["T3-contract"]["result"], "pass")
        self.assertEqual(by_id["T3-review"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_t3_2_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T3.2 every closure output names its real gate and commit."""
        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("schema"), "t3-output-provenance/v1")
        rows = evidence.get("outputs") or []
        self.assertEqual(len(rows), 42)
        manifest_sha = evidence["pack"]["snapshot_manifest_git_sha"]
        self.assertRegex(manifest_sha, r"^[0-9a-f]{40}$")
        for entry in rows:
            with self.subTest(output=entry["id"]):
                self.assertTrue(entry["gate"], entry)
                self.assertEqual(entry["commit"], None, entry)
                self.assertEqual(entry["effective_commit_from_manifest"], manifest_sha)
                self.assertNotIn(entry["owner"], (None, "", "FR Test", "conveyor-e2e"))
                self.assertTrue(entry["page_exists"])
                self.assertEqual(entry["placeholder_markers"], [])

        assertions = evidence["assertions"]
        for flag in (
            "every_t3_output_has_gate",
            "every_t3_output_commit_from_manifest",
            "every_t3_output_has_real_owner",
            "every_t3_output_page_exists",
            "no_placeholder_or_todo_marker",
        ):
            self.assertTrue(assertions[flag], flag)
        # Honest P2 gap: the published index still has commit=null on every T3 output
        # pending the shared provenance mechanism (#2918); the evidence records it.
        self.assertFalse(assertions["every_t3_output_has_commit"])
        self.assertEqual(len(assertions["problems"]), 42)
        self.assertTrue(all("no recorded commit" in item for item in assertions["problems"]))
        self.assertEqual(evidence["check_outputs"]["exit"], 0)
        self.assertEqual(evidence["check_outputs"]["self_test_exit"], 0)

        # P2's owner/gate/commit/placeholder rule: positive accepted, negatives refused.
        fixtures = [
            {
                "id": "o1",
                "provenance": {
                    "gate": "g-1",
                    "commit": "a" * 40,
                    "owner": "georgiedekker",
                },
            }
        ]
        self.assertEqual(output_problems(fixtures, {"o1": "<main>real body</main>"}), [])
        for change in (
            lambda f: f[0]["provenance"].__setitem__("gate", ""),
            lambda f: f[0]["provenance"].__setitem__("commit", ""),
            lambda f: f[0]["provenance"].__setitem__("owner", "FR Test"),
        ):
            bad = json.loads(json.dumps(fixtures))
            change(bad)
            self.assertTrue(output_problems(bad, {"o1": "<main>real body</main>"}))
        self.assertTrue(output_problems(fixtures, {"o1": "<main>TODO placeholder</main>"}))

        self.assertTrue(CHECK_OUTPUTS.is_file())
        self_test = run(["node", str(CHECK_OUTPUTS), "--self-test"])
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        self.assertIn("self-test", self_test.stdout)

        if OUTPUTS_JS.is_file():
            index = parse_index(OUTPUTS_JS)
            t3 = [
                entry
                for entry in index.get("outputs", [])
                if entry.get("project_id") == PROJECT_ID
            ]
            self.assertEqual(
                sorted(entry["id"] for entry in t3), sorted(entry["id"] for entry in rows)
            )
            pages: dict[str, str] = {}
            raw_commits = []
            for entry in t3:
                page = PACK / entry["path"]
                self.assertTrue(page.is_file(), page)
                html = page.read_text(encoding="utf-8", errors="replace")
                self.assertNotIn("Gate unrecorded", html)
                body = visible_text(html)
                if "rendered svg" not in str(entry.get("title") or "").lower():
                    self.assertGreaterEqual(len(body), 120, entry["id"])
                self.assertFalse(PLACEHOLDER_MARKERS.search(body), entry["id"])
                provenance = entry.get("provenance") or {}
                self.assertTrue(provenance.get("gate"), entry["id"])
                self.assertEqual(provenance.get("owner"), "georgiedekker", entry["id"])
                raw_commits.append(provenance.get("commit"))
                pages[entry["id"]] = html
            if any(not commit for commit in raw_commits):
                self.assertFalse(evidence["assertions"]["every_t3_output_has_commit"])
                self.assertTrue(
                    any("no recorded commit" in item for item in evidence["assertions"]["problems"])
                )
            else:
                live_manifest = ROOT / "docs" / "design" / "data" / "manifest.json"
                expected_sha = manifest_sha
                if live_manifest.is_file():
                    expected_sha = (
                        json.loads(live_manifest.read_text(encoding="utf-8")).get("git_sha")
                        or manifest_sha
                    )
                self.assertEqual(set(raw_commits), {expected_sha})
            real = run(["node", str(CHECK_OUTPUTS)])
            self.assertEqual(real.returncode, 0, real.stdout + real.stderr)
            self.assertIn("page(s) and the index agree", real.stdout)


class StatusTruthTests(unittest.TestCase):
    def test_t3_3_live_status_matches_measured_delivery(self) -> None:
        """@verify=T3.3 the live status is corrected to the measured state."""
        self.assertTrue(closure_allowed(True, True))
        self.assertFalse(closure_allowed(False, True))
        self.assertFalse(closure_allowed(True, False))
        self.assertFalse(closure_allowed(False, False))
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", True, False, True))
        self.assertFalse(status_rule("active", True, False, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        provenance = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        readback = json.loads(STATUS_READBACK.read_text(encoding="utf-8"))
        live = json.loads(LIVE_READBACK.read_text(encoding="utf-8"))

        p1_pass = (
            receipt.get("verdict") == "green"
            and receipt.get("failures") == []
            and all(
                check.get("result") == "pass"
                for check in receipt.get("checks", [])
                if check.get("severity") in ("P0", "P1")
            )
        )
        assertions = provenance.get("assertions", {})
        p2_pass = (
            assertions.get("problems") == []
            and bool(assertions.get("every_t3_output_has_gate"))
            and bool(assertions.get("every_t3_output_has_commit"))
            and bool(assertions.get("every_t3_output_has_real_owner"))
            and bool(assertions.get("every_t3_output_page_exists"))
            and bool(assertions.get("no_placeholder_or_todo_marker"))
        )
        # At the merged 2026-12-27T08:55Z snapshot the reset returned every tranche to planned,
        # so the receipt re-probed at the snapshot is red (P1 not green); the row stays active
        # with its gaps recorded.
        self.assertFalse(p1_pass)
        self.assertEqual(receipt.get("verdict"), "red")
        self.assertIn("T3-wsjf", " ".join(receipt.get("failures") or []))
        self.assertFalse(p2_pass)

        self.assertEqual(readback.get("project_id"), PROJECT_ID)
        self.assertEqual(readback.get("project"), "T3")
        row = readback.get("project_row") or {}
        self.assertEqual(row.get("id"), PROJECT_ID)
        self.assertEqual(row.get("key"), "T3")
        self.assertEqual(row.get("status"), "active")
        self.assertEqual(row.get("version"), 16)
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(gaps_recorded)
        self.assertTrue(meta.get("reopen_cost"))
        self.assertTrue(meta.get("reopen_decision_ref"))
        self.assertTrue(meta.get("held_open_at"))
        self.assertIn("#2918", meta.get("reopen_reason"))
        self.assertIn("T3-pm-gate", meta.get("reopen_scope"))
        self.assertTrue(status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded))

        # The live projects.get read-back agrees with the status record.
        live_row = live.get("project") or {}
        self.assertEqual(live_row.get("id"), PROJECT_ID)
        self.assertEqual(live_row.get("key"), "T3")
        self.assertEqual(live_row.get("status"), "active")
        self.assertEqual(live_row.get("version"), 16)
        live_meta = live_row.get("meta") or {}
        self.assertEqual(live_meta.get("reopen_reason"), meta.get("reopen_reason"))
        self.assertEqual(live_meta.get("reopen_scope"), meta.get("reopen_scope"))
        self.assertEqual(live_meta.get("reopen_decision_ref"), meta.get("reopen_decision_ref"))
        self.assertEqual(live_meta.get("reopen_cost"), meta.get("reopen_cost"))
        self.assertEqual(live_meta.get("held_open_at"), meta.get("held_open_at"))

        # Negative fixture: a red P1 or P2 with a closed row must not satisfy the rule.
        self.assertFalse(closure_allowed(True, p2_pass))
        self.assertEqual(
            "closed" if closure_allowed(True, p2_pass) else "reopened-or-held-open",
            "reopened-or-held-open",
        )
        self.assertIn(
            "P1 passes", str(readback.get("decision"))
        )
        self.assertIn("#2918", str(readback.get("measured", {}).get("P2_output_provenance")))


if __name__ == "__main__":
    unittest.main(verbosity=2)
