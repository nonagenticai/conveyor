#!/usr/bin/env python3
"""PreToolUse hook: deny a `git push` that carries unfinished commits in conveyor.

A push is not a checkpoint. The lane protocol pushes the claim branch BEFORE the work, then
pushes finished slices — so a `wip:`/`fixup!` subject in the outgoing range means a half-built
slice is being published, and the override log is the only honest way to say "I meant that".

DENIED: a `git push` whose outgoing commits (the branch's upstream, else the resolved default
branch of the remote it is pushing to) include a subject matching
`^(wip|tmp|temp|partial|checkpoint)\\b` or `^(fixup!|amend!)`, or whose index holds unmerged
paths. Also denied — with a distinct "cannot verify" verdict that never claims the push is bad —
every push whose outgoing range cannot be determined: no git remote at all, or a remote that
HAS recorded refs but none of them resolves to a default branch. A pass in that state would
certify a push this gate never looked at; allowing it here was the defect (validated
2026-12-20).

NOT DENIED, but checked: a remote with NO recorded ref at all — a first push. There is nothing
on that remote to compare against, so every commit reachable from HEAD is the outgoing set.
That is the exact set for an empty remote and a safe over-approximation for a remote that has
simply never been fetched here. Refusing this state was the defect fixed 2026-12-21: it blocked
the ordinary first push (`git init` … `git remote add origin <empty bare>` … `git push -u
origin main`) and named repairs that cannot work in it — `git fetch` of an empty remote
fetches nothing and `git remote set-head -a` exits 1 with "Cannot determine remote HEAD".

ALLOWED:
  * a resolved range where EVERY outgoing commit is empty or is a `claim`/`lane: start` marker;
  * a first push whose whole history carries no offending subject;
  * a command whose text carries a non-empty `PUSH_OVERRIDE="<reason>"` (logged, best effort);
  * every other git subcommand, other repositories, and anything unparseable.

Relation to `scripts/ci/push-check.sh` — the manual offline gate the denials cite — is shared
rules AND shared base discovery: the subject regex, the unfinished-commit denial strings and
the upstream → recorded-default → first-push order are the same in both. It cannot see the
command line, so it has no push target to prefer and falls back to origin-first ordering.
This hook is the live PreToolUse enforcement; push-check.sh is wired into neither early-gate,
gate.sh nor .githooks.

FAILS OPEN on an unparseable command, an unresolvable target repository, or a git error reading
a resolved range — never on a state it can name: an unbounded push is refused, not waved
through. Never touches the network — it reads local refs only. That is also why a first push
is *assumed* rather than proved: knowing whether a remote is empty would need a network probe.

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


def _has_recorded_refs(target: str, remote: str) -> bool:
    """Whether ANY ref is recorded for `remote` — the signal that separates a first push
    (nothing on that remote yet) from a remote whose default simply has not been fetched."""
    return bool(_git(["for-each-ref", "--format=%(refname)", f"refs/remotes/{remote}/"], target))


def _push_remote(tokens: list[str], at: int, target: str) -> str | None:
    """The remote this push names, when its first positional argument is a configured one.

    `git push -u origin main` names `origin`. A bare `git push` names nothing, and
    `git push <url> <refspec>` names a URL rather than a configured remote; both return
    None and the base falls back to origin-first discovery. Only a token that IS a
    configured remote name is taken, so a branch or URL sitting in that position changes
    nothing.
    """
    configured = set(_remotes(target))
    for tok in tokens[at + 1 :]:
        if tok.startswith("-"):
            continue
        return tok if tok in configured else None
    return None


def _resolve_range(target: str, push_remote: str | None) -> tuple[str | None, str]:
    """(range, kind) — the outgoing range, and what the hook could prove about it.

    `kind` is one of:
      upstream        `@{u}..HEAD`, the branch's own configured upstream;
      remote-default  the push target's recorded default branch;
      first-push      no ref at all is recorded for the target remote — there is nothing
                      there to compare against, so the outgoing set is every commit
                      reachable from HEAD;
      no-base         the target remote HAS recorded refs but none resolves to a default
                      branch, so no range can be computed;
      no-remote       the repository has no remote at all.

    The remote the push names decides the base. Preferring `origin` over the remote being
    pushed to measured as a false refusal on 2026-12-21: a branch based on a freshly added
    `upstream` was measured against the stale `origin`'s history, and a `checkpoint:` commit
    already published on `upstream` was denied when pushing to `upstream` itself.
    """
    if _rev_ok(target, "@{u}"):
        return "@{u}..HEAD", "upstream"

    remotes = _remotes(target)
    if not remotes:
        return None, "no-remote"

    order = (
        [push_remote]
        if push_remote
        else sorted(remotes, key=lambda r: (r != "origin", r))
    )
    for remote in order:
        base = _default_base(target, remote)
        if base:
            return f"{base}..HEAD", "remote-default"

    for remote in order:
        if not _has_recorded_refs(target, remote):
            return None, "first-push"
    return None, "no-base"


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


def _evaluate(
    target: str, common: str, command: str, push_remote: str | None = None
) -> tuple[bool, str]:
    reason = _override_reason(command)
    if reason is not None:
        _log_override(common, reason)
        return True, f"override logged: {reason}"

    unmerged = _git(["ls-files", "-u"], target)
    if unmerged:
        return False, (
            "Refused: the index has unmerged paths — resolve the merge before pushing."
        )

    rng, kind = _resolve_range(target, push_remote)
    assumed = ""
    if kind == "first-push":
        # Nothing is recorded for the target remote, so there is no base to measure
        # against. Every commit reachable from HEAD is then the outgoing set: the exact
        # set for an empty remote, and a safe over-approximation for one that has simply
        # never been fetched here. Refusing instead blocked the ordinary first push and
        # named repairs that cannot work in it.
        if not _rev_ok(target, "HEAD"):
            return True, "no commits to push — unborn HEAD"
        rng = "HEAD"
        assumed = (
            "The outgoing set was assumed, not measured: no ref is recorded for "
            f"{push_remote or 'any remote'}, so every commit reachable from HEAD was "
            "checked. If this remote already holds history, it has never been fetched here."
        )
    elif rng is None:
        # No range means this gate checked nothing, so it must not report a pass — but the
        # refusal has to be honest about which state it is in and name a repair that exists.
        # `git fetch <remote>` is the one repair that always applies: it recreates
        # refs/remotes/<remote>/HEAD on a remote that advertises one. `git remote set-head
        # -a` is NOT recommended — it exits 1 whenever the remote's HEAD does not name an
        # existing branch, which includes every empty remote.
        remotes = _remotes(target)
        if kind == "no-remote":
            return False, (
                "Refused: cannot verify this push — this repository has no git remote, so "
                "no outgoing range can be resolved and this gate checked nothing. A push to "
                "a configured remote fails without one, and a push to an explicit URL cannot "
                "be verified offline. Repair: git remote add origin <url> && git fetch "
                'origin, then re-run. Override if deliberate: PUSH_OVERRIDE="why"'
            )
        named = push_remote is not None
        return False, (
            "Refused: cannot verify this push — the branch has no upstream and no remote "
            "default branch resolves from the recorded refs ("
            f"{'remote' if named else 'remotes'}: "
            f"{push_remote if named else ', '.join(remotes)}), so this gate checked nothing. "
            "Repair: git fetch "
            f"{push_remote if named else '<remote>'}, then re-run. "
            'Override if deliberate: PUSH_OVERRIDE="why"'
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
        lines = [
            "Refused: git push carries unfinished commits — a push is not a checkpoint.",
            *[f"{sha} {subject}" for sha, subject in offending],
        ]
        if assumed:
            lines.append(assumed)
        lines += [
            "Finish or squash the slice, then run: bash scripts/ci/push-check.sh",
            'Override with a reason: PUSH_OVERRIDE="why"',
            "The catalog and its sanctioned routes: the `conveyor-refusals` skill;",
            "a cause it cannot name is `dispatch conveyor-git-doctor`.",
        ]
        return False, "\n".join(lines)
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
        ok, reason = _evaluate(target, common, command, _push_remote(toks, at, target))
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
