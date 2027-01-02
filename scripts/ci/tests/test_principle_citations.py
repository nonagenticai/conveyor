#!/usr/bin/env python3
"""Retired principle ids: the live check (#3120), the repository lint (#3146) and the realization
paths of the catalogue (#3161).

No network and no database. The live check reads a small published pack that the test writes.

Run: python3 -I scripts/ci/tests/test_principle_citations.py
"""

from __future__ import annotations

import contextlib
import copy
import hashlib
import importlib.util
import io
import json
import subprocess
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LIVE = ROOT / "scripts/ci/p_series_live_check.py"
LINKS = ROOT / "docs/evidence/architecture-links"
PHASES = ROOT / "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASE-ARTEFACTS.json"


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


live = load("p_series_live_check", LIVE)
lint = load("check_principles", ROOT / "scripts/ci/check-principles.py")


def p(number: int) -> str:
    """A retired id, assembled so that this file itself cites none."""
    return "P" + str(number)


SPAN = f"{p(1)}–{p(11)}"


def read_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def found(text: str, *, kind="document", title="Design", exclusions=(), superseded=()) -> list[str]:
    """The retired ids that the live check finds in one row."""
    row = {"kind": kind, "id": "d1", "project": "A", "title": title, "text": text}
    return [ids for ids, _ in live.citations(row, list(exclusions), superseded)]


class LiveCitationRules(unittest.TestCase):
    """What the live check calls a citation. @verify=ARCHPK.100"""

    def test_the_forms_that_the_first_check_missed(self):
        principles = (
            f"## 2. Data principles\n\n- **{p(1)} — One record database.** Text.\n"
            f"- **{p(2)} — Tenant isolation.** Text.\n\n## 3. Tables\n\nPart {p(3)} follows."
        )
        self.assertEqual(found(principles), [p(1), p(2)])
        prose = f"The design fixes four data principles. {p(1)} makes one user. {p(3)} makes ids."
        self.assertEqual(found(prose), [p(1), p(3)])
        entry = f"- **B1 Auditable decisions / {p(4)}** - text B1→{p(5)}"
        self.assertEqual(found(entry, title="Principle derivation"), [p(4), p(5)])
        self.assertEqual(found(entry), [], "the title decides, not the form")
        self.assertEqual(found(f"never merges ({p(4)}); no second store ({p(1)})"), [p(4), p(1)])
        self.assertEqual(found(f"rows, gates and evidence (D31, {p(6)}; §8)."), [p(6)])
        self.assertEqual(found("the outbox rule (" + "DP" + "-4)"), ["DP" + "-4"])
        name = f"{p(4)} Publication is a decision"
        self.assertEqual(found(name, kind="model principle"), [p(4)])
        self.assertEqual(found(name, kind="model capability"), [])

    def test_the_forms_that_it_already_found(self):
        everything = ", ".join(p(n) for n in range(1, 12))
        for text, ids in (
            (f"SPEC §3 ({SPAN})", everything),
            (f"\\u00a73 {SPAN}".replace("–", "\\u2013"), everything),
            (f"{p(4)} executor never approves", p(4)),
            (f"{p(10)}: no speculative aggregate", p(10)),
            (f"Principles applied: {p(1)} one record", p(1)),
            (f"(per {p(8)})", p(8)),
            (f"stored twice ({p(1)}, {p(10)})", f"{p(1)}, {p(10)}"),
            (f"| tenant rows | {p(1)}, §10.1 |", p(1)),
            (f"not defended ({p(10)}, D40)", p(10)),
            (f"cannot transition a card ({p(2)}).", p(2)),
            (f"{p(4)} holds", p(4)),
            (f"an asset that no procedure uses is retired ({p(10)})", p(10)),
        ):
            with self.subTest(text=text):
                self.assertEqual(found(text), [ids])

    def test_priorities_and_plan_parts_are_no_citations(self):
        for text in (
            f"scenario {p(4)}.1 passes",
            f"severity ({p(1)})",
            f"parts ({p(1)}–{p(3)})",
            f"§3.2 {p(4)} part",
            f"half of {p(7)}",
            f"a card, then ({p(1)})",
            f"**Principles applied.** none\n\nParts {p(1)} and {p(2)} follow.",
            "AP-04",
        ):
            with self.subTest(text=text):
                self.assertEqual(found(text), [])
        row = {"kind": "document", "title": "Design", "text": f"half of {p(7)}"}
        self.assertEqual(live.mentions(row), [f"half of {p(7)}"], "but --mentions prints them")

    def test_a_text_may_say_that_an_id_is_retired(self):
        self.assertEqual(found(f"AP-03 replaces the retired SPEC §3 {p(4)} citation"), [])
        self.assertEqual(found(f"re-versioned from SPEC_V2 §3 {SPAN} to AP-01–AP-11"), [])

    def test_only_an_unchanged_quotation_of_a_superseded_contract_is_history(self):
        words = f"the model and its invariants (SPEC_V2 §3 {SPAN}) as first approved"
        old = [{"id": "contract-1", "body": {"scope": words}}]
        quote = f'{{"id": "contract-1", "scope": {json.dumps(words)}}}'
        self.assertEqual(found(quote, superseded=old), [])
        self.assertEqual(len(found(quote)), 1, "a live contract is no history")
        self.assertEqual(len(found(quote.replace("contract-1", "x"), superseded=old)), 1)
        self.assertEqual(len(found(quote.replace("as first", "as last"), superseded=old)), 1)
        beside = f"{quote}\n\nThe author never merges ({p(4)})."
        self.assertEqual(found(beside, superseded=old), [p(4)])

    def test_an_exclusion_covers_only_its_own_text(self):
        text = f"never merges ({p(4)}). It refuses ({p(8)})."
        skip = [{"row": "d1", "text": f"never merges ({p(4)})", "reason": "test"}]
        self.assertEqual(found(text, exclusions=skip), [p(8)])
        self.assertEqual(found(text, exclusions=[{**skip[0], "row": "d2"}]), [p(4), p(8)])


class NewLiveCitation(unittest.TestCase):
    """The whole check, run on a published pack: a new citation makes it fail. @verify=ARCHPK.101"""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.design = Path(folder.name)
        for name in ("data", "docs"):
            (self.design / name).mkdir()
        reports = read_json(ROOT / live.REPORTS)["reports"]
        self.issues = {
            str(r["opened_issue"]): {"state": "CLOSED", "body": r["review_id"]} for r in reports
        }
        self.projects = [{"id": r["project_id"], "key": r["project"]} for r in reports]
        self.record = {
            "contracts": [
                self.contract(r["contract_id"], r["project_id"], "live", {"scope": "AP-01"})
                for r in reports
            ],
            "compliance_reviews": [
                {
                    "id": r["review_id"],
                    "project_id": r["project_id"],
                    "contract_id": r["contract_id"],
                    "findings": [{"severity": p(1)}],
                }
                for r in reports
            ],
            "artifacts": [self.artefact("approved", "AP-04 holds")],
        }
        self.page = "<p>The executor never approves its own work (AP-03).</p>"

    @staticmethod
    def contract(identifier: str, project: str, status: str, body: dict) -> dict:
        row = {"id": identifier, "project_id": project, "status": status}
        return {**row, "title": "Contract", "body": body}

    def artefact(self, status: str, reason: str) -> dict:
        row = {"id": "artefact-1", "project_id": self.projects[0]["id"], "status": status}
        row |= {"title": "Options", "purpose": "", "scope": "", "change_initiative": ""}
        return {**row, "entries": [{"axis_a": "O-1", "axis_b": "", "value": {"reason": reason}}]}

    def run_check(self) -> tuple[int, str]:
        outputs = [
            {
                "id": "page-1",
                "title": "Design",
                "project_id": self.projects[0]["id"],
                "path": "docs/output-page-1.html",
            }
        ]
        files = {
            "data/architecture.json": json.dumps(self.record),
            "data/programme.json": json.dumps({"projects": self.projects}),
            "docs/outputs.js": f"window.OUTPUTS = {json.dumps({'outputs': outputs})};",
            "docs/output-page-1.html": f'<main class="doc-body">{self.page}</main>',
            "issues.json": json.dumps(self.issues),
        }
        for name, text in files.items():
            (self.design / name).write_text(text, encoding="utf-8")
        command = [sys.executable, "-I", str(LIVE), "--pack", str(self.design)]
        command += ["--issues", str(self.design / "issues.json")]
        done = subprocess.run(command, capture_output=True, text=True, timeout=120)
        return done.returncode, done.stdout + done.stderr

    def assert_refused(self, *needles: str):
        code, said = self.run_check()
        self.assertEqual(code, 1, said)
        for needle in needles:
            self.assertIn(needle, said)

    def test_a_corrected_record_passes(self):
        code, said = self.run_check()
        self.assertEqual(code, 0, said)

    def test_a_new_citation_on_a_published_page_fails(self):
        self.page = f"<h2>Principles</h2><ul><li>{p(2)} — a new text</li></ul>"
        self.assert_refused("document page-1", f"cites {p(2)}:")

    def test_a_new_citation_in_a_table_cell_fails(self):
        self.page = f"<table><tr><td>one store</td><td>{p(1)}, §10.1</td></tr></table>"
        self.assert_refused("document page-1", f"cites {p(1)}:")

    def test_a_new_citation_in_a_review_fails(self):
        finding = {"note": f"deviates from SPEC_V2 §3 {p(4)}"}
        self.record["compliance_reviews"][0]["findings"].append(finding)
        self.assert_refused("review " + self.record["compliance_reviews"][0]["id"])

    def test_a_new_citation_in_a_live_contract_fails(self):
        self.record["contracts"][0]["body"] = {"scope": f"principles {SPAN}"}
        self.assert_refused("contract " + self.record["contracts"][0]["id"])

    def test_a_new_citation_in_an_approved_artefact_fails(self):
        self.record["artifacts"] = [self.artefact("approved", f"{p(1)} one record per fact")]
        self.assert_refused("artefact artefact-1")
        self.record["artifacts"] = [self.artefact("superseded", f"{p(1)} one record per fact")]
        self.assertEqual(self.run_check()[0], 0, "a superseded artefact keeps its words")

    def test_an_empty_record_is_no_success(self):
        self.record["compliance_reviews"] = []
        self.assert_refused("0 live reviews were read")


class ReportsOfTheReviews(unittest.TestCase):
    """Every reviewed record that cited a retired id keeps its report and its issue (#3120)."""

    def problems(self, change=None, files=("a.md",), carried=None) -> list[str]:
        report = {"project": "A", "review_id": "rev-a", "report": "a.md", "opened_issue": 1}
        report |= {"stale_namespace": "spec_v2_s3", "stale_ids": [p(4)]}
        report["replacements"] = {p(4): "AP-03"}
        review = {"id": "rev-a", "project": "A", "contract_status": "live"}
        row = {"kind": "document", "id": "d1", "project": "A", "title": "Design"}
        data = {
            "live": {"reviews": [review], "rows": [{**row, "text": "AP-03"}]},
            "reports": {"reports": [report]},
            "issues": {"1": {"state": "CLOSED", "body": "review rev-a"}},
        }
        if change:
            change(data)
        crosswalk = {"spec_v2_s3": {p(4): "AP-03"}}
        arguments = (data["live"], data["reports"], crosswalk, data["issues"], [])
        return live.problems(*arguments, lambda path: path in files, carried)

    def assert_problem(self, needle: str, *arguments, **options):
        said = self.problems(*arguments, **options)
        self.assertTrue(any(needle in line for line in said), said)

    def test_each_missing_part_is_named(self):
        self.assertEqual(self.problems(), [])
        self.assert_problem("is missing", files=())
        self.assert_problem("does not exist live", lambda d: d["live"]["reviews"][0].update(id="x"))
        self.assert_problem("could not be read", lambda d: d["issues"].clear())
        self.assert_problem("does not name review", lambda d: d["issues"]["1"].update(body="other"))
        wrong = {p(4): "AP-09"}
        self.assert_problem(
            "no matching replacement",
            lambda d: d["reports"]["reports"][0].update(replacements=wrong),
        )

    def test_an_open_issue_carries_its_citations_and_a_closed_one_does_not(self):
        def cite(data):
            data["live"]["rows"][0]["text"] = f"never merges ({p(4)})."

        def reopen(data):
            cite(data)
            data["issues"]["1"]["state"] = "OPEN"

        self.assert_problem("issue #1 is closed but this text is not corrected", cite)
        carried: list = []
        self.assertEqual(self.problems(reopen, carried=carried), [])
        self.assertEqual(carried, [("A", 1)])


class RepositoryCitationLint(unittest.TestCase):
    """The lint of the repository's own text. @verify=ARCHPK.102"""

    def lint(self, path: str, text: str) -> list[str]:
        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / path
            file.parent.mkdir(parents=True)
            file.write_text(text, encoding="utf-8")
            problems: list[str] = []
            self.assertGreaterEqual(lint.check_citations(Path(folder), problems), 0)
            return problems

    def test_the_repository_cites_no_retired_id(self):
        out, err = io.StringIO(), io.StringIO()
        with (
            contextlib.redirect_stdout(out),
            contextlib.redirect_stderr(err),
            unittest.mock.patch.object(sys, "argv", ["check-principles.py", "--root", str(ROOT)]),
        ):
            code = lint.main()
        self.assertEqual(code, 0, err.getvalue())

    def test_a_retired_citation_is_refused_with_its_place(self):
        for cited in (
            f"SPEC_V2 §3 {p(4)}",
            f"PF-1 v4 {p(9)}",
            f"principle {p(1)}",
            "DP" + "-7",
            "P" + "-03",
        ):
            with self.subTest(cited=cited):
                said = self.lint("docs/plans/new.md", f"# Plan\n\nThis follows {cited}.\n")
                self.assertEqual(len(said), 1, said)
                self.assertTrue(said[0].startswith("docs/plans/new.md:3: legacy principle"), said)

    def test_an_id_that_the_catalogue_does_not_hold_is_refused(self):
        said = self.lint("docs/plans/new.md", "This follows principle " + "AP" + "-34.\n")
        self.assertEqual(len(said), 1, said)
        self.assertIn("unresolved citation", said[0])

    def test_other_text_passes(self):
        for path, text in (
            ("docs/plans/new.md", "This follows AP-03 and AP-33.\n"),
            ("docs/plans/new.md", f"Severity {p(1)}; part {p(4)}.2 is open.\n"),
            ("docs/evidence/old.md", f"SPEC_V2 §3 {p(4)}\n"),
        ):
            with self.subTest(path=path, text=text):
                self.assertEqual(self.lint(path, text), [])


class RealizationPaths(unittest.TestCase):
    """Every path that realizes a principle exists, in every copy. @verify=ARCHPK.103"""

    @classmethod
    def setUpClass(cls):
        cls.catalogue = read_json(ROOT / lint.SNAPSHOT)

    def test_every_path_exists_and_the_hashes_hold(self):
        problems: list[str] = []
        lint.check_snapshot(ROOT, problems)
        self.assertEqual(problems, [])

    def test_one_missing_path_is_refused_by_name(self):
        broken = copy.deepcopy(self.catalogue)
        gone = "scripts/no-such-file.py"
        broken["entries"][15]["realization"][-1]["evidence"] = gone
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for entry in self.catalogue["entries"]:
                for item in entry["realization"]:
                    (root / item["evidence"]).parent.mkdir(parents=True, exist_ok=True)
                    (root / item["evidence"]).touch()
            file = root / lint.SNAPSHOT
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(json.dumps(broken), encoding="utf-8")
            problems: list[str] = []
            lint.check_snapshot(root, problems)
        missing = [line for line in problems if "does not exist" in line]
        self.assertEqual(len(missing), 1, problems)
        self.assertIn(f"AP-16 realization evidence '{gone}'", missing[0])

    def test_the_delivered_phase_artefact_names_the_same_paths(self):
        artefacts = read_json(PHASES)["phase_preliminary"]["artefacts"]
        [delivered] = [a for a in artefacts if a["artifact_type_key"] == "principle_realization"]
        self.assertEqual(
            {e["axis_a"]: e["value"]["realization"] for e in delivered["entries"]},
            {e["id"]: e["realization"] for e in self.catalogue["entries"]},
        )

    def test_the_successor_page_and_its_records_follow_the_catalogue(self):
        folder = ROOT / "docs/architecture/principles"
        page = folder / "successor-page.v5.md"
        text = page.read_text(encoding="utf-8")
        for entry in self.catalogue["entries"]:
            for item in entry["realization"]:
                self.assertIn(f"  - `{item['evidence']}` — {item['note']}", text, entry["id"])
        snapshot = self.catalogue["snapshot_sha256"]
        self.assertIn(snapshot, text)
        record = read_json(folder / "successor-page.v5.json")
        self.assertEqual(record["body_sha256"], sha256(page))
        self.assertEqual(record["body_bytes"], page.stat().st_size)
        for name, needles in (
            ("principles-v5-page-successor.prepared.json", (snapshot, sha256(page))),
            ("principles-v5-reissue.md", (snapshot,)),
            ("principles-v5-reissue.measure.json", (snapshot,)),
        ):
            for needle in needles:
                self.assertIn(needle, (LINKS / name).read_text(encoding="utf-8"), name)


if __name__ == "__main__":
    unittest.main()
