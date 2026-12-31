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

import copy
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
        # Exact: a new failure, or one that clears, must be read and re-pinned, never absorbed.
        # At the 2026-12-30 record (snapshot 8d5494d8dd) the contract, review, WSJF, product,
        # artefact-standard and rework checks pass; the missing demo credit and the new
        # baseline outputs with no @verify scenario keep scope-coverage red.
        self.assertEqual(
            sorted(failing),
            [
                "BLOG-PROGRAMME-demo-credits",
                "BLOG-PROGRAMME-scope-coverage",
                "gate",
            ],
        )
        self.assertEqual(receipt.get("verdict"), "red")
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


PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
PROOF = "scripts/ci/tests/blog_content_projects_acceptance_proof.sh"
# The tranche-0 work packages of the two projects: each names its declared output and its
# anchor issue. The 13 CONTENT rows are behavioural; for BLOG-PROGRAMME only svc-32.1-4 are
# behavioural plan scenarios (BLOG-PROGRAMME.1-3 are administrative audit rows).
PROJECT_ACCEPTANCE = {
    "BLOG-PROGRAMME": {
        "project_id": PROJECT_ID,
        "scenarios": (
            "BLOG-PROGRAMME.1",
            "BLOG-PROGRAMME.2",
            "BLOG-PROGRAMME.3",
            "svc-32.1",
            "svc-32.2",
            "svc-32.3",
            "svc-32.4",
        ),
        # BLOG-PROGRAMME.1-3 are administrative audit rows (test_audit_blog_programme.py); the
        # plan counts only the manifest's behavioural product scenarios.
        "plan_scenarios": ("svc-32.1", "svc-32.2", "svc-32.3", "svc-32.4"),
        "work_packages": {
            "14dd8deb-0164-57fe-9386-81ba4cd792a3": {
                "output": "BLOG-PROGRAMME:architecture-design",
                "anchor": 3879,
            },
            "e2bf70f1-0b45-55ea-8d0b-d5a8a4d5dd3f": {
                "output": "BLOG-PROGRAMME:project-brief",
                "anchor": 3880,
            },
            "f1c8094c-a9c8-5220-86ba-12cfd4d057eb": {
                "output": "BLOG-PROGRAMME:evidence",
                "anchor": 3881,
            },
            "15a7ec2d-ac73-5925-bc0b-34ef82b96281": {
                "output": "BLOG-PROGRAMME:inception-analysis",
                "anchor": 3882,
            },
        },
    },
    "CONTENT": {
        "project_id": "01a289d0-b16c-77b5-adc0-faad7e8b5ead",
        "scenarios": tuple(f"CONTENT.{index}" for index in range(1, 14)),
        "work_packages": {
            "95abe964-c573-5ab7-82dc-0ce7861ac834": {
                "output": "CONTENT:architecture-design",
                "anchor": 3896,
            },
            "ca41a0f6-a36f-5175-b795-5b0462f8a493": {
                "output": "CONTENT:project-brief",
                "anchor": 3897,
            },
            "0fffd312-8f43-57a7-803b-d28da9d4a8e7": {
                "output": "CONTENT:inception-analysis",
                "anchor": 3898,
            },
        },
    },
}


def load_lineage():
    spec = importlib.util.spec_from_file_location(
        "work_package_lineage", ROOT / "scripts" / "ci" / "work_package_lineage.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    # Register before exec: dataclasses resolves the module via sys.modules while the class
    # body runs (Python <= 3.14 raises AttributeError on a module absent from sys.modules).
    sys.modules["work_package_lineage"] = module
    spec.loader.exec_module(module)
    return module


class PlanAcceptanceTests(unittest.TestCase):
    def test_work_packages_accepted_with_behavioural_evidence(self):
        """The A3 plan records every BLOG-PROGRAMME and CONTENT work package accepted."""
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        for key, expected in PROJECT_ACCEPTANCE.items():
            nodes = {
                str(node.get("id")): node
                for node in plan.get("wbs_nodes") or []
                if isinstance(node, dict)
                and node.get("kind") == "work_package"
                and str(node.get("project_id")) == expected["project_id"]
            }
            self.assertEqual(set(nodes), set(expected["work_packages"]), key)
            manifest = load_toml(ROOT / "acceptance" / "programme" / f"{key}.toml")
            declared = tuple(str(row["id"]) for row in manifest.get("scenario") or [])
            self.assertEqual(declared, expected["scenarios"], key)
            receipt = json.loads(
                (ROOT / "docs" / "evidence" / "rework" / key / "scenario-runs.json").read_text(
                    encoding="utf-8"
                )
            )
            self.assertEqual(receipt.get("schema"), "scenario-runs/v1", key)
            self.assertEqual(receipt.get("project"), key)
            self.assertRegex(str(receipt.get("source_sha") or ""), r"^[0-9a-f]{40}$")
            self.assertRegex(
                str((receipt.get("snapshot") or {}).get("git_sha") or ""), r"^[0-9a-f]{40}$"
            )
            runs = receipt.get("runs") or []
            self.assertEqual(len(runs), len(declared), key)
            passed = set()
            for run in runs:
                self.assertEqual(run.get("status"), "passed", (key, run.get("id")))
                self.assertEqual(run.get("exit"), 0, (key, run.get("id")))
                passed.update(str(item) for item in run.get("scenario_keys") or [])
            self.assertEqual(passed, set(declared), key)
            for wp_id, wp in expected["work_packages"].items():
                node = nodes[wp_id]
                self.assertEqual(node.get("status"), "accepted", wp_id)
                self.assertEqual(node.get("outputs"), [wp["output"]], wp_id)
                self.assertEqual(
                set(node.get("scenarios") or []), set(expected.get("plan_scenarios", declared)), wp_id
            )
                acceptance = node.get("acceptance")
                self.assertIsInstance(acceptance, list, wp_id)
                self.assertEqual(len(acceptance), 1, wp_id)
                sentence = str(acceptance[0])
                self.assertIn(wp["output"], sentence, wp_id)
                self.assertIn(PROOF, sentence, wp_id)
                for sid in declared:
                    self.assertIn(sid, sentence, (wp_id, sid))
                self.assertEqual(
                    node.get("evidence"),
                    {
                        "source": PROOF,
                        "command": f"bash {PROOF}",
                        "scenarios": list(declared),
                        "result": "pass",
                    },
                    wp_id,
                )

    def test_work_package_acceptance_verdict_admits_and_refuses(self):
        """ADR 0043: a passing receipt at the merge SHA is admitted; failures are refused."""
        lineage = load_lineage()
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        open_record = copy.deepcopy(plan)
        for node in open_record.get("wbs_nodes") or []:
            if isinstance(node, dict) and node.get("kind") == "work_package":
                node["status"] = "open"
        merge_sha = "a" * 40
        for key, expected in PROJECT_ACCEPTANCE.items():
            scenarios = expected["scenarios"]
            gherkin = "\n".join(
                f"  @verify={sid}\n  Scenario: s{sid}\n    Given a\n    When b\n    Then c"
                for sid in scenarios
            )
            for wp_id, wp in expected["work_packages"].items():
                anchor = wp["anchor"]
                pr = {
                    "number": anchor,
                    "state": "MERGED",
                    "merged_at": "2026-12-28T00:00:00Z",
                    "merge_commit_sha": merge_sha,
                    "labels": [f"wp:{wp_id}"],
                    "head_ref": f"wp/{key}-{wp_id[:8]}-delivery",
                    "body": (
                        f"Closes #{anchor}\n\n## Acceptance criteria\n\n```gherkin\n"
                        f"Feature: f\n{gherkin}\n```\n"
                    ),
                }
                acceptance = {
                    "work_package_id": wp_id,
                    "status": "accepted",
                    "evidence": {
                        "pr_number": anchor,
                        "merge_sha": merge_sha,
                        "scenarios": {
                            sid: {"result": "pass", "sha": merge_sha} for sid in scenarios
                        },
                    },
                }
                verdict = lineage.acceptance_verdict(open_record, acceptance, [pr], None)
                self.assertTrue(verdict["ready"], (wp_id, verdict["gaps"]))
                failed = copy.deepcopy(acceptance)
                failed["evidence"]["scenarios"][scenarios[1]]["result"] = "fail"
                refused = lineage.acceptance_verdict(open_record, failed, [pr], None)
                self.assertFalse(refused["ready"], wp_id)
                self.assertIn("scenario_receipt_failed", refused["gap_codes"])
                stale = copy.deepcopy(acceptance)
                stale["evidence"]["scenarios"][scenarios[-1]]["sha"] = "b" * 40
                refused = lineage.acceptance_verdict(open_record, stale, [pr], None)
                self.assertFalse(refused["ready"], wp_id)
                self.assertIn("scenario_receipt_sha_mismatch", refused["gap_codes"])
                unmerged = dict(pr, state="OPEN", merged_at=None)
                refused = lineage.acceptance_verdict(open_record, acceptance, [unmerged], None)
                self.assertFalse(refused["ready"], wp_id)
                self.assertIn("acceptance_pr_not_merged", refused["gap_codes"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
