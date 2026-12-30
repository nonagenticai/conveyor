#!/usr/bin/env python3
"""#2860 — P0 acceptance, output provenance and live status truth.

@verify=P0.1 — the declared gate is discharged by an executable capability check
@verify=P0.2 — every closure output names its real gate and commit
@verify=P0.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; each test runs the scenario positively on the
repository state and negatively on isolated fixtures that must be refused.

    python3 scripts/ci/tests/test_audit_p0.py
"""

from __future__ import annotations

import contextlib
import copy
import html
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
import os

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
P0_ID = "01a1dcb8-d24b-76de-b901-56fd56e001bc"
MANIFEST = ROOT / "acceptance" / "programme" / "P0.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "P0.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "P0" / "2026-12-16-projects-get.json"
OUTPUTS_EVIDENCE = (
    ROOT / "docs" / "evidence" / "rework" / "P0" / "2026-12-16-outputs-provenance.json"
)
GATE_SCRIPT = ROOT / "scripts" / "check-p0-definition-set-gate.py"
TEST_PINS = ROOT / "docs" / "evidence" / "rework" / "P0" / "test-pins.json"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
# The three P0 work packages the project board carries (ADR 0043): each names its requirement,
# its declared output and the scenarios this module tags. The delivery of the project is the
# delivery of these three work packages.
P0_WORK_PACKAGES = {
    "a9a8f52f-1c20-5a26-bbd9-ef1c81adf542": {
        "output": "P0:architecture-design",
        "output_kind": "architecture-design",
        "requirement": "CON-06",
        "anchor": 3938,
    },
    "a6073943-4277-5e84-b339-f63f6db9f28b": {
        "output": "P0:vision",
        "output_kind": "vision",
        "requirement": "CON-06",
        "anchor": 3939,
    },
    "12725b2a-d560-5044-adff-8bff7bacd54e": {
        "output": "P0:blueprint",
        "output_kind": "blueprint",
        "requirement": "RQ-13",
        "anchor": 3940,
    },
}
P0_SCENARIOS = ("P0.1", "P0.2", "P0.3")
# Every scenario id acceptance/programme/P0.toml declares, those of other harnesses included.
# Pinned, so that an id cannot disappear from the manifest and the plan together.
P0_DECLARED_SCENARIOS = (
    "P0.1",
    "P0.2",
    "P0.3",
    "P0.4",
)


def p0_work_packages() -> dict:
    """The P0 work_package nodes of the A3 plan, keyed by id."""
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    return {
        str(node.get("id")): node
        for node in plan.get("wbs_nodes") or []
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("project_id")) == P0_ID
    }
FORBIDDEN_OWNERS = {"fr test", "conveyor-e2e"}
PLACEHOLDER = re.compile(
    r"\b(TODO|TBD|FIXME|COMING SOON|lorem ipsum|to be (?:written|completed|filled|authored))\b",
    re.IGNORECASE,
)
PROSE_PLACEHOLDER = re.compile(r"\bplaceholder[s]?\b", re.IGNORECASE)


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


def visible_text(page: str) -> str:
    stripped = re.sub(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", " ", page, flags=re.S | re.I)
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", stripped))).strip()


def evaluate_output(entry: dict, page: str | None) -> list[str]:
    """Every problem with one output's provenance, owner or body."""
    problems: list[str] = []
    provenance = entry.get("provenance")
    if not isinstance(provenance, dict):
        return ["an output carries no provenance"]
    gate = provenance.get("gate")
    commit = provenance.get("commit")
    if not isinstance(gate, str) or not gate.strip():
        problems.append("an output carries no recorded gate")
    if not isinstance(commit, str) or not commit.strip():
        problems.append("an output carries no recorded commit")
    author = entry.get("author")
    owner = provenance.get("owner") or author
    if not isinstance(owner, str) or not owner.strip():
        problems.append("an output names no owner")
    elif owner.strip().lower() in FORBIDDEN_OWNERS:
        problems.append(f"the owner is a test identity: {owner!r}")
    if author is not None:
        if not isinstance(author, str) or not author.strip():
            problems.append("an output names no author")
        elif author.strip().lower() in FORBIDDEN_OWNERS:
            problems.append(f"the author is a test identity: {author!r}")
    if page is not None:
        if "Gate unrecorded" in page:
            problems.append("the page renders Gate unrecorded")
        if 'data-provenance-commit="unrecorded"' in page:
            problems.append("the page renders an unrecorded commit")
        text = visible_text(page)
        hits = PLACEHOLDER.findall(text)
        if hits:
            problems.append("placeholder text in the body: " + ", ".join(sorted(set(hits))))
        words = len(text.split())
        rendered_svg = "rendered svg" in str(entry.get("title") or "").lower()
        if words < 120 and not rendered_svg:
            problems.append(f"thin placeholder body ({words} words)")
    return problems


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status in ("active", "open", "reopened"):
        return gaps_recorded or (p1_pass and p2_pass)
    return False


def measure_pack_problems() -> dict:
    """Measure the materialised pack's P0 outputs against the provenance rule."""
    if not OUTPUTS_JS.is_file():
        return {"materialised": False}
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return {"materialised": True, "index_parse": False}
    outputs = index.get("outputs") or []
    p0 = [row for row in outputs if row.get("project_id") == P0_ID]
    rows: list[dict] = []
    counts = {
        "total": len(p0),
        "with_gate": 0,
        "with_commit": 0,
        "placeholders": 0,
        "test_identity_owners": 0,
        "thin": 0,
        "retrospective": 0,
    }
    for entry in p0:
        provenance = entry.get("provenance") or {}
        gate = isinstance(provenance.get("gate"), str) and provenance["gate"].strip()
        commit = isinstance(provenance.get("commit"), str) and provenance["commit"].strip()
        if gate:
            counts["with_gate"] += 1
        if commit:
            counts["with_commit"] += 1
        rel = entry.get("path")
        page_path = (PACK / rel) if isinstance(rel, str) and rel else None
        page_exists = bool(page_path and page_path.is_file())
        page = page_path.read_text(encoding="utf-8", errors="replace") if page_exists else ""
        owner = str(provenance.get("owner") or entry.get("author") or "")
        if owner.strip().lower() in FORBIDDEN_OWNERS:
            counts["test_identity_owners"] += 1
        text = visible_text(page)
        hits = sorted(set(PLACEHOLDER.findall(text)))
        if hits:
            counts["placeholders"] += 1
        words = len(text.split())
        rendered_svg = "rendered svg" in str(entry.get("title") or "").lower()
        is_thin = page_exists and words < 120 and not rendered_svg
        if is_thin:
            counts["thin"] += 1
        if "retrospective" in str(entry.get("title") or "").lower():
            counts["retrospective"] += 1
        rows.append(
            {
                "id": entry.get("id"),
                "category": entry.get("category"),
                "title": entry.get("title"),
                "path": rel,
                "author": entry.get("author"),
                "page_exists": page_exists,
                "page_words": words,
                "page_is_rendered_svg": rendered_svg,
                "placeholder_hits": hits,
                "prose_placeholder_mentions": sorted(set(PROSE_PLACEHOLDER.findall(text))),
                "provenance": provenance,
            }
        )
    return {"materialised": True, "rows": rows, "counts": counts}


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=P0.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertEqual(project["key"], "P0")
        self.assertEqual(
            project["gate"],
            "The definition set is published; the charter and scope baseline are approved; "
            "the closure review and close gate are recorded.",
        )
        self.assertIn("P0-definition-set-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "P0-definition-set-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-p0-definition-set-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the executable capability check exits 0 over the snapshot and pinned tests.
        completed = subprocess.run(
            [sys.executable, "-I", str(GATE_SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
        self.assertIn("3 clauses and 12 named checks are mapped and bound", completed.stdout)

        module = load_by_path("check_p0_definition_set_gate", GATE_SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(module.manifest_clauses(), list(module.CLAUSES))
        self.assertEqual(module.REGISTERED_GATE, project["gate"])

        # Pinned test files are sha256-bound; an unpinned or changed file is refused.
        pins = json.loads(TEST_PINS.read_text(encoding="utf-8"))
        self.assertEqual(pins.get("project"), "P0")
        self.assertEqual(set(pins.get("files", {})), set(module.PINNED_FILES))

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing or failing the capability check reds the gate.
        verify_project = load_by_path("verify_project_p0", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "P0-definition-set-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("P0-definition-set-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "P0-definition-set-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("P0-definition-set-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            invented["The definition set is published"] = (
                ("crates/store/tests/seed_programme_definition.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "the closure review and close gate are recorded"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("the closure review and close gate are recorded" in problem for problem in problems),
                problems,
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            # drop the check from the gate_checks list wherever it sits in the list
            text = re.sub(r',\s*"P0-definition-set-gate"', "", MANIFEST.read_text(encoding="utf-8"), count=1)
            path = Path(tmp) / "P0.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("P0-definition-set-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # Negative fixture for the gate assertions: an empty snapshot is refused, not crashed on.
        with tempfile.TemporaryDirectory() as tmp:
            problems, _details = module.gate_problems(Path(tmp))
            self.assertTrue(problems)
            self.assertTrue(any("missing" in problem or "no " in problem for problem in problems), problems)

        # --check validates a content-bound receipt against the snapshot being verified.
        original_evidence = module.EVIDENCE
        previous_snapshot = os.environ.get("VERIFY_SNAPSHOT")
        with tempfile.TemporaryDirectory() as tmp:
            evidence_path = Path(tmp) / "P0.json"
            source = json.loads(RECEIPT.read_text(encoding="utf-8"))
            good = module.gate_evidence.stage_receipt_fixture(
                module.ROOT, vars(module), source, tmp, snapshot_sha="f" * 40
            )
            module.EVIDENCE = evidence_path
            try:
                evidence_path.write_text(json.dumps(good), encoding="utf-8")
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(module.check(), 0)
                evidence = copy.deepcopy(good)
                for check in evidence.get("checks", []):
                    if check.get("id") == "P0-definition-set-gate":
                        check["result"] = "fail"
                evidence_path.write_text(json.dumps(evidence), encoding="utf-8")
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertNotEqual(module.check(), 0)
            finally:
                module.EVIDENCE = original_evidence
                if previous_snapshot is None:
                    os.environ.pop("VERIFY_SNAPSHOT", None)
                else:
                    os.environ["VERIFY_SNAPSHOT"] = previous_snapshot

        # The committed fresh-evidence receipt records the capability check passing; any
        # other red check is recorded honestly, never suppressed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed P0 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("project"), "P0")
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["P0-definition-set-gate"]["result"], "pass")
        self.assertEqual(by_id["P0-definition-set-gate"]["exit"], 0)
        self.assertIn(
            "3 clauses and 12 named checks are mapped and bound",
            by_id["P0-definition-set-gate"]["stdout"],
        )
        self.assertFalse(
            any("P0-definition-set-gate" in failure for failure in receipt.get("failures") or []),
            receipt.get("failures"),
        )
        # At the fresh snapshot 0233ef455d the receipt is honestly red: the fresh design data
        # leaves P0's WBS nodes without WSJF inputs, has no accepted deliverable to demo, and
        # keeps the open project_in_unauthorised_tranche:P0 package (artefact-standard and
        # rework); the live charter command check also needs the transport key. The Phase-G
        # review and the capability check itself stay green.
        self.assertEqual(by_id["P0-review"]["result"], "pass")
        self.assertEqual(receipt.get("verdict"), "red")
        failures = " ".join(receipt.get("failures") or [])
        self.assertTrue(failures, "the red receipt must record its remaining gaps")
        self.assertFalse(
            any("P0-review" in failure for failure in receipt["failures"]),
            receipt["failures"],
        )
        self.assertIn("project_in_unauthorised_tranche:P0", failures)
        self.assertIn("P0-wsjf", failures)
        self.assertTrue(
            receipt["snapshot"]["path"].startswith("docs/design/data"),
            receipt["snapshot"],
        )
        self.assertTrue(receipt["snapshot"].get("git_sha"))

        # The three P0 work packages are declared by the A3 plan with their requirement, their
        # declared output and the behavioural scenarios acceptance/programme/P0.toml declares.
        # The manifest is the source of the ids: a plan row or a work package that drops,
        # invents or reorders a scenario is refused (project board identity, ADR 0043).
        nodes = p0_work_packages()
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        project = next(p for p in plan["projects"] if p["key"] == "P0")
        declared = [
            str(row["id"])
            for row in tomllib.loads(MANIFEST.read_text(encoding="utf-8")).get("scenario") or []
        ]
        self.assertEqual(tuple(declared), P0_DECLARED_SCENARIOS)
        self.assertEqual(project.get("scenario_status"), "behavioural")
        self.assertEqual(project.get("scenario_ids"), declared)
        self.assertEqual(set(nodes), set(P0_WORK_PACKAGES))
        for wp_id, expected in P0_WORK_PACKAGES.items():
            node = nodes[wp_id]
            self.assertEqual(node.get("outputs"), [expected["output"]], wp_id)
            self.assertEqual(node.get("requirements"), [expected["requirement"]], wp_id)
            self.assertEqual(node.get("scenarios"), declared, wp_id)


class PlanAcceptanceTests(unittest.TestCase):
    def test_plan_claims_no_acceptance_the_snapshot_does_not_support(self) -> None:
        """An accepted P0 plan node needs an accepted row in the design-pack snapshot."""
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        rule = load_by_path("plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py")
        self.assertEqual(rule.acceptance_problems(plan, ROOT, {"P0"}), [])


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=P0.2 — every P0 output carries its real gate, commit and owner."""
        # Positive fixture: recorded gate, commit, owner and a substantive body.
        body = " ".join(["The P0 programme definition records one gate clause and its evidence."] * 20)
        positive = {
            "id": "x",
            "project_id": P0_ID,
            "category": "closure-review",
            "title": "Closure review",
            "author": "georgiedekker",
            "provenance": {"gate": "g-1", "commit": "abc123", "owner": "georgiedekker"},
        }
        good_page = f"<html><body>{body}</body></html>"
        self.assertEqual(evaluate_output(positive, good_page), [])

        # Negative fixtures: no provenance, no gate, no commit, test identity, placeholder, thin.
        self.assertTrue(evaluate_output({"author": "georgiedekker"}, good_page))
        self.assertTrue(
            evaluate_output(
                {**positive, "provenance": {"commit": "abc123", "owner": "georgiedekker"}},
                good_page,
            )
        )
        self.assertTrue(
            evaluate_output(
                {**positive, "provenance": {"gate": "g-1", "owner": "georgiedekker"}}, good_page
            )
        )
        self.assertTrue(
            evaluate_output(
                {**positive, "provenance": {"gate": "g-1", "commit": "abc123", "owner": "FR Test"}},
                good_page,
            )
        )
        self.assertTrue(
            evaluate_output(positive, "<html><body>TODO author this section</body></html>")
        )
        self.assertTrue(evaluate_output(positive, "<html><body>Too short.</body></html>"))
        self.assertTrue(
            evaluate_output(positive, '<html><body><dl data-provenance-commit="unrecorded"></dl></body></html>')
        )
        self.assertTrue(
            evaluate_output(positive, '<html><body><dl>Gate unrecorded</dl><p>' + body + "</p></body></html>")
        )

        # The repository's output-index checker runs green on the materialised pack and on its
        # self-test (the shared gate/commit rule is delivered by #2918; this script holds the
        # index/pages agreement).
        self.assertTrue(OUTPUTS_JS.is_file(), "materialise the design pack first")
        node = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(node.returncode, 0, node.stdout + node.stderr)
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)

        # The committed measurement records every P0 output and the measured gap honestly.
        self.assertTrue(OUTPUTS_EVIDENCE.is_file(), "the P0 output-provenance evidence is missing")
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("project"), "P0")
        self.assertEqual(evidence.get("project_id"), P0_ID)
        rows = evidence.get("outputs") or []
        counts = evidence.get("counts") or {}
        self.assertGreater(len(rows), 0)
        self.assertEqual(counts.get("total"), len(rows))
        measured_gate = sum(
            1 for row in rows if isinstance((row.get("provenance") or {}).get("gate"), str)
            and (row.get("provenance") or {}).get("gate", "").strip()
        )
        measured_commit = sum(
            1 for row in rows if isinstance((row.get("provenance") or {}).get("commit"), str)
            and (row.get("provenance") or {}).get("commit", "").strip()
        )
        self.assertEqual(counts.get("with_gate"), measured_gate)
        self.assertEqual(counts.get("with_commit"), measured_commit)
        self.assertEqual(counts.get("with_gate"), len(rows), "every P0 output records its gate")
        self.assertEqual(counts.get("placeholders"), 0)
        self.assertEqual(counts.get("test_identity_owners"), 0)
        self.assertEqual(counts.get("thin"), 0)
        self.assertEqual(
            len(evidence.get("placeholder_prose_mentions") or []),
            sum(1 for row in rows if row.get("placeholder_prose_mentions")),
        )
        for row in rows:
            self.assertTrue(row.get("page_exists"), row.get("id"))
            self.assertEqual(row.get("placeholder_hits"), [], row.get("id"))
            if not row.get("page_is_rendered_svg"):
                self.assertGreaterEqual(row.get("page_words", 0), 120, row.get("id"))
        if measured_commit < len(rows):
            gaps = " ".join(evidence.get("remaining_gaps") or []).lower()
            self.assertIn("commit", gaps)
            self.assertIn("shared", gaps)
            self.assertIn("#2918", gaps)

        # When the design pack is materialised, re-measure every P0 page against the real checker.
        if OUTPUTS_JS.is_file():
            live = measure_pack_problems()
            self.assertTrue(live.get("materialised"))
            self.assertEqual(live["counts"], counts)
            index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
            entries = {
                entry["id"]: entry
                for entry in (index.get("outputs") or [])
                if entry.get("project_id") == P0_ID
            }
            self.assertEqual(set(entries), {row["id"] for row in rows})
            for entry_id, entry in entries.items():
                page_path = PACK / entry["path"]
                self.assertTrue(page_path.is_file(), entry_id)
                page = page_path.read_text(encoding="utf-8", errors="replace")
                problems = evaluate_output(entry, page)
                expected = set()
                if not (entry.get("provenance") or {}).get("commit"):
                    expected = {
                        "an output carries no recorded commit",
                        "the page renders an unrecorded commit",
                    }
                self.assertEqual(set(problems) - expected, set(), entry_id)

        # Every P0 work package's declared output is published in the materialised pack with
        # its real gate, commit and owner and a substantive page: the deliverable exists and
        # passes the same provenance rule.
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        published: dict[str, list[dict]] = {}
        for entry in index.get("outputs") or []:
            if entry.get("project_id") != P0_ID:
                continue
            kind = (entry.get("provenance") or {}).get("kind")
            published.setdefault(str(kind), []).append(entry)
        for wp_id, expected in P0_WORK_PACKAGES.items():
            entries = published.get(expected["output_kind"]) or []
            self.assertTrue(entries, f"{wp_id}: no published {expected['output']}")
            good = []
            for entry in entries:
                page_path = PACK / entry["path"]
                self.assertTrue(page_path.is_file(), entry["id"])
                page = page_path.read_text(encoding="utf-8", errors="replace")
                if evaluate_output(entry, page) == []:
                    good.append(entry["id"])
            self.assertTrue(
                good, f"{wp_id}: no published {expected['output']} carries gate, commit and owner"
            )


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=P0.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        p1_pass = (
            receipt.get("verdict") == "green"
            and receipt.get("failures") == []
            and checks.get("gate", {}).get("result") == "pass"
            and checks.get("P0-definition-set-gate", {}).get("result") == "pass"
        )
        # The executable capability check itself is proved green on fresh evidence.
        self.assertEqual(checks.get("P0-definition-set-gate", {}).get("result"), "pass")
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        counts = evidence.get("counts") or {}
        total = counts.get("total") or 0
        p2_pass = (
            total > 0
            and counts.get("with_gate") == total
            and counts.get("with_commit") == total
            and counts.get("placeholders") == 0
            and counts.get("test_identity_owners") == 0
            and counts.get("thin") == 0
        )
        self.assertTrue(p2_pass, "P2 passes: every P0 output records gate and commit")
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), P0_ID)
        self.assertEqual(row.get("key"), "P0")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        if not (p1_pass and p2_pass):
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
        if not p2_pass:
            reason = str(meta.get("reopen_reason") or "").lower()
            self.assertIn("commit", reason)
            self.assertIn("provenance", reason)
            self.assertIn("p0-review", reason)
        self.assertEqual(checks.get("P0-review", {}).get("result"), "pass")
        # At the fresh snapshot 0233ef455d the receipt is honestly red (see DeclaredGateTests):
        # the open project_in_unauthorised_tranche:P0 package and the WSJF gap stay recorded.
        self.assertEqual(receipt.get("verdict"), "red")
        failures = " ".join(receipt.get("failures") or [])
        self.assertIn("project_in_unauthorised_tranche:P0", failures)
        self.assertIn("P0-wsjf", failures)

        # ADR 0043 acceptance: a work_package_acceptance/v1 record for each P0 work package is
        # admitted only with a merged PR that names it, that PR's merge SHA and a passing
        # receipt for every P0 scenario at that SHA; a failed or stale receipt is refused.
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
            for sid in P0_SCENARIOS
        )
        pr_body = "Closes #3938\n\n## Acceptance criteria\n\n```gherkin\nFeature: f\n" + scenarios + "\n```\n"
        for wp_id, expected in P0_WORK_PACKAGES.items():
            pr = {
                "number": 3938,
                "state": "MERGED",
                "merged_at": "2026-12-28T00:00:00Z",
                "merge_commit_sha": merge_sha,
                "labels": [f"wp:{wp_id}"],
                "head_ref": f"wp/P0-{wp_id[:8]}-p0-delivery",
                "body": pr_body,
            }
            acceptance = {
                "work_package_id": wp_id,
                "status": "accepted",
                "evidence": {
                    "pr_number": 3938,
                    "merge_sha": merge_sha,
                    "scenarios": {
                        sid: {"result": "pass", "sha": merge_sha} for sid in P0_SCENARIOS
                    },
                },
            }
            verdict = lineage.acceptance_verdict(open_record, acceptance, [pr], None)
            self.assertTrue(verdict["ready"], (wp_id, verdict["gaps"]))
            failed = copy.deepcopy(acceptance)
            failed["evidence"]["scenarios"]["P0.2"]["result"] = "fail"
            self.assertFalse(
                lineage.acceptance_verdict(open_record, failed, [pr], None)["ready"], wp_id
            )
            stale = copy.deepcopy(acceptance)
            stale["evidence"]["scenarios"]["P0.3"]["sha"] = "b" * 40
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
