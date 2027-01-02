#!/usr/bin/env python3
"""The PR rules that only local hooks carried, read on the server (#4588).

A pull request opened through an MCP tool never meets the Bash `PreToolUse` hooks. The required
`pr-contract` job already reads docs-only diffs, the delivery contract, the branch target and the
work-package lineage, and `policy` reads the sign-off. This adds what was left:

  refused   `draft_pr`               a draft (block-pr-flags.py)
  refused   `unit_reference_missing` no `Closes #N` (block-unissued-pr.py); automation heads and
                                     `project/` and `tranche/` roll-ups are exempt, and so is
                                     `sync/<n>-main` into its own tranche
  notice    `fix/` head, no unit     the small-fix route of CONTRIBUTING.md needs no unit issue
  notice    unfinished subjects      `wip`/`fixup!` commits (block-unfinished-push.py); the queue
                                     squashes them and a repair would need a force push

The local gate's stamp (block-ungated-pr.py) stays on the machine that ran it, so nothing here can
read it. What the gate proves is proven again by the required `checks` context.

  pr_admission.py --pr PR.json --commits COMMITS.json

PR.json and COMMITS.json are GitHub's own objects. Exit 0 admitted, 1 refused, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import branch_model  # noqa: E402
import pr_contract  # noqa: E402

AUTOMATION_HEADS = ("automation/", "dependabot/")
ROLL_UP_HEADS = ("project/", "tranche/")
SMALL_FIX_HEAD = "fix/"
# The subjects scripts/ci/push-check.sh refuses.
UNFINISHED_RE = re.compile(r"^(?:(?:wip|tmp|temp|partial|checkpoint)(?![A-Za-z0-9_])|fixup!|amend!)", re.I)


def exempt_head(ref: str) -> bool:
    return ref.startswith(AUTOMATION_HEADS + ROLL_UP_HEADS)


def admission(pr: dict, commits: list) -> tuple[list[str], list[str]]:
    body, head_ref = pr.get("body") or "", pr["head"]["ref"]
    gaps, notices = [], []
    if pr["draft"]:
        gaps.append("`draft_pr`: open the PR ready for review, then re-run this job")
    synced = branch_model.is_sync(head_ref, pr["base"]["ref"])
    if pr_contract.linked_issue(body) is None and not exempt_head(head_ref) and not synced:
        if head_ref.startswith(SMALL_FIX_HEAD):
            notices.append(
                "no unit issue: admitted as a small fix from a `fix/` branch (CONTRIBUTING.md); "
                "a change in behaviour needs a unit issue and `Closes #N`"
            )
        else:
            gaps.append("`unit_reference_missing`: the body names no unit issue; add `Closes #N`")
    for row in commits:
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
    parser.add_argument("--pr", required=True, help="the live pull request object")
    parser.add_argument("--commits", required=True, help="the pull request's commit objects")
    args = parser.parse_args(argv)
    try:
        pr = json.loads(Path(args.pr).read_text(encoding="utf-8"))
        commits = json.loads(Path(args.commits).read_text(encoding="utf-8"))
        gaps, notices = admission(pr, commits)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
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
