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
import os
import re
import subprocess
import sys
import tempfile
import textwrap
import time
import tomllib
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import scenario_attest_main as main  # noqa: E402

HEAD = "c" * 40
COMMIT = "a" * 40
REPO = "acme/conveyor"
RUST = "crates/demo/tests/board.rs"
MOVES = f"{RUST}::moves_a_card"
SUPPORT = "crates/demo/tests/support/mod.rs"
WEB = "apps/web/e2e/board.spec.ts::@verify=W.1"
LIVE = "01a2c138-0000-7000-8000-000000000001"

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
        use crate::support;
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
        fn may_skip() { let Some(url) = live() else { return; }; assert!(probe(url)); }
        """,
    "crates/demo/tests/support/setup.sql": "CREATE ROLE demo;",
    main.PLAN_FILE: json.dumps({"wbs_nodes": [{"id": "7a8724d2-b452-567d-8cd7-39facf777633"}]}),
    "crates/demo/src/lib.rs": "",
    "apps/web/e2e/board.spec.ts": """
        import { test } from "@playwright/test";
        import { open } from "./helpers";
        test("lanes @verify=W.1 a card moves", open);
        """,
    "apps/web/e2e/helpers.ts": "export const open = async () => {};",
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
        class Half(unittest.TestCase):
            def test_one(self): pass
            @unittest.skip("later")
            def test_two(self): pass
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
REVIEW = {
    **{
        f"{RUST}::{name}": {"reason": "runs it"}
        for name in ("moves_a_card", "uses_the_database", "never_ran", "may_skip")
    },
    WEB: {"reason": "moves a card in the browser"},
    **{f"scripts/ci/tests/feature.sh::H.{n}": {"reason": "runs it"} for n in range(1, 5)},
    **{
        f"scripts/ci/tests/test_rule.py::{name}": {"reason": "runs the rule"}
        for name in ("Rule", "Rule.test_a_good_record_passes", "Broken", "Skipped", "Half", "Expected",
                     "Empty", "Partial")
    },
}


def case(name: str, inner: str = "", classname: str = "acme-demo::integration",
         said: str | None = "running 1 test") -> str:
    out = "" if said is None else f"<system-out>{said}</system-out>"
    return f'<testcase classname="{classname}" name="{name}">{inner}{out}</testcase>'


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
        self.bound: dict[str, dict[str, str]] = {}
        self.reviewed: dict | None = None
        for name, text in FILES.items():
            self.write(name, textwrap.dedent(text).strip() + "\n")
        self.review(REVIEW)

    def write(self, name: str, text: str) -> None:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        for cached in list(vars(main).values()):
            if hasattr(cached, "cache_clear"):
                cached.cache_clear()

    def signed(self, path: str) -> dict:
        """What every complete entry states about the content `path` has today."""
        file = self.root / path
        digest = hashlib.sha256(file.read_bytes()).hexdigest() if file.is_file() else "0" * 64
        return {"sha256": digest, "reviewed_by": "A reviewer", "reviewed_at": "2026-12-30"}

    def entry(self, key: str, given: dict) -> dict:
        """A complete test entry, naming every scenario now bound to the test."""
        ids = [i for rows in self.bound.values() for i, test in rows.items() if test == key]
        return {**self.signed(key.partition("::")[0]), "ids": ids or ["NONE"], "never_skips": True, **given}

    def helpers(self, *keys: str) -> dict[str, dict]:
        """A complete entry for every helper file these tests use."""
        used: set[str] = set()
        for key in keys:
            try:
                used.update(main.helpers_of(self.root, key))
            except LookupError:
                continue
        claims = {claim: True for claim in main.HELPER_CLAIMS}
        return {path: {**self.signed(path), **claims, "reason": "opens it"} for path in sorted(used)}

    def review(self, tests: dict, helpers: dict | None = None, exact: bool = False) -> None:
        """Writes the review file; `manifest` renews it unless the entries were given exactly."""
        self.reviewed = None if exact or helpers is not None else tests
        if helpers is None:
            helpers = self.helpers(*tests)
        if not exact:
            tests = {key: self.entry(key, given) for key, given in tests.items()}
        self.write(
            main.REVIEW_FILE,
            json.dumps({"schema": main.REVIEW_SCHEMA, "tests": tests, "helpers": helpers}),
        )

    def manifest(self, rows: dict[str, str], key: str = "DEMO", command: str = "",
                 wp: str | None = f'"{LIVE}"') -> None:
        text = f'[project]\nkey = "{key}"\n'
        for identifier, test in rows.items():
            text += f'[[scenario]]\nid = "{identifier}"\ndescription = "d"\n'
            text += f'test = "{test}"\n' if test else ""
            text += f'command = "{command}"\n' if command else ""
            text += f"wp = {wp}\n" if wp else ""
        self.write(f"{main.MANIFEST_DIR}/{key}.toml", text)
        self.bound[key] = rows
        if self.reviewed is not None:
            self.review(self.reviewed)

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
                "W.1": WEB,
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

    def test_each_fact_of_a_run_is_checked_by_itself(self) -> None:
        good = Stub.run(100, main.CI_WORKFLOW)
        main.check_run(good, main.CI_WORKFLOW, COMMIT, 7)
        for change, words in (
            ({"head_sha": "b" * 40}, "its commit is"), ({"event": "push"}, "its event is"),
            ({"path": main.WEB_WORKFLOW}, "its workflow is"), ({"repository": {"id": 8}}, "its repository is"),
            ({"head_repository": {"id": 8}}, "its head repository is"), ({"head_branch": "x"}, "merge-queue branch"),
        ):
            with self.subTest(words), self.assertRaisesRegex(main.Refused, words):
                main.check_run({**good, **change}, main.CI_WORKFLOW, COMMIT, 7)

    def test_another_repository_or_default_branch_is_refused(self) -> None:
        for change in ({"full_name": "acme/fork"}, {"default_branch": "develop"}):
            api = Stub(case("board::moves_a_card"))
            api.facts.update(change)
            with self.subTest(change), self.assertRaises(main.Refused):
                self.build(api)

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
            {"GITHUB_EVENT_NAME": "push", "GITHUB_REF": "refs/heads/project/"},
            {"GITHUB_EVENT_NAME": "push", "GITHUB_REF": "refs/heads/project/T0/x"},
            {"GITHUB_EVENT_NAME": "pull_request", "GITHUB_REF": "refs/heads/project/T0"},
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
        event = self.root / "event.json"
        for commit, pushed in ((COMMIT, COMMIT), (head, COMMIT), (COMMIT, head)):
            event.write_text(json.dumps({"ref": "refs/heads/main", "before": "0" * 40, "after": pushed}))
            done = subprocess.run(
                [sys.executable, str(ROOT / "scripts/ci/scenario_attest_main.py"), "--repo", REPO,
                 "--commit", commit, "--root", str(self.root), "--out", str(out)],
                env={"PATH": "/usr/bin:/bin", "GITHUB_EVENT_NAME": "push",
                     "GITHUB_REF": "refs/heads/main", "GITHUB_SHA": pushed,
                     "GITHUB_EVENT_PATH": str(event)},
                capture_output=True, text=True, check=False,
            )
            with self.subTest(commit=commit, pushed=pushed):
                self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
                self.assertRegex(done.stdout, "not at the pushed commit|did not come with this push")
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

    def test_an_archive_that_unpacks_too_large_is_refused(self) -> None:
        self.addCleanup(setattr, main, "MAX_XML", main.MAX_XML)
        main.MAX_XML = 20
        with self.assertRaisesRegex(main.Refused, "unpacks to more than 20 bytes"):
            self.build(self.api)

    def test_results_on_a_later_page_are_read(self) -> None:
        good = self.api.files[100][0]
        self.api.files[100] = [{**good, "id": 1000 + n, "name": f"other-{n}"} for n in range(100)] + [good]
        self.assertTrue(self.build(self.api)["R.1"]["passed"])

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
        self.manifest({"W.1": WEB})
        rust = case("board::moves_a_card")
        self.assertRefused(self.build(Stub(rust))["W.1"], "not-run", "did not run")
        other = case("@verify=W.1 x", classname="reader.spec.ts")
        self.assertRefused(self.build(Stub(rust, other))["W.1"], "not-run", "did not run")
        skipped = case("@verify=W.1 x", "<skipped/>", "board.spec.ts")
        self.assertRefused(self.build(Stub(rust, skipped))["W.1"], "not-run", "skipped")

    def test_python_and_script_results(self) -> None:
        words = {
            "P.Broken": "test_two failed", "P.Skipped": "was skipped", "P.Half": "test_two skipped",
            "P.Expected": "failed as expected", "P.Empty": "ran no test", "P.Partial": "test_one failed",
            "P.Missing": "has no valid entry", "H.2": "exited 1 without a clean",
            "H.3": "exited 0 without a clean", "H.4": "exited 0 without a clean",
        }
        self.manifest(
            {
                name: f"scripts/ci/tests/test_rule.py::{name[2:]}" if name[0] == "P"
                else f"scripts/ci/tests/feature.sh::{name}"
                for name in words
            }
        )
        for row in self.build(Stub(case("x"))).values():
            with self.subTest(row["id"]):
                self.assertFalse(row["passed"], row)
                self.assertIn(words[row["id"]], row["detail"])


class ATMAIN_5(Case):
    """A test without a valid review entry is refused, whatever it looks like."""

    def test_every_kind_of_test_needs_an_entry(self) -> None:
        self.review({})
        self.manifest(
            {
                "R.1": MOVES, "R.2": f"{RUST}::greps_the_source", "W.1": WEB,
                "P.1": "scripts/ci/tests/test_rule.py::Rule", "H.1": "scripts/ci/tests/feature.sh::H.1",
            }
        )
        api = Stub(
            case("board::moves_a_card") + case("board::greps_the_source"),
            case("@verify=W.1 x", classname="board.spec.ts"),
        )
        for row in self.build(api).values():
            self.assertRefused(row, "unreviewed", "has no valid entry")
            self.assertIsNone(row["review"])

    def test_a_test_that_proves_nothing_or_only_reads_is_refused(self) -> None:
        for body in (
            "assert!(true);", "assert_eq!(2 + 2, 4);", 'println!("{}", a(b()));',
            'assert!(std::fs::read_to_string("src/lib.rs").unwrap().contains("fn"));',
            'assert!(Command::new("grep").args(["-q", "fn", "src/lib.rs"]).status().unwrap().success());',
        ):
            self.write(RUST, "#[test]\nfn attack() { %s }\n" % body)
            self.manifest({"R.1": f"{RUST}::attack"})
            with self.subTest(body):
                self.assertRefused(self.build(Stub(case("board::attack")))["R.1"], "unreviewed", "no valid entry")

    def test_a_row_that_names_no_test_says_what_its_command_is(self) -> None:
        self.manifest({"X": ""}, command="bash scripts/ci/tests/greps.sh X", wp=None)
        self.assertRefused(self.build(Stub(case("x")))["X"], "source-seam", "names no `test`")

    def test_a_reviewed_script_rewritten_to_only_print_ok_stops_counting(self) -> None:
        self.manifest({"H.1": "scripts/ci/tests/feature.sh::H.1"})
        self.assertTrue(self.build(Stub(case("x")))["H.1"]["passed"])
        self.write("scripts/ci/tests/feature.sh", 'echo "ok: $1"\n')
        self.assertRefused(self.build(Stub(case("x")))["H.1"], "unreviewed", "has no valid entry")

    def test_an_incomplete_entry_never_counts(self) -> None:
        self.manifest({"R.1": MOVES})
        api = Stub(case("board::moves_a_card"))
        good = self.entry(MOVES, {"reason": "runs it"})
        self.review({MOVES: good}, exact=True)
        row = self.build(api)["R.1"]
        self.assertTrue(row["passed"], row)
        self.assertEqual(row["review"], good)
        bad = [{name: value for name, value in good.items() if name != gone} for gone in good]
        bad += [{**good, "sha256": value} for value in ("", None, 7, "0" * 63, good["sha256"].upper(), "0" * 64)]
        bad += [{**good, "never_skips": value} for value in (False, "true", 1)]
        bad += [{**good, "ids": value} for value in ([], "R.1", {"R.1": 1}, [["R.1"]], ["R.1", 1])]
        bad += [{**good, "reason": " "}, {**good, "reviewed_by": ""}, {**good, "reviewed_at": "yesterday"}]
        for entry in [*bad, "yes", None]:
            self.review({MOVES: entry}, exact=True)
            with self.subTest(entry):
                self.assertRefused(self.build(api)["R.1"], "unreviewed", "has no valid entry")

    def test_the_whole_test_file_is_covered(self) -> None:
        self.manifest({"R.1": MOVES})
        self.write(RUST, (self.root / RUST).read_text(encoding="utf-8") + "fn one_more() {}\n")
        row = self.build(Stub(case("board::moves_a_card")))["R.1"]
        self.assertRefused(row, "unreviewed", "changed after A reviewer reviewed it on 2026-12-30")
        self.assertIn(f"shasum -a 256 {RUST}", row["detail"])

    def test_a_reviewed_browser_test_emptied_later_stops_counting(self) -> None:
        self.manifest({"W.1": WEB})
        api = Stub(case("x"), case("@verify=W.1 x", classname="board.spec.ts"))
        self.assertTrue(self.build(api)["W.1"]["passed"])
        for body in ("", "test.fail(); expect(1).toBe(2)", 'execSync("grep x y")'):
            self.write(WEB.partition("::")[0], 'test("@verify=W.1 x", () => { %s });\n' % body)
            with self.subTest(body):
                self.assertRefused(self.build(api)["W.1"], "unreviewed", "changed after A reviewer")

    def test_one_test_bound_to_many_scenarios_proves_only_those_named(self) -> None:
        self.review({MOVES: {"reason": "runs it", "ids": ["R.1", "R.3"]}})
        self.manifest({f"R.{n}": MOVES for n in range(1, 6)})
        rows = self.build(Stub(case("board::moves_a_card")))
        self.assertEqual([name for name, row in rows.items() if row["passed"]], ["R.1", "R.3"])
        self.assertRefused(rows["R.2"], "unreviewed", "does not name R.2 in `ids`")
        self.assertIsNone(rows["R.2"]["review"])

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
        good, faults, stale = main.read_review(self.root)
        self.assertEqual((sorted(good), sorted(faults), stale), (sorted(REVIEW), sorted(gone), {}))
        self.manifest({f"S.{n}": test for n, test in enumerate(gone)})
        for row in self.build(Stub(case("board::was_renamed") + case("board::anything"))).values():
            self.assertFalse(row["passed"], row)
            self.assertIsNone(row["review"], row)

    def test_a_damaged_review_file_is_refused(self) -> None:
        for body in (
            '"tests": {"a": {}, "a": {}}, "helpers": {}', '"tests": {}, "helpers": {"a": {}, "a": {}}',
            '"tests": {}', '"helpers": {}', '"tests": [], "helpers": {}', '"tests": {}, "helpers": []',
        ):
            self.write(main.REVIEW_FILE, '{"schema": "%s", %s}' % (main.REVIEW_SCHEMA, body))
            with self.subTest(body), self.assertRaises(main.Refused):
                main.read_review(self.root)


class ATMAIN_13(Case):
    """A test that skipped itself is not a pass."""

    NOTICES = (
        "skipped: the live service is not configured", "  Skipping: no browser",
        "no database; skipping", "R.1 NOT RUN here", "NOT-RUN",
    )

    def test_a_test_that_says_it_skipped_is_refused(self) -> None:
        self.manifest({"R.1": MOVES, "W.1": WEB})
        for said in self.NOTICES:
            for where in ("system-out", "system-err"):
                inner = f"<{where}>running 1 test\n{said}\ntest board::moves_a_card ... ok</{where}>"
                api = Stub(
                    case("board::moves_a_card", inner), case("@verify=W.1 x", inner, "board.spec.ts")
                )
                for row in self.build(api).values():
                    with self.subTest(said=said, where=where, row=row["id"]):
                        self.assertRefused(row, "not-run", "says in its own output that it skipped itself")

    def test_ordinary_output_is_no_skip(self) -> None:
        self.manifest({"R.1": MOVES})
        said = "running 1 test\ntest board::a_skipped_card_stays ... ok\n0 rows were skipped\n0 ignored; 7 filtered out"
        self.assertTrue(self.build(Stub(case("board::moves_a_card", said=said)))["R.1"]["passed"])

    def test_a_rust_result_without_its_output_is_refused(self) -> None:
        self.manifest({"R.1": MOVES})
        for said in (None, "", " \n"):
            row = self.build(Stub(case("board::moves_a_card", said=said)))["R.1"]
            self.assertRefused(row, "not-run", "hold no output")

    def test_a_silent_early_return_is_refused(self) -> None:
        self.manifest({"R.1": f"{RUST}::may_skip"})
        self.assertRefused(self.build(Stub(case("board::may_skip")))["R.1"], "not-run", "empty `return`")
        for body, found in (
            ("if x { return Ok(()); } go()", True), ("match x { None => return, _ => go() }", True),
            ("if x { return } go()", True), ("let f = || { return 3; }; go(f)", False),
            ('let s = "return;"; // return;\n go(s)', False),
        ):
            self.write(RUST, "#[test]\nfn attack() { %s }\n" % body)
            self.review({f"{RUST}::attack": {"reason": "runs it"}})
            self.manifest({"R.1": f"{RUST}::attack"})
            with self.subTest(body):
                self.assertEqual(self.build(Stub(case("board::attack")))["R.1"]["passed"], not found)

    def test_a_script_or_python_test_that_says_so_is_refused(self) -> None:
        for target in ("", " >&2"):
            self.write("scripts/ci/tests/quiet.sh", f'echo "skipped: no database"{target}\necho "ok: $1"\n')
            stream = "sys.stderr" if target else "sys.stdout"
            self.write(
                "scripts/ci/tests/test_quiet.py",
                "import sys, unittest\nclass Quiet(unittest.TestCase):\n    def test_one(self):\n"
                f"        print('skipped: no database', file={stream})\n",
            )
            names = {"H.7": "scripts/ci/tests/quiet.sh::H.7", "P.7": "scripts/ci/tests/test_quiet.py::Quiet"}
            self.review({name: {"reason": "runs it"} for name in names.values()})
            self.manifest(names)
            for row in self.build(Stub(case("x"))).values():
                with self.subTest(target=target, row=row["id"]):
                    self.assertRefused(row, "not-run", "skipped itself")

    def test_the_test_run_stores_the_output_of_passing_tests(self) -> None:
        config = tomllib.loads((ROOT / ".config/nextest.toml").read_text(encoding="utf-8"))
        self.assertIs(config["profile"]["ci"]["junit"]["store-success-output"], True)


class ATMAIN_14(Case):
    """A test counts only while every helper file it uses has a valid entry of its own."""

    ATTACK = f"{RUST}::attack"
    INNER = "crates/demo/tests/support/inner.rs"

    def why(self, name: str = ATTACK) -> str:
        """Why the test does not count now; '' when it counts."""
        good, faults, _stale = main.read_review(self.root)
        self.assertEqual(name in good, name not in faults)
        return faults.get(name, "")

    def nested(self) -> None:
        self.write(RUST, "use crate::support;\n#[test]\nfn attack() { support::go(); }\n")
        self.write(SUPPORT, "mod inner;\npub fn go() { inner::deep() }\n")
        self.write(self.INNER, "pub fn deep() { check() }\n")
        self.review({self.ATTACK: {"reason": "runs it"}})

    def test_a_changed_helper_ends_the_approval_until_it_alone_is_renewed(self) -> None:
        old = "pub fn slurp() { old() }\n"
        for label, test, path in (
            ("called", "use crate::support;\n#[test]\nfn attack() { support::slurp(); }", SUPPORT),
            ("full path", "#[test]\nfn attack() { crate::support::slurp(); }", SUPPORT),
            ("super", "#[test]\nfn attack() { super::support::slurp(); }", SUPPORT),
            ("glob of the parent", "use super::*;\n#[test]\nfn attack() { support::slurp(); }", SUPPORT),
            ("renamed", "use crate::support::slurp as t;\n#[test]\nfn attack() { t(); }", SUPPORT),
            ("group", "use crate::{support::{slurp}};\n#[test]\nfn attack() { slurp(); }", SUPPORT),
            ("sibling module", "mod helper;\n#[test]\nfn attack() { helper::slurp(); }",
             "crates/demo/tests/board/helper.rs"),
            ("module by path", '#[path = "near.rs"]\nmod near;\n#[test]\nfn attack() { near::slurp(); }',
             "crates/demo/tests/near.rs"),
            ("included code", 'include!("slurp.inc");\n#[test]\nfn attack() { slurp(); }',
             "crates/demo/tests/slurp.inc"),
        ):
            with self.subTest(label):
                self.write(path, old)
                self.write(RUST, test + "\n")
                self.review({self.ATTACK: {"reason": "runs it"}})
                self.assertEqual(main.helpers_of(self.root, self.ATTACK), [path])
                self.assertEqual(self.why(), "")
                before = self.entry(self.ATTACK, {"reason": "runs it"})
                self.write(path, old.replace("old", "new"))
                self.assertIn(f"the helper {path} changed after A reviewer reviewed it", self.why())
                self.review({self.ATTACK: before}, exact=True)
                self.assertEqual(self.why(), "")

    def test_a_helper_without_a_valid_entry_stops_the_test_and_is_named(self) -> None:
        self.nested()
        good = self.helpers(self.ATTACK)
        self.assertEqual(sorted(good), [self.INNER, SUPPORT])
        tests = {self.ATTACK: {"reason": "runs it"}}
        for path in good:
            wrong = [
                {name: value for name, value in good[path].items() if name != gone} for gone in good[path]
            ]
            wrong += [{**good[path], claim: value} for claim in main.HELPER_CLAIMS for value in (False, "true", 1)]
            wrong += [{**good[path], "sha256": "0" * 64}, "yes", None]
            for entry in wrong:
                self.review(tests, {**good, path: entry})
                with self.subTest(path=path, entry=entry):
                    self.assertIn(f"the helper {path} ", self.why())
                    self.assertEqual(list(main.read_review(self.root)[2]), [path])
            self.review(tests, {name: entry for name, entry in good.items() if name != path})
            self.assertIn(f"the helper {path} has no entry under `helpers`", self.why())
        self.review(tests, good)
        self.assertEqual(self.why(), "")

    def test_the_record_names_the_helper(self) -> None:
        self.nested()
        self.manifest({"R.1": self.ATTACK})
        api = Stub(case("board::attack"))
        self.assertTrue(self.build(api)["R.1"]["passed"])
        self.write(self.INNER, "pub fn deep() { weaker() }\n")
        self.assertRefused(self.build(api)["R.1"], "unreviewed", f"the helper {self.INNER} changed after")

    def test_a_helper_entry_for_no_file_is_a_fault(self) -> None:
        good = self.helpers(MOVES)
        for path in ("crates/demo/tests/gone.rs", f"crates/../{RUST}", str(self.root / RUST)):
            self.review({MOVES: {"reason": "runs it"}}, {**good, path: good[SUPPORT]})
            with self.subTest(path):
                self.assertEqual(main.read_review(self.root)[2], {path: "names no file in this tree"})

    def test_a_helper_that_cannot_be_resolved_stops_the_test(self) -> None:
        self.nested()
        (self.root / self.INNER).unlink()
        self.write("clears/the/caches", "")
        self.assertIn("uses the module `inner`, whose file cannot be found", self.why())
        (self.root / self.INNER).write_bytes(b"\xff\xfe")
        self.write("clears/the/caches", "")
        self.assertIn("codec can't decode", self.why())
        for text, words in (
            ('include!(concat!(env!("OUT_DIR"), "/x.rs"));\n', "includes code that cannot be found"),
            ('include!("gone.inc");\n', "includes code that cannot be found"),
            ("mod gone;\n", "uses the module `gone`"),
            ("use crate::nowhere::go;\n", "uses `crate::nowhere`, which is no module"),
            ("use acme_demo::testkit::go;\n", "uses the test helper `testkit` of a product crate"),
        ):
            self.write(RUST, text + "#[test]\nfn attack() { go(); }\n")
            self.review({self.ATTACK: {"reason": "runs it"}})
            with self.subTest(text):
                self.assertIn(words, self.why())

    def test_script_python_and_browser_tests_fail_on_an_unknown_helper(self) -> None:
        for path, text, name, words in (
            ("scripts/ci/tests/lost.sh", 'source "$HERE/nowhere.sh"\necho "ok: $1"\n', "L.1", "reads in"),
            ("scripts/ci/tests/lost.sh", 'source "$HELPER"\necho "ok: $1"\n', "L.1", "reads in"),
            ("scripts/ci/tests/test_lost.py",
             "import nowhere_lib, unittest\nclass Lost(unittest.TestCase): pass\n", "Lost", "imports `nowhere_lib`"),
            ("apps/web/e2e/lost.spec.ts",
             'import { a } from "./nowhere";\ntest("@verify=L.2 x", a);\n', "@verify=L.2", "imports `./nowhere`"),
        ):
            self.write(path, text)
            self.review({f"{path}::{name}": {"reason": "runs it"}})
            with self.subTest(text):
                self.assertIn(words, self.why(f"{path}::{name}"))
                self.assertRegex(self.why(f"{path}::{name}"), "cannot be found|names 0 files")

    def test_helpers_of_browser_script_and_python_tests_need_an_entry(self) -> None:
        self.write("scripts/ci/tests/lib_deep.sh", "deep() { old; }\n")
        self.write("scripts/ci/tests/lib_demo.sh", '. "$(dirname "$0")/lib_deep.sh"\n')
        self.write("scripts/ci/tests/uses.sh", 'source "$(dirname "$0")/lib_demo.sh"\necho "ok: $1"\n')
        self.write("scripts/ci/tests/helper_deep.py", "OLD = 1\n")
        self.write("scripts/ci/tests/helper_demo.py", "from helper_deep import OLD\n")
        self.write("scripts/ci/tests/test_uses.py", "import unittest\nfrom helper_demo import OLD\n"
                   "class Uses(unittest.TestCase):\n    def test_one(self): self.assertTrue(OLD)\n")
        self.write("apps/web/e2e/helpers.ts", 'export { open } from "./deep";\n')
        self.write("apps/web/e2e/deep.ts", "export const open = async () => {};\n")
        for name, helpers in (
            (WEB, ["apps/web/e2e/deep.ts", "apps/web/e2e/helpers.ts"]),
            ("scripts/ci/tests/uses.sh::U.1", ["scripts/ci/tests/lib_deep.sh", "scripts/ci/tests/lib_demo.sh"]),
            ("scripts/ci/tests/test_uses.py::Uses",
             ["scripts/ci/tests/helper_deep.py", "scripts/ci/tests/helper_demo.py"]),
        ):
            for helper in helpers:
                self.review({name: {"reason": "runs it"}})
                with self.subTest(name=name, helper=helper):
                    self.assertEqual(main.helpers_of(self.root, name), helpers)
                    self.assertEqual(self.why(name), "")
                    self.write(helper, (self.root / helper).read_text(encoding="utf-8") + "\n")
                    self.assertIn(f"the helper {helper} changed after", self.why(name))

    LIB = "scripts/ci/tests/lib/x.sh"

    def used(self, line: str) -> list[str]:
        """The helper files of a script test that holds this line."""
        self.write("scripts/ci/tests/form.sh", f'{line}\necho "ok: $1"\n')
        return main.helpers_of(self.root, "scripts/ci/tests/form.sh::F.1")

    def test_a_helper_is_found_in_every_form_that_reads_it(self) -> None:
        # Outside scripts/ci/tests/ a name alone finds nothing, so only the search for `source`, `.`
        # and `eval` can find this file.
        lib = "scripts/dev/lib/x.sh"
        self.write(lib, "go() { :; }\n")
        self.assertEqual(self.used("echo lib/x.sh"), [])
        for line in (
            "source scripts/dev/lib/x.sh", "cd scripts/dev && source lib/x.sh",
            "if true; then . lib/x.sh; fi", "for a in 1; do . lib/x.sh; done", "if go; then :; else . lib/x.sh; fi",
            "[ -f lib/x.sh ] && . lib/x.sh", "go || source ../dev/lib/x.sh",
            "case $1 in a) . lib/x.sh ;; esac", "{ . lib/x.sh; }", "(source lib/x.sh)", "! . ./lib/x.sh",
            "MODE=1 . lib/x.sh", "command . lib/x.sh", 'bash -c ". lib/x.sh"', "source \\\n  lib/x.sh",
            'source "$(dirname "$0")/lib/x.sh"', 'source "$(cd "$(dirname "$0")" && pwd)/lib/x.sh"',
            '. "${BASH_SOURCE%/*}/lib/x.sh" # its functions', "source 'lib/x.sh'", "retry 3 source lib/x.sh",
            'eval "$(cat lib/x.sh)"', 'if go; then eval "$(< lib/x.sh)"; fi',
        ):
            with self.subTest(line):
                self.assertEqual(self.used(line), [lib])
        self.assertRaisesRegex(LookupError, "reads in", self.used, "source <(cat lib/x.sh)")

    def test_a_script_below_the_tests_is_a_helper_when_it_is_run(self) -> None:
        self.write(self.LIB, "go() { :; }\n")
        self.write("scripts/ci/tests/lib/plain", "go\n")
        for line in (
            "bash lib/x.sh", "bash scripts/ci/tests/lib/x.sh A.1", "./lib/x.sh", '"$HERE"/lib/x.sh', "sh -eu lib/x.sh",
        ):
            with self.subTest(line):
                self.assertEqual(self.used(line), [self.LIB])
        self.assertEqual(self.used("bash lib/plain"), ["scripts/ci/tests/lib/plain"])

    def test_a_changed_script_helper_in_a_subfolder_ends_the_approval(self) -> None:
        key = "scripts/ci/tests/form.sh::F.1"
        for line in ("cd scripts/ci/tests && source lib/x.sh", "bash scripts/ci/tests/lib/x.sh"):
            self.write(self.LIB, "go() { old; }\n")
            self.write("scripts/ci/tests/form.sh", f'{line}\necho "ok: $1"\n')
            self.review({key: {"reason": "runs it"}})
            with self.subTest(line):
                self.assertIn(key, main.read_review(self.root)[0])
                self.write(self.LIB, "go() { new; }\n")
                self.assertIn(self.LIB, main.read_review(self.root)[1][key])

    def test_what_names_no_single_file_is_refused(self) -> None:
        self.write(self.LIB, "go() { :; }\n")
        self.write("scripts/ci/lib.sh", ":\n")
        self.write("scripts/ci/twice.sh", ":\n")
        self.write("scripts/dev/twice.sh", ":\n")
        for line, count in (
            ('source "$H" # see lib.sh', 0), ("source acceptance/lib.sh", 0), ('. "$1"', 0), ("source /etc/x.sh", 0),
            ("source lib/*.sh", 0), ('source "lib/$NAME.sh"', 0), ("source lib/../x.sh", 0), ('source "${H:-lib.sh}"', 0),
            ("source twice.sh", 2), ('. "$HERE/twice.sh"', 2), ('eval "$CODE"', 0), ('eval "$(make_code)"', 0),
            ('eval "$(cat lib/x.sh) $CODE"', 0), ('echo "a\nb # c"; . "$H"', 0),
            ("true; source ~/x.sh", 0), ("source /scripts/ci/lib.sh", 0),
        ):
            with self.subTest(line):
                self.assertRaisesRegex(LookupError, f"form.sh reads in .* names {count} files", self.used, line)

    def test_comments_and_embedded_python_read_nothing_in(self) -> None:
        self.write(self.LIB, "go() { :; }\n")
        for line in (
            "# source lib/x.sh", "true # then . lib/x.sh", "# it doesn't (yet). The end",
            "true ;# bash lib/x.sh", 'echo "a#b" # source "$H"',
            "python3 - <<'EOF'\nsource = 1\n. x\nEOF", 'echo "${1#source }"', "cp -r . ../elsewhere",
        ):
            with self.subTest(line):
                self.assertEqual(self.used(line), [])
        shown = "python3 - <<'EOF'\nsource = 1\nEOF\n. lib/x.sh"
        self.assertEqual(self.used(shown), [self.LIB])
        self.assertEqual(self.used('echo "it is # not a comment"; . lib/x.sh'), [self.LIB])

    def test_a_unit_test_in_a_product_file_has_no_helpers(self) -> None:
        self.write("crates/demo/src/order.rs", "use crate::lane;\nmod tests { fn sorts() { lane::go() } }\n")
        self.assertEqual(main.helpers_of(self.root, "crates/demo/src/order.rs::tests::sorts"), [])

    def test_the_hash_command_prints_what_the_entries_need(self) -> None:
        run = [sys.executable, "-I", str(ROOT / "scripts/ci/scenario_attest_main.py"), "--root", str(self.root)]
        done = subprocess.run([*run, "--hash", WEB], capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 0, done.stderr)
        spec, helper = "apps/web/e2e/board.spec.ts", "apps/web/e2e/helpers.ts"
        self.assertEqual(
            done.stdout.splitlines(),
            [f"{self.signed(spec)['sha256']}  test {spec}", f"{self.signed(helper)['sha256']}  helper {helper}"],
        )
        done = subprocess.run([*run, "--hash", f"{RUST}::gone"], capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 1, done.stdout)


class InGit(Case):
    """The tree of `Case` in a repository, on the branch `pr` of `main`."""

    def setUp(self) -> None:
        super().setUp()
        self.manifest({"R.1": ""}, wp=None)
        self.git("init", "-q", "-b", "main")
        self.commit()
        self.git("checkout", "-q", "-b", "pr")

    def git(self, *args: str) -> str:
        done = subprocess.run(
            ["git", "-C", str(self.root), "-c", "user.name=t", "-c", "user.email=t@example.invalid",
             "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", *args],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(done.returncode, 0, f"git {args[0]}: {done.stderr}")
        return done.stdout.strip()

    def commit(self) -> None:
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", "x")


class PullStub(Stub):
    """GitHub after a work package's pull request was merged into `project/DEMO`."""

    def __init__(self, tree: str, commit: str, rust: str = case("board::moves_a_card")):
        super().__init__(rust)
        self.commit = commit
        self.trees = {HEAD: tree}
        self.pulls = [{
            "number": 5, "merged_at": "2026-12-30T10:00:00Z", "merge_commit_sha": commit,
            "body": f"| Work package | `wp:{LIVE}` |",
            "base": {"ref": "project/DEMO", "repo": {"id": 7}},
            "head": {"ref": f"wp/DEMO-{LIVE[:8]}-cards", "sha": HEAD, "repo": {"id": 7}},
        }]
        self.jobs = {100: {"classify": "success", "checks-shard (1)": "success"}}
        self.runs["ci-public.yml"] = [self.pull_run(100)]
        for row in self.files[100]:
            row["workflow_run"]["head_sha"] = HEAD
        self.tested(tree)

    def pull_run(self, number: int, path: str = main.CI_WORKFLOW, **change) -> dict:
        return {
            **self.run(number, path), "event": "pull_request", "head_sha": HEAD,
            "head_branch": f"wp/DEMO-{LIVE[:8]}-cards", "run_started_at": f"2026-12-30T0{number // 100}:00:00Z",
            **change,
        }

    def tested(self, tree: str, run: int = 100) -> None:
        self.files[run] = [row for row in self.files[run] if not row["name"].startswith("tested-tree")]
        self.put(run, run + 50, f"tested-tree-{tree}", b"")
        self.files[run][-1]["workflow_run"]["head_sha"] = HEAD

    def newer(self, conclusion: str | None, jobs: dict[str, str | None]) -> None:
        self.runs["ci-public.yml"].append(self.pull_run(300, conclusion=conclusion))
        self.jobs[300] = jobs

    def list(self, path: str) -> list:
        assert path.startswith(f"/commits/{self.commit}/pulls"), path
        return copy.deepcopy(self.pulls)

    def json(self, path: str) -> dict:
        if path.startswith("/git/commits/"):
            return {"tree": {"sha": self.trees[path.rsplit("/", 1)[-1]]}}
        found = re.match(r"/actions/runs/(\d+)/attempts/1/jobs", path)
        if found:
            jobs = self.jobs[int(found.group(1))]
            return {"jobs": [{"name": name, "conclusion": how} for name, how in jobs.items()]}
        return super().json(path)


class CIATT_6(InGit):
    """A merge into a project branch is recorded from its own pull request, tested as merged."""

    NEW = "scripts/ci/tests/test_new.py::Rule"

    def setUp(self) -> None:
        super().setUp()
        self.git("checkout", "-q", "main")
        (self.root / main.MANIFEST_DIR / "DEMO.toml").unlink()
        self.manifest({"R.0": f"{RUST}::moves_a_card"}, key="OTHER")
        self.commit()
        self.held = self.git("rev-parse", "HEAD")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.git("checkout", "-q", "-b", "project/DEMO")
        self.commit()

    def merged(self, change=lambda: None) -> PullStub:
        """The squash merge of a pull request that adds a scenario and its test, after `change`."""
        self.write("scripts/ci/tests/test_new.py", (self.root / "scripts/ci/tests/test_rule.py").read_text())
        self.review({**REVIEW, self.NEW: {"reason": "runs the new rule"}})
        self.manifest({"R.1": self.NEW})
        change()
        self.commit()
        self.sha = self.git("rev-parse", "HEAD")
        return PullStub(self.git("rev-parse", "HEAD^{tree}"), self.sha)

    def record_of(self, api) -> dict[str, dict]:
        self.record = main.build(api, self.root, REPO, self.sha, {"run_id": 1}, project="project/DEMO")
        self.assertEqual(main.problems(self.record), [])
        return {row["id"]: row for row in self.record["scenarios"]}

    def test_the_pull_requests_own_tests_prove_the_merge(self) -> None:
        rows = self.record_of(self.merged())
        self.assertTrue(rows["R.1"]["passed"], rows["R.1"])
        self.assertEqual(self.record["commit"], self.sha)
        self.assertEqual(self.record["project"]["compared_with"], self.held)
        self.assertEqual(self.record["project"]["package"], LIVE)
        self.assertEqual(self.record["project"]["pull_request"], 5)
        # What is not on `main` yet is marked, and only that.
        self.assertEqual(rows["R.0"]["not_on_main"], [])
        self.assertEqual(
            rows["R.1"]["not_on_main"],
            [f"the row R.1 in {main.MANIFEST_DIR}/DEMO.toml", f"the review entry of {self.NEW}"],
        )

    def test_another_pull_request_gives_no_record(self) -> None:
        api = self.merged()
        good = api.pulls[0]
        sibling = LIVE[:-1] + ("0" if LIVE[-1] != "0" else "1")
        for change, kind in (
            ({"merged_at": None}, main.NoRecord), ({"merge_commit_sha": "b" * 40}, main.NoRecord),
            ({"base": {**good["base"], "ref": "main"}}, main.NoRecord),
            ({"base": {**good["base"], "ref": "project/OTHER"}}, main.NoRecord),
            ({"head": {**good["head"], "ref": "issue/1-x"}}, main.NoRecord),
            ({"head": {**good["head"], "ref": f"wp/OTHER-{LIVE[:8]}-x"}}, main.NoRecord),
            ({"head": {**good["head"], "repo": {"id": 8}}}, main.Refused),
            ({"head": {**good["head"], "repo": None}}, main.Refused),
            ({"body": None}, main.NoRecord), ({"body": f"wp:{LIVE[:8]}"}, main.NoRecord),
            ({"body": f"wp:{LIVE} wp:{sibling}"}, main.NoRecord),
        ):
            api.pulls = [{**good, **change}]
            with self.subTest(change), self.assertRaises(kind):
                main.merged_pull(api, self.root, self.sha, "project/DEMO", 7, tries=1)
        for pulls in ([], [good, good]):
            api.pulls = pulls
            with self.subTest(len(pulls)), self.assertRaises(main.NoRecord):
                main.merged_pull(api, self.root, self.sha, "project/DEMO", 7, tries=1)

    def test_a_late_link_to_the_pull_request_is_waited_for(self) -> None:
        api = self.merged()
        good, api.pulls = api.pulls, []
        waits: list[int] = []

        def sleep(seconds: int) -> None:
            waits.append(seconds)
            api.pulls = good

        pull = main.merged_pull(api, self.root, self.sha, "project/DEMO", 7, sleep=sleep)
        self.assertEqual((pull["pull_request"], len(waits)), (5, 1))

    def test_a_sibling_with_the_same_first_characters_is_refused(self) -> None:
        sibling = LIVE[:-1] + ("0" if LIVE[-1] != "0" else "1")
        api = self.merged()
        api.pulls[0]["body"] = f"wp:{sibling}"
        with self.assertRaisesRegex(main.Refused, "another project or work package"):
            self.record_of(api)

    def test_other_files_than_the_tested_ones_give_no_record(self) -> None:
        api = self.merged()
        api.trees[HEAD] = "e" * 40
        with self.assertRaisesRegex(main.NoRecord, "update the pull request's branch"):
            self.record_of(api)
        api = PullStub(self.git("rev-parse", "HEAD^{tree}"), self.sha)
        api.tested("e" * 40)
        with self.assertRaisesRegex(main.NoRecord, "did not test the files of the merge commit"):
            self.record_of(api)

    def test_the_newest_run_that_tested_the_commit_decides(self) -> None:
        edited = {"classify": "success", "pr-contract": "success", "checks": "success", "checks-shard (1)": "skipped"}
        api = self.merged()
        tree = api.trees[HEAD]
        api.newer("success", edited)
        self.assertTrue(self.record_of(api)["R.1"]["passed"])
        api = PullStub(tree, self.sha)
        api.newer("failure", {**edited, "pr-contract": "failure", "checks": "failure"})
        self.assertTrue(self.record_of(api)["R.1"]["passed"])
        api = PullStub(tree, self.sha)
        api.runs["ci-public.yml"][0]["conclusion"] = "failure"
        api.newer("success", edited)
        with self.assertRaisesRegex(main.NoRecord, "the newest test run 100"):
            self.record_of(api)
        for conclusion, jobs in (
            ("failure", {"classify": "success", "checks-shard (1)": "failure"}),
            ("failure", {"classify": "failure", "checks": "failure"}),
            (None, {"classify": "success", "checks-shard (1)": None}),
            (None, {}),
        ):
            api = PullStub(tree, self.sha)
            api.newer(conclusion, jobs)
            with self.subTest(jobs), self.assertRaisesRegex(main.NoRecord, "the newest test run 300"):
                self.record_of(api)
        api.runs["ci-public.yml"] = [api.pull_run(300, conclusion="success")]
        api.jobs[300] = edited
        with self.assertRaisesRegex(main.NoRecord, "no run of ci-public.yml tested"):
            self.record_of(api)

    def test_a_run_of_something_else_is_refused(self) -> None:
        api = self.merged()
        for change in (
            {"event": "merge_group"}, {"head_branch": "wp/DEMO-x"}, {"head_sha": COMMIT},
            {"head_repository": {"id": 8}},
        ):
            api.runs["ci-public.yml"] = [api.pull_run(100, **change)]
            with self.subTest(change), self.assertRaises(main.Refused):
                self.record_of(api)
            # Before its results are read, not only after.
            pull = main.merged_pull(api, self.root, self.sha, "project/DEMO", 7)
            with self.subTest(change), self.assertRaises(main.Refused):
                main.pull_run(api, main.CI_WORKFLOW, pull, 7)

    def test_the_review_list_and_the_manifests_only_grow(self) -> None:
        other = f"{main.MANIFEST_DIR}/OTHER.toml"

        def dropped_entry() -> None:
            self.review({key: given for key, given in REVIEW.items() if key != WEB})

        def renewed_entry() -> None:
            self.review({**REVIEW, WEB: {"reason": "another reason"}})

        for change, words in (
            (dropped_entry, "test " + re.escape(WEB)),
            (renewed_entry, "test " + re.escape(WEB)),
            (lambda: (self.root / other).unlink(), "OTHER.toml: scenario R.0"),
            (lambda: self.write(other, (self.root / other).read_text().replace('"d"', '"e"')), "scenario R.0"),
            (lambda: self.write(other, (self.root / other).read_text().replace("R.0", "R.9")), "scenario R.0"),
        ):
            with self.subTest(words):
                api = self.merged(change)
                with self.assertRaisesRegex(main.Refused, "changed or removed what main already had.*" + words):
                    self.record_of(api)
                self.git("checkout", "-q", "-B", "project/DEMO", "HEAD^1")

    def test_what_the_project_branch_had_stays_too(self) -> None:
        self.merged()
        api = self.merged(lambda: self.manifest({"R.2": self.NEW}))
        with self.assertRaisesRegex(main.Refused, "what project/DEMO already had.*scenario R.1"):
            self.record_of(api)

    def test_a_new_row_for_another_project_is_refused(self) -> None:
        api = self.merged(lambda: self.manifest({"X.1": ""}, key="THIRD"))
        with self.assertRaisesRegex(main.Refused, "X.1 was added for another project or work package"):
            self.record_of(api)

    def test_the_project_branches_have_a_workflow_of_their_own(self) -> None:
        ATMAIN_8().check(
            main.PROJECT_PRODUCER, "'project/**'", "startsWith(github.ref, 'refs/heads/project/')",
            [("actions", "read"), ("contents", "read"), ("pull-requests", "read")],
        )


class CIATT_5(InGit):
    """Every commit of a push gets its own record, and nobody can choose another commit."""

    def setUp(self) -> None:
        super().setUp()
        self.git("checkout", "-q", "main")
        self.write(main.PROJECT_PRODUCER, "on: push\n")
        self.commit()
        self.before = self.git("rev-parse", "HEAD")

    def push(self, count: int, ref: str = "refs/heads/main") -> list[str]:
        """`count` new commits, and the event of the push that brought them."""
        out = []
        for _ in range(count):
            self.commit()
            out.append(self.git("rev-parse", "HEAD"))
        self.event(self.before, ref)
        return out

    def event(self, before: str, ref: str = "refs/heads/main", **change) -> dict:
        self.sent = {"ref": ref, "before": before, "after": self.git("rev-parse", "HEAD"), **change}
        return self.sent

    def run_main(self, *args: str, **change) -> subprocess.CompletedProcess:
        path = self.root.parent / f"{self.root.name}-event.json"
        path.write_text(json.dumps(self.sent), encoding="utf-8")
        self.addCleanup(path.unlink, missing_ok=True)
        return subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts/ci/scenario_attest_main.py"), "--repo", REPO,
             "--root", str(self.root), *args],
            env={"PATH": "/usr/bin:/bin", "GITHUB_EVENT_NAME": "push", "GITHUB_REF": self.sent["ref"],
                 "GITHUB_SHA": str(self.sent["after"]), "GITHUB_EVENT_PATH": str(path), **change},
            capture_output=True, text=True, check=False,
        )

    def listed(self, **change) -> list[str]:
        output = self.root.parent / f"{self.root.name}-output"
        self.addCleanup(output.unlink, missing_ok=True)
        output.unlink(missing_ok=True)
        done = self.run_main("--commits", str(output), **change)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.said = done.stdout
        return json.loads(output.read_text().removeprefix("commits="))

    def test_the_commits_come_from_the_push_event(self) -> None:
        for count in (1, 3, main.MAX_PUSH):
            with self.subTest(count):
                self.before = self.git("rev-parse", "HEAD")
                self.assertEqual(self.listed_after(count), self.pushed)

    def listed_after(self, count: int) -> list[str]:
        self.pushed = self.push(count)
        return self.listed()

    def test_a_push_of_too_many_or_replaced_commits_gives_none(self) -> None:
        self.push(main.MAX_PUSH + 1)
        self.assertEqual(self.listed(), [])
        self.assertIn(f"more than {main.MAX_PUSH}", self.said)
        gone = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "-B", "main", self.before)
        self.commit()
        self.event(gone)
        self.assertEqual(self.listed(), [])
        self.assertIn("the push replaced", self.said)
        self.event("b" * 40)
        self.assertEqual(self.listed(), [])

    def test_a_new_branch_gives_only_its_newest_commit(self) -> None:
        last = self.push(3, "refs/heads/project/DEMO")[-1]
        self.event("0" * 40, "refs/heads/project/DEMO")
        self.assertEqual(self.listed(), [last])

    def test_a_project_branch_that_takes_main_lists_only_its_own_commits(self) -> None:
        self.git("checkout", "-q", "-b", "project/DEMO")
        own = self.push(1, "refs/heads/project/DEMO")[0]
        self.git("checkout", "-q", "main")
        self.commit()
        self.commit()
        self.git("checkout", "-q", "project/DEMO")
        self.git("merge", "-q", "--no-ff", "-m", "take main", "main")
        taken = self.git("rev-parse", "HEAD")
        self.commit()
        merged = self.git("rev-parse", "HEAD")
        self.event(own, "refs/heads/project/DEMO")
        self.assertEqual(self.listed(), [taken, merged])

    def test_a_commit_from_before_this_workflow_is_left_out(self) -> None:
        self.git("checkout", "-q", "--orphan", "older")
        (self.root / main.PROJECT_PRODUCER).unlink()
        self.commit()
        start = self.git("rev-parse", "HEAD")
        self.commit()
        old = self.git("rev-parse", "HEAD")
        self.write(main.PROJECT_PRODUCER, "on: push\n")
        self.commit()
        self.event(start)
        self.assertEqual(self.listed(), [self.sent["after"]])
        self.assertIn(old, self.said)

    def test_only_a_commit_of_the_push_is_recorded(self) -> None:
        self.push(3)
        out = self.root.parent / f"{self.root.name}-record.json"
        for commit in (self.before, self.git("rev-parse", "pr")):
            self.git("checkout", "-q", commit)
            done = self.run_main("--commit", commit, "--out", str(out))
            with self.subTest(commit):
                self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
                self.assertIn("did not come with this push", done.stdout)
                self.assertFalse(out.exists())

    def test_the_event_must_be_that_of_this_run(self) -> None:
        self.push(1)
        for change in (
            {"GITHUB_EVENT_NAME": "workflow_dispatch"}, {"GITHUB_EVENT_NAME": "pull_request"},
            {"GITHUB_REF": "refs/heads/issue/1-x"}, {"GITHUB_REF": "refs/heads/project/DEMO"},
            {"GITHUB_SHA": self.before}, {"GITHUB_EVENT_PATH": "/nowhere"},
        ):
            with self.subTest(change):
                self.assertEqual(self.run_main("--commits", "/dev/null", **change).returncode, 1)
        for change in ({"before": None}, {"before": self.before[:12]}, {"after": "0" * 40}):
            with self.subTest(change):
                sent = {**self.sent, **change}
                self.assertRaises(main.Refused, main.pushed, self.root, sent)

    def test_each_commit_has_its_own_queue_run_and_result(self) -> None:
        """Three commits in one push, of which the second one's tests failed."""
        first, second, third = self.push(3)
        self.assertEqual(main.pushed(self.root, self.sent), [first, second, third])
        for commit, conclusion in ((first, "success"), (second, "failure"), (third, "success")):
            api = Stub(case("board::moves_a_card"))
            api.runs["ci-public.yml"] = [
                {**api.run(100, main.CI_WORKFLOW), "head_sha": commit, "conclusion": conclusion}
            ]
            for row in api.files[100]:
                row["workflow_run"]["head_sha"] = commit
            with self.subTest(conclusion=conclusion, commit=commit):
                if conclusion == "failure":
                    with self.assertRaisesRegex(main.NoRecord, f"for {commit} concluded 'failure'"):
                        main.build(api, self.root, REPO, commit, {})
                    continue
                record = main.build(api, self.root, REPO, commit, {})
                self.assertEqual(record["commit"], commit)
                self.assertEqual([source["run_id"] for source in record["sources"]], [100])

    def test_the_workflows_give_each_commit_a_job_and_a_file_of_its_own(self) -> None:
        for path, kind in ((main.PRODUCER, "main"), (main.PROJECT_PRODUCER, "project")):
            text = (ROOT / path).read_text(encoding="utf-8")
            for part in (
                f"name: Scenario attestation ({kind}) ${{{{ matrix.commit }}}}\n",
                f"commit: ${{{{ fromJSON(needs.{kind}-commits.outputs.commits) }}}}\n", "fail-fast: false\n",
                "ref: ${{ matrix.commit }}\n", "name: scenario-attestation-${{ matrix.commit }}\n",
                '--commit "$COMMIT"', '--commits "$GITHUB_OUTPUT"',
            ):
                with self.subTest(path, part=part):
                    self.assertEqual(text.count(part), 1)
            self.assertNotIn("inputs", re.sub(r"(?m)^\s*#.*$", "", text))


class ATMAIN_11(InGit):
    """A pull request shows every changed entry and fails when it leaves one invalid."""

    KEY = "scripts/ci/tests/feature.sh::H.1"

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
        self.assertIn(f"::error file={main.REVIEW_FILE}::{self.KEY} changed after A reviewer", done.stdout)
        self.assertIn("have the change reviewed, then set sha256 (shasum -a 256 scripts/ci/tests/feature.sh)", done.stdout)

    def bind(self) -> None:
        """Puts a row on main whose test uses the helper SUPPORT, then starts `pr` again there."""
        self.git("checkout", "-q", "main")
        self.reviewed = REVIEW
        self.manifest({"R.1": MOVES})
        self.commit()
        self.git("checkout", "-q", "-B", "pr")

    def weaken(self) -> None:
        self.write(SUPPORT, (self.root / SUPPORT).read_text(encoding="utf-8") + "// weaker\n")

    def test_a_helper_change_alone_warns_with_the_rows_it_stops(self) -> None:
        self.bind()
        self.weaken()
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertNotIn("::error", done.stdout)
        warned = [line for line in done.stdout.splitlines() if line.startswith("::warning")]
        self.assertTrue(any(f"helper {SUPPORT} changed after" in line for line in warned), done.stdout)
        row = next(line for line in warned if f"::{MOVES} " in line)
        for words in (SUPPORT, "until this is renewed: R.1;", LIVE, "already accepted"):
            self.assertIn(words, row)

    def test_a_renewed_helper_entry_is_shown_and_ends_the_warning(self) -> None:
        self.bind()
        self.weaken()
        self.review(REVIEW)
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn(
            f"review entry CHANGED: helper {SUPPORT} | file ALSO CHANGED in this pull request", done.stdout
        )
        self.assertNotIn("::warning", done.stdout)

    def test_a_row_that_depends_on_a_stale_helper_cannot_be_added_or_changed(self) -> None:
        for label, rows, wp, code in (
            ("added", {"R.1": MOVES, "R.2": f"{RUST}::never_ran"}, LIVE, 1),
            ("changed", {"R.1": MOVES}, ATMAIN_12.OTHER, 1),
            ("another test", {"R.1": MOVES, "H.1": self.KEY}, LIVE, 0),
        ):
            self.bind()
            self.reviewed = None  # every entry stays as it is on main
            self.manifest(rows, wp=f'"{wp}"')
            self.weaken()
            self.commit()
            done = self.check()
            with self.subTest(label):
                self.assertEqual(done.returncode, code, done.stdout + done.stderr)

    def test_an_entry_that_depends_on_a_stale_helper_cannot_be_written(self) -> None:
        self.bind()
        helpers = self.helpers(*REVIEW)
        self.weaken()
        self.review({**REVIEW, MOVES: {"reason": "another reason"}}, helpers)
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn(f"::error file={main.REVIEW_FILE}::{MOVES} ", done.stdout)

    def test_an_incomplete_helper_entry_cannot_be_written(self) -> None:
        self.bind()
        helpers = self.helpers(*REVIEW)
        helpers[SUPPORT]["no_silent_skip"] = False
        self.review(REVIEW, helpers)
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn(f"::error file={main.REVIEW_FILE}::helper {SUPPORT} ", done.stdout)

    def test_a_test_and_its_hash_changed_together_are_shown(self) -> None:
        self.write("scripts/ci/tests/feature.sh", 'echo "ok: $1"\n')
        self.review(REVIEW)
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        shown = [line for line in done.stdout.splitlines() if "review entry CHANGED" in line]
        self.assertEqual(len(shown), 4, done.stdout)
        self.assertIn(f"test {self.KEY} | file ALSO CHANGED in this pull request", shown[0])
        self.assertIn("`reviewed_by` says A reviewer on 2026-12-30 | runs it", shown[0])

    def test_added_and_removed_entries_are_shown_on_one_line(self) -> None:
        review = {key: entry for key, entry in REVIEW.items() if key != self.KEY}
        added = f"{RUST}::greps_the_source"
        self.review({**review, added: {"reason": "one\n::error::two"}})
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn(f"review entry REMOVED: test {self.KEY}", done.stdout)
        self.assertRegex(done.stdout, rf"(?m)review entry ADDED: test {re.escape(added)} .*file unchanged .*one ::error::two$")

    def test_row_data_cannot_start_a_workflow_command(self) -> None:
        reason = "a\r\n::warning::b\x1b[2K##[add-mask]c%0A::error::d"
        self.review({**REVIEW, "x\n::stop-commands::zz": {"reason": reason}})
        self.manifest({"R.1": "cargo\\n::error::x"}, wp='"a\\n::error::y"')
        self.commit()
        done = self.check()
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn("zz", done.stdout)
        for line in done.stdout.splitlines():
            self.assertRegex(line, r"^(::(notice|error|warning) file=|[^:#])")
        for hostile in ("##[", "\x1b", "%0A"):
            self.assertNotIn(hostile, done.stdout)
        self.manifest({"R.1": "cargo\\n::error::x"})
        self.build(Stub(case("x")))
        self.assertIn("not passed: R.1", main.summary(self.record))
        self.assertFalse([line for line in main.summary(self.record).splitlines() if line.startswith("::")])

    def test_a_fault_already_on_the_base_only_warns(self) -> None:
        self.git("checkout", "-q", "main")
        self.write("scripts/ci/tests/feature.sh", 'echo "ok: $1"\n')
        self.commit()
        self.git("checkout", "-q", "-B", "pr")
        done = self.check()
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertIn(f"::warning file={main.REVIEW_FILE}::{self.KEY} changed after", done.stdout)

    def test_a_missing_or_plan_package_in_a_changed_manifest_fails(self) -> None:
        for test, wp, code in (
            ("", None, 0), (MOVES, f'"{LIVE}"', 0), (MOVES, None, 1), ("", f'"{ATMAIN_12.PLAN}"', 1),
        ):
            self.manifest({"R.1": test}, wp=wp)
            self.commit()
            done = self.check()
            with self.subTest(test=test, wp=wp):
                self.assertEqual(done.returncode, code, done.stdout + done.stderr)
                self.assertEqual("DEMO.toml::R.1: " in done.stdout, bool(code), done.stdout)

    def test_an_unknown_base_is_refused(self) -> None:
        self.assertEqual(self.check("nowhere").returncode, 1)

    def test_the_pull_request_job_runs_the_check(self) -> None:
        text = (ROOT / ".github/workflows/ci-public.yml").read_text(encoding="utf-8")
        job = text[text.index("\n  scenario-attest:") :]
        self.assertIn('python3 "$script" --check-review "origin/$BASE_REF"\n', job)


class ATMAIN_15(InGit):
    """A branch from before this check is skipped; a branch that deletes the script is refused."""

    SCRIPT = "scripts/ci/scenario_attest_main.py"

    def step(self) -> subprocess.CompletedProcess:
        """Runs the job's own shell text, with stand-ins for the two scripts."""
        text = (ROOT / main.CI_WORKFLOW).read_text(encoding="utf-8")
        block = text.split("- name: check the record's review list and rules (#4598)")[1]
        code = textwrap.dedent(block.split("run: |\n")[1].split("\n      - name:")[0])
        self.git("update-ref", "refs/remotes/origin/main", "main")
        return subprocess.run(
            ["bash", "-e", "-c", code], cwd=self.root, capture_output=True, text=True, check=False,
            env={"PATH": os.environ["PATH"], "BASE_REF": "main"},
        )

    def add(self, code: int = 0) -> None:
        self.write(self.SCRIPT, f"import sys\nprint('CHECKED', sys.argv[1:], flush=True)\nsys.exit({code})\n")
        self.write("scripts/ci/tests/scenario_attest_main.sh", "echo RULES\n")
        self.commit()

    def test_an_older_branch_is_skipped_with_a_notice(self) -> None:
        self.git("checkout", "-q", "main")
        self.add()
        self.git("checkout", "-q", "pr")
        done = self.step()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("::notice::", done.stdout)
        self.assertNotIn("CHECKED", done.stdout)

    def test_a_branch_that_deletes_the_script_fails(self) -> None:
        self.git("checkout", "-q", "main")
        self.add()
        self.git("checkout", "-q", "-B", "pr")
        self.git("rm", "-q", self.SCRIPT)
        self.commit()
        done = self.step()
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn(f"removes {self.SCRIPT}", done.stdout)

    def test_the_check_and_its_verdict_reach_the_job(self) -> None:
        self.add()
        done = self.step()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("CHECKED ['--check-review', 'origin/main']\nRULES", done.stdout)
        self.add(code=1)
        done = self.step()
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertNotIn("RULES", done.stdout)


class ATMAIN_12(Case):
    """A row passes only when it names the live work package it proves."""

    OTHER = "01a2c138-0000-7000-8000-000000000002"
    PLAN = "7a8724d2-b452-567d-8cd7-39facf777633"

    def row(self, wp: str | None) -> dict:
        self.manifest({"R.1": MOVES}, wp=wp)
        return self.build(Stub(case("board::moves_a_card")))["R.1"]

    def named(self, wp: str | None) -> tuple:
        row = self.row(wp)
        self.assertTrue(row["passed"], row)
        return row["work_packages"], row["work_package_check"]

    def test_a_row_without_a_package_does_not_pass(self) -> None:
        row = self.row(None)
        self.assertRefused(row, "unbound", "names no `wp`")
        self.assertEqual((row["work_packages"], row["work_package_check"]), ([], "no package named"))

    def test_without_a_snapshot_existence_is_not_checked(self) -> None:
        self.assertEqual(self.named(f'"{LIVE}"'), ([LIVE], "existence not checked"))
        both = [LIVE, self.OTHER]
        self.assertEqual(self.named(json.dumps(both)), (both, "existence not checked"))
        self.assertIn("1 existence not checked", main.summary(self.record))

    def test_with_a_snapshot_existence_is_recorded(self) -> None:
        nodes = [{"id": LIVE, "kind": "work_package"}, {"id": self.OTHER, "kind": "deliverable"}]
        self.write(main.SNAPSHOT_FILE, json.dumps({"wbs_nodes": nodes}))
        self.assertEqual(self.named(f'"{LIVE}"')[1], "in the snapshot")
        for wrong in (f'"{self.OTHER}"', json.dumps([LIVE, self.OTHER])):
            row = self.row(wrong)
            self.assertRefused(row, "unbound", "is no work package of the live record's snapshot")
            self.assertEqual(row["work_package_check"], "not in the snapshot")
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
        for given in ('""', "[]", "7", "true", '"T0"', f'"{LIVE.upper()}"', f'"{LIVE} "',
                      f'"wp:{LIVE}"', json.dumps([LIVE, LIVE]), json.dumps([LIVE, "x"])):
            with self.subTest(given):
                self.assertRefused(self.row(given), "unbound", "`wp`")

    def test_a_missing_plan_stops_the_record(self) -> None:
        self.write(main.PLAN_FILE, "{}")
        with self.assertRaises(main.Refused):
            self.row(None)

    def test_a_record_cannot_claim_what_was_not_checked(self) -> None:
        self.row(f'"{LIVE}"')
        for change in (
            {"work_package_check": None}, {"work_package_check": "exists"}, {"work_packages": []},
            {"work_package_check": "no package named"}, {"work_package_check": "invalid", "work_packages": []},
            {"work_package_check": "no package named", "work_packages": []},
            {"work_package_check": "not in the snapshot"}, {"review": None},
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

    def test_a_test_of_another_id_proves_nothing_even_when_reviewed(self) -> None:
        self.manifest({"W.2": WEB, "H.2": "scripts/ci/tests/feature.sh::H.1"})
        rows = self.build(Stub(case("x"), case("@verify=W.1 x", classname="board.spec.ts")))
        self.assertRefused(rows["W.2"], "unbound", "names @verify=W.1, not this row's id")
        self.assertRefused(rows["H.2"], "unbound", "runs filter H.1, not this row's id")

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
                self.assertIn(row["evidence_class"], {"unbound", "unreviewed"})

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
        self.assertIn("declared more than once", " ".join(main.problems(record)))
        for change in ({"scenarios": []}, {"schema": "x"}, {"commit": "main"}):
            with self.subTest(change):
                self.assertTrue(main.problems({**self.record, **change}))


class ATMAIN_8(unittest.TestCase):
    """The workflow has read access only and runs only on main."""

    def test_the_workflow_file(self) -> None:
        self.check(main.PRODUCER, "main", "github.ref == 'refs/heads/main'", [("actions", "read"), ("contents", "read")])

    def check(self, workflow: str, branches: str, condition: str, allowed: list[tuple[str, str]]) -> str:
        text = (ROOT / workflow).read_text(encoding="utf-8")
        code = "\n".join(line.split(" #")[0].rstrip() for line in text.splitlines()
                         if not line.lstrip().startswith("#"))
        trigger = re.search(r"(?ms)^on:\n(.*?)^\S", code).group(1)
        self.assertEqual(trigger.split(), ["push:", "branches:", f"[{branches}]"])
        self.assertIn(condition, code)
        grants = re.findall(r"(?m)^\s+([\w-]+): (read|write|none)$", code)
        self.assertEqual(sorted(set(grants)), allowed)
        self.assertNotIn("secrets.", code)
        self.assertNotIn("continue-on-error", code)
        self.assertNotIn("|| true", code)
        for used in re.findall(r"uses: (\S+)", code):
            self.assertRegex(used, r"@[0-9a-f]{40}$")
        self.assertIn("persist-credentials: false", code)
        self.assertIn("scripts/ci/scenario_attest_main.py", code)
        return code


class ATMAIN_17(Case):
    """Every time limit fits inside the job's, and stops what a test started."""

    def test_the_limits_fit_the_job(self) -> None:
        for path in (main.PRODUCER, main.PROJECT_PRODUCER):
            text = (ROOT / path).read_text(encoding="utf-8")
            job = int(re.search(r"timeout-minutes: (\d+)", text).group(1)) * 60
            wait = int(re.search(r"--wait (\d+)", text).group(1))
            with self.subTest(path):
                self.assertLessEqual(wait + main.EXEC_BUDGET + 5 * 60, job)

    def limited(self, name: str, value: object) -> None:
        self.addCleanup(setattr, main, name, getattr(main, name))
        setattr(main, name, value)

    def test_both_queue_runs_share_one_wait(self) -> None:
        self.manifest({"R.1": MOVES})
        given, real = [], main.collect

        def spend(*args):
            given.append(args[-1])
            time.sleep(0.2)
            return real(*args)

        self.limited("collect", spend)
        main.build(Stub(case("x"), case("y")), self.root, REPO, COMMIT, {}, wait=10)
        self.assertEqual(given[0], 10)
        self.assertLess(given[1], 9.9)

    def test_a_script_that_leaves_a_process_behind_is_stopped_in_time(self) -> None:
        self.write("scripts/ci/tests/hang.sh", 'sleep 30 &\nsleep 30\necho "ok: $1"\n')
        self.review({"scripts/ci/tests/hang.sh::S.1": {"reason": "hangs"}})
        self.manifest({"S.1": "scripts/ci/tests/hang.sh::S.1"})
        for limit in ("EXEC_TIMEOUT", "EXEC_BUDGET"):
            with self.subTest(limit):
                self.limited("EXEC_TIMEOUT", 120)
                self.limited("EXEC_BUDGET", 480)
                self.limited(limit, 1)
                started = time.monotonic()
                self.assertRefused(self.build(Stub(case("x")))["S.1"], "executed", "did not finish in time")
                self.assertLess(time.monotonic() - started, 10)

    def test_nothing_starts_after_the_budget(self) -> None:
        self.limited("EXEC_BUDGET", 0)
        self.manifest({"H.1": "scripts/ci/tests/feature.sh::H.1", "P.1": "scripts/ci/tests/test_rule.py::Rule"})
        for row in self.build(Stub(case("x"))).values():
            self.assertRefused(row, "not-run", "was used up")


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

    def attest(self, *bodies: str, anchors: tuple[int, ...] = (),
               shown: tuple[str, ...] = ("--json",)) -> subprocess.CompletedProcess:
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
            for number in anchors:
                args += ["--anchor", str(number)]
            return subprocess.run(
                [sys.executable, str(ROOT / "scripts/ci/scenario_attest.py"), *args, *shown],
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


class ATMAIN_16(AllIssues):
    """Each closed issue is counted, and one id with two scenario texts proves neither."""

    EMPTY = "## Goal\nno scenarios here\n"

    def test_an_issue_without_scenarios_does_not_hide_behind_a_proven_one(self) -> None:
        for bodies, number in (((self.PROVEN, self.EMPTY), 2), ((self.EMPTY, self.PROVEN), 1)):
            done = self.attest(*bodies)
            self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
            record = json.loads(done.stdout)
            self.assertIn(f"closed issue {number} declares no scenario", " ".join(record["gaps"]))
            self.assertEqual(sorted(i["total"] for i in record["issues"]), [0, 1])

    def test_an_anchor_may_leave_its_scenarios_to_its_tasks(self) -> None:
        self.assertEqual(self.attest(self.EMPTY, self.PROVEN, anchors=(1,)).returncode, 0)
        self.assertEqual(self.attest(self.EMPTY, self.PROVEN, anchors=(2,)).returncode, 1)
        text = (ROOT / main.CI_WORKFLOW).read_text(encoding="utf-8")
        self.assertIn('[ "$several" = yes ] && grep -qx work-package <<< "$labels"', text)

    def test_the_same_id_and_command_with_another_text_is_refused(self) -> None:
        other = self.PROVEN.replace("Then c", "Then something else entirely")
        self.assertNotEqual(other, self.PROVEN)
        done = self.attest(self.PROVEN, other)
        self.assertEqual(done.returncode, 1, done.stdout)
        self.assertIn("different scenarios", json.loads(done.stdout)["gaps"][0])

    def test_a_scenario_that_passes_for_one_issue_and_fails_for_the_next_fails(self) -> None:
        real = main.attest.attest
        self.addCleanup(setattr, main.attest, "attest", real)
        for order in ((True, False), (False, True)):
            verdicts = iter(order)

            def flaky(*args, **kwargs):
                record, passed = real(*args, **kwargs), next(verdicts)
                record["scenarios"][0].update(passed=passed, deferred=False)
                return {**record, "passed": int(passed)}

            main.attest.attest = flaky
            record = main.attest.attest_issues([self.PROVEN, self.PROVEN], "", "abc1234", [], [])
            with self.subTest(order):
                self.assertEqual((record["passed"], record["total"]), (0, 1))

    def test_the_log_counts_each_issue_on_its_own_line(self) -> None:
        done = self.attest(self.PROVEN, self.EMPTY, shown=())
        self.assertIn("ok: closed issue 1: 1 of 1 scenarios proven", done.stdout)
        self.assertIn("FAIL: closed issue 2: 0 of 0 scenarios proven", done.stdout)
        self.assertIn("note: closed issue 1: 0 of 0 scenarios proven", self.attest(self.EMPTY, shown=()).stdout)

    def test_an_unproven_issue_is_never_called_ok(self) -> None:
        unproven = issue("TWO.1", "crates/x/tests/board.rs::did_not_run")
        for bodies in ((unproven,), (self.PROVEN, unproven)):
            done = self.attest(*bodies, shown=())
            self.assertEqual(done.returncode, 1, done.stdout)
            self.assertIn(f"FAIL: closed issue {len(bodies)}: 0 of 1 scenarios proven", done.stdout)
            self.assertNotRegex(done.stdout, r"(?m)^ok: closed issue \d+: 0 ")

    def test_an_issue_that_waits_for_its_browser_run_says_so(self) -> None:
        waiting = issue("TWO.1", "apps/web/e2e/a.spec.ts::@verify=TWO.1") + textwrap.dedent("""
            ## Dependencies
            | Relation | Issue | Why | State |
            |---|---|---|---|
            | acceptance-blocked-by | #77 | the closing gate | open |
            """)
        done = self.attest(self.PROVEN, waiting, shown=())
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertIn("ok: closed issue 1: 1 of 1 scenarios proven", done.stdout)
        self.assertIn("wait: closed issue 2: 0 of 1 scenarios proven", done.stdout)


class ATMAIN_18(AllIssues):
    """The PR job works with the attestation script of a branch from before #4598, or says to merge main."""

    # What matters of the script before #4598: one `--issue-body`, of which argparse keeps the last.
    OLD = """
        import argparse, sys
        parser = argparse.ArgumentParser()
        for name in ("--issue-body", "--pr-body", "--head-sha", "--out"):
            parser.add_argument(name)
        for name in ("--junit", "--web-junit", "--result"):
            parser.add_argument(name, action="append", default=[])
        parser.add_argument("--run-exec", action="store_true")
        args = parser.parse_args()
        print("JUDGED", args.issue_body.rsplit("/", 1)[1])
        """
    GH = r"""
        #!/usr/bin/env bash
        case "$*" in
          *closingIssuesReferences*) cat "$FAKE/urls" ;;
          "pr view"*) printf '## Definition of done\n\n| Scenario | Evidence |\n|---|---|\n| ONE.1 | x |\n| TWO.1 | x |\n' ;;
          *"--json labels"*) cat "$FAKE/${3##*/}.labels" ;;
          "issue view"*) cat "$FAKE/${3##*/}.md" ;;
          *) exit 9 ;;
        esac
        """

    def step(self, old: bool, *issues: tuple[str, str]) -> subprocess.CompletedProcess:
        """Runs the job's own shell text for a PR that closes these (body, label) issues."""
        holder = tempfile.TemporaryDirectory()
        self.addCleanup(holder.cleanup)
        work = Path(holder.name)
        for name in ("bin", "junit", "fake", "head/scripts/ci"):
            (work / name).mkdir(parents=True)
        (work / "bin/gh").write_text(textwrap.dedent(self.GH).strip(), encoding="utf-8")
        (work / "bin/gh").chmod(0o755)
        urls = ""
        for number, (body, label) in enumerate(issues, start=1):
            urls += f"https://github.com/acme/conveyor/issues/{number}\n"
            (work / f"fake/{number}.md").write_text(body, encoding="utf-8")
            (work / f"fake/{number}.labels").write_text(f"{label}\n", encoding="utf-8")
        (work / "fake/urls").write_text(urls, encoding="utf-8")
        (work / "junit/junit-1.xml").write_text(
            "<testsuites>" + case("board::ran", classname="x::a") + "</testsuites>", encoding="utf-8"
        )
        (work / "head/scripts/ci/scenario_attest.py").write_text(textwrap.dedent(self.OLD), encoding="utf-8")
        text = (ROOT / main.CI_WORKFLOW).read_text(encoding="utf-8")
        block = text.split("- name: prove every DoD row against the executed tests")[1]
        code = textwrap.dedent(block.split("run: |\n")[1].split("\n      - name:")[0])
        return subprocess.run(
            ["bash", "-e", "-c", code], cwd=work / "head" if old else ROOT,
            capture_output=True, text=True, check=False,
            env={
                "PATH": f"{work / 'bin'}:{os.environ['PATH']}", "HOME": str(work), "FAKE": str(work / "fake"),
                "WORK": str(work), "JUNIT_DIR": str(work / "junit"), "REPO": REPO, "PR": "1",
                "HEAD_SHA": "abc1234", "PYTHONDONTWRITEBYTECODE": "1",
            },
        )

    def test_an_old_branch_that_closes_several_issues_is_stopped(self) -> None:
        done = self.step(True, (self.PROVEN, "unit"), (self.PROVEN, "unit"))
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn("::error::", done.stdout)
        self.assertIn("merge main first", done.stdout)
        self.assertNotIn("JUDGED", done.stdout)

    def test_an_old_branch_that_closes_one_issue_is_judged_as_before(self) -> None:
        for label in ("unit", "work-package"):
            done = self.step(True, (self.PROVEN, label))
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            self.assertIn("JUDGED issue-1.md", done.stdout)

    def test_a_new_branch_is_judged_on_every_issue(self) -> None:
        later = issue("TWO.1", "crates/x/tests/board.rs::did_not_run")
        empty = ATMAIN_16.EMPTY
        for issues, code, words in (
            ([(self.PROVEN, "unit")], 0, "ok: closed issue 1: 1 of 1"),
            ([(self.PROVEN, "unit"), (later, "unit")], 1, "FAIL: closed issue 2: 0 of 1"),
            ([(self.PROVEN, "unit"), (empty, "unit")], 1, "FAIL: closed issue 2: 0 of 0"),
            ([(empty, "work-package"), (self.PROVEN, "unit")], 0, "note: closed issue 1: 0 of 0"),
        ):
            done = self.step(False, *issues)
            with self.subTest(words):
                self.assertEqual(done.returncode, code, done.stdout + done.stderr)
                self.assertIn(words, done.stdout)

    def test_a_pull_request_that_closes_nothing_is_not_judged(self) -> None:
        done = self.step(True)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("not applicable", done.stdout)


if __name__ == "__main__":
    unittest.main()
