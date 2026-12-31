#!/usr/bin/env python3
"""T6 deliveries compile on a hosted runner, never on a developer's machine (CON-08).

    python3 -I scripts/ci/tests/test_t6_hosted_compile.py

Two rules, each with a planted violation: every push to a work-package branch starts the hosted
compile and lint of the whole workspace, and the git hooks that run on every commit and push start
no compile. This only matches source text; it does not run the hooks.

CON-08 is NOT met yet, and this file does not say it is: scripts/ci/gate-affected.sh still compiles
locally on a Rust diff until issue #4588 lands, and scripts/ci/gate.sh always does.
"""

from __future__ import annotations

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HOOKS = (".githooks/pre-commit", ".githooks/commit-msg", ".githooks/pre-push", "scripts/ci/early-gate.sh")
COMPILES = re.compile(
    r"(?:^|[;&|(]|\b(?:if|then|do|else|exec|nice|env|bash -c [\"'])\s)\s*"
    r"(?:\S*/)?(?:cargo|cargo-guard(?:\.py)?)\s+(?:-\S+\s+|\+\S+\s+)*"
    r"(build|b|check|c|test|t|run|r|clippy|bench|doc|install|rustc|nextest)\b"
)


def compile_calls(text: str) -> list[str]:
    """The compiling cargo calls on the non-comment lines of a shell script."""
    return [
        match.group(1)
        for line in text.splitlines() if not line.lstrip().startswith("#")
        for match in COMPILES.finditer(line)
    ]


def preflight_gaps(text: str) -> list[str]:
    code = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
    gaps = []
    trigger = re.search(r"push:\s*\n\s*branches:\s*\[([^\]]*)\]", code)
    if not trigger or "'wp/**'" not in trigger.group(1):
        gaps.append("a push to wp/** does not start preflight")
    if not re.search(r"uses: nonagenticai/ci-workflows/\.github/workflows/rust-preflight\.yml@[0-9a-f]{40}\b", code):
        gaps.append("preflight does not call the pinned hosted workflow")
    if re.search(r"^\s+package:", code, re.M):
        gaps.append("preflight lints one package, not the workspace")
    if "self-hosted" in code:
        gaps.append("preflight runs on a self-hosted runner")
    return gaps


class HostedCompile(unittest.TestCase):
    # @verify=T6-WP2.1
    def test_a_work_package_push_starts_the_hosted_compile_of_the_workspace(self) -> None:
        text = (ROOT / ".github/workflows/preflight.yml").read_text(encoding="utf-8")
        self.assertEqual(preflight_gaps(text), [])
        self.assertEqual(preflight_gaps(text.replace(", 'wp/**'", "")),
                         ["a push to wp/** does not start preflight"])
        self.assertEqual(preflight_gaps(text.replace("    with:\n", "    with:\n      package: conveyor-api\n")),
                         ["preflight lints one package, not the workspace"])

    # @verify=T6-WP2.2
    def test_the_commit_and_push_hooks_start_no_compile(self) -> None:
        for name in HOOKS:
            with self.subTest(name):
                self.assertEqual(compile_calls((ROOT / name).read_text(encoding="utf-8")), [])
        self.assertEqual(compile_calls("cargo fmt --all\ncargo metadata --locked\n# cargo test\n"), [])
        self.assertEqual(
            compile_calls("cargo test -p x\nif cargo clippy --all-targets; then :; fi\n~/x/cargo-guard.py build\n"),
            ["test", "clippy", "build"],
        )


if __name__ == "__main__":
    unittest.main(verbosity=2)
