#!/usr/bin/env python3
"""The delivery-link reconciliation — every unlinked closed unit and every merged PR gets a verdict.

WHY THIS FILE EXISTS
--------------------
`docs/plans/03-DELIVERY.md` § "The lane" says a unit closes through one PR carrying `Closes #N`.
The 2026-12-04 claim audit against `main@cb2b1528e` measured what the record actually holds: 65 of
608 closed `unit` issues had no `Closes`-linked PR, 14 merged PRs were red at `merge_commit_sha`
and 83 had no surviving run. A closed unit with no link and a merge with no verdict are silent
gaps: nothing in the record says whether the work was delivered, absorbed, duplicated or simply
lost. This script reads GitHub, classifies every such unit and every merged PR, and writes one
committed record — `docs/evidence/delivery-link-reconciliation.json` — that names the class and
the evidence for it. It changes no issue, label or PR.

THE UNIT CLASSIFICATION (closed `unit` issue with empty `closedByPullRequestsReferences`)
-----------------------------------------------------------------------------------------
The first matching rule wins; every class carries `evidence`, and `unknown` carries the
`searches` that found nothing:

- `adopted`   — `scripts/proof/adopted.json` pairs the unit with a merged PR (owner decision
                #869: a delivery that merged without an issue is recorded, never exempted).
- `duplicate` — the text names `duplicate of #N` / `closing as a duplicate`; a `NOT_PLANNED`
                state reason with no stronger signal is the same class (closed, not delivered).
- `supersede` — the text names `superseded by #N`, `superseded on main`, `superseded by owner
                decision` or `closed as superseded`.
- `already`   — the text states the work was `already delivered/fixed/merged/...` or that there
                is `no remaining work`.
- `reopen`    — the title records a reopen decision, or a closing comment opens with `Reopening`.
- `covered by`— the text says the work is `covered by` / `carried by` / `satisfied by` a named
                issue or PR.
- `record`    — the unit is itself a record (`record:` title, `<!-- record -->`, "closing with
                the record", "record unit"), or its closing comment names the delivery merge
                (a merged PR, a merge commit, a merge-queue run) or the live publication.
- `unknown`   — none of the above; `searches` names every lookup that ran.

THE MERGE VERDICT (merged PR → the `ci` workflow run at `merge_commit_sha`)
---------------------------------------------------------------------------
The merge commit of a squash merge is the squashed commit on main; the PR head SHA is never used.
The run is joined by exact `mergeCommit.oid == run.head_sha`:

- `green`  — a `ci` run exists at the merge commit and concluded `success`.
- `red`    — a `ci` run exists and concluded `failure`/`cancelled`; the failed or cancelled jobs
             are named. Class: `fixed-later` when a later green run at the same commit exists,
             else `superseded` when a later merge replaced it, else `unverifiable`.
- `missing`— no run has that head SHA; ALWAYS `unverifiable`, never green: the list endpoint
             exposes only the most recent runs and GitHub retains workflow runs 90 days.

CLI
---
    reconcile_delivery_links.py [--repo OWNER/NAME] [--out PATH] [--sha SHA]
                                [--audited-at ISO8601]
    reconcile_delivery_links.py --fixtures DIR      # offline: issues/pulls/runs/jobs/adopted
    reconcile_delivery_links.py --self-test

Exit 0 when the record is written (unknown classes are recorded, not failures), 2 unreadable
input. The record is deterministic: sorted by issue / PR number, 2-space JSON, trailing newline.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any, Callable

# `pr_contract.py` is import-safe (module constants and functions only; the CLI is behind
# `if __name__ == "__main__"`), so the link semantics are shared, never forked. The explicit
# sys.path entries keep the imports working under `python3 -I` in the fixture harness.
# `private_refs.py` is the repository's one redaction rule set for text that enters the public
# tree: an issue or PR title can name an estate host, and the record is committed in `docs/`.
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import pr_contract  # noqa: E402
import private_refs  # noqa: E402

CLOSES_RE = pr_contract.CLOSES_RE
SCHEMA = "conveyor-delivery-links/v1"
CI_WORKFLOW = "ci"
MISSING_REASON = "no run at the merge commit; GitHub retains workflow runs 90 days"
METHOD = (
    "graphql repository.issues(labels:[unit], states:[CLOSED]) and "
    "repository.pullRequests(baseRefName:main, states:[MERGED]); rest "
    "/actions/runs?branch=main&event=push keeping the `ci` workflow; exact join "
    "mergeCommit.oid == run.head_sha; jobs fetched only for a non-success run; classes from "
    "title/body/closing comments, GitHub stateReason and scripts/proof/adopted.json"
)

SEARCHES = [
    "GitHub closedByPullRequestsReferences(first:10): empty",
    "scripts/proof/adopted.json: issue-as-value lookup",
    "title/body/comments: duplicate of #N / closing as duplicate",
    "title/body/comments: superseded by #N / superseded on main / closed as superseded",
    "title/body/comments: already delivered/fixed/merged/landed/live / no remaining work",
    "title/body/comments: reopen decision",
    "title/body/comments: covered by / carried by / satisfied by #N",
    "title/body/comments: record markers, named delivery merge, live publication",
    "GitHub stateReason: NOT_PLANNED fallback",
]

DUPLICATE_RE = re.compile(r"\bduplicate\s+of\s+#(\d+)", re.IGNORECASE)
DUPLICATE_CLOSE_RE = re.compile(r"\bclosing as (?:a )?duplicate\b", re.IGNORECASE)
SUPERSEDE_RE = re.compile(r"\bsuperseded by\s+#(\d+)", re.IGNORECASE)
SUPERSEDE_CLOSE_RE = re.compile(
    r"\bsuperseded on main\b|\bsuperseded by owner decision\b|"
    r"\bclos(?:ed|ing) as superseded\b",
    re.IGNORECASE,
)
ALREADY_RE = re.compile(
    r"\balready (?:delivered|fixed|implemented|merged|landed|live|exists|done)\b"
    r"|\bno remaining work\b",
    re.IGNORECASE,
)
REOPEN_TITLE_RE = re.compile(r"\breopen", re.IGNORECASE)
REOPEN_START_RE = re.compile(r"^\s*reopen(?:ing|ed)?\b", re.IGNORECASE | re.MULTILINE)
# The number must sit next to the phrase: "covered by the self-test" in a problem statement is
# not a delivery record, and the issue numbers elsewhere in a long comment are unrelated.
COVERED_RE = re.compile(
    r"\b(?:covered by|carried by|satisfied by)\b[^.\n]{0,80}?#(\d+)", re.IGNORECASE
)
RECORD_TITLE_RE = re.compile(r"^\s*record\s*:", re.IGNORECASE)
RECORD_PHRASE_RE = re.compile(
    r"closing with the record|closes it with the record|as a record unit|is a record act|"
    r"the issue is the artefact|closed on evidence|closing on the run",
    re.IGNORECASE,
)
PUBLICATION_RE = re.compile(r"\bpublished\b", re.IGNORECASE)
CLOSURE_WORD_RE = re.compile(r"\bclos(?:ed|ing|es|ure)\b|\bcompleted?\b|\bdone\b", re.IGNORECASE)
ADOPTED_RE = re.compile(r"\badopted:\s*PR\s*#(\d+)", re.IGNORECASE)
MERGE_PR_RE = re.compile(
    r"\bPR\s*#(\d+)\b|(?:gitops-production|homepage|chat-bridge)\s*#(\d+)\b"
)
# A closing merge statement, not any prose that mentions a merge: "the bullet merged in PR #37"
# in a problem comment is history, not this unit's delivery record.
CLOSING_MERGE_RE = re.compile(
    r"\bmerged as\b|\bmerged to main\b|\bmerged and deployed\b|"
    r"\bMerged\b\*{0,2}\s*[:—–-]|\bMerged\.",
    re.IGNORECASE,
)
MERGE_COMMIT_RE = re.compile(r"\bmerge commit\s+`?([0-9a-f]{7,40})`?", re.IGNORECASE)
MERGED_AS_RE = re.compile(r"\bmerged as\s+`?([0-9a-f]{7,40})`?", re.IGNORECASE)
MERGE_QUEUE_RE = re.compile(r"\bmerge-queue run\s+(\d+)", re.IGNORECASE)
HASH_RE = re.compile(r"#(\d+)")
COMPLETION_MARKER = "<!-- completion -->"


# --------------------------------------------------------------------------- normalisers


def _nodes(data: Any, *keys: str) -> list:
    """The node list of a fixture file: a plain list, or an object under one of `keys`."""
    if isinstance(data, list):
        return data
    if isinstance(data, dict):
        for key in keys:
            value = data.get(key)
            if isinstance(value, list):
                return value
        for key in ("data", "repository"):
            if isinstance(data.get(key), dict):
                return _nodes(data[key], *keys)
    raise SystemExit(f"reconcile_delivery_links: unreadable fixture shape: {type(data).__name__}")


def normalise_issue(node: dict) -> dict:
    refs = node.get("closedByPullRequestsReferences", [])
    if isinstance(refs, dict):
        refs = refs.get("nodes") or []
    comments = node.get("comments", [])
    if isinstance(comments, dict):
        comments = comments.get("nodes") or []
    return {
        "number": int(node["number"]),
        "title": str(node.get("title") or ""),
        "state_reason": node.get("stateReason") or node.get("state_reason"),
        "closed_at": node.get("closedAt") or node.get("closed_at") or "",
        "body": str(node.get("body") or ""),
        "closing_refs": [ref for ref in refs if isinstance(ref, dict)],
        "comments": [
            {
                "body": str(comment.get("body") or ""),
                "created_at": comment.get("createdAt") or comment.get("created_at") or "",
            }
            for comment in comments
            if isinstance(comment, dict)
        ],
    }


def normalise_pull(node: dict) -> dict:
    merge_commit = node.get("mergeCommit") or node.get("merge_commit")
    if isinstance(merge_commit, dict):
        merge_commit = merge_commit.get("oid")
    return {
        "number": int(node["number"]),
        "title": str(node.get("title") or ""),
        "merged_at": node.get("mergedAt") or node.get("merged_at") or "",
        "merge_commit": merge_commit or "",
        "body": str(node.get("body") or ""),
        "head_ref": node.get("headRefName") or node.get("head_ref") or "",
    }


def normalise_run(node: dict) -> dict:
    return {
        "id": int(node["id"]),
        "head_sha": str(node.get("head_sha") or node.get("headSha") or ""),
        "conclusion": node.get("conclusion"),
        "name": str(node.get("name") or ""),
        "created_at": str(node.get("created_at") or node.get("createdAt") or ""),
        "html_url": str(node.get("html_url") or node.get("htmlUrl") or ""),
    }


def normalise_jobs(data: Any) -> list[dict]:
    jobs: list = []
    pages = data if isinstance(data, list) else [data]
    for page in pages:
        if isinstance(page, list):
            jobs.extend(page)
        elif isinstance(page, dict):
            if isinstance(page.get("jobs"), list):
                jobs.extend(page["jobs"])
            elif isinstance(page.get("name"), str):
                jobs.append(page)
    return [
        {"name": str(job.get("name") or ""), "conclusion": job.get("conclusion")}
        for job in jobs
        if isinstance(job, dict)
    ]


def load_adopted(path: Path) -> dict[int, dict]:
    """`{issue number: {pr, merged}}` from `scripts/proof/adopted.json` (empty when absent)."""
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}
    adopted = data.get("adopted") if isinstance(data, dict) else None
    if not isinstance(adopted, dict):
        return {}
    by_issue: dict[int, dict] = {}
    for pr, entry in adopted.items():
        if not isinstance(entry, dict) or entry.get("issue") is None:
            continue
        by_issue[int(entry["issue"])] = {"pr": int(pr), "merged": str(entry.get("merged") or "")}
    return by_issue


def load_fixtures(directory: Path) -> tuple[list, list, list, dict[int, list], dict[int, dict]]:
    def read(name: str) -> Any:
        try:
            return json.loads((directory / name).read_text(encoding="utf-8"))
        except OSError as error:
            raise SystemExit(f"reconcile_delivery_links: {directory / name}: {error}")
        except json.JSONDecodeError as error:
            raise SystemExit(f"reconcile_delivery_links: {directory / name}: {error}")

    issues = [normalise_issue(node) for node in _nodes(read("issues.json"), "issues", "nodes")]
    pulls = [normalise_pull(node) for node in _nodes(read("pulls.json"), "pull_requests", "nodes")]
    runs = [normalise_run(node) for node in _nodes(read("runs.json"), "workflow_runs", "runs")]
    raw_jobs = read("jobs.json")
    jobs: dict[int, list] = {}
    if isinstance(raw_jobs, dict):
        for run_id, value in raw_jobs.items():
            if not str(run_id).isdigit():
                continue
            jobs[int(run_id)] = normalise_jobs(value)
    adopted_path = directory / "adopted.json"
    adopted = load_adopted(adopted_path) if adopted_path.exists() else {}
    return issues, pulls, runs, jobs, adopted


# ------------------------------------------------------------------------------- live reads


def gh_json(args: list[str]) -> Any:
    result = subprocess.run(["gh", *args], capture_output=True, text=True, check=False)
    if result.returncode != 0:
        raise SystemExit(f"reconcile_delivery_links: gh {' '.join(args)}: {result.stderr.strip()}")
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise SystemExit(f"reconcile_delivery_links: gh {' '.join(args)}: {error}")


ISSUES_QUERY = """
query($owner:String!,$name:String!,$after:String){
  repository(owner:$owner,name:$name){
    issues(labels:["unit"],states:[CLOSED],first:100,after:$after){
      pageInfo{hasNextPage endCursor}
      nodes{
        number title stateReason closedAt body
        closedByPullRequestsReferences(first:10){nodes{number state title}}
        comments(last:20){nodes{body createdAt}}
      }
    }
  }
}
"""

PULLS_QUERY = """
query($owner:String!,$name:String!,$after:String){
  repository(owner:$owner,name:$name){
    pullRequests(baseRefName:"main",states:[MERGED],first:100,after:$after){
      pageInfo{hasNextPage endCursor}
      nodes{number title mergedAt mergeCommit{oid} body headRefName}
    }
  }
}
"""


def _paginate_graphql(repo: str, query: str, root_key: str) -> list[dict]:
    owner, _, name = repo.partition("/")
    nodes: list[dict] = []
    after: str | None = None
    for _ in range(100):
        args = ["api", "graphql", "-f", f"query={query}", "-F", f"owner={owner}", "-F", f"name={name}"]
        if after:
            args.extend(["-F", f"after={after}"])
        data = gh_json(args)
        try:
            connection = data["data"]["repository"][root_key]
        except (KeyError, TypeError):
            raise SystemExit(f"reconcile_delivery_links: unexpected graphql answer for {root_key}")
        nodes.extend(node for node in connection.get("nodes") or [] if isinstance(node, dict))
        page = connection.get("pageInfo") or {}
        if not page.get("hasNextPage"):
            return nodes
        after = page.get("endCursor")
        if not after:
            return nodes
    raise SystemExit(f"reconcile_delivery_links: pagination runaway on {root_key}")


def fetch_live(
    repo: str,
) -> tuple[list, list, list, dict[int, dict], Callable[[int], list[dict]]]:
    issues = [normalise_issue(node) for node in _paginate_graphql(repo, ISSUES_QUERY, "issues")]
    pulls = [normalise_pull(node) for node in _paginate_graphql(repo, PULLS_QUERY, "pullRequests")]
    pages = gh_json(
        [
            "api",
            f"repos/{repo}/actions/runs?branch=main&event=push&per_page=100",
            "--paginate",
            "--slurp",
        ]
    )
    runs = []
    for page in pages if isinstance(pages, list) else [pages]:
        if isinstance(page, dict):
            runs.extend(page.get("workflow_runs") or [])
    runs = [normalise_run(node) for node in runs if node.get("name") == CI_WORKFLOW]
    adopted_path = Path(__file__).resolve().parents[2] / "scripts" / "proof" / "adopted.json"
    adopted = load_adopted(adopted_path)

    jobs: dict[int, list] = {}

    def jobs_for(run_id: int) -> list[dict]:
        if run_id not in jobs:
            answered = gh_json(
                [
                    "api",
                    f"repos/{repo}/actions/runs/{run_id}/jobs",
                    "--paginate",
                    "--slurp",
                ]
            )
            jobs[run_id] = normalise_jobs(answered)
        return jobs[run_id]

    return issues, pulls, runs, adopted, jobs_for


# ------------------------------------------------------------------------------ classifiers


def _quote(text: str, match: re.Match[str], width: int = 90) -> str:
    start = max(0, match.start() - width // 2)
    end = min(len(text), match.end() + width // 2)
    return re.sub(r"\s+", " ", text[start:end]).strip()


def _first_number(text: str) -> int | None:
    match = HASH_RE.search(text)
    return int(match.group(1)) if match else None


def _near_number(text: str, match: re.Match[str], window: int = 140) -> int | None:
    """The issue a phrase names just after it — not any number elsewhere in the comment."""
    found = HASH_RE.search(text, match.end(), min(len(text), match.end() + window))
    return int(found.group(1)) if found else None


def _comment_texts(issue: dict) -> list[str]:
    return [comment["body"] for comment in issue["comments"] if comment["body"]]


def classify_unlinked_issue(issue: dict, adopted_by_issue: dict[int, dict]) -> tuple[str, list[str]]:
    """The class and its evidence for a closed unit with no closing pull-request reference.

    The issue body is the brief, so delivery evidence is read from the title and the closing
    comments: a baseline that mentions an archived v1 PR is history, not this unit's record.
    """
    number = issue["number"]
    title = issue["title"]
    body = issue["body"]
    comments = _comment_texts(issue)
    texts = [title, body, *comments]

    adopted = adopted_by_issue.get(number)
    if adopted:
        return "adopted", [
            f"scripts/proof/adopted.json pairs this unit with PR #{adopted['pr']}"
            + (f" (merged {adopted['merged']})" if adopted["merged"] else "")
        ]
    for text in texts:
        match = ADOPTED_RE.search(text)
        if match:
            return "adopted", [f"comment records the adopted PR #{match.group(1)}: {_quote(text, match)}"]

    for text in texts:
        match = DUPLICATE_RE.search(text)
        if match:
            return "duplicate", [
                f"text names #{match.group(1)} as the duplicate: {_quote(text, match)}"
            ]
        match = DUPLICATE_CLOSE_RE.search(text)
        if match:
            other = _first_number(text)
            return "duplicate", [
                "text closes as a duplicate" + (f" naming #{other}" if other else "")
                + f": {_quote(text, match)}"
            ]

    for text in texts:
        match = SUPERSEDE_RE.search(text)
        if match:
            return "supersede", [
                f"text names #{match.group(1)} as the replacement: {_quote(text, match)}"
            ]
        match = SUPERSEDE_CLOSE_RE.search(text)
        if match:
            other = _near_number(text, match)
            return "supersede", [
                "text closes as superseded" + (f" naming #{other}" if other else "")
                + f": {_quote(text, match)}"
            ]

    for text in [title, *comments]:
        match = ALREADY_RE.search(text)
        if match:
            other = _near_number(text, match)
            return "already", [
                "text states the work was already done" + (f" (names #{other})" if other else "")
                + f": {_quote(text, match)}"
            ]

    if REOPEN_TITLE_RE.search(title):
        return "reopen", [f"title records a reopen decision: {title[:120]}"]
    for text in comments:
        match = REOPEN_START_RE.search(text)
        if match:
            return "reopen", [f"closing comment opens with a reopen decision: {_quote(text, match)}"]

    for text in comments:
        match = COVERED_RE.search(text)
        if match:
            return "covered by", [
                f"text states the work is carried by #{match.group(1)}: {_quote(text, match)}"
            ]

    if RECORD_TITLE_RE.match(title):
        return "record", [f"title names a record unit: {title[:120]}"]
    marker_text = "\n".join(texts)
    for marker in ("<!-- record -->", "<!-- decision -->"):
        if marker in marker_text:
            return "record", [f"the issue carries the record marker {marker}"]
    for text in reversed(comments):
        match = PUBLICATION_RE.search(text)
        if match and CLOSURE_WORD_RE.search(text):
            return "record", [f"closing comment records the live publication: {_quote(text, match)}"]
        match = MERGE_QUEUE_RE.search(text)
        if match:
            return "record", [
                f"text names the delivery merge-queue run {match.group(1)}: {_quote(text, match)}"
            ]
        if CLOSING_MERGE_RE.search(text):
            match = MERGE_PR_RE.search(text)
            if match:
                other = match.group(1) or match.group(2)
                return "record", [f"text records the delivery merge: PR #{other}: {_quote(text, match)}"]
            match = MERGED_AS_RE.search(text) or MERGE_COMMIT_RE.search(text)
            if match:
                return "record", [f"text records the delivery merge commit {match.group(1)}"]
            return "record", ["the closing comment records the delivery merge"]
        for closes in CLOSES_RE.finditer(text):
            if int(closes.group(1)) == number:
                return "record", [
                    f"comment records a pull request's closing reference `Closes #{number}` "
                    f"(GitHub shows no linked PR): {_quote(text, closes)}"
                ]
        match = RECORD_PHRASE_RE.search(text)
        if match:
            return "record", [f"text marks the issue as the record: {_quote(text, match)}"]
        if COMPLETION_MARKER in text:
            return "record", ["a comment is the completion record (<!-- completion -->)"]

    if issue["state_reason"] == "NOT_PLANNED":
        return "duplicate", [
            "GitHub stateReason NOT_PLANNED: the unit was closed without a delivery link"
        ]
    return "unknown", []


def classify_merges(
    pulls: list[dict],
    runs: list[dict],
    jobs_for: Callable[[int], list[dict]],
) -> list[dict]:
    """One record entry per merged PR, joined to the `ci` run at its exact merge commit."""
    by_sha: dict[str, list[dict]] = {}
    for run in runs:
        by_sha.setdefault(run["head_sha"], []).append(run)
    ordered_pulls = sorted(pulls, key=lambda pull: pull["merged_at"] or "")

    entries = []
    for pull in sorted(pulls, key=lambda pull: pull["number"]):
        sha = pull["merge_commit"]
        entry = {
            "pr": pull["number"],
            "title": pull["title"],
            "merged_at": pull["merged_at"],
            "merge_commit": sha,
            "run": None,
            "verdict": "unverifiable",
            "class": "unverifiable",
            "failed_jobs": [],
            "reason": "",
        }
        if not sha:
            entry["reason"] = "the pull request carries no merge commit; no run can be joined"
            entries.append(entry)
            continue
        candidates = by_sha.get(sha) or []
        if not candidates:
            entry["verdict"] = "missing"
            entry["reason"] = MISSING_REASON
            entries.append(entry)
            continue

        red = sorted(
            (run for run in candidates if run["conclusion"] not in (None, "success")),
            key=lambda run: (run["created_at"], run["id"]),
        )
        in_progress = [run for run in candidates if run["conclusion"] is None]
        success = sorted(
            (run for run in candidates if run["conclusion"] == "success"),
            key=lambda run: (run["created_at"], run["id"]),
        )

        if red:
            run = red[0]
            failed = [
                job
                for job in jobs_for(run["id"])
                if job["conclusion"] not in ("success", "skipped", "neutral")
            ]
            failed.sort(key=lambda job: (job["name"], str(job["conclusion"])))
            entry["run"] = run["id"]
            entry["verdict"] = "red"
            entry["failed_jobs"] = failed
            later_green = [
                candidate
                for candidate in success
                if candidate["created_at"] > run["created_at"]
            ]
            if later_green:
                fix = later_green[0]
                entry["class"] = "fixed-later"
                entry["reason"] = (
                    f"fixed later: run {run['id']} concluded {run['conclusion']!r}; green run "
                    f"{fix['id']} at {fix['head_sha']} created {fix['created_at']}"
                )
            else:
                later = [
                    other
                    for other in ordered_pulls
                    if (other["merged_at"] or "") > (pull["merged_at"] or "")
                    and other["merge_commit"] != sha
                ]
                if later:
                    entry["class"] = "superseded"
                    entry["reason"] = (
                        f"superseded: run {run['id']} concluded {run['conclusion']!r}; a later "
                        f"merge replaced it: PR #{later[0]['number']} merged "
                        f"{later[0]['merged_at']} at {later[0]['merge_commit']}"
                    )
                else:
                    entry["class"] = "unverifiable"
                    entry["reason"] = (
                        f"run {run['id']} concluded {run['conclusion']!r}; no later green run "
                        "at the merge commit and no later merge at audit time"
                    )
            entries.append(entry)
            continue

        if success:
            run = success[0]
            entry["run"] = run["id"]
            entry["verdict"] = "green"
            entry["class"] = "verified"
            entries.append(entry)
            continue

        if in_progress:
            entry["run"] = in_progress[0]["id"]
            entry["reason"] = "the run at the merge commit had not completed at audit time"
            entries.append(entry)
            continue

        entry["reason"] = "the runs at the merge commit carry no usable conclusion"
        entries.append(entry)
    return entries


def build_record(
    issues: list[dict],
    pulls: list[dict],
    runs: list[dict],
    jobs_for: Callable[[int], list[dict]],
    adopted_by_issue: dict[int, dict],
    audited_sha: str,
    audited_at: str,
) -> dict:
    unlinked = []
    for issue in sorted(issues, key=lambda node: node["number"]):
        if issue["closing_refs"]:
            continue
        classification, evidence = classify_unlinked_issue(issue, adopted_by_issue)
        unlinked.append(
            {
                "issue": issue["number"],
                "title": issue["title"],
                "closed_at": issue["closed_at"],
                "state_reason": issue["state_reason"],
                "class": classification,
                "evidence": evidence,
                "searches": list(SEARCHES),
            }
        )

    merges = classify_merges(pulls, runs, jobs_for)
    green = sum(1 for entry in merges if entry["verdict"] == "green")
    red = sum(1 for entry in merges if entry["verdict"] == "red")
    return {
        "schema": SCHEMA,
        "audited_sha": audited_sha,
        "audited_at": audited_at,
        "method": METHOD,
        "summary": {
            "units_closed": len(issues),
            "units_unlinked": len(unlinked),
            "prs_merged": len(merges),
            "prs_green": green,
            "prs_red": red,
            "prs_unverifiable": len(merges) - green - red,
        },
        "unlinked_units": unlinked,
        "post_merge_runs": merges,
    }


def write_record(record: dict, path: Path) -> None:
    """Write the record through the repository's redaction rules (published text)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(private_refs.redact(record), indent=2) + "\n", encoding="utf-8"
    )


# --------------------------------------------------------------------------------- self-test


def _self_test() -> int:
    assert pr_contract.linked_issue("body\nCloses #42\n") == 42
    assert CLOSES_RE is pr_contract.CLOSES_RE

    def issue(number: int, title: str, body: str = "", **extra: Any) -> dict:
        node = {
            "number": number,
            "title": title,
            "body": body,
            "state_reason": extra.pop("state_reason", "COMPLETED"),
            "closed_at": "2026-12-04T00:00:00Z",
            "closing_refs": [],
            "comments": extra.pop("comments", []),
        }
        node.update(extra)
        return normalise_issue(node)

    cases = [
        (issue(1, "unit", comments=[{"body": "Closed as superseded by #9."}]), "supersede"),
        (issue(2, "unit", comments=[{"body": "Closing as a duplicate of #8."}]), "duplicate"),
        (issue(3, "unit", comments=[{"body": "Closing as already delivered."}]), "already"),
        (issue(4, "programme: reopen X"), "reopen"),
        (issue(5, "unit", comments=[{"body": "Carried and closed: satisfied by #6."}]), "covered by"),
        (issue(6, "record: T1 — one work package"), "record"),
        (issue(10, "unit", comments=[{"body": "PR #70 opened (Closes #10)."}]), "record"),
        (issue(7, "unit", state_reason="NOT_PLANNED"), "duplicate"),
        (issue(8, "unit"), "unknown"),
    ]
    for node, expected in cases:
        actual, evidence = classify_unlinked_issue(node, {})
        assert actual == expected, (node["number"], expected, actual)
        if expected == "unknown":
            assert evidence == [] and SEARCHES
        else:
            assert evidence, (node["number"], expected)
    adopted = {9: {"pr": 70, "merged": "abc1234"}}
    assert classify_unlinked_issue(issue(9, "unit"), adopted)[0] == "adopted"
    closes_evidence = classify_unlinked_issue(
        issue(10, "unit", comments=[{"body": "PR #70 opened (Closes #10)."}]), {}
    )[1]
    assert "Closes #10" in closes_evidence[0], closes_evidence

    runs = [
        {"id": 1, "head_sha": "a" * 40, "conclusion": "success", "name": "ci",
         "created_at": "2026-01-01T00:00:00Z", "html_url": ""},
        {"id": 2, "head_sha": "b" * 40, "conclusion": "failure", "name": "ci",
         "created_at": "2026-01-02T00:00:00Z", "html_url": ""},
    ]
    pulls = [
        {"number": 10, "title": "green", "merged_at": "2026-01-01T01:00:00Z",
         "merge_commit": "a" * 40, "body": "", "head_ref": ""},
        {"number": 11, "title": "red", "merged_at": "2026-01-02T01:00:00Z",
         "merge_commit": "b" * 40, "body": "", "head_ref": ""},
        {"number": 12, "title": "gone", "merged_at": "2026-01-03T01:00:00Z",
         "merge_commit": "c" * 40, "body": "", "head_ref": ""},
    ]
    jobs = {2: [{"name": "checks-shard (2)", "conclusion": "failure"}]}
    entries = {entry["pr"]: entry for entry in classify_merges(pulls, runs, lambda rid: jobs.get(rid, []))}
    assert entries[10]["verdict"] == "green", entries[10]
    assert entries[11]["verdict"] == "red", entries[11]
    assert entries[11]["failed_jobs"] == [{"name": "checks-shard (2)", "conclusion": "failure"}]
    assert entries[12]["verdict"] == "missing" and entries[12]["class"] == "unverifiable"
    assert entries[12]["reason"] == MISSING_REASON and entries[12]["run"] is None
    assert entries[12]["verdict"] != "green"

    record = build_record(
        [issue(20, "unit", comments=[{"body": "Superseded by #21."}])],
        pulls,
        runs,
        lambda rid: jobs.get(rid, []),
        {},
        "f" * 40,
        "2026-12-04T00:00:00Z",
    )
    assert list(record) == [
        "schema", "audited_sha", "audited_at", "method", "summary", "unlinked_units",
        "post_merge_runs",
    ]
    assert record["summary"] == {
        "units_closed": 1,
        "units_unlinked": 1,
        "prs_merged": 3,
        "prs_green": 1,
        "prs_red": 1,
        "prs_unverifiable": 1,
    }, record["summary"]
    assert [entry["pr"] for entry in record["post_merge_runs"]] == [10, 11, 12]
    assert [entry["issue"] for entry in record["unlinked_units"]] == [20]
    assert json.dumps(record, indent=2).endswith("}") and record["method"] == METHOD
    assert private_refs.redact(record) == record, "clean text must pass through unchanged"
    print("reconcile_delivery_links: self-test passed")
    return 0


# --------------------------------------------------------------------------------------- CLI


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default="nonagenticai/conveyor")
    parser.add_argument("--out", default="docs/evidence/delivery-link-reconciliation.json")
    parser.add_argument("--sha", help="the audited commit; defaults to git HEAD")
    parser.add_argument("--audited-at", help="ISO-8601 audit time; defaults to now (UTC)")
    parser.add_argument("--fixtures", metavar="DIR", help="read reduced issues/pulls/runs/jobs")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return _self_test()

    if args.fixtures:
        issues, pulls, runs, jobs, adopted = load_fixtures(Path(args.fixtures))

        def jobs_for(run_id: int) -> list[dict]:
            return jobs.get(run_id, [])
    else:
        issues, pulls, runs, adopted, jobs_for = fetch_live(args.repo)

    audited_sha = args.sha
    if not audited_sha:
        result = subprocess.run(
            ["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=False
        )
        audited_sha = result.stdout.strip() if result.returncode == 0 else ""
    audited_at = args.audited_at or dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    record = build_record(issues, pulls, runs, jobs_for, adopted, audited_sha, audited_at)
    write_record(record, Path(args.out))
    summary = record["summary"]
    print(
        "delivery links: "
        f"{summary['units_unlinked']}/{summary['units_closed']} closed units unlinked; "
        f"{summary['prs_green']} green, {summary['prs_red']} red, "
        f"{summary['prs_unverifiable']} unverifiable of {summary['prs_merged']} merged PRs"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
