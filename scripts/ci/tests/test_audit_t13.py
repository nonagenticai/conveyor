#!/usr/bin/env python3
"""#2893 — T13 acceptance, output provenance and live status truth.

@verify=T13.1 — the declared gate is discharged by an executable capability check
@verify=T13.2 — every closure output names its real gate and commit
@verify=T13.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; each test runs the scenario positively on the
repository state and negatively on an isolated fixture that must be refused.
"""

from __future__ import annotations

import copy
import hashlib
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
T13_ID = "01a1d039-0d37-730f-8f8a-2f50e5a0933d"
MANIFEST = ROOT / "acceptance" / "programme" / "T13.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T13.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "T13" / "output-provenance.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "T13" / "2026-12-16-projects-get.json"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
# `FR Test` (`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) is the admin CLI operator identity used for
# governed API writes (it composed and published T13's SAFe epic under a delegating gate decision);
# it is a real tenant admin, not a fixture. `conveyor-e2e` is the e2e test account.
FORBIDDEN_OWNERS = {"conveyor-e2e"}
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON)\b", re.IGNORECASE)


def load_by_path(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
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


def t13_output_problems(
    outputs: list[dict], pack_root: Path, require_commit: bool = False
) -> tuple[list[str], list[dict]]:
    """Every problem on T13's published outputs: provenance, owner and page body.

    `require_commit` is off while the shared output-provenance mechanism (#2918 / batch
    branch) has not filled `provenance.commit`; the commit gap is measured separately.
    """
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == T13_ID]
    if not rows:
        return ["no T13 outputs in the index"], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no T13 closure-review output")
    for row in rows:
        identifier = str(row.get("id") or "?")
        provenance = row.get("provenance")
        if not isinstance(provenance, dict):
            problems.append(f"{identifier}: no provenance")
            continue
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
        elif owner in FORBIDDEN_OWNERS:
            problems.append(f"{identifier}: owner {owner!r} is a test account")
        rel = row.get("path")
        page = pack_root / rel if isinstance(rel, str) and rel else None
        if page is None or not page.is_file():
            problems.append(f"{identifier}: missing page {rel}")
            continue
        html = page.read_text(encoding="utf-8")
        if "Gate unrecorded" in html:
            problems.append(f"{identifier}: page renders Gate unrecorded")
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        # A rendered-SVG page is a figure: its text is short by construction, not a placeholder.
        if "rendered svg" not in str(row.get("title") or "").lower() and len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems, rows


def shared_commit_mechanism_present() -> bool:
    """True once the shared output-provenance mechanism (#2918) is on this tree."""
    if not CHECK_OUTPUTS.is_file():
        return False
    return "require-provenance" in CHECK_OUTPUTS.read_text(encoding="utf-8")


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


def pack_outputs() -> tuple[dict | None, list[dict]]:
    if not OUTPUTS_JS.is_file():
        return None, []
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return None, []
    return index, index.get("outputs") or []


def pack_p2_pass() -> bool:
    index, outputs = pack_outputs()
    if not isinstance(index, dict):
        return False
    problems, _rows = t13_output_problems(outputs, PACK, require_commit=True)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T13.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T13-tool-platform-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T13-tool-platform-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t13-tool-platform-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-t13-tool-platform-gate.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        # T13 #3133: the three mapped wire tests are un-ignored and the wire proof receipt is
        # bound, so the gate is green at the head.
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("clauses and 16 tests are mapped and bound", completed.stdout)
        self.assertIn("reconciled clauses and 14 tests are bound", completed.stdout)
        self.assertIn("S3_WIRE_PROVEN", completed.stdout)
        self.assertIn("AES256", completed.stdout)

        module = load_by_path("check_t13_tool_platform_gate", ROOT / "scripts" / "check-t13-tool-platform-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(module.source_problems(), [])
        self.assertEqual(module.wire_proof_problems(), [])
        reconciled = {pair for entries in module.RECONCILED_CLAUSES.values() for pair in entries}
        for pair in (
            ("crates/actions/tests/sop_ingestion.rs", "a_missing_operation_opens_a_tool_request_and_binds_once_published"),
            ("crates/actions/tests/tool_platform.rs", "a_registered_binding_writer_creates_the_grant"),
            ("crates/actions/tests/tool_store.rs", "no_endpoint_refuses_instead_of_falling_back_to_memory"),
            ("crates/actions/tests/tool_execution_destructive.rs", "a_destructive_tool_executes_under_its_gate"),
            ("crates/actions/tests/toolkit_publish_live.rs", "coding_and_kagera_toolkits_publish_with_probes"),
            ("crates/actions/tests/tool_v1_migration.rs", "a_v1_external_action_migrates_and_runs_live"),
            ("crates/actions/tests/tool_platform.rs", "a_call_over_the_tool_timeout_is_pending_and_resumes"),
            ("crates/actions/tests/tool_platform.rs", "a_declared_redact_field_is_replaced"),
            ("crates/actions/tests/tool_authoring.rs", "a_published_tool_carries_its_idempotency_and_output_schema"),
            ("crates/actions/tests/byo_tools.rs", "a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped"),
        ):
            self.assertIn(pair, reconciled)

        # The recorded T13 evidence receipt binds the gate and the wire proof receipt digest.
        receipt_text = RECEIPT.read_text(encoding="utf-8")
        receipt = json.loads(receipt_text)
        gate_row = next(
            check for check in receipt.get("checks", []) if check.get("id") == "T13-tool-platform-gate"
        )
        content = gate_row.get("content") or {}
        self.assertEqual(content.get("schema"), "gate-content/v1")
        self.assertIn(module.WIRE_PROOF_REL, content.get("source_files") or {})
        self.assertEqual(
            content.get("source_files", {}).get(module.WIRE_PROOF_REL),
            "sha256:" + hashlib.sha256(
                (ROOT / module.WIRE_PROOF_REL).read_bytes()
            ).hexdigest(),
        )

        # --check validates the receipt content and snapshot (a fresh checkout has no design
        # pack; bind the recorded snapshot revision as the CI verifier does).
        env = dict(os.environ)
        with tempfile.TemporaryDirectory() as tmp:
            if not (ROOT / "docs" / "design" / "data" / "manifest.json").is_file():
                snapshot_dir = Path(tmp) / "data"
                snapshot_dir.mkdir(parents=True)
                snapshot = receipt.get("snapshot") or {}
                (snapshot_dir / "manifest.json").write_text(
                    json.dumps(
                        {
                            "git_sha": snapshot.get("git_sha"),
                            "generated_at": snapshot.get("generated_at"),
                        }
                    ),
                    encoding="utf-8",
                )
                env["VERIFY_SNAPSHOT"] = str(snapshot_dir)
            checked = subprocess.run(
                [
                    sys.executable,
                    "-I",
                    str(ROOT / "scripts" / "check-t13-tool-platform-gate.py"),
                    "--check",
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
                env=env,
            )
            self.assertEqual(checked.returncode, 0, checked.stderr)
            self.assertIn("passing over all 16 tests", checked.stdout)

        # Negative fixture: a #[ignore] on a mapped test makes the gate exit non-zero naming it.
        original_root = module.ROOT
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            files = {path for entries in module.CLAUSES.values() for path, _ in entries}
            files.update({module.BROKER, module.STORAGE, module.TOOL_TESTS, module.PROVE_S3})
            files.add("acceptance/programme/T13.toml")
            for relative in sorted(files):
                target = root / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes((ROOT / relative).read_bytes())
            wire = root / "crates/actions/tests/s3_wire.rs"
            wire.write_text(
                wire.read_text(encoding="utf-8").replace(
                    "async fn the_s3_wire_round_trips_over_http_with_sigv4",
                    '#[ignore = "negative fixture"]\nasync fn the_s3_wire_round_trips_over_http_with_sigv4',
                    1,
                ),
                encoding="utf-8",
            )
            module.ROOT = root
            module.MANIFEST = root / "acceptance/programme/T13.toml"
            try:
                problems = module.mapping_problems()
            finally:
                module.ROOT = original_root
                module.MANIFEST = original_manifest
            joined = "\n".join(problems)
            self.assertIn("crates/actions/tests/s3_wire.rs", joined)
            self.assertIn("the_s3_wire_round_trips_over_http_with_sigv4", joined)
            self.assertIn("#[ignore]", joined)

        # Negative fixture: a #[ignore] on a reconciled open-item test is refused by name too.
        original_root = module.ROOT
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            target = root / "crates/actions/tests/tool_store.rs"
            target.parent.mkdir(parents=True, exist_ok=True)
            source = (ROOT / "crates/actions/tests/tool_store.rs").read_text(encoding="utf-8")
            target.write_text(
                source.replace(
                    "async fn no_endpoint_refuses_instead_of_falling_back_to_memory",
                    '#[ignore = "negative fixture"]\nasync fn no_endpoint_refuses_instead_of_falling_back_to_memory',
                    1,
                ),
                encoding="utf-8",
            )
            module.ROOT = root
            try:
                problems = module.mapping_problems()
            finally:
                module.ROOT = original_root
            self.assertTrue(
                any(
                    "tool_store.rs" in problem
                    and "no_endpoint_refuses_instead_of_falling_back_to_memory" in problem
                    and "#[ignore]" in problem
                    for problem in problems
                ),
                problems,
            )

        # Negative fixtures for the wire proof receipt: a wrong marker, SSE, backend or digest
        # is refused.
        proof_path = ROOT / module.WIRE_PROOF_REL
        proof = json.loads(proof_path.read_text(encoding="utf-8"))
        with tempfile.TemporaryDirectory() as tmp:
            for label, mutate in (
                ("marker", {"marker": "NOT_PROVEN"}),
                ("sse", {"sse": "none"}),
                ("backend", {"backend": "memory"}),
                ("exit", {"exit": 1}),
                ("local runner", {"runner": {"environment": "self-hosted", "run_id": "1"}}),
                ("missing runner", {"runner": None}),
                ("digest", {"test_files": dict(proof["test_files"], **{"crates/actions/tests/s3_wire.rs": "sha256:" + "0" * 64})}),
            ):
                broken = dict(proof)
                broken.update(mutate)
                bad_path = Path(tmp) / f"bad-{label}.json"
                bad_path.write_text(json.dumps(broken), encoding="utf-8")
                problems = module.wire_proof_problems(ROOT, bad_path)
                self.assertTrue(problems, f"wire proof {label} was not refused")

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t13", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T13-tool-platform-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T13-tool-platform-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T13-tool-platform-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T13-tool-platform-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (
                ("crates/actions/tests/tool_platform.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if "tool_call" not in clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("tool_call" in problem for problem in problems), problems
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the middleman clause: a runtime file naming the component is refused.
        original_root = module.ROOT
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "crates").mkdir()
            (root / "apps").mkdir()
            (root / "crates" / "x.rs").write_text("use nonagenticai_mcp_server;\n", encoding="utf-8")
            module.ROOT = root
            try:
                problems = module.middleman_problems()
                self.assertTrue(any("nonagenticai_mcp_server" in problem for problem in problems), problems)
            finally:
                module.ROOT = original_root

        # Negative fixture for the source anchors: a broker without the schema call is refused.
        original_root = module.ROOT
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "crates" / "actions" / "src").mkdir(parents=True)
            (root / "crates" / "actions" / "tests").mkdir(parents=True)
            (root / "crates" / "actions" / "src" / "broker.rs").write_text("fn x() {}\n", encoding="utf-8")
            (root / "crates" / "actions" / "src" / "storage.rs").write_text(
                'pub const TENANT_PREFIX: &str = "tenant";\nfn key_for() {}\n', encoding="utf-8"
            )
            (root / "crates" / "actions" / "tests" / "tool_platform.rs").write_text("", encoding="utf-8")
            module.ROOT = root
            try:
                problems = module.source_problems()
                self.assertTrue(any("validate_input" in problem for problem in problems), problems)
            finally:
                module.ROOT = original_root

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T13-tool-platform-gate"]', "]")
            path = Path(tmp) / "T13.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T13-tool-platform-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T13 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T13-tool-platform-gate"]["result"], "pass")
        # After the 2026-12-27 record reset tranches 0-13 are planned: the T13 receipt re-run
        # at the live snapshot is honestly red naming project_in_unauthorised_tranche:T13, and
        # the capability check still passes.
        if receipt.get("verdict") == "red":
            joined = " ".join(str(item) for item in receipt.get("failures") or [])
            self.assertIn(
                "project_in_unauthorised_tranche:T13", joined, receipt.get("failures")
            )
        else:
            self.assertEqual(receipt.get("verdict"), "green", receipt.get("failures"))


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T13.2 — every T13 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index, outputs = pack_outputs()
        self.assertIsInstance(index, dict)
        problems, rows = t13_output_problems(outputs, PACK, require_commit=False)
        self.assertEqual(len(rows), 45)
        self.assertEqual(problems, [])

        # Commit provenance: either every entry carries a commit, or all 45 are null while the
        # shared output-provenance mechanism (#2918 / batch branch) is not yet on this tree.
        missing = [
            row.get("id")
            for row in rows
            if not str((row.get("provenance") or {}).get("commit") or "").strip()
        ]
        if missing:
            self.assertEqual(len(missing), len(rows), "commit provenance is partially recorded")
            self.assertFalse(
                shared_commit_mechanism_present(),
                "the shared output-provenance mechanism is present but commits are unrecorded",
            )
        else:
            self.assertTrue(
                all(
                    str((row.get("provenance") or {}).get("commit") or "").strip()
                    for row in rows
                ),
                "the fresh snapshot records commit provenance on every T13 output",
            )
        self.assertTrue(PROVENANCE.is_file(), "the T13 output-provenance evidence is missing")
        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("issue"), 2893)
        self.assertEqual(evidence.get("outputs_count"), 45)
        evidence_missing = [
            row.get("id")
            for row in evidence.get("outputs") or []
            if not str(row.get("commit") or "").strip()
        ]
        self.assertEqual(evidence.get("missing_commit_count"), len(evidence_missing))
        self.assertTrue(evidence["assertions"]["every_t13_output_has_gate"])
        self.assertTrue(evidence["assertions"]["every_t13_output_has_real_owner"])
        self.assertTrue(evidence["assertions"]["no_gate_unrecorded"])
        self.assertTrue(evidence["assertions"]["no_placeholder_or_todo_marker"])
        self.assertTrue(evidence["assertions"]["no_thin_body"])
        self.assertEqual(
            evidence["assertions"]["every_t13_output_has_commit"], not evidence_missing
        )
        self.assertEqual(
            evidence.get("shared_gap", {}).get("blocks_p2"), bool(evidence_missing)
        )

        # The committed index and its pages agree, and the output check passes.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)
        self_test = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        # The provenance evidence records the command output it actually measured; a stale
        # stdout/self-test record (the pre-refresh 2,170-page/12-case block) is refused.
        recorded_check = evidence.get("check_outputs") or {}
        self.assertEqual(
            recorded_check.get("stdout"), check.stdout.strip(),
            "T13 provenance records a stale check-outputs line",
        )
        self.assertEqual(
            recorded_check.get("self_test_result"), self_test.stdout.strip(),
            "T13 provenance records a stale check-outputs self-test line",
        )

        # Negative fixtures for the T13 rules: missing gate/commit, test owner, placeholder or
        # thin body are each refused; a valid output passes.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = "<html><body><h1>Closure review</h1>" + ("Prose. " * 40) + "</body></html>"
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": T13_ID,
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

            self.assertEqual(t13_output_problems([entry()], root, require_commit=True)[0], [])
            self.assertTrue(t13_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(
                t13_output_problems([entry(provenance={"commit": ""})], root, require_commit=True)[0]
            )
            self.assertTrue(t13_output_problems([entry(provenance={"owner": "conveyor-e2e"})], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t13_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t13_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T13.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        p1_pass = receipt.get("verdict") == "green"
        p2_pass = pack_p2_pass() if OUTPUTS_JS.is_file() else False
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), T13_ID)
        self.assertEqual(row.get("key"), "T13")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        if not p2_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            self.assertIn("provenance.commit", str(meta.get("reopen_reason")))
        if not p1_pass:
            failures = " ".join(receipt.get("failures") or [])
            self.assertIn("T13-", failures)


if __name__ == "__main__":
    unittest.main(verbosity=2)
