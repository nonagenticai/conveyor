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
                       line in the body of an issue it closes. The issue keeps the record. The body also
                       has a `## Undo` section and a line `Urgent-review: <full head commit id> <link>`.
                       The link is a comment or review of its own on this pull request or its issue, with
                       these lines: `Urgent-review: agreed <the same id>`, `Reviewed-by: <agent role>,
                       session <id>` and `Checked: <what was checked>`. A push makes it void. It counts
                       from a person who may write to this repository and from the app of its sessions, and
                       from nobody else (`pr_facts.standing`). Who made the repair cannot agree to it: the body
                       says `Made-by: <agent role or name>, session <id>`, and neither that session nor the
                       person's account that opened the pull request counts. NOT CHECKED: whether the stated
                       sessions are true. Sessions share one login, so this script cannot know it. Such a fix also
                       waits for no project PR and no tranche or package that comes first; the rest of the
                       issue's contract still applies.
  issue/<n>-<slug>     once, for the work that `route_once.json` names, until the date in that file (`listed`)
  automation/, dependabot/   opened by the bot that owns the prefix
  publish/design-*     never: the console's old way to publish the design pack. publish-pack.yml publishes it
                       from main to `design-pack-live`, and the files of the pack are not kept on a branch

THE MERGE QUEUE. A pull request's own run may be days old, so its green says nothing about today. The
`checks` job runs `--queue` before the queue merges. The commit under test can contain more than one
entry, so every pull request between `main` and that commit is judged. Before
ROUTE_SINCE this is a rehearsal: it reads and reports the same, and refuses nothing.

Exit 0 admitted, 1 refused, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import pr_facts  # noqa: E402

AUTOMATION_AUTHORS = {
    "automation/": {"github-actions[bot]", "nonagenticai-ci-bot[bot]"},
    "dependabot/": {"dependabot[bot]"},
}
# The work that may still go straight to main, once. Only the pull request for `LIST_ISSUE` may change this file
# and use it: nobody puts their own work on the list.
LIST, LIST_ISSUE = "scripts/ci/route_once.json", 4626
REVIEWED_HEAD_RE = re.compile(r"^[ \t]*Reviewed-head:[ \t]*([0-9a-f]{40})[ \t]*$", re.M)
URGENT_RE = re.compile(r"^[ \t]*Urgent-fix:[ \t]*(\S.*?)[ \t]*$", re.I | re.M)
MIN_REASON = 20
URGENT_WAY = ("an urgent fix states `Urgent-fix: <reason>` in the PR body and in the issue it closes, with a `## Undo` "
              "section, `Made-by: <agent role or name>, session <id>` and `Urgent-review: <full head commit id> <link to the reviewer's comment>`")
UNDO_RE = re.compile(r"^#{2,4}[ \t]+Undo\b[^\n]*\n(?P<text>.*?)(?=^#{1,4}[ \t]|\Z)", re.I | re.M | re.S)
WHO = r":[ \t]*(?P<role>[^\s<,][^<,\n]*?)[ \t]*,[ \t]*session[ \t]+(?P<session>[A-Za-z0-9][\w.:-]{3,})[ \t]*$"
REVIEWED_BY_RE = re.compile(r"^[ \t]*Reviewed-by" + WHO, re.I | re.M)
MADE_BY_RE = re.compile(r"^[ \t]*Made-by" + WHO, re.I | re.M)
NO_SESSION = "none"  # a person who works without an agent
CHECKED_RE = re.compile(r"^[ \t]*Checked:[ \t]*(?P<what>[^\s<].*?)[ \t]*$", re.I | re.M)
NOT_INDEPENDENT = ("NOT checked: whether the reviewer is independent of the author beyond their accounts and the sessions "
                   "they state, because sessions share one login")
AGREED_RE = re.compile(r"^[ \t]*Urgent-review:[ \t]*agreed[ \t]+(?:at[ \t]+)?([0-9a-f]{40})[ \t]*$", re.I | re.M)
ISSUE_HEAD_RE = re.compile(r"^issue/(\d+)-.")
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


def urgent_text_gaps(body: str | None) -> list[str]:
    """What the text of an urgent fix lacks. The hook asks this too, before there is a pull request."""
    gaps = []
    # Commands stand in code, so only comments are taken out here.
    undo = UNDO_RE.search(re.sub(r"<!--.*?-->", "", (body or "").replace("\r\n", "\n"), flags=re.S))
    said = undo["text"].strip().strip("`").strip() if undo else ""
    if len(said) < MIN_REASON or said.startswith("<"):
        gaps.append("the body has no `## Undo` section that says how to take it back")
    if not MADE_BY_RE.search(pr_facts.live_text(body)):
        gaps.append("the body has no line `Made-by: <agent role or name>, session <id>` (`session none` for a person without an agent)")
    if not pr_facts.URGENT_REVIEW_RE.search(pr_facts.live_text(body)):
        gaps.append("the body has no line `Urgent-review: <full commit id> <link to the reviewer's comment>`")
    return gaps


def same_session(one: str, other: str) -> bool:
    """Whether two stated ids are one session: the short form of an id is its start."""
    one, other = one.lower(), other.lower()
    return NO_SESSION not in (one, other) and (one.startswith(other) or other.startswith(one))


def maker_gap(pull: dict, review: dict, who: re.Match) -> str | None:
    """Why the one who agreed is, or may be, the one who made the repair."""
    author, makers = pull["user"], [row["session"] for row in MADE_BY_RE.finditer(pr_facts.live_text(pull.get("body")))]
    if review["standing"] == "writer" and review["login"].lower() == author["login"].lower():
        return f"{review['login']} opened this PR and cannot agree to it as well"
    if NO_SESSION in map(str.lower, makers) and author["type"] != "User":
        return f"`Made-by:` names no session, and {author['login']} is not a person"
    if who["session"].lower() == NO_SESSION and review["standing"] != "writer":
        return f"{review['url']} names no session, and {review['login']} is not a person"
    if any(same_session(maker, who["session"]) for maker in makers):
        return f"session {who['session']} made this repair and cannot agree to it as well"
    return None


def urgent_repair(head: str, base: str, body: str | None, issue_body: str | None) -> int | None:
    """The issue that an `issue/<n>-` pull request to main repairs, when both state the same reason.

    This decides only which pull requests are compared with each other. Whether the repair may merge is
    `urgent_fix`, in the run of that pull request itself.
    """
    named = ISSUE_HEAD_RE.match(head or "")
    reason = urgent_reason(body)
    if named is None or base != pr_facts.DEFAULT_BRANCH or reason is None or reason != urgent_reason(issue_body):
        return None
    number = int(named[1])
    return number if (pr_facts.REPO, number) in pr_facts.body_keywords(body or "", pr_facts.REPO) else None


def urgent_fix(facts: dict) -> tuple[bool, str]:
    """Whether the exception holds, and the record or what it still lacks."""
    pull = facts["pull_request"]
    reason = urgent_reason(pull.get("body"))
    if (reason is None or pull["base"]["ref"] != pr_facts.DEFAULT_BRANCH
            or not pull["head"]["ref"].startswith(("issue/", "fix/"))):
        return False, ""
    issue = next((row for row in facts["closing_issues"] if urgent_reason(row.get("body")) == reason), None)
    if issue is None:
        return False, "; `Urgent-fix:` is stated, but no issue this PR closes carries the same line"
    gaps = urgent_text_gaps(pull.get("body"))
    sha, review = pull["head"]["sha"], facts.get("urgent_review")
    named = pr_facts.URGENT_REVIEW_RE.search(pr_facts.live_text(pull.get("body")))
    if named and named["sha"] != sha:
        gaps.append(f"`Urgent-review:` names {named['sha'][:12]}, which is not the current head {sha}: a push makes a review void")
    elif named and not review:
        gaps.append("the comment that `Urgent-review:` names is not in this repository")
    elif named:
        text = pr_facts.live_text(review["text"])
        agreed = sha in AGREED_RE.findall(text) and (review["state"], review["commit"]) in (
            (None, None), ("COMMENTED", sha), ("APPROVED", sha))
        who, checked = REVIEWED_BY_RE.search(text), CHECKED_RE.search(text)
        if review["number"] not in {pull["number"], *(row["number"] for row in facts["closing_issues"])}:
            gaps.append(f"the reviewer's comment belongs to #{review['number']}, not to this PR or an issue it closes")
        elif review["standing"] == "automation":
            gaps.append(f"{review['login']}, who agreed, is an automation account, and it is not the app of this repository's sessions")
        elif review["standing"] not in ("writer", "session"):
            gaps.append(f"{review['login']}, who agreed, is an account from outside this repository")
        elif not agreed:
            gaps.append(f"{review['url']} does not say `Urgent-review: agreed {sha}`")
        elif not who:
            gaps.append(f"{review['url']} does not say who reviewed: `Reviewed-by: <agent role>, session <id>`")
        elif not checked or len(checked["what"]) < MIN_REASON:
            gaps.append(f"{review['url']} does not say what was checked: `Checked: <what was checked>`")
        elif same := maker_gap(pull, review, who):
            gaps.append(same)
    if gaps:
        return False, "; `Urgent-fix:` is stated, but " + "; ".join(gaps) + f". {NOT_INDEPENDENT}"
    return True, (
        f"urgent fix by {pull['user']['login']} for issue #{issue['number']}: {reason}; {review['login']} wrote that {who['role']}, "
        f"session {who['session']}, agreed at {sha} ({review['url']}) and checked: {checked['what']}; {NOT_INDEPENDENT}; "
        "NOT checked: that it solves one problem; the undo is in the PR; waived: the branch rule, one PR per project, "
        "and the order of the tranches and packages")


def outside_author(facts: dict) -> bool:
    """A person's fork whose author cannot write here; a bot or a session's account is neither."""
    pull = facts["pull_request"]
    source = (pull["head"]["repo"] or {}).get("full_name")
    permission = facts["author_permission"]
    return (
        source is not None and source != facts["repo"]
        and pull["user"]["type"] == "User"
        and isinstance(permission, str) and permission not in pr_facts.WRITERS
    )


def read_list() -> dict:
    """`route_once.json`; no entries when the file is gone."""
    file = Path(__file__).resolve().with_name(Path(LIST).name)
    data = json.loads(file.read_text(encoding="utf-8")) if file.exists() else {"schema": "route-once/v1", "entries": []}
    if data["schema"] != "route-once/v1":
        raise ValueError(f"{LIST} is not `route-once/v1`")
    return data


def list_entry(ref: str | None) -> dict | None:
    """The entry that names the issue of an `issue/<n>-` branch."""
    named = ISSUE_HEAD_RE.match(ref or "")
    return next((row for row in read_list()["entries"] if named and int(named[1]) in row["issues"]), None)


def list_ended() -> bool:
    return pr_facts.dt.datetime.now(pr_facts.dt.timezone.utc) >= pr_facts.when(read_list()["until"])


def on_list(ref: str | None, base: str | None, body: str | None) -> dict | None:
    """The entry of a pull request to main that closes exactly the issues of its entry, before the list ends.

    Such a pull request is not its project's one pull request, and does not wait for it. This decides only which
    pull requests are compared with each other (the hook and `pr_contract.py`); whether it may merge is `listed`.
    """
    entry = list_entry(ref)
    if entry is None or not entry["ruling"] or base != pr_facts.DEFAULT_BRANCH or list_ended():
        return None
    closes = set(pr_facts.body_keywords(body or "", pr_facts.REPO))
    return entry if closes == {(pr_facts.REPO, number) for number in entry["issues"]} else None


def listed(facts: dict) -> tuple[dict | None, str]:
    """The entry of `route_once.json` that admits this pull request, or why its entry does not.

    An entry names issues. The pull request closes exactly those, from a branch of this repository named after one
    of them, so the entry survives a push. It ends when its work lands: the merge closes the issues, and GitHub
    marks an issue that is opened again. The carrier entry (#4626) is the exception: it is the list's own amend
    mechanism, so the landing of its issue does not spend it and a reviewed pull request may still correct or
    extend the list until `until`. The body names the reviewed head and the reviewer, so a push needs a new
    review. That the review took place, and the other conditions, are not checked: they are printed.
    """
    pull = facts["pull_request"]
    entry = list_entry(pull["head"]["ref"])
    if entry is None:
        return None, ""
    closes = {row["number"]: row for row in facts["closing_issues"]}
    body, sha = pr_facts.live_text(pull.get("body")), pull["head"]["sha"]
    gap = None
    if not entry["ruling"]:
        gap = "the owner has not decided on it yet"
    elif list_ended():
        gap = f"the list ended at {read_list()['until']}"
    elif (pull["head"]["repo"] or {}).get("full_name") != facts["repo"]:
        gap = "the branch is not in this repository"
    elif LIST in facts["changed_files"] and entry["issues"] != [LIST_ISSUE]:
        gap = "this pull request changes the list itself"
    elif set(closes) != set(entry["issues"]) or facts["closing_elsewhere"]:
        gap = "it must close exactly " + " and ".join(f"#{number}" for number in entry["issues"])
    # The carrier entry is the list's own amend mechanism: the landing of its issue does not spend it, so a
    # reviewed pull request may still correct or extend the list until `until`. Every other entry ends there.
    elif entry["issues"] != [LIST_ISSUE] and any(
            row.get("state") != "open" or row.get("state_reason") is not None for row in closes.values()):
        gap = "its issue was closed before, so the entry is used up"
    elif REVIEWED_HEAD_RE.findall(body) != [sha] or not REVIEWED_BY_RE.search(body):
        gap = (f"the body does not say once `Reviewed-head: {sha}` (the current head; a push needs a new review) "
               "and `Reviewed-by: <agent role>, session <id>`")
    return (None, f"; `{LIST}` names this work, but {gap}") if gap else (entry, "")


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
    if ref.startswith("publish/design-"):
        return [
            f"`publish_branch_retired`: `{ref}` is the console's old way to publish the design pack (`publish.design`). The pack is a "
            "build output: publish-pack.yml publishes it from main to `design-pack-live`, and git ignores its files. Close this PR and "
            "run publish-pack.yml"
        ], []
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
    entry, why = listed(facts)
    if entry:
        return [], [f"on the one-time list: {entry['what']}; {entry['ruling']}; waived: the branch rule and one PR per project; NOT checked here: {entry['conditions']}"]
    said += why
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
