#!/usr/bin/env python3
"""PreToolUse hook: deny a `git push` that carries unfinished commits in conveyor.

A push is not a checkpoint. The lane protocol pushes the claim branch BEFORE the work, then
pushes finished slices — so a `wip:`/`fixup!` subject in the outgoing range means a half-built
slice is being published, and the override log is the only honest way to say "I meant that".

DENIED: a `git push` whose outgoing commits (the branch's upstream, else the resolved default
branch of one of its remotes) include a subject matching `^(wip|tmp|temp|partial|checkpoint)\\b`
or `^(fixup!|amend!)`, or whose index holds unmerged paths. Also denied — with a distinct
"cannot verify" verdict that never claims the push is bad — every push whose outgoing range
cannot be determined: no upstream, no git remote at all, or no remote default branch
resolvable from the fetched refs. A pass in that state would certify a push this gate never
looked at; allowing it here was the defect (validated 2026-12-20).

ALLOWED:
  * a resolved range where EVERY outgoing commit is empty or is a `claim`/`lane: start` marker;
  * a command whose text carries a non-empty `PUSH_OVERRIDE="<reason>"` (logged, best effort);
  * every other git subcommand, other repositories, and anything unparseable.

Relation to `scripts/ci/push-check.sh` — the manual offline gate the denials cite — is shared
rules, NOT mirrored resolution: the subject regex and the unfinished-commit denial strings are
the same, but this hook discovers the base (clone records it in `refs/remotes/<remote>/HEAD`;
a hand-added remote falls back to the fetched `main`/`master` refs) while push-check.sh reads
only `@{u}` or a hard-coded `origin/main`. This hook is the live PreToolUse enforcement;
push-check.sh is wired into neither early-gate, gate.sh nor .githooks.

FAILS OPEN on an unparseable command, an unresolvable target repository, or a git error reading
a resolved range — never on a state it can name: an unbounded push is refused, not waved
through. Never touches the network — it reads local refs only.

Tested by `.claude/hooks/tests/test-unfinished-push-range.py` (range resolution, the
cannot-verify verdicts, the repair pins) and `.claude/hooks/tests/test-guards.py` (the
resolved-range denials, markers, override, fail-open).
"""

from __future__ import annotations

import json
import os
import re
import shlex
import subprocess
import sys
from datetime import datetime, timezone
from typing import NoReturn

# The offending subjects — must equal `scripts/ci/push-check.sh`.
SUBJECT_RE = re.compile(
    r"^(wip|tmp|temp|partial|checkpoint)\b|^(fixup!|amend!)", re.IGNORECASE
)
# An empty commit or a claim/lane-start marker is not "unfinished work".
CLAIM_RE = re.compile(r"^(claim|lane: start)\b", re.IGNORECASE)
# `PUSH_OVERRIDE="why"` or `PUSH_OVERRIDE=why`; empty quotes are not an override.
OVERRIDE_RE = re.compile(r'PUSH_OVERRIDE=(?:"([^"]*)"|(\S+))')

WRAPPERS = {"env", "command", "exec", "nohup", "time", "nice", "sudo", "caffeinate"}
# A heredoc BODY is data: writing a doc that shows `git push` must not be denied.
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")
# Git global options that take their value in the NEXT token.
GIT_VALUE_OPTS = {"-C", "-c", "--git-dir", "--work-tree", "--namespace", "--config-env"}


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
        elif ch in ";|\n":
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


def _common_dir(target: str) -> str | None:
    """The repo's `<git-common-dir>` — where the override log lives."""
    lines = _git(["rev-parse", "--git-common-dir"], target)
    if not lines:
        return None
    common = lines[0].strip()
    if not os.path.isabs(common):
        common = os.path.join(target, common)
    return common


def _is_git(tok: str) -> bool:
    return tok == "git" or tok.endswith("/git")


def _shell_command_flag(tokens: list[str]) -> int | None:
    for i, tok in enumerate(tokens[1:], start=1):
        if tok.startswith("--"):
            continue
        if tok.startswith("-") and "c" in tok[1:]:
            return i
    return None


def _push_index(tokens: list[str]) -> int | None:
    """Index of the `push` subcommand, past git's global options."""
    i = 1
    while i < len(tokens):
        tok = tokens[i]
        if tok in GIT_VALUE_OPTS:
            i += 2
            continue
        if tok.startswith("-"):
            i += 1
            continue
        return i if tok == "push" else None
    return None


def _is_empty(target: str, sha: str) -> bool:
    """An empty commit carries no tree change against its parent."""
    changed = _git(["diff-tree", "--root", "--no-commit-id", "--name-only", "-r", sha], target)
    return changed is None or not changed


def _remotes(target: str) -> list[str]:
    """The configured remote names; empty when the repository has none."""
    lines = _git(["remote"], target)
    return [line.strip() for line in lines or [] if line.strip()]


def _rev_ok(target: str, rev: str) -> bool:
    return _git(["rev-parse", "--verify", "--quiet", rev], target) is not None


def _default_base(target: str, remote: str) -> str | None:
    """A fetched remote-tracking ref for `remote`'s default branch, else None.

    `git clone` records the default in `refs/remotes/<remote>/HEAD`. A remote added by hand
    has no such record, so the two common default names are tried among the fetched refs —
    a bounded guess over local refs, never a network call.
    """
    lines = _git(["symbolic-ref", "--quiet", f"refs/remotes/{remote}/HEAD"], target)
    if lines:
        ref = lines[0].strip()
        if _rev_ok(target, ref):
            return ref
    for candidate in ("main", "master"):
        ref = f"refs/remotes/{remote}/{candidate}"
        if _rev_ok(target, ref):
            return ref
    return None


def _resolve_range(target: str) -> str | None:
    """The outgoing range, or None when it cannot be determined.

    HEAD-based like `scripts/ci/push-check.sh`: the range ends at HEAD because a PreToolUse
    push runs in the shell's cwd, on the branch being pushed. The base is the branch's own
    upstream when it has one, else the default branch of a configured remote — `origin`
    first when several exist, then alphabetical. The base is never hard-coded to
    `origin/main`: a `master`-default repo, an `--origin upstream` clone and a hand-added
    remote each resolve, or report unresolvable honestly.
    """
    if _rev_ok(target, "@{u}"):
        return "@{u}..HEAD"
    for remote in sorted(_remotes(target), key=lambda r: (r != "origin", r)):
        base = _default_base(target, remote)
        if base:
            return f"{base}..HEAD"
    return None


def _override_reason(command: str) -> str | None:
    match = OVERRIDE_RE.search(command)
    if not match:
        return None
    value = match.group(1) if match.group(1) is not None else (match.group(2) or "")
    value = value.strip()
    return value or None


def _log_override(common: str, reason: str) -> None:
    try:
        path = os.path.join(common, "conveyor-push-override.log")
        with open(path, "a", encoding="utf-8") as fh:
            fh.write(f"{datetime.now(timezone.utc).isoformat()}\t{reason}\n")
    except OSError:
        pass


def _evaluate(target: str, common: str, command: str) -> tuple[bool, str]:
    reason = _override_reason(command)
    if reason is not None:
        _log_override(common, reason)
        return True, f"override logged: {reason}"

    unmerged = _git(["ls-files", "-u"], target)
    if unmerged:
        return False, (
            "Refused: the index has unmerged paths — resolve the merge before pushing."
        )

    rng = _resolve_range(target)
    if rng is None:
        # No range means this gate checked nothing, so it must not report a pass — but the
        # refusal has to be honest about which state it is in and name a repair that exists.
        # A repo with no remote is never told to "fetch origin"; a repo whose remotes are
        # all there is told to fetch one of them.
        remotes = _remotes(target)
        if not remotes:
            return False, (
                "Refused: cannot verify this push — this repository has no git remote, so "
                "no outgoing range can be resolved and this gate checked nothing. A push to "
                "a configured remote fails without one, and a push to an explicit URL cannot "
                "be verified offline. Repair: git remote add origin <url> && git fetch "
                'origin, then re-run. Override if deliberate: PUSH_OVERRIDE="why"'
            )
        return False, (
            "Refused: cannot verify this push — the branch has no upstream and no remote "
            "default branch resolves from the fetched refs (remotes: "
            f"{', '.join(remotes)}), so this gate checked nothing. Repair: git fetch "
            "<remote>, or git remote set-head -a <remote> when its default is unknown, then "
            're-run. Override if deliberate: PUSH_OVERRIDE="why"'
        )

    raw = _git(["log", "--reverse", "--format=%H%x00%s", rng], target)
    if raw is None:
        return True, "cannot read the outgoing commits"

    commits: list[tuple[str, str]] = []
    for line in raw:
        sha, _, subject = line.partition("\x00")
        if sha:
            commits.append((sha, subject))

    # EVERY outgoing commit being empty or a marker is not a checkpoint.
    if all(CLAIM_RE.search(subject) or _is_empty(target, sha) for sha, subject in commits):
        return True, "every outgoing commit is an empty or claim marker"

    offending = [(sha, subject) for sha, subject in commits if SUBJECT_RE.search(subject)]
    if offending:
        return False, "\n".join(
            [
                "Refused: git push carries unfinished commits — a push is not a checkpoint.",
                *[f"{sha} {subject}" for sha, subject in offending],
                "Finish or squash the slice, then run: bash scripts/ci/push-check.sh",
                'Override with a reason: PUSH_OVERRIDE="why"',
                "The catalog and its sanctioned routes: the `conveyor-refusals` skill;",
                "a cause it cannot name is `dispatch conveyor-git-doctor`.",
            ]
        )
    return True, "no unfinished outgoing commit"


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). No stdin, no process exit — the test drives this directly."""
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
        if not _is_git(toks[0]):
            continue
        at = _push_index(toks)
        if at is None:
            continue

        # The push runs in `git -C <dir>`, else in the shell's cwd.
        target = current
        for i, tok in enumerate(toks[:at]):
            if tok == "-C" and i + 1 < len(toks):
                path = os.path.expanduser(toks[i + 1])
                if not os.path.isabs(path):
                    path = os.path.join(current or cwd, path)
                target = path
        if target is None:
            return True, "cannot resolve the push target (cwd unknown)"
        common = _common_dir(target)
        if common is None:
            return True, "cannot resolve the push target repository"
        ok, reason = _evaluate(target, common, command)
        if not ok:
            return ok, reason
    return True, ""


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
