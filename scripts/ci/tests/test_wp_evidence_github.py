#!/usr/bin/env python3
"""A changed wp-test-evidence.json must be the artifact of the GitHub run it names (#4451).

`scripts/ci/wp_evidence_github.py` runs here against a fake API client that holds one honest run in
the shapes GitHub answers. Every other state of the run, the job, the artifact or the committed file
must be refused for its own reason. Offline: no network.

    python3 -I scripts/ci/tests/test_wp_evidence_github.py
"""

from __future__ import annotations

import copy
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
import zipfile
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("wp_evidence_github", ROOT / "scripts/ci/wp_evidence_github.py")
SUBJECT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SUBJECT)

SHA = "c" * 40
RUN, ATTEMPT = "52709138372", "2"
REPO = "nonagenticai/conveyor"
API = f"repos/{REPO}/actions"
NAME = f"wp-test-evidence-{SHA}-{ATTEMPT}"
RECEIPT = {
    "schema": "wp-test-evidence/v1", "repository": REPO, "ref": "refs/heads/project/T0",
    "commit": SHA, "run_id": RUN, "run_attempt": ATTEMPT, "passed": True,
    "tests": [{
        "package": "conveyor-api", "target": "integration", "test": "web_hosts::a_test",
        "result": "ok", "cargo_exit": 0, "summary_agrees": True,
    }],
}


def encode(receipt) -> bytes:
    """The bytes the producer writes."""
    return (json.dumps(receipt, indent=2) + "\n").encode()


def zipped(files: dict[str, bytes]) -> bytes:
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, content in files.items():
            archive.writestr(name, content)
    return buffer.getvalue()


class FakeGitHub:
    """One dispatched run of gate-evidence.yml; a path it does not hold does not exist."""

    def __init__(self) -> None:
        self.run = {
            "id": int(RUN), "run_attempt": int(ATTEMPT), "path": ".github/workflows/gate-evidence.yml",
            "event": "workflow_dispatch", "status": "completed", "conclusion": "success",
            "head_branch": "project/T0", "head_sha": SHA,
            "repository": {"full_name": REPO}, "head_repository": {"full_name": REPO},
        }
        self.jobs = [
            {"name": "work-package-tests", "status": "completed", "conclusion": "success"},
            {"name": "rust-gates", "status": "completed", "conclusion": "skipped"},
        ]
        self.artifacts = [{"id": 7, "name": NAME, "expired": False}]
        self.zip: bytes | None = zipped({"wp-test-evidence.json": encode(RECEIPT)})
        self.asked: list[str] = []

    def get(self, path: str) -> bytes:
        self.asked.append(path)
        attempt = f"{API}/runs/{RUN}/attempts/{ATTEMPT}"
        answers = {
            attempt: self.run,
            f"{attempt}/jobs?per_page=100": {"total_count": len(self.jobs), "jobs": self.jobs},
            f"{API}/runs/{RUN}/artifacts?per_page=100&name={NAME}": {"artifacts": self.artifacts},
        }
        if path in answers:
            return json.dumps(answers[path]).encode()
        if path == f"{API}/artifacts/7/zip" and self.zip is not None:
            return self.zip
        raise SUBJECT.NotFound(path)


class Comparison(unittest.TestCase):
    def setUp(self) -> None:
        self.client = FakeGitHub()

    def refused(self, reason: str, raw: bytes | None = None) -> None:
        problems = SUBJECT.evidence_problems(encode(RECEIPT) if raw is None else raw, self.client)
        self.assertIn(reason, "; ".join(problems))

    def test_the_artifact_of_a_passing_run_is_accepted(self) -> None:
        self.assertEqual(SUBJECT.evidence_problems(encode(RECEIPT), self.client), [])
        self.assertEqual(len(self.client.asked), 4)

    def test_a_tag_ref_is_accepted(self) -> None:
        receipt = RECEIPT | {"ref": "refs/tags/v1"}
        self.client.run["head_branch"] = "v1"
        self.client.zip = zipped({"wp-test-evidence.json": encode(receipt)})
        self.assertEqual(SUBJECT.evidence_problems(encode(receipt), self.client), [])

    def test_a_run_that_does_not_exist(self) -> None:
        self.refused("run 999 attempt 2 does not exist", encode(RECEIPT | {"run_id": "999"}))

    def test_an_attempt_that_does_not_exist(self) -> None:
        self.refused("attempt 3 does not exist", encode(RECEIPT | {"run_attempt": "3"}))

    def test_a_run_that_differs_from_the_file(self) -> None:
        for field, value, reason in (
            ("repository", {"full_name": "x/conveyor"}, "the run's repository is 'x/conveyor'"),
            ("repository", None, "the run's repository is None"),
            ("head_repository", {"full_name": "x/conveyor"}, "the run's head repository is"),
            ("path", ".github/workflows/preflight.yml", "the run's workflow is"),
            ("event", "push", "the run's event is 'push'"),
            ("id", 1, "the run's id is '1'"),
            ("run_attempt", 1, "the run's attempt is '1', not '2'"),
            ("head_sha", "d" * 40, "the run's head SHA is"),
            ("head_branch", "other", "the run's branch or tag is 'other'"),
            ("status", "in_progress", "the run's status is"),
            ("conclusion", "failure", "the run's conclusion is 'failure'"),
            ("conclusion", None, "the run's conclusion is None"),
        ):
            with self.subTest(field=field, value=value):
                self.client = FakeGitHub()
                self.client.run[field] = value
                self.refused(reason)

    def test_the_job_must_have_succeeded_once(self) -> None:
        good = self.client.jobs[0]
        for jobs, reason in (
            ([good | {"conclusion": "failure"}], "finished ['failure']"),
            ([good | {"conclusion": "skipped"}], "finished ['skipped']"),
            ([good | {"conclusion": None}], "finished [None]"),
            ([self.client.jobs[1] | {"conclusion": "success"}], "there is no such job"),
            ([good, good], "not once with success"),
        ):
            with self.subTest(reason=reason):
                self.client.jobs = jobs
                self.refused(reason)

    def test_the_artifact_must_still_exist(self) -> None:
        good = self.client.artifacts[0]
        for artifacts, reason in (
            ([], f"has no artifact {NAME}"),
            ([good | {"name": "wp-test-evidence"}], f"has no artifact {NAME}"),
            ([good | {"expired": True}], "has expired: nothing is left to compare"),
            ([{"id": 7, "name": NAME}], "has expired: nothing is left to compare"),
            ([good, good], "has 2 artifacts"),
        ):
            with self.subTest(reason=reason):
                self.client.artifacts = artifacts
                self.refused(reason)

    def test_an_artifact_that_is_gone_when_downloaded(self) -> None:
        self.client.zip = None
        self.refused("cannot be downloaded any more")

    def test_the_artifact_must_hold_the_committed_bytes(self) -> None:
        # One more test, and a change that only a comparison of bytes can see.
        more = copy.deepcopy(RECEIPT)
        more["tests"].append(more["tests"][0] | {"test": "web_hosts::another_test"})
        for raw in (encode(more), encode(RECEIPT) + b"\n", json.dumps(RECEIPT).encode()):
            with self.subTest(raw=raw[-20:]):
                self.refused("the committed file differs from the artifact", raw)

    def test_an_artifact_that_is_not_one_receipt(self) -> None:
        good = encode(RECEIPT)
        for blob in (
            b"no zip", zipped({}), zipped({"other.json": good}),
            zipped({"wp-test-evidence.json": good, "x": b""}), self.client.zip[:-30],
        ):
            with self.subTest(blob=blob[:8]):
                self.client.zip = blob
                self.refused("is not a zip of one wp-test-evidence.json")

    def test_a_file_that_is_no_passing_receipt_is_refused_without_the_api(self) -> None:
        for raw, reason in (
            (b"{", "it is not JSON"),
            (b"\xff", "it is not JSON"),
            (encode([RECEIPT]), "not a JSON object"),
            (encode(RECEIPT | {"schema": "x"}), "the receipt schema is"),
            (encode(RECEIPT | {"repository": "x/conveyor"}), "is for repository"),
            (encode(RECEIPT | {"passed": False}), "passed as False"),
            (encode(RECEIPT | {"ref": "refs/pull/1/merge"}), "not a branch or a tag"),
            (encode(RECEIPT | {"run_id": "1/../../x"}), "records no run_id"),
            (encode(RECEIPT | {"run_attempt": None}), "records no run_attempt"),
            (encode(RECEIPT | {"commit": "main"}), "records no 40-hex commit"),
            (encode(RECEIPT | {"tests": [None]}), "not a list of objects"),
        ):
            with self.subTest(reason=reason):
                self.refused(reason, raw)
        self.assertEqual(self.client.asked, [])

    def test_an_unreadable_answer_is_an_error_not_a_verdict(self) -> None:
        for field, value in (("jobs", None), ("jobs", [None]), ("artifacts", [{"name": NAME, "expired": False}])):
            with self.subTest(field=field, value=value):
                self.client = FakeGitHub()
                if value is None:
                    self.client.get = lambda path, get=self.client.get: (
                        b"[]" if "/jobs" in path else get(path)
                    )
                else:
                    setattr(self.client, field, value)
                with self.assertRaises(SUBJECT.ApiError):
                    SUBJECT.evidence_problems(encode(RECEIPT), self.client)


class PullRequest(unittest.TestCase):
    """The receipts of a pull request are those its diff adds or changes, read at its head."""

    PATH = "docs/evidence/rework/T0/wp-test-evidence.json"

    def setUp(self) -> None:
        holder = tempfile.TemporaryDirectory(prefix="wp-evidence-")
        self.addCleanup(holder.cleanup)
        self.root = Path(holder.name)
        self.git("init", "-q")
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(self.root)
        self.base = self.commit({"README": b"x\n"})

    def git(self, *argv: str) -> str:
        env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")} | {
            "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_AUTHOR_NAME": "f", "GIT_AUTHOR_EMAIL": "f@example.invalid",
            "GIT_COMMITTER_NAME": "f", "GIT_COMMITTER_EMAIL": "f@example.invalid",
        }
        return subprocess.run(
            ["git", *argv], cwd=self.root, env=env, capture_output=True, text=True, check=True
        ).stdout.strip()

    def commit(self, files: dict[str, bytes | None]) -> str:
        for name, content in files.items():
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            if content is None:
                path.unlink()
            else:
                path.write_bytes(content)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "x")
        return self.git("rev-parse", "HEAD")

    def check(self, base: str, head: str) -> tuple[int, str, list[str]]:
        client, said = FakeGitHub(), io.StringIO()
        with mock.patch.dict(os.environ), redirect_stdout(said):
            for key in [key for key in os.environ if key.startswith("GIT_")]:
                del os.environ[key]
            code = SUBJECT.check(base, head, client)
        return code, said.getvalue(), client.asked

    def test_an_added_receipt_is_compared_at_the_head(self) -> None:
        head = self.commit({self.PATH: encode(RECEIPT)})
        # What the working tree holds does not matter.
        (self.root / self.PATH).write_bytes(b"{}")
        code, said, _ = self.check(self.base, head)
        self.assertEqual(code, 0, said)
        self.assertIn("is the artifact of the run it names", said)

    def test_a_forged_receipt_fails_in_any_folder_and_beside_an_honest_one(self) -> None:
        forged = encode(RECEIPT | {"run_id": "999"})
        head = self.commit({self.PATH: encode(RECEIPT), "x y/\u00e9/wp-test-evidence.json": forged})
        code, said, _ = self.check(self.base, head)
        self.assertEqual(code, 1, said)
        self.assertIn("run 999 attempt 2 does not exist", said)

    def test_a_receipt_moved_from_another_name_is_compared(self) -> None:
        base = self.commit({"notes.json": encode(RECEIPT | {"run_id": "999"})})
        head = self.commit({"notes.json": None, self.PATH: encode(RECEIPT | {"run_id": "999"})})
        self.assertEqual(self.check(base, head)[0], 1)

    def test_nothing_is_asked_without_a_changed_receipt(self) -> None:
        with_receipt = self.commit({self.PATH: encode(RECEIPT)})
        other = self.commit({"README": b"y\n"})
        code, said, asked = self.check(with_receipt, other)
        self.assertEqual((code, asked), (0, []), said)
        code, said, asked = self.check(other, self.commit({self.PATH: None}))
        self.assertEqual((code, asked), (0, []), said)
        self.assertIn("removed", said)

    def test_an_unreadable_diff_is_an_error(self) -> None:
        for base in ("", "main", "b" * 40):
            with self.subTest(base=base), self.assertRaises(SUBJECT.ApiError):
                self.check(base, self.base)


class Client(unittest.TestCase):
    """The real client, over a stub `gh`."""

    def answer(self, code: int, stdout: bytes = b"", stderr: bytes = b"") -> tuple[mock.Mock, dict]:
        run = mock.Mock(return_value=subprocess.CompletedProcess([], code, stdout, stderr))
        return run, {"WP_EVIDENCE_RETRY_DELAY": "0"}

    def get(self, run: mock.Mock, env: dict) -> bytes:
        with mock.patch.object(SUBJECT.subprocess, "run", run), mock.patch.dict(os.environ, env):
            return SUBJECT.GitHub().get("repos/x")

    def test_bytes_are_returned_unchanged(self) -> None:
        run, env = self.answer(0, b"PK\x03\xff\r\n")
        self.assertEqual(self.get(run, env), b"PK\x03\xff\r\n")
        self.assertEqual(run.call_args.args[0], ["gh", "api", "repos/x"])

    def test_not_found_is_final_and_a_flake_is_retried(self) -> None:
        for stderr, error, calls in (
            (b"gh: Not Found (HTTP 404)", SUBJECT.NotFound, 1),
            (b"gh: Gone (HTTP 410)", SUBJECT.NotFound, 1),
            (b"gh: Bad Gateway (HTTP 502)", SUBJECT.ApiError, 3),
            (b"gh: Forbidden (HTTP 403)", SUBJECT.ApiError, 3),
        ):
            with self.subTest(stderr=stderr):
                run, env = self.answer(1, stderr=stderr)
                with self.assertRaises(error):
                    self.get(run, env)
                self.assertEqual(run.call_count, calls)


if __name__ == "__main__":
    unittest.main()
