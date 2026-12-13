"""The one read-only git layer: rev, diff, merge-base, ancestry.

`gate_affected` and the branch staging need the same three answers, and each script used to spell
them out with its own `subprocess.run`. Read-only by construction: nothing here writes a ref.
"""

from __future__ import annotations

import subprocess
from pathlib import Path

__all__ = ["GitError", "diff_names", "is_ancestor", "merge_base", "rev_parse", "run"]

DEFAULT_TIMEOUT = 120


class GitError(RuntimeError):
    """A git command could not answer."""


def run(args: list[str], *, cwd: str | Path | None = None, timeout: int = DEFAULT_TIMEOUT) -> str:
    try:
        result = subprocess.run(
            ["git", *args],
            capture_output=True,
            text=True,
            timeout=timeout,
            cwd=str(cwd) if cwd else None,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise GitError(f"git {args[0]}: {exc}") from exc
    if result.returncode != 0:
        raise GitError(
            f"git {' '.join(args[:2])} exited {result.returncode}: {result.stderr.strip()[:300]}"
        )
    return result.stdout


def rev_parse(ref: str = "HEAD", *, cwd: str | Path | None = None) -> str:
    return run(["rev-parse", ref], cwd=cwd).strip()


def merge_base(left: str, right: str, *, cwd: str | Path | None = None) -> str:
    return run(["merge-base", left, right], cwd=cwd).strip()


def diff_names(base: str, head: str, *, cwd: str | Path | None = None) -> list[str]:
    """The paths changed between `base` and `head` (three-dot, as the classifier uses)."""
    out = run(["diff", "--name-only", f"{base}...{head}"], cwd=cwd)
    return [line for line in out.splitlines() if line]


def is_ancestor(older: str, newer: str, *, cwd: str | Path | None = None) -> bool:
    """True when `older` is contained in `newer`'s history."""
    result = subprocess.run(
        ["git", "merge-base", "--is-ancestor", older, newer],
        capture_output=True,
        text=True,
        cwd=str(cwd) if cwd else None,
        timeout=DEFAULT_TIMEOUT,
        check=False,
    )
    return result.returncode == 0
