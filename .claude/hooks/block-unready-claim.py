#!/usr/bin/env python3
"""PreToolUse hook: refuse a NEW `issue/<n>-*` branch on a unit that is not ready (#2472).

WHY. The Definition of Ready was checked on every issue open/edit and the run stayed green:
`issue-dor.yml` maps exit 1 (gaps) to `exit 0`, so the verdict was a label and a comment and
nothing refused the claim. Measured 2026-12-13: of 69 open unit issues, 33 were already claimed
and the claim gate that names the gaps (`board.py --claim-check`) had been consulted by nobody —
the readiness rule lived in a skill sentence. This hook puts the verdict where every session
passes: the moment a lane is made (`git checkout -b`, `git switch -c`, `git worktree add -b`),
exactly as `block-over-cap-lane.py` puts the WIP cap there.

THE INSTRUMENT IS THE ONE THE GATES USE. `board.py --contract N --json` prints the same
`unit-contract/v1` record the PR gate reads, so a unit cannot be refused here for a gap the
merge gate would accept, or the reverse.

DENIED in this repo: a branch-creating command naming `issue/<n>-*` when the contract verdict is
`ready:false`, with every gap and the one command that repairs the derivable part.
ALLOWED: `ready:true`, any other branch name, another repository, a not-yet-created issue (a
`git worktree add` naming a branch whose issue does not exist yet is `gh`'s 404 — the server-side
PR gate is the authority), any unreadable verdict (fail open: a wrong deny blocks every session),
and any command carrying `DOR_OVERRIDE="<reason>"`, logged to `~/.claude/dor-overrides.log`.

The parser is the cap hook's, imported rather than copied: one lexer for both branch-creation
guards, so a wrapper that hides a lane from one cannot hide it from the other.

Tested by `.claude/hooks/tests/test-guards.py`. `DOR_VERDICT_JSON` pins the verdict for tests
and emergencies, so no case touches GitHub — but the pin is no longer silent: every branch
creation that decides on a pinned verdict writes one line to the same audit trail
`DOR_OVERRIDE` uses (`~/.claude/dor-overrides.log`, or `DOR_OVERRIDE_LOG`), tagged
`"source": "DOR_VERDICT_JSON"`. An exported pin therefore leaves a record instead of quietly
replacing the instrument for the rest of the session.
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
BRANCH_PREFIX = "issue/"
ISSUE_REF_RE = re.compile(r"^issue/(\d+)(?:-|$)")


def _load_cap_parser():
    """The cap hook's lexer and branch detector, imported as a module (one parser, not two)."""
    spec = importlib.util.spec_from_file_location(
        "conveyor_cap_lane", HOOK_DIR / "block-over-cap-lane.py"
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
    """The non-blank `DOR_OVERRIDE="<reason>"` prefix on this simple command, or None."""
    for tok in tokens:
        name, sep, value = tok.partition("=")
        if sep and name.isidentifier():
            if name == "DOR_OVERRIDE":
                return value.strip() or None
            continue
        if tok in cap.WRAPPERS:
            continue
        break
    return None


def verdict(number: int) -> tuple[dict | None, bool]:
    """The `unit-contract/v1` record and whether the environment supplied it.

    `DOR_VERDICT_JSON` is the documented test/emergency path; otherwise `board.py --contract N
    --json` is the single source the merge gate also reads. A 404 (the issue does not exist) is
    `ready` as far as this hook can see: the claim protocol needs the issue first, and refusing
    here would invent a rule the PR gate does not have.

    The second element is True when the record was PINNED by the environment instead of read
    from `board.py`. That is the caller's cue to write an audit line: an exported pin replaces
    the verdict for every later branch creation in the session, so — exactly as `DOR_OVERRIDE`
    is — the bypass has to remain visible after the fact. It is reported even when the pinned
    JSON does not parse, because a malformed pin is still a bypass of the real instrument.

    A pin that parses to something other than a JSON object counts as malformed too, and is
    reported the same way. The `board.py` branch below has always filtered on `isinstance`; the
    pinned branch did not, so `DOR_VERDICT_JSON='[1,2,3]'` handed a list straight through to
    `log_override`, whose `(record or {}).get("gaps", [])` raised `AttributeError` (a non-empty
    list is truthy, so `record or {}` returns it unchanged) *before* the audit line was written.
    The exception was then swallowed by `main()`'s fail-open catch: the DoR gate was bypassed
    with no message and no record — the opposite of this module's promise that an exported pin
    "leaves a record instead of quietly replacing the instrument".
    """
    pinned = os.environ.get("DOR_VERDICT_JSON", "").strip()
    if pinned:
        try:
            parsed = json.loads(pinned)
        except json.JSONDecodeError:
            return None, True
        return (parsed if isinstance(parsed, dict) else None), True
    script = REPO_ROOT / "scripts" / "ci" / "board.py"
    try:
        out = subprocess.run(
            [sys.executable or "python3", str(script), "--repo", REPO, "--contract",
             str(number), "--json"],
            capture_output=True, text=True, timeout=20, cwd=REPO_ROOT, check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode not in (0, 1):
        return None
    try:
        record = json.loads(out.stdout.strip().splitlines()[-1] if out.stdout.strip() else "")
    except (json.JSONDecodeError, IndexError):
        return None, False
    return (record if isinstance(record, dict) and "ready" in record else None), False


def log_override(
    lane: str, number: int, record: dict | None, reason: str, source: str = "DOR_OVERRIDE"
) -> None:
    """One JSON line per admitted bypass, never able to fail the command.

    One writer for both bypasses on purpose: `source` says which instrument was bypassed, so an
    auditor can tell a reasoned `DOR_OVERRIDE` from a verdict the environment supplied. The log
    path and the line shape are the same for both.

    "Never able to fail" is now true rather than intended. Two things carry it: the record is
    read through `isinstance` instead of `record or {}`, so a record that is not an object still
    yields a line (with `gaps: []`) instead of raising before the write; and the catch is broad,
    because the failure this function must not have is a bypass reaching the developer with no
    audit trail behind it. A shape that reaches here unrecognised is still logged — an incomplete
    line is evidence, a missing one is not.
    """
    path = os.environ.get("DOR_OVERRIDE_LOG") or os.path.expanduser("~/.claude/dor-overrides.log")
    try:
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(
                json.dumps(
                    {
                        "at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                        "lane": lane,
                        "issue": number,
                        "source": source,
                        "gaps": record.get("gaps", []) if isinstance(record, dict) else [],
                        "reason": reason,
                    }
                )
                + "\n"
            )
    except Exception:  # the audit line must never decide the command's outcome
        pass


def deny_reason(lane: str, number: int, record: dict) -> str:
    gaps = record.get("gaps") or ["the content contract is incomplete"]
    lines = [
        f"REFUSED: `{lane}` claims conveyor#{number}, which is not ready "
        "(`board.py --contract` refuses it).",
        "",
        "Gaps:",
        *[f"  - {gap}" for gap in gaps],
        "",
        "Repair the derivable part:",
        f"  python3 scripts/ci/ready_repair.py --repo {REPO} --issue {number}",
        "then edit the issue body until `python3 scripts/ci/board.py --repo "
        f"{REPO} --contract {number}` exits 0.",
        "",
        "A deliberate exception carries an audited reason:",
        f'  DOR_OVERRIDE="why this lane starts on an unready brief" '
        f"git worktree add -b {lane} .worktrees/issue-{number} origin/main",
        "",
        "Every refusal and its sanctioned route: skill `conveyor-refusals`.",
    ]
    return "\n".join(lines)


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). An empty reason means no lane creation was seen (silent)."""
    try:
        parts = cap.split_simple(cap.strip_heredocs(command))
    except ValueError:
        return True, "unparseable command — allowed (fail open)"

    this_repo = cap._repo_common_root(str(HOOK_DIR))
    if this_repo is None:
        return True, "cannot resolve this hook's repo — allowed (fail open)"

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
                ok, why = decide(tokens[index + 1], current or cwd, _depth + 1)
                if not ok:
                    return ok, why
            continue
        if tokens[0] == "eval" and _depth < 2:
            ok, why = decide(" ".join(tokens[1:]), current or cwd, _depth + 1)
            if not ok:
                return ok, why
            continue
        lane, base = cap._new_branch(tokens)
        if lane is None or not lane.startswith(BRANCH_PREFIX):
            continue
        match = ISSUE_REF_RE.match(lane)
        if match is None:
            continue  # not a unit lane; the naming rule is `block-unissued-pr.py`'s
        if base is not None:
            target = os.path.expanduser(base)
            if not os.path.isabs(target):
                target = os.path.join(current or cwd, target)
        else:
            target = current
        repo = cap._resolve_repo(target)
        if repo is None:
            return True, f"`{lane}`: repository cannot be resolved — allowed (fail open)"
        if os.path.realpath(repo) != os.path.realpath(this_repo):
            continue  # another repository: out of scope, silently
        number = int(match.group(1))
        record, pinned = verdict(number)
        if pinned:
            # An exported DOR_VERDICT_JSON replaces board.py's verdict for every later branch
            # creation in the session. Keeping it allowed is deliberate — refusing would break
            # the documented test/emergency path the module docstring promises — but it is no
            # longer silent: it lands in the same audit trail a DOR_OVERRIDE writes to, with a
            # `source` that says which instrument was bypassed. A pin that does not parse is
            # logged too, because it fails open exactly like an unreadable verdict.
            log_override(
                lane,
                number,
                record,
                "DOR_VERDICT_JSON pinned the verdict; board.py --contract was not consulted",
                source="DOR_VERDICT_JSON",
            )
        if record is None:
            return True, f"`{lane}`: readiness verdict unreadable — allowed (fail open)"
        if record.get("ready") is not False:
            return True, f"`{lane}`: #{number} is ready — allowed"
        if reason is not None:
            log_override(lane, number, record, reason)
            return True, f'`{lane}`: #{number} not ready; DOR_OVERRIDE "{reason}" recorded'
        return False, deny_reason(lane, number, record)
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
    except Exception:  # noqa: BLE001 — a guard never blocks on its own defect
        allow()
    if reason:
        print(f"block-unready-claim: {reason}", file=sys.stderr)
    if ok:
        allow()
    deny(reason)


if __name__ == "__main__":
    main()
