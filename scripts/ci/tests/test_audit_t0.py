#!/usr/bin/env python3
"""#2888 — T0 acceptance, output provenance and live status truth.

@verify=T0.1 — the declared gate is discharged by an executable capability check
@verify=T0.2 — every closure output names its real gate and commit
@verify=T0.3 — the live status is corrected to the measured state

Each test drives the repository state the scenario names and proves the instrument on both
a positive and a negative fixture.

    python3 scripts/ci/tests/test_audit_t0.py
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

ROOT = Path(__file__).resolve().parents[3]
T0_ID = "01a1d039-0d32-7734-98da-fb7f1e2386c7"
MANIFEST = ROOT / "acceptance" / "programme" / "T0.toml"
GATE_SCRIPT = ROOT / "scripts" / "check-t0-ad-gate.py"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T0.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "T0" / "2026-12-16-projects-get.json"
OUTPUTS_EVIDENCE = (
    ROOT / "docs" / "evidence" / "rework" / "T0" / "2026-12-16-output-provenance.json"
)
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"fr test", "conveyor-e2e"}
PLACEHOLDER = re.compile(
    r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON)\b", re.IGNORECASE
)


def load_by_path(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    # Register before exec: dataclasses resolves the module via sys.modules while the class
    # body runs (Python <= 3.14 raises AttributeError on a module absent from sys.modules).
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def parse_outputs_index(text: str) -> dict | None:
    start = text.rfind("window.CONVEYOR_OUTPUTS")
    if start < 0:
        return None
    body = text[text.index("=", start) + 1 :]
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    return json.loads(body.strip())


def visible_text(html: str) -> str:
    text = re.sub(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", " ", html, flags=re.S | re.I)
    text = re.sub(r"<[^>]+>", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def t0_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on T0's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == T0_ID]
    if not rows:
        return ["no T0 outputs in the index"], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no T0 closure-review output")
    for row in rows:
        identifier = str(row.get("id") or "?")
        provenance = row.get("provenance")
        if not isinstance(provenance, dict):
            problems.append(f"{identifier}: no provenance")
            continue
        gate = provenance.get("gate")
        if not isinstance(gate, str) or not gate.strip():
            problems.append(f"{identifier}: no recorded gate")
        commit = provenance.get("commit")
        if not isinstance(commit, str) or not commit.strip():
            problems.append(f"{identifier}: no recorded commit")
        owner = provenance.get("owner")
        if not isinstance(owner, str) or not owner.strip():
            problems.append(f"{identifier}: no owner")
        elif owner.strip().lower() in FORBIDDEN_OWNERS:
            problems.append(f"{identifier}: owner {owner!r} is a test account")
        rel = row.get("path")
        page = pack_root / rel if isinstance(rel, str) and rel else None
        if page is None or not page.is_file():
            problems.append(f"{identifier}: missing page {rel}")
            continue
        html = page.read_text(encoding="utf-8")
        if "Gate unrecorded" in html:
            problems.append(f"{identifier}: page renders Gate unrecorded")
        if 'data-provenance-commit="unrecorded"' in html:
            problems.append(f"{identifier}: page commit unrecorded")
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        if "rendered svg" not in str(row.get("title") or "").lower() and len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems, rows


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


def pack_p2_pass() -> bool:
    if not OUTPUTS_JS.is_file():
        return False
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return False
    problems, _rows = t0_output_problems(index.get("outputs") or [], PACK)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T0.1 — the manifest binds a clause-bound check that exits 0."""
        if not (ROOT / "docs" / "design" / "data" / "programme.json").is_file():
            self.skipTest("the T0 snapshot record is not materialised in this checkout")
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T0-ad-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T0-ad-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t0-ad-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(GATE_SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("3 clauses and 14 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_t0_ad_gate", GATE_SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(module.record_problems(), [])

        # Negative fixtures for the record rule: an approved A–D phase dropped, an
        # unapproved artefact set, and a closure gate without a distinct approver are refused.
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            for name in ("programme.json", "architecture.json", "work.json"):
                (base / name).write_text(
                    (ROOT / "docs" / "design" / "data" / name).read_text(encoding="utf-8"),
                    encoding="utf-8",
                )
            arch = json.loads((base / "architecture.json").read_text(encoding="utf-8"))
            for row in arch.get("artifacts", []):
                if str(row.get("project_id")) == T0_ID and str(row.get("phase_code") or "").lower() == "d":
                    row["status"] = "draft"
            (base / "architecture.json").write_text(json.dumps(arch), encoding="utf-8")
            self.assertTrue(
                any("Phase D" in p for p in module.record_problems(base)),
                module.record_problems(base),
            )
            (base / "architecture.json").write_text(
                (ROOT / "docs" / "design" / "data" / "architecture.json").read_text(
                    encoding="utf-8"
                ),
                encoding="utf-8",
            )
            work = json.loads((base / "work.json").read_text(encoding="utf-8"))
            for row in work.get("approval_decisions", []):
                row["approver_id"] = "requester"
            for row in work.get("approvals", []):
                if str(row.get("project_id")) == T0_ID and str(row.get("gate")) == "closure":
                    row["requested_by"] = "requester"
            (base / "work.json").write_text(json.dumps(work), encoding="utf-8")
            self.assertTrue(
                any("distinct approver" in p or "other than its requester" in p
                    for p in module.record_problems(base)),
                module.record_problems(base),
            )

        # The manifest binds the check and verify-project reds the gate if it is removed.
        verify_project = load_by_path(
            "verify_project_t0", ROOT / "scripts" / "verify-project.py"
        )
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [
            {"id": identifier, "result": "pass"} for identifier in project["gate_checks"]
        ]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T0-ad-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T0-ad-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T0-ad-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T0-ad-gate", problem)

        # Negative fixtures: an invented test, an unmapped clause and a dropped binding.
        original = module.CLAUSES
        try:
            invented = dict(original)
            key = next(iter(invented))
            invented[key] = (
                ("crates/actions/tests/programme_close.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in p for p in problems), problems)
            dropped = dict(original)
            dropped.pop(next(iter(dropped)))
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("maps to no test" in p for p in problems), problems
            )
        finally:
            module.CLAUSES = original

        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            # drop the check from the gate_checks list wherever it sits in the list
            text = re.sub(
                r',\s*"T0-ad-gate"', "", MANIFEST.read_text(encoding="utf-8"), count=1
            )
            self.assertNotIn('"T0-ad-gate"', text.split("\n")[5])
            path = Path(tmp) / "T0.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(
                    any("T0-ad-gate" in p for p in problems), problems
                )
            finally:
                module.MANIFEST = original_manifest

        self.assertTrue(RECEIPT.is_file(), "the refreshed T0 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T0-ad-gate"].get("result"), "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T0.2 — every T0 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, rows = t0_output_problems(outputs, PACK)
        self.assertGreater(len(rows), 0)
        self.assertEqual(problems, [])

        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        # Positive and negative fixtures for the T0 rules.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = (
                "<html><body><h1>Closure review</h1>" + ("Prose. " * 40) + "</body></html>"
            )
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": T0_ID,
                    "category": "closure-review",
                    "title": "Closure review",
                    "path": "docs/output-x.html",
                    "provenance": {
                        "gate": "g-1",
                        "commit": "abc123",
                        "owner": "georgiedekker",
                    },
                }
                for key, value in changes.items():
                    if key == "provenance":
                        row["provenance"] = {**row["provenance"], **value}
                    else:
                        row[key] = value
                return row

            self.assertEqual(t0_output_problems([entry()], root)[0], [])
            self.assertTrue(t0_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(
                t0_output_problems([entry(provenance={"commit": ""})], root)[0]
            )
            self.assertTrue(
                t0_output_problems([entry(provenance={"owner": "FR Test"})], root)[0]
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t0_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t0_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")

        # The recorded audit of the built pack matches the measured counts.
        self.assertTrue(OUTPUTS_EVIDENCE.is_file(), "the output provenance audit is missing")
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        counts = evidence.get("counts") or {}
        self.assertEqual(evidence.get("project_key"), "T0")
        self.assertEqual(evidence.get("project_id"), T0_ID)
        self.assertEqual(counts.get("total"), len(rows))
        self.assertEqual(counts.get("with_gate"), len(rows))
        self.assertEqual(counts.get("with_owner"), len(rows))
        self.assertEqual(counts.get("placeholders"), 0)
        self.assertEqual(counts.get("thin_pages"), 0)
        self.assertEqual(counts.get("missing_page"), 0)
        self.assertEqual(counts.get("test_identity_owners"), 0)
        if counts.get("with_commit") != len(rows):
            self.assertIn("#2918", str(evidence.get("remaining_gap") or ""))


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T0.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        p1_pass = receipt.get("verdict") == "green" and receipt.get("failures") == []
        # At the fresh snapshot 0233ef455d the receipt is honestly red: the fresh design data
        # leaves T0's WBS nodes without WSJF inputs, keeps the open
        # project_in_unauthorised_tranche:T0 package and the open standard artefact packages;
        # the Phase-G review, the scope coverage and the capability check stay green.
        self.assertEqual(receipt.get("verdict"), "red")
        failures = " ".join(receipt.get("failures") or [])
        self.assertTrue(failures, "the red receipt must record its remaining gaps")
        self.assertFalse(
            any("T0-review" in failure for failure in receipt["failures"]),
            receipt["failures"],
        )
        self.assertIn("project_in_unauthorised_tranche:T0", failures)
        self.assertIn("T0-wsjf", failures)
        self.assertTrue(
            receipt["snapshot"]["path"].startswith("docs/design/data"),
            receipt["snapshot"],
        )
        self.assertTrue(receipt["snapshot"].get("git_sha"))
        if OUTPUTS_JS.is_file():
            p2_pass = pack_p2_pass()
        else:
            ev = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
            c = ev.get("counts") or {}
            total = c.get("total") or 0
            p2_pass = (
                total > 0
                and c.get("with_gate") == total
                and c.get("with_commit") == total
                and c.get("with_owner") == total
                and c.get("placeholders") == 0
                and c.get("thin_pages") == 0
                and c.get("missing_page") == 0
                and c.get("test_identity_owners") == 0
            )
        self.assertTrue(p2_pass, "T0 outputs are not fully proven")
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), T0_ID)
        self.assertEqual(row.get("key"), "T0")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(checks.get("T0-review", {}).get("result"), "pass")
        if not p1_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            self.assertNotIn("T0-review", failures)
            self.assertIn("project_in_unauthorised_tranche:T0", failures)
            self.assertIn("T0-wsjf", failures)


PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
PROOF = "scripts/ci/tests/t0_model_contracts_proof.sh"
# The four tranche-0 T0 work packages: the declared output, the anchor issue and the scenarios.
T0_WORK_PACKAGES = {
    "1d8b9fcb-babc-533b-b370-ffabcb19f89f": {
        "output": "T0:architecture-design",
        "anchor": 4044,
        "scenarios": tuple(f"CTR-{number}" for number in range(1, 11)),
    },
    "9c5ba6b7-0d5b-5820-8f6b-75e54bbb294d": {
        "output": "T0:project-brief",
        "anchor": 4045,
        "scenarios": ("DI-1", "DI-2", "DI-3"),
    },
    "a0d47bc5-79da-55a7-a946-82b2b3162c85": {
        "output": "T0:evidence",
        "anchor": 4046,
        "scenarios": ("DL-1", "DL-2", "DL-3", "DL-4"),
    },
    "5f68c2a1-c4d5-5cd7-ae99-e24b259947c5": {
        "output": "T0:inception-analysis",
        "anchor": 4047,
        "scenarios": ("SF-1", "SF-2", "SF-3", "SF-4"),
    },
}
# The exact scenario ids of T0. Pinned here, not derived, so that an id cannot disappear from the
# manifest, the plan and the receipt together; change it in the same commit as T0.toml.
T0_SCENARIOS = tuple(sid for wp in T0_WORK_PACKAGES.values() for sid in wp["scenarios"])
# The 13 meta/audit ids the manifest drops (re-authoring decision P2.1, conveyor#4299;
# acceptance/programme/T0.toml) and the plan's T0 work-package nodes no longer record. A node's
# scenario list is exactly its package's: no dropped id may reappear and no other id may appear or
# disappear silently.
T0_DROPPED_META = (
    "T0.1",
    "T0.2",
    "T0.3",
    "T0-CLAIM.1",
    "T0-CLAIM.2",
    "T0-GATE.1",
    "T0-GATE.2",
    "T0-GATE.3",
    "T0-LIVE.1",
    "T0-REC.1",
    "T0-REC.2",
    "T0-REC.3",
    "T0-REC.4",
)


# The only entries PEER_MATCHED in scripts/ci/plan_acceptance.py may hold. Remove entries here when
# they leave that list; never add one.
PEER_MATCHED_MAXIMUM = {
    "b9e20b7d-9223-5649-b4a8-8c8900d7ae4c": "ARCH-BIZ",
    "e2e77d57-d61a-5f8a-be49-a5b4089644d4": "ARCH-BIZ",
    "1836d29b-7d81-5ad6-8ba6-e1a16bbdaded": "ARCH-DATA",
    "02dad2e7-fabe-58f9-91e9-58fa3b59842b": "ARCH-DATA",
    "e82596a8-89aa-5e6e-badd-ffc4e30465b7": "ARCH-DATA",
    "195a158a-bec8-5a58-bb4b-8bb57b78bbd6": "ARCH-DATA",
    "004a6bf0-9401-5193-81e5-c2bd4757830c": "ARCH-DATA",
    "d0cac381-d29d-5c8a-b1d8-5ec11fb91223": "ARCH-MODEL",
    "37224e68-b927-58c9-aa46-c726de7e23c8": "ARCH-MODEL",
    "14c49271-ff54-580b-bff4-5e7418191ee1": "ARCH-MODEL",
    "7198601b-2eda-5630-ad9d-634b193e073e": "ARCH-PRELIM",
    "cfdd6ef2-6ddf-57d0-8a4f-beb5d610b7ff": "ARCH-PRELIM",
    "71698e8a-99bd-5a04-bd9b-f84d7def3e99": "ARCH-PRINCIPLES",
    "3c1bb130-52d0-52fc-949e-c2232956ec78": "ARCH-PRINCIPLES",
    "1676f572-7613-55ae-8a13-6ee9cf522c5a": "ARCH-PRINCIPLES",
}


def not_proven_line(passed: dict[str, bool]) -> str:
    """The line a green test prints when scenarios did not pass; empty when all did."""
    unproven = [sid for sid in T0_SCENARIOS if not passed.get(sid)]
    return f"T0 IS NOT PROVEN, these did not pass: {', '.join(unproven)}" if unproven else ""


class PlanAcceptanceTests(unittest.TestCase):
    def test_a_green_audit_names_what_is_not_proven(self):
        everything = dict.fromkeys(T0_SCENARIOS, True)
        self.assertEqual(not_proven_line(everything), "")
        for sid in T0_SCENARIOS:
            line = f"T0 IS NOT PROVEN, these did not pass: {sid}"
            self.assertEqual(not_proven_line({**everything, sid: False}), line)
            self.assertEqual(
                not_proven_line({key: True for key in T0_SCENARIOS if key != sid}), line
            )

    def test_the_peer_list_can_only_shrink(self):
        rule = load_by_path("plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py")
        added = set(rule.PEER_MATCHED.items()) - set(PEER_MATCHED_MAXIMUM.items())
        self.assertEqual(added, set(), "an entry was added to PEER_MATCHED")
        self.assertLessEqual(len(PEER_MATCHED_MAXIMUM), 15)

    def test_a_moved_node_and_a_shared_row_are_refused(self):
        rule = load_by_path("plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py")
        row = {"id": "l1", "project_id": "live-k", "kind": "work_package", "title": "A", "status": "accepted"}
        snapshot = {
            "programme": {"projects": [{"id": "live-k", "key": "K"}]}, "msp": {"wbs_nodes": [row]},
        }
        node = {
            "id": "p1", "project_key": "K", "kind": "work_package", "title": "B",
            "status": "accepted", "evidence": {},
        }
        _, found = rule.match_accepted({"wbs_nodes": [node]}, snapshot, {"K"}, {"p1": "X"})
        self.assertIn("under X, not its own project", found[0])
        self.assertIn("no work_package row of the project with its id or title", found[1])
        by_title = {**node, "title": "A"}
        by_id = {**node, "id": "p2", "evidence": {"deliverable_id": "l1"}}
        _, found = rule.match_accepted({"wbs_nodes": [by_title, by_id]}, snapshot, {"K"}, {})
        self.assertEqual(len(found), 1)
        self.assertIn("live row l1 already supports K work_package p1", found[0])
        _, found = rule.match_accepted({"wbs_nodes": [by_title, dict(by_title)]}, snapshot, {"K"}, {})
        self.assertEqual(len(found), 1, "two nodes with one id share a row")
        deliverable = {**node, "kind": "deliverable"}
        live = {**snapshot, "msp": {"wbs_nodes": [{**row, "kind": "deliverable"}]}}
        _, found = rule.match_accepted({"wbs_nodes": [deliverable]}, live, {"K"}, {"p1": "K"})
        self.assertEqual(len(found), 1, "a listed node became a deliverable")

    def test_accepted_nodes_need_an_accepted_snapshot_row(self):
        """The rule itself, on fixtures: each accepted node is admitted or refused for its reason."""
        rule = load_by_path("plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py")

        def problems(status, rows, listed=(), **node):
            plan_node = {
                "id": "p1", "project_key": "K", "kind": "work_package", "title": "A",
                "status": status, "evidence": {}, **node,
            }
            snapshot = None if rows is None else {
                "programme": {"projects": [{"id": "live-k", "key": "K"}, {"id": "live-x", "key": "X"}]},
                "msp": {"wbs_nodes": [
                    {"id": i, "project_id": p, "kind": (k or ["work_package"])[0], "title": t, "status": s}
                    for i, p, t, s, *k in rows
                ]},
            }
            matched, found = rule.match_accepted(
                {"wbs_nodes": [plan_node]}, snapshot, {"K"}, dict.fromkeys(listed, "K")
            )
            return found + list(matched)

        a_open, b_accepted = ("l1", "live-k", "A", "open"), ("l2", "live-k", "B", "accepted")
        self.assertEqual(problems("open", [a_open]), [])
        self.assertEqual(problems("open", None), [])
        self.assertEqual(problems("accepted", [("l1", "live-k", "A", "accepted"), ("l2", "live-k", "B", "open")]), ["title"])
        self.assertEqual(problems("accepted", [b_accepted], listed=["p1"]), ["peers"])
        self.assertIn("no work_package row of the project with its id or title", problems("accepted", [b_accepted])[0])
        self.assertEqual(len(problems("accepted", [b_accepted])), 1)
        twice = [("l1", "live-k", "A", "accepted"), ("l2", "live-k", "A", "accepted")]
        self.assertIn("2 work_package rows of the project share its title", problems("accepted", twice)[0])
        self.assertEqual(len(problems("accepted", twice)), 1)
        for evidence in ("a string", ["a list"], None):
            found = problems("accepted", [("l1", "live-k", "A", "accepted")], evidence=evidence)
            self.assertEqual(len(found), 1)
            self.assertIn("its evidence is not an object", found[0])
        # The list can only shrink: each stale entry is reported.
        a_accepted = ("l1", "live-k", "A", "accepted")
        for label, found in {
            "matches by title": problems("accepted", [a_accepted], listed=["p1"]),
            "matches by id": problems("accepted", [b_accepted], listed=["l2"], id="l2"),
            "is open again": problems("open", [b_accepted], listed=["p1"]),
            "is not in the plan": problems("open", [b_accepted], listed=["gone"]),
        }.items():
            self.assertIn("remove it from the list", found[0], label)
        self.assertEqual(problems("accepted", [a_open, b_accepted], id="l2"), ["id"])
        named = {"evidence": {"deliverable_id": "l2"}}
        self.assertEqual(problems("accepted", [a_open, b_accepted], **named), ["id"])
        for label, rows in {
            "its row is open": [a_open, b_accepted],
            "one project row is open": [("l1", "live-k", "C", "open"), b_accepted],
            "the project has no row": [("l1", "live-x", "A", "accepted")],
            "there is no snapshot": None,
        }.items():
            found = problems("accepted", rows, listed=["p1"])
            self.assertIn("is accepted in the A3 plan, but", found[-1], label)
        # A live id counts only when it is a row of the node's own project and kind, even when the
        # project's other rows would support the node.
        for label, row in {
            "another project's work package": ("l9", "live-x", "A", "accepted"),
            "its project's phase": ("l9", "live-k", "A", "accepted", "phase"),
            "its project's deliverable": ("l9", "live-k", "A", "accepted", "deliverable"),
        }.items():
            for node in ({"evidence": {"deliverable_id": "l9"}}, {"id": "l9"}):
                found = problems("accepted", [row, b_accepted], **node)
                self.assertEqual(len(found), 1, (label, node))
                self.assertIn("the live id l9 it names is no work_package row of K", found[0], (label, node))
        found = problems("accepted", [b_accepted], evidence={"deliverable_id": "missing"})
        self.assertIn("the live id missing it names is no work_package row", found[0])

        def wording(status, text, evidence={"result": "pass"}):
            node = {"id": "p1", "project_key": "K", "status": status, "acceptance": [text], "evidence": evidence}
            return rule.wording_problems({"wbs_nodes": [node]}, {"K"})

        self.assertEqual(wording("open", "x passes; acceptance is pending on the live record"), [])
        self.assertEqual(wording("open", "x is built", None), [])
        self.assertEqual(wording("accepted", "Accepted."), [])
        self.assertEqual(len(wording("open", "x passes")), 1)
        self.assertEqual(len(wording("cancelled", "x passes; acceptance is pending on the live record")), 1)
        for evidence in ({"result": "pass"}, None):
            for claim in ("x passes; accepted on merge of #1", "ACCEPTED ON MERGE", "Accepted by the owner"):
                self.assertEqual(len(wording("open", f"{claim}; acceptance is pending", evidence)), 1, claim)

    def test_work_packages_carry_their_evidence_and_true_status(self):
        """Every T0 work package names its proof; its status claims no more than the snapshot."""
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        nodes = {
            str(node.get("id")): node
            for node in plan.get("wbs_nodes") or []
            if isinstance(node, dict)
            and node.get("kind") == "work_package"
            and str(node.get("project_id")) == T0_ID
        }
        self.assertEqual(set(nodes), set(T0_WORK_PACKAGES))
        rule = load_by_path("plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py")
        self.assertEqual(rule.acceptance_problems(plan, ROOT, {"T0"}), [])
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        declared = tuple(str(row["id"]) for row in manifest.get("scenario") or [])
        self.assertEqual(declared, T0_SCENARIOS)
        passed = {}
        self.assertFalse(set(declared) & set(T0_DROPPED_META), "a dropped id is declared again")
        for wp_id, wp in T0_WORK_PACKAGES.items():
            node = nodes[wp_id]
            self.assertEqual(node.get("outputs"), [wp["output"]], wp_id)
            scenarios = list(wp["scenarios"])
            self.assertEqual(node.get("scenarios"), scenarios, wp_id)
            acceptance = node.get("acceptance")
            self.assertIsInstance(acceptance, list, wp_id)
            self.assertEqual(len(acceptance), 1, wp_id)
            sentence = str(acceptance[0])
            self.assertIn(wp["output"], sentence, wp_id)
            self.assertIn(PROOF, sentence, wp_id)
            for sid in scenarios:
                self.assertIn(sid, sentence, (wp_id, sid))
            evidence = dict(node.get("evidence") or {})
            result = evidence.pop("result", None)
            self.assertEqual(
                evidence,
                {
                    "source": PROOF,
                    "command": f"bash {PROOF} {' '.join(scenarios)}",
                    "scenarios": scenarios,
                },
                wp_id,
            )
            # The result is what the command returns now, never a copied verdict.
            run = subprocess.run(
                ["bash", PROOF, *scenarios], cwd=ROOT, capture_output=True, text=True
            )
            self.assertIn(run.returncode, (0, 1), (wp_id, run.stderr))
            self.assertEqual(result, "fail" if run.returncode else "pass", (wp_id, run.stdout))
            if node.get("status") == "accepted":
                self.assertEqual(result, "pass", wp_id)
            verdicts = dict(
                (sid, word == "ok")
                for word, sid in re.findall(r"^(ok|FAIL): (\S+) ", run.stdout, re.M)
            )
            self.assertEqual(set(verdicts), set(scenarios), (wp_id, run.stdout))
            self.assertEqual(all(verdicts.values()), result == "pass", (wp_id, run.stdout))
            passed.update(verdicts)
        print(not_proven_line(passed), file=sys.stderr)

    def test_the_receipt_records_every_declared_scenario(self):
        """The receipt is for exactly the declared ids; the scope gate decides if they passed."""
        receipt = json.loads(
            (ROOT / "docs" / "evidence" / "rework" / "T0" / "scenario-runs.json").read_text(
                encoding="utf-8"
            )
        )
        self.assertEqual(receipt.get("schema"), "scenario-runs/v1")
        self.assertEqual(receipt.get("project"), "T0")
        self.assertRegex(str(receipt.get("source_sha") or ""), r"^[0-9a-f]{40}$")
        self.assertRegex(
            str((receipt.get("snapshot") or {}).get("git_sha") or ""), r"^[0-9a-f]{40}$"
        )
        recorded = []
        passed = {}
        for run in receipt.get("runs") or []:
            self.assertEqual(run.get("status") == "passed", run.get("exit") == 0, run.get("id"))
            for sid in run.get("scenario_keys") or []:
                recorded.append(str(sid))
                passed[str(sid)] = run.get("status") == "passed"
        self.assertEqual(sorted(recorded), sorted(T0_SCENARIOS))
        print(not_proven_line(passed), file=sys.stderr)

    def test_work_package_acceptance_verdict_admits_and_refuses(self):
        """ADR 0043: a passing receipt at the merge SHA is admitted; failures are refused."""
        lineage = load_by_path(
            "work_package_lineage", ROOT / "scripts" / "ci" / "work_package_lineage.py"
        )
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        open_record = copy.deepcopy(plan)
        for node in open_record.get("wbs_nodes") or []:
            if isinstance(node, dict) and node.get("kind") == "work_package":
                node["status"] = "open"
        merge_sha = "a" * 40
        gherkin = "\n".join(
            f"  @verify={sid}\n  Scenario: s{sid}\n    Given a\n    When b\n    Then c"
            for sid in T0_SCENARIOS
        )
        for wp_id, wp in T0_WORK_PACKAGES.items():
            anchor = wp["anchor"]
            pr = {
                "number": anchor,
                "state": "MERGED",
                "merged_at": "2026-12-28T00:00:00Z",
                "merge_commit_sha": merge_sha,
                "labels": [f"wp:{wp_id}"],
                "head_ref": f"wp/T0-{wp_id[:8]}-delivery",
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
                        sid: {"result": "pass", "sha": merge_sha} for sid in T0_SCENARIOS
                    },
                },
            }
            verdict = lineage.acceptance_verdict(open_record, acceptance, [pr], None)
            self.assertTrue(verdict["ready"], (wp_id, verdict["gaps"]))
            failed = copy.deepcopy(acceptance)
            failed["evidence"]["scenarios"][T0_SCENARIOS[1]]["result"] = "fail"
            refused = lineage.acceptance_verdict(open_record, failed, [pr], None)
            self.assertFalse(refused["ready"], wp_id)
            self.assertIn("scenario_receipt_failed", refused["gap_codes"])
            stale = copy.deepcopy(acceptance)
            stale["evidence"]["scenarios"][T0_SCENARIOS[-1]]["sha"] = "b" * 40
            refused = lineage.acceptance_verdict(open_record, stale, [pr], None)
            self.assertFalse(refused["ready"], wp_id)
            self.assertIn("scenario_receipt_sha_mismatch", refused["gap_codes"])
            unmerged = dict(pr, state="OPEN", merged_at=None)
            refused = lineage.acceptance_verdict(open_record, acceptance, [unmerged], None)
            self.assertFalse(refused["ready"], wp_id)
            self.assertIn("acceptance_pr_not_merged", refused["gap_codes"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
