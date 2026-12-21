#!/usr/bin/env python3
"""Acceptance audit tests for T18 (The real V2 UI), issue #2898.

Three scenarios, one test each, each proved with positive and negative fixtures and checked
against the repository's measured state:

    python3 scripts/ci/tests/test_audit_t18.py
    python3 -m unittest scripts/ci/tests/test_audit_t18.py
"""

from __future__ import annotations

import importlib.util
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
T18 = "01a20c80-b734-748a-b299-879ea19be681"


def load_capability():
    path = ROOT / "scripts" / "ci" / "tests" / "t18_capability.py"
    spec = importlib.util.spec_from_file_location("t18_capability", path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def write(path: pathlib.Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def complete_gate_fixture(root: pathlib.Path) -> None:
    """A minimal but complete copy of the T18 declared-gate evidence."""
    write(
        root / "docs" / "SPEC_V2.md",
        "# SPEC\n\n### 10.5 UI additions\n\n"
        "| Destination | Route (app) | Screens | Owning slice | Spec |\n"
        "|---|---|---|---|---|\n"
        "| **Alpha** | `/alpha` | one | T0 | `alpha.spec.ts` |\n"
        "| **Beta** | `/beta` | one | T1 | `beta.spec.ts` |\n"
        "| **Execution** | `/execution` | `apps/web/src/screens/execution.rs` | T18 | `execution.spec.ts` |\n"
        "| **Repository connect** | `/repositories` | `apps/web/src/screens/repositories.rs` | T18 (#3179) | `repositories.spec.ts` |\n"
        "| **Development project** | `/development` | `apps/web/src/screens/development.rs` | T18 (#3179) | `development.spec.ts` |\n"
        "| **Issue backlog** | `/issues` | `apps/web/src/screens/issues.rs` | T18 (#3179) | `issues.spec.ts` |\n\n"
        "### 10.6 Deployment\n",
    )
    write(
        root / "apps" / "web" / "src" / "app.rs",
        'view! { <Route path=path!("/alpha") view=Alpha/> '
        '<Route path=path!("/beta") view=Beta/> '
        '<Route path=path!("/execution") view=Execution/> '
        '<Route path=path!("/repositories") view=Repositories/> '
        '<Route path=path!("/development") view=Development/> '
        '<Route path=path!("/issues") view=Issues/> }',
    )
    for screen in ("alpha", "beta", "execution", "repositories", "development", "issues"):
        write(root / "apps" / "web" / "src" / "screens" / f"{screen}.rs", "// live screen\n")
    for name, route in (("alpha", "/alpha"), ("beta", "/beta")):
        write(
            root / "apps" / "web" / "e2e" / f"{name}.spec.ts",
            f'test("[empty] empty {name}", async () => {{ await page.goto("{route}"); }});\n'
            f'test("[error] error {name}", async () => {{ await page.goto("{route}"); }});\n'
            f'test("[happy] happy {name}", async () => {{ await page.goto("{route}"); }});\n'
            f'test("[refusal] refused {name}", async () => {{ await page.goto("{route}"); }});\n',
        )
    write(
        root / "docs" / "evidence" / "v2-coverage.json",
        json.dumps(
            {
                "rows": [
                    {"id": "destination:Alpha", "kind": "destination", "verdict": "exists"},
                    {"id": "destination:Beta", "kind": "destination", "verdict": "exists"},
                    {"id": "destination:Execution", "kind": "destination", "verdict": "exists"},
                    {
                        "id": "destination:Repository connect",
                        "kind": "destination",
                        "verdict": "exists",
                    },
                    {
                        "id": "destination:Development project",
                        "kind": "destination",
                        "verdict": "exists",
                    },
                    {"id": "destination:Issue backlog", "kind": "destination", "verdict": "exists"},
                ]
            }
        ),
    )
    for harness in (
        "scripts/ci/tests/t18_delivery_view.sh",
        "scripts/ci/tests/t18_development_surfaces.sh",
        "scripts/ci/tests/repository_scope.sh",
    ):
        write(root / harness, "#!/usr/bin/env bash\necho fixture harness\n")
    e2e = root / "apps" / "web" / "e2e"
    write(
        e2e / "portfolio.spec.ts",
        'test("the delivery view renders L1-L4 and the work package\'s execution", '
        'async () => { await page.goto("/portfolio"); });\n',
    )
    write(
        e2e / "projects.spec.ts",
        'test("the Work packages tab opens a stored spec", async () => {'
        ' await expect(page.getByTestId("work-package-spec")).toBeVisible(); });\n',
    )
    write(
        e2e / "programme.spec.ts",
        'test("a created programme renders from the live read", async () => {});\n',
    )
    write(e2e / "helpers.ts", 'export async function createActiveBinding() { invoke("job_bindings.create", {}); }\n')
    write(
        e2e / "jobs.spec.ts",
        'test("a stale binding refuses", async () => {'
        ' await invoke(request, "job_releases.publish", {}); await createActiveBinding(request); });\n',
    )
    write(
        e2e / "procedures.spec.ts",
        'test("@verify=D1 [four-state][happy] a reviewed procedure publishes", async () => {'
        ' await invoke(request, "procedures.ingest_process", {}); });\n',
    )
    write(
        e2e / "execution.spec.ts",
        'test("[empty] empty execution", async () => { await page.goto("/execution"); });\n'
        'test("[error] error execution", async () => { await page.goto("/execution"); });\n'
        'test("[happy] happy execution", async () => { await page.goto("/execution");'
        ' await invoke(request, "tools.call", {});'
        ' await expect(page.getByTestId("execution-tool-calls")).toBeVisible(); });\n'
        'test("[refusal] refused execution", async () => { await page.goto("/execution"); });\n',
    )
    for name, route in (
        ("repositories", "/repositories"),
        ("development", "/development"),
        ("issues", "/issues"),
    ):
        write(
            e2e / f"{name}.spec.ts",
            f'test("[empty] empty {name}", async () => {{ await page.goto("{route}"); }});\n'
            f'test("[error] error {name}", async () => {{ await page.goto("{route}"); }});\n'
            f'test("[happy] happy {name}", async () => {{ await page.goto("{route}"); }});\n'
            f'test("[refusal] refused {name}", async () => {{ await page.goto("{route}"); }});\n',
        )
    write(
        e2e / "improve.spec.ts",
        'test("@verify=IMP1.1 the adoption is recorded through kata.adopt", async () => {'
        ' await invoke(request, "kata.adopt", {}); });\n',
    )
    write(
        e2e / "operations.spec.ts",
        'test("incident to postmortem", async () => {'
        ' await invoke(request, "ops.incident", {}); await invoke(request, "ops.triage", {});'
        ' await invoke(request, "ops.mitigate", {}); await invoke(request, "ops.postmortem", {});'
        ' await page.goto("/operations?tab=postmortems"); });\n',
    )
    write(
        e2e / "adm.spec.ts",
        'test("a phase advances successfully from the ADM rail", async () => {});\n',
    )


class T181Capability(unittest.TestCase):
    # @verify=T18.1 — the declared gate is discharged by an executable check
    def test_the_manifest_carries_an_honest_executable_capability_check(self) -> None:
        capability = load_capability()
        with tempfile.TemporaryDirectory() as tmp_name:
            tmp = pathlib.Path(tmp_name)
            positive = tmp / "complete"
            complete_gate_fixture(positive)
            self.assertEqual(capability.audit(positive), [])

            negative = tmp / "incomplete"
            complete_gate_fixture(negative)
            # Remove one four-state case, put a static fixture in a screen, drop a route and
            # route-stub the adoption action.
            alpha = negative / "apps" / "web" / "e2e" / "alpha.spec.ts"
            alpha.write_text(
                alpha.read_text(encoding="utf-8").replace('[error] error alpha', 'error alpha'),
                encoding="utf-8",
            )
            write(
                negative / "apps" / "web" / "src" / "screens" / "alpha.rs",
                "const ROWS_FIXTURE: &[&str] = &[];\n",
            )
            app = negative / "apps" / "web" / "src" / "app.rs"
            app.write_text(
                app.read_text(encoding="utf-8").replace(
                    '<Route path=path!("/beta") view=Beta/>', ""
                ),
                encoding="utf-8",
            )
            improve = negative / "apps" / "web" / "e2e" / "improve.spec.ts"
            improve.write_text(
                'test("adopt", async () => { await page.route("**/api/actions/kata.adopt/invocations", '
                "() => {}); });\n",
                encoding="utf-8",
            )
            gaps = capability.audit(negative)
            text = "\n".join(gaps)
            self.assertIn("four-state: alpha.spec.ts", text)
            self.assertIn("no-fixture:", text)
            self.assertIn("coverage: destination:Beta", text)
            self.assertIn("route-stubs kata.adopt", text)

        manifest = tomllib.loads(
            (ROOT / "acceptance" / "programme" / "T18.toml").read_text(encoding="utf-8")
        )
        self.assertIn("T18-capability", manifest["project"]["gate_checks"])
        check = next(c for c in manifest["check"] if c.get("id") == "T18-capability")
        self.assertEqual(check.get("kind"), "command")
        self.assertIn("scripts/ci/tests/t18_capability.py", check.get("command", ""))
        # The executable check's real verdict matches the repository audit: a failing check
        # names the gaps; it never claims a pass the repository does not carry.
        real_gaps = capability.audit(ROOT)
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts/ci/tests/t18_capability.py")],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0 if not real_gaps else 1, completed.stdout)
        if real_gaps:
            self.assertIn("FAIL", completed.stdout)
            for gap in real_gaps:
                self.assertIn(gap, completed.stdout)
        else:
            self.assertIn("OK", completed.stdout)


def audit_outputs(entries: list[dict], pages: dict[str, str]) -> list[str]:
    """P2's pure provenance rule over an outputs index and its pages."""
    issues: list[str] = []
    marker = re.compile(r"\b(todo|tbd|placeholder|lorem|fixme)\b", re.I)
    for entry in entries:
        provenance = entry.get("provenance")
        path = entry.get("path", "?")
        if not isinstance(provenance, dict):
            issues.append(f"{path}: no provenance")
            continue
        if not isinstance(provenance.get("gate"), str) or not provenance["gate"].strip():
            issues.append(f"{path}: no recorded gate")
        if not isinstance(provenance.get("commit"), str) or not provenance["commit"].strip():
            issues.append(f"{path}: no recorded commit")
        owner = provenance.get("owner")
        if not owner or owner in ("FR Test", "conveyor-e2e"):
            issues.append(f"{path}: non-real owner {owner!r}")
        if entry.get("author") in ("FR Test", "conveyor-e2e"):
            issues.append(f"{path}: test-identity author")
        raw = pages.get(path, "")
        if "Gate unrecorded" in raw or "unrecorded</dd>" in raw:
            issues.append(f"{path}: page renders provenance unrecorded")
        plain = re.sub(r"<[^>]+>", " ", raw)
        found = sorted({m.lower() for m in marker.findall(plain)})
        if found:
            issues.append(f"{path}: placeholder marker(s) {found}")
    return issues


class T184HarnessClause(unittest.TestCase):
    # #3188 P3 — the three unit harnesses are required evidence in both directions.
    def test_the_harness_clause_is_proved_in_both_directions(self) -> None:
        capability = load_capability()
        with tempfile.TemporaryDirectory() as tmp_name:
            tmp = pathlib.Path(tmp_name)
            complete = tmp / "complete"
            complete_gate_fixture(complete)
            self.assertEqual(capability.audit(complete), [])

            incomplete = tmp / "incomplete"
            shutil.copytree(complete, incomplete)
            (incomplete / "scripts" / "ci" / "tests" / "t18_development_surfaces.sh").unlink()
            gaps = capability.audit(incomplete)
            text = "\n".join(gaps)
            self.assertIn("harness:", text)
            self.assertIn("scripts/ci/tests/t18_development_surfaces.sh", text)

        manifest = tomllib.loads(
            (ROOT / "acceptance" / "programme" / "T18.toml").read_text(encoding="utf-8")
        )
        check = next(c for c in manifest["check"] if c.get("id") == "T18-capability")
        description = check.get("description", "")
        for harness in (
            "scripts/ci/tests/t18_delivery_view.sh",
            "scripts/ci/tests/t18_development_surfaces.sh",
            "scripts/ci/tests/repository_scope.sh",
        ):
            self.assertIn(harness, description)
        self.assertIn("required", description.lower())


class T182OutputsProvenance(unittest.TestCase):
    # @verify=T18.2 — every closure output names its real gate and commit
    def test_every_t18_output_has_gate_commit_owner_and_no_placeholder(self) -> None:
        entry = {
            "id": "o1",
            "path": "docs/output-o1.html",
            "category": "evidence",
            "title": "T18 — Evidence (retrospective, 2026-11-28)",
            "author": "georgiedekker",
            "provenance": {
                "gate": "g-1",
                "commit": "393c8063",
                "owner": "georgiedekker",
                "status": "active",
            },
        }
        page = (
            '<dl data-provenance-gate="g-1" data-provenance-commit="393c8063">'
            "<div><dt>Rendered from</dt><dd>393c8063</dd></div></dl>"
            "<h1>Evidence</h1><p>The delivered record and its gate.</p>"
        )
        self.assertEqual(audit_outputs([entry], {"docs/output-o1.html": page}), [])
        # A rendered-SVG artefact is thin by text length; it is an attachment, not a placeholder.
        svg_entry = dict(
            entry,
            id="o-svg",
            path="docs/output-o-svg.html",
            title="T18 — Business capability map — rendered svg",
        )
        svg_page = (
            '<dl data-provenance-gate="g-1" data-provenance-commit="393c8063">'
            "<div><dt>Rendered from</dt><dd>393c8063</dd></div></dl>"
            '<p>Attachments image/svg+xml</p><svg><rect/></svg>'
        )
        self.assertEqual(audit_outputs([svg_entry], {"docs/output-o-svg.html": svg_page}), [])

        negatives = [
            ({**entry, "provenance": {"commit": "393c8063", "owner": "georgiedekker"}}, page, "recorded gate"),
            ({**entry, "provenance": {"gate": "g-1", "owner": "georgiedekker"}}, page, "recorded commit"),
            (
                {**entry, "provenance": {"gate": "g-1", "commit": "  ", "owner": "georgiedekker"}},
                page,
                "recorded commit",
            ),
            (
                {**entry, "provenance": {"gate": "g-1", "commit": "393c8063", "owner": "FR Test"}},
                page,
                "non-real owner",
            ),
            (
                {**entry, "provenance": {"gate": "g-1", "commit": "393c8063", "owner": "conveyor-e2e"}},
                page,
                "non-real owner",
            ),
            ({**entry, "author": "conveyor-e2e"}, page, "test-identity author"),
            (entry, '<p>Gate unrecorded</p>', "unrecorded"),
            (entry, page + "<p>TODO: fill this in</p>", "placeholder marker"),
            (entry, page + "<p>placeholder body</p>", "placeholder marker"),
        ]
        for item, item_page, needle in negatives:
            problems = audit_outputs([item], {"docs/output-o1.html": item_page})
            self.assertTrue(problems, f"{needle}: the negative fixture was accepted")
            self.assertIn(needle, " ".join(problems))

        declared = subprocess.run(
            ["node", str(ROOT / "docs/design/scripts/check-outputs.cjs"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(declared.returncode, 0, declared.stdout + declared.stderr)
        normalizer = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts/normalize-outputs-provenance.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(normalizer.returncode, 0, normalizer.stdout + normalizer.stderr)

        evidence = json.loads(
            (ROOT / "docs/evidence/t18-acceptance/outputs-provenance.json").read_text(
                encoding="utf-8"
            )
        )
        self.assertGreaterEqual(evidence["outputs"], 34)
        self.assertEqual(evidence["issues"], 0)
        self.assertEqual(evidence["outputs_with_issues"], 0)
        self.assertEqual(evidence["with_recorded_gate"], evidence["outputs"])
        self.assertEqual(evidence["with_recorded_commit"], evidence["outputs"])
        self.assertEqual(evidence["with_real_owner"], evidence["outputs"])

        # When the pack is materialised in this checkout, the committed evidence must agree
        # with the live index and its pages.
        index_path = ROOT / "docs" / "design" / "docs" / "outputs.js"
        if index_path.is_file():
            code = re.sub(r"^\s*//.*$", "", index_path.read_text(encoding="utf-8"), flags=re.M)
            at = code.rfind("window.CONVEYOR_OUTPUTS")
            if at >= 0:
                body = code[code.index("=", at) + 1 : code.rfind(";")].strip()
                index = json.loads(body)
                entries = [o for o in index["outputs"] if o.get("project_id") == T18]
                pages = {
                    o["path"]: (ROOT / "docs/design" / o["path"]).read_text(encoding="utf-8")
                    for o in entries
                    if (ROOT / "docs/design" / o["path"]).is_file()
                }
                self.assertEqual(audit_outputs(entries, pages), [])
                self.assertEqual(
                    sorted(o["id"] for o in entries),
                    sorted(r["id"] for r in evidence["records"]),
                )


def status_matches_truth(
    status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool
) -> tuple[bool, str]:
    """T18's status rule: closed only when P1 and P2 pass; otherwise open with gaps recorded."""
    if status == "closed":
        if p1_pass and p2_pass:
            return True, "closed with P1 and P2 passing"
        return False, "closed while P1 or P2 is not proved"
    if status == "active":
        if p1_pass and p2_pass:
            return True, "active with P1 and P2 passing"
        if gaps_recorded:
            return True, "active with the remaining gaps recorded"
        return False, "active while P1 or P2 fails but no gaps are recorded"
    return False, f"unexpected status {status!r}"


class T183StatusTruth(unittest.TestCase):
    # @verify=T18.3 — the live status is corrected to the measured state
    def test_status_is_closed_only_when_p1_and_p2_pass(self) -> None:
        self.assertTrue(status_matches_truth("closed", True, True, False)[0])
        self.assertTrue(status_matches_truth("active", False, True, True)[0])
        self.assertTrue(status_matches_truth("active", True, False, True)[0])
        self.assertTrue(status_matches_truth("active", True, True, False)[0])
        self.assertFalse(status_matches_truth("closed", False, True, True)[0])
        self.assertFalse(status_matches_truth("closed", True, False, True)[0])
        self.assertFalse(status_matches_truth("closed", False, False, True)[0])
        self.assertFalse(status_matches_truth("active", False, True, False)[0])
        self.assertFalse(status_matches_truth("active", True, False, False)[0])

        capability = load_capability()
        p1_gaps = capability.audit(ROOT)
        p2_evidence = json.loads(
            (ROOT / "docs/evidence/t18-acceptance/outputs-provenance.json").read_text(
                encoding="utf-8"
            )
        )
        p2_pass = p2_evidence["issues"] == 0
        readback = json.loads(
            (ROOT / "docs/evidence/t18-acceptance/readback/projects-get.json").read_text(
                encoding="utf-8"
            )
        )
        project = readback["project"]
        meta = project.get("meta") or {}
        gaps_recorded = all(
            isinstance(meta.get(key), str) and meta[key].strip()
            for key in ("reopen_reason", "reopen_cost", "reopen_scope")
        )
        ok, reason = status_matches_truth(
            project.get("status"), not p1_gaps, p2_pass, gaps_recorded
        )
        self.assertTrue(ok, reason)
        self.assertEqual(project.get("key"), "T18")
        if p1_gaps:
            self.assertEqual(project.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertIn("not discharged", meta.get("reopen_reason", "") + meta.get("reopen_cost", ""))
            manifest = tomllib.loads(
                (ROOT / "acceptance" / "programme" / "T18.toml").read_text(encoding="utf-8")
            )
            expected = next(c["status"] for c in manifest["check"] if c.get("id") == "T18-project")
            self.assertEqual(project.get("status"), expected)
        receipt_path = ROOT / "docs/evidence/t18-acceptance/receipt-fresh.json"
        if receipt_path.is_file():
            receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
            checks = {c.get("id"): c for c in receipt.get("checks", [])}
            self.assertEqual(checks["T18-review"]["result"], "pass")
            self.assertEqual(checks["T18-project"]["result"], "pass")
            # The committed receipt is the retained 2026-12-16 fresh-snapshot verification. It
            # records the capability result at that snapshot, so require its own internal
            # consistency (pass iff exit 0) rather than coupling the historical snapshot to the
            # current audit, which now also measures the new T18 surfaces and unit harnesses.
            capability_check = checks["T18-capability"]
            self.assertEqual(
                capability_check["result"],
                "pass" if capability_check.get("exit") == 0 else "fail",
            )


if __name__ == "__main__":
    unittest.main(verbosity=2)
