#!/usr/bin/env python3
# Acceptance (#2101): @verify=RIVER.5, @verify=RIVER.6
# @verify=ci-flow.queue-audit.3 an unverified implicated PR still receives the refusal comment
"""Offline unit tests for the queue_heal guardrails and class table.

No network, no GitHub token: every guardrail is a pure function over a PR snapshot or a step
name. Run: python3 scripts/ci/tests/queue-heal.py
"""

import sys
import contextlib
import subprocess
import importlib.util
import io
import os
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    # ⛔ Register BEFORE exec: python 3.14's dataclasses reads sys.modules[cls.__module__]
    # while creating the class, and an unregistered dynamic module makes that None on the
    # runner (AttributeError: 'NoneType' object has no attribute '__dict__', job 149303...).
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


heal = load("queue_heal", ROOT / "scripts" / "ci" / "queue_heal.py")


class ClassTableTest(unittest.TestCase):
    def test_served_spec_lock_is_the_exact_step(self):
        entry = heal.class_for_step("served-spec lock (a stale lock must not merge)")
        self.assertIsNotNone(entry)
        self.assertEqual(entry.name, "served-spec-lock")
        self.assertEqual(entry.fix, ["cargo", "run", "-p", "conveyor-server", "--",
                                     "--print-openapi", "--write-lock"])

    def test_served_spec_gate_follows_the_test_if_it_exists(self):
        expected = (["python3", "scripts/ci/tests/served-spec-lock.py"]
                    if (ROOT / "scripts/ci/tests/served-spec-lock.py").is_file()
                    else ["bash", "scripts/ci/gate-affected.sh"])
        entry = heal.class_for_step("served-spec lock (a stale lock must not merge)")
        self.assertEqual(entry.gate, expected)

    def test_fmt_matches_a_cargo_fmt_step(self):
        for step in ("cargo fmt", "check 5: cargo fmt", "cargo fmt --check"):
            with self.subTest(step=step):
                entry = heal.class_for_step(step)
                self.assertIsNotNone(entry)
                self.assertEqual(entry.name, "fmt")
                self.assertEqual(entry.fix, ["cargo", "fmt", "--all"])
                self.assertEqual(entry.gate, ["cargo", "fmt", "--all", "--", "--check"])

    def test_generated_data_matches_a_generated_set_path(self):
        for step in ("docs/design/data/coverage.json", "docs/design/docs/index.html",
                     "design-pack", "pack's data and claims", "documents index"):
            with self.subTest(step=step):
                entry = heal.class_for_step(step)
                self.assertIsNotNone(entry)
                self.assertEqual(entry.name, "generated-data")
                self.assertEqual(entry.fix,
                                 ["bash", "scripts/ci/build-design-pack.sh", "--no-fetch"])

    def test_seed_programme_alone_is_not_healed(self):
        # The CI generated set names seed/programme.json, but the design-pack list has no
        # generator that writes it; the class is deliberately narrower, never a wrong fix.
        self.assertIsNone(heal.class_for_step("seed/programme.json"))

    def test_an_unknown_step_is_unclassified(self):
        self.assertIsNone(heal.class_for_step("checks-shard (2)"))
        self.assertIsNone(heal.class_for_step(""))

    def test_plan_prints_class_command_and_one_commit(self):
        entry = heal.class_for_step("cargo fmt")
        text = heal.plan(entry)
        self.assertIn("class: fmt", text)
        self.assertIn("command: cargo fmt --all", text)
        self.assertIn("one commit", text)

    def test_classify_step_cli(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = heal.main(["--classify-step", "cargo fmt --all -- --check"])
        self.assertEqual(rc, 0)
        self.assertEqual(out.getvalue().strip(), "fmt")
        self.assertEqual(heal.main(["--classify-step", "checks-shard (2)"]), 1)


class HeadGuardTest(unittest.TestCase):
    # Measured lane: PR #3706 carries issue/2178-adr-sources-reaudit (PR number != issue number).
    def state(self, **overrides):
        base = {"state": "OPEN", "isCrossRepository": False,
                "headRefName": "issue/2178-adr-sources-reaudit", "baseRefName": "main"}
        base.update(overrides)
        return base

    def test_open_same_repo_lane_numbered_by_its_issue_is_allowed(self):
        self.assertIsNone(heal.head_guard(self.state(), 3706))

    def test_a_lane_whose_issue_and_pr_numbers_match_is_still_allowed(self):
        self.assertIsNone(heal.head_guard(self.state(headRefName="issue/2101-queue-heal"), 2101))

    def test_closed_pr_is_refused(self):
        self.assertIn("not open", heal.head_guard(self.state(state="CLOSED"), 3706))

    def test_fork_is_refused(self):
        self.assertIn("fork", heal.head_guard(self.state(isCrossRepository=True), 3706))

    def test_main_is_refused(self):
        self.assertIn("default branch", heal.head_guard(self.state(headRefName="main"), 3706))

    def test_a_non_issue_head_is_refused(self):
        for ref in ("feature/x", "issue/x-fix", "issue/2178"):
            with self.subTest(ref=ref):
                self.assertIn("issue/<n>-*",
                              heal.head_guard(self.state(headRefName=ref), 3706))


class OncePerHeadTest(unittest.TestCase):
    def test_marker_refuses_a_repeat(self):
        sha = "a" * 40
        bodies = ["hello", f"<!-- queue-heal:{sha} -->\nhealed"]
        self.assertTrue(heal.already_healed(bodies, sha))
        self.assertFalse(heal.already_healed(bodies, "b" * 40))
        self.assertFalse(heal.already_healed([], sha))
        self.assertFalse(heal.already_healed(bodies, ""))

    def test_stale_head_is_detected(self):
        state = {"headRefOid": "NEW5678"}
        self.assertTrue(heal.stale_head(state, "old1234"))
        self.assertFalse(heal.stale_head(state, "new5678"))
        self.assertFalse(heal.stale_head(state, ""))


class LockDelegateTest(unittest.TestCase):
    """The lock heal's own invocation can actually run at all.

    It could not: the delegation passed `--apply` and nothing else, and `served-spec-lock.py`'s
    argparse refuses anything without `--event` (exit 2) before any apply runs, so the one heal
    that regenerates the lock never regenerated it.

    ⛔ It deliberately claims no verify id. The lock scenario is already bound by the test file
    beside this one, and a second file tagging the same id makes the binding AMBIGUOUS: the PR
    contract then refuses the pull request outright ("the tag appears in 2"), because it cannot
    tell which test would execute. These cases still run in this suite; they just do not claim it.
    The literal tag is absent here on purpose — writing it, even in a comment, is what the scanner
    counts.
    """

    class Args:
        pr = 2025
        repo = "nonagenticai/conveyor"

    def argv(self):
        return heal._lock_argv(self.Args(), {"headRefName": "issue/2025-lock"},
                               Path("scripts/ci/served-spec-lock.py"))

    def test_the_argv_carries_the_event_the_script_requires(self):
        argv = self.argv()
        self.assertIn("--apply", argv)
        self.assertIn("--event", argv)
        self.assertEqual(argv[argv.index("--event") + 1], "pull_request")

    def test_the_argv_names_the_head_and_the_pr(self):
        argv = self.argv()
        self.assertEqual(argv[argv.index("--head-ref") + 1], "issue/2025-lock")
        self.assertEqual(argv[argv.index("--pr") + 1], "2025")
        self.assertEqual(argv[argv.index("--repo") + 1], "nonagenticai/conveyor")

    def test_the_app_token_wins_over_the_repo_token(self):
        with mock.patch.dict(os.environ, {"HEAL_TOKEN": "app-token",
                                          "GH_TOKEN": "repo-token"}):
            self.assertEqual(heal._lock_env()["GH_TOKEN"], "app-token")

    def test_without_a_heal_token_the_ambient_token_is_kept(self):
        with mock.patch.dict(os.environ, {"GH_TOKEN": "repo-token"}, clear=True):
            self.assertEqual(heal._lock_env()["GH_TOKEN"], "repo-token")


class MarkerFailureTest(unittest.TestCase):
    """@verify=RIVER.5 — a heal whose one-heal marker cannot be posted says so.

    The marker comment is the only thing that stops this head being healed again, so a 403 on it
    used to look identical to a clean heal ("pushed") while every later run re-healed the same
    head. The push itself succeeded, so the exit stays 0 — the run summary carries the warning.
    """

    class Args:
        pr = 3706
        repo = "nonagenticai/conveyor"
        root = "/tmp/unused"

    class CP:
        def __init__(self, rc=0, out="", err=""):
            self.returncode, self.stdout, self.stderr = rc, out, err

    def run_heal(self, comment_rc, comment_err, head_ref="issue/2178-adr-sources-reaudit"):
        sha = "a" * 40
        calls = []

        def fake_sh(cmd, cwd=None, stdin=None, timeout=300):
            calls.append(cmd)
            if cmd[:3] == ["gh", "pr", "comment"]:
                return self.CP(rc=comment_rc, err=comment_err)
            if cmd[:2] == ["git", "-C"] and "rev-parse" in cmd:
                return self.CP(out=sha)
            return self.CP()

        entry = heal.class_for_step("cargo fmt")
        self.assertIsNotNone(entry)
        original, heal.sh = heal.sh, fake_sh
        try:
            out, err = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                rc = heal.commit_and_push(
                    self.Args(), {"headRefName": head_ref}, entry, "cargo fmt")
        finally:
            heal.sh = original
        self.calls = calls
        return rc, out.getvalue(), err.getvalue()

    def test_push_targets_the_cross_numbered_issue_lane(self):
        rc, _out, err = self.run_heal(0, "")
        self.assertEqual(rc, 0)
        self.assertEqual(err, "")
        pushes = [c for c in self.calls if c[:3] == ["git", "-C", "/tmp/unused"]
                  and "push" in c]
        self.assertEqual(
            pushes, [["git", "-C", "/tmp/unused", "push", "origin",
                      "HEAD:issue/2178-adr-sources-reaudit"]])

    def test_a_non_issue_head_is_refused_and_never_pushed(self):
        rc, _out, _err = self.run_heal(0, "", head_ref="feature/x")
        self.assertEqual(rc, 0)
        self.assertFalse(any("push" in c for c in self.calls), self.calls)

    def test_a_failed_marker_is_a_warning_not_a_clean_success(self):
        rc, out, err = self.run_heal(1, "HTTP 403: Resource not accessible by integration")
        self.assertEqual(rc, 0)
        self.assertIn("::warning", out)
        self.assertIn("403", out)
        self.assertNotIn("queue_heal: pushed " + "a" * 40 + "\n", out)
        self.assertIn("marker not posted", err)

    def test_a_posted_marker_is_a_clean_success(self):
        rc, out, err = self.run_heal(0, "")
        self.assertEqual(rc, 0)
        self.assertNotIn("::warning", out)
        self.assertIn("queue_heal: pushed " + "a" * 40, out)
        self.assertEqual(err, "")


class HealBatchTest(unittest.TestCase):
    """@verify=ci-flow.queue-batch.4 — a batch is healed only for exactly one verified PR."""

    def entries(self):
        GE = heal.queue_alarm.GroupEntry
        return (GE(998, "1" * 40, "a" * 40), GE(999, "2" * 40, "1" * 40))

    def test_one_implicated_pr_is_chosen_when_its_head_matches(self):
        changed = {998: {"served-spec.lock.json": "b1"}, 999: {"docs/x.md": "b2"}}
        blobs = {998: {"served-spec.lock.json": "b1"}, 999: {"docs/x.md": "b2"}}
        pr, refusal = heal.choose_heal_pr(
            self.entries(), changed, blobs,
            "served-spec lock (a stale lock must not merge)", "")
        self.assertEqual(pr, 998)
        self.assertEqual(refusal, "")

    def test_two_implicated_prs_refuse_to_push(self):
        changed = {998: {"served-spec.lock.json": "b1"}, 999: {"served-spec.lock.json": "b2"}}
        blobs = dict(changed)
        pr, refusal = heal.choose_heal_pr(
            self.entries(), changed, blobs,
            "served-spec lock (a stale lock must not merge)", "")
        self.assertIsNone(pr)
        self.assertIn("batch of 2 PRs", refusal)
        self.assertIn("#998", refusal)
        self.assertIn("#999", refusal)
        # Mutation control: flip the second PR off the lock file — now the first is uniquely
        # implicated, so the same helper must choose it instead of refusing.
        changed2 = {998: {"served-spec.lock.json": "b1"}, 999: {"docs/x.md": "b2"}}
        pr2, refusal2 = heal.choose_heal_pr(
            self.entries(), changed2, changed2,
            "served-spec lock (a stale lock must not merge)", "")
        self.assertEqual(pr2, 998)
        self.assertEqual(refusal2, "")

    def test_an_implicated_pr_moved_off_the_queued_commit_is_refused(self):
        changed = {998: {"served-spec.lock.json": "b1-new"}, 999: {"docs/x.md": "b2"}}
        blobs = {998: {"served-spec.lock.json": "b1-old"}, 999: {"docs/x.md": "b2"}}
        pr, refusal = heal.choose_heal_pr(
            self.entries(), changed, blobs,
            "served-spec lock (a stale lock must not merge)", "")
        # The refusal is about #998, so it must be posted on #998 — never on the ref PR #999.
        self.assertEqual(pr, 998)
        self.assertIn("#998", refusal)
        self.assertIn("does not match the queued commit", refusal)

    def test_fmt_batch_uses_the_log_paths_to_pick_the_owner(self):
        changed = {998: {"crates/foo/src.rs": "b1"}, 999: {"crates/bar/src.rs": "b2"}}
        blobs = {998: {"crates/foo/src.rs": "b1"}, 999: {"crates/bar/src.rs": "b2"}}
        log = "Diff in /home/runner/work/conveyor/conveyor/crates/foo/src.rs at line 3:\n"
        pr, refusal = heal.choose_heal_pr(self.entries(), changed, blobs, "cargo fmt", log)
        self.assertEqual(pr, 998)
        self.assertEqual(refusal, "")


class RefusalAndFallbackTest(unittest.TestCase):
    """Regression tests for the validator findings: no wrong label, no unverified heal."""

    def test_batch_refusal_comments_without_labelling(self):
        calls = []

        def fake_sh(cmd, **kw):
            calls.append(cmd)
            return subprocess.CompletedProcess(cmd, 0, "", "")

        args = SimpleNamespace(repo="test/repo", pr=999, dry_run=False)
        with mock.patch.object(heal, "sh", side_effect=fake_sh):
            heal.refuse(args, {"labels": []}, "batch ambiguous",
                        "served-spec lock (a stale lock must not merge)", add_label=False)
        flat = [" ".join(c) for c in calls]
        self.assertFalse(any("--add-label" in f or "label create" in f for f in flat), flat)
        self.assertTrue(any(f.startswith("gh pr comment 999") for f in flat), flat)

    def test_commit_less_entry_is_not_healed_unverified(self):
        GE = heal.queue_alarm.GroupEntry
        pr, refusal = heal.choose_heal_pr(
            (GE(998, "", ""),), {998: {"served-spec.lock.json": "b1"}}, {998: None},
            "served-spec lock (a stale lock must not merge)", "")
        self.assertEqual(pr, 998)
        self.assertIn("could not be verified", refusal)

    def test_unreadable_group_falls_back_to_a_refusal_not_a_heal(self):
        base = "a" * 40
        run = {"event": "merge_group", "conclusion": "failure",
               "head_branch": f"gh-readonly-queue/main/pr-999-{base}",
               "head_sha": "c" * 40}

        def fake_gh_json(args):
            if args[:2] == ["api", f"repos/{r}/actions/runs/123"]:
                return run
            return {}

        def fake_sh(cmd, **kw):
            if cmd[:2] == ["gh", "run"]:
                return subprocess.CompletedProcess(cmd, 0, "cargo fmt failed\n", "")
            return subprocess.CompletedProcess(cmd, 0, "", "")

        r = "test/repo"
        failed = subprocess.CompletedProcess(["gh"], 1, "", "boom")
        with mock.patch.object(heal, "gh_json", side_effect=fake_gh_json), \
                mock.patch.object(heal, "sh", side_effect=fake_sh), \
                mock.patch.object(heal.queue_alarm, "sh", return_value=failed):
            got = heal.derive_from_run(r, "123")
        self.assertIsNotNone(got)
        pr, _sha, _step, _cls, refusal = got
        self.assertEqual(pr, 999)
        self.assertIn("could not be resolved", refusal)


class MainRefusalWiringTest(unittest.TestCase):
    """The main() path must not label on a derived batch refusal, even when head_guard fails."""

    def _run_main(self, state):
        calls = []

        def fake_sh(cmd, **kw):
            calls.append(cmd)
            return subprocess.CompletedProcess(cmd, 0, "", "")

        with mock.patch.object(heal, "derive_from_run",
                               return_value=(999, "", "served-spec lock (a stale lock must not merge)",
                                             "red", "batch ambiguous")), \
                mock.patch.object(heal, "pr_state", return_value=state), \
                mock.patch.object(heal, "sh", side_effect=fake_sh):
            rc = heal.main(["--run", "123", "--apply", "--repo", "test/repo"])
        return rc, calls

    def test_derived_refusal_posts_comment_without_labelling(self):
        state = {"state": "OPEN", "headRefOid": "a" * 40, "headRefName": "issue/999-x",
                 "labels": [], "comments": [], "isCrossRepository": False, "body": ""}
        rc, calls = self._run_main(state)
        flat = [" ".join(c) for c in calls]
        self.assertEqual(rc, 0)
        self.assertTrue(any(f.startswith("gh pr comment 999") for f in flat), flat)
        self.assertFalse(any("--add-label" in f or f.startswith("gh label create") for f in flat),
                         flat)

    def test_derived_refusal_beats_a_labelling_head_guard_refusal(self):
        state = {"state": "CLOSED", "headRefOid": "a" * 40, "headRefName": "issue/999-x",
                 "labels": [], "comments": [], "isCrossRepository": False, "body": ""}
        rc, calls = self._run_main(state)
        flat = [" ".join(c) for c in calls]
        self.assertEqual(rc, 0)
        self.assertTrue(any(f.startswith("gh pr comment 999") for f in flat), flat)
        self.assertFalse(any("--add-label" in f or f.startswith("gh label create") for f in flat),
                         flat)


if __name__ == "__main__":
    unittest.main(verbosity=2)
