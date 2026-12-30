#!/usr/bin/env python3
"""BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING acceptance audit (T0 remaining delivery).

@verify=BLOG-B-023.1 — the BLOG-B-023 snapshot row is registered as a C-10 project

The project is a blog article (B-023, series origins, slug visual-management-visible-without-
asking) registered as a project by the owner decision DEC-PROBES of 2026-12-27: tranche 0,
capability C-10 Marketing, requirement RQ-13, nine declared outputs and two work packages on the
A3 plan. This audit proves the registration, the evidence its two work packages name and that
their status claims no more than the design-pack snapshot, on the repository state, and proves each rule on a negative fixture that must be refused.

    python3 scripts/ci/tests/test_audit_blog_b023.py
    python3 scripts/ci/tests/test_audit_blog_b023.py RegistrationTests.test_b023_is_registered_as_a_c10_tranche_0_project
"""

from __future__ import annotations

import copy
import hashlib
import importlib.util
import json
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
KEY = "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
PROJECT_ID = "01a289fa-bfcd-7993-b813-6b3737433ae9"
SCENARIO = "BLOG-B-023.1"
DELIVERABLE_ID = "dc56155c-0a24-5979-b489-c0b518ce937e"
WORK_PACKAGES = {
    "35fcc6f3-294d-5ecb-934b-c0997c730cab": f"{KEY}:architecture-design",
    "c8eaedea-24f5-550c-8472-0c5c80dd3270": f"{KEY}:inception-analysis",
}
DECLARED_OUTPUTS = [
    f"{KEY}:project-brief",
    f"{KEY}:inception-analysis",
    f"{KEY}:architecture-design",
    f"{KEY}:user-stories",
    f"{KEY}:acceptance-criteria",
    f"{KEY}:definition-of-ready",
    f"{KEY}:definition-of-done",
    f"{KEY}:evidence",
    f"{KEY}:closure-review",
]
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
TRACE = ROOT / "docs" / "plans" / "architecture" / "a2-trace-matrix.json"
DECISIONS = ROOT / "docs" / "plans" / "architecture" / "owner-decisions-2026-12-27.md"
MANIFEST = ROOT / "acceptance" / "programme" / f"{KEY}.toml"
PROOF = "scripts/ci/tests/blog_b023_acceptance_proof.sh"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / KEY / "scenario-runs.json"


def sha256_file(path: Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def load_manifest() -> dict:
    return tomllib.loads(MANIFEST.read_text(encoding="utf-8"))


def registration_problems(plan: dict, trace: dict) -> list[str]:
    """Every problem in the BLOG-B-023 registration (C-10, tranche 0, RQ-13, scenario, WBS)."""
    problems: list[str] = []
    projects = [p for p in plan.get("projects") or [] if isinstance(p, dict) and p.get("key") == KEY]
    if len(projects) != 1:
        return [f"the A3 plan carries {len(projects)} project(s) keyed {KEY}, expected 1"]
    project = projects[0]
    if str(project.get("id")) != PROJECT_ID:
        problems.append(f"project id is {project.get('id')!r}, expected {PROJECT_ID}")
    if str(project.get("capability") or "") != "C-10":
        problems.append(f"capability is {project.get('capability')!r}, expected C-10")
    if str(project.get("capability_name") or "") != "Marketing":
        problems.append(f"capability name is {project.get('capability_name')!r}, expected Marketing")
    if project.get("tranche") != 0 or (project.get("meta") or {}).get("tranche") != 0:
        problems.append(f"tranche is {project.get('tranche')!r}, expected 0")
    if list(project.get("requirements") or []) != ["RQ-13"]:
        problems.append(f"requirements are {project.get('requirements')!r}, expected ['RQ-13']")
    # BLOG-B-023.1 proves only the registration row (an administrative audit row), so the
    # project is declared "no behavioural scenario yet" and carries no behavioural scenarios.
    if list(project.get("scenario_ids") or []) != []:
        problems.append(f"scenario ids are {project.get('scenario_ids')!r}, expected [] (no behavioural scenario yet)")
    if str(project.get("scenario_status") or "") != "no behavioural scenario yet":
        problems.append(f"scenario_status is {project.get('scenario_status')!r}, expected 'no behavioural scenario yet'")
    if str(project.get("status") or "") != "active":
        problems.append(f"project status is {project.get('status')!r}, expected active")
    if list(project.get("declared_outputs") or []) != DECLARED_OUTPUTS:
        problems.append("declared outputs differ from the nine A3 outputs")
    wbs = project.get("wbs") or {}
    if sorted(wbs.get("work_packages") or []) != sorted(WORK_PACKAGES):
        problems.append(f"work packages are {wbs.get('work_packages')!r}, expected {sorted(WORK_PACKAGES)}")
    if list(wbs.get("deliverables") or []) != [DELIVERABLE_ID]:
        problems.append(f"deliverables are {wbs.get('deliverables')!r}, expected [{DELIVERABLE_ID}]")
    if len(wbs.get("phases") or []) != 2:
        problems.append(f"phases are {wbs.get('phases')!r}, expected 2")
    nodes = {
        str(node.get("id")): node
        for node in plan.get("wbs_nodes") or []
        if isinstance(node, dict) and str(node.get("project_id")) == PROJECT_ID
    }
    deliverable = nodes.get(DELIVERABLE_ID)
    if not deliverable or deliverable.get("kind") != "deliverable":
        problems.append(f"the deliverable node {DELIVERABLE_ID} is missing from the plan")
    elif list(deliverable.get("outputs") or []) != DECLARED_OUTPUTS:
        problems.append("the deliverable node does not carry the nine declared outputs")
    for wp_id, output in WORK_PACKAGES.items():
        node = nodes.get(wp_id)
        if not node or node.get("kind") != "work_package":
            problems.append(f"work package {wp_id} is missing from the plan")
            continue
        if list(node.get("outputs") or []) != [output]:
            problems.append(f"work package {wp_id} output is {node.get('outputs')!r}, expected [{output!r}]")
        if list(node.get("requirements") or []) != ["RQ-13"]:
            problems.append(f"work package {wp_id} requirement is {node.get('requirements')!r}")
        if list(node.get("scenarios") or []) != []:
            problems.append(f"work package {wp_id} scenarios are {node.get('scenarios')!r}, expected [] (no behavioural scenario yet)")
    traced = (trace.get("projects") or {}).get(KEY)
    if not isinstance(traced, dict):
        problems.append(f"the A2 trace matrix does not trace project {KEY}")
    else:
        if str(traced.get("capability") or "") != "C-10":
            problems.append(f"the trace matrix capability is {traced.get('capability')!r}, expected C-10")
        if traced.get("tranche") != 0:
            problems.append(f"the trace matrix tranche is {traced.get('tranche')!r}, expected 0")
        if str(traced.get("status") or "") != "active":
            problems.append(f"the trace matrix status is {traced.get('status')!r}, expected active")
        if list(traced.get("outputs") or []) != [item.split(":", 1)[1] for item in DECLARED_OUTPUTS]:
            problems.append("the trace matrix outputs differ from the nine declared outputs")
        if "DEC-PROBES" not in str(traced.get("source") or ""):
            problems.append("the trace matrix source does not name the DEC-PROBES owner decision")
    return problems


def load_plan_acceptance():
    """scripts/ci/plan_acceptance.py: does the design-pack snapshot support the plan's acceptances?"""
    spec = importlib.util.spec_from_file_location(
        "plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def plan_acceptance_problems(plan: dict, manifest: dict, receipt: dict, root: Path) -> list[str]:
    """Every problem in the evidence and status of the two work packages (plan, manifest, receipt)."""
    problems: list[str] = load_plan_acceptance().acceptance_problems(plan, root, {KEY})
    declared = [str(row.get("id") or "") for row in manifest.get("scenario") or []]
    if declared != [SCENARIO]:
        problems.append(f"the manifest declares scenarios {declared!r}, expected [{SCENARIO!r}]")
    for row in manifest.get("scenario") or []:
        if str(row.get("command") or "") != f"bash {PROOF} {SCENARIO}":
            problems.append(f"scenario {row.get('id')} command is {row.get('command')!r}")
    nodes = {
        str(node.get("id")): node
        for node in plan.get("wbs_nodes") or []
        if isinstance(node, dict) and node.get("kind") == "work_package"
        and str(node.get("project_id")) == PROJECT_ID
    }
    if set(nodes) != set(WORK_PACKAGES):
        problems.append(f"the plan carries work packages {sorted(nodes)}, expected {sorted(WORK_PACKAGES)}")
    expected_evidence = {
        "source": PROOF,
        "command": f"bash {PROOF}",
        "scenarios": [SCENARIO],
        "result": "pass",
    }
    for wp_id, output in WORK_PACKAGES.items():
        node = nodes.get(wp_id)
        if not node:
            continue
        acceptance = node.get("acceptance")
        if not isinstance(acceptance, list) or not acceptance or not all(
            isinstance(item, str) and item.strip() for item in acceptance
        ):
            problems.append(f"work package {wp_id} carries no acceptance sentence")
        else:
            sentence = " ".join(acceptance)
            for needle in (output, PROOF, SCENARIO):
                if needle not in sentence:
                    problems.append(f"work package {wp_id} acceptance sentence does not name {needle}")
        evidence = node.get("evidence")
        if not isinstance(evidence, dict):
            problems.append(f"work package {wp_id} carries no evidence block")
            continue
        if evidence.get("result") != "pass":
            problems.append(f"work package {wp_id} evidence result is {evidence.get('result')!r}, expected pass")
        if str(evidence.get("source") or "") != PROOF:
            problems.append(f"work package {wp_id} evidence source is {evidence.get('source')!r}, expected {PROOF}")
        if str(evidence.get("command") or "") != f"bash {PROOF}":
            problems.append(f"work package {wp_id} evidence command is {evidence.get('command')!r}")
        scenarios = list(evidence.get("scenarios") or [])
        if scenarios != declared:
            problems.append(
                f"work package {wp_id} evidence scenarios {scenarios!r} differ from the manifest {declared!r}"
            )
        source = root / str(evidence.get("source") or "")
        if not source.is_file():
            problems.append(f"work package {wp_id} evidence source {evidence.get('source')!r} is not a file")
    # The scenario-run receipt binds the manifest and the proof harness at HEAD and records the
    # scenario passing.
    if receipt.get("schema") != "scenario-runs/v1":
        problems.append(f"the receipt schema is {receipt.get('schema')!r}")
    if receipt.get("project") != KEY:
        problems.append(f"the receipt project is {receipt.get('project')!r}")
    source_sha = str(receipt.get("source_sha") or "")
    if len(source_sha) != 40 or any(ch not in "0123456789abcdef" for ch in source_sha):
        problems.append(f"the receipt source_sha {source_sha!r} is not a 40-hex sha")
    snapshot_sha = str((receipt.get("snapshot") or {}).get("git_sha") or "")
    if len(snapshot_sha) != 40:
        problems.append(f"the receipt snapshot git_sha {snapshot_sha!r} is not a 40-hex sha")
    files = receipt.get("scenario_files") or {}
    for relative in (f"acceptance/programme/{KEY}.toml", PROOF):
        if relative not in files:
            problems.append(f"the receipt scenario_files omits {relative}")
    for relative, digest in sorted(files.items()):
        target = root / relative
        if not target.is_file():
            problems.append(f"the receipt binds a missing file {relative}")
        elif digest != sha256_file(target):
            problems.append(f"the receipt digest for {relative} does not match HEAD")
    passed: set[str] = set()
    for run in receipt.get("runs") or []:
        if str(run.get("status") or "").lower() != "passed" or run.get("exit") not in (0, None):
            problems.append(f"the receipt has a non-passing run: {run.get('id')}")
        passed.update(str(item) for item in run.get("scenario_keys") or [])
    missing = sorted(set(declared) - passed)
    if missing:
        problems.append(f"the receipt records no passing run for {missing}")
    return problems


def manifest_problems(manifest: dict, plan: dict) -> list[str]:
    """Every problem in the manifest's behavioural shape and scope map."""
    problems: list[str] = []
    project = manifest.get("project") or {}
    if project.get("key") != KEY:
        problems.append(f"manifest key is {project.get('key')!r}")
    if project.get("evidence_class") != "behavioural":
        problems.append(f"evidence_class is {project.get('evidence_class')!r}, expected behavioural")
    gate_checks = list(project.get("gate_checks") or [])
    checks = {str(row.get("id")): row for row in manifest.get("check") or []}
    for identifier in gate_checks:
        if identifier not in checks:
            problems.append(f"gate check {identifier!r} has no [[check]] row")
    scope_id = f"{KEY}-scope-coverage"
    if scope_id not in gate_checks:
        problems.append(f"gate_checks omits {scope_id}")
    elif (checks.get(scope_id) or {}).get("check") != "scope_coverage":
        problems.append(f"{scope_id} is not a scope_coverage check")
    gate_id = f"{KEY}-registration-gate"
    gate = checks.get(gate_id) or {}
    if gate_id not in gate_checks:
        problems.append(f"gate_checks omits {gate_id}")
    elif gate.get("kind") != "command" or PROOF not in str(gate.get("command") or ""):
        problems.append(f"{gate_id} does not run the proof harness")
    rows = manifest.get("scenario") or []
    declared = [str(row.get("id") or "") for row in rows]
    if declared != [SCENARIO]:
        problems.append(f"manifest scenarios are {declared!r}, expected [{SCENARIO!r}]")
    mapping: dict[tuple[str, str], list[str]] = {}
    for row in manifest.get("scope") or []:
        kind = str(row.get("kind") or "")
        ref = str(row.get("id") or "")
        scenarios = [str(item) for item in (row.get("scenarios") or [])]
        if not scenarios:
            problems.append(f"scope row {(kind, ref)} maps to no scenario")
        unknown = sorted(set(scenarios) - set(declared))
        if unknown:
            problems.append(f"scope row {(kind, ref)} names undeclared scenario(s) {unknown}")
        mapping[(kind, ref)] = scenarios
    proj = [p for p in plan.get("projects") or [] if p.get("key") == KEY][0]
    for req in proj.get("requirements") or []:
        if ("requirement", req) not in mapping:
            problems.append(f"no [[scope]] row maps requirement {req}")
    if ("output", DELIVERABLE_ID) not in mapping:
        problems.append(f"no [[scope]] row maps the deliverable output {DELIVERABLE_ID}")
    for output in proj.get("declared_outputs") or []:
        if ("output", output) not in mapping:
            problems.append(f"no [[scope]] row maps the declared output {output}")
    return problems


class RegistrationTests(unittest.TestCase):
    def test_b023_is_registered_as_a_c10_tranche_0_project(self) -> None:
        """@verify=BLOG-B-023.1 — the BLOG-B-023 snapshot row is registered as a C-10 project."""
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        trace = json.loads(TRACE.read_text(encoding="utf-8"))
        self.assertEqual(registration_problems(plan, trace), [])

        decisions = DECISIONS.read_text(encoding="utf-8")
        self.assertIn(f"@verify={SCENARIO}", decisions)
        self.assertIn(KEY, decisions)
        self.assertIn("DEC-PROBES", decisions)
        self.assertIn("tranche 0 under C-10", decisions)

        # Negative fixtures: each rule refuses a plan or trace that breaks it.
        broken = copy.deepcopy(plan)
        for project in broken["projects"]:
            if project.get("key") == KEY:
                project["capability"] = "C-04"
        problems = registration_problems(broken, trace)
        self.assertTrue(any("capability" in p for p in problems), problems)

        broken = copy.deepcopy(plan)
        for project in broken["projects"]:
            if project.get("key") == KEY:
                project["tranche"] = 1
        problems = registration_problems(broken, trace)
        self.assertTrue(any("tranche" in p for p in problems), problems)

        broken = copy.deepcopy(plan)
        broken["projects"] = [p for p in broken["projects"] if p.get("key") != KEY]
        problems = registration_problems(broken, trace)
        self.assertTrue(any(KEY in p for p in problems), problems)

        broken = copy.deepcopy(plan)
        for project in broken["projects"]:
            if project.get("key") == KEY:
                project["scenario_ids"] = ["BLOG-B-023.9"]
        problems = registration_problems(broken, trace)
        self.assertTrue(any("scenario" in p for p in problems), problems)

        broken_trace = copy.deepcopy(trace)
        broken_trace["projects"].pop(KEY, None)
        problems = registration_problems(plan, broken_trace)
        self.assertTrue(any("trace matrix" in p for p in problems), problems)


class PlanAcceptanceTests(unittest.TestCase):
    def test_work_packages_carry_their_evidence_and_true_status(self) -> None:
        """Both BLOG-B-023 work packages name their proof and claim no more than the snapshot."""
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        manifest = load_manifest()
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(plan_acceptance_problems(plan, manifest, receipt, ROOT), [])
        self.assertEqual(manifest_problems(manifest, plan), [])

        # Negative fixtures: an acceptance without evidence, a failed result, an undeclared
        # scenario and a dropped receipt run are each refused.
        broken = copy.deepcopy(plan)
        for node in broken["wbs_nodes"]:
            if node.get("id") == "35fcc6f3-294d-5ecb-934b-c0997c730cab":
                node.pop("evidence", None)
        problems = plan_acceptance_problems(broken, manifest, receipt, ROOT)
        self.assertTrue(any("35fcc6f3" in p and "evidence" in p for p in problems), problems)

        broken = copy.deepcopy(plan)
        for node in broken["wbs_nodes"]:
            if node.get("id") == "c8eaedea-24f5-550c-8472-0c5c80dd3270":
                node["evidence"]["result"] = "fail"
        problems = plan_acceptance_problems(broken, manifest, receipt, ROOT)
        self.assertTrue(any("c8eaedea" in p and "result" in p for p in problems), problems)

        broken = copy.deepcopy(plan)
        for node in broken["wbs_nodes"]:
            if node.get("id") == "35fcc6f3-294d-5ecb-934b-c0997c730cab":
                node["evidence"]["scenarios"] = ["BLOG-B-023.9"]
        problems = plan_acceptance_problems(broken, manifest, receipt, ROOT)
        self.assertTrue(any("35fcc6f3" in p and "scenarios" in p for p in problems), problems)

        broken = copy.deepcopy(receipt)
        broken["runs"] = [run for run in broken["runs"] if SCENARIO not in (run.get("scenario_keys") or [])]
        problems = plan_acceptance_problems(plan, manifest, broken, ROOT)
        self.assertTrue(any("passing run" in p for p in problems), problems)

        broken = copy.deepcopy(receipt)
        broken["scenario_files"][PROOF] = "sha256:" + "0" * 64
        problems = plan_acceptance_problems(plan, manifest, broken, ROOT)
        self.assertTrue(any("digest" in p for p in problems), problems)

        # Negative manifest fixtures: a dropped scope row is refused naming the item.
        dropped = copy.deepcopy(manifest)
        dropped["scope"] = [
            row for row in dropped["scope"]
            if not (row.get("kind") == "requirement" and row.get("id") == "RQ-13")
        ]
        problems = manifest_problems(dropped, plan)
        self.assertTrue(any("RQ-13" in p for p in problems), problems)

        dropped = copy.deepcopy(manifest)
        dropped["scope"] = [
            row for row in dropped["scope"]
            if not (row.get("kind") == "output" and row.get("id") == DELIVERABLE_ID)
        ]
        problems = manifest_problems(dropped, plan)
        self.assertTrue(any(DELIVERABLE_ID in p for p in problems), problems)

        dropped = copy.deepcopy(manifest)
        dropped["scope"][0]["scenarios"] = ["BLOG-B-023.9"]
        problems = manifest_problems(dropped, plan)
        self.assertTrue(any("undeclared" in p for p in problems), problems)


class ScopeCoverageTests(unittest.TestCase):
    def test_scope_coverage_passes_on_a_fixture_and_refuses_a_gap(self) -> None:
        """verify-project.py:check_scope_coverage admits the manifest and refuses a gap."""
        import importlib.util
        import shutil
        import sys
        import tempfile

        spec = importlib.util.spec_from_file_location(
            "verify_project_b023", ROOT / "scripts" / "verify-project.py"
        )
        module = importlib.util.module_from_spec(spec)
        sys.dont_write_bytecode = True
        spec.loader.exec_module(module)
        manifest = load_manifest()
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        snapshot_sha = str((receipt.get("snapshot") or {}).get("git_sha") or "")
        self.assertRegex(snapshot_sha, r"^[0-9a-f]{40}$")

        def build(base: Path) -> None:
            (base / ".git").mkdir()
            data = base / "docs" / "design" / "data"
            data.mkdir(parents=True)
            (data / "programme.json").write_text(
                json.dumps(
                    {
                        "projects": [
                            {
                                "key": KEY,
                                "id": PROJECT_ID,
                                "programme_id": "prog-1",
                                "status": "active",
                                "meta": {"tranche": 0},
                            }
                        ]
                    }
                ),
                encoding="utf-8",
            )
            (data / "architecture.json").write_text(
                json.dumps({"contracts": [], "compliance_reviews": [], "waivers": []}),
                encoding="utf-8",
            )
            (data / "work.json").write_text(
                json.dumps({"approvals": [], "approval_decisions": []}), encoding="utf-8"
            )
            (data / "artefacts.json").write_text(json.dumps({"documents": []}), encoding="utf-8")
            (data / "msp.json").write_text(
                json.dumps(
                    {
                        "project_baselines": [
                            {
                                "id": f"baseline-{KEY}",
                                "project_id": PROJECT_ID,
                                "kind": "scope",
                                "approved_by": "approver-1",
                                "taken_by": "taker-1",
                                "snapshot": {
                                    "frozen": True,
                                    "project_id": PROJECT_ID,
                                    "register": [
                                        {
                                            "id": f"{KEY}-req-RQ-13",
                                            "code": "RQ-13",
                                            "kind": "requirement",
                                            "title": "RQ-13",
                                        }
                                    ],
                                    "wbs": [
                                        {
                                            "id": DELIVERABLE_ID,
                                            "code": f"{KEY}-deliverable",
                                            "kind": "deliverable",
                                            "title": "BLOG-B-023 deliverable",
                                        }
                                    ],
                                },
                            }
                        ]
                    }
                ),
                encoding="utf-8",
            )
            (data / "manifest.json").write_text(
                json.dumps({"git_sha": snapshot_sha, "generated_at": "2026-12-29T00:00:00Z"}),
                encoding="utf-8",
            )
            design_docs = base / "docs" / "design" / "docs"
            design_docs.mkdir(parents=True)
            (design_docs / "outputs.js").write_text(
                'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
            )
            target = base / "acceptance" / "programme" / f"{KEY}.toml"
            target.parent.mkdir(parents=True)
            shutil.copyfile(MANIFEST, target)
            proof_target = base / PROOF
            proof_target.parent.mkdir(parents=True)
            shutil.copyfile(ROOT / PROOF, proof_target)
            # the manifest's --ci-evidence-pin check command invokes scripts/verify-project.py,
            # so the scenario_files binding requires it in the fixture tree too
            verify_target = base / "scripts" / "verify-project.py"
            verify_target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / "scripts" / "verify-project.py", verify_target)
            receipt_target = base / "docs" / "evidence" / "rework" / KEY / "scenario-runs.json"
            receipt_target.parent.mkdir(parents=True)
            receipt_target.write_text(json.dumps(receipt), encoding="utf-8")

        def coverage(base: Path, manifest_doc: dict):
            snapshot = module.Snapshot(base / "docs" / "design" / "data")
            snapshot.acceptance_manifest = manifest_doc
            snapshot.acceptance_manifest_path = (
                base / "acceptance" / "programme" / f"{KEY}.toml"
            )
            return module.check_scope_coverage(snapshot, KEY, {})

        with tempfile.TemporaryDirectory(prefix="b023-scope-") as tmp:
            base = Path(tmp)
            build(base)
            passed, detail = coverage(base, manifest)
            self.assertTrue(passed, detail)
            self.assertIn("2 baseline item(s) map to 1 @verify scenario(s)", detail)

            dropped = copy.deepcopy(manifest)
            dropped["scope"] = [
                row for row in dropped["scope"]
                if not (row.get("kind") == "requirement" and row.get("id") == "RQ-13")
            ]
            failed, why = coverage(base, dropped)
            self.assertFalse(failed)
            self.assertIn("RQ-13", why)


if __name__ == "__main__":
    unittest.main(verbosity=2)
