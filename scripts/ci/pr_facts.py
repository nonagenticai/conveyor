#!/usr/bin/env python3
"""The live facts the `pr-contract` job judges, read once into one file (`pr-facts/v1`).

  pr_facts.py --repo OWNER/NAME --pr N --out FACTS.json

`pr_contract.py --facts` judges every issue the pull request closes; `pr_admission.py --facts`
decides whether its branch may target `main`. Both read this file and nothing else decides.

WHICH ISSUES A PULL REQUEST CLOSES. The union of three sources, because a merge closes them all:
  * GitHub's own `closingIssuesReferences` (the closing keywords it parsed, and sidebar links);
  * the closing keywords in the live body, for a body edited a moment ago and for a base other than
    `main`, where GitHub keeps no list;
  * the closing keywords in the commit messages: this repository squashes with COMMIT_MESSAGES, so
    they reach `main` and close the issue without any mention in the body.

WHAT AN AUTHOR CANNOT FAKE. `branch_created_at` is the latest `branch_creation` in GitHub's
repository activity log. Git's own author and commit dates are set by whoever commits, so they are
not read. `author_permission` is GitHub's answer for the PR author, not a label or a claim.

A fact that cannot be read, or a list GitHub cut short, is refused by name (exit 2). It is never
taken as "none".
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

SCHEMA = "pr-facts/v1"
DEFAULT_BRANCH = "main"
# Two rules, two dates, both compared with GitHub's own timestamps. Neither implies the other.
# Every closed issue is judged: a pull request opened before this date is refused only for its first
# issue. Set it to a moment after the merge that brings the rule, or work in flight turns red.
EVERY_ISSUE_SINCE = dt.datetime(2027, 1, 4, tzinfo=dt.timezone.utc)
# A new `issue/` branch may not target main: a branch and issue from before this date may finish.
# None: no date is set and `issue/` branches still reach main, because a batch has no other route
# there yet (a tranche roll-up needs a complete tranche, ADR 0044).
ROUTE_SINCE: dt.datetime | None = None
CLOSING_RE = re.compile(
    r"(?<![\w-])(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?):?\s+"
    r"(?:(?P<repo>[\w.-]+/[\w.-]+)?#(?P<number>\d+)"
    r"|https://github\.com/(?P<url_repo>[\w.-]+/[\w.-]+)/issues/(?P<url_number>\d+))\b",
    re.IGNORECASE,
)
# GitHub reads no closing keyword inside code or an HTML comment of a pull request body.
INERT_RE = re.compile(r"<!--.*?-->|^ {0,3}(`{3,}|~{3,}).*?^ {0,3}\1[^\n]*$|`[^`\n]+`", re.S | re.M)
CLOSING_QUERY = """query($owner:String!,$name:String!,$pr:Int!){repository(owner:$owner,name:$name){
pullRequest(number:$pr){closingIssuesReferences(first:100){totalCount
nodes{number repository{nameWithOwner}}}}}}"""


class Unreadable(Exception):
    """A fact GitHub did not give, or gave in part."""


def gh(what: str, *args: str) -> str:
    """One `gh api` read, retried: a flake must not refuse a pull request."""
    error = ""
    for attempt in range(3):
        if attempt:
            time.sleep(2)
        try:
            done = subprocess.run(["gh", "api", *args], capture_output=True, text=True, timeout=60)
        except (OSError, subprocess.SubprocessError) as problem:
            error = str(problem)
            continue
        if done.returncode == 0:
            return done.stdout
        error = done.stderr.strip()
    raise Unreadable(f"{what}: {error[-300:]}")


def gh_object(what: str, *args: str) -> dict:
    try:
        value = json.loads(gh(what, *args))
    except json.JSONDecodeError as error:
        raise Unreadable(f"{what}: {error}") from error
    if not isinstance(value, dict):
        raise Unreadable(f"{what}: not an object")
    return value


def gh_rows(what: str, *args: str) -> list[Any]:
    """Every page of a list, one JSON value per line."""
    try:
        return [json.loads(line) for line in gh(what, "--paginate", *args).splitlines() if line.strip()]
    except json.JSONDecodeError as error:
        raise Unreadable(f"{what}: {error}") from error


def counted(what: str, rows: list, total: Any) -> list:
    if not isinstance(total, int) or len(rows) != total:
        raise Unreadable(f"{what}: GitHub counts {total} and returned {len(rows)}")
    return rows


def when(value: str) -> dt.datetime:
    moment = dt.datetime.fromisoformat(value.replace("Z", "+00:00"))
    if moment.tzinfo is None:
        raise ValueError(f"no time zone in {value!r}")
    return moment


def live_text(body: str | None) -> str:
    """The body without comments and code, where neither a keyword nor a marker counts."""
    return INERT_RE.sub(" ", (body or "").replace("\r\n", "\n"))


def closing_keywords(text: str, repo: str) -> list[tuple[str, int]]:
    """Every `(repository, issue)` a closing keyword names, in order."""
    found = [
        (match["repo"] or match["url_repo"] or repo, int(match["number"] or match["url_number"]))
        for match in CLOSING_RE.finditer(text)
    ]
    return list(dict.fromkeys(found))


def body_keywords(body: str, repo: str) -> list[tuple[str, int]]:
    return closing_keywords(live_text(body), repo)


def github_closing(repo: str, pr: int) -> list[tuple[str, int]]:
    owner, name = repo.split("/", 1)
    what = "the issues GitHub links to this pull request"
    data = gh_object(what, "graphql", "-f", f"query={CLOSING_QUERY}", "-f", f"owner={owner}",
                     "-f", f"name={name}", "-F", f"pr={pr}")
    try:
        links = data["data"]["repository"]["pullRequest"]["closingIssuesReferences"]
        rows = [(row["repository"]["nameWithOwner"], row["number"]) for row in links["nodes"]]
        return counted(what, rows, links["totalCount"])
    except (KeyError, TypeError) as error:
        raise Unreadable(f"{what}: {type(error).__name__}: {error}") from error


def collect(repo: str, number: int) -> dict:
    api = f"repos/{repo}"
    pull = gh_object("the pull request", f"{api}/pulls/{number}")
    try:
        head, base = pull["head"], pull["base"]["ref"]
        head_ref, head_repo = head["ref"], (head["repo"] or {}).get("full_name")
        author = pull["user"]["login"]
        files_total, commits_total = pull["changed_files"], pull["commits"]
    except (KeyError, TypeError) as error:
        raise Unreadable(f"the pull request: {type(error).__name__}: {error}") from error
    files = counted("the changed files", gh_rows("the changed files", f"{api}/pulls/{number}/files?per_page=100",
                                                 "--jq", ".[].filename | tojson"), files_total)
    commits = counted("the commits", gh_rows("the commits", f"{api}/pulls/{number}/commits?per_page=100", "--jq",
                                             ".[] | {sha, commit: {message: .commit.message}} | tojson"), commits_total)

    named = body_keywords(pull.get("body") or "", repo) + github_closing(repo, number)
    for row in commits:
        named += closing_keywords(row["commit"]["message"], repo)
    issues, elsewhere = [], []
    for where, issue in dict.fromkeys((where.lower(), issue) for where, issue in named):
        if where != repo.lower():
            elsewhere.append(f"{where}#{issue}")
            continue
        row = gh_object(f"issue #{issue}, which this pull request closes", f"{api}/issues/{issue}")
        if "pull_request" not in row:  # a closing keyword does nothing to a pull request
            issues.append(row)

    facts = {
        "schema": SCHEMA, "repo": repo, "pull_request": pull, "changed_files": files,
        "commits": commits, "closing_issues": issues, "closing_elsewhere": elsewhere,
        "branch_created_at": None, "author_permission": None,
    }
    if ROUTE_SINCE and base == DEFAULT_BRANCH and head_ref.startswith("issue/"):
        if not head_repo:
            raise Unreadable("the head repository: it no longer exists")
        what = f"when GitHub recorded the creation of {head_ref}"
        created = gh_rows(what, "-X", "GET", f"repos/{head_repo}/activity", "-f", f"ref=refs/heads/{head_ref}",
                          "-f", "activity_type=branch_creation", "-F", "per_page=100",
                          "--jq", ".[].timestamp | tojson")
        if not created:
            raise Unreadable(f"{what}: no record")
        facts["branch_created_at"] = max(created)
    if base == DEFAULT_BRANCH and head_ref.startswith("fix/") and head_repo not in (None, repo):
        facts["author_permission"] = gh_object(
            f"the permission of {author}", f"{api}/collaborators/{author}/permission").get("permission")
    return facts


def load(path: str) -> dict:
    try:
        facts = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Unreadable(f"the facts file: {error}") from error
    if not isinstance(facts, dict) or facts.get("schema") != SCHEMA:
        raise Unreadable(f"the facts file is not `{SCHEMA}`")
    return facts


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", required=True, metavar="OWNER/NAME")
    parser.add_argument("--pr", required=True, type=int)
    parser.add_argument("--out", required=True, metavar="PATH")
    args = parser.parse_args(argv)
    try:
        facts = collect(args.repo, args.pr)
    except Unreadable as error:
        said = f"`pr_fact_unreadable`: {error}"
        # The text comes from GitHub: escape it so it cannot start a workflow command.
        print("::error title=pr-facts::" + said.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A"))
        return 2
    Path(args.out).write_text(json.dumps(facts), encoding="utf-8")
    closes = ", ".join(f"#{row['number']}" for row in facts["closing_issues"]) or "no issue"
    body = (facts["pull_request"].get("body") or "").encode()
    print(f"pr-facts: live body {hashlib.sha256(body).hexdigest()[:12]} ({len(body)} bytes) from PR #{args.pr}")
    print(f"pr-facts: PR #{args.pr} at {facts['pull_request']['head']['sha'][:12]} closes {closes}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
