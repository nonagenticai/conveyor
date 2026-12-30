#!/usr/bin/env python3
"""Tests of scripts/ci/scenario_attest_main.py and of the all-issues PR check (#4598).

One class per scenario; `scenario_attest_main.sh ATMAIN.<n>` runs `ATMAIN_<n>`. Offline: GitHub is
a stub that serves real zip files, and the repository under test is a small throwaway tree.
"""

from __future__ import annotations

import copy
import hashlib
import io
import json
import re
import subprocess
import sys
import tempfile
import textwrap
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import scenario_attest_main as main  # noqa: E402

COMMIT = "a" * 40
REPO = "acme/conveyor"
RUST = "crates/demo/tests/board.rs"

FILES = {
    "crates/demo/Cargo.toml": """
        [package]
        name = "acme-demo"
        [[test]]
        name = "integration"
        path = "tests/all.rs"
        """,
    "crates/demo/tests/all.rs": """
        // mod commented_out;
        #[path = "board.rs"]
        mod board;
        mod support;
        """,
    "crates/demo/tests/support/mod.rs": """
        const SETUP: &str = include_str!("setup.sql");
        pub fn database() -> &'static str { SETUP }
        pub fn source() -> String { std::fs::read_to_string("src/lib.rs").unwrap() }
        """,
    RUST: """
        #[test]
        fn moves_a_card() { let brace = "}"; assert_eq!(1, 1); /* read_to_string */ }
        #[test]
        fn uses_the_database() { support::database(); }
        #[test]
        fn greps_the_source() { helper(); }
        fn helper() { assert!(support::source().contains("fn")); }
        #[test]
        fn never_ran() { assert!(support::database().is_empty()); }
        #[test]
        fn only_prints() { println!("ok: {}", "R.1"); eprintln!("ok: R.1"); }
        """,
    "crates/demo/tests/support/setup.sql": "CREATE ROLE demo;",
    main.PLAN_FILE: json.dumps({"wbs_nodes": [{"id": "7a8724d2-b452-567d-8cd7-39facf777633"}]}),
    "crates/demo/src/lib.rs": "",
    "apps/web/e2e/board.spec.ts": 'import { test } from "@playwright/test";',
    "apps/web/e2e/reader.spec.ts": 'import { readFileSync } from "node:fs";',
    "scripts/ci/tests/test_rule.py": """
        import os, unittest
        class Rule(unittest.TestCase):
            def test_a_good_record_passes(self): self.assertTrue(True)
            def test_a_bad_record_is_refused(self): self.assertNotIn("GH_TOKEN", os.environ)
        class Broken(unittest.TestCase):
            def test_one(self): pass
            def test_two(self): self.fail("no")
        class Skipped(unittest.TestCase):
            @unittest.skip("later")
            def test_one(self): pass
        class Expected(unittest.TestCase):
            @unittest.expectedFailure
            def test_one(self): self.fail("known")
        class Empty(unittest.TestCase):
            pass
        class Partial(unittest.TestCase):
            def test_one(self):
                with self.subTest("a"): self.fail("no")
        """,
    "scripts/ci/tests/feature.sh": """
        case "$1" in
          H.1) echo "ok: H.1 it works" ;;
          H.2) echo "ok: H.2"; exit 1 ;;
          H.3) echo "ok: H.30" ;;
          H.4) echo "ok: H.4"; echo "FAIL: H.4 second half" ;;
        esac
        """,
    "scripts/ci/tests/greps.sh": 'grep -q "fn moves" crates/demo/tests/board.rs && echo "ok: X"',
}
SETUP = "crates/demo/tests/support/mod.rs::SETUP"
SETUP_SQL = "crates/demo/tests/support/setup.sql"
REVIEW = {
    SETUP: {"reason": "database setup", "reads": SETUP_SQL},
    **{f"scripts/ci/tests/feature.sh::H.{n}": {"reason": "runs it"} for n in range(1, 5)},
    **{
        f"scripts/ci/tests/test_rule.py::{name}": {"reason": "runs the rule"}
        for name in ("Rule", "Rule.test_a_good_record_passes", "Broken", "Skipped", "Expected",
                     "Empty", "Partial")
    },
}


def case(name: str, inner: str = "", classname: str = "acme-demo::integration") -> str:
    return f'<testcase classname="{classname}" name="{name}">{inner}</testcase>'


def zipped(xml: str, names: tuple[str, ...] = ("junit.xml",)) -> bytes:
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as archive:
        for name in names:
            archive.writestr(name, xml)
    return out.getvalue()


class Stub:
    """GitHub as this producer sees it: two workflows, their runs and their artifacts."""

    def __init__(self, rust: str, web: str | None = None):
        self.facts = {"id": 7, "full_name": REPO, "default_branch": "main"}
        self.runs = {"ci-public.yml": [self.run(100, main.CI_WORKFLOW)], "web.yml": []}
        self.files: dict[int, list[dict]] = {100: []}
        self.blobs: dict[int, bytes] = {}
        self.later: dict | None = None
        self.put(100, 1, "junit-1", zipped(f"<testsuites>{rust}</testsuites>"))
        if web is not None:
            self.runs["web.yml"] = [self.run(200, main.WEB_WORKFLOW)]
            self.put(200, 2, f"web-junit-{COMMIT}", zipped(f"<testsuites>{web}</testsuites>"))

    @staticmethod
    def run(number: int, path: str) -> dict:
        return {
            "id": number, "path": path, "event": "merge_group", "head_sha": COMMIT,
            "head_branch": "gh-readonly-queue/main/pr-1-abc", "status": "completed",
            "conclusion": "success", "run_attempt": 1,
            "repository": {"id": 7}, "head_repository": {"id": 7},
        }

    def put(self, run: int, number: int, name: str, raw: bytes) -> None:
        self.blobs[number] = raw
        self.files.setdefault(run, []).append(
            {
                "id": number, "name": name, "expired": False, "size_in_bytes": len(raw),
                "digest": "sha256:" + hashlib.sha256(raw).hexdigest(),
                "workflow_run": {"id": run, "head_sha": COMMIT},
            }
        )

    def json(self, path: str) -> dict:
        if path == "":
            return self.facts
        found = re.match(r"/actions/workflows/([\w.-]+)/runs\?", path)
        if found:
            return {"workflow_runs": copy.deepcopy(self.runs[found.group(1)])}
        found = re.match(r"/actions/runs/(\d+)/artifacts\?per_page=100&page=(\d+)", path)
        if found:
            page = int(found.group(2))
            return {"artifacts": self.files[int(found.group(1))][(page - 1) * 100 : page * 100]}
        number = int(path.rsplit("/", 1)[-1])
        if self.later and number == 100:
            return self.later
        return next(run for runs in self.runs.values() for run in runs if run["id"] == number)

    def bytes(self, path: str) -> bytes:
        return self.blobs[int(path.split("/")[-2])]


class Case(unittest.TestCase):
    def setUp(self) -> None:
        holder = tempfile.TemporaryDirectory()
        self.addCleanup(holder.cleanup)
        self.root = Path(holder.name).resolve()
        for name, text in FILES.items():
            self.write(name, textwrap.dedent(text).strip() + "\n")
        self.review(REVIEW)

    def write(self, name: str, text: str) -> None:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        for cached in (main.rust_items, main.modules, main.test_sources, main._modules_named):
            cached.cache_clear()

    def entry(self, key: str, given: dict) -> dict:
        """A complete entry: `given` over today's hash of the file it approves."""
        file = self.root / given.get("reads", key.partition("::")[0])
        digest = hashlib.sha256(file.read_bytes()).hexdigest() if file.is_file() else "0" * 64
        return {"sha256": digest, "reviewed_by": "A reviewer", "reviewed_at": "2026-12-30", **given}

    def review(self, tests: dict, exact: bool = False) -> None:
        if not exact:
            tests = {key: self.entry(key, given) for key, given in tests.items()}
        self.write(main.REVIEW_FILE, json.dumps({"schema": main.REVIEW_SCHEMA, "tests": tests}))

    def manifest(self, rows: dict[str, str], key: str = "DEMO", **extra: str) -> None:
        text = f'[project]\nkey = "{key}"\n'
        for identifier, test in rows.items():
            text += f'[[scenario]]\nid = "{identifier}"\ndescription = "d"\n'
            text += f'test = "{test}"\n' if test else ""
            text += f'command = "{extra["command"]}"\n' if "command" in extra else ""
            text += f'wp = {extra["wp"]}\n' if "wp" in extra else ""
        self.write(f"{main.MANIFEST_DIR}/{key}.toml", text)

    def build(self, api) -> dict[str, dict]:
        self.record = main.build(api, self.root, REPO, COMMIT, {"run_id": 1})
        self.assertEqual(main.problems(self.record), [])
        return {row["id"]: row for row in self.record["scenarios"]}

    def assertRefused(self, row: dict, kind: str, words: str) -> None:
        self.assertFalse(row["passed"], row)
        self.assertEqual(row["evidence_class"], kind, row)
        self.assertIn(words, row["detail"])


class ATMAIN_1(Case):
    """A test that ran and passed is recorded as executed."""

    def test_rust_browser_python_and_script(self) -> None:
        self.manifest(
            {
                "R.1": f"{RUST}::moves_a_card",
                "R.2": f"{RUST}::uses_the_database",
                "W.1": "apps/web/e2e/board.spec.ts::@verify=W.1",
                "P.1": "scripts/ci/tests/test_rule.py::Rule",
                "P.2": "scripts/ci/tests/test_rule.py::Rule.test_a_good_record_passes",
                "H.1": "scripts/ci/tests/feature.sh::H.1",
            }
        )
        api = Stub(
            case("board::moves_a_card") + case("board::uses_the_database"),
            case("@verify=W.10 other", classname="board.spec.ts")
            + case("lanes › @verify=W.1 a card moves", classname="board.spec.ts"),
        )
        rows = self.build(api)
        for row in rows.values():
            self.assertTrue(row["passed"], row)
            self.assertEqual(row["evidence_class"], "executed")
            self.assertEqual(row["project"], "DEMO")
        self.assertIn("board::moves_a_card", rows["R.1"]["detail"])
        self.assertIn("test_a_bad_record_is_refused", rows["P.1"]["detail"])
        self.assertNotIn("test_a_bad_record_is_refused", rows["P.2"]["detail"])
        self.assertEqual(self.record["commit"], COMMIT)
        self.assertEqual(
            [(s["run_id"], s["run_attempt"]) for s in self.record["sources"]], [(100, 1), (200, 1)]
        )
        self.assertTrue(self.record["sources"][0]["artifacts"][0]["digest"].startswith("sha256:"))

    def test_a_unit_test_and_a_separate_binary_resolve_exactly(self) -> None:
        self.write("crates/demo/src/lane/order.rs", "mod tests { fn sorts() {} }")
        self.assertEqual(
            main.rust_target(self.root, "crates/demo/src/lane/order.rs", "tests::sorts")[1:],
            ("acme-demo", "lane::order::tests::sorts"),
        )
        toml = (self.root / "crates/demo/Cargo.toml").read_text()
        self.write("crates/demo/Cargo.toml", toml + '[[test]]\nname = "solo"\npath = "tests/solo.rs"\n')
        self.write("crates/demo/tests/solo.rs", "fn alone() {}")
        self.assertEqual(
            main.rust_target(self.root, "crates/demo/tests/solo.rs", "alone")[1:],
            ("acme-demo::solo", "alone"),
        )


class ATMAIN_2(Case):
    """Only the successful merge-queue run of the same commit is read."""

    def setUp(self) -> None:
        super().setUp()
        self.manifest({"R.1": f"{RUST}::moves_a_card"})
        self.api = Stub(case("board::moves_a_card"))

    def test_a_run_that_did_not_succeed_gives_no_record(self) -> None:
        for change in (
            {"conclusion": "failure"}, {"conclusion": "cancelled"}, {"conclusion": None},
            {"status": "in_progress", "conclusion": None},
        ):
            self.api.runs["ci-public.yml"] = [{**Stub.run(100, main.CI_WORKFLOW), **change}]
            with self.subTest(change), self.assertRaises(main.NoRecord):
                self.build(self.api)
        self.api.runs["ci-public.yml"] = []
        with self.assertRaises(main.NoRecord):
            self.build(self.api)

    def test_one_failed_run_beside_a_green_one_gives_no_record(self) -> None:
        self.api.runs["ci-public.yml"].append(
            {**Stub.run(101, main.CI_WORKFLOW), "conclusion": "failure"}
        )
        with self.assertRaises(main.NoRecord):
            self.build(self.api)

    def test_a_run_of_something_else_is_refused(self) -> None:
        for change in (
            {"head_sha": "b" * 40}, {"event": "pull_request"}, {"event": "workflow_dispatch"},
            {"path": ".github/workflows/other.yml"}, {"repository": {"id": 8}},
            {"head_repository": {"id": 8}}, {"head_branch": "issue/1-x"},
        ):
            self.api.runs["ci-public.yml"] = [{**Stub.run(100, main.CI_WORKFLOW), **change}]
            with self.subTest(change), self.assertRaises(main.Refused):
                self.build(self.api)

    def test_a_rerun_during_the_read_is_refused(self) -> None:
        for change in ({"run_attempt": 2}, {"conclusion": "failure"}):
            self.api.later = {**Stub.run(100, main.CI_WORKFLOW), **change}
            with self.subTest(change), self.assertRaises(main.Refused):
                self.build(self.api)

    def test_a_record_is_written_only_on_a_push_to_main(self) -> None:
        out = self.root / "record.json"
        for env in (
            {"GITHUB_EVENT_NAME": "pull_request", "GITHUB_REF": "refs/heads/main"},
            {"GITHUB_EVENT_NAME": "push", "GITHUB_REF": "refs/heads/issue/1-x"},
            {},
        ):
            done = subprocess.run(
                [sys.executable, str(ROOT / "scripts/ci/scenario_attest_main.py"), "--repo", REPO,
                 "--commit", COMMIT, "--root", str(self.root), "--out", str(out)],
                env={"PATH": "/usr/bin:/bin", **env}, capture_output=True, text=True, check=False,
            )
            with self.subTest(env):
                self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
                self.assertIn("only by the workflow run of a push to main", done.stdout)
                self.assertFalse(out.exists())

    def test_a_checkout_at_another_commit_writes_no_record(self) -> None:
        out = self.root / "record.json"
        git = ["git", "-C", str(self.root), "-c", "user.name=t", "-c", "user.email=t@example.invalid",
               "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"]
        subprocess.run([*git, "init", "-q"], check=True)
        subprocess.run([*git, "commit", "-q", "--allow-empty", "-m", "x"], check=True)
        head = subprocess.run([*git, "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
        for commit, pushed in ((COMMIT, COMMIT), (head, COMMIT), (COMMIT, head)):
            done = subprocess.run(
                [sys.executable, str(ROOT / "scripts/ci/scenario_attest_main.py"), "--repo", REPO,
                 "--commit", commit, "--root", str(self.root), "--out", str(out)],
                env={"PATH": "/usr/bin:/bin", "GITHUB_EVENT_NAME": "push",
                     "GITHUB_REF": "refs/heads/main", "GITHUB_SHA": pushed},
                capture_output=True, text=True, check=False,
            )
            with self.subTest(commit=commit, pushed=pushed):
                self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
                self.assertIn("not at the pushed commit", done.stdout)
                self.assertFalse(out.exists())


class ATMAIN_3(Case):
    """Missing, expired or altered results write no record."""

    def setUp(self) -> None:
        super().setUp()
        self.manifest({"R.1": f"{RUST}::moves_a_card"})
        self.api = Stub(case("board::moves_a_card"))

    def test_skipped_shards_write_no_record(self) -> None:
        self.api.files[100] = []
        with self.assertRaises(main.NoRecord):
            self.build(self.api)

    def test_damaged_files_are_refused(self) -> None:
        good = self.api.files[100][0]
        for change in (
            {"expired": True}, {"expired": None}, {"digest": "sha256:" + "0" * 64},
            {"digest": None}, {"size_in_bytes": main.MAX_ZIP + 1},
            {"workflow_run": {"id": 9, "head_sha": COMMIT}},
            {"workflow_run": {"id": 100, "head_sha": "b" * 40}},
        ):
            self.api.files[100] = [{**good, **change}]
            with self.subTest(change), self.assertRaises(main.Refused):
                self.build(self.api)

    def test_a_hostile_archive_is_refused(self) -> None:
        for raw in (
            b"not a zip", zipped("<a/>", ("a.xml", "b.xml")), zipped("<a/>", ("run.sh",)),
            zipped("<unclosed>"), zipped('<!DOCTYPE a [<!ENTITY b "c">]><a/>'),
        ):
            self.api.files[100] = []
            self.api.put(100, 1, "junit-1", raw)
            with self.subTest(raw[:12]), self.assertRaises(main.Refused):
                self.build(self.api)

    def test_the_newest_upload_of_a_rerun_is_read(self) -> None:
        self.api.put(100, 5, "junit-1", zipped(case("board::moves_a_card", "<failure/>")))
        self.assertFalse(self.build(self.api)["R.1"]["passed"])


class ATMAIN_4(Case):
    """A test that did not cleanly pass is not a pass."""

    def test_rust_results(self) -> None:
        self.manifest({"R.1": f"{RUST}::moves_a_card"})
        for inner, kind in (
            ("<skipped/>", "not-run"), ("<failure/>", "executed"), ("<error/>", "executed"),
            ("<flakyFailure/>", "executed"), ("<rerunFailure/><failure/>", "executed"),
        ):
            with self.subTest(inner):
                row = self.build(Stub(case("board::moves_a_card", inner)))["R.1"]
                self.assertRefused(row, kind, "moves_a_card")

    def test_a_filtered_test_did_not_run(self) -> None:
        self.manifest({"R.1": f"{RUST}::never_ran"})
        row = self.build(Stub(case("board::moves_a_card")))["R.1"]
        self.assertRefused(row, "not-run", "did not run")

    def test_browser_results(self) -> None:
        self.manifest({"W.1": "apps/web/e2e/board.spec.ts::@verify=W.1"})
        rust = case("board::moves_a_card")
        self.assertRefused(self.build(Stub(rust))["W.1"], "not-run", "did not run")
        other = case("@verify=W.1 x", classname="reader.spec.ts")
        self.assertRefused(self.build(Stub(rust, other))["W.1"], "not-run", "did not run")
        skipped = case("@verify=W.1 x", "<skipped/>", "board.spec.ts")
        self.assertRefused(self.build(Stub(rust, skipped))["W.1"], "not-run", "skipped")

    def test_python_and_script_results(self) -> None:
        names = ("Broken", "Skipped", "Expected", "Empty", "Partial", "Missing")
        self.manifest(
            {
                **{f"P.{n}": f"scripts/ci/tests/test_rule.py::{n}" for n in names},
                **{f"H.{n}": f"scripts/ci/tests/feature.sh::H.{n}" for n in (2, 3, 4)},
            }
        )
        for row in self.build(Stub(case("x"))).values():
            with self.subTest(row["id"]):
                self.assertFalse(row["passed"], row)


class ATMAIN_5(Case):
    """Checks that only read files are refused."""

    def test_a_rust_test_that_reads_files_needs_a_review(self) -> None:
        self.manifest({"R.1": f"{RUST}::greps_the_source"})
        api = Stub(case("board::greps_the_source"))
        self.assertRefused(self.build(api)["R.1"], "file-reading", "support/mod.rs::source")
        self.review({**REVIEW, f"{RUST}::greps_the_source": {"reason": "reads its own output"}})
        row = self.build(api)["R.1"]
        self.assertTrue(row["passed"], row)
        self.assertEqual(row["review"]["reason"], "reads its own output")
        self.assertEqual(row["review"]["reviewed_by"], "A reviewer")

    def test_an_unreviewed_shared_fixture_is_a_file_read(self) -> None:
        self.review({})
        self.manifest({"R.1": f"{RUST}::uses_the_database"})
        row = self.build(Stub(case("board::uses_the_database")))["R.1"]
        self.assertRefused(row, "file-reading", "SETUP uses include_str!")

    def test_a_file_read_in_another_crate_or_module_is_found(self) -> None:
        for path, text in {
            "crates/other/Cargo.toml": '[package]\nname = "acme-other"\n[[test]]\nname = "all"\npath = "tests/all.rs"\n',
            "crates/other/tests/all.rs": '#[path = "../../demo/tests/support/mod.rs"]\nmod support;\nmod one;\nmod two;\n',
            "crates/other/tests/one.rs": "use crate::support;\n#[test]\nfn far() { support::source(); }\n"
            "#[test]\nfn near() { crate::two::peek(); }\n#[test]\nfn clean() { assert_eq!(1, 1); }\n",
            "crates/other/tests/two.rs": 'pub fn peek() { std::fs::read("x").unwrap(); }\n',
        }.items():
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text(text, encoding="utf-8")
        names = ("far", "near", "clean")
        self.manifest({name: f"crates/other/tests/one.rs::{name}" for name in names})
        api = Stub("".join(case(f"one::{name}", classname="acme-other::all") for name in names))
        rows = self.build(api)
        self.assertRefused(rows["far"], "file-reading", "demo/tests/support/mod.rs::source")
        self.assertRefused(rows["near"], "file-reading", "two.rs::peek")
        self.assertTrue(rows["clean"]["passed"], rows["clean"])

    def test_a_browser_test_that_reads_files_needs_a_review(self) -> None:
        self.manifest({"W.1": "apps/web/e2e/reader.spec.ts::@verify=W.1"})
        api = Stub(case("x"), case("@verify=W.1 x", classname="reader.spec.ts"))
        self.assertRefused(self.build(api)["W.1"], "file-reading", "reads files")

    def test_scripts_and_python_tests_need_a_review(self) -> None:
        self.review({})
        self.manifest(
            {"P.1": "scripts/ci/tests/test_rule.py::Rule", "H.1": "scripts/ci/tests/feature.sh::H.1"}
        )
        for row in self.build(Stub(case("x"))).values():
            self.assertRefused(row, "unreviewed", "has no valid entry")

    def test_a_row_that_names_no_test_says_what_its_command_is(self) -> None:
        self.manifest({"X": ""}, command="bash scripts/ci/tests/greps.sh X")
        self.assertRefused(self.build(Stub(case("x")))["X"], "source-seam", "names no `test`")

    def test_a_test_that_only_prints_ok_is_not_a_pass(self) -> None:
        self.manifest({"R.1": f"{RUST}::only_prints", "H.9": "scripts/ci/tests/liar.sh::H.9"})
        self.write("scripts/ci/tests/liar.sh", 'echo "ok: $1"\n')
        rows = self.build(Stub(case("board::only_prints")))
        self.assertRefused(rows["R.1"], "not-run", "calls nothing")
        self.assertRefused(rows["H.9"], "unreviewed", "has no valid entry")

    def test_a_reviewed_script_rewritten_to_only_print_ok_stops_counting(self) -> None:
        self.manifest({"H.1": "scripts/ci/tests/feature.sh::H.1"})
        self.assertTrue(self.build(Stub(case("x")))["H.1"]["passed"])
        self.write("scripts/ci/tests/feature.sh", 'echo "ok: $1"\n')
        self.assertRefused(self.build(Stub(case("x")))["H.1"], "unreviewed", "has no valid entry")

    def test_an_entry_counts_only_while_its_file_is_unchanged(self) -> None:
        key = f"{RUST}::greps_the_source"
        self.manifest({"R.1": key})
        api = Stub(case("board::greps_the_source"))
        good = self.entry(key, {"reason": "runs it"})
        self.review({SETUP: self.entry(SETUP, REVIEW[SETUP]), key: good}, exact=True)
        self.assertTrue(self.build(api)["R.1"]["passed"])
        bad = [{name: value for name, value in good.items() if name != gone} for gone in good]
        bad += [{**good, "sha256": value} for value in ("", None, 7, "0" * 63, good["sha256"].upper(), "0" * 64)]
        bad += [{**good, "reason": " "}, {**good, "reviewed_at": "yesterday"}, "yes", None]
        for entry in bad:
            self.review({key: entry}, exact=True)
            with self.subTest(entry):
                self.assertRefused(self.build(api)["R.1"], "file-reading", "not reviewed")
        self.review({key: good}, exact=True)
        self.write(RUST, (self.root / RUST).read_text(encoding="utf-8") + "// one more line\n")
        self.assertRefused(self.build(api)["R.1"], "file-reading", "not reviewed")
        self.assertIn("board.rs changed after A reviewer reviewed it", main.read_review(self.root)[1][key])

    def test_a_helper_entry_covers_one_data_file_and_no_scenario(self) -> None:
        self.manifest({"R.1": f"{RUST}::uses_the_database", "R.2": SETUP})
        api = Stub(case("board::uses_the_database") + case("support::SETUP"))
        rows = self.build(api)
        self.assertTrue(rows["R.1"]["passed"], rows["R.1"])
        self.assertFalse(rows["R.2"]["passed"], rows["R.2"])
        shared = (self.root / SETUP.partition("::")[0]).read_text(encoding="utf-8")
        self.write(SETUP_SQL, "CREATE ROLE other;")
        self.assertRefused(self.build(api)["R.1"], "file-reading", "SETUP uses include_str!")
        self.review(REVIEW)
        self.assertTrue(self.build(api)["R.1"]["passed"])
        self.write(SETUP.partition("::")[0], shared.replace('"setup.sql"', '"../../src/lib.rs"'))
        self.assertRefused(self.build(api)["R.1"], "file-reading", "SETUP uses include_str!")

    def test_an_entry_for_a_missing_test_never_counts(self) -> None:
        gone = [
            f"{RUST}::was_renamed",
            "crates/demo/tests/deleted.rs::anything",
            "apps/web/e2e/board.spec.ts::@verify=W.9",
            "scripts/ci/tests/test_rule.py::Missing",
            "scripts/ci/tests/test_rule.py::Rule.test_missing",
            "scripts/ci/tests/missing.sh::H.1",
            "not a test reference",
        ]
        self.review({**REVIEW, **{key: {"reason": "runs it"} for key in gone}})
        good, faults = main.read_review(self.root)
        self.assertEqual((sorted(good), sorted(faults)), (sorted(REVIEW), sorted(gone)))
        self.manifest({f"S.{n}": test for n, test in enumerate(gone)})
        for row in self.build(Stub(case("board::was_renamed") + case("board::anything"))).values():
            self.assertFalse(row["passed"], row)
            self.assertIsNone(row["review"], row)

    def test_a_key_given_twice_is_refused(self) -> None:
        text = '{"schema": "%s", "tests": {"a": {}, "a": {}}}' % main.REVIEW_SCHEMA
        self.write(main.REVIEW_FILE, text)
        with self.assertRaises(main.Refused):
            main.read_review(self.root)


class ATMAIN_11(Case):
    """A pull request shows every changed entry and fails when it leaves one invalid."""

    KEY = "scripts/ci/tests/feature.sh::H.1"

    def setUp(self) -> None:
        super().setUp()
        self.manifest({"R.1": ""})
        self.git("init", "-q", "-b", "main")
        self.commit()
        self.git("checkout", "-q", "-b", "pr")

    def git(self, *args: str) -> str:
        done = subprocess.run(
            ["git", "-C", str(self.root), "-c", "user.name=t", "-c", "user.email=t@example.invalid",
             "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", *args],
            capture_output=True, text=True, check=True,
        )
        return done.stdout.strip()

    def commit(self) -> None:
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "x")

    def check(self, base: str = "main") -> subprocess.CompletedProcess:
        return subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts/ci/scenario_attest_main.py"),
             "--check-review", base, "--root", str(self.root)],
            env={"PATH": "/usr/bin:/bin"}, capture_output=True, text=True, check=False,
        )

    def test_nothing_changed_prints_no_entry(self) -> None:
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertNotIn("review entry", done.stdout)

    def test_a_changed_test_without_a_new_review_fails(self) -> None:
        self.write("scripts/ci/tests/feature.sh", 'echo "ok: $1"\n')
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 1, done.stdout)
        self.assertIn(f"{self.KEY} no longer counts", done.stdout)
        self.assertIn("reviewed again, then set sha256 (shasum -a 256 scripts/ci/tests/feature.sh)", done.stdout)

    def test_a_test_and_its_hash_changed_together_are_shown(self) -> None:
        self.write("scripts/ci/tests/feature.sh", 'echo "ok: $1"\n')
        self.review(REVIEW)
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        shown = [line for line in done.stdout.splitlines() if "review entry CHANGED" in line]
        self.assertEqual(len(shown), 4, done.stdout)
        self.assertIn(f"{self.KEY} | scripts/ci/tests/feature.sh ALSO CHANGED in this pull request", shown[0])
        self.assertIn("reviewed by A reviewer on 2026-12-30 | runs it", shown[0])

    def test_added_and_removed_entries_are_shown_on_one_line(self) -> None:
        review = {key: entry for key, entry in REVIEW.items() if key != self.KEY}
        added = f"{RUST}::greps_the_source"
        self.review({**review, added: {"reason": "one\n::error::two"}})
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn(f"review entry REMOVED: {self.KEY}", done.stdout)
        self.assertRegex(done.stdout, rf"(?m)review entry ADDED: {re.escape(added)} .*board.rs unchanged .*one ::error::two$")

    def test_a_fault_already_on_the_base_only_warns(self) -> None:
        self.git("checkout", "-q", "main")
        self.write("scripts/ci/tests/feature.sh", 'echo "ok: $1"\n')
        self.commit()
        self.git("checkout", "-q", "-B", "pr")
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertIn(f"::warning file={main.REVIEW_FILE}::{self.KEY} no longer counts", done.stdout)

    def test_a_plan_id_in_a_changed_manifest_fails(self) -> None:
        for wp, code in ((ATMAIN_12.LIVE, 0), (ATMAIN_12.PLAN, 1)):
            self.manifest({"R.1": ""}, wp=f'"{wp}"')
            self.commit()
            done = self.check()
            self.assertEqual(done.returncode, code, done.stdout + done.stderr)
            self.assertEqual("DEMO.toml::R.1: `wp`" in done.stdout, bool(code), done.stdout)

    def test_an_unknown_base_is_refused(self) -> None:
        self.assertEqual(self.check("nowhere").returncode, 1)

    def test_the_pull_request_job_runs_the_check(self) -> None:
        text = (ROOT / ".github/workflows/ci-public.yml").read_text(encoding="utf-8")
        job = text[text.index("\n  scenario-attest:") :]
        self.assertIn('scenario_attest_main.py --check-review "origin/$BASE_REF"', job)


class ATMAIN_12(Case):
    """A row names the live work package it proves, and a plan id is refused."""

    LIVE, OTHER = "01a2c138-0000-7000-8000-000000000001", "01a2c138-0000-7000-8000-000000000002"
    PLAN = "7a8724d2-b452-567d-8cd7-39facf777633"

    def row(self, wp: str | None) -> dict:
        self.manifest({"R.1": f"{RUST}::moves_a_card"}, **({} if wp is None else {"wp": wp}))
        return self.build(Stub(case("board::moves_a_card")))["R.1"]

    def named(self, wp: str | None) -> tuple:
        row = self.row(wp)
        self.assertTrue(row["passed"], row)
        return row["work_packages"], row["work_package_check"]

    def test_without_a_snapshot_existence_is_not_checked(self) -> None:
        self.assertEqual(self.named(None), ([], "no package named"))
        self.assertEqual(self.named(f'"{self.LIVE}"'), ([self.LIVE], "existence not checked"))
        both = [self.LIVE, self.OTHER]
        self.assertEqual(self.named(json.dumps(both)), (both, "existence not checked"))
        self.assertIn("1 existence not checked", main.summary(self.record))

    def test_with_a_snapshot_existence_is_recorded(self) -> None:
        nodes = [{"id": self.LIVE, "kind": "work_package"}, {"id": self.OTHER, "kind": "deliverable"}]
        self.write(main.SNAPSHOT_FILE, json.dumps({"wbs_nodes": nodes}))
        self.assertEqual(self.named(f'"{self.LIVE}"')[1], "in the snapshot")
        self.assertEqual(self.named(f'"{self.OTHER}"')[1], "not in the snapshot")
        self.assertEqual(self.named(json.dumps([self.LIVE, self.OTHER]))[1], "not in the snapshot")
        self.write(main.SNAPSHOT_FILE, "{}")
        with self.assertRaises(main.Refused):
            self.row(None)

    def test_a_plan_id_is_refused_with_the_difference(self) -> None:
        for given in (self.PLAN, f"wp:{self.PLAN}", self.PLAN.upper()):
            with self.subTest(given):
                row = self.row(f'"{given}"')
                self.assertRefused(row, "unbound", "is a plan id, as used in `wp:` issue labels")
                self.assertIn("the live WBS node id", row["detail"])
                self.assertEqual((row["work_packages"], row["work_package_check"]), ([], "invalid"))

    def test_a_malformed_value_is_refused(self) -> None:
        for given in ('""', "[]", "7", "true", '"T0"', f'"{self.LIVE.upper()}"', f'"{self.LIVE} "',
                      f'"wp:{self.LIVE}"', json.dumps([self.LIVE, self.LIVE]), json.dumps([self.LIVE, "x"])):
            with self.subTest(given):
                self.assertRefused(self.row(given), "unbound", "`wp`")

    def test_a_missing_plan_stops_the_record(self) -> None:
        self.write(main.PLAN_FILE, "{}")
        with self.assertRaises(main.Refused):
            self.row(None)

    def test_a_record_cannot_claim_what_was_not_checked(self) -> None:
        self.row(f'"{self.LIVE}"')
        for change in (
            {"work_package_check": None}, {"work_package_check": "exists"}, {"work_packages": []},
            {"work_package_check": "no package named"}, {"work_package_check": "invalid", "work_packages": []},
        ):
            record = copy.deepcopy(self.record)
            record["scenarios"][0].update(change)
            with self.subTest(change):
                self.assertNotEqual(main.problems(record), [])


class ATMAIN_6(Case):
    """Every manifest is read and an unclear binding is refused."""

    def test_every_manifest_and_the_duplicate_id(self) -> None:
        self.manifest({"A.1": f"{RUST}::moves_a_card", "SAME": f"{RUST}::moves_a_card"}, "ONE")
        self.manifest({"B.1": f"{RUST}::moves_a_card", "SAME": f"{RUST}::moves_a_card"}, "TWO")
        api = Stub(case("board::moves_a_card"))
        rows = self.build(api)
        self.assertTrue(rows["A.1"]["passed"] and rows["B.1"]["passed"])
        same = [row for row in self.record["scenarios"] if row["id"] == "SAME"]
        self.assertEqual([row["project"] for row in same], ["ONE", "TWO"])
        for row in same:
            self.assertRefused(row, "unbound", "declared 2 times")
        self.assertEqual(len(self.record["manifests"]), 2)

    def test_only_the_exact_test_counts(self) -> None:
        self.manifest({"R.1": f"{RUST}::moves_a_card"})
        for results in (
            case("other::moves_a_card"), case("moves_a_card"),
            case("board::moves_a_card", classname="acme-other::integration"),
            case("board::moves_a_card") * 2,
        ):
            with self.subTest(results):
                self.assertFalse(self.build(Stub(results))["R.1"]["passed"])

    def test_references_that_name_no_single_test(self) -> None:
        self.manifest(
            {
                "1": f"{RUST}::does_not_exist", "2": "crates/demo/tests/gone.rs::x",
                "3": "crates/demo/tests/support/mod.rs::database", "4": "cargo test board",
                "5": "scripts/../crates/demo/tests/board.rs::moves_a_card",
                "6": "apps/web/e2e/board.spec.ts::@verify=7", "7": "scripts/ci/tests/feature.sh::H.1",
                "8": "crates/../crates/demo/tests/board.rs::moves_a_card",
            }
        )
        for row in self.build(Stub(case("board::moves_a_card"))).values():
            with self.subTest(row["id"]):
                self.assertFalse(row["passed"], row)
                self.assertIn(row["evidence_class"], {"unbound", "not-run"})

    def test_a_manifest_that_cannot_be_read_stops_the_record(self) -> None:
        for text in ("not toml [", '[project]\nkey = "K"\n[[scenario]]\nid = "a b"\n'):
            self.write(f"{main.MANIFEST_DIR}/K.toml", text)
            with self.subTest(text), self.assertRaises(main.Refused):
                self.build(Stub(case("x")))


class ATMAIN_7(Case):
    """A row without a known evidence class stops the record."""

    def test_the_validator(self) -> None:
        self.manifest({"R.1": f"{RUST}::moves_a_card"})
        self.build(Stub(case("board::moves_a_card")))
        for change in (
            {"evidence_class": None}, {"evidence_class": "trusted"}, {"evidence_class": "source-seam"},
            {"passed": "yes"}, {"passed": None},
        ):
            record = copy.deepcopy(self.record)
            record["scenarios"][0].update(change)
            with self.subTest(change):
                self.assertTrue(main.problems(record))
        record = copy.deepcopy(self.record)
        del record["scenarios"][0]["evidence_class"]
        self.assertTrue(main.problems(record))
        record = copy.deepcopy(self.record)
        record["scenarios"] *= 2
        self.assertTrue(main.problems(record))
        for change in ({"scenarios": []}, {"schema": "x"}, {"commit": "main"}):
            with self.subTest(change):
                self.assertTrue(main.problems({**self.record, **change}))


class ATMAIN_8(unittest.TestCase):
    """The workflow has read access only and runs only on main."""

    def test_the_workflow_file(self) -> None:
        text = (ROOT / main.PRODUCER).read_text(encoding="utf-8")
        code = "\n".join(line.split(" #")[0].rstrip() for line in text.splitlines()
                         if not line.lstrip().startswith("#"))
        trigger = re.search(r"(?ms)^on:\n(.*?)^\S", code).group(1)
        self.assertEqual(trigger.split(), ["push:", "branches:", "[main]"])
        self.assertIn("github.ref == 'refs/heads/main'", code)
        grants = re.findall(r"(?m)^\s+([\w-]+): (read|write|none)$", code)
        self.assertEqual(sorted(set(grants)), [("actions", "read"), ("contents", "read")])
        self.assertNotIn("secrets.", code)
        for used in re.findall(r"uses: (\S+)", code):
            self.assertRegex(used, r"@[0-9a-f]{40}$")
        self.assertIn("persist-credentials: false", code)
        self.assertIn("scripts/ci/scenario_attest_main.py", code)


def issue(identifier: str, command: str) -> str:
    return textwrap.dedent(f"""\
        ## Parts and acceptance criteria
        ### P1 — one
        ```gherkin
        Feature: f
          @verify={identifier}
          Scenario: s
            Given a
            When b
            Then c
        ```
        Verify: `{command}` — {identifier}
        """)


class AllIssues(unittest.TestCase):
    """Runs the PR check over the bodies of several closed issues."""

    PROVEN = issue("ONE.1", "crates/x/tests/board.rs::ran")

    def attest(self, *bodies: str) -> subprocess.CompletedProcess:
        with tempfile.TemporaryDirectory() as folder:
            junit = Path(folder) / "junit.xml"
            junit.write_text(
                "<testsuites>" + case("board::ran", classname="x::a") + "</testsuites>", encoding="utf-8"
            )
            args = ["--head-sha", "abc1234", "--junit", str(junit)]
            for number, body in enumerate(bodies):
                path = Path(folder) / f"issue-{number}.md"
                path.write_text(body, encoding="utf-8")
                args += ["--issue-body", str(path)]
            return subprocess.run(
                [sys.executable, str(ROOT / "scripts/ci/scenario_attest.py"), *args, "--json"],
                capture_output=True, text=True, check=False,
            )


class ATMAIN_9(AllIssues):
    """An unproven scenario of a later issue fails the check; every closed issue is read."""

    def test_a_later_issue_is_proven_too(self) -> None:
        done = self.attest(self.PROVEN, issue("TWO.1", "crates/x/tests/board.rs::did_not_run"))
        self.assertEqual(done.returncode, 1, done.stderr)
        record = json.loads(done.stdout)
        self.assertEqual((record["passed"], record["total"]), (1, 2))
        self.assertEqual(len(record["gaps"]), 1)
        self.assertIn("TWO.1", record["gaps"][0])

    def test_several_proven_issues_pass(self) -> None:
        done = self.attest(self.PROVEN, issue("TWO.1", "crates/x/tests/board.rs::ran"), self.PROVEN)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertEqual(json.loads(done.stdout)["total"], 2)

    def test_the_job_passes_every_closed_issue(self) -> None:
        text = (ROOT / main.CI_WORKFLOW).read_text(encoding="utf-8")
        job = re.search(r"(?ms)^  scenario-attest:\n(.*?)(?=^  \S)", text).group(1)
        self.assertIn(".closingIssuesReferences[].url", job)
        self.assertNotIn("closingIssuesReferences[0]", job)
        self.assertIn('args+=(--issue-body "$WORK/issue-$count.md")', job)


class ATMAIN_10(AllIssues):
    """One id bound to two commands is refused."""

    def test_the_id_is_not_passed(self) -> None:
        done = self.attest(self.PROVEN, issue("ONE.1", "crates/x/tests/other.rs::ran"))
        self.assertEqual(done.returncode, 1, done.stderr)
        self.assertIn("different commands", json.loads(done.stdout)["gaps"][0])


if __name__ == "__main__":
    unittest.main()
