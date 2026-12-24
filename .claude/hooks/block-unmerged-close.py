#!/usr/bin/env python3
"""PreToolUse hook: refuse closing a conveyor `unit` issue without a MERGED delivering PR (#3548).

WHY. Measured 2026-12-23/24: #3458, #3106 and #3122 were closed in GitHub while their commits
sat unmerged in the long-lived worktree; PR #3542 later carried their work under `Lands #3458,
#3106, #3122`. `board.py --governance` reports the gap after the fact (G3) but no gate refused
the close. A `unit` issue closes through a PR that carries `Closes #<N>` and merges.

DENIED in this repo (cwd inside the repository, or `-R/--repo nonagenticai/conveyor`):
  * `gh issue close <n>` on a `unit` issue whose linked closing PRs contain no MERGED PR;
  * `gh issue edit <n> --state closed` (or `-s closed`) on the same.

ALLOWED: a non-`unit` issue; a `unit` whose linked closing PR is MERGED; another repository;
any command that is not a close; and any unreadable input (unparseable command, unresolved
repository, `gh` failure) — fail open with a visible reason, because a wrong deny blocks the
close path for every session in this repo. A reasoned exception is the documented prefix
`CLOSE_OVERRIDE="<reason>"` — logged to `~/.claude/close-overrides.log` (or
`CLOSE_OVERRIDE_LOG`) as one JSON line per admitted bypass.

The lexer and wrapper handling are `block-over-cap-lane.py`'s, imported rather than copied, so a
wrapper (`env`, `bash -c`, `cd`) cannot hide a close from this guard and the previous one.

Tested by `.claude/hooks/tests/test-guards.py` (offline, lookup injected) and
`scripts/ci/tests/unmerged_close_guard.sh` (CLOSE.1–CLOSE.4).
"""

from __future__ import annotations

import importlib.util
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import NoReturn

HOOK_DIR = Path(__file__).resolve().parent
REPO_ROOT = HOOK_DIR.parents[1]
REPO = "nonagenticai/conveyor"
OVERRIDE_ENV = "CLOSE_OVERRIDE"
AUDIT_ENV = "CLOSE_OVERRIDE_LOG"

VALUE_FLAGS = {
    "--comment", "-c", "--reason", "-r", "--state", "-s", "--title", "-t",
    "--body", "-b", "--body-file", "-F", "--add-label", "--remove-label",
    "--add-assignee", "--remove-assignee", "--milestone", "-m",
    "-R", "--repo", "--hostname",
}
ISSUE_URL_RE = re.compile(r"/issues/(\d+)(?:$|[/?#])")
DIGITS_RE = re.compile(r"^#?(\d+)$")


def _load_cap_parser():
    """The cap hook's lexer and repo helpers, imported as a module (one parser, not two)."""
    spec = importlib.util.spec_from_file_location(
        "conveyor_cap_lane_close", HOOK_DIR / "block-over-cap-lane.py"
    )
    if spec is None or spec.loader is None:  # pragma: no cover — a broken install
        raise ImportError("block-over-cap-lane.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


cap = _load_cap_parser()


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


def override_reason(tokens: list[str]) -> str | None:
    """The non-blank `CLOSE_OVERRIDE="<reason>"` prefix on this simple command, or None."""
    for tok in tokens:
        name, sep, value = tok.partition("=")
        if sep and name.isidentifier():
            if name == OVERRIDE_ENV:
                return value.strip() or None
            continue
        if tok in cap.WRAPPERS:
            continue
        break
    return None


def log_override(number: int, reason: str) -> None:
    """One JSON line per admitted bypass; never able to fail the command."""
    path = os.environ.get(AUDIT_ENV) or os.path.expanduser("~/.claude/close-overrides.log")
    try:
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(
                json.dumps(
                    {
                        "at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                        "issue": number,
                        "source": "CLOSE_OVERRIDE",
                        "reason": reason,
                    }
                )
                + "\n"
            )
    except Exception:  # the audit line must never decide the command's outcome
        pass


def _gh(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["gh", *args], capture_output=True, text=True, timeout=20, check=False
    )


def lookup_issue(number: int, repo: str = REPO) -> dict | None:
    """`{is_unit, merged_prs}` for issue `number`, or None when unreadable.

    `closedByPullRequestsReferences` includes OPEN PRs that carry `Closes #N`, so every linked
    PR's state is read and only MERGED ones count.
    """
    try:
        out = _gh(
            "issue", "view", str(number), "--repo", repo,
            "--json", "number,labels,closedByPullRequestsReferences",
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode != 0:
        return None
    try:
        raw = json.loads(out.stdout)
    except json.JSONDecodeError:
        return None
    if not isinstance(raw, dict):
        return None
    labels = {
        item.get("name") if isinstance(item, dict) else str(item)
        for item in (raw.get("labels") or [])
    }
    if "unit" not in labels:
        return {"is_unit": False, "merged_prs": []}
    merged: list[int] = []
    refs = raw.get("closedByPullRequestsReferences")
    if not isinstance(refs, list):
        refs = []
    for ref in refs:
        candidate = ref.get("number") if isinstance(ref, dict) else ref
        try:
            pr_number = int(candidate)
        except (TypeError, ValueError):
            continue
        try:
            pr = _gh(
                "pr", "view", str(pr_number), "--repo", repo, "--json", "state,mergedAt"
            )
        except (OSError, subprocess.SubprocessError):
            return None
        if pr.returncode != 0:
            return None
        try:
            pr_raw = json.loads(pr.stdout)
        except json.JSONDecodeError:
            return None
        if not isinstance(pr_raw, dict):
            return None
        if str(pr_raw.get("state", "")).upper() == "MERGED" or pr_raw.get("mergedAt"):
            merged.append(pr_number)
    return {"is_unit": True, "merged_prs": merged}


def _repo_matches(repo_flag: str | None, current: str | None) -> bool | None:
    """True for this repo, False for another, None when it cannot be resolved (fail open)."""
    if repo_flag is not None:
        norm = repo_flag.rstrip("/").lower()
        return norm == REPO or norm.endswith("/" + REPO)
    resolved = cap._resolve_repo(current)
    if resolved is None:
        return None
    here = cap._repo_common_root(str(HOOK_DIR))
    if here is None:
        return None
    return os.path.realpath(resolved) == os.path.realpath(here)


def parse_gh_close(tokens: list[str]) -> tuple[int, str | None] | None:
    """(issue number, -R/--repo value) for `gh issue close` / `gh issue edit --state closed`."""
    if not tokens or tokens[0] != "gh":
        return None
    index = 1
    repo_flag: str | None = None
    while index < len(tokens):
        token = tokens[index]
        if token in ("-R", "--repo"):
            if index + 1 >= len(tokens):
                return None
            repo_flag = tokens[index + 1]
            index += 2
            continue
        if token.startswith("--repo="):
            repo_flag = token.split("=", 1)[1]
            index += 1
            continue
        if token in ("--hostname",):
            index += 2
            continue
        if token.startswith("-"):
            index += 1
            continue
        break
    rest = tokens[index:]
    if len(rest) < 2 or rest[0] != "issue" or rest[1] not in ("close", "edit"):
        return None
    action = rest[1]
    args = rest[2:]
    for pos, token in enumerate(args):
        if token in ("-R", "--repo") and pos + 1 < len(args):
            repo_flag = args[pos + 1]
        elif token.startswith("--repo="):
            repo_flag = token.split("=", 1)[1]
    if action == "edit":
        closed = False
        for pos, token in enumerate(args):
            if token == "--state" and pos + 1 < len(args) and args[pos + 1].lower() == "closed":
                closed = True
            elif token.startswith("--state=") and token.split("=", 1)[1].lower() == "closed":
                closed = True
            elif (
                token == "-s"
                and pos + 1 < len(args)
                and args[pos + 1].lower() == "closed"
            ):
                closed = True
        if not closed:
            return None
    number = None
    skip_next = False
    for token in args:
        if skip_next:
            skip_next = False
            continue
        if token in VALUE_FLAGS:
            skip_next = True
            continue
        url = ISSUE_URL_RE.search(token)
        if url:
            number = int(url.group(1))
            break
        digits = DIGITS_RE.match(token)
        if digits:
            number = int(digits.group(1))
            break
    if number is None:
        return None
    return number, repo_flag


def deny_reason(number: int) -> str:
    return "\n".join(
        [
            f"REFUSED: `gh issue close #{number}` / `gh issue edit {number} --state closed` on "
            "conveyor#" + str(number) + ": a `unit` issue closes only with a MERGED linked PR.",
            "",
            "No linked closing PR is MERGED, so the close would record work that is not on main "
            "(measured 2026-12-24: #3458/#3106/#3122 were closed before PR #3542 merged).",
            "",
            "Sanctioned routes:",
            "  1. open/merge the PR carrying `Closes #" + str(number) + "` (the normal path);",
            "  2. close on recorded evidence with an audited exception:",
            f'     CLOSE_OVERRIDE="why the unit is closed: <cmd> exit 0 at main@<sha>" '
            f"gh issue close {number}",
            "",
            "Every refusal and its sanctioned route: skill `conveyor-refusals`.",
        ]
    )


def decide(command: str, cwd: str, lookup=None, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). An empty reason means no close was seen (silent)."""
    try:
        parts = cap.split_simple(cap.strip_heredocs(command))
    except ValueError:
        return True, "unparseable command — allowed (fail open)"
    lookup = lookup or lookup_issue
    current = cwd
    for part in parts:
        tokens = cap.tokens_of(part)
        if tokens is None:
            return True, "unparseable simple command — allowed (fail open)"
        reason = override_reason(tokens)
        tokens = cap.strip_wrappers(tokens)
        if not tokens:
            continue
        if tokens[0] in ("cd", "pushd"):
            if len(tokens) < 2 or tokens[1] == "-" or "$" in tokens[1]:
                current = None
            else:
                nxt = os.path.expanduser(tokens[1])
                current = nxt if os.path.isabs(nxt) else os.path.join(current or cwd, nxt)
                if not os.path.isdir(current):
                    current = None
            continue
        if tokens[0] in ("bash", "sh", "zsh") and _depth < 2:
            index = cap._shell_command_flag(tokens)
            if index is not None and index + 1 < len(tokens):
                ok, why = decide(tokens[index + 1], current or cwd, lookup, _depth + 1)
                if not ok:
                    return ok, why
            continue
        if tokens[0] == "eval" and _depth < 2:
            ok, why = decide(" ".join(tokens[1:]), current or cwd, lookup, _depth + 1)
            if not ok:
                return ok, why
            continue
        if tokens[0] != "gh":
            continue
        parsed = parse_gh_close(tokens)
        if parsed is None:
            continue
        number, repo_flag = parsed
        match = _repo_matches(repo_flag, current or cwd)
        if match is False:
            continue
        if match is None:
            return True, f"#{number}: repository cannot be resolved — allowed (fail open)"
        record = lookup(number)
        if record is None:
            return True, f"#{number}: issue lookup unreadable — allowed (fail open)"
        if not record.get("is_unit"):
            continue
        merged = record.get("merged_prs") or []
        if merged:
            continue
        if reason is not None:
            log_override(number, reason)
            return True, f'#{number}: no merged closing PR; CLOSE_OVERRIDE "{reason}" recorded'
        return False, deny_reason(number)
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
    except Exception as exc:  # noqa: BLE001 — a guard never blocks on its own defect
        print(
            f"block-unmerged-close: internal error in the guard "
            f"({exc.__class__.__name__}: {exc}) — allowed (fail open)",
            file=sys.stderr,
        )
        allow()
    if reason:
        print(f"block-unmerged-close: {reason}", file=sys.stderr)
    if ok:
        allow()
    deny(reason)


if __name__ == "__main__":
    main()
