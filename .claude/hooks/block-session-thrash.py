#!/usr/bin/env python3
"""PreToolUse hook: refuse the three command-loop shapes that burned this repo's sessions.

Measured over the 72 conveyor transcripts (2026-11-22..12-10, 234,364 Bash calls):

  * 52 of 72 sessions ran a shell CI-poll loop -- `for i in $(seq 1 50); do gh pr view ...;
    sleep 30; done` -- 1,572 occurrences. The harness's own long-sleep block does not see a
    `sleep` inside a loop, so nothing bounded these;
  * 36 sessions waited on nothing with `sleep N; echo waiting` / `echo hold` (274), which is
    the documented way to get past that same block;
  * 22 sessions ran one identical command at least 8 times -- the worst 3,763 times
    (`grep ... | head -2`), then 121 (`tail -1 <log>`) -- and no control counts repetition.

DENIED (this repo only):
  * a `for` over `seq`/`{a..b}` or a `while true|:` loop whose body sleeps on `gh`/`curl`;
  * a command that is only a `sleep`, optionally followed by a filler (`echo`, `true`, `date`);
  * the same normalised command the 8th time among the last 12 Bash calls in this transcript.

ALLOWED: anything else, including the sanctioned wait shape `until <check>; do sleep N; done`
(no `for`/`seq`), a sleep followed by a real command (`sleep 2 && curl ...`), and a command that
carries a non-empty `THRASH_OVERRIDE="reason"` -- which is logged for a human to read.

State is keyed on `transcript_path`, not `session_id`: subagents share their parent's session id,
and three parallel agents repeating the same command is legitimate work, not a runaway. The
state file is best-effort and **the hook fails OPEN on any error** -- a wrong deny stops every
Bash call in every concurrent session on this box.

Tested by `.claude/hooks/tests/test-guards.py` through `decide()` and the harness payload.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import sys
from typing import NoReturn

REPEAT_LIMIT = 8
WINDOW = 12
OVERRIDE = re.compile(r'THRASH_OVERRIDE\s*=\s*["\']([^"\']{10,})["\']')
AUDIT_LOG = os.path.expanduser(
    os.environ.get("THRASH_AUDIT_LOG", "~/.claude/thrash-override-audit.log")
)

FOR_SEQ = re.compile(
    r"\bfor\s+\w+\s+in\s+(?:\$\(\s*(?:/usr/bin/)?seq\b[^)]*\)|\{[^}]*\.\.[^}]*\})", re.S
)
WHILE_TRUE = re.compile(r"\bwhile\s+(?::|true)\b")
SLEEP = re.compile(r"(?:^|[;&|]\s*|\bdo\s+)sleep\s+\d+")
WAITS_ON_GH = re.compile(r"\bgh\s+(?:pr|run|api|issue)\b|\bcurl\b|\bwget\b")
FILLER = re.compile(
    r"^\s*sleep\s+\d+\s*(?:;\s*(?:echo\b.*|true|date\b.*|printf\b.*|:)\s*)?$", re.S
)
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1[^\n]*\n.*?\n\2", re.S)


def strip_heredocs(command: str) -> str:
    """A heredoc BODY is data: a skill or doc that *shows* a poll loop must not be refused."""
    return HEREDOC.sub("<<heredoc", command)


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


def normalize(command: str) -> str:
    return re.sub(r"\s+", " ", command.strip())


def state_path(transcript_key: str, state_dir: str) -> str:
    digest = hashlib.sha256(transcript_key.encode("utf-8")).hexdigest()[:16]
    return os.path.join(state_dir, f"{digest}.json")


def load_recent(path: str) -> list[str]:
    try:
        with open(path, encoding="utf-8") as handle:
            data = json.load(handle)
    except (OSError, ValueError):
        return []
    recent = data.get("recent") if isinstance(data, dict) else None
    if not isinstance(recent, list):
        return []
    return [item for item in recent if isinstance(item, str)][-WINDOW:]


def save_recent(path: str, recent: list[str]) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    tmp = f"{path}.{os.getpid()}"
    with open(tmp, "w", encoding="utf-8") as handle:
        json.dump({"recent": recent[-WINDOW:]}, handle)
    os.replace(tmp, path)


def audit(reason: str, command: str) -> None:
    try:
        os.makedirs(os.path.dirname(AUDIT_LOG), exist_ok=True)
        with open(AUDIT_LOG, "a", encoding="utf-8") as handle:
            handle.write(
                json.dumps(
                    {
                        "reason": reason,
                        "command": normalize(command)[:200],
                        "cwd": os.getcwd(),
                    }
                )
                + "\n"
            )
    except OSError:
        pass


def decide(
    command: str,
    transcript_key: str,
    state_dir: str | None = None,
) -> tuple[bool, str]:
    """Return (allow, reason). Pure except for the repetition state file."""
    if not isinstance(command, str) or not command.strip():
        return True, "empty command"

    override = OVERRIDE.search(command)
    if override:
        audit(override.group(1), command)
        return True, "THRASH_OVERRIDE admitted and logged"

    text = strip_heredocs(command)
    if (FOR_SEQ.search(text) or WHILE_TRUE.search(text)) and SLEEP.search(text) \
            and WAITS_ON_GH.search(text):
        return False, (
            "Refused: a shell loop that sleeps on `gh` is how 52 of 72 conveyor sessions spent "
            "their budget (1,572 measured occurrences). Nothing in this loop changes between "
            "iterations except the clock.\n\n"
            "Use one of:\n"
            "  * `Monitor` with an until-condition: `until <check>; do sleep 15; done`\n"
            "  * `run_in_background: true` for a command you started\n"
            "  * one bounded check and leave: `python3 scripts/ci/pr_state.py <pr> --wait 600` "
            "answers clean/blocked/deadline in ONE call -- the merge queue waits, not you "
            "(CLAUDE.md).\n\n"
            "Protocol: CLAUDE.md § Refusals; full catalog: `conveyor-refusals`."
        )

    if FILLER.match(text):
        return False, (
            "Refused: this waits on nothing -- a `sleep` with only a filler after it cannot "
            "become true. 36 of 72 sessions spent 274 calls on this shape.\n\n"
            "Name the condition and wait on it: `Monitor` with `until <check>; do sleep 5; done`; "
            "or start the work with `run_in_background: true` and read its result.\n\n"
            "Full catalog: `conveyor-refusals`."
        )

    directory = state_dir or os.environ.get("THRASH_STATE_DIR") or os.path.join(
        os.environ.get("TMPDIR", "/tmp"), "claude-thrash"
    )
    path = state_path(transcript_key or "unknown", directory)
    key = normalize(text)
    recent = load_recent(path)
    if recent.count(key) + 1 >= REPEAT_LIMIT:
        return False, (
            f"Refused: this exact command would run its {recent.count(key) + 1} time among the "
            f"last {WINDOW} Bash calls; its output cannot change without a new input. One session "
            "ran the same grep 3,763 times.\n\n"
            "Read the file once, change what the command looks at, or wait on a condition with "
            "`Monitor`. If the repetition is genuinely required, say why in the command: "
            'THRASH_OVERRIDE="why this repeats".\n\n'
            "Full catalog: `conveyor-refusals`."
        )
    recent.append(key)
    try:
        save_recent(path, recent)
    except OSError:
        return True, "state could not be written; allowed"
    return True, f"recorded ({recent.count(key)}/{REPEAT_LIMIT})"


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
    key = str(payload.get("transcript_path") or payload.get("session_id") or "")
    try:
        ok, reason = decide(command, key)
    except Exception:  # a crash is "cannot read", never a verdict
        allow()
    if ok:
        allow()
    deny(reason)


if __name__ == "__main__":
    main()
