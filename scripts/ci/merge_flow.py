#!/usr/bin/env python3
"""merge_flow.py — the merge-flow sweep for conveyor (issue #3549).

WHY THIS EXISTS
---------------
Two measured stalls (2026-12-24):

  * a PR that conflicts with `main` gets NO `pull_request` workflow run at all (GitHub cannot
    build the merge ref), so its eight required contexts are ABSENT rather than red and it looks
    pending forever (#3449, #3471, #3517 at head d4603cae9d);
  * a PR whose eight required contexts are all green sits unarmed when no session runs
    `gh pr merge --auto` (#3525 head f8d8b8a5b6: `pr_state.py` verdict `ready`, autoMergeRequest
    null, mergeQueueEntry null).

WHAT IT DOES
------------
For every open, non-draft, same-repo PR:

  P1  `git merge-tree --write-tree --name-only origin/<base> refs/remotes/pull/<n>` computes the
      merge of the head with the PR's OWN base (`baseRefName`; ADR 0044 — a work-package PR
      targets `project/<KEY>`, a project roll-up targets `tranche/<n>-<slug>`, a tranche
      roll-up or a legacy issue PR targets `main`). On a conflict: post ONE comment per head
      naming the conflicted paths (marker `<!-- merge-flow-conflict:<sha> -->`) and record the
      non-required `merge-conflict` check run as failure naming the conflict. On a clean head:
      record the `merge-conflict` check run as success (once per head).
  P2  ONLY for a PR whose base is `main` (the one branch with a merge queue): read
      `python3 scripts/ci/pr_state.py <n> --repo <repo> --json` (which counts only the required
      contexts: classic protection plus the ruleset) and, when the verdict is `ready` and
      mergeable is `MERGEABLE`, call `enqueuePullRequest` and verify a non-null
      `mergeQueueEntry`. A PR with a blocker or a conflict is never enqueued.
      Neither is a PR with the `hold` label, on either readiness path (P2, P2b). The label is
      read from the PR list and again in the last read before the enqueue; labels that cannot be
      read are an error for that PR. The report names each held PR and ends with those that are
      green but held, and those that got `hold` while already queued (it never dequeues them).
  P2b #3674: the workflow's GITHUB_TOKEN cannot read classic branch protection (it is
      admin-only, HTTP 403) and the ci-bot App token is refused an administration scope
      (REG.4), so on a classic-protection read failure readiness falls back to the documented
      fail-closed rule: a clean merge tree, mergeable=MERGEABLE, every ruleset-required context
      PASS, and both aggregate contexts `checks` and `checks-fast` completed success on the
      head. Any missing, pending or failed aggregate context refuses the enqueue by name.
  P3  a PR whose base is `project/**` or `tranche/**` has NO merge queue (ADR 0044 §5): the
      sweep still runs P1 against that base and reports `no-queue`; the PR is merged directly on
      green (strict up-to-date + squash). It is never enqueued.
  P4  #4643: the sweep reads the merge queue as well. An `AWAITING_CHECKS` entry that has waited
      over ten minutes and whose queue commit has no workflow run and no check run is commented
      once per queue commit on its pull request (naming the queue commit and the next step).
      An entry with runs, a recent entry and an entry whose runs just started get no comment.
  P2  token check (#4643): the enqueue mutation runs with the GitHub App token
      (`ENQUEUE_TOKEN`); a missing App token or the workflow's own token passed in its place is
      refused before the mutation. Every other call stays on the workflow token (`GH_TOKEN`).

INVARIANT: it never pushes, merges, approves or labels. Its only writes are the conflict
comment, the non-required `merge-conflict` check run, one queue-stall comment per stalled queue
commit, and the queue enqueue of a required-green head whose base is `main` (made with the App
token).

Usage:
    python3 scripts/ci/merge_flow.py --repo owner/name                  # dry-run (default)
    python3 scripts/ci/merge_flow.py --repo owner/name --apply          # perform the writes
    python3 scripts/ci/merge_flow.py --repo owner/name --dir . --base main --limit 100
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

BASE_DEFAULT = "main"
CHECK_NAME = "merge-conflict"
MARKER_FMT = "<!-- merge-flow-conflict:{sha} -->"
ENQUEUE_Q = ("mutation($id: ID!) { enqueuePullRequest(input: { pullRequestId: $id }) "
             "{ mergeQueueEntry { position state } } }")
QUEUE_Q = ("query($owner: String!, $name: String!, $number: Int!) { repository(owner: $owner, "
           "name: $name) { pullRequest(number: $number) { mergeQueueEntry { position state } } } }")
ENQUEUE_TOKEN_ENV = "ENQUEUE_TOKEN"
WORKFLOW_TOKEN_ENVS = ("GH_TOKEN", "GITHUB_TOKEN")
TOKEN_REFUSAL_REASON = (
    "GitHub starts no workflow runs for merge_group events caused by GITHUB_TOKEN"
)
QUEUE_LIST_Q = (
    "query($owner: String!, $name: String!, $branch: String!) { repository(owner: $owner, "
    "name: $name) { mergeQueue(branch: $branch) { entries(first: 100) { nodes { position "
    "state enqueuedAt baseCommit { oid } headCommit { oid } pullRequest { number } } } } } }"
)
STALL_MARKER_FMT = "<!-- merge-flow-queue-stall:{sha} -->"
QUEUE_STALL_SECONDS = 600


class FlowError(RuntimeError):
    """An instrument failure (fetch, gh, pr_state); never a clean result."""


HOLD_LABEL = "hold"


class Held(RuntimeError):
    """The PR carries the `hold` label: a veto on merging, not an instrument failure."""


def is_held(pr: dict) -> bool:
    """Whether a `gh pr list|view --json labels` object carries `hold`.

    Raises FlowError when the labels are missing or malformed: unread is not unlabelled.
    """
    labels = pr.get("labels") if isinstance(pr, dict) else None
    if not isinstance(labels, list) or not all(
            isinstance(item, dict) and isinstance(item.get("name"), str) for item in labels):
        raise FlowError("the PR's labels are unreadable, so `hold` cannot be ruled out; not queued")
    return any(item["name"].strip().lower() == HOLD_LABEL for item in labels)


def refuse_if_held(view: dict) -> None:
    """The check on the last read before an enqueue: `hold` may be younger than the PR list."""
    if is_held(view):
        raise Held("the `hold` label was added just before the enqueue; not queued")


def run(cmd: list[str], *, cwd: str | None = None, timeout: int = 120,
        stdin_text: str | None = None,
        env: dict[str, str] | None = None) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(cmd, cwd=cwd, input=stdin_text, capture_output=True,
                              text=True, timeout=timeout, env=env)
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise FlowError(f"{cmd[0]}: {exc}") from exc


def gh_json(args: list[str], *, payload: object | None = None, timeout: int = 120,
            env: dict[str, str] | None = None):
    """One `gh` call. A payload goes to `--input -` as JSON (POST body); always returns JSON."""
    cmd = ["gh", *args]
    text = None
    if payload is not None:
        cmd += ["--input", "-"]
        text = json.dumps(payload)
    cp = run(cmd, timeout=timeout, stdin_text=text, env=env)
    if cp.returncode != 0:
        raise FlowError(f"gh {' '.join(args[:4])} failed ({cp.returncode}): {cp.stderr.strip()[:300]}")
    try:
        return json.loads(cp.stdout) if cp.stdout.strip() else {}
    except json.JSONDecodeError as exc:
        raise FlowError(f"gh {' '.join(args[:4])} returned non-JSON: {exc}") from exc


def gh_call(args: list[str], *, timeout: int = 120) -> subprocess.CompletedProcess:
    """One `gh` call whose stdout is not JSON (e.g. `gh pr comment` prints the comment URL)."""
    cp = run(["gh", *args], timeout=timeout)
    if cp.returncode != 0:
        raise FlowError(f"gh {' '.join(args[:4])} failed ({cp.returncode}): {cp.stderr.strip()[:300]}")
    return cp


def git(args: list[str], cwd: str, timeout: int = 180) -> subprocess.CompletedProcess:
    return run(["git", *args], cwd=cwd, timeout=timeout)


def parse_merge_tree(stdout: str, returncode: int) -> tuple[bool, list[str]]:
    """(clean, conflicted_paths) from `git merge-tree --write-tree --name-only <base> <head>`.

    git merge-tree exits 0 on a clean merge (stdout: the tree OID) and 1 on conflicts (stdout:
    the tree OID, then one conflicted path per line, then a blank line and informational
    messages). Any other exit status is an instrument error, never a clean result.
    """
    if returncode == 0:
        return True, []
    if returncode == 1:
        paths: list[str] = []
        seen: set[str] = set()
        for line in stdout.splitlines()[1:]:
            if not line.strip():
                break
            path = line.strip()
            if path not in seen:
                seen.add(path)
                paths.append(path)
        return False, paths
    raise FlowError(f"git merge-tree exited {returncode}: {stdout.strip()[:200]}")


def merge_tree(base_ref: str, head_ref: str, cwd: str) -> tuple[bool, list[str]]:
    cp = git(["merge-tree", "--write-tree", "--name-only", base_ref, head_ref], cwd)
    return parse_merge_tree(cp.stdout, cp.returncode)


def marker(sha: str) -> str:
    return MARKER_FMT.format(sha=sha)


def conflict_comment_body(sha: str, paths: list[str], base: str) -> str:
    lines = [
        marker(sha),
        f"**merge-flow: this branch conflicts with `{base}` at head `{sha[:12]}`.**",
        "",
        "GitHub runs no `pull_request` checks for a conflicted head, so its required contexts "
        "read ABSENT. Conflicted paths:",
        "",
    ]
    lines += [f"- `{p}`" for p in paths] if paths else ["- (no path reported by git merge-tree)"]
    lines += [
        "",
        f"Resolve with `git fetch origin && git merge origin/{base}` (or rebase), resolve the "
        "paths above, and push the new head. This comment posts once per head.",
    ]
    return "\n".join(lines)


def conflict_summary(sha: str, paths: list[str], base: str) -> str:
    body = ", ".join(paths) if paths else "(no path reported by git merge-tree)"
    return (f"Head {sha} conflicts with {base}. Conflicted paths: {body}. "
            f"Merge or rebase origin/{base}, resolve, and push a new head.")


def clean_summary(sha: str, base: str) -> str:
    return f"Head {sha} merges cleanly into {base} (git merge-tree)."


def fetch_base(base: str, cwd: str) -> str:
    """Fetch the base branch from origin; return the remote-tracking ref to merge against."""
    ref = f"refs/remotes/origin/{base}"
    cp = git(["fetch", "--no-tags", "origin", f"+refs/heads/{base}:{ref}"], cwd)
    if cp.returncode != 0:
        raise FlowError(f"git fetch origin {base} failed: {cp.stderr.strip()[:200]}")
    return ref


def fetch_pr_head(n: int, cwd: str) -> str:
    """Fetch PR <n>'s head into refs/remotes/pull/<n>; returns that ref."""
    ref = f"refs/remotes/pull/{n}"
    cp = git(["fetch", "--no-tags", "origin", f"+refs/pull/{n}/head:{ref}"], cwd)
    if cp.returncode != 0:
        raise FlowError(f"git fetch refs/pull/{n}/head failed: {cp.stderr.strip()[:200]}")
    return ref


def list_open_prs(repo: str, limit: int) -> list[dict]:
    data = gh_json(["pr", "list", "--repo", repo, "--state", "open", "--limit", str(limit),
                    "--json",
                    "number,headRefOid,headRefName,baseRefName,isDraft,isCrossRepository,mergeable,"
                    "labels"])
    return [p for p in data if isinstance(p, dict)] if isinstance(data, list) else []


def queue_for_base(base: str) -> bool:
    """Whether a PR whose base is `base` enters a merge queue (ADR 0044).

    Only `main` has a merge queue (ruleset 27178695). A PR whose base is `project/**` or
    `tranche/**` is merged directly on green: strict up-to-date + squash, no queue.
    """
    return (base or "").strip() == BASE_DEFAULT


def pr_base(pr: dict, fallback: str) -> str:
    """The PR's own base branch (`baseRefName`), falling back to the configured base."""
    base = str(pr.get("baseRefName") or "").strip()
    return base or fallback


def pr_comments(repo: str, n: int) -> list[str]:
    data = gh_json(["pr", "view", str(n), "--repo", repo, "--json", "comments"])
    return [c.get("body") or "" for c in data.get("comments") or [] if isinstance(c, dict)]


def head_check_runs(repo: str, sha: str) -> list[dict]:
    data = gh_json(["api", f"repos/{repo}/commits/{sha}/check-runs?per_page=100"])
    runs = data.get("check_runs") if isinstance(data, dict) else None
    return [r for r in runs or [] if isinstance(r, dict)]


def has_check(runs: list[dict], conclusion: str) -> bool:
    return any(r.get("name") == CHECK_NAME
               and (r.get("conclusion") or "").lower() == conclusion
               for r in runs)


def create_check(repo: str, sha: str, conclusion: str, title: str, summary: str) -> dict:
    payload = {
        "name": CHECK_NAME,
        "head_sha": sha,
        "status": "completed",
        "conclusion": conclusion,
        "output": {"title": title, "summary": summary},
    }
    return gh_json(["api", "-X", "POST", f"repos/{repo}/check-runs"], payload=payload)


def read_pr_state(n: int, repo: str, cwd: str) -> dict:
    """The required-context verdict from pr_state.py (classic protection + ruleset only)."""
    script = Path(__file__).resolve().parent / "pr_state.py"
    cp = run([sys.executable, str(script), str(n), "--repo", repo, "--json"], cwd=cwd, timeout=180)
    if cp.returncode != 0:
        raise FlowError(f"pr_state.py #{n} exited {cp.returncode}: {cp.stderr.strip()[:200]}")
    try:
        data = json.loads(cp.stdout)
    except json.JSONDecodeError as exc:
        raise FlowError(f"pr_state.py #{n} returned non-JSON: {exc}") from exc
    if not isinstance(data, dict):
        raise FlowError(f"pr_state.py #{n} returned no report object")
    return data


FALLBACK_CONTEXTS = ("checks", "checks-fast")
SUCCESS_CONCLUSIONS = {"success", "neutral", "skipped"}


def latest_by_name(runs: list[dict]) -> dict[str, dict]:
    """The latest check run per name (highest id; the API returns newest first)."""
    latest: dict[str, dict] = {}
    for item in runs:
        name = item.get("name")
        if not isinstance(name, str):
            continue
        previous = latest.get(name)
        if previous is None or (item.get("id") or 0) > (previous.get("id") or 0):
            latest[name] = item
    return latest


def fallback_readiness(state: dict, runs: list[dict]) -> tuple[bool, str]:
    """Documented fail-closed readiness when classic branch protection cannot be read (#3674).

    The eight required contexts live in classic protection, which needs administration:read; the
    sweep's workflow token cannot read it (403). Enqueue only when the head is MERGEABLE (the
    clean merge tree is already proved by merge-tree), every ruleset-required context is PASS,
    and both aggregate contexts `checks` and `checks-fast` completed success on the head.
    """
    latest = latest_by_name(runs)
    missing: list[str] = []
    for context in FALLBACK_CONTEXTS:
        item = latest.get(context)
        if item is None:
            missing.append(f"{context} ABSENT")
            continue
        status = str(item.get("status") or "")
        conclusion = str(item.get("conclusion") or "").lower()
        if status != "completed":
            missing.append(f"{context} {status or 'pending'}")
        elif conclusion not in SUCCESS_CONCLUSIONS:
            missing.append(f"{context} {conclusion or 'failed'}")
    nonpass = [
        str(row.get("context"))
        for row in (state.get("required_contexts") or [])
        if row.get("state") != "PASS"
    ]
    if nonpass:
        missing.append("ruleset context(s) " + ", ".join(nonpass))
    if state.get("mergeable") != "MERGEABLE":
        missing.append(f"mergeable={state.get('mergeable')}")
    if missing:
        return False, "; ".join(missing)
    return True, "checks and checks-fast PASS on the head, mergeable=MERGEABLE"


def held_decision(state: dict, runs: list[dict]) -> tuple[str, str]:
    """What the report says about a held PR on `main`: queued already, green, or not ready."""
    queue = state.get("merge_queue") or {}
    if queue.get("queued") or state.get("verdict") == "queued":
        return "held-queued", ("the `hold` label is set, but the PR is already in the merge queue "
                               "and can still merge; this sweep does not dequeue it")
    if (state.get("classic_protection") or {}).get("read_failed"):
        ready, detail = fallback_readiness(state, runs)
    else:
        ready = state.get("verdict") == "ready" and state.get("mergeable") == "MERGEABLE"
        detail = "; ".join(str(b) for b in state.get("blockers") or []) or (
            f"verdict={state.get('verdict')} mergeable={state.get('mergeable')}")
    if ready:
        return "held-green", "the `hold` label is set; green, but not queued"
    return "held", f"the `hold` label is set; not queued, and not ready either: {detail}"


def queue_entry(repo: str, n: int) -> dict | None:
    owner, name = repo.split("/", 1)
    gql = gh_json(["api", "graphql", "-f", f"query={QUEUE_Q}",
                   "-F", f"owner={owner}", "-F", f"name={name}", "-F", f"number={n}"])
    pull = (((gql or {}).get("data") or {}).get("repository") or {}).get("pullRequest") or {}
    entry = pull.get("mergeQueueEntry")
    return entry if isinstance(entry, dict) else None


def enqueue_token() -> str:
    """The GitHub App token for the enqueue mutation, checked before it is used (#4643).

    GitHub starts no workflow runs for `merge_group` events caused by a workflow's own
    GITHUB_TOKEN, so the enqueue must be an App action. A missing App token (ENQUEUE_TOKEN) is
    refused without falling back to the workflow token, and the workflow's own token passed in
    its place is refused, naming the token and the reason.
    """
    app = (os.environ.get(ENQUEUE_TOKEN_ENV) or "").strip()
    if not app:
        raise FlowError(
            f"refusing to enqueue: the App token is missing ({ENQUEUE_TOKEN_ENV} is unset or "
            "empty); the workflow's own token (GH_TOKEN/GITHUB_TOKEN) is not used instead "
            f"because {TOKEN_REFUSAL_REASON}"
        )
    own = [name for name in WORKFLOW_TOKEN_ENVS
           if (os.environ.get(name) or "").strip() == app]
    if own:
        raise FlowError(
            f"refusing to enqueue with the workflow's own token: {ENQUEUE_TOKEN_ENV} equals "
            f"{'/'.join(own)} (secrets.GITHUB_TOKEN), not a GitHub App token; "
            f"{TOKEN_REFUSAL_REASON}"
        )
    return app


def with_enqueue_token(token: str) -> dict[str, str]:
    """The environment for the enqueue call: the App token as GH_TOKEN, nothing else moved."""
    env = dict(os.environ)
    env["GH_TOKEN"] = token
    return env


ALREADY_QUEUED_MARKER = "already in the queue"


def _queued_detail(entry: dict, prefix: str = "") -> str:
    label = f"{prefix} " if prefix else ""
    return (f"{label}position {entry.get('position')}, "
            f"state {entry.get('state')}")


def enqueue_pr(repo: str, n: int) -> tuple[bool, str]:
    """Enqueue idempotently, then verify the PR carries a non-null mergeQueueEntry.

    The labels come with the node id, in the last read before the mutation; `hold` raises Held.
    A PR that already carries a mergeQueueEntry is success ("already queued") without calling
    the mutation. If another actor enqueues between the first read and the mutation, GitHub
    refuses with "Pull request is already in the queue"; the refusal is verified by re-reading
    queue_entry and is success only when the entry is non-null. Any other refusal still raises.
    The enqueue mutation itself runs with the GitHub App token (ENQUEUE_TOKEN); every other
    call stays on the workflow token (GH_TOKEN).
    """
    entry = queue_entry(repo, n)
    if entry:
        return True, _queued_detail(entry, "already queued at")
    view = gh_json(["pr", "view", str(n), "--repo", repo, "--json", "id,labels"])
    refuse_if_held(view)
    node = view.get("id")
    if not node:
        raise FlowError(f"PR #{n}: node id is unreadable")
    token = enqueue_token()
    try:
        gh_json(["api", "graphql", "-f", f"query={ENQUEUE_Q}", "-F", f"id={node}"],
                env=with_enqueue_token(token))
    except FlowError as exc:
        if ALREADY_QUEUED_MARKER not in str(exc).lower():
            raise
        entry = queue_entry(repo, n)
        if not entry:
            return False, "enqueue answered already-in-the-queue but mergeQueueEntry is null"
        return True, _queued_detail(entry, "already queued at")
    entry = queue_entry(repo, n)
    if entry:
        return True, _queued_detail(entry)
    return False, "enqueue returned but mergeQueueEntry is null"


def parse_time(value: object) -> datetime | None:
    if not isinstance(value, str) or not value.strip():
        return None
    text = value.strip()
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        parsed = datetime.fromisoformat(text)
    except ValueError:
        return None
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=timezone.utc)
    return parsed


def queue_entries(repo: str, base: str) -> list[dict]:
    """The merge queue's entries on `base` (empty when the branch has no queue)."""
    owner, name = repo.split("/", 1)
    gql = gh_json(["api", "graphql", "-f", f"query={QUEUE_LIST_Q}",
                   "-F", f"owner={owner}", "-F", f"name={name}", "-F", f"branch={base}"])
    queue = (((gql or {}).get("data") or {}).get("repository") or {}).get("mergeQueue")
    if not isinstance(queue, dict):
        return []
    nodes = (queue.get("entries") or {}).get("nodes") or []
    return [node for node in nodes if isinstance(node, dict)]


def stall_marker(sha: str) -> str:
    return STALL_MARKER_FMT.format(sha=sha)


def queue_commit_for(repo: str, base: str, n: int, entry: dict) -> str | None:
    """The queue commit for PR <n>'s entry, from the `gh-readonly-queue` ref GitHub pushed."""
    prefix = f"heads/gh-readonly-queue/{base}/pr-{n}-"
    data = gh_json(["api", f"repos/{repo}/git/matching-refs/{prefix}"])
    refs = [r for r in data if isinstance(r, dict)] if isinstance(data, list) else []
    if not refs:
        return None
    base_oid = str((entry.get("baseCommit") or {}).get("oid") or "")
    chosen = next((r for r in refs
                   if base_oid and str(r.get("ref") or "").endswith("-" + base_oid)), refs[-1])
    return str((chosen.get("object") or {}).get("sha") or "") or None


def queue_commit_runs(repo: str, sha: str) -> list[dict]:
    """Workflow runs on the queue commit (any event); a run that just started counts."""
    data = gh_json(["api", f"repos/{repo}/actions/runs?head_sha={sha}&per_page=100"])
    runs = data.get("workflow_runs") if isinstance(data, dict) else None
    return [r for r in runs or [] if isinstance(r, dict)]


def queue_stall_comment_body(n: int, sha: str, enqueued_at: str) -> str:
    dequeue = ("gh api graphql -f 'mutation($id:ID!){dequeuePullRequest(input:{id:$id})"
               "{pullRequest{number}}}' -F id=\"$PR_NODE\"")
    lines = [
        stall_marker(sha),
        f"**merge-flow: queue entry #{n} has waited over 10 minutes with no run on its queue "
        f"commit `{sha}`.**",
        "",
        f"This pull request's merge-queue entry (enqueued `{enqueued_at}`) was built on queue "
        f"commit `{sha}`, but no workflow run or check run has started for that commit. GitHub "
        "starts no workflow runs for `merge_group` events caused by a workflow's own "
        "`GITHUB_TOKEN` (an automatic enqueue must be an App action), so its required checks "
        "never start.",
        "",
        "Next step: dequeue this pull request and enqueue it again (or push the next commit):",
        "",
        "```bash",
        f"PR_NODE=$(gh pr view {n} --json id --jq .id)",
        dequeue,
        f"gh pr merge {n} --auto",
        "```",
        "",
        f"This comment posts once per queue commit (`{sha[:12]}`).",
    ]
    return "\n".join(lines)


def sweep_queue(repo: str, base: str, apply: bool, *,
                now: datetime | None = None) -> int:
    """Comment once per stalled queue commit: an AWAITING_CHECKS entry over ten minutes old
    whose queue commit has no workflow run and no check run."""
    if not queue_for_base(base):
        return 0
    now = now or datetime.now(timezone.utc)
    reported = 0
    for entry in queue_entries(repo, base):
        if str(entry.get("state") or "").upper() != "AWAITING_CHECKS":
            continue
        pr = (entry.get("pullRequest") or {}).get("number")
        enqueued = parse_time(entry.get("enqueuedAt"))
        if not pr or enqueued is None:
            continue
        if (now - enqueued).total_seconds() <= QUEUE_STALL_SECONDS:
            continue
        sha = queue_commit_for(repo, base, int(pr), entry)
        if not sha:
            continue
        if queue_commit_runs(repo, sha) or head_check_runs(repo, sha):
            continue
        if any(stall_marker(sha) in body for body in pr_comments(repo, int(pr))):
            print(f"PR #{pr}: queue stall already reported for queue commit {sha}")
            continue
        if apply:
            gh_call(["pr", "comment", str(pr), "--repo", repo, "--body",
                     queue_stall_comment_body(int(pr), sha,
                                              str(entry.get("enqueuedAt") or ""))])
            print(f"PR #{pr}: queue stall reported for queue commit {sha}")
        else:
            print(f"PR #{pr}: would report queue stall for queue commit {sha}")
        reported += 1
    return reported


def sweep_one(pr: dict, repo: str, base: str, base_ref: str, cwd: str,
              apply: bool) -> tuple[str, str]:
    n = pr.get("number")
    head = pr.get("headRefOid") or ""
    if pr.get("isDraft"):
        return "skip", "draft PR"
    if pr.get("isCrossRepository"):
        return "skip", "fork PR (the merge queue needs a same-repo head)"
    if not n or not head:
        raise FlowError(f"PR entry missing number/head: {pr!r}")

    head_ref = fetch_pr_head(n, cwd)
    clean, paths = merge_tree(base_ref, head_ref, cwd)
    if not clean:
        bodies = pr_comments(repo, n)
        commented = any(marker(head) in b for b in bodies)
        runs = head_check_runs(repo, head)
        failed_recorded = has_check(runs, "failure")
        if apply:
            if not commented:
                gh_call(["pr", "comment", str(n), "--repo", repo, "--body",
                         conflict_comment_body(head, paths, base)])
            if not failed_recorded:
                create_check(repo, head, "failure", f"Merge conflict with {base}",
                             conflict_summary(head, paths, base))
        what = []
        if not commented:
            what.append("comment posted" if apply else "would post comment")
        if not failed_recorded:
            what.append("check=failure" if apply else "would set check=failure")
        detail = f"CONFLICT with {base}: {', '.join(paths) or '(no path reported)'}"
        if what:
            detail += f" ({', '.join(what)})"
        else:
            detail += " (comment and failing check already recorded for this head)"
        return "conflict", detail

    # A clean head records the merge-conflict check run as success, once per head.
    runs = head_check_runs(repo, head)
    if not has_check(runs, "success"):
        if apply:
            create_check(repo, head, "success", f"No merge conflict with {base}",
                         clean_summary(head, base))

    held = is_held(pr)
    if held and not queue_for_base(base):
        return "held", f"the `hold` label is set: do not merge this PR into {base}"

    # ADR 0044: only `main` has a merge queue. A PR whose base is project/** or tranche/** is
    # merged directly on green (strict up-to-date + squash); the sweep never enqueues it and
    # never reads main's protection against it.
    if not queue_for_base(base):
        return "no-queue", (
            f"base {base} has no merge queue (ADR 0044): merge this PR directly once its "
            "required contexts pass"
        )

    state = read_pr_state(n, repo, cwd)
    if held:
        return held_decision(state, runs)
    verdict = state.get("verdict")
    mergeable = state.get("mergeable")
    classic = state.get("classic_protection") or {}
    if classic.get("read_failed"):
        ready, detail = fallback_readiness(state, runs)
        if ready:
            if not apply:
                return "would-enqueue", f"fallback readiness: {detail} (dry-run)"
            was_queued = bool((state.get("merge_queue") or {}).get("queued"))
            ok, queued = enqueue_pr(repo, n)
            if not ok:
                raise FlowError(f"PR #{n}: enqueue not verified: {queued}")
            decision = "queued" if was_queued else "enqueued"
            return decision, f"fallback readiness: {detail}; merge-queue {queued}"
        return "blocked", (
            f"classic branch protection unreadable ({classic.get('error')}); "
            f"fallback not ready: {detail}"
        )
    if verdict == "ready" and mergeable == "MERGEABLE":
        if not apply:
            return "would-enqueue", "required contexts PASS; verdict ready (dry-run)"
        ok, detail = enqueue_pr(repo, n)
        if not ok:
            raise FlowError(f"PR #{n}: enqueue not verified: {detail}")
        return "enqueued", f"required contexts PASS; merge-queue {detail}"
    if verdict == "queued":
        return "queued", "already in the merge queue"
    blockers = state.get("blockers") or []
    if blockers:
        return "blocked", "; ".join(str(b) for b in blockers)
    return "skip", f"verdict={verdict} mergeable={mergeable}"


def print_held(decisions: dict[str, list[str]]) -> None:
    """The last lines of the report: a forgotten `hold` keeps a green PR out of main."""
    print(f"green but held: {', '.join(decisions.get('held-green', [])) or 'none'}"
          " (remove the `hold` label to make a PR eligible again)")
    if decisions.get("held-queued"):
        print(f"HELD BUT ALREADY IN THE MERGE QUEUE: {', '.join(decisions['held-queued'])}"
              " (dequeue by hand to keep a PR out of main)")


def sweep(repo: str, base: str, cwd: str, apply: bool, limit: int,
          decisions: dict[str, list[str]]) -> int:
    prs = list_open_prs(repo, limit)
    print(f"merge_flow: {len(prs)} open PR(s) on {repo}, "
          f"{'apply' if apply else 'dry-run'}")
    # ADR 0044: every PR is checked against its OWN base (project/<KEY>, tranche/<n>-<slug> or
    # main); each base branch is fetched once per sweep and cached.
    base_refs: dict[str, str] = {}
    failures = 0
    for pr in prs:
        n = pr.get("number")
        try:
            pr_branch = pr_base(pr, base)
            base_ref = base_refs.get(pr_branch)
            if base_ref is None:
                base_ref = fetch_base(pr_branch, cwd)
                base_refs[pr_branch] = base_ref
            decision, detail = sweep_one(pr, repo, pr_branch, base_ref, cwd, apply)
            decisions.setdefault(decision, []).append(f"#{n}")
        except Held as exc:
            decision, detail = "held-green", str(exc)
            decisions.setdefault(decision, []).append(f"#{n}")
        except FlowError as exc:
            failures += 1
            print(f"PR #{n}: ERROR {exc}", file=sys.stderr)
            continue
        print(f"PR #{n}: {decision} — {detail}")
    queue_branch = base if queue_for_base(base) else BASE_DEFAULT
    try:
        sweep_queue(repo, queue_branch, apply)
    except FlowError as exc:
        failures += 1
        print(f"merge queue: ERROR {exc}", file=sys.stderr)
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="merge_flow.py")
    ap.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", ""),
                    help="owner/name of the repository")
    ap.add_argument("--base", default=os.environ.get("MERGE_FLOW_BASE", BASE_DEFAULT),
                    help="fallback base branch when a PR carries no baseRefName (default: main); "
                         "each PR is checked against its own baseRefName")
    ap.add_argument("--dir", default=".", help="git checkout used for merge-tree (default: cwd)")
    ap.add_argument("--limit", type=int, default=100, help="open PRs to sweep (1..100)")
    ap.add_argument("--apply", action="store_true",
                    help="post comments/checks and enqueue (default: dry-run)")
    ap.add_argument("--dry-run", action="store_true", help="explicit dry-run (the default)")
    args = ap.parse_args(argv)
    if not args.repo:
        ap.error("--repo is required (or set GITHUB_REPOSITORY)")
    if args.limit < 1 or args.limit > 100:
        ap.error("--limit must be between 1 and 100")
    if not Path(args.dir, ".git").exists():
        ap.error(f"--dir {args.dir!r} is not a git checkout")
    apply = bool(args.apply and not args.dry_run)
    try:
        decisions: dict[str, list[str]] = {}
        code = sweep(args.repo, args.base, args.dir, apply, args.limit, decisions)
        print_held(decisions)
        return code
    except FlowError as exc:
        print(f"merge_flow: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
