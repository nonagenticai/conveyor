#!/usr/bin/env python3
"""evidence_review.py exits 0, 1 and 2 as it says. Offline: a fake `gh` and a temporary repository."""

from __future__ import annotations

import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

COMMAND = Path(__file__).resolve().parents[1] / "evidence_review.py"
REPO = "nonagenticai/conveyor"
TEST = "crates/demo/tests/it.rs::works"
PASS = "checks-shard (1)\tnextest\tPASS [   1.000s] ( 1/2) demo::it works"
FAKE_GH = f"""#!{sys.executable} -I
import pathlib, sys
answer = pathlib.Path(__file__).parent / "answers" / " ".join(sys.argv[1:]).replace("/", "_")
if (answer.parent / "offline").exists():
    sys.exit("error connecting to api.github.com")
if not answer.exists():
    sys.exit("gh: Not Found (HTTP 404)")
sys.stdout.buffer.write(answer.read_bytes())
"""


class EvidenceReview(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.base = Path(folder.name)
        self.repo, self.bin = self.base / "repo", self.base / "bin"
        (self.bin / "answers").mkdir(parents=True)
        (self.bin / "gh").write_text(FAKE_GH, encoding="utf-8")
        (self.bin / "gh").chmod(0o755)
        for name, text in (
            ("crates/demo/Cargo.toml", '[package]\nname = "demo"\n'),
            ("crates/demo/tests/it.rs", "#[test]\nfn works() {}\n"),
            ("migrations/1.sql", "select 1;\n"),
            ("Cargo.lock", "\n"), ("Cargo.toml", "\n"), ("rust-toolchain.toml", "\n"), ("README", "\n"),
        ):
            self.write(name, text)
        self.git("init", "-q")
        self.commit = self.save()
        rows = [line.split() for line in self.git("ls-tree", "HEAD").splitlines()]
        self.answer(f"api repos/{REPO}/git/trees/{self.commit}", {"tree": [{"path": r[3], "sha": r[2]} for r in rows]})
        self.receipt = {
            "schema": "wp-test-evidence/v1", "repository": REPO, "ref": "refs/heads/x", "commit": self.commit,
            "run_id": "7", "run_attempt": "2", "passed": True, "tests": [],
        }
        self.pin = {
            "schema": "gate-evidence/v1", "commit": self.commit, "head_sha": self.commit, "run_id": "8",
            "tests_passed": [TEST], "stdout": PASS + "\n",
        }
        self.serve()

    def write(self, name: str, text: str) -> None:
        (self.repo / name).parent.mkdir(parents=True, exist_ok=True)
        (self.repo / name).write_text(text, encoding="utf-8")

    def git(self, *argv: str) -> str:
        who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath="]
        return subprocess.run(["git", "-C", str(self.repo), *who, *argv], check=True, capture_output=True, text=True).stdout

    def save(self) -> str:
        self.git("add", "-A")
        self.git("commit", "-qm", "x")
        return self.git("rev-parse", "HEAD").strip()

    def answer(self, call: str, document: object) -> None:
        raw = document if isinstance(document, bytes) else json.dumps(document).encode()
        (self.bin / "answers" / call.replace("/", "_")).write_bytes(raw)

    def serve(self, *, artifact: bytes | None = None, expired: bool = False, job: str = "success", log: str = PASS, **run) -> None:
        """What GitHub holds: the runs of the receipt and of the pin, with `run` changed in both."""
        api = f"api repos/{REPO}/actions"
        both = {"repository": {"full_name": REPO}, "head_repository": {"full_name": REPO},
                "head_sha": self.commit, "status": "completed", "conclusion": "success"}
        self.answer(f"{api}/runs/7/attempts/2", {
            **both, "id": 7, "path": ".github/workflows/gate-evidence.yml", "event": "workflow_dispatch", **run})
        self.answer(f"{api}/runs/8", {
            **both, "id": 8, "path": ".github/workflows/ci-public.yml", "event": "merge_group", **run})
        self.answer(f"run view 8 --repo {REPO} --log", f"other line\n{log}\n".encode())
        self.answer(f"{api}/runs/7/attempts/2/jobs?per_page=100", {"jobs": [{"name": "work-package-tests", "conclusion": job}]})
        name = f"wp-test-evidence-{self.commit}-2"
        self.answer(f"{api}/runs/7/artifacts?per_page=100&name={name}",
                    {"artifacts": [{"id": 9, "name": name, "expired": expired}]})
        blob = io.BytesIO()
        with zipfile.ZipFile(blob, "w") as archive:
            archive.writestr("wp-test-evidence.json", artifact or json.dumps(self.receipt).encode())
        self.answer(f"{api}/artifacts/9/zip", blob.getvalue())

    def review(self, document: object, code: int, said: str) -> None:
        path = self.base / "evidence.json"
        path.write_text(json.dumps(document), encoding="utf-8")
        env = {**os.environ, "PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}"}
        run = subprocess.run([sys.executable, "-I", str(COMMAND), str(path)], cwd=self.repo, env=env, capture_output=True, text=True)
        self.assertEqual((run.returncode, run.stderr), (code, ""), run.stdout)
        self.assertIn(said, run.stdout)

    def test_exit_0_when_the_run_and_the_code_are_the_same(self) -> None:
        self.write("README", "changed\n")
        self.save()
        for document in (self.receipt, self.pin):
            self.review(document, 0, "same: the run\nsame: the code")

    def test_exit_1_when_the_run_differs(self) -> None:
        for change, said in (
            ({"head_sha": "b" * 40}, "the run's commit"),
            ({"conclusion": "failure"}, "the run's conclusion"),
            ({"path": ".github/workflows/other.yml"}, "the run's workflow"),
            ({"event": "pull_request"}, "the run's event"),
            ({"repository": {"full_name": "a/b"}}, "the run's repository"),
            ({"head_repository": None}, "the run's head repository"),
        ):
            self.serve(**change)
            for document in (self.receipt, self.pin):
                self.review(document, 1, said)

    def test_exit_1_for_forged_files(self) -> None:
        self.review({**self.receipt, "run_id": "70"}, 1, "GitHub has no")
        self.review({**self.receipt, "tests": [{}]}, 1, "differs from the artifact")
        self.review({**self.receipt, "passed": False}, 1, "records passed as False")
        self.review({**self.pin, "run_id": "80"}, 1, "GitHub has no")
        self.review({**self.pin, "stdout": PASS.replace("works", "other")}, 1, "not in the run's log")
        self.review({**self.pin, "stdout": PASS[5:]}, 1, "not in the run's log")
        self.review({**self.pin, "tests_passed": [TEST.replace("works", "other")]}, 1, "does not show as passed")
        self.review({**self.pin, "schema": "x"}, 1, "the schema")
        self.review([], 1, "not a JSON object")
        self.serve(job="failure")
        self.review(self.receipt, 1, "the job work-package-tests")

    def test_exit_1_when_the_code_changed(self) -> None:
        for name in ("crates/demo/src/lib.rs", "migrations/2.sql", "Cargo.lock", "Cargo.toml", "rust-toolchain.toml"):
            before = self.git("rev-parse", "HEAD").strip()
            self.write(name, "changed\n")
            self.save()
            self.review(self.receipt, 1, f"HEAD: {name.split('/')[0]}\n")
            self.git("revert", "--no-edit", "HEAD")
            self.assertEqual(self.git("diff", before, "HEAD"), "")

    def test_exit_2_when_github_cannot_be_read(self) -> None:
        self.serve(expired=True)
        self.review(self.receipt, 2, "has expired")
        (self.bin / "answers" / "offline").touch()
        for document in (self.receipt, self.pin):
            self.review(document, 2, "CANNOT READ: the run")


if __name__ == "__main__":
    unittest.main()
