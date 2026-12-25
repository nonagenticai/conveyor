#!/usr/bin/env python3
"""Merge-queue latency, churn and arming guard (conveyor#3374).

Four read-only instruments over GitHub Actions / merge-queue data:

  * run latency (`--fixture PATH` or `--check-latest-merge-group`): prints the total run wall
    time, the `checks-build` duration, every `checks-shard (N)` duration, the slowest shard
    and its tail above the median;
  * budget check (`--budget-check`, or automatically with `--check-latest-merge-group`):
    exits 1 when checks-build or the shard tail exceeds the budget, naming the offending
    part (defaults: checks-build below 786 s, shard tail within 180 s of the median, total
    wall below 1500 s);
  * re-entry churn (`--churn-fixture PATH` or `--churn-pr N`): per-PR queue removals with
    their failing run/check, re-entry count and total queue wait;
  * arming guard (`--guard-merge-command "gh pr merge <n> --auto"`, `--arm-pr N`): refuses
    to enqueue while the newest preflight run at the PR head SHA is red, naming that run,
    and makes no merge-queue entry.

The offline fixture paths are what the tests drive; every network call is a read-only `gh`
GET except the explicit `--arm-pr` merge (which only runs after the guard passes).

Usage:
    python3 scripts/ci/queue_latency.py --fixture run.json
    python3 scripts/ci/queue_latency.py --fixture run.json --budget-check --budget-checks-build 786
    python3 scripts/ci/queue_latency.py --check-latest-merge-group --budget-checks-build 786
    python3 scripts/ci/queue_latency.py --churn-fixture pr.json
    python3 scripts/ci/queue_latency.py --guard-merge-command "gh pr merge 3296 --auto"
"""

from __future__ import annotations

import argparse
import json
import re
import shlex
import statistics
import subprocess
import sys
from datetime import UTC, datetime
from pathlib import Path
from typing import Any

DEFAULT_REPO = "nonagenticai/conveyor"
DEFAULT_BUDGET_CHECKS_BUILD = 786  # measured 13m06s on merge_group run 51001718637
DEFAULT_BUDGET_SHARD_TAIL = 180  # within 180 s of the median
DEFAULT_BUDGET_TOTAL = 1500  # 25 minutes
RED_CONCLUSIONS = {"failure", "timed_out", "action_required", "startup_failure"}
SHARD_RE = re.compile(r"^checks-shard \((\d+)\)$")
# The queue ref names the PR: gh-readonly-queue/<base>/pr-<n>-<sha>.
QUEUE_PR_RE = re.compile(r"gh-readonly-queue/[^/]+/pr-(?P<n>[0-9]+)-")


def parse_time(value: Any) -> datetime | None:
    if not isinstance(value, str):
        return None
    text = value.strip()
    if not text:
        return None
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        parsed = datetime.fromisoformat(text)
    except ValueError:
        return None
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=UTC)
    return parsed


def _iso(value: datetime | None) -> str | None:
    if value is None:
        return None
    return value.astimezone(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")


def _json_documents(raw: str) -> list[Any]:
    """Decode the concatenated JSON pages `gh api --paginate` emits."""
    decoder = json.JSONDecoder()
    out: list[Any] = []
    index = 0
    length = len(raw)
    while index < length:
        while index < length and raw[index] in " \t\r\n":
            index += 1
        if index >= length:
            break
        try:
            value, index = decoder.raw_decode(raw, index)
        except json.JSONDecodeError:
            break
        out.append(value)
    return out


def _sh(args: list[str], timeout: int = 120) -> subprocess.CompletedProcess[str]:
    try:
        return subprocess.run(args, capture_output=True, text=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired) as exc:
        return subprocess.CompletedProcess(args, 2, "", f"{args[0]}: {exc}")


def gh_json(args: list[str], timeout: int = 120) -> Any:
    cp = _sh(["gh", *args], timeout=timeout)
    if cp.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args[:3])} failed ({cp.returncode}): {cp.stderr.strip()[:300]}")
    text = cp.stdout.strip()
    if not text:
        return None
    try:
        return json.loads(text)
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"gh {' '.join(args[:3])} returned non-JSON: {exc}") from exc


# ── run latency / budget ────────────────────────────────────────────────────────────────────

def _job_name(job: dict[str, Any]) -> str:
    return str(job.get("name") or job.get("job") or "")


def _job_start(job: dict[str, Any]) -> datetime | None:
    return parse_time(job.get("started_at") or job.get("startedAt"))


def _job_end(job: dict[str, Any]) -> datetime | None:
    return parse_time(job.get("completed_at") or job.get("completedAt"))


def _job_duration(job: dict[str, Any]) -> float | None:
    for key in ("duration_seconds", "durationSeconds"):
        value = job.get(key)
        if isinstance(value, (int, float)):
            return float(value)
    start, end = _job_start(job), _job_end(job)
    if start is not None and end is not None:
        return max((end - start).total_seconds(), 0.0)
    return None


def _run_jobs(run: dict[str, Any]) -> list[dict[str, Any]]:
    jobs = run.get("jobs")
    if isinstance(jobs, list):
        return [job for job in jobs if isinstance(job, dict)]
    nested = run.get("run")
    if isinstance(nested, dict) and isinstance(nested.get("jobs"), list):
        return [job for job in nested["jobs"] if isinstance(job, dict)]
    return []


def _run_meta(run: dict[str, Any]) -> dict[str, Any]:
    merged = dict(run)
    nested = run.get("run")
    if isinstance(nested, dict):
        merged.update(nested)
    return merged


def run_report(run: dict[str, Any]) -> dict[str, Any]:
    meta = _run_meta(run)
    jobs = _run_jobs(run)
    checks_build = next((j for j in jobs if _job_name(j) == "checks-build"), None)
    checks_build_s = _job_duration(checks_build) if checks_build is not None else None

    shards: dict[int, float | None] = {}
    for job in jobs:
        match = SHARD_RE.match(_job_name(job))
        if match:
            shards[int(match.group(1))] = _job_duration(job)

    starts = [_job_start(j) for j in jobs]
    ends = [_job_end(j) for j in jobs]
    starts = [t for t in starts if t is not None]
    ends = [t for t in ends if t is not None]
    run_start = parse_time(
        meta.get("run_started_at") or meta.get("runStartedAt") or meta.get("startedAt")
        or meta.get("created_at") or meta.get("createdAt")
    )
    run_end = parse_time(meta.get("updated_at") or meta.get("updatedAt"))
    if run_start is None and starts:
        run_start = min(starts)
    if run_end is None and ends:
        run_end = max(ends)
    total_wall = (
        max((run_end - run_start).total_seconds(), 0.0)
        if run_start is not None and run_end is not None
        else None
    )

    measured = {number: value for number, value in shards.items() if value is not None}
    slowest_shard = None
    slowest_s = None
    median_s = None
    tail_s = None
    if measured:
        slowest_shard = max(measured, key=lambda number: (measured[number], -number))
        slowest_s = measured[slowest_shard]
        median_s = statistics.median(list(measured.values()))
        tail_s = slowest_s - median_s

    return {
        "run_id": meta.get("id") or meta.get("databaseId") or meta.get("run_id") or "",
        "event": meta.get("event") or "",
        "url": meta.get("url") or meta.get("html_url") or "",
        "total_wall_s": total_wall,
        "checks_build_s": checks_build_s,
        "shards": shards,
        "slowest_shard": slowest_shard,
        "slowest_shard_s": slowest_s,
        "median_shard_s": median_s,
        "shard_tail_s": tail_s,
    }


def _fmt_seconds(value: float | None) -> str:
    if value is None:
        return "unmeasured"
    return str(int(round(value)))


def report_lines(report: dict[str, Any]) -> list[str]:
    lines = [
        f"run_id={report['run_id']} event={report['event'] or 'unknown'} "
        f"total_wall_s={_fmt_seconds(report['total_wall_s'])}"
    ]
    if report.get("url"):
        lines.append(f"run_url={report['url']}")
    lines.append(f"checks_build_s={_fmt_seconds(report['checks_build_s'])}")
    for shard in sorted(report["shards"]):
        lines.append(
            f"shard={shard} duration_s={_fmt_seconds(report['shards'][shard])}"
        )
    if report["slowest_shard"] is not None:
        lines.append(
            f"slowest_shard={report['slowest_shard']} "
            f"slowest_shard_s={_fmt_seconds(report['slowest_shard_s'])} "
            f"median_shard_s={_fmt_seconds(report['median_shard_s'])} "
            f"shard_tail_s={_fmt_seconds(report['shard_tail_s'])}"
        )
    else:
        lines.append("slowest_shard=unmeasured")
    return lines


def budget_violations(
    report: dict[str, Any],
    *,
    checks_build_budget: float | None,
    shard_tail_budget: float | None,
    total_budget: float | None,
) -> list[str]:
    violations: list[str] = []
    if checks_build_budget is not None:
        value = report.get("checks_build_s")
        if value is None:
            violations.append("checks-build duration is unmeasured")
        elif value >= checks_build_budget:
            violations.append(
                f"checks-build {int(round(value))}s is not below the {int(round(checks_build_budget))}s budget"
            )
    if shard_tail_budget is not None:
        if report.get("slowest_shard") is None:
            if str(report.get("event") or "").lower() == "merge_group":
                violations.append(
                    "no checks-shard durations measured for the merge_group run; "
                    "cannot verify the shard-tail budget"
                )
        else:
            tail = report.get("shard_tail_s")
            if tail is not None and tail > shard_tail_budget:
                violations.append(
                    f"slowest shard ({report['slowest_shard']}) {int(round(report['slowest_shard_s']))}s "
                    f"is {int(round(tail))}s above the median, over the {int(round(shard_tail_budget))}s shard-tail budget"
                )
    if total_budget is not None:
        wall = report.get("total_wall_s")
        if wall is not None and wall >= total_budget:
            violations.append(
                f"total run wall {int(round(wall))}s is not below the {int(round(total_budget))}s budget"
            )
    return violations


def _load_run_fixture(path: str) -> list[dict[str, Any]]:
    raw = Path(path).read_text(encoding="utf-8")
    data = json.loads(raw)
    if isinstance(data, list):
        return [item for item in data if isinstance(item, dict)]
    if isinstance(data, dict) and isinstance(data.get("runs"), list):
        return [item for item in data["runs"] if isinstance(item, dict)]
    if isinstance(data, dict):
        return [data]
    raise ValueError("fixture is neither a run object nor a list of runs")


def _fetch_latest_merge_group(repo: str) -> dict[str, Any]:
    runs = gh_json(
        [
            "run",
            "list",
            "--repo",
            repo,
            "--workflow",
            "ci-public.yml",
            "--event",
            "merge_group",
            "--status",
            "completed",
            "--limit",
            "10",
            "--json",
            # `gh run list --json` does not accept `runStartedAt` (gh 2.108 rejects it); the
            # list field is `startedAt`, while the REST run object spells it `run_started_at`.
            "databaseId,createdAt,updatedAt,startedAt,headSha,conclusion,url,event",
        ]
    )
    if not isinstance(runs, list) or not runs:
        raise RuntimeError("no completed merge_group run found")
    for listing in runs:
        if not isinstance(listing, dict):
            continue
        run_id = listing.get("databaseId")
        if run_id is None:
            continue
        docs = _json_documents(
            _sh(
                [
                    "gh",
                    "api",
                    f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=100",
                    "--paginate",
                ]
            ).stdout
        )
        jobs: list[dict[str, Any]] = []
        for doc in docs:
            if isinstance(doc, dict) and isinstance(doc.get("jobs"), list):
                jobs.extend(job for job in doc["jobs"] if isinstance(job, dict))
        if not any(_job_name(job) == "checks-build" for job in jobs):
            continue
        merged = dict(listing)
        merged["id"] = run_id
        merged["jobs"] = jobs
        return merged
    raise RuntimeError("no recent completed merge_group run carries a checks-build job")


# ── PR churn ────────────────────────────────────────────────────────────────────────────────

def _event_time(event: dict[str, Any]) -> datetime | None:
    return parse_time(event.get("created_at") or event.get("createdAt"))


def _run_identifier(run: dict[str, Any]) -> str:
    value = run.get("id") or run.get("databaseId") or run.get("database_id")
    return str(value) if value not in (None, "") else "unknown"


def _failed_job_names(run: dict[str, Any]) -> list[str]:
    for key in ("failed_jobs", "failedJobs", "failing_checks", "failingChecks"):
        names = run.get(key)
        if isinstance(names, list) and names:
            return [str(name) for name in names]
    jobs = run.get("jobs")
    if isinstance(jobs, list):
        names = [
            _job_name(job)
            for job in jobs
            if isinstance(job, dict)
            and str(job.get("conclusion") or "").lower() in RED_CONCLUSIONS
        ]
        if names:
            return names
    check = run.get("failing_check") or run.get("failingCheck") or run.get("check")
    if check:
        return [str(check)]
    return []


def _run_matches_pr(run: dict[str, Any], pr: int) -> bool:
    if pr <= 0:
        return True
    branch = str(
        run.get("head_branch") or run.get("headBranch") or run.get("ref") or ""
    )
    match = QUEUE_PR_RE.search(branch)
    if match:
        return int(match.group("n")) == pr
    pulls = run.get("pull_requests") or run.get("pullRequests")
    if isinstance(pulls, list):
        return any(isinstance(p, dict) and int(p.get("number") or 0) == pr for p in pulls)
    return True  # a fixture run without a ref is assumed to belong to the PR


def _correlate_run(
    pr: int,
    removed_at: datetime | None,
    added_at: datetime | None,
    runs: list[dict[str, Any]],
) -> dict[str, Any] | None:
    candidates: list[tuple[float, int, dict[str, Any]]] = []
    for run in runs:
        if not _run_matches_pr(run, pr):
            continue
        conclusion = str(run.get("conclusion") or "").lower()
        if conclusion not in RED_CONCLUSIONS:
            continue
        stamp = (
            parse_time(run.get("updated_at") or run.get("updatedAt"))
            or parse_time(run.get("created_at") or run.get("createdAt"))
            or parse_time(run.get("run_started_at") or run.get("runStartedAt"))
        )
        if stamp is None or removed_at is None:
            continue
        if stamp <= removed_at and (added_at is None or stamp >= added_at):
            try:
                ident = int(_run_identifier(run))
            except ValueError:
                ident = 0
            candidates.append(((removed_at - stamp).total_seconds(), ident, run))
    if not candidates:
        return None
    candidates.sort(key=lambda item: (item[0], -item[1]))
    return candidates[0][2]


def churn_report(
    events: list[dict[str, Any]],
    *,
    pr: int | None = None,
    runs: list[dict[str, Any]] | None = None,
) -> dict[str, Any]:
    indexed = [
        (event, _event_time(event), index)
        for index, event in enumerate(events)
        if isinstance(event, dict)
    ]
    indexed.sort(
        key=lambda item: (
            item[1] is None,
            item[1] or datetime.min.replace(tzinfo=UTC),
            item[2],
        )
    )

    additions = 0
    re_entries = 0
    removals: list[dict[str, Any]] = []
    total_wait = 0.0
    active_start: datetime | None = None
    active_added_at: datetime | None = None
    merged_at: datetime | None = None
    merged = False

    for event, stamp, _index in indexed:
        kind = str(event.get("event") or "")
        if kind == "added_to_merge_queue":
            additions += 1
            if additions > 1:
                re_entries += 1
            if active_start is None:
                active_start = stamp
                active_added_at = stamp
        elif kind == "merged":
            if active_start is not None and stamp is not None:
                total_wait += max((stamp - active_start).total_seconds(), 0.0)
                active_start = None
                active_added_at = None
            merged = True
            merged_at = stamp or merged_at
        elif kind == "removed_from_merge_queue":
            if active_start is not None and stamp is not None:
                wait = max((stamp - active_start).total_seconds(), 0.0)
                total_wait += wait
                failing_run = (
                    event.get("failing_run")
                    or event.get("run_id")
                    or event.get("failingRun")
                    or event.get("run")
                )
                failing_check = (
                    event.get("failing_check")
                    or event.get("failingCheck")
                    or event.get("check")
                    or event.get("failed_check")
                )
                reasons: list[str] = []
                reason = event.get("reason") or event.get("removal_reason")
                if reason:
                    reasons.append(str(reason))
                if failing_run is None or failing_check is None:
                    matched = _correlate_run(
                        pr if pr is not None else 0,
                        stamp,
                        active_added_at,
                        runs or [],
                    )
                    if matched is not None:
                        if failing_run is None:
                            failing_run = matched.get("id") or matched.get("databaseId") \
                                or matched.get("run_id") or matched.get("created_at") \
                                or "unknown"
                        if failing_check is None:
                            names = _failed_job_names(matched)
                            if names:
                                failing_check = names[0]
                                if len(names) > 1:
                                    reasons.append("also failed: " + ", ".join(names[1:]))
                if isinstance(failing_run, dict):
                    failing_run = failing_run.get("id") or failing_run.get("databaseId") or "unknown"
                if isinstance(failing_check, list):
                    failing_check = ", ".join(str(item) for item in failing_check)
                record = {
                    "at": _iso(stamp),
                    "wait_s": int(round(wait)),
                    "failing_run": str(failing_run) if failing_run not in (None, "") else "unknown",
                    "failing_check": str(failing_check) if failing_check not in (None, "") else "unknown",
                }
                if reasons:
                    record["reason"] = "; ".join(reasons)
                removals.append(record)
                active_start = None
                active_added_at = None
            elif merged:
                # GitHub emits removed_from_merge_queue beside merged; that is cleanup, not a churn removal.
                continue

    return {
        "pr": pr,
        "additions": additions,
        "re_entries": re_entries,
        "removals": removals,
        "total_queue_wait_s": int(round(total_wait)),
        "merged_at": _iso(merged_at),
        "merged": merged,
    }


def churn_lines(report: dict[str, Any]) -> list[str]:
    head = f"pr={report['pr'] if report['pr'] is not None else 'unknown'}"
    head += (
        f" additions={report['additions']} re_entries={report['re_entries']}"
        f" removals={len(report['removals'])}"
        f" total_queue_wait_s={report['total_queue_wait_s']}"
    )
    if report.get("merged_at"):
        head += f" merged_at={report['merged_at']}"
    lines = [head]
    for index, removal in enumerate(report["removals"], start=1):
        line = (
            f"removal={index} at={removal['at']} wait_s={removal['wait_s']} "
            f"failing_run={removal['failing_run']} failing_check={removal['failing_check']}"
        )
        if removal.get("reason"):
            line += f" reason={removal['reason']}"
        lines.append(line)
    return lines


def _fetch_pr_timeline(repo: str, pr: int) -> list[dict[str, Any]]:
    cp = _sh(
        [
            "gh",
            "api",
            f"repos/{repo}/issues/{pr}/timeline?per_page=100",
            "--paginate",
        ]
    )
    if cp.returncode != 0:
        raise RuntimeError(f"gh api timeline failed: {cp.stderr.strip()[:300]}")
    events: list[dict[str, Any]] = []
    for doc in _json_documents(cp.stdout):
        if isinstance(doc, list):
            events.extend(item for item in doc if isinstance(item, dict))
        elif isinstance(doc, dict):
            events.append(doc)
    return events


def _fetch_pr_runs(repo: str, pr: int) -> list[dict[str, Any]]:
    cp = _sh(
        [
            "gh",
            "api",
            f"repos/{repo}/actions/runs?event=merge_group&per_page=100",
        ]
    )
    if cp.returncode != 0:
        return []
    try:
        data = json.loads(cp.stdout or "{}")
    except json.JSONDecodeError:
        return []
    raw = data.get("workflow_runs") if isinstance(data, dict) else []
    if not isinstance(raw, list):
        return []
    out: list[dict[str, Any]] = []
    for run in raw:
        if not isinstance(run, dict) or not _run_matches_pr(run, pr):
            continue
        if str(run.get("conclusion") or "").lower() not in RED_CONCLUSIONS:
            continue
        run_id = _run_identifier(run)
        jobs_docs = _json_documents(
            _sh(["gh", "api", f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=100", "--paginate"]).stdout
        )
        jobs: list[dict[str, Any]] = []
        for doc in jobs_docs:
            if isinstance(doc, dict) and isinstance(doc.get("jobs"), list):
                jobs.extend(job for job in doc["jobs"] if isinstance(job, dict))
        enriched = dict(run)
        enriched["jobs"] = jobs
        out.append(enriched)
    return out


# ── arming guard ────────────────────────────────────────────────────────────────────────────

def _flag_value(tokens: list[str], *names: str) -> str | None:
    """The first value for one of `names` (`--repo x` or `--repo=x`), like the hook's `_flag`."""
    for index, token in enumerate(tokens):
        for name in names:
            if token == name and index + 1 < len(tokens):
                return tokens[index + 1]
            if token.startswith(name + "="):
                return token.split("=", 1)[1]
    return None


def parse_merge_command(command: str) -> tuple[str | None, int | None, bool]:
    """(repo, pr, is_merge) for a `gh pr merge ...` command, or (None, None, False) when not one.

    Global options before `pr` (`gh -R owner/repo pr merge 123 --auto`) are parsed like
    `.claude/hooks/block-pr-flags.py::_pr_subcommand`: locate `pr` after the gh command word
    and read `-R`/`--repo` from the prefix as well as the subcommand args. Raises ValueError
    when the command cannot be tokenized so the caller fails closed.

    A merge command with no PR number (`gh pr merge --auto` on the current branch) returns
    `(repo, None, True)`: the caller resolves the number or refuses, never treats it as a no-op.
    """
    try:
        tokens = shlex.split(command)
    except ValueError as exc:
        raise ValueError(f"unparseable merge command: {exc}") from exc
    gh_index = next(
        (i for i, token in enumerate(tokens) if token == "gh" or token.endswith("/gh")),
        None,
    )
    if gh_index is None:
        return None, None, False
    try:
        pr_index = tokens.index("pr", gh_index + 1)
    except ValueError:
        return None, None, False
    if pr_index + 1 >= len(tokens) or tokens[pr_index + 1] not in ("merge",):
        return None, None, False
    args = tokens[pr_index + 2 :]
    repo: str | None = _flag_value(tokens[gh_index + 1 : pr_index], "-R", "--repo")
    pr: int | None = None
    i = 0
    while i < len(args):
        token = args[i]
        if token in ("-R", "--repo") and i + 1 < len(args):
            repo = args[i + 1]
            i += 2
            continue
        if token.startswith("--repo="):
            repo = token.split("=", 1)[1]
            i += 1
            continue
        if token in ("-B", "--body", "-b", "--subject", "-t", "--match-head-commit", "--author-email"):
            i += 2
            continue
        if token.startswith("-"):
            i += 1
            continue
        if pr is None:
            candidate = token.split("/pull/")[-1] if "/pull/" in token else token.lstrip("#")
            if candidate.isdigit():
                pr = int(candidate)
        i += 1
    return repo, pr, True


def preflight_red_run(repo: str, pr: int, head_sha: str | None = None) -> tuple[dict[str, Any] | None, str, str | None]:
    """(red_run, head_sha, error) for the newest non-cancelled completed preflight at the PR head."""
    sha = (head_sha or "").strip().lower()
    if not sha:
        try:
            view = gh_json(
                [
                    "pr",
                    "view",
                    str(pr),
                    "--repo",
                    repo,
                    "--json",
                    "headRefOid,headRefName",
                ]
            )
        except RuntimeError as exc:
            return None, "", str(exc)
        sha = str((view or {}).get("headRefOid") or "").strip().lower()
    if not sha:
        return None, "", f"PR #{pr} has no readable head SHA"
    try:
        runs = gh_json(
            [
                "run",
                "list",
                "--repo",
                repo,
                "--workflow",
                "preflight.yml",
                "--commit",
                sha,
                "--limit",
                "30",
                "--json",
                "databaseId,status,conclusion,headSha,url,createdAt,event",
            ]
        )
    except RuntimeError as exc:
        return None, sha, str(exc)
    if not isinstance(runs, list):
        return None, sha, (
            f"gh run list returned {type(runs).__name__}, not a list of preflight runs"
        )
    if not runs:
        return None, sha, f"no preflight runs found for head {sha}"
    candidates: list[tuple[int, str, dict[str, Any]]] = []
    for run in runs:
        if not isinstance(run, dict):
            continue
        head = str(run.get("headSha") or run.get("head_sha") or sha).strip().lower()
        if head and head != sha:
            continue
        status = str(run.get("status") or "completed").lower()
        if status != "completed":
            continue
        conclusion = str(run.get("conclusion") or "").lower()
        if conclusion == "cancelled":
            continue
        ident = run.get("databaseId") or run.get("id") or 0
        try:
            ident_int = int(ident)
        except (TypeError, ValueError):
            ident_int = 0
        created = str(run.get("createdAt") or run.get("created_at") or "")
        candidates.append((ident_int, created, run))
    if not candidates:
        return None, sha, f"no completed non-cancelled preflight run found at head {sha}"
    candidates.sort(key=lambda item: (item[0], item[1]))
    newest = candidates[-1][2]
    conclusion = str(newest.get("conclusion") or "").lower()
    if conclusion in RED_CONCLUSIONS:
        return newest, sha, None
    if conclusion != "success":
        run_id = newest.get("databaseId") or newest.get("id") or "unknown"
        return None, sha, (
            f"newest preflight run {run_id} at head {sha} concluded "
            f"'{conclusion or 'unknown'}', not 'success'"
        )
    return None, sha, None


def arm_refusal(repo: str, pr: int, head_sha: str | None = None) -> tuple[bool, str]:
    """(allowed, message). Refuses when the PR head's newest preflight run is red."""
    red, sha, error = preflight_red_run(repo, pr, head_sha=head_sha)
    if red is not None:
        run_id = red.get("databaseId") or red.get("id") or "unknown"
        url = red.get("url") or red.get("html_url") or ""
        conclusion = red.get("conclusion") or "failure"
        where = f" ({url})" if url else ""
        return False, (
            f"REFUSED: queue arming refused for PR #{pr} at head {sha}: "
            f"preflight run {run_id}{where} concluded '{conclusion}'. "
            "Fix the preflight failure and push a new head before `gh pr merge --auto`."
        )
    if error:
        return False, (
            f"REFUSED: queue arming refused for PR #{pr}: the head preflight run could not be "
            f"determined ({error}). Resolve the lookup and retry before `gh pr merge --auto`."
        )
    return True, f"arming guard allowed PR #{pr} at head {sha or 'unknown'}: no red preflight run"


# ── CLI ─────────────────────────────────────────────────────────────────────────────────────

def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="merge-queue latency, churn and arming guard")
    parser.add_argument("--repo", default=DEFAULT_REPO)
    parser.add_argument(
        "--fixture",
        "--jobs-json",
        dest="fixture",
        help="a run fixture JSON (or a list of runs) for the latency report",
    )
    parser.add_argument(
        "--check-latest-merge-group",
        action="store_true",
        help="read the latest completed merge_group run via gh and apply the budget",
    )
    parser.add_argument("--budget-check", action="store_true")
    parser.add_argument(
        "--budget-checks-build",
        type=float,
        default=DEFAULT_BUDGET_CHECKS_BUILD,
    )
    parser.add_argument(
        "--budget-shard-tail",
        type=float,
        default=DEFAULT_BUDGET_SHARD_TAIL,
    )
    parser.add_argument("--budget-total", type=float, default=DEFAULT_BUDGET_TOTAL)
    parser.add_argument("--churn-pr", type=int, help="report churn for a PR via gh")
    parser.add_argument("--churn-fixture", help="a PR timeline/run fixture JSON")
    parser.add_argument(
        "--guard-merge-command",
        help="evaluate a `gh pr merge <n> --auto` command against the head preflight",
    )
    parser.add_argument("--arm-pr", type=int, help="guarded `gh pr merge --auto` for a PR")
    parser.add_argument("--head-sha", help="override the PR head SHA (fixtures/tests)")
    args = parser.parse_args(argv)

    if args.guard_merge_command is not None:
        try:
            repo, pr, is_merge = parse_merge_command(args.guard_merge_command)
        except ValueError as exc:
            print(
                "REFUSED: queue arming refused: the merge command could not be parsed "
                f"({exc}); pass a parseable `gh pr merge` command."
            )
            return 1
        if not is_merge:
            print(f"ok: not a gh pr merge command, allowed: {args.guard_merge_command}")
            return 0
        resolved_repo = repo or args.repo
        if pr is None:
            # `gh pr merge --auto` with no number infers the current branch's PR; resolve that
            # number against the same repository and refuse when it cannot be read (fail closed).
            try:
                view = gh_json(
                    ["pr", "view", "--repo", resolved_repo, "--json", "number"]
                )
                pr = int((view or {}).get("number"))
            except (RuntimeError, TypeError, ValueError) as exc:
                print(
                    "REFUSED: queue arming refused: the command names no PR number and the "
                    f"current branch's PR could not be resolved ({exc})."
                )
                return 1
        allowed, message = arm_refusal(resolved_repo, pr, head_sha=args.head_sha)
        print(message)
        return 0 if allowed else 1

    if args.arm_pr is not None:
        allowed, message = arm_refusal(args.repo, args.arm_pr, head_sha=args.head_sha)
        print(message)
        if not allowed:
            return 1
        cp = subprocess.run(
            ["gh", "pr", "merge", str(args.arm_pr), "--repo", args.repo, "--auto"]
        )
        return cp.returncode

    if args.churn_fixture:
        try:
            raw = json.loads(Path(args.churn_fixture).read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            print(f"queue_latency: cannot read {args.churn_fixture}: {exc}", file=sys.stderr)
            return 2
        events: list[dict[str, Any]] = []
        runs: list[dict[str, Any]] = []
        pr = args.churn_pr
        if isinstance(raw, list):
            events = [item for item in raw if isinstance(item, dict)]
        elif isinstance(raw, dict):
            timeline = raw.get("timeline", raw.get("events", []))
            if isinstance(timeline, list):
                events = [item for item in timeline if isinstance(item, dict)]
            raw_runs = raw.get("runs", [])
            if isinstance(raw_runs, list):
                runs = [item for item in raw_runs if isinstance(item, dict)]
            if pr is None and isinstance(raw.get("pr"), int):
                pr = raw["pr"]
        report = churn_report(events, pr=pr, runs=runs)
        for line in churn_lines(report):
            print(line)
        return 0

    if args.churn_pr is not None:
        try:
            events = _fetch_pr_timeline(args.repo, args.churn_pr)
            runs = _fetch_pr_runs(args.repo, args.churn_pr)
        except RuntimeError as exc:
            print(f"queue_latency: {exc}", file=sys.stderr)
            return 2
        report = churn_report(events, pr=args.churn_pr, runs=runs)
        for line in churn_lines(report):
            print(line)
        return 0

    budget_check = args.budget_check or args.check_latest_merge_group
    budgets = {
        "checks_build_budget": args.budget_checks_build,
        "shard_tail_budget": args.budget_shard_tail,
        "total_budget": args.budget_total,
    }
    if args.check_latest_merge_group:
        try:
            runs = [_fetch_latest_merge_group(args.repo)]
        except RuntimeError as exc:
            print(f"queue_latency: {exc}", file=sys.stderr)
            return 2
    elif args.fixture:
        try:
            runs = _load_run_fixture(args.fixture)
        except (OSError, json.JSONDecodeError, ValueError) as exc:
            print(f"queue_latency: cannot read {args.fixture}: {exc}", file=sys.stderr)
            return 2
    else:
        parser.error("choose --fixture, --check-latest-merge-group, --churn-pr, --churn-fixture, --guard-merge-command or --arm-pr")
        return 2

    violations: list[str] = []
    for run in runs:
        report = run_report(run)
        for line in report_lines(report):
            print(line)
        if budget_check:
            violations.extend(budget_violations(report, **budgets))
    if budget_check:
        if violations:
            for violation in violations:
                print(f"FAIL: budget: {violation}")
            return 1
        print(
            "ok: budget: checks-build below "
            f"{int(args.budget_checks_build)}s, slowest shard tail within "
            f"{int(args.budget_shard_tail)}s of the median, total wall below "
            f"{int(args.budget_total)}s"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
