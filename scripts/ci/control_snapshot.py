#!/usr/bin/env python3
"""control_snapshot.py — measure the build's live queue, WIP, claims, holds and check states.

The app's Validation screen reads `docs/design/docs/control.json`, served beside the pack. The
design-pack publish writes that file on every main push, so the page shows the queue as it was
measured at publish time and never a hand-typed number.

What is measured:

  * every open pull request with its head, labels and each check's terminal conclusion, collapsed
    to the latest run per check name and classified `failure | cancelled | in-progress | skipped |
    success | unknown` — a cancelled run is NOT a failure (measured 2026-12-04: four PRs' red
    "Check the label contract" rows were cancelled runs, e.g. #1552 at 18:07Z);
  * `hold` labels (the janitor's veto);
  * open units grouped by their `status:*` label;
  * claimed branches (`refs/heads/issue/<n>-*`) and their heads;
  * active lanes against the WIP cap (`wip.py`'s `LANE_CAP`), so the page shows a breach;
  * the declared standards categories, and whether any in-scope category lost its population
    (exempt zeros are reported with their reason and owning issue);
  * whether the canonical record route leads or trails its static export
    (`check-record-agreement.sh --json`), with both counts, the lag and the id deltas;
  * merge-queue entries with their wait at measurement time, and merge latency (opened → merged)
    over the most recently merged pull requests.

Never fabricates: a section that cannot be read is `null` (or `ok: null` for agreement) and its
failure is named in `errors`. The pack is built in one pass and the file is written atomically.

Usage:
    python3 scripts/ci/control_snapshot.py --out docs/design/docs/control.json
    python3 scripts/ci/control_snapshot.py --out docs/design/docs/control.json --skip-live-record
    python3 scripts/ci/control_snapshot.py --claims-only --out "$RUNNER_TEMP/control.json"
    python3 scripts/ci/control_snapshot.py --self-test     # pure functions, no network

`--skip-live-record` is for the pull-request dry run, whose snapshot is discarded: it does not read
the 12 MB canonical record from the live site, and says so in `agreement` and `errors`. The publish
job never passes it, so the served page always shows a measured agreement or why there is none.

`--claims-only` measures just the claimed branches and their stale state (plus the open pull
request list it needs to know which claims have a PR); the daily PMO card reads that file.

The publish job supplies GH_TOKEN (the Actions token); locally the `gh` CLI's session is used.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

# The sibling instruments live beside this file, and this script runs under `-I` in the design
# pack's gate (isolated mode drops the script directory from sys.path).
sys.path.insert(0, str(Path(__file__).resolve().parent))
import standards_coverage  # noqa: E402 — the coverage gate's single source (#1776 P1)
import wip  # noqa: E402 — the WIP cap's single source (#1776 P3)

SCHEMA = "conveyor-control/v1"
STALE_AFTER_SECONDS = 6 * 60 * 60  # the page labels a reading older than this STALE
BUCKETS = ("failure", "cancelled", "in-progress", "skipped", "success", "unknown")
FAILURE_CONCLUSIONS = {"failure", "timed_out", "startup_failure", "action_required"}
SKIPPED_CONCLUSIONS = {"skipped", "neutral", "stale"}
ISSUE_REF = re.compile(r"^refs/heads/issue/(?P<n>[0-9]+)-")
LANE_HEAD_REF = re.compile(r"^issue/(?P<n>[0-9]+)(?:-|$)")  # an open PR's head ref, e.g. `issue/950-x`
STATUS_LABEL = re.compile(r"^status:")
REPO_ROOT = Path(__file__).resolve().parents[2]
AGREEMENT_SCRIPT = Path(__file__).resolve().parent / "check-record-agreement.sh"
AGREEMENT_SCHEMA = "record-agreement/v1"
LIVE_RECORD_URL = "https://conveyor.nonagentic.ai/design/data/standards.json"
FALLBACK_RECORD_FILE = "docs/design/data/standards.json"
# Must exceed the agreement script's 180 s canonical fetch budget (--max-time 180).
AGREEMENT_TIMEOUT_SECONDS = 240


class ControlError(RuntimeError):
    """A field could not be measured; the message is published in `errors`."""


def utcnow() -> datetime:
    return datetime.now(timezone.utc)


def iso(moment: datetime) -> str:
    return moment.strftime("%Y-%m-%dT%H:%M:%SZ")


def parse_iso(value: str) -> datetime:
    """Parse GitHub's ISO-8601 timestamps (`Z` suffix) into an aware datetime."""
    return datetime.fromisoformat(value.replace("Z", "+00:00"))


# --------------------------------------------------------------------------- pure classification


def classify(status: str, conclusion: str | None) -> str:
    """One check run's bucket. `status` is the run's lifecycle; `conclusion` only counts once
    the run is completed — a queued or in-progress run has no terminal conclusion yet."""
    if status != "completed":
        return "in-progress"
    if conclusion == "success":
        return "success"
    if conclusion == "cancelled":
        return "cancelled"
    if conclusion in FAILURE_CONCLUSIONS:
        return "failure"
    if conclusion in SKIPPED_CONCLUSIONS:
        return "skipped"
    return "unknown"


def latest_by_name(checks: list[dict]) -> list[dict]:
    """Collapse repeated runs of one check to the latest run.

    A red check that was cancelled and then re-run green must not keep reading red: the
    measured 2026-12-04 example was a cancelled "Check the label contract" run. GitHub gives a
    rerun a higher numeric id, so the newest run is the highest id (completion and start time
    break a tie when id is absent). Ordering by completion time first read a still-running
    rerun's `None` completed_at below the run it superseded, hiding the rerun behind stale
    state."""
    latest: dict[tuple[str, str], dict] = {}
    for check in checks:
        key = (check.get("kind") or "check", check.get("name") or "unnamed")
        order = (
            int(check.get("id") or 0),
            check.get("completed_at") or "",
            check.get("started_at") or "",
        )
        current = latest.get(key)
        if current is None or order > current["_order"]:
            latest[key] = {**check, "_order": order}
    return [
        {key: value for key, value in check.items() if key != "_order"}
        for check in sorted(latest.values(), key=lambda c: str(c.get("name") or ""))
    ]


def summarise_checks(checks: list[dict]) -> dict:
    """The latest runs, their per-bucket counts, and the pull request's headline state.

    Precedence: a real failure outranks still-running checks, which outrank a cancelled-only
    reading, which outranks success (a skipped check beside green checks does not un-green the
    pull request; a cancelled one does), then skipped, then unknown. `unknown` only when nothing
    could be read."""
    items = latest_by_name(checks)
    counts = {bucket: 0 for bucket in BUCKETS}
    for item in items:
        # Derive here as well as in the collector, so both the live path and the self-test
        # classify a run from its own status and conclusion.
        bucket = classify(item.get("status") or "", item.get("conclusion"))
        item["bucket"] = bucket
        counts[bucket] += 1
    if counts["failure"]:
        state = "failure"
    elif counts["in-progress"]:
        state = "in-progress"
    elif counts["cancelled"]:
        state = "cancelled"
    elif counts["success"]:
        state = "success"
    elif counts["skipped"]:
        state = "skipped"
    else:
        state = "unknown"
    return {"items": items, "counts": counts, "state": state}


def parse_issue_branches(text: str) -> list[dict]:
    """`git ls-remote --heads` output -> claimed issue branches, sorted by issue number."""
    branches = []
    for line in text.splitlines():
        if not line.strip():
            continue
        sha, _, ref = line.partition("\t")
        match = ISSUE_REF.match(ref)
        if not match:
            continue
        branches.append({"ref": ref.removeprefix("refs/heads/"), "head_sha": sha,
                         "issue": int(match.group("n"))})
    return sorted(branches, key=lambda b: (b["issue"], b["ref"]))


def lane_numbers(claims: list[dict] | None, heads: list[str] | None) -> list[int] | None:
    """Unique issue numbers with a live claim branch or an open PR on one — board.py's lane.

    The union is deliberate (a lane usually produces both, counted once). `None` for both
    sources means the lane count could not be read: it is unknown, never zero. A readable
    source contributes only its own evidence.
    """
    if claims is None and heads is None:
        return None
    numbers = {branch["issue"] for branch in claims or []}
    for head in heads or []:
        match = LANE_HEAD_REF.match(head or "")
        if match:
            numbers.add(int(match.group("n")))
    return sorted(numbers)


def parse_queue(payload: dict, measured: datetime) -> list[dict]:
    """GraphQL `repository.mergeQueue.entries` -> rows carrying the wait at measurement time."""
    queue = ((payload.get("data") or {}).get("repository") or {}).get("mergeQueue")
    if queue is None:
        raise ControlError("the merge queue is not enabled on this branch")
    nodes = ((queue.get("entries") or {}).get("nodes")) or []
    rows = []
    for node in nodes:
        pr = node.get("pullRequest") or {}
        enqueued = node.get("enqueuedAt")
        wait = None
        if enqueued:
            wait = max(0, int((measured - parse_iso(enqueued)).total_seconds()))
        rows.append({
            "position": node.get("position"),
            "state": node.get("state"),
            "number": pr.get("number"),
            "title": pr.get("title") or "",
            "head": pr.get("headRefName") or "",
            "enqueued_at": enqueued,
            "wait_seconds": wait,
        })
    return sorted(rows, key=lambda row: (row["position"] is None, row["position"] or 0))


def median_latency(pulls: list[dict], sample: int) -> dict:
    """Opened → merged seconds over the most recently updated merged pull requests."""
    spans = []
    for pull in pulls:
        if not pull.get("merged_at") or not pull.get("created_at"):
            continue
        spans.append(int((parse_iso(pull["merged_at"]) - parse_iso(pull["created_at"]))
                         .total_seconds()))
        if len(spans) >= sample:
            break
    if not spans:
        raise ControlError("no merged pull request in the sample")
    return {
        "sample_size": len(spans),
        "median_open_to_merge_seconds": int(round(statistics.median(spans))),
        "source": "created_at -> merged_at over the most recently updated merged pull requests",
    }


# ----------------------------------------------------------------------------------- gh access


def gh(args: list[str], timeout: int = 120) -> str:
    cp = subprocess.run(["gh", *args], capture_output=True, text=True, timeout=timeout)
    if cp.returncode != 0:
        raise ControlError(f"gh {' '.join(args[:4])}: {cp.stderr.strip()[:300]}")
    return cp.stdout


def gh_json(args: list[str]) -> dict | list:
    return json.loads(gh(args))


def list_pages(path: str) -> list:
    """A paginated REST list, concatenated by gh."""
    data = gh_json(["api", "--paginate", path])
    return data if isinstance(data, list) else []


def check_run_pages(sha: str, repo: str) -> list[dict]:
    """Every check run on a commit; `--slurp` keeps the object-per-page shape."""
    pages = gh_json(["api", "--paginate", "--slurp",
                     f"repos/{repo}/commits/{sha}/check-runs?per_page=100"])
    runs = []
    for page in pages if isinstance(pages, list) else []:
        runs.extend(page.get("check_runs") or [])
    return runs


def status_contexts(sha: str, repo: str) -> list[dict]:
    """Commit statuses (e.g. DCO) as checks, so a red status is not invisible on the page."""
    data = gh_json(["api", f"repos/{repo}/commits/{sha}/status"])
    rows = []
    for status in data.get("statuses") or []:
        state = status.get("state") or ""
        rows.append({
            "name": status.get("context") or "status",
            "kind": "status",
            "status": "in_progress" if state == "pending" else "completed",
            "conclusion": None if state == "pending" else ("success" if state == "success"
                                                            else "failure"),
            "started_at": status.get("created_at"),
            "completed_at": None if state == "pending" else status.get("updated_at"),
            "id": status.get("id"),
        })
    return rows


def measure_branch(repo: str) -> str:
    """The repository URL for `git ls-remote`; the Actions token when present, never printed."""
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    if token:
        return f"https://x-access-token:{token}@github.com/{repo}.git"
    return os.environ.get("CONTROL_GIT_URL") or f"https://github.com/{repo}.git"


def claimed_branches(repo: str) -> list[dict]:
    cp = subprocess.run(["git", "ls-remote", "--heads", measure_branch(repo),
                         "refs/heads/issue/*"],
                        capture_output=True, text=True, timeout=120)
    if cp.returncode != 0:
        raise ControlError(f"git ls-remote: {cp.stderr.strip()[:300]}")
    return parse_issue_branches(cp.stdout)


def stale_claim_reading(
    errors: list[str],
    repo: str,
    claims: list[dict] | None,
    pr_heads: list[str] | None,
    measured: datetime,
) -> list[dict] | None:
    """`wip.stale_claims` rows: the claims with no open PR and no commit in seven days.

    Only claims without an open pull request are read (`gh api repos/{repo}/commits/{sha}`),
    because a branch with an open PR is never stale. A per-claim read failure is named in
    `errors` and passed to the pure function as an unknown date, never as fresh. An unreadable
    claims or open-PR source makes the whole reading `None` (unknown), never an empty list.
    """
    if claims is None:
        return None  # the claims section already named the failure
    if pr_heads is None:
        errors.append("stale claims: the open pull request list could not be read")
        return None
    open_issues = wip.open_pr_issues(pr_heads)
    last_commits: dict[str, str | None] = {}
    for branch in claims:
        if branch["issue"] in open_issues:
            continue
        sha = branch.get("head_sha") or ""

        def commit_date(sha=sha):
            payload = gh_json(["api", f"repos/{repo}/commits/{sha}"])
            commit = payload.get("commit") or {}
            moment = ((commit.get("committer") or {}).get("date")
                      or (commit.get("author") or {}).get("date"))
            if not moment:
                raise ControlError("the commit carries no committer or author date")
            return moment

        try:
            last_commits[sha] = commit_date()
        except (ControlError, subprocess.SubprocessError, json.JSONDecodeError, OSError) as error:
            errors.append(f"stale claims: issue #{branch['issue']} tip date: {error}")
            last_commits[sha] = None
    return wip.stale_claims(claims, pr_heads, last_commits, measured)


def stale_summary(rows: list[dict] | None) -> dict | None:
    """The `wip.stale_claims` shape: `count` is proven-stale only; `items` carries unknowns."""
    if rows is None:
        return None
    return {"count": sum(1 for row in rows if row.get("age_days") is not None), "items": rows}


def source_sha() -> str | None:
    sha = os.environ.get("SOURCE_SHA") or os.environ.get("GITHUB_SHA")
    if not sha:
        try:
            sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True,
                                 text=True, timeout=30).stdout.strip() or None
        except OSError:
            sha = None
    return sha


# ------------------------------------------------------------------------------------ collecting


def coverage_reading(
    errors: list[str],
    seed_path: Path | None = None,
    record_path: Path | None = None,
    exemptions_path: Path | None = None,
) -> dict | None:
    """The seed's declared categories against the committed record, or `None` on any error.

    In scope = the template is mandatory and not `due: false`; an in-scope category with no
    artefact row is a zero. A zero in the exemption table (the embedded baseline from
    `standards_coverage.DEFAULT_EXEMPTIONS` unless a file replaces it) is reported with its
    reason and owning issue, never hidden; an unexempt zero fails `ok`. Any loader failure is
    `None` plus a named error, because the page must render unknown rather than a green.
    """
    try:
        templates = standards_coverage.load_seed(seed_path or standards_coverage.DEFAULT_SEED)
        counts = standards_coverage.load_record(record_path or standards_coverage.DEFAULT_RECORD)
        exemptions = standards_coverage.load_exemptions(exemptions_path)
        scope, zero, exempt = standards_coverage.evaluate(templates, counts, exemptions)
    except Exception as error:  # InputError, and any loader surprise, is a null reading
        errors.append(f"category coverage: {error}")
        return None
    return {
        "schema": standards_coverage.SCHEMA,
        "ok": not zero,
        "categories_total": len(templates),
        "in_scope": len(scope),
        "zero": zero,
        "exemptions": {category: exemptions[category] for category in exempt},
    }


def parse_agreement(returncode: int, stdout: str, errors: list[str]) -> dict:
    """The `record-agreement/v1` envelope, or `{"ok": null, "reason": ...}`.

    A divergence (exit 1) is a genuine reading and is returned as measured, deltas included.
    An unreadable input (exit 2), a missing/mismatched schema or a non-boolean `ok` is
    `ok: null` with the failure named — the page must say unknown, never green.
    """
    try:
        payload = json.loads(stdout)
    except ValueError:
        payload = None
    if (
        not isinstance(payload, dict)
        or payload.get("schema") != AGREEMENT_SCHEMA
        or not isinstance(payload.get("ok"), bool)
    ):
        reason = (
            f"the agreement check printed no parseable {AGREEMENT_SCHEMA} envelope "
            f"(exit {returncode})"
        )
        errors.append(f"record agreement: {reason}")
        return {"ok": None, "reason": reason}
    if returncode == 2:
        reason = str(payload.get("reason") or "an input could not be read")
        errors.append(f"record agreement: {reason}")
        return {"ok": None, "reason": reason}
    if returncode not in (0, 1):
        reason = (
            f"the agreement check exited {returncode}: "
            f"{payload.get('reason') or 'no reason printed'}"
        )
        errors.append(f"record agreement: {reason}")
        return {"ok": None, "reason": reason}
    return payload


def agreement_reading(errors: list[str]) -> dict:
    """Run the agreement check: the live route's canonical record against the pack's export."""
    command = [
        str(AGREEMENT_SCRIPT),
        "--json",
        "--live-url", LIVE_RECORD_URL,
        "--fallback-file", FALLBACK_RECORD_FILE,
    ]
    try:
        cp = subprocess.run(command, capture_output=True, text=True, cwd=REPO_ROOT,
                            timeout=AGREEMENT_TIMEOUT_SECONDS)
    except (subprocess.SubprocessError, OSError) as error:
        reason = f"the agreement check did not run: {error}"
        errors.append(f"record agreement: {reason}")
        return {"ok": None, "reason": reason}
    return parse_agreement(cp.returncode, cp.stdout, errors)


def agreement_not_measured(errors: list[str]) -> dict:
    """The `--skip-live-record` reading: unknown, never agreement and never divergence."""
    reason = "not measured: --skip-live-record, the live record was not read"
    errors.append(f"record agreement: {reason}")
    return {"ok": None, "reason": reason}


def section(errors: list[str], label: str, fn):
    """Run one measurement; an unreadable section is null and named, never fabricated."""
    try:
        return fn()
    except (ControlError, subprocess.SubprocessError, json.JSONDecodeError, OSError) as error:
        errors.append(f"{label}: {error}")
        return None


def collect(repo: str, branch: str, latency_sample: int, measured: datetime,
            live_record: bool = True) -> dict:
    errors: list[str] = []
    pulls = section(errors, "open pull requests",
                    lambda: list_pages(f"repos/{repo}/pulls?state=open&per_page=100"))

    pull_rows = []
    check_counts = {bucket: 0 for bucket in BUCKETS}
    for pull in pulls or []:
        number = pull.get("number")
        head_sha = ((pull.get("head") or {}).get("sha")) or ""
        labels = [label.get("name") for label in pull.get("labels") or [] if label.get("name")]

        def checks_for(sha=head_sha, number=number):
            if not sha:
                raise ControlError(f"pull request #{number} carries no head sha")
            raw = []
            for run in check_run_pages(sha, repo):
                bucket = classify(run.get("status") or "", run.get("conclusion"))
                raw.append({
                    "name": run.get("name") or "unnamed",
                    "kind": "check",
                    "status": run.get("status"),
                    "conclusion": run.get("conclusion"),
                    "bucket": bucket,
                    "started_at": run.get("started_at"),
                    "completed_at": run.get("completed_at"),
                    "id": run.get("id"),
                })
            for status in status_contexts(sha, repo):
                status["bucket"] = classify(status["status"], status["conclusion"])
                raw.append(status)
            return raw

        raw_checks = section(errors, f"checks for #{number}", checks_for)
        if raw_checks is None:
            summary = {"items": [], "counts": None, "state": "unknown"}
        else:
            summary = summarise_checks(raw_checks)
            for bucket, count in summary["counts"].items():
                check_counts[bucket] += count
        pull_rows.append({
            "number": number,
            "title": pull.get("title") or "",
            "head": ((pull.get("head") or {}).get("ref")) or "",
            "head_sha": head_sha,
            "draft": bool(pull.get("draft")),
            "created_at": pull.get("created_at"),
            "labels": labels,
            "hold": "hold" in labels,
            "checks": summary["items"],
            "counts": summary["counts"],
            "state": summary["state"],
        })

    holds = [row for row in pull_rows if row["hold"]]

    units_payload = section(
        errors, "open units",
        lambda: list_pages(f"repos/{repo}/issues?state=open&labels=unit&per_page=100"))
    units = None
    if units_payload is not None:
        by_status: dict[str, int] = {}
        rows = []
        for issue in units_payload:
            if issue.get("pull_request"):
                continue  # the issues endpoint lists pull requests too
            labels = [label.get("name") for label in issue.get("labels") or []
                      if label.get("name")]
            statuses = sorted(label for label in labels if STATUS_LABEL.match(label))
            status = statuses[0] if statuses else "unlabelled"
            by_status[status] = by_status.get(status, 0) + 1
            rows.append({
                "number": issue.get("number"),
                "title": issue.get("title") or "",
                "labels": labels,
                "status": status,
            })
        rows.sort(key=lambda row: row["number"] or 0)
        units = {"open": len(rows), "by_status": dict(sorted(by_status.items())), "items": rows}

    claims = section(errors, "claimed branches", lambda: claimed_branches(repo))

    queue_payload = section(
        errors, "merge queue",
        lambda: gh_json(["api", "graphql", "-f",
                         "query=query { repository(owner: \"%s\", name: \"%s\") { mergeQueue(branch: \"%s\") { entries(first: 100) { nodes { position state enqueuedAt pullRequest { number title headRefName } } } } } }"
                         % tuple(repo.split("/", 1) + [branch])]))

    def queue_rows():
        if queue_payload is None:
            raise ControlError("the merge queue query failed")
        return parse_queue(queue_payload, measured)

    queue = section(errors, "merge queue rows", queue_rows)

    latency_payload = section(
        errors, "merge latency",
        lambda: list_pages(f"repos/{repo}/pulls?state=closed&sort=updated&direction=desc&per_page=100"))

    def latency():
        if latency_payload is None:
            raise ControlError("the closed-pull-request read failed")
        return median_latency(latency_payload, latency_sample)

    latency = section(errors, "merge latency median", latency)

    # The two readings the page must never invent: category coverage and record agreement.
    coverage = coverage_reading(errors)
    agreement = agreement_reading(errors) if live_record else agreement_not_measured(errors)

    pull_heads = [row["head"] for row in pull_rows] if pulls is not None else None
    lanes = lane_numbers(claims, pull_heads)
    stale_rows = section(
        errors, "stale claims",
        lambda: stale_claim_reading(errors, repo, claims, pull_heads, measured),
    )

    return {
        "schema": SCHEMA,
        "measured_at": iso(measured),
        "repo": repo,
        "branch": branch,
        "source_sha": source_sha(),
        "stale_after_seconds": STALE_AFTER_SECONDS,
        "wip": {
            "open_pull_requests": len(pull_rows) if pulls is not None else None,
            "holds": len(holds) if pulls is not None else None,
            "open_units": units["open"] if units else None,
            "claim_branches": len(claims) if claims is not None else None,
            "stale_claims": stale_summary(stale_rows),
            "queue_entries": len(queue) if queue is not None else None,
            "cap": wip.LANE_CAP,
            "active_lanes": len(lanes) if lanes is not None else None,
            "over_cap": (len(lanes) >= wip.LANE_CAP) if lanes is not None else None,
            "failing_pull_requests": sum(1 for row in pull_rows if row["state"] == "failure"),
            "cancelled_only_pull_requests": sum(1 for row in pull_rows
                                                if row["state"] == "cancelled"),
        },
        "coverage": coverage,
        "agreement": agreement,
        "pull_requests": pull_rows if pulls is not None else None,
        "check_counts": check_counts if pulls is not None else None,
        "holds": holds if pulls is not None else None,
        "units": units,
        "claims": ({"branch_count": len(claims), "branches": claims, "stale": stale_rows}
                   if claims is not None else None),
        "merge_queue": {"count": len(queue), "entries": queue} if queue is not None else None,
        "merge_latency": latency,
        "errors": errors,
    }


def collect_claims(repo: str, branch: str, measured: datetime) -> dict:
    """The claims half of the snapshot, for the daily card's stale-claim gate.

    No merge queue, no per-pull-request check runs, no latency sample. The open pull request
    list is still read once, because a claim with an open PR is never stale.
    """
    errors: list[str] = []
    pulls = section(errors, "open pull requests",
                    lambda: list_pages(f"repos/{repo}/pulls?state=open&per_page=100"))
    pull_heads = ([((pull.get("head") or {}).get("ref")) or "" for pull in pulls]
                  if pulls is not None else None)
    claims = section(errors, "claimed branches", lambda: claimed_branches(repo))
    stale_rows = section(
        errors, "stale claims",
        lambda: stale_claim_reading(errors, repo, claims, pull_heads, measured),
    )
    lanes = lane_numbers(claims, pull_heads)
    return {
        "schema": SCHEMA,
        "measured_at": iso(measured),
        "repo": repo,
        "branch": branch,
        "source_sha": source_sha(),
        "stale_after_seconds": STALE_AFTER_SECONDS,
        "wip": {
            "claim_branches": len(claims) if claims is not None else None,
            "stale_claims": stale_summary(stale_rows),
            "cap": wip.LANE_CAP,
            "active_lanes": len(lanes) if lanes is not None else None,
            "over_cap": (len(lanes) >= wip.LANE_CAP) if lanes is not None else None,
        },
        "claims": ({"branch_count": len(claims), "branches": claims, "stale": stale_rows}
                   if claims is not None else None),
        "errors": errors,
    }


def write_atomic(path: Path, payload: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    handle, tmp = tempfile.mkstemp(prefix=".control-", dir=path.parent)
    try:
        with os.fdopen(handle, "w", encoding="utf-8") as stream:
            json.dump(payload, stream, indent=2, sort_keys=True, ensure_ascii=False)
            stream.write("\n")
        os.replace(tmp, path)
    finally:
        if os.path.exists(tmp):
            os.unlink(tmp)


# -------------------------------------------------------------------------------------- self-test


def self_test() -> bool:
    cases: list[tuple[str, bool, str]] = []

    def check(label: str, value: bool, detail: str = "") -> None:
        cases.append((label, value, detail))

    check("cancelled run is cancelled, not failure",
          classify("completed", "cancelled") == "cancelled")
    check("failure is failure", classify("completed", "failure") == "failure")
    check("timed_out is failure", classify("completed", "timed_out") == "failure")
    check("in-progress run has no terminal conclusion",
          classify("in_progress", None) == "in-progress")
    check("queued run is in-progress", classify("queued", None) == "in-progress")
    check("skipped is skipped", classify("completed", "skipped") == "skipped")
    check("success is success", classify("completed", "success") == "success")
    check("an unknown conclusion is unknown", classify("completed", "mystery") == "unknown")

    superseded = [
        {"name": "label-contract", "kind": "check", "status": "completed",
         "conclusion": "cancelled", "completed_at": "2026-12-04T18:07:00Z", "id": 1},
        {"name": "label-contract", "kind": "check", "status": "completed",
         "conclusion": "success", "completed_at": "2026-12-04T18:20:00Z", "id": 2},
        {"name": "checks", "kind": "check", "status": "completed",
         "conclusion": "success", "completed_at": "2026-12-04T18:21:00Z", "id": 3},
    ]
    summary = summarise_checks(superseded)
    check("the latest run per check name wins",
          len(summary["items"]) == 2 and summary["counts"]["success"] == 2,
          json.dumps(summary["counts"]))
    check("a cancelled run is never counted as a failure", summary["counts"]["failure"] == 0)
    check("an all-green pull request reads success", summary["state"] == "success")

    cancelled_only = summarise_checks([
        {"name": "label-contract", "kind": "check", "status": "completed",
         "conclusion": "cancelled", "completed_at": "2026-12-04T18:07:00Z", "id": 1},
        {"name": "checks", "kind": "check", "status": "completed",
         "conclusion": "success", "completed_at": "2026-12-04T18:20:00Z", "id": 2},
    ])
    check("a cancelled-only pull request reads cancelled",
          cancelled_only["state"] == "cancelled" and cancelled_only["counts"]["failure"] == 0)

    running = summarise_checks([
        {"name": "checks", "kind": "check", "status": "in_progress", "conclusion": None,
         "id": 1},
        {"name": "label-contract", "kind": "check", "status": "completed",
         "conclusion": "cancelled", "completed_at": "2026-12-04T18:07:00Z", "id": 2},
    ])
    check("still-running outranks cancelled", running["state"] == "in-progress")

    real_failure = summarise_checks([
        {"name": "checks", "kind": "check", "status": "completed", "conclusion": "failure",
         "completed_at": "2026-12-04T18:07:00Z", "id": 1},
        {"name": "web", "kind": "check", "status": "in_progress", "conclusion": None, "id": 2},
    ])
    check("a real failure outranks in-progress", real_failure["state"] == "failure")

    green_with_skips = summarise_checks([
        {"name": "checks", "kind": "check", "status": "completed", "conclusion": "success",
         "completed_at": "2026-12-04T18:07:00Z", "id": 1},
        {"name": "web", "kind": "check", "status": "completed", "conclusion": "skipped",
         "completed_at": "2026-12-04T18:08:00Z", "id": 2},
    ])
    check("a skipped check beside green checks still reads success",
          green_with_skips["state"] == "success" and green_with_skips["counts"]["skipped"] == 1)
    check("a cancelled check beside green checks does not read success",
          cancelled_only["state"] == "cancelled")

    check("an unreadable pull request has no counts",
          summarise_checks([])["state"] == "unknown")

    # A rerun (higher id) that is still queued/in-progress has completed_at None; ordering by
    # completed_at first let the older completed run win and hid the rerun behind stale state.
    rerun_in_progress = summarise_checks([
        {"name": "checks", "kind": "check", "status": "completed", "conclusion": "failure",
         "started_at": "2026-12-15T10:00:00Z", "completed_at": "2026-12-15T10:05:00Z", "id": 1},
        {"name": "checks", "kind": "check", "status": "in_progress", "conclusion": None,
         "started_at": "2026-12-15T10:10:00Z", "completed_at": None, "id": 2},
    ])
    check("an in-progress rerun supersedes an older completed run",
          len(rerun_in_progress["items"]) == 1
          and rerun_in_progress["items"][0]["id"] == 2
          and rerun_in_progress["state"] == "in-progress",
          json.dumps(rerun_in_progress))
    queued_rerun = summarise_checks([
        {"name": "checks", "kind": "check", "status": "completed", "conclusion": "success",
         "started_at": "2026-12-15T10:00:00Z", "completed_at": "2026-12-15T10:05:00Z", "id": 1},
        {"name": "checks", "kind": "check", "status": "queued", "conclusion": None,
         "started_at": None, "completed_at": None, "id": 2},
    ])
    check("a queued rerun supersedes an older completed success",
          len(queued_rerun["items"]) == 1
          and queued_rerun["items"][0]["id"] == 2
          and queued_rerun["state"] == "in-progress",
          json.dumps(queued_rerun))

    refs = (
        "aaa\trefs/heads/issue/1568-control-page\n"
        "bbb\trefs/heads/issue/12-live-improvement\n"
        "ccc\trefs/heads/main\n"
        "ddd\trefs/heads/lane/other\n"
    )
    branches = parse_issue_branches(refs)
    check("only issue branches are claims",
          [row["issue"] for row in branches] == [12, 1568],
          json.dumps(branches))
    check("a claim carries its head sha", branches[1]["head_sha"] == "aaa")
    check("a claim carries its short ref", branches[1]["ref"] == "issue/1568-control-page")

    measured = parse_iso("2026-12-04T20:00:00Z")
    queue = parse_queue({"data": {"repository": {"mergeQueue": {"entries": {"nodes": [
        {"position": 2, "state": "AWAITING_CHECKS", "enqueuedAt": "2026-12-04T19:30:00Z",
         "pullRequest": {"number": 2, "title": "b", "headRefName": "issue/2-b"}},
        {"position": 1, "state": "AWAITING_CHECKS", "enqueuedAt": "2026-12-04T19:00:00Z",
         "pullRequest": {"number": 1, "title": "a", "headRefName": "issue/1-a"}},
    ]}}}}}, measured)
    check("queue rows are sorted by position",
          [row["number"] for row in queue] == [1, 2])
    check("queue rows carry the wait at measurement", queue[0]["wait_seconds"] == 3600)
    check("a disabled queue is not invented",
          _raises(lambda: parse_queue({"data": {"repository": {"mergeQueue": None}}},
                                      measured)))

    latency = median_latency([
        {"created_at": "2026-12-04T10:00:00Z", "merged_at": "2026-12-04T11:00:00Z"},
        {"created_at": "2026-12-04T10:00:00Z", "merged_at": "2026-12-04T13:00:00Z"},
        {"created_at": "2026-12-04T10:00:00Z", "merged_at": None},
    ], 30)
    check("median merge latency is over merged pull requests only",
          latency["sample_size"] == 2
          and latency["median_open_to_merge_seconds"] == 7200,
          json.dumps(latency))
    check("no merged pull request is unknown, not zero",
          _raises(lambda: median_latency([{"created_at": "2026-12-04T10:00:00Z",
                                           "merged_at": None}], 30)))

    # The WIP cap's lane evidence: a claim branch and an open PR on one issue are one lane, a
    # non-issue head is no lane, and an unread source is unknown, never zero.
    lanes = lane_numbers(
        [{"issue": 1776}, {"issue": 950}],
        ["issue/1776-control-surface", "issue/951-second", "automation/refresh", ""],
    )
    check("active lanes de-duplicate claim branches and PR heads", lanes == [950, 951, 1776],
          json.dumps(lanes))
    check("an unreadable lane source is unknown, not zero", lane_numbers(None, None) is None)
    check("a readable source contributes only its evidence",
          lane_numbers([{"issue": 950}], None) == [950])

    # #2029: the stale-claim reading. A no-PR claim at or beyond seven days is named with its
    # last commit and age; a fresh claim and a branch with an open PR are not; an unreadable
    # date is listed as unknown and is never counted stale.
    stale_now = parse_iso("2026-12-10T12:00:00Z")
    stale_rows = wip.stale_claims(
        [{"issue": 2029, "ref": "issue/2029-stale-claim-surface", "head_sha": "a"},
         {"issue": 2030, "ref": "issue/2030-fresh", "head_sha": "b"},
         {"issue": 2031, "ref": "issue/2031-with-pr", "head_sha": "c"},
         {"issue": 2032, "ref": "issue/2032-unreadable", "head_sha": "d"}],
        ["issue/2031-with-pr"],
        {"a": "2026-12-01T12:00:00Z", "b": "2026-12-09T12:00:00Z",
         "c": "2026-11-01T00:00:00Z", "d": None},
        stale_now,
    )
    summary = stale_summary(stale_rows)
    check("the stale claim is named and the fresh and open-PR claims are not",
          [row["issue"] for row in summary["items"]] == [2029, 2032],
          json.dumps(summary))
    check("a stale claim carries its last commit and age",
          summary["items"][0]["last_commit_at"] == "2026-12-01T12:00:00Z"
          and summary["items"][0]["age_days"] == 9, json.dumps(summary))
    check("an unknown date is listed but never counted stale",
          summary["count"] == 1 and summary["items"][1]["age_days"] is None,
          json.dumps(summary))
    check("an unreadable stale source is unknown, not zero", stale_summary(None) is None)

    # Coverage: a valid seed/record is a reading; a malformed input is null + a named error.
    with tempfile.TemporaryDirectory(prefix="control-coverage-") as raw_tmp:
        tmp = Path(raw_tmp)
        seed = tmp / "seed.json"
        record = tmp / "record.json"
        seed.write_text(json.dumps({"templates": {
            "covered": {"mandatory": True},
            "future": {"mandatory": True, "due": False},
        }}), encoding="utf-8")
        record.write_text(json.dumps({"artefacts": [{"id": "a", "category": "covered"}]}),
                          encoding="utf-8")
        coverage_errors: list[str] = []
        coverage = coverage_reading(coverage_errors, seed, record)
        check("a covered category is a green reading",
              isinstance(coverage, dict) and coverage["ok"] is True
              and coverage["zero"] == [] and coverage["in_scope"] == 1
              and coverage_errors == [], json.dumps(coverage))
        broken = tmp / "broken.json"
        broken.write_text("{not json", encoding="utf-8")
        coverage_errors = []
        check("a malformed coverage input is null, never a green",
              coverage_reading(coverage_errors, broken, record) is None
              and bool(coverage_errors)
              and coverage_errors[0].startswith("category coverage:"),
              json.dumps(coverage_errors))

    # Agreement: a divergence is a reading (deltas included); an unreadable input or an
    # unparseable envelope is `ok: null` with the failure named — never green, never zero.
    divergent = json.dumps({
        "schema": "record-agreement/v1", "ok": False, "live_count": 1801,
        "fallback_count": 1814, "lag": 1852, "fallback_only": ["x"], "canonical_only": [],
        "reason": "the static export leads the canonical record by 13 artefacts",
    })
    agreement_errors: list[str] = []
    agreement = parse_agreement(1, divergent, agreement_errors)
    check("a divergence is returned as measured, not as unknown",
          agreement["ok"] is False and agreement["fallback_only"] == ["x"]
          and agreement_errors == [], json.dumps(agreement))
    agreement_errors = []
    agreement = parse_agreement(
        2,
        json.dumps({"schema": "record-agreement/v1", "ok": False,
                    "reason": "the canonical URL did not answer"}),
        agreement_errors,
    )
    check("an unreadable agreement input is ok: null with the reason named",
          agreement == {"ok": None, "reason": "the canonical URL did not answer"}
          and agreement_errors == ["record agreement: the canonical URL did not answer"],
          json.dumps(agreement))
    agreement_errors = []
    check("an unparseable agreement output is ok: null",
          parse_agreement(0, "not json", agreement_errors)["ok"] is None
          and bool(agreement_errors))
    agreement_errors = []
    agreement = agreement_not_measured(agreement_errors)
    check("a skipped live record is ok: null, named as not measured",
          agreement["ok"] is None and agreement["reason"].startswith("not measured")
          and agreement_errors == [f"record agreement: {agreement['reason']}"],
          json.dumps(agreement))

    passed = 0
    for label, ok, detail in cases:
        if ok:
            passed += 1
        else:
            print(f"FAIL {label}{f' ({detail})' if detail else ''}")
    print(f"control_snapshot: self-test {passed}/{len(cases)}")
    return passed == len(cases)


def _raises(fn) -> bool:
    try:
        fn()
    except ControlError:
        return True
    return False


# ------------------------------------------------------------------------------------------ main


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY",
                                                         "nonagenticai/conveyor"))
    parser.add_argument("--branch", default="main")
    parser.add_argument("--out", help="write the snapshot here (stdout when omitted)")
    parser.add_argument("--latency-sample", type=int, default=30)
    parser.add_argument("--claims-only", action="store_true",
                        help="measure only the claims (the daily PMO card's stale-claim gate)")
    parser.add_argument("--skip-live-record", action="store_true",
                        help="do not read the canonical record from the live site (the CI dry run)")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return 0 if self_test() else 1

    measured = utcnow()
    if args.claims_only:
        payload = collect_claims(args.repo, args.branch, measured)
    else:
        payload = collect(args.repo, args.branch, args.latency_sample, measured,
                          live_record=not args.skip_live_record)
    if args.out:
        write_atomic(Path(args.out), payload)
        target = args.out
    else:
        print(json.dumps(payload, indent=2, sort_keys=True, ensure_ascii=False))
        target = "stdout"

    block = payload["wip"]
    stale = block.get("stale_claims")
    stale_count = stale.get("count") if isinstance(stale, dict) else None
    if args.claims_only:
        print(
            "control_snapshot: {claims} claims ({stale} stale) -> {target}".format(
                claims=block["claim_branches"], stale=stale_count, target=target),
            file=sys.stderr)
    else:
        print(
            "control_snapshot: {prs} open PRs ({fail} failing, {cancel} cancelled-only), "
            "{units} units, {claims} claims ({stale} stale), {queue} queue entries -> "
            "{target}".format(
                prs=block["open_pull_requests"], fail=block["failing_pull_requests"],
                cancel=block["cancelled_only_pull_requests"], units=block["open_units"],
                claims=block["claim_branches"], stale=stale_count,
                queue=block["queue_entries"], target=target),
            file=sys.stderr)
    for error in payload["errors"]:
        print(f"control_snapshot: unknown field — {error}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
