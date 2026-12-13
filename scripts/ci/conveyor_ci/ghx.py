"""The one `gh` layer: pagination, a bounded timeout and typed errors.

Nine scripts under `scripts/` each defined their own `gh_json`. This module is the shared one: a
non-zero exit is a `GhError`, never a silent empty answer, and the token never appears in a
message. A check that uses it must treat `GhError` as `InstrumentError` — an unreachable API is
not evidence that the subject is clean.
"""

from __future__ import annotations

import json
import re
import subprocess
from typing import Any

__all__ = ["GhError", "default_repo", "gh_json", "gh_json_pages", "run"]

DEFAULT_TIMEOUT = 120
_URL_RE = re.compile(
    r"^(?:git@github\.com:|https?://github\.com/)(?P<owner>[^/]+)/(?P<name>.+?)(?:\.git)?$"
)


class GhError(RuntimeError):
    """`gh` could not answer: a non-zero exit, a timeout, or a non-JSON body."""


def run(command: list[str], *, timeout: int = DEFAULT_TIMEOUT) -> str:
    """Run a command and return its stdout; any failure is a `GhError`."""
    try:
        result = subprocess.run(
            command, capture_output=True, text=True, timeout=timeout, check=False
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise GhError(f"{command[0]}: {exc}") from exc
    if result.returncode != 0:
        detail = result.stderr.strip()[:400] or "no stderr"
        raise GhError(f"{' '.join(command[:3])} exited {result.returncode}: {detail}")
    return result.stdout


def gh_json(args: list[str], *, timeout: int = DEFAULT_TIMEOUT) -> Any:
    """One `gh api` call parsed as JSON."""
    raw = run(["gh", *args], timeout=timeout)
    try:
        return json.loads(raw)
    except json.JSONDecodeError as exc:
        raise GhError(f"gh {' '.join(args[:2])} returned non-JSON: {exc}") from exc


def gh_json_pages(args: list[str], *, timeout: int = DEFAULT_TIMEOUT) -> Any:
    """A paginated `gh api` call, slurped into one list of page documents."""
    return gh_json([*args, "--paginate", "--slurp"], timeout=timeout)


def default_repo() -> str:
    """The `owner/name` of the checkout's origin."""
    try:
        url = run(["git", "remote", "get-url", "origin"]).strip()
    except GhError as exc:
        raise GhError("cannot infer the repo from origin; pass --repo OWNER/NAME") from exc
    match = _URL_RE.match(url)
    if not match:
        raise GhError("cannot infer the repo from origin; pass --repo OWNER/NAME")
    return f"{match.group('owner')}/{match.group('name')}"
