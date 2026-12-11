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
  python3 scripts/session-review.py --inventory        # every declared card, zeros included

Tables: hook refusals, skill loads, agent dispatches, wait shapes, repeat-command runaways, the
top tool errors that are not refusals, how the sessions ended, and the push/commit behaviour
(delivery pushes vs failed pushes, force pushes, placeholder commit subjects). A transcript line
is parsed only when it carries a tool use or result, which keeps a 7.6 GB corpus at ~20 s.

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
REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SKILLS = REPO_ROOT / ".claude" / "skills"
DEFAULT_AGENTS = REPO_ROOT / ".claude" / "agents"
POLL = re.compile(r"\bfor\s+\w+\s+in\s+\$\(\s*(?:/usr/bin/)?seq\b")
SLEEP_FILLER = re.compile(r"^\s*sleep\s+\d+\s*;\s*(?:echo|true|date)\b")
UNTIL = re.compile(r"\buntil\b.*\bdo\s+sleep\b")
WATCH = re.compile(r"--watch\b")
NETWORK = re.compile(r"\bgh\s+(?:pr|run|api|issue)\b|\bcurl\b|\bwget\b")
HANDOFF = "<!-- handoff -->"
HOOK_MARK = re.compile(r"hook error|^Refused:|^BLOCKED:|^Denied:|auto mode classifier", re.I)
# `--commands` (#2048): what the sessions actually ran, and whether a refusal changed the next
# command. The pass-4 review found its two largest costs here -- 21,035 CI-watch calls and a
# refusal whose next command rarely carried the sanctioned shape.
EXIT_CODE = re.compile(r"Exit code (\d+)")
GATE_RUN = re.compile(r"\bgate-affected\.sh\b|\bscripts/ci/gate\.sh\b")
COMMAND_FAMILIES = {
    "gh pr checks / run view|list|watch": re.compile(
        r"\bgh\s+(?:pr\s+checks|run\s+(?:view|list|watch))\b"
    ),
    "gh pr merge": re.compile(r"\bgh\s+pr\s+merge\b"),
    "gh pr view": re.compile(r"\bgh\s+pr\s+view\b"),
    "gh api": re.compile(r"\bgh\s+api\b"),
    "cargo-guard.py": re.compile(r"cargo-guard\.py"),
    "bare cargo (compiling)": re.compile(
        r"(?<!-)\bcargo\s+(?:test|build|clippy|check|run|nextest)\b"
    ),
    "git push": re.compile(r"\bgit\s+push\b"),
    "git commit": re.compile(r"\bgit\s+commit\b"),
    "grep": re.compile(r"(?:^|\|\s*)grep\b"),
    "sed/awk": re.compile(r"\b(?:sed|awk)\b"),
    "jq": re.compile(r"\bjq\b"),
}
# The sanctioned next-command shape for the two largest refusal classes. Anything else counts as
# "not carried", so the number is a LOWER bound on compliance, never an upper one.
FOLLOW_UP = {
    "masked-exit": (re.compile(r"threw the exit code away"), re.compile(r"pipefail|PIPESTATUS")),
    "bare-cargo": (re.compile(r"compiles locally"), re.compile(r"cargo-guard")),
}
# `--commands` push/commit table (#2242). Counting is on the whitespace-collapsed Bash command.
# A `git push` that appears only inside a quoted heredoc BODY is not stripped here -- the
# instrument has no shell parser, so such a literal counts; that over-count is accepted and
# documented rather than guessed at.
PUSH_CMD = re.compile(r"\bgit\s+push\b")
COMMIT_CMD = re.compile(r"\bgit\s+commit\b(?!-)")
FORCE_PUSH = re.compile(r"--force(?:-with-lease)?\b")
WIP_SUBJECT = re.compile(
    r"(?:-m\s+|--message[=\s]+)[\"']?"
    r"(?:(?:wip|tmp|temp|partial|checkpoint)\b|(?:fixup!|amend!))",
    re.I,
)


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
    families: collections.Counter = collections.Counter()
    family_sessions: dict[str, set] = collections.defaultdict(set)
    exit_codes: collections.Counter = collections.Counter()
    gate_sessions: set = set()
    followed: collections.Counter = collections.Counter()
    refusal_after: dict[str, int] = {name: 0 for name in FOLLOW_UP}
    push_rows: list[dict] = []

    for path in files:
        session = os.path.basename(path)[:8]
        per_command: collections.Counter = collections.Counter()
        last_tool = ("", "")
        handoff = False
        pending_refusal: str | None = None
        push = push_err = commit = commit_err = 0
        force_push = wip_subject = 0
        pending: dict[str, list[str]] = {}
        last_bash_kinds: list[str] = []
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
                            bash_kinds: list[str] = []
                            if PUSH_CMD.search(command):
                                push += 1
                                bash_kinds.append("push")
                                if FORCE_PUSH.search(command):
                                    force_push += 1
                            if COMMIT_CMD.search(command):
                                commit += 1
                                bash_kinds.append("commit")
                                if WIP_SUBJECT.search(command):
                                    wip_subject += 1
                            tool_id = block.get("id")
                            if tool_id is not None and bash_kinds:
                                pending[str(tool_id)] = bash_kinds
                            last_bash_kinds = bash_kinds
                            for label, pattern in COMMAND_FAMILIES.items():
                                hits = len(pattern.findall(command))
                                if hits:
                                    families[label] += hits
                                    family_sessions[label].add(session)
                            if GATE_RUN.search(command):
                                gate_sessions.add(session)
                            if pending_refusal is not None:
                                _, sanctioned = FOLLOW_UP[pending_refusal]
                                if sanctioned.search(command):
                                    followed[pending_refusal] += 1
                                pending_refusal = None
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
                    elif block.get("type") == "tool_result":
                        text = block.get("content")
                        if isinstance(text, list):
                            text = " ".join(
                                str(part.get("text", ""))
                                for part in text
                                if isinstance(part, dict)
                            )
                        text = str(text)
                        # A non-zero exit is reported in a NORMAL result, not an error one.
                        code = EXIT_CODE.search(text)
                        if code:
                            exit_codes[code.group(1)] += 1
                        # Pair a push/commit tool_use with its result (#2242). Prefer the
                        # explicit tool_use_id; a result without one falls back to the last
                        # Bash call and consumes it, so one result is never counted twice.
                        result_id = block.get("tool_use_id")
                        if result_id is not None:
                            result_kinds = pending.pop(str(result_id), [])
                        else:
                            result_kinds = last_bash_kinds
                            last_bash_kinds = []
                        if block.get("is_error"):
                            for kind in result_kinds:
                                if kind == "push":
                                    push_err += 1
                                elif kind == "commit":
                                    commit_err += 1
                        if not block.get("is_error"):
                            continue
                        if HOOK_MARK.search(text):
                            key = normalize(text.split("\n", 1)[0])
                            refusals[key] += 1
                            refusal_sessions[key].add(session)
                            for name, (mark, _) in FOLLOW_UP.items():
                                if mark.search(text):
                                    refusal_after[name] += 1
                                    pending_refusal = name
                                    break
                        else:
                            errors[normalize(text.split("\n", 1)[0])] += 1
        if per_command:
            command, count = per_command.most_common(1)[0]
            runs.append((count, session, command))
        if push or push_err or commit or commit_err or force_push or wip_subject:
            push_rows.append({
                "session": session,
                "push": push,
                "push_err": push_err,
                "commit": commit,
                "commit_err": commit_err,
                "force": force_push,
                "wip": wip_subject,
            })
        handoff_sessions += 1 if handoff else 0
        if last_tool[0] == "Bash" and (
            POLL.search(last_tool[1]) or SLEEP_FILLER.match(last_tool[1])
        ):
            endings["last action is a wait"] += 1
        else:
            endings["closed on other work"] += 1

    runs.sort(reverse=True)
    push_rows.sort(key=lambda row: row["session"])
    push_totals = {
        "push": sum(row["push"] for row in push_rows),
        "push_err": sum(row["push_err"] for row in push_rows),
        "push_error_sessions": sum(1 for row in push_rows if row["push_err"]),
        "commit": sum(row["commit"] for row in push_rows),
        "commit_err": sum(row["commit_err"] for row in push_rows),
        "wip_subject": sum(row["wip"] for row in push_rows),
        "force_push": sum(row["force"] for row in push_rows),
    }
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
        "commands": {
            "families": [
                {"family": label, "count": count, "sessions": len(family_sessions[label])}
                for label, count in families.most_common()
            ],
            "exit_codes": exit_codes.most_common(10),
            "gate_sessions": len(gate_sessions),
            "sessions_without_gate": len(files) - len(gate_sessions),
            "follow_through": [
                {
                    "refusal": name,
                    "refusals": refusal_after[name],
                    "next_command_sanctioned": followed[name],
                }
                for name in FOLLOW_UP
                if refusal_after[name]
            ],
        },
        "push_commit": {"sessions": push_rows, "totals": push_totals},
    }


def inventory(data: dict, skills_dir: str, agents_dir: str) -> dict:
    """Join observed loads to the cards this repo declares, zeros included.

    Top-N tables show only what fired, which makes an unloaded card indistinguishable from a
    working one. This table lists every declared skill and agent so the next review can say
    whether a card's reachability moved. Names observed but not declared here (the estate's
    global skills and agents) are reported separately, never dropped.
    """
    skills = dict(data["skills"])
    agents = dict(data["agents"])
    declared_skills = sorted(path.parent.name for path in Path(skills_dir).glob("*/SKILL.md"))
    declared_agents = sorted(path.stem for path in Path(agents_dir).glob("*.md"))
    return {
        "skills": [
            {"name": name, "loads": skills.get(name, 0)} for name in declared_skills
        ],
        "agents": [
            {"name": name, "dispatches": agents.get(name, 0)} for name in declared_agents
        ],
        "unknown_dispatches": agents.get("?", 0),
        "not_declared": sorted(
            name
            for name in set(skills) | set(agents)
            if name != "?"
            and name not in declared_skills
            and name not in declared_agents
        ),
    }


def print_inventory(inv: dict) -> None:
    print("\n== SKILL INVENTORY (declared in this repo)")
    for row in inv["skills"]:
        print(f"  {row['loads']:6d}  {row['name']}")
    print("\n== AGENT INVENTORY (declared in this repo)")
    for row in inv["agents"]:
        print(f"  {row['dispatches']:6d}  {row['name']}")
    print(f"\n  unknown subagent_type dispatches: {inv['unknown_dispatches']}")
    if inv["not_declared"]:
        print(f"  observed but not declared here: {', '.join(inv['not_declared'])}")


def print_report(data: dict, commands: bool = False) -> None:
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

    if commands:
        print_commands(data["commands"], data["push_commit"])


def print_commands(commands: dict, push_commit: dict) -> None:
    print("\n== COMMAND FAMILIES")
    for row in commands["families"]:
        print(f"  {row['count']:6d}  {row['sessions']:3d} sess  {row['family']}")
    print("\n== EXIT CODES (non-zero)")
    for code, count in commands["exit_codes"]:
        print(f"  {count:6d}  exit {code}")
    print("\n== REFUSAL FOLLOW-THROUGH (did the NEXT bash command carry the sanctioned shape)")
    for row in commands["follow_through"]:
        rate = 100 * row["next_command_sanctioned"] / row["refusals"]
        print(f"  {row['refusal']:12s} {row['refusals']:5d} refusals  "
              f"{row['next_command_sanctioned']:5d} followed ({rate:.0f}%)")
    print(f"\n== LOCAL GATE\n  {commands['sessions_without_gate']} of the sessions ran no "
          f"`gate-affected.sh` ({commands['gate_sessions']} did)")
    print("\n== PUSH / COMMIT")
    for row in push_commit["sessions"]:
        print(f"  {row['session']}  push={row['push']} push_err={row['push_err']} "
              f"commit={row['commit']} commit_err={row['commit_err']} "
              f"force={row['force']} wip={row['wip']}")
    totals = push_commit["totals"]
    print(f"  push {totals['push']} total, {totals['push_err']} errors, "
          f"{totals['push_error_sessions']} sessions with an error; "
          f"commits {totals['commit']}, {totals['commit_err']} errors, "
          f"{totals['wip_subject']} wip subjects, {totals['force_push']} force pushes")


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
        # The `--commands` tables: one CI watch, one local gate run, one non-zero exit, and a
        # masked-exit refusal whose next command DOES carry pipefail.
        lines += [
            {"message": {"content": [
                {"type": "tool_use", "name": "Bash", "input": {"command": "gh pr checks 7"}}
            ]}},
            {"message": {"content": [{"type": "tool_result", "content": "Exit code 1"}]}},
            {"message": {"content": [
                {"type": "tool_result", "is_error": True,
                 "content": "PreToolUse:Bash hook error: Refused: this reports success from a "
                            "pipeline that threw the exit code away."}
            ]}},
            {"message": {"content": [
                {"type": "tool_use", "name": "Bash", "input": {
                    "command": "set -o pipefail; git push 2>&1 | tail -3 && echo ok"}}
            ]}},
            {"message": {"content": [
                {"type": "tool_use", "name": "Bash",
                 "input": {"command": "bash scripts/ci/gate-affected.sh"}}
            ]}},
        ]
        # A malformed dispatch (no subagent_type) must count as unknown, never vanish.
        lines += [
            {"message": {"content": [{"type": "tool_use", "name": "Agent", "input": {}}]}},
        ]
        path.write_text("".join(json.dumps(line) + "\n" for line in lines), encoding="utf-8")
        data = analyse([str(path)])
        follows = {row["refusal"]: row for row in data["commands"]["follow_through"]}
        skills_dir = Path(tmp) / "skills"
        (skills_dir / "issue-pickup").mkdir(parents=True)
        (skills_dir / "issue-pickup" / "SKILL.md").write_text("fixture\n", encoding="utf-8")
        (skills_dir / "unloaded").mkdir()
        (skills_dir / "unloaded" / "SKILL.md").write_text("fixture\n", encoding="utf-8")
        inv = inventory(data, str(skills_dir), str(Path(tmp) / "agents"))
        zero = {row["name"]: row["loads"] for row in inv["skills"]}
        checks = {
            "files": data["files"] == 1,
            "bash": data["bash_calls"] == 12,
            "skills": data["skills"][0][0] == "issue-pickup",
            "agents": data["agents"][0][0] == "Explore",
            "refusal": data["refusals"][0]["count"] == 1,
            "poll": data["waits"].get("poll") == 1,
            "runaway": data["runaways"][0]["count"] == 8,
            "families": any(
                row["family"] == "gh pr checks / run view|list|watch" and row["count"] == 1
                for row in data["commands"]["families"]
            ),
            "exit_codes": dict(data["commands"]["exit_codes"]).get("1") == 1,
            "gate": data["commands"]["gate_sessions"] == 1,
            "no_gate": data["commands"]["sessions_without_gate"] == 0,
            "follow_bare_cargo": follows["bare-cargo"]["next_command_sanctioned"] == 0,
            "follow_masked_exit": follows["masked-exit"]["next_command_sanctioned"] == 1,
            "inventory_zero": zero == {"issue-pickup": 1, "unloaded": 0},
            "inventory_unknown": inv["unknown_dispatches"] == 1,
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
    parser.add_argument(
        "--commands", action="store_true",
        help="also print command families, non-zero exit codes, refusal follow-through and "
             "the sessions with no local gate run",
    )
    parser.add_argument(
        "--inventory", action="store_true",
        help="list every skill and agent this repository declares with its observed count, "
             "zeros included, plus the malformed (no subagent_type) dispatches",
    )
    parser.add_argument("--skills-dir", default=str(DEFAULT_SKILLS),
                        help="skills inventory root (default: this repository's)")
    parser.add_argument("--agents-dir", default=str(DEFAULT_AGENTS),
                        help="agents inventory root (default: this repository's)")
    args = parser.parse_args()

    if args.self_test:
        return self_test()

    files = transcripts(os.path.expanduser(args.root), args.since)
    if not files:
        print(f"session-review: no transcripts under {args.root}", file=sys.stderr)
        return 1
    data = analyse(files)
    if args.inventory:
        data["inventory"] = inventory(data, args.skills_dir, args.agents_dir)
    if args.json:
        print(json.dumps(data, indent=2))
    else:
        print_report(data, commands=args.commands)
        if args.inventory:
            print_inventory(data["inventory"])
    return 0


if __name__ == "__main__":
    sys.exit(main())
