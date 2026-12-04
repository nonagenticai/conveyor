#!/usr/bin/env python3
"""Unit tests for scripts/ci/queue_alarm.py — the parser, the ref, and the attribution rule.

The fixtures are the real shapes: a `checks-shard (2)` log line from run 46842798928 (the
2026-12-02 tenant_erase red), the width-padded line from run 47272169340 (#1490), and the
`##[error]` fallback a non-nextest job produces.
"""

import importlib.util
import sys
import unittest
from pathlib import Path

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
    def test_the_pr_and_the_measured_head_are_read_from_the_merge_queue_ref(self):
        m = qa.REF_RE.search("gh-readonly-queue/main/pr-1210-22004695bea0a8caab04dcb74ce6b1d3376a41be")
        self.assertIsNotNone(m)
        self.assertEqual(m.group("n"), "1210")
        # The ref's trailing sha is the PR head at enqueue — what the run measured. The run's
        # own headSha is the synthetic merge-group commit and is never compared (#1421).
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


if __name__ == "__main__":
    unittest.main(verbosity=2)
