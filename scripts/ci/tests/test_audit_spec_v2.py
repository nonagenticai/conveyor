#!/usr/bin/env python3
"""#2887 — SPEC-V2 acceptance, output provenance and live status truth.

@verify=SPEC-V2.1 — the declared gate is discharged by an executable capability check
@verify=SPEC-V2.2 — every closure output names its real gate and commit
@verify=SPEC-V2.3 — the live status is corrected to the measured state

Each test drives the repository state the scenario names and proves the instrument on both
a positive and a negative fixture.

    python3 scripts/ci/tests/test_audit_spec_v2.py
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
SPEC_V2_ID = "01a1d039-0d39-7f3b-bd04-211f7dfe1e50"
MANIFEST = ROOT / "acceptance" / "programme" / "SPEC-V2.toml"
GATE_SCRIPT = ROOT / "scripts" / "check-spec-v2-acceptance-gate.py"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "SPEC-V2.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "SPEC-V2" / "2026-12-16-projects-get.json"
OUTPUTS_EVIDENCE = (
    ROOT
    / "docs"
    / "evidence"
    / "rework"
    / "SPEC-V2"
    / "2026-12-16-output-provenance.json"
)
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
# The three SPEC-V2 work packages the project board carries (ADR 0043): each names its
# requirement, its declared output and the scenarios this module tags. The delivery of the
# project is the delivery of these three work packages.
SPEC_V2_WORK_PACKAGES = {
    "7e08059b-2dfa-5760-99b1-3458416b4b49": {
        "output": "SPEC-V2:architecture-design",
        "output_kind": "architecture-design",
        "requirement": "CON-06",
        "anchor": 4041,
    },
    "dd2ac9fc-2db7-5d9d-b6b1-504f2f626f69": {
        "output": "SPEC-V2:spec",
        "output_kind": "spec",
        "requirement": "CON-06",
        "anchor": 4042,
    },
    "2c0fe87a-00fb-5478-8690-3afaa9b45fad": {
        "output": "SPEC-V2:project-brief",
        "output_kind": "project-brief",
        "requirement": "RQ-13",
        "anchor": 4043,
    },
}
SPEC_V2_SCENARIOS = ("SPEC-V2.1", "SPEC-V2.2", "SPEC-V2.3")
# Every scenario id acceptance/programme/SPEC-V2.toml declares, those of other harnesses included.
# Pinned, so that an id cannot disappear from the manifest and the plan together.
SPEC_V2_DECLARED_SCENARIOS = (
    "SPEC-V2.1",
    "SPEC-V2.2",
    "SPEC-V2.3",
    "SPEC-V2.4",
    "SPEC-V2.5",
    "SPEC-V2.6",
    "SPEC-V2.7",
    "SPEC-V2.8",
    "SPEC-V2.9",
    "SPEC-V2.10",
    "SPEC-V2.11",
    "SPEC-V2.12",
    "SPEC-V2.13",
    "SPEC-V2.14",
    "SPEC-V2.15",
)


def spec_v2_work_packages() -> dict:
    """The SPEC-V2 work_package nodes of the A3 plan, keyed by id."""
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    return {
        str(node.get("id")): node
        for node in plan.get("wbs_nodes") or []
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("project_id")) == SPEC_V2_ID
    }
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


def spec_v2_entry_problems(
    row: dict, pack_root: Path, require_commit: bool = True
) -> list[str]:
    """Every problem on one SPEC-V2 published output: provenance, owner and page body."""
    identifier = str(row.get("id") or "?")
    provenance = row.get("provenance")
    if not isinstance(provenance, dict):
        return [f"{identifier}: no provenance"]
    problems: list[str] = []
    gate = provenance.get("gate")
    if not isinstance(gate, str) or not gate.strip():
        problems.append(f"{identifier}: no recorded gate")
    if require_commit:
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
        return problems
    html = page.read_text(encoding="utf-8")
    if "Gate unrecorded" in html:
        problems.append(f"{identifier}: page renders Gate unrecorded")
    if "rendered svg" not in str(row.get("title") or "").lower():
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        if len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems


def spec_v2_output_problems(
    outputs: list[dict], pack_root: Path, require_commit: bool = True
) -> tuple[list[str], list[dict]]:
    """Every problem on SPEC-V2's published outputs: provenance, owner and page body."""
    rows = [row for row in outputs if row.get("project_id") == SPEC_V2_ID]
    if not rows:
        return ["no SPEC-V2 outputs in the index"], rows
    problems: list[str] = []
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no SPEC-V2 closure-review output")
    for row in rows:
        problems.extend(spec_v2_entry_problems(row, pack_root, require_commit))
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
    problems, _rows = spec_v2_output_problems(index.get("outputs") or [], PACK)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=SPEC-V2.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("SPEC-V2-acceptance-gate", project["gate_checks"])
        rows = [
            row
            for row in manifest["check"]
            if row.get("id") == "SPEC-V2-acceptance-gate"
        ]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-spec-v2-acceptance-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(GATE_SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("2 clauses and 12 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_spec_v2_acceptance_gate", GATE_SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(module.record_problems(), [])

        # Negative fixtures for the snapshot record: a missing declared closure output and a
        # closure gate approved by its requester are refused.
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp) / "data"
            docs = Path(tmp) / "docs"
            base.mkdir(parents=True)
            docs.mkdir(parents=True)
            for name in ("programme.json", "architecture.json", "work.json"):
                (base / name).write_text(
                    (ROOT / "docs" / "design" / "data" / name).read_text(encoding="utf-8"),
                    encoding="utf-8",
                )
            (docs / "outputs.js").write_text(
                (PACK / "docs" / "outputs.js").read_text(encoding="utf-8"), encoding="utf-8"
            )
            index = parse_outputs_index((docs / "outputs.js").read_text(encoding="utf-8"))
            for row in index["outputs"]:
                if row.get("project_id") == SPEC_V2_ID and row.get("path"):
                    source = PACK / row["path"]
                    if source.is_file():
                        (docs / Path(row["path"]).name).write_bytes(source.read_bytes())

            outputs = parse_outputs_index((docs / "outputs.js").read_text(encoding="utf-8"))
            outputs["outputs"] = [
                row
                for row in outputs["outputs"]
                if not (
                    row.get("project_id") == SPEC_V2_ID
                    and row.get("category") == "evidence"
                )
            ]
            (docs / "outputs.js").write_text(
                "window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";\n", encoding="utf-8"
            )
            self.assertTrue(
                any("evidence" in p and "not published" in p for p in module.record_problems(base)),
                module.record_problems(base),
            )
            (docs / "outputs.js").write_text(
                (PACK / "docs" / "outputs.js").read_text(encoding="utf-8"), encoding="utf-8"
            )

            work = json.loads((base / "work.json").read_text(encoding="utf-8"))
            for row in work.get("approval_decisions", []):
                row["approver_id"] = "requester"
            for row in work.get("approvals", []):
                if str(row.get("project_id")) == SPEC_V2_ID and str(row.get("gate")) == "closure":
                    row["requested_by"] = "requester"
            (base / "work.json").write_text(json.dumps(work), encoding="utf-8")
            self.assertTrue(
                any(
                    "distinct approver" in p or "other than its requester" in p
                    for p in module.record_problems(base)
                ),
                module.record_problems(base),
            )

        # The manifest binds the check and verify-project reds the gate if it is removed.
        verify_project = load_by_path(
            "verify_project_spec_v2", ROOT / "scripts" / "verify-project.py"
        )
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [
            {"id": identifier, "result": "pass"} for identifier in project["gate_checks"]
        ]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [
            item for item in checks if item["id"] != "SPEC-V2-acceptance-gate"
        ]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("SPEC-V2-acceptance-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "SPEC-V2-acceptance-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("SPEC-V2-acceptance-gate", problem)

        # Negative fixtures: an invented test, an unmapped clause and a dropped binding.
        original = module.CLAUSES
        try:
            invented = dict(original)
            key = next(iter(invented))
            invented[key] = (
                ("crates/actions/tests/closure_gate.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in p for p in problems), problems)
            dropped = dict(original)
            dropped.pop(next(iter(dropped)))
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(any("maps to no test" in p for p in problems), problems)
        finally:
            module.CLAUSES = original

        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(
                ', "SPEC-V2-acceptance-gate",', ","
            )
            path = Path(tmp) / "SPEC-V2.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(
                    any("SPEC-V2-acceptance-gate" in p for p in problems), problems
                )
            finally:
                module.MANIFEST = original_manifest

        self.assertTrue(RECEIPT.is_file(), "the refreshed SPEC-V2 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["SPEC-V2-acceptance-gate"].get("result"), "pass")

        # The three SPEC-V2 work packages are declared by the A3 plan with their requirement, their
        # declared output and the behavioural scenarios acceptance/programme/SPEC-V2.toml declares.
        # The manifest is the source of the ids: a plan row or a work package that drops,
        # invents or reorders a scenario is refused (project board identity, ADR 0043).
        nodes = spec_v2_work_packages()
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        project = next(p for p in plan["projects"] if p["key"] == "SPEC-V2")
        declared = [
            str(row["id"])
            for row in tomllib.loads(MANIFEST.read_text(encoding="utf-8")).get("scenario") or []
        ]
        self.assertEqual(tuple(declared), SPEC_V2_DECLARED_SCENARIOS)
        self.assertEqual(project.get("scenario_status"), "behavioural")
        self.assertEqual(project.get("scenario_ids"), declared)
        self.assertEqual(set(nodes), set(SPEC_V2_WORK_PACKAGES))
        for wp_id, expected in SPEC_V2_WORK_PACKAGES.items():
            node = nodes[wp_id]
            self.assertEqual(node.get("outputs"), [expected["output"]], wp_id)
            self.assertEqual(node.get("requirements"), [expected["requirement"]], wp_id)
            self.assertEqual(node.get("scenarios"), declared, wp_id)


class PlanAcceptanceTests(unittest.TestCase):
    def test_plan_claims_no_acceptance_the_snapshot_does_not_support(self) -> None:
        """An accepted SPEC-V2 plan node needs an accepted row in the design-pack snapshot."""
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        rule = load_by_path("plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py")
        self.assertEqual(rule.acceptance_problems(plan, ROOT, {"SPEC-V2"}), [])


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=SPEC-V2.2 — every SPEC-V2 output carries its real gate, commit and owner."""
        self.assertTrue(OUTPUTS_JS.is_file(), "materialize the design pack first")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        measured_problems, rows = spec_v2_output_problems(outputs, PACK, require_commit=False)
        self.assertGreater(len(rows), 0)
        self.assertEqual(measured_problems, [])

        # The committed audit records the measured counts honestly. Where provenance.commit
        # is still null it must name the shared mechanism (#2918) that fills it.
        self.assertTrue(OUTPUTS_EVIDENCE.is_file(), "the output provenance audit is missing")
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        counts = evidence.get("counts") or {}
        self.assertEqual(evidence.get("project_key"), "SPEC-V2")
        self.assertEqual(evidence.get("project_id"), SPEC_V2_ID)
        self.assertEqual(counts.get("total"), len(rows))
        self.assertEqual(counts.get("with_gate"), len(rows))
        self.assertEqual(counts.get("with_owner"), len(rows))
        self.assertEqual(counts.get("placeholders"), 0)
        self.assertEqual(counts.get("thin_pages"), 0)
        self.assertEqual(counts.get("missing_page"), 0)
        self.assertEqual(counts.get("test_identity_owners"), 0)
        self.assertEqual(counts.get("page_gate_unrecorded"), 0)
        raw_with_commit = sum(
            1
            for row in rows
            if isinstance((row.get("provenance") or {}).get("commit"), str)
            and (row.get("provenance") or {}).get("commit").strip()
        )
        self.assertEqual(counts.get("with_commit"), raw_with_commit)
        if raw_with_commit != len(rows):
            self.assertIn("#2918", str(evidence.get("remaining_gap") or ""))
            requiring_commit, _ = spec_v2_output_problems(outputs, PACK, require_commit=True)
            self.assertTrue(
                any("no recorded commit" in p for p in requiring_commit), requiring_commit
            )

        # The built index and its pages agree.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        # Positive and negative fixtures for the SPEC-V2 rules.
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
                    "project_id": SPEC_V2_ID,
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

            self.assertEqual(spec_v2_output_problems([entry()], root)[0], [])
            self.assertTrue(spec_v2_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(
                spec_v2_output_problems([entry(provenance={"commit": ""})], root)[0]
            )
            self.assertTrue(
                spec_v2_output_problems([entry(provenance={"owner": "FR Test"})], root)[0]
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(spec_v2_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(spec_v2_output_problems([entry()], root)[0])

        # Every SPEC-V2 work package's declared output is published in the materialised pack
        # with a substantive page and passes this file's own output-provenance rule: the
        # deliverable exists and carries its real gate, commit and owner.
        published: dict[str, list[dict]] = {}
        for entry in outputs:
            if entry.get("project_id") != SPEC_V2_ID:
                continue
            kind = (entry.get("provenance") or {}).get("kind")
            published.setdefault(str(kind), []).append(entry)
        for wp_id, expected in SPEC_V2_WORK_PACKAGES.items():
            entries = published.get(expected["output_kind"]) or []
            self.assertTrue(entries, f"{wp_id}: no published {expected['output']}")
            good = []
            for entry in entries:
                if spec_v2_entry_problems(entry, PACK) == []:
                    good.append(entry["id"])
            self.assertTrue(
                good,
                f"{wp_id}: no published {expected['output']} passes the output-provenance rule",
            )


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=SPEC-V2.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        p1_pass = receipt.get("verdict") == "green"
        p2_pass = pack_p2_pass()
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), SPEC_V2_ID)
        self.assertEqual(row.get("key"), "SPEC-V2")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        if not p1_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            checks_by_id = {c.get("id"): c for c in receipt.get("checks", [])}
            self.assertEqual(checks_by_id.get("SPEC-V2-review", {}).get("result"), "pass")
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("SPEC-V2-review", failures)
            # The receipt must name the mandatory artefact package(s) the current snapshot
            # records open for SPEC-V2 — derived, not pinned to an earlier snapshot's package.
            verify_project = load_by_path(
                "verify_project_spec_v2", ROOT / "scripts" / "verify-project.py"
            )
            snapshot = verify_project.Snapshot(ROOT / "docs" / "design" / "data")
            evidenced, detail = verify_project.check_artefact_standard(
                snapshot, "SPEC-V2", {}
            )
            if not evidenced:
                open_keys = re.findall(r"[a-z0-9-]+(?::SPEC-V2)", detail)
                self.assertTrue(
                    open_keys, f"the artefact-standard check named no open package: {detail}"
                )
                self.assertTrue(
                    any(key in failures for key in open_keys),
                    f"receipt failures {failures!r} name none of the open packages "
                    f"{open_keys!r}",
                )
            else:
                self.assertNotIn(
                    "mandatory artefact package",
                    failures,
                    f"the snapshot has no open mandatory artefact package but the receipt "
                    f"failures say otherwise: {failures!r}",
                )
        self.assertEqual(row.get("status"), "active")
        self.assertIn("provenance.commit=null", str(meta.get("reopen_reason") or ""))

        # ADR 0043 acceptance: a work_package_acceptance/v1 record for each SPEC-V2 work
        # package is admitted only with a merged PR that names it, that PR's merge SHA and a
        # passing receipt for every SPEC-V2 scenario at that SHA; a failed or stale receipt is
        # refused.
        lineage = load_by_path(
            "work_package_lineage", ROOT / "scripts" / "ci" / "work_package_lineage.py"
        )
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        open_record = copy.deepcopy(plan)
        for node in open_record.get("wbs_nodes") or []:
            if isinstance(node, dict) and node.get("kind") == "work_package":
                node["status"] = "open"
        merge_sha = "a" * 40
        scenarios = "\n".join(
            f"  @verify={sid}\n  Scenario: s{sid}\n    Given a\n    When b\n    Then c"
            for sid in SPEC_V2_SCENARIOS
        )
        for wp_id, expected in SPEC_V2_WORK_PACKAGES.items():
            anchor = expected["anchor"]
            pr_body = (
                f"Closes #{anchor}\n\n## Acceptance criteria\n\n```gherkin\nFeature: f\n"
                + scenarios
                + "\n```\n"
            )
            pr = {
                "number": anchor,
                "state": "MERGED",
                "merged_at": "2026-12-28T00:00:00Z",
                "merge_commit_sha": merge_sha,
                "labels": [f"wp:{wp_id}"],
                "head_ref": f"wp/SPEC-V2-{wp_id[:8]}-spec-v2-delivery",
                "body": pr_body,
            }
            acceptance = {
                "work_package_id": wp_id,
                "status": "accepted",
                "evidence": {
                    "pr_number": anchor,
                    "merge_sha": merge_sha,
                    "scenarios": {
                        sid: {"result": "pass", "sha": merge_sha} for sid in SPEC_V2_SCENARIOS
                    },
                },
            }
            verdict = lineage.acceptance_verdict(open_record, acceptance, [pr], None)
            self.assertTrue(verdict["ready"], (wp_id, verdict["gaps"]))
            failed = copy.deepcopy(acceptance)
            failed["evidence"]["scenarios"]["SPEC-V2.2"]["result"] = "fail"
            self.assertFalse(
                lineage.acceptance_verdict(open_record, failed, [pr], None)["ready"], wp_id
            )
            stale = copy.deepcopy(acceptance)
            stale["evidence"]["scenarios"]["SPEC-V2.3"]["sha"] = "b" * 40
            self.assertFalse(
                lineage.acceptance_verdict(open_record, stale, [pr], None)["ready"], wp_id
            )
            unmerged = dict(pr, state="OPEN", merged_at=None)
            self.assertFalse(
                lineage.acceptance_verdict(open_record, acceptance, [unmerged], None)["ready"],
                wp_id,
            )


if __name__ == "__main__":
    unittest.main(verbosity=2)
