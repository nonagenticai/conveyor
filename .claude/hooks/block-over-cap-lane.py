#!/usr/bin/env python3
"""PreToolUse hook: refuse a NEW `issue/<n>-*` or `wp/<project-key>-<wp8>-<slug>` branch at the
owner's WIP cap.

WHY: the WIP cap (`scripts/ci/wip.py`, `LANE_CAP`; owner decisions 2026-12-07, 2026-12-08,
2026-12-10, 2026-12-13, 2026-12-15 and 2026-12-30, now one hundred lanes) is consulted only by
`board.py --claim-check`, which sessions do not run. Measured 2026-12-08: 24-26 active lanes
against the cap of 4 then in force. This hook puts the cap where every session passes: the moment
a lane is made -- `git checkout -b`, `git switch -c`, `git worktree add -b` -- so an over-cap
claim is refused unless it carries an
audited reason. A work-package branch (`wp/<project-key>-<wp8>-<slug>`, ADR 0043) is a lane too:
`board.py --lane-count` counts it once per ref alongside the `issue/<n>` lanes.

This is NOT the PR-creation admission cap the owner removed on 2026-12-01 (see the
`block-unissued-pr.py` header): it gates the claim (a new `issue/*` or `wp/*` lane), not the PR.

DENIED in this repo, at or above the cap: a branch-creating command naming `issue/*` or a
`wp/<project-key>-<wp8>-<slug>` branch unless the same simple command carries a non-blank
`WIP_OVERRIDE="<reason>"` prefix. An admitted
override is appended to `~/.claude/wip-overrides.log` (or `WIP_OVERRIDE_LOG`) as one JSON
line; appending never fails the command.

ALLOWED silently: every other command and branch name (`rescue/*`, `automation/*`, ...),
another repository, and data inside a heredoc. A `project/<KEY>` or `tranche/<n>-<slug>` branch
(ADR 0044) is a roll-up branch, not a unit claim: creating one is admitted here and excluded
from the WIP lane count (the count is issue/* — and wp/* once #4166 lands — never a roll-up). The count is `WIP_LANE_COUNT` when it is an
integer (test/emergency path), else `board.py --lane-count` (20 s timeout). A lane whose issue
is closed is residue, not a claim: `board.py` excludes it from the count and names it, and the
deny message names the residue so the reaper (`aa-board-janitor`) can remove the branch.

FAILS OPEN on anything it cannot resolve -- an unparseable command, an unknown repo, an
unreadable count -- because a wrong deny blocks every lane creation in this repo. Every
decision that reads the count prints the count and the cap. An unreadable count is also reported
to the user and the session, with its cause: stderr of an allowed command is shown to nobody, and
the cap went unenforced unseen while the count took longer than its timeout (2026-12-30). The
same log as an override gets one line for it, with `"tag": "lane-count-unknown"` and the cause.

Tested by `.claude/hooks/tests/test-guards.py` through the same JSON payload the harness sends.
"""

from __future__ import annotations

import datetime as dt
import json
import os
import re
import shlex
import subprocess
import sys
from typing import NoReturn

REPO = "nonagenticai/conveyor"
BRANCH_PREFIX = "issue/"
COUNT_TIMEOUT_SECONDS = 20
# The start of the reason `decide` gives when it admits a lane without a count.
COUNT_UNKNOWN = "lane count unknown"
# The audit log tag of that admission; an override line carries no tag.
UNCOUNTED_TAG = "lane-count-unknown"
# A work-package branch (ADR 0043): `wp/<project-key>-<wp8>-<slug>`, wp8 = last 8 hex of the
# WBS work_package node UUID (`short_id` there). Mirrors `scripts/ci/work_package_lineage.py:WP_BRANCH_RE`.
WP_BRANCH_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
# ADR 0044 roll-up branches: a project or tranche branch is created by the roll-up owner, not
# claimed as a unit lane, and is never part of the WIP lane count.
ROLLUP_BRANCH_RE = re.compile(
    r"^(?:project/[A-Za-z0-9][A-Za-z0-9._-]*|tranche/\d+-[a-z0-9][a-z0-9-]*)$"
)

HOOK_DIR = os.path.dirname(os.path.abspath(__file__))
REPO_ROOT = os.path.dirname(os.path.dirname(HOOK_DIR))

# The cap is the single source: `scripts/ci/wip.py`. The fallback only covers a tree that
# cannot import it; the board path always returns the live cap in its JSON.
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts", "ci"))
try:
    from wip import LANE_CAP
except Exception:  # pragma: no cover - the repo always ships wip.py
    LANE_CAP = 100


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


def allow_uncounted(reason: str) -> NoReturn:
    """Admit the lane and say, to the user and the session, that the cap was not checked. No
    permission decision is given, so the command still meets the normal permission rules."""
    message = f"block-over-cap-lane: WIP cap NOT enforced for this branch: {reason}"
    print(
        json.dumps(
            {
                "systemMessage": message,
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "additionalContext": message,
                },
            }
        )
    )
    sys.exit(0)


WRAPPERS = {"env", "command", "exec", "nohup", "time", "nice", "sudo", "caffeinate"}

# A heredoc BODY is data: a document that mentions `git switch -c issue/x` must not be denied.
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")


def strip_heredocs(command: str) -> str:
    lines = command.split("\n")
    kept: list[str] = []
    i = 0
    while i < len(lines):
        line = lines[i]
        kept.append(line)
        match = HEREDOC.search(line)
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


def _repo_common_root(path: str) -> str | None:
    """This tree's repository common root (`--show-toplevel` plus `--git-common-dir`, so a
    linked worktree resolves to the shared repository, exactly as `block-unissued-pr.py`)."""
    lines = _git(["rev-parse", "--show-toplevel", "--git-common-dir"], path)
    if not lines or len(lines) < 2:
        return None
    common = lines[1].strip()
    if not os.path.isabs(common):
        common = os.path.join(path, common)
    return os.path.dirname(os.path.realpath(common))


def _resolve_repo(path: str | None) -> str | None:
    """The repository common root for a command directory, or None.

    `git rev-parse --show-toplevel` is asked at the effective command directory (so a `cd`
    into another repo is not this repo); `CLAUDE_PROJECT_DIR` -- the session's project -- is
    the fallback when no directory can be resolved at all.
    """
    if path:
        root = _repo_common_root(path)
        if root:
            return root
    env = os.environ.get("CLAUDE_PROJECT_DIR")
    if env and os.path.isdir(env):
        return _repo_common_root(env)
    return None


def _shell_command_flag(tokens: list[str]) -> int | None:
    """The index of `-c` even when clustered (`-lc`, `-ec`); None when the shell has no -c."""
    for i, tok in enumerate(tokens[1:], start=1):
        if tok.startswith("--"):
            continue
        if tok.startswith("-") and "c" in tok[1:]:
            return i
    return None


def _git_command(tokens: list[str]) -> tuple[str | None, str | None]:
    """(subcommand, `git -C` directory). Only a real command word counts: a quoted mention of
    `git` is not the command, exactly as `block-unissued-pr.py` treats `gh`."""
    if not tokens or not (tokens[0] == "git" or tokens[0].endswith("/git")):
        return None, None
    i = 1
    base: str | None = None
    while i < len(tokens):
        tok = tokens[i]
        if tok == "-C":
            if i + 1 >= len(tokens):
                return None, None
            base = tokens[i + 1]
            i += 2
            continue
        if tok == "-c":  # git -c key=value: a config override, not a subcommand
            i += 2
            continue
        if tok.startswith("-"):
            i += 1
            continue
        return tok, base
    return None, None


def _flag_value(tokens: list[str], flags: tuple[str, ...]) -> str | None:
    """The value of the first of `flags`, whether `-b NAME`, `--create NAME`, `--create=NAME`
    or the attached short form `-bNAME`. Attached short forms are how git parse-options reads
    a short option, so `git switch -cissue/x` creates the same lane as `-c issue/x`."""
    for i, tok in enumerate(tokens):
        if tok in flags:
            return tokens[i + 1] if i + 1 < len(tokens) else None
        if tok.startswith("--") and "=" in tok:
            name, value = tok.split("=", 1)
            if name in flags:
                return value
        for flag in flags:
            if not flag.startswith("--") and tok.startswith(flag) and len(tok) > len(flag):
                return tok[len(flag):] or None
    return None


def _new_branch(tokens: list[str]) -> tuple[str | None, str | None]:
    """(the new branch name, `git -C` directory) for a branch-CREATING git command.

    `checkout -b/-B/--orphan`, `switch -c/-C/--create/--force-create`, and `worktree add
    -b/-B/--branch`. Anything else -- including `git worktree add <path> <existing-branch>` --
    creates no lane and returns (None, None).
    """
    sub, base = _git_command(tokens)
    if sub == "checkout":
        return _flag_value(tokens, ("-b", "-B", "--orphan")), base
    if sub == "switch":
        return _flag_value(tokens, ("-c", "-C", "--create", "--force-create")), base
    if sub == "worktree":
        try:
            index = tokens.index("worktree")
        except ValueError:
            return None, None
        rest = tokens[index + 1:]
        if not rest or rest[0] != "add":
            return None, None
        return _flag_value(rest[1:], ("-b", "-B", "--branch")), base
    return None, None


def _override_reason(tokens: list[str]) -> str | None:
    """The non-blank `WIP_OVERRIDE="<reason>"` prefix on this simple command, or None.

    Only a leading assignment (optionally behind a wrapper such as `env`) counts: a mention
    inside a document or an echo is not an audit record. `WIP_OVERRIDE=""` is blank and is
    not an override.
    """
    for tok in tokens:
        name, sep, value = tok.partition("=")
        if sep and name.isidentifier():
            if name == "WIP_OVERRIDE":
                return value.strip() or None
            continue
        if tok in WRAPPERS:
            continue
        break
    return None


def lane_count() -> dict:
    """The lane evidence, or `{"error": <cause>}` when it cannot be read (the caller fails open).

    `WIP_LANE_COUNT` pinned to an integer is the documented test/emergency path; otherwise
    `board.py --lane-count` is the single source, with the same 20 s the other guards allow.
    """
    raw = os.environ.get("WIP_LANE_COUNT", "").strip()
    if re.fullmatch(r"-?\d+", raw):
        return {"count": int(raw), "cap": LANE_CAP, "lanes": [], "residue": [], "source": "env"}
    script = os.path.join(REPO_ROOT, "scripts", "ci", "board.py")
    try:
        out = subprocess.run(
            [sys.executable or "python3", script, "--repo", REPO, "--lane-count", "--json"],
            capture_output=True,
            text=True,
            timeout=COUNT_TIMEOUT_SECONDS,
            cwd=REPO_ROOT,
            check=False,
        )
    except subprocess.TimeoutExpired:
        return {"error": f"`board.py --lane-count` took longer than {COUNT_TIMEOUT_SECONDS} s"}
    except (OSError, subprocess.SubprocessError) as error:
        return {"error": f"`board.py --lane-count` did not run: {error}"}
    if out.returncode != 0:
        detail = (out.stderr.strip().splitlines() or ["no message"])[-1][:200]
        return {"error": f"`board.py --lane-count` exited {out.returncode}: {detail}"}
    try:
        data = json.loads(out.stdout)
    except (json.JSONDecodeError, ValueError):
        data = None
    if not isinstance(data, dict):
        return {"error": "`board.py --lane-count` printed no JSON object"}
    count, cap = data.get("count"), data.get("cap")
    if not isinstance(count, int) or not isinstance(cap, int):
        return {"error": "`board.py --lane-count` printed no count and cap"}
    return {
        "count": count,
        "cap": cap,
        "lanes": [str(lane) for lane in data.get("lanes") or []],
        "residue": [str(ref) for ref in data.get("residue") or []],
        "source": "board",
    }


def _log_override(lane: str, info: dict, reason: str, cwd: str) -> None:
    """One audit line for a lane admitted at the cap by `WIP_OVERRIDE`."""
    _append_log(
        {"lane": lane, "count": info["count"], "cap": info["cap"], "reason": reason, "cwd": cwd}
    )


def _log_uncounted(lane: str, cause: str, cwd: str) -> None:
    """One audit line for a lane admitted because the count could not be read."""
    _append_log(
        {"tag": UNCOUNTED_TAG, "repo": REPO, "lane": lane, "cause": cause, "cwd": cwd}
    )


def _append_log(fields: dict) -> None:
    """Append one JSON line to the audit log. Never fails the command."""
    path = os.path.expanduser(
        os.environ.get("WIP_OVERRIDE_LOG") or "~/.claude/wip-overrides.log"
    )
    entry = {
        "timestamp": dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds"),
        **fields,
    }
    try:
        parent = os.path.dirname(path)
        if parent:
            os.makedirs(parent, exist_ok=True)
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(json.dumps(entry) + "\n")
    except OSError:
        pass  # the trail is an audit aid; a failed append never blocks an admitted lane


def _deny_reason(lane: str, info: dict) -> str:
    lanes = ", ".join(info["lanes"]) or "(lane list unavailable)"
    lines = [
        f"Lane denied: {info['count']} active lane(s) at the cap of {info['cap']}; "
        f"creating `{lane}` would make one more.",
        f"Active lanes: {lanes}.",
        "The owner's WIP cap (direction 2026-12-07; scripts/ci/wip.py) admits no new "
        "`issue/*` or `wp/*` lane at or above it.",
        "To claim deliberately, re-run the same command with an audited reason prefix:",
        '  WIP_OVERRIDE="<why this lane is admitted>" git switch -c issue/<n>-<slug>',
        '  (or a work-package branch wp/<project-key>-<wp8>-<slug>)',
        "The override is appended to ~/.claude/wip-overrides.log.",
    ]
    if info.get("residue"):
        lines.append(
            "Residue on closed issues (not counted; branches the reaper may remove): "
            + ", ".join(info["residue"])
        )
    lines.append(
        "If a lane above is dead (no recent commit, no open PR), reap it first with the "
        "`aa-board-janitor` agent, then retry."
    )
    lines.append("Full catalog: the `conveyor-refusals` skill.")
    return "\n".join(lines)


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). An empty reason means the command was not a lane creation (silent).
    Pure enough to test; no stdin, no process exit."""
    try:
        parts = split_simple(strip_heredocs(command))
    except ValueError:
        return True, "unparseable command — allowed (fail open)"

    this_repo = _repo_common_root(HOOK_DIR)
    if this_repo is None:
        return True, "cannot resolve this hook's repo — allowed (fail open)"

    current = cwd
    for part in parts:
        toks = tokens_of(part)
        if toks is None:
            return True, "unparseable simple command — allowed (fail open)"
        override = _override_reason(toks)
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
        # `bash -c '<script>'` / `eval <script>` run the inner command; a guard that stops at
        # the wrapper is a bypass (two levels max, as `block-unissued-pr.py`).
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
        lane, base = _new_branch(toks)
        if lane is None:
            continue
        if ROLLUP_BRANCH_RE.match(lane):
            # A roll-up branch (project/<KEY>, tranche/<n>-<slug>) is not a unit lane: it is
            # excluded from the WIP cap and the count (ADR 0044).
            continue
        if not (lane.startswith(BRANCH_PREFIX) or WP_BRANCH_RE.match(lane)):
            continue
        if base is not None:
            target = os.path.expanduser(base)
            if not os.path.isabs(target):
                target = os.path.join(current or cwd, target)
        else:
            target = current
        repo = _resolve_repo(target)
        if repo is None:
            return True, f"`{lane}`: repository cannot be resolved — allowed (fail open)"
        if os.path.realpath(repo) != os.path.realpath(this_repo):
            continue  # another repository: out of scope, silently
        info = lane_count()
        if "error" in info:
            _log_uncounted(lane, info["error"], cwd)
            return True, f"{COUNT_UNKNOWN} ({info['error']}) — `{lane}` allowed (fail open)"
        summary = f"lane count {info['count']}/{info['cap']}"
        if info["count"] < info["cap"]:
            return True, f"{summary} — below the cap; `{lane}` allowed"
        if override is not None:
            _log_override(lane, info, override, cwd)
            return True, f'{summary} — at the cap; WIP_OVERRIDE "{override}" recorded'
        return False, _deny_reason(lane, info)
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
    if reason:
        print(f"block-over-cap-lane: {reason}", file=sys.stderr)
    if ok and reason.startswith(COUNT_UNKNOWN):
        allow_uncounted(reason)
    if ok:
        allow()
    deny(reason)


if __name__ == "__main__":
    main()
