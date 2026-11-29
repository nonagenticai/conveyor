#!/usr/bin/env python3
"""PreToolUse hook: deny creating a fifth active delivery lane for conveyor.

The delivery contract (docs/plans/03-DELIVERY.md § CI budget) allows exactly four active lanes.
An active lane is an open PR whose head is `issue/<n>-*`, OR a live branch of one that has work
since it last stopped. **A handed-off or blocked lane is released**: the contract refuses the
fifth claim only "until a lane merges, closes or is handed off". A lane is released when its issue
carries `status:blocked`/`status:ready`, when its latest `<!-- handoff -->` comment names a
non-empty `**Blocked:**` line, or when that handoff is at or after the branch head (no work since
the stop). A claimed issue with no branch and no PR is a reservation and does not count.

Measured 2026-11-29: 18 live branches, but 10 were handed off or parked (six tranche lanes waiting
on #755); the branch-only count froze every new claim. The release restores the true active set.
This guard still refuses the fifth lane at creation instead of letting the queue discover it.

INTERCEPTED (only when the new branch matches `issue/<n>-<slug>`):
  * `git worktree add -b <branch> …`
  * `git checkout -b <branch> …`
  * `git switch -c <branch> …`

ALLOWED:
  * fewer than four OTHER active lanes (the new branch is the fourth at most),
  * a branch whose issue number equals the current branch's (`issue/950-a` -> `issue/950-b` is a
    second worktree for the same lane),
  * `CONVEYOR_LANE_CAP_OVERRIDE` with a reason of at least 20 characters **that names this issue
    as `#<n>`** — allowed and appended to `~/.claude/logs/lane-cap-overrides.log` with the
    timestamp, branch and reason; a reason for another issue is not an authorization,
  * every command that does not create a unit branch, and every other repository.

FAILS OPEN, visibly ("NOT CHECKED"), when `gh` or `git ls-remote` errors or times out: a wrong
deny blocks every claim in this repo, which is far worse than a missed cap; the contract text
remains authoritative. A failed issue/handoff read is the same fail-open: an incomplete lane set
is never counted as a denial.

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
import time
from typing import NoReturn

CAP = 4
MIN_OVERRIDE = 20
OVERRIDE_ENV = "CONVEYOR_LANE_CAP_OVERRIDE"
OVERRIDE_LOG = os.path.expanduser("~/.claude/logs/lane-cap-overrides.log")
GIT_TIMEOUT = 10
GH_TIMEOUT = 10

LANE_RE = re.compile(r"^issue/([0-9]+)-.+")
REF_LANE_RE = re.compile(r"^refs/heads/issue/([0-9]+)-.+")
NOT_CHECKED = "Lane cap NOT CHECKED"

# A lane is RELEASED (not counted) when the contract's own stop conditions hold: the issue is
# blocked/ready, or its latest handoff says what blocks it, or the handoff is at/after the branch
# head (no work since the stop). `03-DELIVERY.md` § CI budget: the fifth claim is refused until a
# lane "merges, closes or is handed off"; this is the handoff half.
HANDOFF_MARKER = "<!-- handoff -->"
RELEASE_LABELS = frozenset({"status:blocked", "status:ready"})
BLOCKED_LINE = re.compile(r"^\s*\*\*Blocked:\*\*\s*(.*?)\s*$", re.I | re.M)
NOT_BLOCKED = frozenset({"", "-", "—", "none", "nothing", "no", "n/a"})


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


def allow_visible(reason: str) -> NoReturn:
    """Allow, but put the reason in front of the user: a silent fail-open is not visible."""
    print(
        json.dumps(
            {
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "allow",
                    "permissionDecisionReason": reason,
                },
                "systemMessage": reason,
            }
        )
    )
    sys.exit(0)


WRAPPERS = {"env", "command", "exec", "nohup", "time", "nice", "sudo", "caffeinate"}

# A heredoc BODY is data. `cat > doc.md <<'EOF' … git switch -c … EOF` writes a document; it does
# not create a branch. Without this the lexer reads the body lines as commands.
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
    """Split on && || ; | and newlines outside quotes. ValueError on an unbalanced quote."""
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


def _git(args: list[str], cwd: str, timeout: float = 3) -> list[str] | None:
    try:
        out = subprocess.run(
            ["git", "-C", cwd, *args],
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode != 0:
        return None
    return out.stdout.splitlines()


def _repo_common_root(here: str) -> str | None:
    """The shared root of the repo this hook belongs to, resolved even from a worktree."""
    lines = _git(["rev-parse", "--git-common-dir"], here)
    if not lines:
        return None
    common = lines[0].strip()
    if not os.path.isabs(common):
        common = os.path.join(here, common)
    return os.path.dirname(os.path.realpath(common))


def _run(args: list[str], cwd: str, timeout: float, label: str) -> tuple[str | None, str | None]:
    """(stdout, problem). A problem is the visible fail-open reason."""
    try:
        out = subprocess.run(
            args, cwd=cwd, capture_output=True, text=True, timeout=timeout, check=False
        )
    except subprocess.TimeoutExpired:
        return None, f"`{label}` timed out after {timeout:g}s"
    except (OSError, subprocess.SubprocessError) as exc:
        return None, f"`{label}` could not run ({exc.__class__.__name__})"
    if out.returncode != 0:
        detail = (out.stderr or "").strip().splitlines()
        tail = f": {detail[-1]}" if detail else ""
        return None, f"`{label}` exited {out.returncode}{tail}"
    return out.stdout, None


def remote_issue_numbers(cwd: str) -> tuple[set[int] | None, str | None]:
    """Issue numbers with a live remote branch. None + problem = the lookup failed."""
    out, problem = _run(
        ["git", "-C", cwd, "ls-remote", "--heads", "origin", "refs/heads/issue/*"],
        cwd,
        GIT_TIMEOUT,
        "git ls-remote",
    )
    if problem:
        return None, problem
    issues: set[int] = set()
    for line in (out or "").splitlines():
        fields = line.split()
        if len(fields) < 2:
            continue
        match = REF_LANE_RE.match(fields[1])
        if match:
            issues.add(int(match.group(1)))
    return issues, None


def open_pr_issue_numbers(cwd: str) -> tuple[set[int] | None, str | None]:
    """Issue numbers with an open PR from an `issue/<n>-*` head. None + problem = failed."""
    out, problem = _run(
        ["gh", "pr", "list", "--state", "open", "--limit", "1000", "--json", "headRefName"],
        cwd,
        GH_TIMEOUT,
        "gh pr list",
    )
    if problem:
        return None, problem
    try:
        rows = json.loads(out or "")
    except json.JSONDecodeError:
        return None, "`gh pr list` returned unreadable JSON"
    if not isinstance(rows, list):
        return None, "`gh pr list` returned an unexpected shape"
    issues: set[int] = set()
    for row in rows:
        head = row.get("headRefName") if isinstance(row, dict) else None
        match = LANE_RE.match(head or "")
        if match:
            issues.add(int(match.group(1)))
    return issues, None


def _parse_time(value: object) -> dt.datetime | None:
    """An ISO-8601 timestamp from GitHub, or None when it is absent/unreadable."""
    if not isinstance(value, str) or not value:
        return None
    try:
        return dt.datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError:
        return None


def lane_is_released(labels: list[str], comments: list[dict], head: dt.datetime | None) -> bool:
    """The contract's handoff release, as a pure predicate.

    Pure so the cases can be tested without a network or a clock: the caller supplies the issue's
    labels, its comments (oldest first) and the newest head time of its `issue/<n>-*` branches.
    """
    if any(label in RELEASE_LABELS for label in labels):
        return True
    handoff = next(
        (
            comment
            for comment in reversed(comments)
            if HANDOFF_MARKER in (comment.get("body") or "")
        ),
        None,
    )
    if handoff is None:
        return False
    body = handoff.get("body") or ""
    blocked = BLOCKED_LINE.search(body)
    if blocked:
        # The value is prose: `none — #938 is ready` is not a blocker, `the tranche chain — …`
        # is one. Judge the first token, not the whole sentence.
        first = blocked.group(1).strip().split(maxsplit=1)[0] if blocked.group(1).strip() else ""
        if first.strip(".,;:").lower() not in NOT_BLOCKED:
            return True
    when = _parse_time(handoff.get("createdAt"))
    return bool(when and head and when >= head)


def repo_slug(cwd: str) -> tuple[str, str] | None:
    """(owner, name) from the origin remote; None when it is not a github.com URL."""
    lines = _git(["remote", "get-url", "origin"], cwd)
    url = (lines[0].strip() if lines else "")
    for prefix in (
        "https://github.com/",
        "http://github.com/",
        "git@github.com:",
        "ssh://git@github.com/",
    ):
        if url.startswith(prefix):
            path = url[len(prefix):].removesuffix(".git")
            owner, _, name = path.partition("/")
            return (owner, name) if owner and name and "/" not in name else None
    return None


def branch_head_times(cwd: str) -> tuple[dict[int, dt.datetime] | None, str | None]:
    """issue number -> the newest `origin/issue/<n>-*` head commit time. One GraphQL read.

    The REST branch-list endpoint carries only `commit.sha`, so the dates need GraphQL. `refs`
    filters by the `issue/` prefix and the repository has far fewer than the 100 returned.
    """
    slug = repo_slug(cwd)
    if slug is None:
        return None, "the origin remote is not a github.com URL"
    owner, name = slug
    query = (
        "query($owner:String!,$name:String!){repository(owner:$owner,name:$name){"
        'refs(refPrefix:"refs/heads/", first:100, query:"issue/"){'
        "nodes{name target{... on Commit{committedDate}}}}}}"
    )
    out, problem = _run(
        [
            "gh",
            "api",
            "graphql",
            "-f",
            f"query={query}",
            "-f",
            f"owner={owner}",
            "-f",
            f"name={name}",
            "--jq",
            '.data.repository.refs.nodes[] | [.name, .target.committedDate] | @tsv',
        ],
        cwd,
        GH_TIMEOUT,
        "gh api graphql refs",
    )
    if problem:
        return None, problem
    times: dict[int, dt.datetime] = {}
    for line in (out or "").splitlines():
        name, _, stamp = line.partition("\t")
        match = LANE_RE.match(name.strip())
        when = _parse_time(stamp.strip())
        if not match or when is None:
            continue
        number = int(match.group(1))
        if number not in times or when > times[number]:
            times[number] = when
    return times, None


def released_issue_numbers(
    cwd: str, remote: set[int], prs: set[int]
) -> tuple[set[int] | None, str | None]:
    """Issues whose live branch is handed off or blocked, so it costs no lane. None = cannot read."""
    candidates = sorted(set(remote) - set(prs))
    if not candidates:
        return set(), None
    heads, problem = branch_head_times(cwd)
    if problem:
        return None, problem
    released: set[int] = set()
    for number in candidates:
        out, problem = _run(
            ["gh", "issue", "view", str(number), "--json", "labels,comments"],
            cwd,
            GH_TIMEOUT,
            f"gh issue view {number}",
        )
        if problem:
            return None, problem
        try:
            row = json.loads(out or "")
        except json.JSONDecodeError:
            return None, f"`gh issue view {number}` returned unreadable JSON"
        if not isinstance(row, dict):
            return None, f"`gh issue view {number}` returned an unexpected shape"
        labels = [
            label.get("name")
            for label in row.get("labels") or []
            if isinstance(label, dict) and isinstance(label.get("name"), str)
        ]
        comments = [
            comment for comment in row.get("comments") or [] if isinstance(comment, dict)
        ]
        if lane_is_released(labels, comments, heads.get(number)):
            released.add(number)
    return released, None


def _current_issue(cwd: str) -> int | None:
    lines = _git(["rev-parse", "--abbrev-ref", "HEAD"], cwd)
    if not lines:
        return None
    match = LANE_RE.match(lines[0].strip())
    return int(match.group(1)) if match else None


def _audit_override(branch: str, reason: str) -> None:
    stamp = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    one_line = " ".join(reason.split())
    try:
        directory = os.path.dirname(OVERRIDE_LOG)
        if directory:
            os.makedirs(directory, exist_ok=True)
        with open(OVERRIDE_LOG, "a", encoding="utf-8") as fh:
            fh.write(f"{stamp}\tbranch={branch}\treason={one_line}\n")
    except OSError:
        pass  # an unwritable audit trail must not veto the override the operator wrote


def _override_reason(issue: int) -> str | None:
    """The audited override, only when it names THIS issue as `#<n>`.

    A reason is prose a session writes; an inherited or copied reason for another issue is not
    an authorization for this one. Measured 2026-11-29: the `#996` reason created
    `issue/992-completed-not-closed`. `#950` must not admit `#951` or `#9500`.
    """
    reason = (os.environ.get(OVERRIDE_ENV) or "").strip()
    if len(reason) < MIN_OVERRIDE:
        return None
    if not re.search(rf"(?:^|[^0-9])#{issue}(?![0-9])", reason):
        return None
    return reason


def _git_invocation(tokens: list[str]) -> tuple[str | None, list[str]] | None:
    """(dir from -C, tokens after the git flags). None = not a git invocation this hook models.

    `git` must be the COMMAND WORD (or an absolute path ending in /git): searching the whole token
    list would read `echo git switch -c …` as a branch creation.
    """
    if not tokens or not (tokens[0] == "git" or tokens[0].endswith("/git")):
        return None
    rest = tokens[1:]
    target = None
    i = 0
    while i < len(rest):
        tok = rest[i]
        if tok == "-C":
            if i + 1 >= len(rest):
                return None
            target = rest[i + 1]
            i += 2
            continue
        if tok.startswith("--git-dir") or tok.startswith("--work-tree") or tok.startswith(
            "--namespace"
        ):
            return None  # an explicit layout is outside this hook's model
        if tok == "-c":
            i += 2
            continue
        if tok.startswith("-"):
            i += 1
            continue
        return target, rest[i:]
    return target, []


def _flag_value(tokens: list[str], *names: str) -> str | None:
    for i, tok in enumerate(tokens):
        for name in names:
            if tok == name:
                return tokens[i + 1] if i + 1 < len(tokens) else None
            if name.startswith("--"):
                if tok.startswith(name + "="):
                    return tok.split("=", 1)[1]
            elif tok.startswith(name) and not tok.startswith("--") and len(tok) > len(name):
                return tok[len(name):]
    return None


def _shell_command_flag(tokens: list[str]) -> int | None:
    """The index of `-c` even when clustered (`-lc`, `-ec`); None when the shell has no -c."""
    for i, tok in enumerate(tokens[1:], start=1):
        if tok.startswith("--"):
            continue
        if tok.startswith("-") and "c" in tok[1:]:
            return i
    return None


def _unit_branch(rest: list[str]) -> tuple[str, int] | None:
    """(branch, issue number) when this git subcommand creates a unit branch, else None."""
    if not rest:
        return None
    if rest[:2] == ["worktree", "add"]:
        branch = _flag_value(rest[2:], "-b", "-B")
    elif rest[0] == "checkout":
        branch = _flag_value(rest[1:], "-b", "-B")
    elif rest[0] == "switch":
        branch = _flag_value(rest[1:], "-c", "-C", "--create", "--force-create")
    else:
        return None
    if not branch:
        return None
    match = LANE_RE.match(branch)
    return (branch, int(match.group(1))) if match else None


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). Pure enough to test; no stdin, no process exit.

    A reason starting with NOT_CHECKED is a fail-open the caller must surface: it is not a verdict.
    """
    here = os.path.dirname(os.path.abspath(__file__))
    repo_root = _repo_common_root(here)
    if not repo_root:
        return True, "cannot resolve this hook's repo"

    try:
        parts = split_simple(strip_heredocs(command))
    except ValueError:
        return True, "unparseable command"

    current = cwd
    lane_cache: dict[str, tuple[set[int] | None, str | None]] = {}

    def all_lanes(target: str) -> tuple[set[int] | None, str | None]:
        if target not in lane_cache:
            remote, problem = remote_issue_numbers(target)
            if problem:
                lane_cache[target] = (None, problem)
            else:
                prs, problem = open_pr_issue_numbers(target)
                if problem:
                    lane_cache[target] = (None, problem)
                else:
                    released, problem = released_issue_numbers(target, remote, prs)
                    lane_cache[target] = (
                        (None, problem) if problem else ((remote | prs) - released, None)
                    )
        return lane_cache[target]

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

        # `bash -c '<script>'` / `eval <script>` run the inner command; stopping at the wrapper
        # would be a bypass, so the inner script is decided with the same cwd (two levels max).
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

        invocation = _git_invocation(toks)
        if invocation is None:
            continue
        git_dir, rest = invocation
        found = _unit_branch(rest)
        if found is None:
            continue
        branch, own = found
        if current is None:
            return True, "target directory cannot be resolved"

        target = current
        if git_dir is not None:
            target = git_dir if os.path.isabs(git_dir) else os.path.join(current, git_dir)
        target = os.path.abspath(os.path.expanduser(target))

        lines = _git(["rev-parse", "--show-toplevel", "--git-common-dir"], target)
        if not lines or len(lines) < 2:
            continue  # not a resolvable repository: fail open, another repo is out of scope
        common = lines[1].strip()
        if not os.path.isabs(common):
            common = os.path.join(target, common)
        if os.path.realpath(os.path.dirname(common)) != os.path.realpath(repo_root):
            continue  # a different repository

        if _current_issue(target) == own:
            continue  # a second worktree for the lane already checked out

        override = _override_reason(own)
        if override is not None:
            _audit_override(branch, override)
            continue

        try:
            active, problem = all_lanes(target)
        except Exception as exc:  # a crash is "cannot read", and it must still be visible
            active, problem = None, f"lane lookup crashed ({exc.__class__.__name__})"
        if problem or active is None:
            return True, (
                f"{NOT_CHECKED}: {problem}. This branch creation was allowed; count the active "
                "lanes manually before relying on the cap."
            )

        others = sorted(active - {own})
        if len(others) >= CAP:
            listed = ", ".join(f"#{n}" for n in others)
            return False, (
                f"Lane cap denied: creating `{branch}` would make {len(others) + 1} active "
                f"lanes; the cap is {CAP}.\n\n"
                f"Active lanes: {listed}\n\n"
                "A lane is an open PR from `issue/<n>-*`, or a live branch with work since its "
                "last handoff. A handed-off or blocked lane is released and is not listed. "
                "Drain before add: finish, merge or hand off a lane above, then create the "
                f"branch. When a fifth lane is genuinely required, set `{OVERRIDE_ENV}` to a "
                f"written reason of at least {MIN_OVERRIDE} characters that names this issue "
                f"(`#<n>`); the override is audited and a reason for another issue is refused.\n\n"
                "Protocol: docs/plans/03-DELIVERY.md § CI budget."
            )
    return True, "no fifth-lane branch creation found"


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
    except Exception:  # a crash is "cannot read", never a verdict
        allow()
    if ok:
        if reason.startswith(NOT_CHECKED):
            allow_visible(reason)
        allow()
    deny(reason)


if __name__ == "__main__":
    main()
