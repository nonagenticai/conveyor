#!/usr/bin/env python3
"""The PR rules that only local hooks carried, read on the server (#4588).

A pull request opened through an MCP tool never meets the Bash `PreToolUse` hooks. The required
`pr-contract` job already reads docs-only diffs, the delivery contract, the branch target and the
work-package lineage, and `policy` reads the sign-off. This adds what was left:

  refused   `draft_pr`               a draft (block-pr-flags.py)
  refused   `unit_reference_missing` no `Closes #N` (block-unissued-pr.py); automation and
                                     roll-up heads are exempt
  notice    `fix/` head, no unit     the small-fix route of CONTRIBUTING.md needs no unit issue
  notice    unfinished subjects      `wip`/`fixup!` commits (block-unfinished-push.py); the queue
                                     squashes them and a repair would need a force push

  refused   a head that may not target `main`: see "Which branch may target main"

The local gate's stamp (block-ungated-pr.py) stays on the machine that ran it, so nothing here can
read it. What the gate proves is proven again by the required `checks` context.

WHICH BRANCH MAY TARGET MAIN
  tranche/<n>-<slug>   the roll-up of completed projects (branch_model.py judges it)
  issue/<n>-<slug>     while pr_facts.ROUTE_SINCE is None, any; then only a lane from before
                       it: GitHub recorded both the branch and issue <n> before it, and the pull
                       request closes <n>
  fix/<slug>           a small fix from outside: a person's fork, whose author GitHub says cannot
                       write to this repository
  issue/ or fix/       an urgent fix: `Urgent-fix: <reason>` in the pull request body, and the same
                       line in the body of an issue it closes. The issue keeps the record. The
                       exception waives the branch rule only; the issue's contract still applies.
  automation/, dependabot/   opened by the bot that owns the prefix

The cut-off uses GitHub's own records (pr_facts.py). Commit dates and claim comments are the
author's word. A recreated branch counts from its latest creation. An old branch cannot carry new
work, because its own issue must be old and be closed too.

  pr_admission.py --facts FACTS.json      the file pr_facts.py wrote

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
SMALL_FIX_HEAD = "fix/"
ISSUE_HEAD_RE = re.compile(r"^issue/(\d+)(?:-|$)")
URGENT_RE = re.compile(r"^[ \t]*Urgent-fix:[ \t]*(\S.*?)[ \t]*$", re.I | re.M)
MIN_REASON = 20
WRITERS = {"admin", "maintain", "write"}
URGENT_WAY = "an urgent fix states `Urgent-fix: <reason>` in the PR body and in the issue it closes"


def new_work() -> str:
    """The route a refusal points to: never one that is closed."""
    if pr_facts.ROUTE_SINCE is None:
        return f"use an `issue/<n>-<slug>` branch that closes its issue; {URGENT_WAY}"
    return (
        "new work is a commit on its `project/<KEY>` branch and reaches main through the "
        f"`tranche/<n>-<slug>` roll-up (docs/plans/03-DELIVERY.md); {URGENT_WAY}"
    )


# The subjects scripts/ci/push-check.sh refuses.
UNFINISHED_RE = re.compile(r"^(?:(?:wip|tmp|temp|partial|checkpoint)(?![A-Za-z0-9_])|fixup!|amend!)", re.I)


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


def legacy_gap(facts: dict, number: int) -> str | None:
    """Why this `issue/<number>-…` head is not a lane from before the cut-off."""
    if pr_facts.ROUTE_SINCE is None:
        return None
    limit = pr_facts.ROUTE_SINCE.strftime("%Y-%m-%dT%H:%MZ")
    created = facts["branch_created_at"]
    if pr_facts.when(created) >= pr_facts.ROUTE_SINCE:
        return f"GitHub recorded this branch on {created}, and `issue/` branches ended at {limit}"
    own = next((row for row in facts["closing_issues"] if row["number"] == number), None)
    if own is None:
        return f"the branch belongs to issue #{number}, which this PR does not close"
    if pr_facts.when(own["created_at"]) >= pr_facts.ROUTE_SINCE:
        return f"issue #{number} was opened on {own['created_at']}, after `issue/` branches ended at {limit}"
    return None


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
    """The one decision on which head branch may target `main`."""
    pull = facts["pull_request"]
    ref = pull["head"]["ref"]
    if pull["base"]["ref"] != pr_facts.DEFAULT_BRANCH:
        return [], []
    for prefix, owners in AUTOMATION_AUTHORS.items():
        if ref.startswith(prefix):
            if pull["user"]["login"] in owners:
                return [], []
            return [f"`automation_head_forbidden`: `{prefix}` belongs to {', '.join(sorted(owners))}; {new_work()}"], []
    issue_head = ISSUE_HEAD_RE.match(ref)
    if not issue_head and not ref.startswith(SMALL_FIX_HEAD):
        return [], []  # branch_model.py judges every other shape
    urgent, record = urgent_fix(facts)
    if urgent:
        return [], [record]
    if issue_head:
        gap = legacy_gap(facts, int(issue_head.group(1)))
        return ([f"`new_issue_branch`: {gap}; {new_work()}{record}"], []) if gap else ([], [])
    if outside_author(facts):
        return [], []
    return [
        "`fix_branch_reserved`: `fix/<slug>` is for a contributor's fork, without write access to this "
        f"repository; {new_work()}{record}"
    ], []


def exempt_head(ref: str) -> bool:
    """Heads that owe no unit issue. Each is held to its own proof: the owning bot (`route`), or the
    `Rolls-up:` marker that `pr_contract.py` reads. "batch" in a name proves nothing."""
    return ref.startswith((*AUTOMATION_AUTHORS, "project/", "tranche/"))


def admission(facts: dict) -> tuple[list[str], list[str]]:
    pr = facts["pull_request"]
    head_ref = pr["head"]["ref"]
    gaps, notices = route(facts)
    if pr["draft"]:
        gaps.append("`draft_pr`: open the PR ready for review, then re-run this job")
    if not facts["closing_issues"] and not exempt_head(head_ref):
        if head_ref.startswith(SMALL_FIX_HEAD):
            notices.append(
                "no unit issue: admitted as a small fix from a `fix/` branch (CONTRIBUTING.md); "
                "a change in behaviour needs a unit issue and `Closes #N`"
            )
        else:
            gaps.append("`unit_reference_missing`: the PR closes no unit issue; add `Closes #N`")
    for row in facts["commits"]:
        subject = str(row["commit"]["message"]).split("\n", 1)[0]
        if UNFINISHED_RE.match(subject):
            notices.append(f"unfinished commit subject on {str(row['sha'])[:12]}: {subject[:80]!r}")
    return gaps, notices


def annotate(level: str, text: str) -> None:
    # Commit subjects and body text are untrusted: escape them so they cannot start a command.
    safe = text.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
    print(f"::{level} title=pr-admission::{safe}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--facts", required=True, help="the pr-facts/v1 file of pr_facts.py")
    args = parser.parse_args(argv)
    try:
        gaps, notices = admission(pr_facts.load(args.facts))
    except (pr_facts.Unreadable, ValueError, KeyError, TypeError, AttributeError) as error:
        print(f"pr-admission: unreadable input: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    for notice in notices:
        annotate("notice", notice)
    for gap in gaps:
        annotate("error", gap)
    if gaps:
        return 1
    print("pr-admission: admitted")
    return 0


if __name__ == "__main__":
    sys.exit(main())
