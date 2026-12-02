#!/usr/bin/env python3
"""Unit tests for scripts/ci/queue_alarm.py — the parser, the ref, and the attribution rule.

The fixtures are the real shapes: a `checks-shard (2)` log line from run 46842798928 (the
2026-12-02 tenant_erase red) and the `##[error]` fallback a non-nextest job produces.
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

JOB_ERROR = "design-pack\tcheck\t2026-12-02T06:15:31.2279540Z ##[error]Process completed with exit code 1.\n"


class ParseFailed(unittest.TestCase):
    def test_a_nextest_failure_names_the_crate_test_and_source(self):
        got = qa.parse_failed(NEXTEST_FAIL)
        self.assertEqual(got["crate"], "conveyor-licenses")
        self.assertEqual(got["binary"], "tenant_erase")
        self.assertEqual(got["test"], "the_execute_destroys_every_row_and_replays_idempotently")
        self.assertEqual(got["source"], "apps/licenses/tests/tenant_erase.rs:346")

    def test_a_non_nextest_failure_falls_back_to_the_error_line(self):
        got = qa.parse_failed(JOB_ERROR)
        self.assertNotIn("crate", got)
        self.assertIn("Process completed with exit code 1", got["error"])

    def test_an_unparseable_log_is_an_empty_detail_not_a_crash(self):
        self.assertEqual(qa.parse_failed(""), {})
        self.assertEqual(qa.parse_failed("random output\n"), {})


class QueueRef(unittest.TestCase):
    def test_the_pr_is_read_from_the_merge_queue_ref(self):
        m = qa.REF_RE.search("gh-readonly-queue/main/pr-1210-22004695bea0a8caab04dcb74ce6b1d3376a41be")
        self.assertIsNotNone(m)
        self.assertEqual(m.group("n"), "1210")
        self.assertIsNone(qa.REF_RE.search("issue/1210-licence-erase"))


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
