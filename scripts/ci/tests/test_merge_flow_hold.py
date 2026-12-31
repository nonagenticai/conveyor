#!/usr/bin/env python3
"""The `hold` label keeps a PR out of the merge queue (scripts/ci/merge_flow.py, queue_alarm.py).

# @verify=MQHOLD.1 a green PR with `hold` is not enqueued on either readiness path; without the label it is
# @verify=MQHOLD.2 a PR whose labels cannot be read is not enqueued and the sweep reports an error
# @verify=MQHOLD.3 a `hold` label added after the PR list was read is seen in the last read before the enqueue
# @verify=MQHOLD.4 once `hold` is removed the same PR is enqueued
# @verify=MQHOLD.5 a PR that got `hold` while queued is reported as such and is not dequeued
# @verify=MQHOLD.6 the report ends with the PRs that are green but held, and only those
# @verify=MQHOLD.7 a green infrastructure re-run never re-enqueues a held PR or one with unreadable labels

Offline, on the fixtures of test_merge_flow.py: a fake `gh` and a real temporary git repository.

Usage: python3 scripts/ci/tests/test_merge_flow_hold.py [HoldSweep.test_...]
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import queue_alarm as qa  # noqa: E402
import test_merge_flow as mf  # noqa: E402


def labels(*names: str) -> list[dict]:
    return [{"id": "LA_1", "name": name, "description": "", "color": "b60205"} for name in names]


UNREADABLE = {"absent": {}, "null": {"labels": None}, "not a list": {"labels": "hold"},
              "no name": {"labels": [{"id": "LA_1"}]}}


class HoldSweep(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = Path(tempfile.mkdtemp(prefix="merge-flow-hold-"))
        cls.fx = mf.build_git(cls.tmp)

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def state(self, *, fallback: bool = True, red=()) -> dict:
        """#202 and #303, both green and MERGEABLE on main: only a label can keep one out.

        `fallback` is the path of the live sweep, whose token cannot read classic protection.
        """
        a, b = self.fx["sha202"], self.fx["sha303"]
        st = mf.base_state(
            prs=[mf.prl(202, a, "issue/202-ready"), mf.prl(303, b, "issue/303-ready")],
            pr_views={"202": mf.pr_view(a, "issue/202-ready"),
                      "303": mf.pr_view(b, "issue/303-ready")},
            check_runs={a: mf.check_runs_for(a, failing=red), b: mf.check_runs_for(b)})
        st["protection_403"] = fallback
        return st

    def hold(self, st: dict, *names: str) -> None:
        st["prs"][0]["labels"] = labels(*names)
        st["labels_now"] = {"202": {"labels": labels(*names)}}

    def sweep(self, st: dict, mode: str = "--apply"):
        env, _, calls = mf.make_env(self.tmp, st)
        out = subprocess.run(
            [sys.executable, str(mf.ROOT / "scripts/ci/merge_flow.py"), "--repo", mf.REPO,
             "--dir", str(self.fx["checkout"]), mode],
            env=env, capture_output=True, text=True, timeout=300)
        self.calls = mf.calls(calls)
        self.enqueued = [c["pr"] for c in self.calls if c["op"] == "enqueue"]
        return out

    def line(self, out, start: str) -> str:
        return next((x for x in out.stdout.splitlines() if x.startswith(start)), "")

    def test_a_held_pr_is_not_enqueued(self):  # MQHOLD.1
        for fallback in (True, False):
            for mode in ("--apply", "--dry-run"):
                with self.subTest(fallback=fallback, mode=mode):
                    st = self.state(fallback=fallback)
                    self.hold(st, "T3", "hold")
                    out = self.sweep(st, mode)
                    self.assertEqual(out.returncode, 0, out.stderr)
                    self.assertEqual(self.enqueued, ["303"] if mode == "--apply" else [])
                    self.assertIn("PR #202: held", out.stdout)
                    self.assertIn("`hold`", self.line(out, "PR #202:"))
                    self.assertIn("enqueue", self.line(out, "PR #303:"))

    def test_another_label_does_not_hold(self):  # MQHOLD.1
        st = self.state()
        self.hold(st, "household", "on-hold-review")
        self.sweep(st)
        self.assertEqual(self.enqueued, ["202", "303"])

    def test_a_held_pr_on_a_project_branch_is_not_offered_for_a_direct_merge(self):  # MQHOLD.1
        mf.git(self.fx["work"], "push", "-q", "origin",
               f"{self.fx['main_tip']}:refs/heads/project/T1")
        st = self.state()
        st["prs"][0]["baseRefName"] = "project/T1"
        self.hold(st, "hold")
        out = self.sweep(st)
        self.assertIn("PR #202: held", out.stdout)
        self.assertNotIn("merge this PR directly", out.stdout)

    def test_unreadable_labels_are_not_enqueued(self):  # MQHOLD.2
        for name, value in UNREADABLE.items():
            for stage in ("list", "last read"):
                with self.subTest(labels=name, stage=stage):
                    st = self.state()
                    if stage == "list":
                        st["prs"][0].pop("labels")
                        st["prs"][0].update(value)
                    else:
                        st["labels_now"] = {"202": value}
                    out = self.sweep(st)
                    self.assertEqual(self.enqueued, ["303"])
                    self.assertEqual(out.returncode, 1, out.stdout)
                    self.assertRegex(out.stderr, r"PR #202: ERROR .*labels are unreadable")

    def test_a_label_added_after_the_list_was_read(self):  # MQHOLD.3
        for fallback in (True, False):
            with self.subTest(fallback=fallback):
                st = self.state(fallback=fallback)
                st["labels_now"] = {"202": {"labels": labels("hold")}}
                out = self.sweep(st)
                self.assertEqual(out.returncode, 0, out.stderr)
                self.assertEqual(self.enqueued, ["303"])
                self.assertIn("PR #202: held", out.stdout)
                self.assertIn("#202", self.line(out, "green but held:"))
                # The label read is the last call before the mutation.
                ops = [c for c in self.calls if c.get("pr") == "303"]
                at = next(i for i, c in enumerate(ops) if c["op"] == "enqueue")
                self.assertIn("labels", ops[at - 1].get("fields", ""), ops)

    def test_the_pr_is_eligible_again_without_the_label(self):  # MQHOLD.4
        st = self.state()
        self.hold(st, "hold")
        self.sweep(st)
        self.assertNotIn("202", self.enqueued)
        self.hold(st, "T3")
        self.sweep(st)
        self.assertIn("202", self.enqueued)

    def test_a_pr_held_while_queued_is_reported(self):  # MQHOLD.5
        for fallback in (True, False):
            with self.subTest(fallback=fallback):
                st = self.state(fallback=fallback)
                self.hold(st, "hold")
                st["queue"]["202"] = {"position": 2, "state": "AWAITING_CHECKS"}
                out = self.sweep(st)
                self.assertEqual(out.returncode, 0, out.stderr)
                self.assertIn("already in the merge queue", self.line(out, "PR #202: held"))
                self.assertIn("#202", self.line(out, "HELD BUT ALREADY IN THE MERGE QUEUE:"))
                self.assertNotIn("#202", self.line(out, "green but held:"))

    def test_the_report_lists_green_but_held(self):  # MQHOLD.6
        st = self.state()
        self.hold(st, "hold")
        self.assertIn("green but held: #202 ", self.sweep(st).stdout)
        st = self.state(red=("checks",))
        self.hold(st, "hold")
        out = self.sweep(st)
        self.assertIn("green but held: none", out.stdout)
        self.assertIn("checks failure", self.line(out, "PR #202: held"))
        self.assertIn("green but held: none", self.sweep(self.state()).stdout)


class HoldAlarm(unittest.TestCase):  # MQHOLD.7
    """A green infrastructure re-run re-enqueues the same head; `hold` must stop that too."""

    HEAD = "a" * 40

    def green(self, listed: dict, now: dict):
        """Run infra_green with gh replaced; returns (enqueue mutations, comment)."""
        state = {"state": "OPEN", "isCrossRepository": False, "headRefName": "issue/7-x",
                 "headRefOid": self.HEAD, "comments": [], "body": "", **listed}
        mutations, comments = [], []

        def fake_gh_json(args, *_, **__):
            if args[:2] == ["pr", "view"]:
                return {"id": "PR_7", **now}
            mutations.append(args)
            return {}

        def fake_sh(args, *_, stdin=None, **__):
            if args[:3] == ["gh", "pr", "comment"]:
                comments.append(stdin)
            return subprocess.CompletedProcess(args, 0, "", "")

        with mock.patch.object(qa, "gh_json", fake_gh_json), \
                mock.patch.object(qa, "sh", fake_sh), mock.patch("builtins.print"), \
                mock.patch.dict(os.environ, {"ENQUEUE_TOKEN": "app", "GH_TOKEN": "workflow",
                                             "GITHUB_TOKEN": "workflow"}):
            qa.infra_green(mock.Mock(repo="o/r", dry_run=False), {"databaseId": 1}, 7, state,
                           self.HEAD, self.HEAD, head_match=True, group_size=1)
        return mutations, comments[0]

    def test_without_the_label_the_head_is_re_enqueued(self):
        mutations, comment = self.green({"labels": labels("queue-infra")}, {"labels": []})
        self.assertEqual(len(mutations), 1)
        self.assertIn("re-enqueued once", comment)

    def test_a_held_pr_is_not_re_enqueued(self):
        held, free = {"labels": labels("hold")}, {"labels": []}
        for listed, now in ((held, held), (free, held)):
            with self.subTest(listed=listed, now=now):
                mutations, comment = self.green(listed, now)
                self.assertEqual(mutations, [])
                self.assertIn("`hold`", comment)
                self.assertNotIn("by hand", comment)
                self.assertNotIn("next push", comment)  # a push does not lift `hold`

    def test_unreadable_labels_are_not_re_enqueued(self):
        for value in UNREADABLE.values():
            for listed, now in ((value, {"labels": []}), ({"labels": []}, value)):
                with self.subTest(listed=listed, now=now):
                    mutations, comment = self.green(listed, now)
                    self.assertEqual(mutations, [])
                    self.assertIn("labels are unreadable", comment)


if __name__ == "__main__":
    unittest.main()
