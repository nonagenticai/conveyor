#!/usr/bin/env python3
"""Which branch may target `main` (#4612).

  pr_route.py --facts FACTS.json                      one pull request: the file pr_facts.py wrote
  pr_route.py --queue --repo OWNER/NAME --ref REF --head SHA    every pull request of a merge group

WHICH BRANCH MAY TARGET MAIN
  tranche/<n>-<slug>   the roll-up of completed projects (branch_model.py judges it)
  issue/<n>-<slug>     until pr_facts.ROUTE_SINCE, by the time this check runs. The age of the branch,
                       the issue or the pull request does not matter.
  fix/<slug>           a small fix from outside: a person's fork, whose author GitHub says cannot
                       write to this repository
  issue/ or fix/       an urgent fix: `Urgent-fix: <reason>` in the pull request body, and the same
                       line in the body of an issue it closes. The issue keeps the record. The
                       exception waives the branch rule only; the issue's contract still applies.
  automation/, dependabot/   opened by the bot that owns the prefix

THE MERGE QUEUE. A pull request's own run may be days old, so its green says nothing about today. The
`checks` job runs `--queue` as its last test before the queue merges. A group merges as one when its
last entry is green, so every pull request between `main` and the group's head is judged. Before
ROUTE_SINCE this is a rehearsal: it reads and reports the same, and refuses nothing.

Exit 0 admitted, 1 refused, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import pr_facts  # noqa: E402

AUTOMATION_AUTHORS = {
    "automation/": {"github-actions[bot]", "nonagenticai-ci-bot[bot]"},
    "dependabot/": {"dependabot[bot]"},
}
URGENT_RE = re.compile(r"^[ \t]*Urgent-fix:[ \t]*(\S.*?)[ \t]*$", re.I | re.M)
MIN_REASON = 20
WRITERS = {"admin", "maintain", "write"}
URGENT_WAY = "an urgent fix states `Urgent-fix: <reason>` in the PR body and in the issue it closes"
QUEUE_REF_RE = re.compile(r"^(?:refs/heads/)?gh-readonly-queue/(?P<base>.+)/pr-(?P<n>\d+)-[0-9a-f]{7,40}$")
# GitHub appends the number to the squash subject; a title may end with an issue number of its own.
SUBJECT_RE = re.compile(r"\(#(\d+)\)$")


def way_in() -> str:
    """The routes a refusal points to: never one that is closed."""
    if not pr_facts.route_started():
        return f"use an `issue/<n>-<slug>` branch that closes its issue; {URGENT_WAY}"
    return (
        "land the work on its `project/<KEY>` branch; it reaches main when its tranche is finished, "
        f"through the `tranche/<n>-<slug>` roll-up (docs/plans/03-DELIVERY.md); {URGENT_WAY}"
    )


def urgent_reason(text: str | None) -> str | None:
    """The stated reason, or None. A template placeholder or a word is not a reason."""
    match = URGENT_RE.search(pr_facts.live_text(text))
    reason = " ".join(match.group(1).split()) if match else ""
    return reason if len(reason) >= MIN_REASON and not reason.startswith("<") else None


def urgent_fix(facts: dict) -> tuple[bool, str]:
    """Whether the exception holds, and the record or what it still lacks."""
    pull = facts["pull_request"]
    reason = urgent_reason(pull.get("body"))
    if reason is None:
        return False, ""
    for issue in facts["closing_issues"]:
        if urgent_reason(issue.get("body")) == reason:
            return True, f"urgent fix by {pull['user']['login']} for issue #{issue['number']}: {reason}"
    return False, "; `Urgent-fix:` is stated, but no issue this PR closes carries the same line"


def outside_author(facts: dict) -> bool:
    """A person's fork whose author cannot write here; a bot or a session's account is neither."""
    pull = facts["pull_request"]
    source = (pull["head"]["repo"] or {}).get("full_name")
    permission = facts["author_permission"]
    return (
        source is not None and source != facts["repo"]
        and pull["user"]["type"] == "User"
        and isinstance(permission, str) and permission not in WRITERS
    )


def route(facts: dict) -> tuple[list[str], list[str]]:
    """The one decision on which head branch may target `main`: refusals, and what to report."""
    pull = facts["pull_request"]
    ref = pull["head"]["ref"]
    if pull["base"]["ref"] != pr_facts.DEFAULT_BRANCH:
        return [], []  # branch_model.py judges it
    if ref.startswith("tranche/"):  # branch_model.py judges a roll-up; only this repository has tranches
        if (pull["head"]["repo"] or {}).get("full_name") == facts["repo"]:
            return [], []
        return [f"`tranche_fork_forbidden`: `{ref}` is not a branch of this repository; {way_in()}"], []
    for prefix, owners in AUTOMATION_AUTHORS.items():
        if ref.startswith(prefix):
            if pull["user"]["login"] in owners:
                return [], []
            return [f"`automation_head_forbidden`: `{prefix}` belongs to {', '.join(sorted(owners))}; {way_in()}"], []
    said = ""
    if ref.startswith(("issue/", "fix/")):
        urgent, said = urgent_fix(facts)
        if urgent:
            return [], [said]
    if ref.startswith("fix/"):
        if outside_author(facts):
            return [], []
        return [
            "`fix_branch_reserved`: `fix/<slug>` is for a contributor's fork, without write access to "
            f"this repository; {way_in()}{said}"
        ], []
    if not pr_facts.route_started():
        return [], []  # branch_model.py judges every other shape
    return [
        f"`tranche_route_only`: `{ref}` cannot target main; since {pr_facts.ROUTE_SINCE:%Y-%m-%d %H:%M %Z} "
        f"only finished tranches reach main, whatever the age of the branch; {way_in()}{said}"
    ], []


def group(repo: str, ref: str, head: str) -> list[int]:
    """Every pull request a merge of `head` brings to its base, or a refusal to guess."""
    match = QUEUE_REF_RE.match(ref)
    if not match:
        raise pr_facts.Unreadable(f"{ref!r} is not a merge queue ref")
    what = "the commits of the merge group"
    data = pr_facts.gh_object(what, f"repos/{repo}/compare/{match['base']}...{head}")
    commits = pr_facts.counted(what, data["commits"], data["total_commits"])
    numbers = []
    for row in commits:
        subject = row["commit"]["message"].split("\n", 1)[0].rstrip()
        number = SUBJECT_RE.search(subject)
        if not number:
            raise pr_facts.Unreadable(f"{what}: {row['sha'][:12]} names no pull request")
        numbers.append(int(number[1]))
    if not numbers or numbers[-1] != int(match["n"]):
        raise pr_facts.Unreadable(f"{what}: {numbers} does not end in #{match['n']}, which the ref names")
    return list(dict.fromkeys(numbers))


def annotate(level: str, text: str) -> None:
    # Body text is untrusted: escape it so it cannot start a command.
    safe = text.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
    print(f"::{level} title=pr-route::{safe}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--facts", metavar="PATH", help="the pr-facts/v1 file of pr_facts.py")
    parser.add_argument("--queue", action="store_true", help="judge every pull request of a merge group")
    for name in ("--repo", "--ref", "--head"):
        parser.add_argument(name, help="with --queue")
    args = parser.parse_args(argv)
    if bool(args.facts) == args.queue or (args.queue and not (args.repo and args.ref and args.head)):
        parser.error("pass --facts, or --queue with --repo, --ref and --head")
    rehearsal = args.queue and not pr_facts.route_started()
    worst = 0
    try:
        if args.queue:
            judged = [pr_facts.collect(args.repo, number) for number in group(args.repo, args.ref, args.head)]
        else:
            judged = [pr_facts.load(args.facts)]
        for facts in judged:
            pull = facts["pull_request"]
            name = f"PR #{pull['number']} (`{pull['head']['ref']}`)"
            gaps, notices = route(facts)
            for notice in notices:
                annotate("notice", f"{name}: {notice}")
            for gap in gaps:
                annotate("warning" if rehearsal else "error", f"{name}: {gap}")
            worst = max(worst, bool(gaps))
            if not gaps:
                print(f"pr-route: {name} may target {pull['base']['ref']}")
    except (pr_facts.Unreadable, ValueError, KeyError, TypeError, AttributeError) as error:
        annotate("warning" if rehearsal else "error", f"`pr_fact_unreadable`: {type(error).__name__}: {error}")
        worst = 2
    if rehearsal:
        print(f"pr-route: a rehearsal until {pr_facts.ROUTE_SINCE.isoformat()}; from then this ends with exit {worst}")
        return 0
    return worst


if __name__ == "__main__":
    sys.exit(main())
