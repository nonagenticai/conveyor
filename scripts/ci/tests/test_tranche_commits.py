#!/usr/bin/env python3
"""Offline fixtures for what a tranche may bring to main (#4626).

# @verify=TRCOM.1 every commit of a tranche comes from a merged project PR or a merged sync, and a stray commit is refused by name
# @verify=TRCOM.2 a tranche branch has exactly the name that the record gives its tranche
"""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts/ci"))

import branch_model  # noqa: E402

REPO, TRANCHE = "nonagenticai/conveyor", "tranche/0-tranche-0"
RECORD = {"tranches": [{"id": "t0", "number": 0, "name": "Tranche 0", "state": "authorised"}, {"id": "t1", "number": 1, "name": "Tranche 1", "state": "planned"}],
          "projects": [{"id": "a", "key": "ALPHA", "status": "active", "meta": {"tranche": 0}}, {"id": "b", "key": "BETA", "status": "active", "meta": {"tranche": 1}}],
          "wbs_nodes": []}


class Commits(unittest.TestCase):
    def setUp(self):
        box = tempfile.TemporaryDirectory()
        self.addCleanup(box.cleanup)
        self.box = Path(box.name)
        self.dir = self.box / "repo"
        self.dir.mkdir()
        self.pulls = []
        self.git("init", "-q", "-b", "main")
        self.commit("start")
        self.git("branch", "tranche")
        self.commit("on main")
        self.git("switch", "-q", "tranche")
        self.landed(12, "project/ALPHA", self.commit("project ALPHA (#12)"))

    def git(self, *args):
        env = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null"}
        done = subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.hooksPath=/dev/null", *args],
                              cwd=self.dir, capture_output=True, text=True, env=env)
        self.assertEqual(done.returncode, 0, f"git {args}: {done.stdout}{done.stderr}")
        return done.stdout.strip()

    def commit(self, message):
        name = message.replace(" ", "-").replace("/", "-")
        (self.dir / name).write_text(message)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD")

    def landed(self, number, head, sha, **change):
        self.pulls.append({"number": number, "merged_at": "2027-01-04T07:00:00Z", "merge_commit_sha": sha, "head_ref": head,
                           "head_repo": REPO, "base_ref": TRANCHE, **change})

    def sync(self, number=14, head="sync/0-main"):
        """The branch of a sync, merged with a merge commit as GitHub does it."""
        self.git("switch", "-q", "-c", "sync")
        self.git("merge", "-q", "--no-ff", "-m", "merge main", "main")
        inner = self.git("rev-parse", "HEAD")
        self.git("switch", "-q", "tranche")
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #{number}", "sync")
        self.landed(number, head, self.git("rev-parse", "HEAD"))
        return inner

    def judge(self, gh=0, tranche=TRANCHE):
        (self.box / "record.json").write_text(json.dumps(RECORD))
        (self.box / "rows").write_text("".join(json.dumps(row) + "\n" for row in self.pulls))
        stub = self.box / "gh"
        stub.write_text(f"#!/bin/sh\ncat {self.box / 'rows'}\nexit {gh}\n")
        stub.chmod(0o755)
        done = subprocess.run([sys.executable, str(ROOT / "scripts/ci/tranche_commits.py"), "--repo", REPO, "--tranche", tranche, "--head", "tranche",
                               "--main", "main", "--record", str(self.box / "record.json")], cwd=self.dir, capture_output=True, text=True,
                              env={**os.environ, "PATH": f"{self.box}:{os.environ['PATH']}", "GH_RETRY_DELAY": "0"})
        return done.returncode, done.stdout + done.stderr

    def refused(self, code, *words):
        got, out = self.judge()
        self.assertEqual(got, 1, out)
        for word in (code, *words):
            self.assertIn(word, out)
        return out

    def test_project_prs_and_a_sync_are_enough(self):
        """@verify=TRCOM.1"""
        self.assertEqual(self.judge()[0], 0, self.judge()[1])
        self.sync()
        code, out = self.judge()
        self.assertEqual((code, "all 3 commit(s)" in out), (0, True), out)

    def test_one_stray_commit_is_refused_by_name(self):
        """@verify=TRCOM.1"""
        stray = self.commit("pushed past every check")
        after = self.commit("project ALPHA again (#13)")
        self.landed(13, "project/ALPHA", after)
        out = self.refused("tranche_stray_commit", stray, "pushed past every check")
        self.assertEqual(out.count("tranche_stray_commit"), 1, out)

    def test_a_stray_commit_below_a_sync_is_still_seen(self):
        """@verify=TRCOM.1"""
        stray = self.commit("before the sync")
        self.sync()
        self.assertEqual(self.refused("tranche_stray_commit", stray).count("tranche_stray_commit"), 1)

    def test_a_commit_on_the_side_of_a_sync_is_not_main(self):
        """@verify=TRCOM.1"""
        self.git("switch", "-q", "-c", "side", "main")
        stray = self.commit("smuggled beside main")
        self.git("switch", "-q", "tranche")
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #14", "side")
        self.landed(14, "sync/0-main", self.git("rev-parse", "HEAD"))
        self.refused("tranche_stray_commit", stray)

    def test_only_a_merged_pull_request_of_this_tranche_vouches(self):
        """@verify=TRCOM.1"""
        sha = self.pulls[0]["merge_commit_sha"]
        for name, change in (("not merged", {"merged_at": None}), ("into another branch", {"base_ref": "tranche/1-tranche-1"}),
                             ("from a fork", {"head_repo": "guest/conveyor"}), ("from an issue branch", {"head_ref": "issue/12-x"}),
                             ("from a package branch", {"head_ref": "wp/ALPHA-11111111-x"}), ("from the sync of another tranche", {"head_ref": "sync/1-main"}),
                             ("that left another commit", {"merge_commit_sha": "7" * 40})):
            with self.subTest(name):
                before, self.pulls[0] = self.pulls[0], {**self.pulls[0], **change}
                self.refused("tranche_stray_commit", sha)
                self.pulls[0] = before

    def test_a_project_of_another_tranche_is_named(self):
        """@verify=TRCOM.1"""
        sha = self.commit("project BETA (#15)")
        self.landed(15, "project/BETA", sha)
        self.refused("tranche_foreign_project", sha, "PR #15 of project/BETA")

    def test_no_answer_is_no_pass(self):
        """@verify=TRCOM.1"""
        self.assertEqual(self.judge(gh=1)[0], 2)

    def test_the_ci_job_runs_it_for_a_tranche(self):
        """@verify=TRCOM.1"""
        flow = (ROOT / ".github/workflows/ci-public.yml").read_text()
        job = flow[flow.index("\n  branch-model:"):flow.index("\n  pr-contract:")]
        step = job[job.index("tranche/*)"):job.index("sync/*)")]
        self.assertIn('python3 scripts/ci/tranche_commits.py --repo "$REPO" --tranche "$HEAD_REF" --head "$HEAD_SHA"', step)
        self.assertIn('--main refs/remotes/origin/main --record "$work/live-record"', step)
        self.assertNotIn("|| true", step)

    def test_the_name_is_the_name_of_the_record(self):
        """@verify=TRCOM.2"""
        def codes(head, base, record=RECORD):
            return [gap.code for gap in branch_model.pr_target_gaps(head, base, record)]
        self.assertEqual(codes(TRANCHE, "main"), [])
        self.assertEqual(codes("project/ALPHA", TRANCHE), [])
        self.assertEqual(codes("sync/0-main", TRANCHE), [])
        for name in ("tranche/0-x", "tranche/0-tranche-1", "tranche/0-tranche-0-hotfix", "tranche/00-tranche-0"):
            self.assertEqual(codes(name, "main"), ["tranche_name_wrong"], name)
            self.assertEqual(codes("project/ALPHA", name), ["tranche_name_wrong"], name)
            self.assertEqual(codes("sync/0-main", name), ["tranche_name_wrong"], name)
        self.assertEqual(codes("tranche/7-tranche-7", "main"), ["unknown_tranche"])
        self.assertIn(TRANCHE, branch_model.pr_target_gaps("tranche/0-x", "main", RECORD)[0].message)
        for name in (None, "", "—"):
            self.assertEqual(codes(TRANCHE, "main", {**RECORD, "tranches": [{"number": 0, "name": name}]}), ["tranche_name_missing"], name)
        # The one tranche whose name has more than a number, as the live record has it.
        self.assertEqual(branch_model.tranche_branch({"number": 17, "name": "Tranche 17 — Architecture buildout"}), "tranche/17-tranche-17-architecture-buildout")


if __name__ == "__main__":
    unittest.main()
