#!/usr/bin/env python3
"""Mine the conveyor Claude transcripts into the tables a review is actually built from.

Three review passes hand-wrote this with ad-hoc `jq` over 7.6 GB; the numbers that mattered were
different every time because the ad-hoc queries were. This is the instrument: one command, the
same tables, `--json` for a machine and `--self-test` on a fixture so the instrument itself is
tested.

  python3 scripts/session-review.py                    # every conveyor transcript
  python3 scripts/session-review.py --since 2026-12-01 # sessions touched on/after a date
  python3 scripts/session-review.py --json | jq .
  python3 scripts/session-review.py --self-test        # fixture transcripts; no host data

Tables: hook refusals, skill loads, agent dispatches, wait shapes, repeat-command runaways, the
top tool errors that are not refusals, and how the sessions ended. A transcript line is parsed
only when it carries a tool use or result, which keeps a 7.6 GB corpus at ~20 s.

What the numbers never prove: a refusal is not a mistake (the guard working is the point), and
"handoff present" is a string, not a delivered unit.
"""

from __future__ import annotations

import argparse
import collections
import glob
import json
import os
import re
import sys
import tempfile
import time
from pathlib import Path

DEFAULT_ROOT = os.path.expanduser("~/.claude/projects/*conveyor*")
POLL = re.compile(r"\bfor\s+\w+\s+in\s+\$\(\s*(?:/usr/bin/)?seq\b")
SLEEP_FILLER = re.compile(r"^\s*sleep\s+\d+\s*;\s*(?:echo|true|date)\b")
UNTIL = re.compile(r"\buntil\b.*\bdo\s+sleep\b")
WATCH = re.compile(r"--watch\b")
NETWORK = re.compile(r"\bgh\s+(?:pr|run|api|issue)\b|\bcurl\b|\bwget\b")
HANDOFF = "<!-- handoff -->"
HOOK_MARK = re.compile(r"hook error|^Refused:|^BLOCKED:|^Denied:|auto mode classifier", re.I)


def normalize(text: str, limit: int = 110) -> str:
    text = re.sub(r"\s+", " ", text.strip())
    text = re.sub(r"[0-9a-f]{7,}", "#", text)
    text = re.sub(r"\d+", "#", text)
    return text[:limit]


def transcripts(root: str, since: str | None) -> list[str]:
    files = sorted(glob.glob(os.path.join(root, "*.jsonl")))
    if since:
        cutoff = time.mktime(time.strptime(since, "%Y-%m-%d"))
        files = [f for f in files if os.path.getmtime(f) >= cutoff]
    return files


def analyse(files: list[str]) -> dict:
    skills: collections.Counter = collections.Counter()
    agents: collections.Counter = collections.Counter()
    refusals: collections.Counter = collections.Counter()
    refusal_sessions: dict[str, set] = collections.defaultdict(set)
    errors: collections.Counter = collections.Counter()
    waits = collections.Counter()
    wait_sessions = {name: set() for name in ("poll", "filler", "until", "watch")}
    runs: list[tuple[int, str, str]] = []
    endings = collections.Counter()
    bash_calls = 0
    agent_calls = 0
    skill_calls = 0
    handoff_sessions = 0

    for path in files:
        session = os.path.basename(path)[:8]
        per_command: collections.Counter = collections.Counter()
        last_tool = ("", "")
        handoff = False
        with open(path, encoding="utf-8", errors="replace") as handle:
            for line in handle:
                if '"tool_use"' not in line and '"tool_result"' not in line:
                    # A handoff is credited only to a tool that carries the marker (a comment or
                    # a written body), never to assistant prose and never to the skill text that
                    # comes back in a tool_result -- either would mark nearly every session.
                    continue
                try:
                    record = json.loads(line)
                except ValueError:
                    continue
                content = (record.get("message") or {}).get("content")
                if not isinstance(content, list):
                    continue
                for block in content:
                    if not isinstance(block, dict):
                        continue
                    if block.get("type") == "tool_use":
                        name = block.get("name")
                        payload = block.get("input") or {}
                        last_tool = (name, str(payload.get("command") or ""))
                        if HANDOFF in json.dumps(payload) and name in ("Bash", "Write", "Edit"):
                            handoff = True
                        if name == "Skill":
                            skill_calls += 1
                            skills[str(payload.get("skill", "?"))] += 1
                        elif name == "Agent":
                            agent_calls += 1
                            agents[str(payload.get("subagent_type") or "?")] += 1
                        elif name == "Bash":
                            bash_calls += 1
                            command = re.sub(
                                r"\s+", " ", str(payload.get("command") or "").strip()
                            )
                            per_command[command] += 1
                            if POLL.search(command) and "sleep" in command and NETWORK.search(command):
                                waits["poll"] += 1
                                wait_sessions["poll"].add(session)
                            if SLEEP_FILLER.match(command):
                                waits["filler"] += 1
                                wait_sessions["filler"].add(session)
                            if UNTIL.search(command):
                                waits["until"] += 1
                                wait_sessions["until"].add(session)
                            if WATCH.search(command):
                                waits["watch"] += 1
                                wait_sessions["watch"].add(session)
                    elif block.get("type") == "tool_result" and block.get("is_error"):
                        text = block.get("content")
                        if isinstance(text, list):
                            text = " ".join(
                                str(part.get("text", ""))
                                for part in text
                                if isinstance(part, dict)
                            )
                        text = str(text)
                        if HOOK_MARK.search(text):
                            key = normalize(text.split("\n", 1)[0])
                            refusals[key] += 1
                            refusal_sessions[key].add(session)
                        else:
                            errors[normalize(text.split("\n", 1)[0])] += 1
        if per_command:
            command, count = per_command.most_common(1)[0]
            runs.append((count, session, command))
        handoff_sessions += 1 if handoff else 0
        if last_tool[0] == "Bash" and (
            POLL.search(last_tool[1]) or SLEEP_FILLER.match(last_tool[1])
        ):
            endings["last action is a wait"] += 1
        else:
            endings["closed on other work"] += 1

    runs.sort(reverse=True)
    return {
        "files": len(files),
        "bash_calls": bash_calls,
        "agent_calls": agent_calls,
        "skill_calls": skill_calls,
        "handoff_sessions": handoff_sessions,
        "skills": skills.most_common(),
        "agents": agents.most_common(),
        "refusals": [
            {"message": key, "count": count, "sessions": len(refusal_sessions[key])}
            for key, count in refusals.most_common(30)
        ],
        "errors": errors.most_common(30),
        "waits": dict(waits),
        "wait_sessions": {name: len(value) for name, value in wait_sessions.items()},
        "runaways": [
            {"count": count, "session": session, "command": command[:110]}
            for count, session, command in runs[:10]
        ],
        "endings": dict(endings),
    }


def print_report(data: dict) -> None:
    print(f"sessions {data['files']}  |  Bash {data['bash_calls']}  |  "
          f"agent dispatches {data['agent_calls']}  |  skill loads {data['skill_calls']}  |  "
          f"handoff comment {data['handoff_sessions']}/{data['files']}")
    sections = (
        ("HOOK REFUSALS", [f"{row['count']:6d}  {row['sessions']:3d} sess  {row['message']}"
                           for row in data["refusals"]]),
        ("TOP TOOL ERRORS (not hook refusals)",
         [f"{count:6d}  {message}" for message, count in data["errors"]]),
        ("WAIT SHAPES", [f"{name:8s} {data['waits'].get(name, 0):5d}  "
                         f"in {data['wait_sessions'].get(name, 0)} sessions"
                         for name in ("poll", "filler", "until", "watch")]),
        ("REPEAT RUNAWAYS (top command per session)",
         [f"{row['count']:6d}  {row['session']}  {row['command']}" for row in data["runaways"]]),
        ("AGENT DISPATCHES", [f"{count:6d}  {name}" for name, count in data["agents"]]),
        ("SKILL LOADS", [f"{count:6d}  {name}" for name, count in data["skills"]]),
        ("ENDINGS (inferred)", [f"{count:6d}  {name}" for name, count in data["endings"].items()]),
    )
    for title, lines in sections:
        print(f"\n== {title}")
        for line in lines:
            print("  " + line)


def self_test() -> int:
    """A tiny transcript with one of each shape; the counts must be exact."""
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "fixture.jsonl"
        lines = [
            {"message": {"content": [
                {"type": "tool_use", "name": "Skill", "input": {"skill": "issue-pickup"}}
            ]}},
            {"message": {"content": [
                {"type": "tool_use", "name": "Agent", "input": {"subagent_type": "Explore"}}
            ]}},
            {"message": {"content": [
                {"type": "tool_use", "name": "Bash", "input": {
                    "command": "for i in $(seq 1 9); do gh pr view 1; sleep 30; done"}}
            ]}},
            {"message": {"content": [
                {"type": "tool_result", "is_error": True,
                 "content": "PreToolUse:Bash hook error: BLOCKED: bare `cargo test` compiles locally."}
            ]}},
        ]
        lines += [
            {"message": {"content": [
                {"type": "tool_use", "name": "Bash", "input": {"command": "grep -n x src/a.rs"}}
            ]}}
        ] * 8
        path.write_text("".join(json.dumps(line) + "\n" for line in lines), encoding="utf-8")
        data = analyse([str(path)])
        checks = {
            "files": data["files"] == 1,
            "bash": data["bash_calls"] == 9,
            "skills": data["skills"][0][0] == "issue-pickup",
            "agents": data["agents"][0][0] == "Explore",
            "refusal": data["refusals"][0]["count"] == 1,
            "poll": data["waits"].get("poll") == 1,
            "runaway": data["runaways"][0]["count"] == 8,
        }
        failed = [name for name, passed in checks.items() if not passed]
        if failed:
            print(f"session-review: self-test FAILED: {failed}\n{json.dumps(data, indent=2)}")
            return 1
    print(f"session-review: self-test OK ({len(checks)} checks)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=DEFAULT_ROOT,
                        help="glob of transcript directories (default: the conveyor projects)")
    parser.add_argument("--since", help="only transcripts touched on/after YYYY-MM-DD")
    parser.add_argument("--json", action="store_true", help="emit the tables as JSON")
    parser.add_argument("--self-test", action="store_true", help="run the fixture only")
    args = parser.parse_args()

    if args.self_test:
        return self_test()

    files = transcripts(os.path.expanduser(args.root), args.since)
    if not files:
        print(f"session-review: no transcripts under {args.root}", file=sys.stderr)
        return 1
    data = analyse(files)
    if args.json:
        print(json.dumps(data, indent=2))
    else:
        print_report(data)
    return 0


if __name__ == "__main__":
    sys.exit(main())
