#!/usr/bin/env python3
"""PreToolUse hook: deny a docs-only `gh pr create` in conveyor before CI runner time is spent.

Owner directive (2026-12-28): stop "documentation update" / docs-only PRs EARLY and require
their files to be folded into the PR of the project's code change or into an open batch PR.

DENIED in this repo (default repo, or `-R/--repo nonagenticai/conveyor`): the branch diff
against `origin/main` is non-empty and EVERY changed path is documentation-only — a path under
`docs/`, a `*.md` / `*.txt` file, or a `README` file, and not under a code path (`crates/`,
`apps/`, `scripts/`, `.github/`, `.claude/`, `seed/`, `migrations/`, `Cargo.*`, `Dockerfile`).
With `--head <branch>` the judged diff is `origin/main...<branch>` (resolved by git rev-parse),
not the cwd worktree. A shell-dynamic head (`$VAR`, `$(...)`) is judged on the cwd worktree. A missing `origin/main` is unreadable and fails open; it is never
narrowed to `HEAD~1..HEAD`.

EXEMPT:
  * a batch branch — its name contains `batch` (case-insensitive);
  * a roll-up branch — its name starts with `project/` or `tranche/`;
  * a diff that also touches a code path.

ALLOWED also on anything unresolvable (unparseable command, a diff git cannot compute, a cwd
that is not a repository): a wrong deny blocks PR creation for every session in this repo.
The rule fails CLOSED only on a clear docs-only diff.

The parser is deliberately the same shape as `block-ungated-pr.py` (WRAPPERS, heredoc stripping,
simple-command splitting, `bash -c` recursion): a guard that stops at a wrapper is a bypass.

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

WRAPPERS = {"env", "command", "exec", "nohup", "time", "nice", "sudo", "caffeinate", "timeout", "xargs"}
WRAPPER_VALUE_FLAGS = {
    "env": {"-u", "--unset", "-C", "--chdir"},
    "nice": {"-n", "--adjustment"},
    "sudo": {
        "-u", "--user", "-g", "--group", "-p", "--prompt", "-C", "--close-from",
        "-D", "--chdir", "-h", "--host", "-r", "--role", "-t", "--type",
    },
    "timeout": {"-s", "--signal", "-k", "--kill-after"},
    "xargs": {
        "-a", "--arg-file", "-d", "--delimiter", "-E", "--eof", "-I", "--replace",
        "-L", "--max-lines", "-n", "--max-args", "-P", "--max-procs", "-s", "--max-chars",
    },
}
# `gh` accepts global flags BEFORE the subcommand (`gh -R owner/name pr create`), and a command
# substitution (`url=$(gh pr create ...)`) hides the command word from a token scan. Both were
# measured bypasses of the first version of the PR guards; the regex covers the substitution form.
SUBST_GH_PR = re.compile(r"(?:\$\(\s*|`\s*)gh\b[^)`\n]*\bpr\s+create\b")
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")

# A changed path under one of these is a code path, never documentation-only — even when the
# file ends in `.md` (`.claude/skills/.../SKILL.md`, `.github/README.md`).
CODE_PREFIXES = (
    "crates/",
    "apps/",
    "scripts/",
    ".github/",
    ".claude/",
    "seed/",
    "migrations/",
)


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
    """A heredoc BODY is data: a document that shows a PR command must not be denied."""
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
            # `$(` opens a command substitution, not a new simple command (conveyor#3318).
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
    return [part.strip() for part in parts if part.strip()]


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
            wrapper = tok
            i += 1
            if wrapper == "timeout" and i < len(tokens):
                i += 1  # the duration (`timeout 10 gh ...`)
            while i < len(tokens) and tokens[i].startswith("-"):
                option = tokens[i]
                i += 1
                if option in WRAPPER_VALUE_FLAGS.get(wrapper, set()) and i < len(tokens):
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


def _repo_root() -> str | None:
    """This hook's repository root, resolved from the file's own location."""
    here = os.path.dirname(os.path.abspath(__file__))
    lines = _git(["rev-parse", "--git-common-dir"], here)
    if not lines:
        return None
    common = lines[0].strip()
    if not os.path.isabs(common):
        common = os.path.join(here, common)
    return os.path.dirname(os.path.realpath(common))


def _remote_is_ours(cwd: str) -> bool:
    """A separate clone of this repository is governed too (block-ungated-pr's hole)."""
    for name in ("origin", "upstream"):
        lines = _git(["remote", "get-url", name], cwd)
        if not lines:
            continue
        url = lines[0].strip().rstrip("/")
        if url.endswith(".git"):
            url = url[:-4]
        if url.endswith(REPO):
            return True
    return False


def _flag(tokens: list[str], *names: str) -> str | None:
    for i, tok in enumerate(tokens):
        for name in names:
            if tok == name:
                return tokens[i + 1] if i + 1 < len(tokens) else None
            if tok.startswith(name + "="):
                return tok.split("=", 1)[1]
    return None


def _pr_create(tokens: list[str]) -> bool:
    """`gh` must be the COMMAND WORD (or an absolute path ending in /gh), not a quoted mention.

    Global flags may precede the subcommand (`gh -R owner/name pr create`), so they are skipped
    before the `pr create` pair is read.
    """
    if not tokens or not (tokens[0] == "gh" or tokens[0].endswith("/gh")):
        return False
    i = 1
    while i < len(tokens):
        tok = tokens[i]
        if tok in ("-R", "--repo", "--hostname"):
            i += 2
            continue
        if tok.startswith("--repo=") or tok.startswith("--hostname="):
            i += 1
            continue
        if tok in ("--version", "--help", "-h"):
            return False
        break
    return i + 1 < len(tokens) and tokens[i] == "pr" and tokens[i + 1] == "create"


def _shell_command_flag(tokens: list[str]) -> int | None:
    for i, tok in enumerate(tokens[1:], start=1):
        if tok.startswith("--"):
            continue
        if tok.startswith("-") and "c" in tok[1:]:
            return i
    return None


def is_docs_only_path(path: str) -> bool:
    """True when one changed path is documentation-only (the owner's 2026-12-28 definition).

    Documentation-only: `docs/**`, any `*.md` / `*.txt`, or a `README` file. A path under a
    code prefix (or a `Cargo.*` / `Dockerfile` file) is never documentation-only, whatever its
    extension. Anything else is not a doc path either: the hook denies only a CLEAR docs-only
    diff.
    """
    clean = path.strip()
    while clean.startswith("./"):
        clean = clean[2:]
    if not clean:
        return False
    if clean.startswith(CODE_PREFIXES):
        return False
    base = clean.rsplit("/", 1)[-1]
    if base.startswith("Cargo.") or base == "Dockerfile" or base.startswith("Dockerfile."):
        return False
    return (
        clean.startswith("docs/")
        or base.endswith(".md")
        or base.endswith(".txt")
        or base == "README"
        or base.startswith("README.")
    )


def is_batch_branch(ref: str | None) -> bool:
    """A batch or roll-up head branch: `batch` anywhere in the name, `project/`/`tranche/`, or `sync/<n>-main`."""
    if not ref:
        return False
    name = ref.strip()
    if name.startswith("refs/heads/"):
        name = name[len("refs/heads/") :]
    if ":" in name:  # `gh pr create --head owner:branch`
        name = name.split(":", 1)[1]
    if "/" in name and name.split("/", 1)[0] in ("origin", "upstream"):
        name = name.split("/", 1)[1]
    low = name.lower()
    return "batch" in low or low.startswith("project/") or low.startswith("tranche/") or re.fullmatch(r"sync/\d+-main", low) is not None


def _resolve_ref(ref: str, cwd: str) -> str | None:
    """Resolve a branch name to a commit sha with `git rev-parse`, or None when unresolvable."""
    candidates = [ref]
    if ":" in ref:  # `gh pr create --head owner:branch`
        candidates.append(ref.split(":", 1)[1])
    for name in candidates:
        if not name:
            continue
        for spec in (name, f"refs/heads/{name}", f"refs/remotes/origin/{name}"):
            lines = _git(["rev-parse", "--verify", "--quiet", f"{spec}^{{commit}}"], cwd)
            if lines and lines[0].strip():
                return lines[0].strip()
    return None


def _changed_paths(cwd: str, head: str | None = None) -> tuple[list[str] | None, str]:
    """Changed paths against `origin/main` for `head` (or HEAD), and why when unreadable.

    With an explicit `--head` branch the diff is taken against that branch (resolved with git
    rev-parse), never the cwd's checked-out HEAD. The merge-base form first
    (`origin/main...<head>`), then the two-tip form (`origin/main..<head>`). A repo without
    `origin/main` is unreadable and fails open (allow + record the reason); it is never narrowed
    to `HEAD~1..HEAD`, which judged only the last commit and could deny a docs-only tail of a
    code branch.
    """
    if head is not None:
        pathspec = _resolve_ref(head, cwd)
        if pathspec is None:
            return None, f"cannot resolve --head branch {head!r} to a commit"
        label = head
    else:
        pathspec = "HEAD"
        lines = _git(["rev-parse", "--verify", "--quiet", "HEAD^{commit}"], cwd)
        if not lines or not lines[0].strip():
            return None, "cannot resolve the worktree or HEAD"
        label = "HEAD"
    for args in (
        ["diff", "--name-only", f"origin/main...{pathspec}"],
        ["diff", "--name-only", f"origin/main..{pathspec}"],
    ):
        lines = _git(args, cwd)
        if lines is not None:
            return [line.strip() for line in lines if line.strip()], "diff against origin/main"
    return (
        None,
        f"cannot read the diff of {label!r} against origin/main "
        "(origin/main missing or unreadable; no HEAD~1..HEAD fallback)",
    )


def _current_branch(cwd: str) -> str | None:
    """The checked-out branch in this worktree, or None when detached/unreadable."""
    lines = _git(["rev-parse", "--abbrev-ref", "HEAD"], cwd)
    if not lines:
        return None
    name = lines[0].strip()
    return None if name == "HEAD" else name


def _batch_hint(cwd: str) -> str | None:
    """The most recent local branch whose name carries `batch`, when there is one."""
    lines = _git(
        ["for-each-ref", "--sort=-committerdate", "--format=%(refname:short)", "refs/heads"], cwd
    )
    if not lines:
        return None
    current = _git(["rev-parse", "--abbrev-ref", "HEAD"], cwd)
    current_name = current[0].strip() if current else ""
    for line in lines:
        name = line.strip()
        if name and name != current_name and "batch" in name.lower():
            return name
    return None


def _denial(paths: list[str], branch: str | None, hint: str | None) -> str:
    sample = ", ".join(paths[:5]) + (" ..." if len(paths) > 5 else "")
    where = f" (current batch branch: {hint})" if hint else ""
    return (
        "PR denied: docs-only PRs are refused.\n"
        f"  head branch: {branch or 'unknown'}\n"
        f"  every changed path against origin/main is documentation: {sample}\n"
        "Fold the docs into the PR of the project's code change, or into an open batch PR"
        f"{where}.\n"
        "The ci-manager will close docs-only PRs on sight.\n"
        "Full catalog: the `conveyor-refusals` skill."
    )


def _docs_only_verdict(cwd: str, tokens: list[str] | None) -> tuple[bool, str]:
    """(allow, reason) for the docs-only check at this worktree."""
    explicit_head = _flag(tokens or [], "--head", "-H")
    # A shell-dynamic head (`--head "$BRANCH"`, `--head "$(git branch --show-current)"`) is not a
    # branch name this hook can read: judge the cwd worktree, never fail open on it.
    if explicit_head is not None and ("$" in explicit_head or "`" in explicit_head):
        explicit_head = None
    paths, why = _changed_paths(cwd, explicit_head)
    if paths is None:
        return True, why
    if not paths:
        return True, "no changed paths against origin/main"
    if not all(is_docs_only_path(path) for path in paths):
        return True, "the diff touches a code path"
    branch = explicit_head if explicit_head is not None else _current_branch(cwd)
    if is_batch_branch(branch):
        return True, f"batch or roll-up branch {branch}"
    return False, _denial(paths, branch, _batch_hint(cwd))


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). Pure enough to test; no stdin, no process exit."""
    stripped = strip_heredocs(command)
    try:
        parts = split_simple(stripped)
    except ValueError:
        return True, "unparseable command"

    last_reason = "not a docs-only PR create, or no gh pr create found"
    for match in SUBST_GH_PR.finditer(stripped):
        # `$(gh pr create --help)` asks for the usage text, not for a PR.
        segment = stripped[match.start() : match.start() + 200]
        if "--help" in segment or re.search(r"\s-h\b", segment):
            continue
        # `url=$(gh pr create ...)`: the command word is inside a substitution the token scan
        # cannot see, so the diff is checked against the cwd's worktree directly.
        ok, reason = _docs_only_verdict(cwd, None)
        if not ok:
            return ok, reason
        last_reason = reason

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
        if not _pr_create(toks):
            continue
        if "--help" in toks or "-h" in toks:
            continue  # usage text, not a PR

        repo_arg = _flag(toks, "-R", "--repo")
        if repo_arg is not None and repo_arg.lower() != REPO:
            continue  # another repo: out of scope
        if repo_arg is None:
            if current is None:
                return True, "cwd cannot be resolved"
            common = _git(["rev-parse", "--git-common-dir"], current)
            if not common:
                continue  # not a repo we can resolve: fail open
            path = common[0].strip()
            if not os.path.isabs(path):
                path = os.path.join(current, path)
            if os.path.realpath(os.path.dirname(path)) != _repo_root() and not _remote_is_ours(
                current
            ):
                continue  # a different repository
        ok, reason = _docs_only_verdict(current or cwd, toks)
        if ok and reason == "cannot resolve the worktree or HEAD" and repo_arg is not None:
            # `cd /tmp && gh pr create -R nonagenticai/conveyor ...`: the explicit repo is ours,
            # so the diff is read from this repository rather than skipped.
            fallback = _repo_root()
            if fallback:
                ok, reason = _docs_only_verdict(fallback, toks)
        if not ok:
            return ok, reason
        last_reason = reason
    return True, last_reason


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
