#!/usr/bin/env python3
"""Unit tests for scripts/ci/queue_alarm.py — the parser, the ref, and the attribution rule.

# @verify=ci-flow.queue-audit.1 an unreadable base branch returns ref-fallback, never last-entry compare
# @verify=ci-flow.queue-audit.2 inherited-content files are unverifiable (None), not True
# @verify=ci-flow.queue-audit.5 a subprocess timeout is rc 124 / RuntimeError, not a traceback
# @verify=ci-flow.queue-audit.6 a PR with two chain commits is one entry spanning both

The fixtures are the real shapes: a `checks-shard (2)` log line from run 46842798928 (the
2026-12-02 tenant_erase red), the width-padded line from run 47272169340 (#1490), and the
`##[error]` fallback a non-nextest job produces.
"""

import importlib.util
import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
MODULE = HERE.parent / "queue_alarm.py"
spec = importlib.util.spec_from_file_location("queue_alarm", MODULE)
qa = importlib.util.module_from_spec(spec)
sys.modules["queue_alarm"] = qa
spec.loader.exec_module(qa)

NEXTEST_FAIL = (
    "checks-shard (2)\tcargo nextest (pinned)\t2026-12-02T08:58:47.5076790Z "
    "        FAIL [   0.579s] (2047/2570) conveyor-licenses::tenant_erase "
    "the_execute_destroys_every_row_and_replays_idempotently\n"
    "checks-shard (2)\tcargo nextest (pinned)\t2026-12-02T08:58:47.5115363Z "
    "    thread 'the_execute_destroys_every_row_and_replays_idempotently' (31842) "
    "panicked at apps/licenses/tests/tenant_erase.rs:346:5:\n"
)

# The production shape (#1490): nextest right-aligns the running count to the total's width, so
# the line carries `( 192/1521)` — two spaces after `(`. Run 47272169340 measured this red.
NEXTEST_PADDED = (
    "checks-shard (1)\tcargo nextest (pinned)\t2026-12-04T05:31:42.0000000Z "
    "        FAIL [   2.148s] ( 192/1521) conveyor-actions::dev_family "
    "dev_merge_requests_the_merge_gate\n"
    "checks-shard (1)\tcargo nextest (pinned)\t2026-12-04T05:31:42.1000000Z "
    "    thread 'dev_merge_requests_the_merge_gate' (20815) "
    "panicked at crates/actions/tests/dev_family.rs:448:5:\n"
)

JOB_ERROR = "design-pack\tcheck\t2026-12-02T06:15:31.2279540Z ##[error]Process completed with exit code 1.\n"


class ParseFailed(unittest.TestCase):
    def test_a_nextest_failure_names_the_crate_test_and_source(self):
        """Verify: queue-alarm-P1.2 — the existing unpadded fixture still parses."""
        got = qa.parse_failed(NEXTEST_FAIL)
        self.assertEqual(got["crate"], "conveyor-licenses")
        self.assertEqual(got["binary"], "tenant_erase")
        self.assertEqual(got["test"], "the_execute_destroys_every_row_and_replays_idempotently")
        self.assertEqual(got["source"], "apps/licenses/tests/tenant_erase.rs:346")

    def test_a_padded_nextest_failure_names_the_crate_test_and_source(self):
        """Verify: queue-alarm-P1.1 — the production-shaped padded line parses."""
        got = qa.parse_failed(NEXTEST_PADDED)
        self.assertEqual(got["crate"], "conveyor-actions")
        self.assertEqual(got["binary"], "dev_family")
        self.assertEqual(got["test"], "dev_merge_requests_the_merge_gate")
        self.assertEqual(got["source"], "crates/actions/tests/dev_family.rs:448")

    def test_a_non_nextest_failure_falls_back_to_the_error_line(self):
        got = qa.parse_failed(JOB_ERROR)
        self.assertNotIn("crate", got)
        self.assertIn("Process completed with exit code 1", got["error"])

    def test_an_unparseable_log_is_an_empty_detail_not_a_crash(self):
        self.assertEqual(qa.parse_failed(""), {})
        self.assertEqual(qa.parse_failed("random output\n"), {})


class QueueRef(unittest.TestCase):
    def test_the_pr_and_the_group_base_are_read_from_the_merge_queue_ref(self):
        m = qa.REF_RE.search("gh-readonly-queue/main/pr-1210-22004695bea0a8caab04dcb74ce6b1d3376a41be")
        self.assertIsNotNone(m)
        self.assertEqual(m.group("n"), "1210")
        # The ref's trailing sha is the group BASE commit (measured live 2026-12-15 on PRs
        # 2612/2564/2572); the run's headSha is the synthetic squash chain tip.
        self.assertEqual(m.group("sha"), "22004695bea0a8caab04dcb74ce6b1d3376a41be")
        self.assertIsNone(qa.REF_RE.search("issue/1210-licence-erase"))


class Marker(unittest.TestCase):
    def test_the_marker_dedups_by_the_run_head(self):
        marker = qa.MARKER.format(head="aa31e6d6").strip()
        self.assertTrue(qa.has_marker(["please look", marker + "\nbody"], marker))
        self.assertFalse(qa.has_marker(["please look"], marker))


class CommentBody(unittest.TestCase):
    RUN = {"databaseId": 47199841055, "url": "https://example.invalid/run", "headSha": "aa31e6d6"}
    PARSED = {"crate": "conveyor-licenses", "binary": "tenant_erase",
              "test": "the_execute_destroys_every_row_and_replays_idempotently",
              "source": "apps/licenses/tests/tenant_erase.rs:346", "dir": "apps/licenses"}
    ENQUEUED = "d6d7c9ce25b4d8d80211d134b432f6ef68d4dafa"   # the run measured this head
    CURRENT = "c5976ba8f755f58ecd96b6f5d2b64b3b66e98a1a"    # the PR's head after the fix

    def test_a_stale_head_names_both_heads_and_drops_the_culprit_claim(self):
        body = qa.comment_body(self.RUN, 1413, ["checks-shard (2)"], self.PARSED, True,
                               "nonagenticai/conveyor", self.ENQUEUED, self.CURRENT)
        self.assertIn(self.ENQUEUED, body)
        self.assertIn(self.CURRENT, body)
        self.assertIn("cannot be attributed", body)
        self.assertNotIn("likely cause", body)

    def test_a_current_head_keeps_the_culprit_claim(self):
        body = qa.comment_body(self.RUN, 1413, ["checks-shard (2)"], self.PARSED, True,
                               "nonagenticai/conveyor", self.CURRENT, self.CURRENT)
        self.assertIn("likely cause", body)
        self.assertNotIn("cannot be attributed", body)

    def test_a_padded_failure_names_its_test_and_source(self):
        """Verify: queue-alarm-P2.1 — the padded line reaches the comment as crate::test."""
        parsed = qa.parse_failed(NEXTEST_PADDED)
        parsed["dir"] = "crates/actions"
        body = qa.comment_body(self.RUN, 1423, ["checks-shard (1)"], parsed, True,
                               "nonagenticai/conveyor", self.CURRENT, self.CURRENT)
        self.assertIn("conveyor-actions::dev_family", body)
        self.assertIn("dev_merge_requests_the_merge_gate", body)
        self.assertIn("crates/actions/tests/dev_family.rs:448", body)
        self.assertIn("likely cause", body)
        self.assertNotIn("could not be mapped", body)


class Attribution(unittest.TestCase):
    def test_a_file_under_the_directory_attributes_the_pr(self):
        self.assertTrue(qa.changed_under(
            ["apps/licenses/src/router/tenant_erase.rs", "docs/README.md"], "apps/licenses"))
        self.assertFalse(qa.changed_under(
            ["apps/server/src/lib.rs", "docs/README.md"], "apps/licenses"))
        # A sibling directory sharing the prefix must not match.
        self.assertFalse(qa.changed_under(["apps/licenses2/x.rs"], "apps/licenses"))


BASE = "a" * 40
C1 = "1" * 40
C2 = "2" * 40


def two_pr_compare():
    """The batch shape: two squash commits on base, oldest first, ref names the last."""
    return {
        "commits": [
            {"sha": C1, "commit": {"message": "foo: first entry (#998)\n"}},
            {"sha": C2, "commit": {"message": "bar: second entry (#999)\n"}},
        ]
    }


def chained_two_pr_compare():
    """The live HEADGREEN shape (measured 2026-12-15, run 49507344634): each entry commit has
    the previous entry commit as its first parent, and the base branch merge-base is BASE."""
    return {
        "merge_base_commit": {"sha": BASE},
        "commits": [
            {"sha": C1, "parents": [{"sha": BASE}],
             "commit": {"message": "foo: first entry (#998)\n"}},
            {"sha": C2, "parents": [{"sha": C1}],
             "commit": {"message": "bar: second entry (#999)\n"}},
        ],
    }


def states_for(*prs):
    return {n: {"headRefOid": f"{n:040x}", "labels": [], "comments": [], "body": "",
                "state": "OPEN", "headRefName": f"issue/{n}-x"} for n in prs}


class GroupBlame(unittest.TestCase):
    def test_a_red_in_the_first_entry_of_a_two_pr_batch_blames_that_entry(self):
        """@verify=ci-flow.queue-batch.1 — ref names the last PR, blame lands on the first."""
        entries = tuple(qa.entries_from_compare(999, BASE, two_pr_compare()))
        self.assertEqual([e.pr for e in entries], [998, 999])
        self.assertEqual(entries[0].parent, BASE)
        self.assertEqual(entries[1].parent, C1)
        changed = {998: {"crates/foo/src.rs": "blob1"}, 999: {"docs/readme.md": "blob2"}}
        blobs = {998: {"crates/foo/src.rs": "blob1"}, 999: {"docs/readme.md": "blob2"}}
        blames, roles, culprit = qa.plan_attribution(
            entries, states_for(998, 999), changed, blobs, "crates/foo")
        self.assertEqual(culprit, 998)
        self.assertEqual(roles[998], "culprit")
        self.assertEqual(roles[999], "victim")
        self.assertEqual(qa.label_target(blames, culprit), 998)
        # Mutation control: remove the culprit entry's touching file — no label may be chosen.
        changed2 = {998: {"docs/readme.md": "blobX"}, 999: {"docs/readme.md": "blob2"}}
        blobs2 = {998: {"docs/readme.md": "blobX"}, 999: {"docs/readme.md": "blob2"}}
        blames2, _roles2, culprit2 = qa.plan_attribution(
            entries, states_for(998, 999), changed2, blobs2, "crates/foo")
        self.assertIsNone(culprit2)
        self.assertIsNone(qa.label_target(blames2, culprit2))

    def test_unreadable_group_api_falls_back_to_the_ref_without_a_label(self):
        """@verify=ci-flow.queue-batch.2 — ref fallback records the source and labels nothing."""
        failed = subprocess.CompletedProcess(["gh"], 1, "", "boom")
        with mock.patch.object(qa, "sh", return_value=failed):
            group = qa.resolve_group("test/repo", 999, BASE, C2)
        self.assertEqual(group.source, "ref-fallback")
        self.assertEqual([e.pr for e in group.entries], [999])
        self.assertEqual(group.entries[0].commit, "")
        changed = {999: {"crates/foo/src.rs": "blob1"}}
        blobs = {999: None}
        blames, _roles, culprit = qa.plan_attribution(
            group.entries, states_for(999), changed, blobs, "crates/foo")
        self.assertIsNone(blames[0].head_match)
        self.assertIsNone(qa.label_target(blames, culprit))
        # Mutation control: if the fallback were treated as verified, the ref PR WOULD be labelled.
        fake_blames = [qa.Blame(b.pr, b.entry, b.state, b.current, b.files, b.implicated, True)
                       for b in blames]
        self.assertEqual(qa.label_target(fake_blames, culprit), 999)

    def test_ambiguous_batch_comments_without_labelling_either_pr(self):
        """@verify=ci-flow.queue-batch.3 — two implicated entries: comments only, no label."""
        entries = tuple(qa.entries_from_compare(999, BASE, two_pr_compare()))
        changed = {998: {"crates/foo/a.rs": "b1"}, 999: {"crates/foo/b.rs": "b2"}}
        blobs = {998: {"crates/foo/a.rs": "b1"}, 999: {"crates/foo/b.rs": "b2"}}
        blames, roles, culprit = qa.plan_attribution(
            entries, states_for(998, 999), changed, blobs, "crates/foo")
        self.assertIsNone(culprit)
        self.assertEqual(roles[998], "ambiguous")
        self.assertEqual(roles[999], "ambiguous")
        self.assertIsNone(qa.label_target(blames, culprit))
        rows = [{"pr": b.pr, "implicated": b.implicated, "head_match": b.head_match}
                for b in blames]
        body = qa.comment_body(
            {"databaseId": 1, "url": "u", "headSha": C2}, 998, ["checks-shard (1)"],
            {"crate": "conveyor-foo", "binary": "x", "test": "t", "dir": "crates/foo"},
            True, "test/repo", C1, blames[0].current, group_rows=rows,
            role="ambiguous", head_match=True, group_source="compare+title",
            dir_name="crates/foo")
        self.assertIn("More than one entry", body)
        self.assertIn("#998", body)
        self.assertIn("#999", body)

    def test_an_unverified_culprit_head_names_no_label(self):
        body = qa.comment_body(
            {"databaseId": 1, "url": "u", "headSha": "abc"}, 998, ["checks-shard (1)"],
            {"crate": "conveyor-foo", "binary": "x", "test": "t", "dir": "crates/foo"},
            True, "test/repo", "c" * 40, "d" * 40, role="culprit", head_match=None,
            group_source="compare+title", dir_name="crates/foo")
        self.assertIn("could not be verified", body)
        self.assertNotIn("likely cause", body)


class HeadMatchBaseModified(unittest.TestCase):
    def test_a_base_modified_shared_file_is_unverifiable_not_false_stale(self):
        entry = {"shared.txt": "merged-blob", "crates/foo/src.rs": "x"}
        pr = {"shared.txt": "pr-head-blob", "crates/foo/src.rs": "x"}
        # The queue blob is the merge result, so blob equality cannot verify the head:
        # fail closed to None (no label, no heal) instead of returning True.
        self.assertIsNone(qa.head_matches_blobs(entry, pr, {"shared.txt"}))
        # Mutation control: without the base-changed file set the same input reads stale.
        self.assertFalse(qa.head_matches_blobs(entry, pr, set()))
        # A changed-file list mismatch is still stale even with base changes.
        self.assertFalse(qa.head_matches_blobs(entry, {"crates/foo/src.rs": "x"}, {"shared.txt"}))
        self.assertIsNone(qa.head_matches_blobs(None, pr, set()))
        self.assertIsNone(qa.head_matches_blobs(entry, pr, None))
        # A later entry's merge can also differ from its PR head when an EARLIER entry touched
        # the same file; that intersection is unverifiable too (fail closed None).
        earlier = {"shared.txt", "shared-by-entry1.md"}
        self.assertIsNone(qa.head_matches_blobs(entry, pr, {"shared.txt"}))
        self.assertIsNone(qa.head_matches_blobs(
            {"shared-by-entry1.md": "merged", "crates/foo/src.rs": "x"},
            {"shared-by-entry1.md": "pr2", "crates/foo/src.rs": "x"},
            earlier))

    def test_entry_head_match_uses_earlier_entry_files(self):
        entry = qa.GroupEntry(100, "c" * 40, "d" * 40)
        blobs = {"shared.txt": "merged-blob", "only2.rs": "x"}
        changed = {"shared.txt": "pr2-blob", "only2.rs": "x"}
        with mock.patch.object(qa, "entry_file_blobs", return_value=blobs), \
                mock.patch.object(qa, "base_changed_files", return_value=set()) as bcf:
            self.assertIsNone(qa.entry_head_match("test/repo", entry, "e" * 40,
                                                  changed, extra_changed={"shared.txt"}))
            # The base for the inherited-content diff is the entry's own parent commit, not the
            # run's ref suffix (which for an earlier entry is its own or a later commit).
            bcf.assert_called_with("test/repo", entry.parent, "e" * 40)
            # Mutation control: without the earlier-entry file set the same input is stale.
            self.assertFalse(qa.entry_head_match("test/repo", entry, "e" * 40,
                                                 changed, extra_changed=None))


class ChainedGroup(unittest.TestCase):
    """Live HEADGREEN chains each entry commit on the previous one. The ref suffix (run base_sha)
    is the PREVIOUS entry's commit, so compare(base_sha...head) sees only the last entry; the
    group must be resolved against the base branch."""

    def test_a_chained_group_resolves_every_entry_from_the_base_branch(self):
        ok = subprocess.CompletedProcess(["gh"], 0, __import__("json").dumps(
            chained_two_pr_compare()), "")
        with mock.patch.object(qa, "sh", return_value=ok) as fake:
            group = qa.resolve_group("test/repo", 999, C1, C2, base_branch="main")
        self.assertEqual(group.source, "compare+title")
        self.assertEqual([e.pr for e in group.entries], [998, 999])
        self.assertEqual(group.entries[0].parent, BASE)
        self.assertEqual(group.entries[1].parent, C1)
        calls = [" ".join(c.args[0]) for c in fake.call_args_list]
        self.assertTrue(any(f"compare/main...{C2}" in c for c in calls), calls)
        # Mutation control: without the base branch the resolver asked only base_sha...head.
        with mock.patch.object(qa, "sh", return_value=subprocess.CompletedProcess(
                ["gh"], 0, __import__("json").dumps({
                    "commits": [{"sha": C2, "parents": [{"sha": C1}],
                                 "commit": {"message": "bar: second entry (#999)\n"}}]}), "")) as fake2:
            single = qa.resolve_group("test/repo", 999, C1, C2)
        self.assertEqual([e.pr for e in single.entries], [999])
        self.assertTrue(any(f"compare/{C1}...{C2}" in " ".join(c.args[0])
                            for c in fake2.call_args_list))

    def test_a_base_branch_failure_is_ref_fallback_and_never_compares_base_sha(self):
        payload = __import__("json").dumps(chained_two_pr_compare())
        calls = []
        def fake_sh(args, timeout=180):
            cmd = " ".join(args)
            calls.append(cmd)
            if "compare/main..." in cmd:
                return subprocess.CompletedProcess(args, 1, "", "boom")
            return subprocess.CompletedProcess(args, 0, payload, "")
        with mock.patch.object(qa, "sh", side_effect=fake_sh):
            group = qa.resolve_group("test/repo", 999, C1, C2, base_branch="main")
        self.assertEqual(group.source, "ref-fallback")
        self.assertEqual([e.pr for e in group.entries], [999])
        self.assertEqual(group.entries[0].commit, "")
        self.assertFalse(any(f"compare/{C1}...{C2}" in c for c in calls), calls)

    def test_an_empty_base_branch_compare_is_ref_fallback(self):
        ok = subprocess.CompletedProcess(["gh"], 0, __import__("json").dumps(
            {"commits": []}), "")
        with mock.patch.object(qa, "sh", return_value=ok) as fake:
            group = qa.resolve_group("test/repo", 999, C1, C2, base_branch="main")
        self.assertEqual(group.source, "ref-fallback")
        self.assertEqual(len(fake.call_args_list), 1)


class TimeoutAndDedup(unittest.TestCase):
    def test_timeout_is_reported_as_rc_124_and_gh_json_raises_runtime_error(self):
        err = subprocess.TimeoutExpired(["gh", "api"], 120, output="", stderr="")
        with mock.patch.object(qa.subprocess, "run", side_effect=err):
            cp = qa.sh(["gh", "api", "x"], timeout=120)
            self.assertEqual(cp.returncode, 124)
            self.assertIn("timeout after 120s", cp.stderr)
            with self.assertRaises(RuntimeError):
                qa.gh_json(["api", "x"])

    def test_a_pr_with_two_commits_is_one_entry_spanning_both(self):
        base = "a" * 40
        c1 = "b" * 40
        c2 = "c" * 40
        c3 = "d" * 40
        payload = {"commits": [
            {"sha": c1, "parents": [{"sha": base}], "commit": {"message": "one (#100)\n"}},
            {"sha": c2, "parents": [{"sha": c1}], "commit": {"message": "one again (#100)\n"}},
            {"sha": c3, "parents": [{"sha": c2}], "commit": {"message": "two (#101)\n"}},
        ]}
        entries = qa.entries_from_compare(101, base, payload)
        self.assertEqual([e.pr for e in entries], [100, 101])
        self.assertEqual(entries[0].commit, c2)
        self.assertEqual(entries[0].parent, base)
        self.assertEqual(entries[1].commit, c3)
        self.assertEqual(entries[1].parent, c2)


if __name__ == "__main__":
    unittest.main(verbosity=2)
