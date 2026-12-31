#!/usr/bin/env python3
"""Offline fixtures for the sync route, main into a tranche (#4626).

# @verify=SYNC.1 a sync PR carries only commits of main, and a change of its own is refused
# @verify=SYNC.2 a file merged by hand is accepted only where main and the tranche conflict, and is named
# @verify=SYNC.3 sync/<n>-main is admitted into its own tranche only, in every check that reads the branch
"""

import argparse
import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / "scripts/ci/sync_main.py"
sys.path.insert(0, str(ROOT / "scripts/ci"))

import branch_model  # noqa: E402
import pr_admission  # noqa: E402
import pr_contract  # noqa: E402
import pr_facts  # noqa: E402
import rollup_scenarios  # noqa: E402


class Sync(unittest.TestCase):
    def setUp(self):
        box = tempfile.TemporaryDirectory()
        self.addCleanup(box.cleanup)
        self.dir = Path(box.name)
        self.git("init", "-q", "-b", "main")
        self.commit("start", {"shared": "1\n", "main-only": "1\n", "tranche-only": "1\n"})
        self.git("branch", "tranche")
        self.commit("on main", {"main-only": "2\n"})
        self.on("tranche")
        self.commit("in the tranche", {"tranche-only": "2\n"})

    def git(self, *args):
        env = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null"}
        done = subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.hooksPath=/dev/null",
                               *args], cwd=self.dir, capture_output=True, text=True, env=env)
        self.assertEqual(done.returncode, 0, f"git {args}: {done.stdout}{done.stderr}")
        return done.stdout.strip()

    def on(self, branch, *new):
        self.git("switch", "-q", *new, branch)

    def write(self, files):
        for name, text in files.items():
            (self.dir / name).write_text(text)
        self.git("add", "-A")

    def commit(self, message, files):
        self.write(files)
        self.git("commit", "-q", "-m", message)

    def sync(self, change=None):
        """`sync` = the tranche plus a merge of main; `change` goes into the merge commit itself."""
        self.on("sync", "-c")
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "merge", "-q", "--no-commit", "--no-ff", "main"],
                       cwd=self.dir, capture_output=True)
        self.write(change or {})
        self.git("commit", "-q", "-m", "merge main")

    def conflict(self):
        self.commit("tranche side", {"shared": "tranche\n"})
        self.on("main")
        self.commit("main side", {"shared": "main\n"})
        self.on("tranche")

    def judge(self, base="tranche", head="sync"):
        done = subprocess.run([sys.executable, "-I", str(SCRIPT), "--base", base, "--head", head, "--main", "main"],
                              cwd=self.dir, capture_output=True, text=True)
        return done.returncode, done.stdout + done.stderr

    def refused(self, want):
        code, out = self.judge()
        self.assertEqual(code, 1, out)
        self.assertIn(want, out)
        return out

    def test_a_clean_merge_of_main_passes(self):
        """@verify=SYNC.1"""
        self.sync()
        code, out = self.judge()
        self.assertEqual(code, 0, out)
        self.assertIn("0 file(s) merged by hand", out)

    def test_a_commit_of_its_own_is_refused(self):
        """@verify=SYNC.1"""
        self.sync()
        self.commit("smuggled", {"new": "x\n"})
        out = self.refused("sync_foreign_commit")
        self.assertIn("sync_unreviewed_change", out)

    def test_a_commit_that_undoes_itself_is_refused_too(self):
        """@verify=SYNC.1"""
        self.sync()
        self.commit("in", {"new": "x\n"})
        self.git("revert", "--no-edit", "HEAD")
        self.refused("sync_foreign_commit")

    def test_work_hidden_in_the_merge_commit_is_refused(self):
        """@verify=SYNC.1"""
        for name in ("new", "tranche-only", "main-only", "shared"):
            with self.subTest(name):
                self.sync({name: "hidden\n"})
                self.assertIn(repr(name), self.refused("sync_unreviewed_change"))
                self.on("tranche")
                self.git("branch", "-D", "sync")

    def test_a_dropped_change_of_main_is_refused(self):
        """@verify=SYNC.1"""
        self.sync({"main-only": "1\n"})
        self.refused("sync_unreviewed_change")

    def test_a_changed_file_mode_is_refused(self):
        """@verify=SYNC.1"""
        self.sync()
        self.git("update-index", "--chmod=+x", "shared")
        self.git("commit", "-q", "--amend", "--no-edit")
        self.refused("sync_unreviewed_change")

    def test_another_branch_merged_into_it_is_refused(self):
        """@verify=SYNC.1"""
        self.on("other", "-c")
        self.commit("unreviewed", {"other": "x\n"})
        self.on("tranche")
        self.sync()
        self.git("merge", "-q", "--no-edit", "other")
        self.refused("sync_foreign_commit")

    def test_a_tranche_that_moved_on_must_be_merged_in_first(self):
        """@verify=SYNC.1"""
        self.sync()
        self.on("tranche")
        self.commit("later", {"later": "x\n"})
        self.refused("sync_base_behind")
        self.on("sync")
        self.git("merge", "-q", "--no-edit", "tranche")
        code, out = self.judge()
        self.assertEqual(code, 0, out)

    def test_a_sync_without_anything_of_main_is_refused(self):
        """@verify=SYNC.1"""
        self.sync()
        self.git("branch", "-f", "tranche", "sync")
        self.refused("sync_nothing_of_main")

    def test_a_second_sync_does_not_meet_the_first_one_again(self):
        """@verify=SYNC.1"""
        self.conflict()
        self.sync({"shared": "both\n"})
        self.on("tranche")
        self.git("merge", "-q", "--no-ff", "--no-edit", "sync")
        self.git("branch", "-D", "sync")
        self.on("main")
        self.commit("more on main", {"main-only": "3\n"})
        self.on("tranche")
        self.sync()
        code, out = self.judge()
        self.assertEqual(code, 0, out)
        self.assertIn("0 file(s) merged by hand", out)

    def test_a_real_conflict_is_accepted_and_named(self):
        """@verify=SYNC.2"""
        self.conflict()
        self.sync({"shared": "both\n"})
        code, out = self.judge()
        self.assertEqual(code, 0, out)
        self.assertIn("review this file: 'shared'", out)

    def test_a_conflict_is_no_cover_for_another_file(self):
        """@verify=SYNC.2"""
        self.conflict()
        self.sync({"shared": "both\n", "main-only": "hidden\n"})
        out = self.refused("sync_unreviewed_change")
        self.assertIn("'main-only' differs", out)
        self.assertNotIn("'shared' differs", out)

    def test_an_unresolved_conflict_is_refused(self):
        """@verify=SYNC.2"""
        self.conflict()
        self.sync()
        self.refused("sync_conflict_marker")

    def test_an_unknown_commit_is_no_pass(self):
        """@verify=SYNC.1"""
        self.sync()
        self.assertEqual(self.judge(head="nowhere")[0], 2)

    def test_the_branch_is_admitted_into_its_own_tranche_only(self):
        """@verify=SYNC.3"""
        codes = lambda head, base: {gap.code for gap in branch_model.pr_target_gaps(head, base)}  # noqa: E731
        self.assertEqual(codes("sync/3-main", "tranche/3-x"), set())
        self.assertEqual(codes("sync/3-main", "tranche/4-x"), {"sync_tranche_mismatch"})
        for base in ("main", "project/T1"):
            self.assertEqual(codes("sync/3-main", base), {"wrong_base"}, base)
        for head in ("sync/3-other", "sync/main", "sync/3-main-x", "sync/x-main"):
            self.assertIn("unknown_branch_shape", codes(head, "tranche/3-x"), head)

    def test_admission_needs_no_issue_for_a_sync_into_its_tranche(self):
        """@verify=SYNC.3"""
        row = lambda head, base: {"draft": False, "body": "", "head": {"ref": head}, "base": {"ref": base}}  # noqa: E731
        self.assertEqual(pr_admission.admission(row("sync/3-main", "tranche/3-x"), [])[0], [])
        for head, base in (("sync/3-main", "main"), ("sync/3-main", "tranche/4-x"), ("sync/3-other", "tranche/3-x")):
            self.assertTrue(pr_admission.admission(row(head, base), [])[0], f"{head} -> {base}")

    def test_the_commits_of_main_close_nothing_in_a_sync(self):
        """@verify=SYNC.3"""
        pull = lambda head, base: {"head": {"ref": head}, "base": {"ref": base}}  # noqa: E731
        self.assertTrue(pr_facts.is_sync(pull("sync/3-main", "tranche/3-x")))
        self.assertFalse(pr_facts.is_sync(pull("sync/3-main", "main")))
        self.assertFalse(pr_facts.is_sync(pull("sync/3-main", "tranche/4-x")))

    def test_pr_contract_admits_it(self):
        """@verify=SYNC.3"""
        for base, want in (("tranche/3-tranche-3", 0), ("main", 1)):
            pull = {"head": {"ref": "sync/3-main", "sha": "a" * 40}, "base": {"ref": base}, "body": "", "number": 1,
                    "created_at": "2027-01-04T07:00:00Z"}
            facts = {"schema": pr_facts.SCHEMA, "repo": "o/r", "pull_request": pull, "changed_files": ["docs/x.md"], "commits": [],
                     "closing_issues": [], "closing_elsewhere": [], "author_permission": None}
            path = self.dir / "facts.json"
            path.write_text(json.dumps(facts))
            done = subprocess.run([sys.executable, str(ROOT / "scripts/ci/pr_contract.py"), "--facts", str(path), "--tree", str(ROOT)],
                                  capture_output=True, text=True, cwd=ROOT)
            self.assertEqual(done.returncode, want, f"{base}: {done.stdout}{done.stderr}")

    def test_the_scenario_step_asks_for_the_proof_and_not_for_an_issue(self):
        """@verify=SYNC.3"""
        self.sync()
        for ref in ("main", "tranche"):
            self.git("update-ref", f"refs/remotes/origin/{'tranche/3-x' if ref == 'tranche' else ref}", ref)

        def plan(base="tranche/3-x"):
            pull = {"head": {"ref": "sync/3-main", "sha": self.git("rev-parse", "sync")}, "base": {"ref": base}, "body": ""}
            args = argparse.Namespace(repo="o/r", pr=1, record="none", out=str(self.dir / "plan"))
            said, here = io.StringIO(), os.getcwd()
            os.chdir(self.dir)
            try:
                with mock.patch.object(pr_facts, "gh_object", return_value=pull), contextlib.redirect_stdout(said), \
                        mock.patch.object(branch_model, "load_record", return_value={}):
                    return rollup_scenarios.plan(args), said.getvalue()
            finally:
                os.chdir(here)

        code, out = plan()
        self.assertEqual(code, 0, out)
        # `prove` copies the digest from the plan into the attested record, for a sync as for any other PR,
        # so a plan without one ends that step with a KeyError.
        pull = {"head": {"ref": "sync/3-main"}, "base": {"ref": "tranche/3-x"}, "body": ""}
        digest = rollup_scenarios.list_digest("o/r", pull)
        self.assertEqual(json.loads((self.dir / "plan/plan.json").read_text()), {"required": {}, "sync": True, "list_digest": digest})
        attested = self.dir / "attested.json"
        attested.write_text(json.dumps({"scenarios": [{"id": "MAIN.1", "passed": True}]}))
        with contextlib.redirect_stdout(io.StringIO()):
            proved = rollup_scenarios.prove(argparse.Namespace(plan=str(self.dir / "plan/plan.json"), attested=str(attested)))
        self.assertEqual((proved, json.loads(attested.read_text())["list_digest"]), (0, digest))
        code, out = plan("tranche/4-x")
        self.assertEqual((code, "sync_tranche_mismatch" in out), (1, True), out)
        self.commit("smuggled", {"new": "x\n"})
        code, out = plan()
        self.assertEqual((code, "sync_foreign_commit" in out), (1, True), out)

    def test_the_local_hooks_admit_it(self):
        """@verify=SYNC.3"""
        def hook(name):
            spec = importlib.util.spec_from_file_location(name.replace("-", "_"), ROOT / f".claude/hooks/{name}.py")
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            return module

        unissued, docs = hook("block-unissued-pr"), hook("block-docs-only-pr")
        for head, base, want in (("sync/3-main", "tranche/3-x", True), ("sync/3-main", "tranche/4-x", False),
                                 ("sync/3-main", "main", False), ("sync/3-main", "project/T1", False), ("sync/3-other", "tranche/3-x", False)):
            ok, why = unissued.decide(f"gh pr create --head {head} --base {base} --title x --body x", str(ROOT))
            self.assertEqual(ok, want, f"{head} -> {base}: {why}")
        self.assertTrue(docs.is_batch_branch("sync/3-main"))
        self.assertFalse(docs.is_batch_branch("sync/3-main-docs"))

    def test_only_a_sync_is_merged_with_a_merge_commit(self):
        """@verify=SYNC.3"""
        heads = ("sync/3-main", "project/T1", "tranche/3-x", "issue/1-x")
        self.assertEqual([branch_model.merge_policy(head)["method"] for head in heads], ["merge", "squash", "squash", "squash"])
        self.assertEqual(branch_model.ci_plan("sync/3-main", "pull_request")["merge_method"], "merge")


if __name__ == "__main__":
    unittest.main()
