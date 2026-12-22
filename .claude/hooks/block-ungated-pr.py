#!/usr/bin/env python3
"""PreToolUse hook: deny `gh pr create` in conveyor unless the local gate passed this HEAD.

The protocol (docs/plans/03-DELIVERY.md § The PR — exactly one) says the diff-scoped gate runs
before the PR opens. Measured over 72 conveyor transcripts (2026-12-10): 21 sessions opened work
with no `gate-affected.sh` run, so the PR's first CI run was the first lint.

The control is a stamp, not a guess: `gate-affected.sh` writes `<full HEAD sha> <epoch>` to
`conveyor-gate-ok` in the worktree's git directory when it exits 0. This hook denies a
`gh pr create` when the stamp is missing, names a different commit, or is older than the TTL.

DENIED in this repo (default repo, or `-R/--repo nonagenticai/conveyor`):
  * no stamp: the gate was never run in this worktree;
  * stamp sha != HEAD: a commit was pushed after the gate;
  * stamp older than 30 minutes: evidence must describe the head you are about to open.

ALLOWED: another repository's `-R`, a command that is not `gh pr create`, and any command
carrying `GATE_OVERRIDE="reason"` — the reason is appended to `~/.claude/gate-override-audit.log`
for a human to read. ALLOWED also on anything unresolvable (unparseable command, detached HEAD,
unreadable stamp): a wrong deny blocks PR creation for every session in this repo.

The parser is deliberately the same shape as `block-unissued-pr.py` (WRAPPERS, heredoc stripping,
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
import time
from typing import NoReturn

REPO = "nonagenticai/conveyor"
STAMP_NAME = "conveyor-gate-ok"
TTL_SECONDS = 1800
AUDIT_LOG = os.path.expanduser(
    os.environ.get("GATE_OVERRIDE_AUDIT_LOG", "~/.claude/gate-override-audit.log")
)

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
# measured bypasses of the first version; the regex covers the substitution form.
SUBST_GH_PR = re.compile(r"(?:\$\(\s*|`\s*)gh\b[^)`\n]*\bpr\s+create\b")
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")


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
    """A separate clone of this repository is governed too (#2162's validator found the hole).

    The common git dir only identifies a linked worktree; a fresh `git clone` of conveyor has a
    different one and would have failed open. The remote names the repository, so it decides.
    A fork whose origin is not this slug stays out of scope.
    """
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


def _pr_create_rest(tokens: list[str]) -> bool:
    """Whether this simple command creates a pull request through the REST API.

    `gh api -X POST repos/OWNER/REPO/pulls …` and its `curl` equivalent create a pull request
    without the `gh pr create` shape the token scan recognises, so they used to sail through
    every PR-creation guard (conveyor#3256).

    The scope stops at that shape and at this repository: a read, a POST to any other endpoint,
    or another repository's `pulls` collection is not this guard's subject. An explicit POST
    method is required — `curl -d …` without `-X POST` is not recognised. Building a general
    command interpreter is a different unit.
    """
    if not tokens:
        return False
    word = tokens[0]
    if word not in ("gh", "curl") and not (word.endswith("/gh") or word.endswith("/curl")):
        return False
    rest = tokens[1:]
    posted = False
    prev = None
    for tok in rest:
        if prev in ("-X", "--request") and tok.upper() == "POST":
            posted = True
        elif tok in ("-XPOST", "--request=POST"):
            posted = True
        prev = tok
    if not posted:
        return False
    for tok in rest:
        match = re.search(r"repos/([^/\s]+)/([^/\s]+)/pulls/?$", tok.rstrip("/"))
        if match and f"{match.group(1)}/{match.group(2)}".lower() == REPO.lower():
            return True
    return False


def _shell_command_flag(tokens: list[str]) -> int | None:
    for i, tok in enumerate(tokens[1:], start=1):
        if tok.startswith("--"):
            continue
        if tok.startswith("-") and "c" in tok[1:]:
            return i
    return None


def _audit(reason: str, command: str) -> None:
    try:
        os.makedirs(os.path.dirname(AUDIT_LOG), exist_ok=True)
        with open(AUDIT_LOG, "a", encoding="utf-8") as handle:
            handle.write(
                json.dumps(
                    {
                        "time": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                        "reason": reason[:200],
                        "command": command.replace("\n", " ")[:200],
                    }
                )
                + "\n"
            )
    except OSError:
        pass


def _stamp_verdict(cwd: str) -> tuple[bool, str]:
    """(allow, reason) for the gate stamp at this worktree's HEAD."""
    git_dir_lines = _git(["rev-parse", "--absolute-git-dir"], cwd)
    head_lines = _git(["rev-parse", "HEAD"], cwd)
    if not git_dir_lines or not head_lines:
        return True, "cannot resolve the worktree or HEAD"
    git_dir = git_dir_lines[0].strip()
    head = head_lines[0].strip()
    stamp_path = os.path.join(git_dir, STAMP_NAME)
    try:
        with open(stamp_path, encoding="utf-8") as handle:
            fields = handle.read().split()
    except OSError:
        return False, (
            "PR denied: no local gate stamp in this worktree.\n"
            f"Run `bash scripts/ci/gate-affected.sh` at {head[:12]} — a pass writes the stamp "
            "this guard reads.\n"
            'A deliberate override states GATE_OVERRIDE="why, in a sentence" in the same '
            "command; it is audited.\n"
            "Full catalog: the `conveyor-refusals` skill."
        )
    if len(fields) < 2:
        return True, "an unreadable stamp fails open"
    stamp_sha, epoch_text = fields[0], fields[1]
    try:
        epoch = int(epoch_text)
    except ValueError:
        return True, "an unreadable stamp epoch fails open"
    same = stamp_sha == head or (
        len(stamp_sha) >= 7 and (head.startswith(stamp_sha) or stamp_sha.startswith(head))
    )
    if not same:
        return False, (
            "PR denied: the gate passed a different commit.\n"
            f"  stamped: {stamp_sha[:12]}\n  HEAD:    {head[:12]}\n"
            "Run `bash scripts/ci/gate-affected.sh` at this HEAD; a pass rewrites the stamp.\n"
            'A deliberate override states GATE_OVERRIDE="why, in a sentence" in the same '
            "command; it is audited.\n"
            "Full catalog: the `conveyor-refusals` skill."
        )
    age = int(time.time() - epoch)
    if age > TTL_SECONDS:
        return False, (
            "PR denied: the gate stamp is stale.\n"
            f"  passed {age // 60} minutes ago (the bound is {TTL_SECONDS // 60} minutes)\n"
            "Run `bash scripts/ci/gate-affected.sh` at this HEAD before opening the PR.\n"
            'A deliberate override states GATE_OVERRIDE="why, in a sentence" in the same '
            "command; it is audited.\n"
            "Full catalog: the `conveyor-refusals` skill."
        )
    return True, "a fresh gate stamp names this HEAD"


def _override_reason(tokens: list[str]) -> str | None:
    """The non-blank `GATE_OVERRIDE="<reason>"` prefix on this simple command, or None.

    The scoping is `block-over-cap-lane._override_reason` and
    `block-unready-claim.override_reason`: only a leading assignment — optionally behind a
    wrapper such as `env` — counts, so a mention inside a document or an echo is not an
    audit record. The value rule is this guard's own and is unchanged from the pattern it
    replaces: a reason of at least ten characters (conveyor#3258, #3318).
    """
    for tok in tokens:
        name, sep, value = tok.partition("=")
        if sep and name.isidentifier():
            if name == "GATE_OVERRIDE" and len(value.strip()) >= 10:
                return value.strip()
            continue
        if tok in WRAPPERS:
            continue
        break
    return None


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). Pure enough to test; no stdin, no process exit."""
    stripped = strip_heredocs(command)
    try:
        parts = split_simple(stripped)
    except ValueError:
        return True, "unparseable command"

    # Read after the heredoc bodies are stripped and scoped to each simple command's own
    # leading assignments: a `GATE_OVERRIDE="…"` that only appears inside a document is not
    # an audit record (conveyor#3258).
    for part in parts:
        toks = tokens_of(part)
        if toks is None:
            continue
        reason = _override_reason(toks)
        if reason:
            _audit(reason, command)
            return True, "audited GATE_OVERRIDE"

    for match in SUBST_GH_PR.finditer(stripped):
        # `$(gh pr create --help)` asks for the usage text, not for a PR.
        segment = stripped[match.start() : match.start() + 200]
        if "--help" in segment or re.search(r"\s-h\b", segment):
            continue
        # `url=$(gh pr create ...)`: the command word is inside a substitution the token scan
        # cannot see, so the stamp is checked against the cwd's worktree directly.
        ok, reason = _stamp_verdict(cwd)
        if not ok:
            return ok, reason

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
        if not (_pr_create(toks) or _pr_create_rest(toks)):
            continue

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
        ok, reason = _stamp_verdict(current or cwd)
        if ok and reason == "cannot resolve the worktree or HEAD" and repo_arg is not None:
            # `cd /tmp && gh pr create -R nonagenticai/conveyor ...`: the explicit repo is ours,
            # so the stamp is read from this repository rather than skipped.
            fallback = _repo_root()
            if fallback:
                ok, reason = _stamp_verdict(fallback)
        if not ok:
            return ok, reason
    return True, "a gated PR create, or no gh pr create found"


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
