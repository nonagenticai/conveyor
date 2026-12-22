#!/usr/bin/env python3
"""PreToolUse hook: deny an unsigned `git commit` in conveyor.

`ci-public.yml` runs DCO 1.1 over every non-merge commit in a pull request as step `id: dco`
inside the `policy` job; it reaches the required `checks` context through `policy` (it is not a
standalone required context). Measured 2026-12-10 on conveyor#2022: the eight work commits carried
`Signed-off-by:` and the one *claim marker* commit did not, so a green branch was unmergeable. The
marker was created by copying `issue-pickup`'s claim block, which did not pass `--signoff`.

DENIED in this repo: a `git commit` whose message will not carry a `Signed-off-by:` trailer —
no `--signoff`/`-s`, no `Signed-off-by:` in the command text, and not routed through
`~/.claude/scripts/commit-with-retry.sh`, which signs off by default.

ALLOWED:
  * `commit-with-retry.sh` — the sanctioned writer, signoff on by default;
  * any command whose text carries `Signed-off-by:` (the message supplies the trailer);
  * `--amend` with no new message (the existing message, and its trailer, is reused);
  * every other `git` subcommand, other repositories, `--help`, and anything unparseable.

Local `git merge` commits are exempt: `dco` reads `git rev-list --no-merges`.

FAILS OPEN on anything it cannot resolve. A wrong deny stops every commit in this repo.

Tested by `.claude/hooks/tests/test-guards.py` through the same JSON payload the harness sends.
"""

from __future__ import annotations

import json
import os
import re
import shlex
import subprocess
import sys
from typing import NoReturn

SIGNOFF_TEXT = "Signed-off-by:"
WRITER = "commit-with-retry.sh"
WRAPPERS = {"env", "command", "exec", "nohup", "time", "nice", "sudo", "caffeinate"}
# A heredoc BODY is data: writing a skill that shows a commit command must not be denied.
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")
# Git global options that take their value in the NEXT token.
GIT_VALUE_OPTS = {"-C", "-c", "--git-dir", "--work-tree", "--namespace", "--config-env"}
# `git commit` options that consume the following token as a message.
MESSAGE_OPTS = {"-m", "--message", "-F", "--file", "--template"}


def allow() -> NoReturn:
    sys.exit(0)


def deny(reason: str) -> NoReturn:
    print(
        json.dumps(
            {
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "deny",
                    "permissionDecisionReason": reason,
                }
            }
        )
    )
    sys.exit(0)


def strip_heredocs(command: str) -> str:
    lines = command.split("\n")
    kept: list[str] = []
    i = 0
    while i < len(lines):
        kept.append(lines[i])
        match = HEREDOC.search(lines[i])
        if match:
            delim = match.group(2)
            i += 1
            while i < len(lines) and lines[i].strip() != delim:
                i += 1
        i += 1
    return "\n".join(kept)


def split_simple(command: str) -> list[str]:
    parts: list[str] = []
    buf: list[str] = []
    quote: str | None = None
    i = 0
    while i < len(command):
        ch = command[i]
        if quote:
            buf.append(ch)
            if ch == "\\" and quote == '"':
                i += 1
                if i < len(command):
                    buf.append(command[i])
            elif ch == quote:
                quote = None
        elif ch in "'\"":
            quote = ch
            buf.append(ch)
        elif command.startswith("&&", i) or command.startswith("||", i):
            parts.append("".join(buf))
            buf = []
            i += 2
            continue
        elif ch == "(" and i > 0 and command[i - 1] == "$":
            # `$(` opens a command substitution, not a new simple command. Splitting on it
            # would expose the substituted command word and defeat the `--help` exemption
            # the substitution scan governs. (conveyor#3318)
            buf.append(ch)
        elif ch in ";|&()\n":
            parts.append("".join(buf))
            buf = []
            i += 1
            continue
        else:
            buf.append(ch)
        i += 1
    if quote:
        raise ValueError("unbalanced quote")
    parts.append("".join(buf))
    return [p.strip() for p in parts if p.strip()]


def tokens_of(part: str) -> list[str] | None:
    try:
        return shlex.split(part, comments=True, posix=True)
    except ValueError:
        return None


def strip_wrappers(tokens: list[str]) -> list[str]:
    i = 0
    while i < len(tokens):
        tok = tokens[i]
        if "=" in tok and tok.split("=", 1)[0].isidentifier():
            i += 1
            continue
        if tok in WRAPPERS:
            i += 1
            continue
        break
    return tokens[i:]


def _git(args: list[str], cwd: str) -> list[str] | None:
    try:
        out = subprocess.run(
            ["git", "-C", cwd, *args], capture_output=True, text=True, timeout=3, check=False
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode != 0:
        return None
    return out.stdout.splitlines()


def _repo_common_root(here: str) -> str | None:
    lines = _git(["rev-parse", "--git-common-dir"], here)
    if not lines:
        return None
    common = lines[0].strip()
    if not os.path.isabs(common):
        common = os.path.join(here, common)
    return os.path.dirname(os.path.realpath(common))


def _shell_command_flag(tokens: list[str]) -> int | None:
    for i, tok in enumerate(tokens[1:], start=1):
        if tok.startswith("--"):
            continue
        if tok.startswith("-") and "c" in tok[1:]:
            return i
    return None


def _is_git(tok: str) -> bool:
    return tok == "git" or tok.endswith("/git")


def _commit_index(tokens: list[str]) -> int | None:
    """Index of the `commit` subcommand, past git's global options."""
    i = 1
    while i < len(tokens):
        tok = tokens[i]
        if tok in GIT_VALUE_OPTS:
            i += 2
            continue
        if tok.startswith("-"):
            i += 1
            continue
        return i if tok == "commit" else None
    return None


def _signs_off(args: list[str], whole: str) -> bool:
    """True when the commit will carry a trailer without the hook's help."""
    if SIGNOFF_TEXT in whole:
        return True
    amend_without_message = "--amend" in args and not any(
        a in MESSAGE_OPTS or a.split("=", 1)[0] in MESSAGE_OPTS for a in args
    )
    if amend_without_message:
        return True
    for i, tok in enumerate(args):
        if tok == "--signoff":
            return True
        if tok.startswith("--"):
            continue
        # A short cluster: `-s`, `-sm`, `-as` all set signoff; `-S` (GPG) does not.
        if tok.startswith("-") and "s" in tok[1:]:
            return True
        if tok in MESSAGE_OPTS and i + 1 < len(args) and SIGNOFF_TEXT in args[i + 1]:
            return True
    return False


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). No stdin, no process exit — the test drives this directly."""
    here = os.path.dirname(os.path.abspath(__file__))
    own_root = _repo_common_root(here)
    if not own_root:
        return True, "cannot resolve this hook's repo"

    try:
        parts = split_simple(strip_heredocs(command))
    except ValueError:
        return True, "unparseable command"

    current = cwd
    for part in parts:
        toks = tokens_of(part)
        if toks is None:
            return True, "unparseable simple command"
        toks = strip_wrappers(toks)
        if not toks:
            continue
        if toks[0] in ("cd", "pushd"):
            if len(toks) < 2 or toks[1] == "-" or "$" in toks[1]:
                current = None
            else:
                nxt = os.path.expanduser(toks[1])
                current = nxt if os.path.isabs(nxt) else os.path.join(current or cwd, nxt)
                if not os.path.isdir(current):
                    current = None
            continue
        if toks[0] in ("bash", "sh", "zsh") and _depth < 2:
            idx = _shell_command_flag(toks)
            if idx is not None and idx + 1 < len(toks):
                ok, reason = decide(toks[idx + 1], current or cwd, _depth + 1)
                if not ok:
                    return ok, reason
            continue
        if toks[0] == "eval" and _depth < 2:
            ok, reason = decide(" ".join(toks[1:]), current or cwd, _depth + 1)
            if not ok:
                return ok, reason
            continue
        if any(WRITER in tok for tok in toks):
            continue  # the sanctioned writer signs off by default
        if not _is_git(toks[0]):
            continue
        at = _commit_index(toks)
        if at is None:
            continue

        # The commit runs in `git -C <dir>`, else in the shell's cwd.
        target = current
        for i, tok in enumerate(toks[:at]):
            if tok == "-C" and i + 1 < len(toks):
                target = os.path.expanduser(toks[i + 1])
        if target is None:
            return True, "cwd cannot be resolved"
        lines = _git(["rev-parse", "--git-common-dir"], target)
        if not lines:
            continue
        common = lines[0].strip()
        if not os.path.isabs(common):
            common = os.path.join(target, common)
        if os.path.realpath(os.path.dirname(common)) != own_root:
            continue  # another repository

        args = toks[at + 1 :]
        if not _signs_off(args, command):
            return False, (
                "git commit denied: no `Signed-off-by:` trailer.\n"
                "The repo requires DCO 1.1 on every non-merge commit as step `id: dco` in the "
                "`policy` job, required through `checks` (not a standalone required context); an "
                "unsigned commit makes `policy` and therefore the PR unmergeable (measured: "
                "conveyor#2022's claim marker).\n"
                "Fix: add `--signoff` (or `-s`), or write through "
                "`~/.claude/scripts/commit-with-retry.sh \"<msg>\"`, which signs off by default.\n"
                "Full catalog: the `conveyor-refusals` skill."
            )
        return True, "commit carries a signoff trailer"
    return True, "no unsigned git commit found"


def main() -> None:
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, ValueError):
        allow()
    if not isinstance(payload, dict) or payload.get("tool_name") != "Bash":
        allow()
    command = (payload.get("tool_input") or {}).get("command") or ""
    if not isinstance(command, str):
        allow()
    cwd = payload.get("cwd") or os.getcwd()
    try:
        ok, reason = decide(command, cwd)
    except Exception:
        allow()
    if ok:
        allow()
    deny(reason)


if __name__ == "__main__":
    main()
