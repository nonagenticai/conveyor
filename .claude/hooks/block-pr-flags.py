#!/usr/bin/env python3
"""PreToolUse hook: deny the PR flags that break the live conveyor flow.

The delivery protocol (docs/plans/03-DELIVERY.md § The PR — exactly one) says: a PR opens
non-draft only when the declared gate is green, and merge is enqueue on the merge queue
(`gh pr merge <n> --auto`). The queue squashes on the latest base, so `--squash` is not a flag a
session passes and `--delete-branch` is rejected outright on a queue repo (branch deletion is a
separate step after the merge).

DENIED in this repo:
  * `gh pr create ... --draft` (also `-d`) — a draft PR to probe CI spends the CI budget;
  * `gh pr merge ... --squash` (also `-s`) or `--delete-branch` (also `-d`);
  * `gh pr merge ...` when the session-level queue arming guard
    (`scripts/ci/queue_latency.py --guard-merge-command`, conveyor#3374) refuses the arming:
    the PR head's newest preflight run is red or the lookup cannot be resolved. A head with no
    preflight run is allowed (preflight.yml is manual workflow_dispatch only). The guard fails
    closed on a missing script, a timeout or a non-zero exit.

ADR 0044 (hierarchical branch/merge CI, 2026-12-27) makes `--squash` base-aware: a merge whose
PR base is NOT `main` (a `project/<KEY>` or `tranche/<n>-<slug>` roll-up) squashes directly on a
green strict-up-to-date PR with no merge queue, so `--squash` is allowed there. On `main` the
merge queue squashes on the latest base, so `--squash` stays denied there. The PR base is read
from `gh pr view <ref> --json baseRefName`; `CONVEYOR_PR_BASE_JSON` is the documented
test/emergency pin (a JSON object mapping the PR ref to its base branch). An unresolved base
keeps the `main` rule (deny `--squash`, run the queue arming guard).

ALLOWED: `gh pr merge <n> --auto`, a plain `gh pr merge <n>`, `gh pr merge <n> --squash` when the
PR base is not `main`, every other `gh pr` command, another repository (`-R`), a quoted mention
and data inside a heredoc.

FAILS OPEN on anything it cannot resolve: an unparseable command, an unreadable cwd, another
repository. A wrong deny blocks every PR merge for every session in this repo. The queue arming
guard is the deliberate exception: it fails CLOSED (a merge is never admitted without it).

Full catalog: the `conveyor-refusals` skill.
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

REPO = "nonagenticai/conveyor"
# The documented test/emergency pin for the PR-base lookup: a JSON object mapping the PR ref
# (its number or branch) to its base branch (`{"123": "project/T1"}`). Set, the hook never
# calls `gh pr view`.
PR_BASE_PIN_ENV = "CONVEYOR_PR_BASE_JSON"
WRAPPERS = {"env", "command", "exec", "nohup", "time", "nice", "sudo", "caffeinate"}
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")
# The hook's own checkout (a linked worktree may be newer than the shared checkout's working tree).
HOOK_DIR = os.path.dirname(os.path.abspath(__file__))
REPO_ROOT = os.path.dirname(os.path.dirname(HOOK_DIR))
QUEUE_GUARD_TIMEOUT = 30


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
    """The index of `-c` even when clustered (`-lc`, `-ec`); None when the shell has no -c."""
    for i, tok in enumerate(tokens[1:], start=1):
        if tok.startswith("--"):
            continue
        if tok.startswith("-") and "c" in tok[1:]:
            return i
    return None


def _flag(tokens: list[str], *names: str) -> str | None:
    for i, tok in enumerate(tokens):
        for name in names:
            if tok == name:
                return tokens[i + 1] if i + 1 < len(tokens) else None
            if tok.startswith(name + "="):
                return tok.split("=", 1)[1]
    return None


def _pr_subcommand(tokens: list[str]) -> tuple[str | None, list[str]]:
    """Return (subcommand, args) for `gh pr create|merge ...`, else (None, []).

    `gh` must be the COMMAND WORD (or an absolute path ending in /gh), not a quoted mention.
    Global options before `pr` (for example `gh -R owner/repo pr merge`) are skipped.
    """
    if not tokens or not (tokens[0] == "gh" or tokens[0].endswith("/gh")):
        return None, []
    try:
        at = tokens.index("pr", 1)
    except ValueError:
        return None, []
    if at + 1 >= len(tokens):
        return None, []
    sub = tokens[at + 1]
    if sub not in ("create", "merge"):
        return None, []
    return sub, tokens[at + 2 :]


def _has_flag(args: list[str], *names: str) -> bool:
    for tok in args:
        if tok in names:
            return True
        for name in names:
            if tok.startswith(name + "="):
                return True
    return False


def _pr_ref(args: list[str]) -> str | None:
    """The PR positional argument of `gh pr merge` (number, branch or URL), or None."""
    for tok in args:
        if tok.startswith("-"):
            continue
        return tok
    return None


def _resolve_pr_base(ref: str | None, cwd: str) -> str | None:
    """The PR's base branch, or None when it cannot be resolved.

    `CONVEYOR_PR_BASE_JSON` is the documented test/emergency pin (a JSON object mapping the PR
    ref to its base branch). Otherwise `gh pr view <ref> --json baseRefName` is read with a 10 s
    timeout; with no ref the current branch's PR is resolved by `gh pr view`. Any failure returns
    None and the caller keeps the main-base rule.
    """
    pinned = os.environ.get(PR_BASE_PIN_ENV, "").strip()
    if pinned:
        try:
            data = json.loads(pinned)
        except json.JSONDecodeError:
            return None
        if not isinstance(data, dict) or ref is None:
            return None
        value = data.get(str(ref))
        return str(value) if isinstance(value, str) and value.strip() else None
    cmd = ["gh", "pr", "view"]
    if ref:
        cmd.append(str(ref))
    cmd += ["--repo", REPO, "--json", "baseRefName", "--jq", ".baseRefName"]
    try:
        out = subprocess.run(
            cmd, capture_output=True, text=True, timeout=10, cwd=cwd, check=False
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode != 0:
        return None
    base = (out.stdout or "").strip()
    return base or None


# Module-level indirection so the guard suite can stub the subprocess (which calls `gh`).
_PR_BASE = _resolve_pr_base


def _queue_arming_guard(command: str, cwd: str, repo_root: str) -> tuple[bool, str]:
    """(allow, reason) from `scripts/ci/queue_latency.py --guard-merge-command`.

    Refuses a merge while the PR head's newest preflight run is red or cannot be resolved.
    Fails CLOSED: a missing script, a timeout or any non-zero exit denies the merge — unlike
    the flag checks below, a merge is never admitted without the arming check (conveyor#3374).
    """
    script = os.path.join(repo_root, "scripts", "ci", "queue_latency.py")
    if not os.path.isfile(script):
        return False, (
            "PR merge denied: the queue arming guard script is missing "
            f"({script}).\n"
            "Restore scripts/ci/queue_latency.py; a merge is never admitted without the "
            "preflight arming check.\n"
            "Full catalog: the `conveyor-refusals` skill."
        )
    run_cwd = cwd if cwd and os.path.isdir(cwd) else repo_root
    try:
        out = subprocess.run(
            [
                sys.executable or "python3",
                script,
                "--repo",
                REPO,
                "--guard-merge-command",
                command,
            ],
            capture_output=True,
            text=True,
            timeout=QUEUE_GUARD_TIMEOUT,
            cwd=run_cwd,
            check=False,
        )
    except (OSError, subprocess.SubprocessError) as exc:
        return False, (
            "PR merge denied: the queue arming guard could not run "
            f"({exc.__class__.__name__}: {exc}).\n"
            "Resolve the guard failure before `gh pr merge`.\n"
            "Full catalog: the `conveyor-refusals` skill."
        )
    if out.returncode != 0:
        detail = (out.stdout or out.stderr or "").strip()
        line = detail.splitlines()[-1] if detail else f"exit {out.returncode}"
        return False, (
            "PR merge denied: queue arming refused.\n"
            f"{line}\n"
            "Fix the failing preflight run and re-dispatch it at the new head before `gh pr merge <n> --auto`.\n"
            "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
            "Full catalog: the `conveyor-refusals` skill."
        )
    return True, "queue arming guard allowed"


# Module-level indirection so the guard suite can stub the subprocess (which calls `gh`).
_QUEUE_GUARD = _queue_arming_guard


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). Pure enough to test; no stdin, no process exit."""
    here = os.path.dirname(os.path.abspath(__file__))
    repo_root = _repo_common_root(here)
    if not repo_root:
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

        sub, args = _pr_subcommand(toks)
        if sub is None:
            continue

        repo_arg = _flag(toks, "-R", "--repo")
        if repo_arg is not None:
            if repo_arg.lower() != REPO:
                continue  # another repo: out of scope
        else:
            if current is None:
                return True, "cwd cannot be resolved"
            lines = _git(["rev-parse", "--show-toplevel", "--git-common-dir"], current)
            if not lines or len(lines) < 2:
                continue  # not a repo we can resolve: fail open
            common = lines[1].strip()
            if not os.path.isabs(common):
                common = os.path.join(current, common)
            if os.path.realpath(os.path.dirname(common)) != os.path.realpath(repo_root):
                continue  # a different repository

        if sub == "create" and _has_flag(args, "--draft", "-d"):
            return False, (
                "PR denied: `--draft` is not allowed; open the PR non-draft only when the "
                "declared gate is green (a draft PR to probe CI spends the 2-run budget).\n"
                "Open it without `--draft` after `issue-verify` has signed the head off.\n"
                "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
                "Full catalog: the `conveyor-refusals` skill."
            )

        if sub == "merge":
            base = _PR_BASE(_pr_ref(args), current or cwd)
            lower_level = base is not None and base != "main"
            if _has_flag(args, "--squash", "-s") and not lower_level:
                return False, (
                    "PR merge denied: `--squash` is not allowed on `main`.\n"
                    "main merges through the merge queue, which squashes on the latest base. "
                    "Enqueue with:\n"
                    "  gh pr merge <n> --auto\n"
                    "No `--squash`, no `--delete-branch`; delete the branch separately after "
                    "the merge. A project/tranche roll-up (base not `main`) may use `--squash`.\n"
                    "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
                    "Full catalog: the `conveyor-refusals` skill."
                )
            if _has_flag(args, "--delete-branch", "-d"):
                return False, (
                    "PR merge denied: `--delete-branch` is not allowed on the queue repo.\n"
                    "Enqueue with `gh pr merge <n> --auto` (the queue squashes on the latest "
                    "base); delete the branch separately after the merge with "
                    "`git push origin --delete <branch>`.\n"
                    "Protocol: docs/plans/03-DELIVERY.md § The PR — exactly one.\n"
                    "Full catalog: the `conveyor-refusals` skill."
                )
            if not lower_level:
                # The queue arming guard is main-only: a roll-up below main has no merge queue
                # and its head carries no preflight run (project/** and tranche/** get no push CI).
                guard_ok, guard_reason = _QUEUE_GUARD(part, current or cwd, REPO_ROOT)
                if not guard_ok:
                    return False, guard_reason
    return True, "no forbidden PR flag found"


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
