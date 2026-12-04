#!/usr/bin/env python3
"""The delivery-link reconciliation — every unlinked closed unit and every merged PR gets a verdict.

WHY THIS FILE EXISTS
--------------------
`docs/plans/03-DELIVERY.md` § "The lane" says a unit closes through one PR carrying `Closes #N`.
The 2026-12-04 claim audit against `main@cb2b1528e` measured what the record actually holds: 65 of
608 closed `unit` issues had no `Closes`-linked PR, 14 merged PRs were red at `merge_commit_sha`
and 83 were reported with no surviving run. Most of those 83 were not lost: the runs-list endpoint
is a window over the newest runs, and the runs simply sat outside it. A closed unit with no link
and a merge with no verdict are silent gaps: nothing in the record says whether the work was
delivered, absorbed, duplicated or simply lost. This script reads GitHub, classifies every such
unit and every merged PR, and writes one committed record —
`docs/evidence/delivery-link-reconciliation.json` — that names the class and the evidence for it.
It changes no issue, label or PR.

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
The run is joined by exact `mergeCommit.oid == run.head_sha`. The branch runs list is only a
window over the newest runs (the endpoint exposes at most 1,000), so every merge with no candidate
run from the list sweep is queried exactly:
`/actions/runs?head_sha=<merge_sha>` over ALL events, keeping the `ci` workflow. A merge-queue
merge carries its `ci` run with `event=merge_group` at the same merge-commit sha, so a push-only
query reports a run that exists as missing. When several `ci` runs share the merge-commit sha the
selection order is deterministic: the earliest successful run, else the earliest failed run, else
the earliest cancelled run, else the earliest in-progress run.

- `green`     — a `ci` run at the merge commit concluded `success`.
- `red`       — a `ci` run at the merge commit concluded `failure`, `timed_out` or
                `startup_failure`; `failed_jobs` names the non-success jobs (jobs are fetched only
                here). Class `fixed-later` when a later green `ci` run on main exists — its id and
                sha are the evidence that the pipeline recovered, not proof the failed job itself
                was fixed — else `unverifiable` with the reason that no later green run evidences
                a recovery. A `cancelled` run is NEVER red.
- `superseded`— the only runs at the merge commit concluded `cancelled`: the push was superseded
                by the next main push, not failed. The reason names the later `ci` run (id + sha)
                that superseded it; `failed_jobs` is empty.
- `missing`   — the all-events exact head_sha query returned no `ci` run. ALWAYS class
                `unverifiable`, never green; the reason states the exact all-events query and
                GitHub's retention limit — never a statement about the runs-list window.
- `unverifiable` — a run exists at the merge commit but had no conclusion at audit time.

Every entry with a joined run records `run_event`: the GitHub event that produced it (`push`,
`merge_group`, ...), so the evidence names how the run came to exist.

`method` reports how many exact head_sha lookups ran.

CLI
---
    reconcile_delivery_links.py [--repo OWNER/NAME] [--out PATH] [--sha SHA]
                                [--audited-at ISO8601]
    reconcile_delivery_links.py --fixtures DIR      # issues/pulls/runs/runs_by_sha/jobs/adopted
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
import time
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
# A failed push run: `cancelled` is not a failure — it is the concurrency group superseding the
# push when the next one arrives (see `superseded`).
RED_CONCLUSIONS = ("failure", "timed_out", "startup_failure")
METHOD_TEMPLATE = (
    "graphql repository.issues(labels:[unit], states:[CLOSED]) and "
    "repository.pullRequests(baseRefName:main, states:[MERGED]); rest "
    "/actions/runs?branch=main&event=push keeping the `ci` workflow; exact join "
    "mergeCommit.oid == run.head_sha; an exact /actions/runs?head_sha=<merge_sha> lookup over "
    "ALL events for every merge with no candidate run from the list sweep "
    "({exact_lookups} exact lookups); the joined run's event is recorded as run_event; jobs "
    "fetched only for a failure/timed_out/startup_failure run; a run concluded `cancelled` is a "
    "superseded main push, never red; classes from title/body/closing comments, GitHub "
    "stateReason and scripts/proof/adopted.json"
)


def missing_reason(sha: str) -> str:
    """The all-events exact-query reason: an observed absence, never a list-window statement."""
    return (
        f"no ci run exists for merge commit {sha} "
        "(queried by head_sha, all events); GitHub retains workflow runs 90 days"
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
        "event": str(node.get("event") or ""),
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


def _ci_runs(nodes: Any) -> list[dict]:
    """Normalised `ci` runs from a fixture value: a list, or an object under its runs key."""
    if isinstance(nodes, list):
        values = nodes
    elif isinstance(nodes, dict):
        values = nodes.get("workflow_runs") or nodes.get("runs") or []
    else:
        values = []
    return [
        normalise_run(node)
        for node in values
        if isinstance(node, dict) and node.get("name") == CI_WORKFLOW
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


def load_fixtures(
    directory: Path,
) -> tuple[list, list, list, dict[int, list], dict[int, dict], Callable[[str], list[dict]]]:
    def read(name: str) -> Any:
        try:
            return json.loads((directory / name).read_text(encoding="utf-8"))
        except OSError as error:
            raise SystemExit(f"reconcile_delivery_links: {directory / name}: {error}")
        except json.JSONDecodeError as error:
            raise SystemExit(f"reconcile_delivery_links: {directory / name}: {error}")

    issues = [normalise_issue(node) for node in _nodes(read("issues.json"), "issues", "nodes")]
    pulls = [normalise_pull(node) for node in _nodes(read("pulls.json"), "pull_requests", "nodes")]
    # The same `ci` filter the live list sweep applies: a fixture run that is not the `ci`
    # workflow is not joinable evidence, exactly as on the live path.
    runs = _ci_runs(_nodes(read("runs.json"), "workflow_runs", "runs"))
    raw_jobs = read("jobs.json")
    jobs: dict[int, list] = {}
    if isinstance(raw_jobs, dict):
        for run_id, value in raw_jobs.items():
            if not str(run_id).isdigit():
                continue
            jobs[int(run_id)] = normalise_jobs(value)
    adopted_path = directory / "adopted.json"
    adopted = load_adopted(adopted_path) if adopted_path.exists() else {}

    # The exact head_sha lookup for merges the runs list window does not reach, as an offline
    # fixture: {"<merge sha>": {"workflow_runs": [...]}} (a plain run list is accepted too).
    runs_by_sha: dict[str, list[dict]] = {}
    if (directory / "runs_by_sha.json").exists():
        raw_by_sha = read("runs_by_sha.json")
        if isinstance(raw_by_sha, dict) and isinstance(raw_by_sha.get("runs_by_sha"), dict):
            raw_by_sha = raw_by_sha["runs_by_sha"]
        if not isinstance(raw_by_sha, dict):
            raise SystemExit(
                f"reconcile_delivery_links: {directory / 'runs_by_sha.json'}: expected an object "
                "keyed by merge commit"
            )
        for sha, value in raw_by_sha.items():
            runs_by_sha[str(sha)] = _ci_runs(value)

    def runs_for_sha(sha: str) -> list[dict]:
        return list(runs_by_sha.get(sha, []))

    return issues, pulls, runs, jobs, adopted, runs_for_sha


# ------------------------------------------------------------------------------- live reads


def gh_json(args: list[str]) -> Any:
    """Run `gh api` and parse JSON; retry a transient server error (the live sweep is ~500 calls).

    A 502 on one endpoint aborts the whole audit, so the retry budget is five attempts with a
    growing pause: measured 2026-12-04, a `runs/{id}/jobs` call returned 502 three times in a row.
    """
    result = None
    for attempt in range(1, 6):
        result = subprocess.run(["gh", *args], capture_output=True, text=True, check=False)
        if result.returncode == 0:
            break
        transient = re.search(
            r"HTTP 5\d\d|Server Error|timed out|connection reset", result.stderr, re.IGNORECASE
        )
        if attempt < 5 and transient:
            time.sleep(min(2 * attempt, 10))
            continue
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
) -> tuple[
    list,
    list,
    list,
    dict[int, dict],
    Callable[[int], list[dict]],
    Callable[[str], list[dict]],
]:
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

    def runs_for_sha(sha: str) -> list[dict]:
        """The exact lookup for a merge commit the runs-list window does not expose.

        All events, never `event=push`: a merge-queue merge carries its `ci` run with
        `event=merge_group` at the same merge-commit sha, and that run is the evidence.
        """
        answered = gh_json(
            [
                "api",
                f"repos/{repo}/actions/runs?head_sha={sha}&per_page=100",
                "--paginate",
                "--slurp",
            ]
        )
        found: list = []
        for page in answered if isinstance(answered, list) else [answered]:
            if isinstance(page, dict):
                found.extend(page.get("workflow_runs") or [])
        return [
            normalise_run(node)
            for node in found
            if isinstance(node, dict) and node.get("name") == CI_WORKFLOW
        ]

    return issues, pulls, runs, adopted, jobs_for, runs_for_sha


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


class ExactRunLookup:
    """The exact `/actions/runs?head_sha=` query, cached by merge commit and counted.

    The count is what `method` reports: a merge with a candidate run from the list sweep costs
    nothing, every other merge costs exactly one query here.
    """

    def __init__(self, fetch: Callable[[str], list[dict]]):
        self._fetch = fetch
        self._cache: dict[str, list[dict]] = {}
        self.queries = 0

    def __call__(self, sha: str) -> list[dict]:
        if sha not in self._cache:
            self.queries += 1
            self._cache[sha] = self._fetch(sha)
        return self._cache[sha]


def _run_order(run: dict) -> tuple[str, int]:
    return (str(run["created_at"]), int(run["id"]))


def classify_merges(
    pulls: list[dict],
    runs: list[dict],
    jobs_for: Callable[[int], list[dict]],
    runs_for_sha: Callable[[str], list[dict]],
) -> list[dict]:
    """One record entry per merged PR, joined to the `ci` run at its exact merge commit.

    `runs` is the branch list sweep (a window over the newest runs); `runs_for_sha` is the exact
    head_sha lookup over ALL events used for a merge the window does not reach. `cancelled` is
    never red: it is a push superseded by the next main push.

    Selection when several `ci` runs share the merge-commit sha, deterministic and stated here:
    the POST-MERGE `push` run decides the verdict whenever one exists — a push failure is a red
    merge even when a `merge_group` run at the same sha passed before the merge. Only a sha with
    no push run falls back to its other-event runs (a merge-queue merge can carry only a
    `merge_group` run). Within the chosen group: the EARLIEST successful run; otherwise the
    EARLIEST failed run; otherwise the earliest cancelled run; otherwise the earliest in-progress
    run. Each group is ordered by `(created_at, id)`.
    """
    by_sha: dict[str, list[dict]] = {}
    for run in runs:
        by_sha.setdefault(run["head_sha"], []).append(run)
    ordered_runs = sorted(runs, key=_run_order)
    ordered_pulls = sorted(pulls, key=lambda pull: pull["merged_at"] or "")

    def later_superseding_run(run: dict, pull: dict) -> dict | None:
        """The next main push after a cancelled run: from the window, else the next merge exactly."""
        for candidate in ordered_runs:
            if candidate["head_sha"] == run["head_sha"]:
                continue
            if _run_order(candidate) > _run_order(run):
                return candidate
        # The window does not reach the next push either (the cancelled run itself came from the
        # exact lookup). The next merged PR on main is a later push; ask for its run exactly.
        later_pull = next(
            (
                other
                for other in ordered_pulls
                if (other["merged_at"] or "") > (pull["merged_at"] or "")
                and other["merge_commit"]
                and other["merge_commit"] != run["head_sha"]
            ),
            None,
        )
        if later_pull is None:
            return None
        candidates = by_sha.get(later_pull["merge_commit"]) or runs_for_sha(
            later_pull["merge_commit"]
        )
        for candidate in sorted(candidates, key=_run_order):
            if _run_order(candidate) > _run_order(run):
                return candidate
        return None

    entries = []
    for pull in sorted(pulls, key=lambda pull: pull["number"]):
        sha = pull["merge_commit"]
        entry = {
            "pr": pull["number"],
            "title": pull["title"],
            "merged_at": pull["merged_at"],
            "merge_commit": sha,
            "run": None,
            "run_event": None,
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
            candidates = runs_for_sha(sha)
        if not candidates:
            entry["verdict"] = "missing"
            entry["reason"] = missing_reason(sha)
            entries.append(entry)
            continue

        # The post-merge run is the delivery evidence: a `push` run at the sha decides whenever
        # one exists, even if a `merge_group` run at the same sha passed before the merge (a push
        # failure is a red merge). Only a sha with no push run falls back to its other-event run.
        # Within the chosen group: success, then the earliest failure, then the earliest
        # cancellation, then an in-progress run; each ordered by (created_at, id).
        push_runs = [run for run in candidates if run["event"] == "push"]
        selected = push_runs or candidates
        success = sorted(
            (run for run in selected if run["conclusion"] == "success"),
            key=_run_order,
        )
        failed = sorted(
            (run for run in selected if run["conclusion"] in RED_CONCLUSIONS),
            key=_run_order,
        )
        cancelled = sorted(
            (run for run in selected if run["conclusion"] == "cancelled"),
            key=_run_order,
        )
        in_progress = sorted(
            (run for run in selected if run["conclusion"] is None),
            key=_run_order,
        )

        if success:
            run = success[0]
            entry["run"] = run["id"]
            entry["run_event"] = run["event"]
            entry["verdict"] = "green"
            entry["class"] = "verified"
            entries.append(entry)
            continue

        if failed:
            run = failed[0]
            failed_jobs = [
                job
                for job in jobs_for(run["id"])
                if job["conclusion"] not in ("success", "skipped", "neutral")
            ]
            failed_jobs.sort(key=lambda job: (job["name"], str(job["conclusion"])))
            entry["run"] = run["id"]
            entry["run_event"] = run["event"]
            entry["verdict"] = "red"
            entry["failed_jobs"] = failed_jobs
            later_green = next(
                (
                    candidate
                    for candidate in ordered_runs
                    if candidate["conclusion"] == "success"
                    and _run_order(candidate) > _run_order(run)
                ),
                None,
            )
            if later_green:
                entry["class"] = "fixed-later"
                entry["reason"] = (
                    f"fixed later: run {run['id']} concluded {run['conclusion']!r}; the pipeline "
                    f"recovered on the later green ci run {later_green['id']} at "
                    f"{later_green['head_sha']} created {later_green['created_at']} (recovery "
                    "evidence, not proof that the failed job itself was fixed)"
                )
            else:
                entry["class"] = "unverifiable"
                entry["reason"] = (
                    f"run {run['id']} concluded {run['conclusion']!r}; no later green ci run "
                    "on main evidences a recovery at audit time"
                )
            entries.append(entry)
            continue

        if cancelled:
            run = cancelled[0]
            entry["run"] = run["id"]
            entry["run_event"] = run["event"]
            entry["verdict"] = "superseded"
            later = later_superseding_run(run, pull)
            if later:
                entry["class"] = "superseded"
                entry["reason"] = (
                    f"superseded: run {run['id']} concluded 'cancelled'; the next main push run "
                    f"{later['id']} at {later['head_sha']} created {later['created_at']} "
                    "superseded it"
                )
            else:
                entry["class"] = "unverifiable"
                entry["reason"] = (
                    f"run {run['id']} concluded 'cancelled'; no later ci run at audit time "
                    "evidences the supersession"
                )
            entries.append(entry)
            continue

        if in_progress:
            run = in_progress[0]
            entry["run"] = run["id"]
            entry["run_event"] = run["event"]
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
    runs_for_sha: Callable[[str], list[dict]] | None = None,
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

    exact = ExactRunLookup(runs_for_sha or (lambda sha: []))
    merges = classify_merges(pulls, runs, jobs_for, exact)
    green = sum(1 for entry in merges if entry["verdict"] == "green")
    red = sum(1 for entry in merges if entry["verdict"] == "red")
    superseded = sum(1 for entry in merges if entry["verdict"] == "superseded")
    unverifiable = sum(
        1 for entry in merges if entry["verdict"] in ("missing", "unverifiable")
    )
    return {
        "schema": SCHEMA,
        "audited_sha": audited_sha,
        "audited_at": audited_at,
        "method": METHOD_TEMPLATE.format(exact_lookups=exact.queries),
        "summary": {
            "units_closed": len(issues),
            "units_unlinked": len(unlinked),
            "prs_merged": len(merges),
            "prs_green": green,
            "prs_red": red,
            "prs_superseded": superseded,
            "prs_unverifiable": unverifiable,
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

    def run(
        run_id: int, sha: str, conclusion: str | None, created: str, event: str = "push"
    ) -> dict:
        return {
            "id": run_id,
            "head_sha": sha,
            "conclusion": conclusion,
            "name": "ci",
            "event": event,
            "created_at": created,
            "html_url": "",
        }

    def pull(number: int, sha: str, merged_at: str) -> dict:
        return {
            "number": number,
            "title": f"merge {number}",
            "merged_at": merged_at,
            "merge_commit": sha,
            "body": "",
            "head_ref": "",
        }

    runs = [
        run(1, "a" * 40, "success", "2026-01-01T00:00:00Z"),
        run(2, "b" * 40, "failure", "2026-01-02T00:00:00Z"),
        run(3, "c" * 40, "cancelled", "2026-01-03T00:00:00Z"),
        run(4, "d" * 40, "success", "2026-01-04T00:00:00Z"),
        run(5, "e" * 40, None, "2026-01-05T00:00:00Z"),
    ]
    # The exact head_sha answer for a merge the runs list window does not reach: an all-events
    # query can return a merge_group run at the same sha, and the record names that event.
    exact_runs = {
        "f" * 40: [run(6, "f" * 40, "success", "2026-01-06T00:00:00Z")],
        "h" * 40: [
            run(7, "h" * 40, "success", "2026-01-08T00:00:00Z", event="merge_group")
        ],
    }
    pulls = [
        pull(10, "a" * 40, "2026-01-01T01:00:00Z"),
        pull(11, "b" * 40, "2026-01-02T01:00:00Z"),
        pull(12, "c" * 40, "2026-01-03T01:00:00Z"),
        pull(13, "d" * 40, "2026-01-04T01:00:00Z"),
        pull(14, "e" * 40, "2026-01-05T01:00:00Z"),
        pull(15, "f" * 40, "2026-01-06T01:00:00Z"),
        pull(16, "g" * 40, "2026-01-07T01:00:00Z"),
        pull(17, "h" * 40, "2026-01-08T01:00:00Z"),
    ]
    jobs = {2: [{"name": "checks-shard (2)", "conclusion": "failure"}]}
    entries = {
        entry["pr"]: entry
        for entry in classify_merges(
            pulls, runs, lambda rid: jobs.get(rid, []), lambda sha: exact_runs.get(sha, [])
        )
    }
    assert entries[10]["verdict"] == "green", entries[10]
    assert entries[10]["run_event"] == "push", entries[10]
    # DL.3 — a failed job is red and named; the later green run is the recovery evidence, not
    # proof that the failed shard itself was fixed.
    assert entries[11]["verdict"] == "red", entries[11]
    assert entries[11]["failed_jobs"] == [{"name": "checks-shard (2)", "conclusion": "failure"}]
    assert entries[11]["class"] == "fixed-later", entries[11]
    assert f"green ci run 4 at {'d' * 40}" in entries[11]["reason"], entries[11]["reason"]
    assert "not proof that the failed job itself was fixed" in entries[11]["reason"], (
        entries[11]["reason"]
    )
    # DL.3 — a cancelled run is a superseded push, never red, and names the later run.
    assert entries[12]["verdict"] == "superseded", entries[12]
    assert entries[12]["verdict"] != "red", entries[12]
    assert entries[12]["class"] == "superseded", entries[12]
    assert entries[12]["failed_jobs"] == [], entries[12]
    assert entries[12]["run_event"] == "push", entries[12]
    assert f"run 4 at {'d' * 40}" in entries[12]["reason"], entries[12]["reason"]
    assert entries[13]["verdict"] == "green", entries[13]
    assert entries[14]["verdict"] == "unverifiable", entries[14]
    assert entries[14]["run"] == 5 and entries[14]["class"] == "unverifiable", entries[14]
    assert entries[14]["run_event"] == "push", entries[14]
    # DL.4 — the exact lookup turns a window absence into the observed green run.
    assert entries[15]["verdict"] == "green", entries[15]
    assert entries[15]["run"] == 6 and entries[15]["class"] == "verified", entries[15]
    assert entries[15]["run_event"] == "push", entries[15]
    # DL.4 — an exact all-events query that observed nothing is missing, with the exact reason.
    assert entries[16]["verdict"] == "missing", entries[16]
    assert entries[16]["verdict"] != "green" and entries[16]["run"] is None, entries[16]
    assert entries[16]["run_event"] is None, entries[16]
    assert entries[16]["class"] == "unverifiable", entries[16]
    assert entries[16]["reason"] == missing_reason("g" * 40), entries[16]
    assert "queried by head_sha, all events" in entries[16]["reason"], entries[16]["reason"]
    assert "90 days" in entries[16]["reason"], entries[16]["reason"]
    # DL.4 — a merge_queue merge carries its ci run as `event=merge_group` at the same sha; the
    # all-events exact lookup joins it, and the record names how the run was produced.
    assert entries[17]["verdict"] == "green", entries[17]
    assert entries[17]["run"] == 7 and entries[17]["class"] == "verified", entries[17]
    assert entries[17]["run_event"] == "merge_group", entries[17]

    record = build_record(
        [issue(20, "unit", comments=[{"body": "Superseded by #21."}])],
        pulls,
        runs,
        lambda rid: jobs.get(rid, []),
        {},
        "f" * 40,
        "2026-12-04T00:00:00Z",
        runs_for_sha=lambda sha: exact_runs.get(sha, []),
    )
    assert list(record) == [
        "schema", "audited_sha", "audited_at", "method", "summary", "unlinked_units",
        "post_merge_runs",
    ]
    assert record["summary"] == {
        "units_closed": 1,
        "units_unlinked": 1,
        "prs_merged": 8,
        "prs_green": 4,
        "prs_red": 1,
        "prs_superseded": 1,
        "prs_unverifiable": 2,
    }, record["summary"]
    assert [entry["pr"] for entry in record["post_merge_runs"]] == [
        10, 11, 12, 13, 14, 15, 16, 17
    ]
    assert [entry["issue"] for entry in record["unlinked_units"]] == [20]
    assert "3 exact lookups" in record["method"], record["method"]
    assert json.dumps(record, indent=2).endswith("}")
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
    parser.add_argument(
        "--fixtures", metavar="DIR", help="read reduced issues/pulls/runs/runs_by_sha/jobs"
    )
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return _self_test()

    if args.fixtures:
        issues, pulls, runs, jobs, adopted, runs_for_sha = load_fixtures(Path(args.fixtures))

        def jobs_for(run_id: int) -> list[dict]:
            return jobs.get(run_id, [])
    else:
        issues, pulls, runs, adopted, jobs_for, runs_for_sha = fetch_live(args.repo)

    audited_sha = args.sha
    if not audited_sha:
        result = subprocess.run(
            ["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=False
        )
        audited_sha = result.stdout.strip() if result.returncode == 0 else ""
    audited_at = args.audited_at or dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    record = build_record(
        issues, pulls, runs, jobs_for, adopted, audited_sha, audited_at, runs_for_sha=runs_for_sha
    )
    write_record(record, Path(args.out))
    summary = record["summary"]
    print(
        "delivery links: "
        f"{summary['units_unlinked']}/{summary['units_closed']} closed units unlinked; "
        f"{summary['prs_green']} green, {summary['prs_red']} red, "
        f"{summary['prs_superseded']} superseded, {summary['prs_unverifiable']} unverifiable "
        f"of {summary['prs_merged']} merged PRs"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
