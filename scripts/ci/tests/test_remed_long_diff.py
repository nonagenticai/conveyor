#!/usr/bin/env python3
"""Acceptance tests of project REMED: the local gate reads a diff of any length.

`printf "$paths" | grep -q` under `pipefail` reads a match in a long list as no match, because grep
stops reading and the writer fails. Each test runs the shipped script in a temporary repository
whose diff has more than 4,000 files. Offline: no network, no compile.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
FILES = 4001
# Sorts after every path under test and makes the list longer than a pipe holds (64 KiB).
LONG = "docs/zz/generated/path/that/fills/the/pipe"

# The test writes a stub at each of these paths; it runs none of the repository's files of that name.
CLAIM_CHECKS = (
    "scripts/verify-claims.py",
    "scripts/ci/check-claims-feed.py",
    "scripts/claims/action-residuals.py",
    *(f"scripts/ci/tests/test_{name}.py" for name in ("verify_claims", "claims_feed", "action_residuals")),
)
#: What the gate calls besides the claims checks. They succeed and say nothing.
OTHER_CHECKS = (
    *(f"scripts/ci/{name}.sh" for name in ("design-pack", "check-signoff", "affected")),
    *(f"scripts/ci/tests/{name}.sh" for name in ("signoff", "release_fetch_retry")),
    "scripts/check-migration-ledger.py",
    "scripts/proof/collect_units.py",
    "scripts/ci/check-release-fetch.py",
)


class LongDiff(unittest.TestCase):
    def setUp(self) -> None:
        scratch = tempfile.TemporaryDirectory(prefix="remed-long-diff-")
        self.addCleanup(scratch.cleanup)
        self.repo = Path(scratch.name) / "repo"
        self.tools = Path(scratch.name) / "bin"
        self.tools.mkdir()
        self.env = {
            "PATH": f"{self.tools}{os.pathsep}{os.environ['PATH']}", "HOME": scratch.name,
            "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_SYSTEM": os.devnull,
            **{f"GIT_{who}_{what}": "fixture@example.invalid"
               for who in ("AUTHOR", "COMMITTER") for what in ("NAME", "EMAIL")},
        }
        subprocess.run(["git", "init", "-q", "-b", "main", str(self.repo)], env=self.env, check=True)

    def put(self, path: str, text: str) -> None:
        target = self.repo / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def ship(self, *paths: str) -> None:
        for path in paths:
            (self.repo / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / path, self.repo / path)

    def run_in(self, *argv: str, given: str = "") -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            argv, cwd=self.repo, env=self.env, input=given, capture_output=True, text=True, check=False
        )

    def git(self, *args: str, given: str = "") -> str:
        done = self.run_in("git", *args, given=given)
        self.assertEqual(done.returncode, 0, done.stderr)
        return done.stdout

    def commit(self, path: str, text: str) -> None:
        self.put(path, text)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "change")

    def long_commit(self, path: str, text: str) -> None:
        """Commit `path` together with more than 4,000 other files, which stay out of the checkout."""
        blob = self.git("hash-object", "-w", "--stdin").strip()
        names = [f"{LONG}/generated_file_{number}.txt" for number in range(FILES)]
        self.put(path, text)
        self.git("add", "-A")
        self.git("update-index", "--index-info", given="".join(f"100644 {blob}\t{n}\n" for n in names))
        self.git("update-index", "--skip-worktree", "--stdin", given="\n".join(names) + "\n")
        self.git("commit", "-q", "-m", "a long change")
        listed = self.git("diff", "--name-only", "HEAD~1...HEAD")
        self.assertGreater(len(listed.splitlines()), 4000)
        self.assertGreater(len(listed), 64 * 1024)

    def test_the_claims_checks_run_in_a_long_diff(self) -> None:
        """@verify=LONGLIST.2"""
        self.ship("scripts/ci/gate-affected.sh", "scripts/ci/gate-stamp.sh", "scripts/ci/skill_diff.sh")
        for path in OTHER_CHECKS:
            self.put(path, "")
        for path in CLAIM_CHECKS:
            self.put(path, f'print("ran {path}")\n')
        self.put(".gitignore", "__pycache__/\n.gate-tmp/\n")
        cargo = self.tools / "cargo"
        cargo.write_text("#!/bin/sh\necho '{\"packages\":[]}'\n", encoding="utf-8")
        cargo.chmod(0o755)
        self.commit("README.md", "base\n")

        self.long_commit("docs/evidence/claims.json", "{}\n")
        self.env["BASE"] = "HEAD~1"
        done = self.run_in("bash", "scripts/ci/gate-affected.sh", "--no-fetch")
        self.assertEqual(done.returncode, 0, done.stdout[-2000:] + done.stderr[-2000:])
        lines = done.stdout.splitlines()
        self.assertEqual([path for path in CLAIM_CHECKS if f"ran {path}" not in lines], [])

    def test_a_skill_change_is_found_in_a_long_diff(self) -> None:
        """@verify=LONGLIST.4"""
        self.ship("scripts/ci/skill_diff.sh")
        self.commit("README.md", "base\n")

        def touches_a_skill() -> bool:
            done = self.run_in("bash", "scripts/ci/skill_diff.sh", "HEAD~1", "HEAD")
            self.assertIn(done.returncode, (0, 1), done.stderr)
            return done.returncode == 0

        self.commit("docs/note.md", "no skill\n")
        self.assertFalse(touches_a_skill(), "control: another change is no skill change")
        self.long_commit(".claude/skills/example/SKILL.md", "# Example\n")
        self.assertTrue(touches_a_skill())


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    unittest.main(verbosity=2)
