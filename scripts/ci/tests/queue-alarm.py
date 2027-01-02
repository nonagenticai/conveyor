#!/usr/bin/env python3
# Acceptance (#2101): @verify=RIVER.3, @verify=RIVER.4
"""Offline unit tests for queue_alarm.classify and the enqueue guards.

No network, no GitHub token: the classifier is a pure function over text, and the guards are pure
over a PR snapshot. Run: python3 scripts/ci/tests/queue-alarm.py
"""

import sys
import contextlib
import importlib.util
import io
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
FIXTURE = HERE / "fixtures" / "queue-alarm-apt-failure.log"


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    # ⛔ Register BEFORE exec: python 3.14's dataclasses reads sys.modules[cls.__module__]
    # while creating the class, and an unregistered dynamic module makes that None on the
    # runner (AttributeError: 'NoneType' object has no attribute '__dict__', job 149303...).
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


qa = load("queue_alarm", ROOT / "scripts" / "ci" / "queue_alarm.py")


class ClassifyTest(unittest.TestCase):
    def test_recorded_apt_failure_is_infra_and_names_the_step(self):
        cls, step, reason = qa.classify(FIXTURE.read_text())
        self.assertEqual(cls, "infra")
        self.assertEqual(step, "install toolchain deps")
        self.assertIn("Unable to locate package", reason)

    def test_curl_transient_codes_are_infra(self):
        for code in (7, 28, 35, 52, 56):
            with self.subTest(code=code):
                cls, _, reason = qa.classify(f"ci\tfetch\t2026 curl: ({code}) Failed to connect")
                self.assertEqual(cls, "infra", reason)

    def test_http_transients_are_infra(self):
        for code in ("429", "502", "503"):
            with self.subTest(code=code):
                self.assertEqual(qa.classify(f"gh: HTTP {code}")[0], "infra")

    def test_dns_and_lock_and_shutdown_and_cancel_are_infra(self):
        cases = [
            "fatal: unable to access: Could not resolve host: github.com",
            "E: Could not get lock /var/lib/dpkg/lock-frontend",
            "E: Unable to acquire the dpkg frontend lock",
            "##[error]The runner has received a shutdown signal.",
            "The operation was canceled.",
            "curl: (52) Empty reply from server",
        ]
        for text in cases:
            with self.subTest(text=text):
                self.assertEqual(qa.classify(text)[0], "infra", text)

    def test_full_disk_needs_the_runner_or_docker_cause(self):
        self.assertEqual(qa.classify("write error: No space left on device")[0], "red")
        self.assertEqual(
            qa.classify("tar: write error: No space left on device at /tmp/runner/x")[0], "infra")
        self.assertEqual(
            qa.classify("failed to register layer: No space left on device (docker)")[0], "infra")

    def test_oci_runtime_needs_an_image_pull(self):
        self.assertEqual(qa.classify("OCI runtime create failed")[0], "red")
        self.assertEqual(
            qa.classify("OCI runtime create failed: docker pull image: not found")[0], "infra")

    def test_a_green_nextest_log_is_red(self):
        cls, step, reason = qa.classify(
            "checks\tunit tests\t2026-12-10T00:00:00.0Z test result: FAILED. 0 passed\n"
            "checks\tunit tests\t2026-12-10T00:00:00.1Z error: test failed")
        self.assertEqual(cls, "red")
        self.assertEqual(step, "unit tests")
        self.assertEqual(reason, "")  # no ##[error] line, no infra cause

    def test_red_reason_is_the_first_error_line(self):
        _, _, reason = qa.classify(
            "checks\tfmt\t2026-12-10T00:00:00.0Z ##[error]fmt check failed")
        self.assertEqual(reason, "fmt check failed")

    def test_classify_cli_prints_class_and_step(self):
        with tempfile.NamedTemporaryFile("w", suffix=".log", delete=False) as handle:
            handle.write(FIXTURE.read_text())
            path = handle.name
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
            rc = qa.classify_main([path])
        self.assertEqual(rc, 0)
        self.assertEqual(out.getvalue().strip(), "infra\tinstall toolchain deps")


class EnqueueGuardTest(unittest.TestCase):
    # Measured lane: PR #3706 carries issue/2178-adr-sources-reaudit (PR number != issue number).
    def base(self, **overrides):
        state = {"state": "OPEN", "isCrossRepository": False,
                 "headRefName": "issue/2178-adr-sources-reaudit", "labels": []}
        state.update(overrides)
        return state

    def test_clean_open_same_repo_lane_numbered_by_its_issue_is_allowed(self):
        self.assertEqual(qa.enqueue_guards(self.base(), 3706, "abc1234", "abc1234"), [])

    def test_a_lane_whose_issue_and_pr_numbers_match_is_still_allowed(self):
        self.assertEqual(
            qa.enqueue_guards(self.base(headRefName="issue/2101-fix"), 2101, "a", "a"), [])

    def test_closed_pr_is_refused(self):
        self.assertTrue(qa.enqueue_guards(self.base(state="CLOSED"), 3706, "a", "a"))

    def test_fork_is_refused(self):
        self.assertTrue(qa.enqueue_guards(self.base(isCrossRepository=True), 3706, "a", "a"))

    def test_non_issue_head_is_refused(self):
        for ref in ("feature/x", "main", "issue/x-fix", "issue/2178"):
            with self.subTest(ref=ref):
                self.assertTrue(
                    qa.enqueue_guards(self.base(headRefName=ref), 3706, "a", "a"))

    def test_a_moved_head_is_refused(self):
        self.assertTrue(qa.enqueue_guards(self.base(), 3706, "old1234", "new5678"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
