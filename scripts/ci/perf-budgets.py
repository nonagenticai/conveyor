#!/usr/bin/env python3
"""perf-budgets.py — the CI speed budgets and platform evidence, measured and checked.

WHY THIS FILE EXISTS (#2097)
----------------------------
The platform's speed budgets were stated, not measured: warm full validation's best recorded
run was 19m33s against a 15-minute budget; heavy-runner queue p95 and docs-only PR feedback had
no recorded measurement at all. The cache, database and concurrency mechanisms were asserted in
prose. This script reads ONE committed ledger (docs/evidence/platform-perf.json) and answers:

    python3 scripts/ci/perf-budgets.py --check
    python3 scripts/ci/perf-budgets.py --check --budget docs-only
    python3 scripts/ci/perf-budgets.py --check --evidence docs/evidence/platform-perf.json

--check validates the three budgets. --budget restricts the run to one class. --evidence also
validates the cache, database and concurrency evidence rows AND re-reads the workflow and
nextest sources, so a mechanism that disappears from the tree is reported rather than trusted
from a stale ledger.

A budget with NO measured value is UNMEASURED: exit 1, naming the budget. A measured budget over
its limit is a MISS: reported with the run id, exit 0 — the measurement is valid and the miss is
the finding (PERF.3). An over-budget sample is never dropped (PERF.2): the max and the count
over the limit are printed beside the p95.

A row missing its measured value, or with a date that is no date or lies in the future, is exit 1,
and the message names the row. An evidence row older than STALE_DAYS is reported and does not fail
the check: a date must not stop changes that have nothing to do with it. Instead `--age-issue`,
run on a schedule by merge-flow.yml, keeps one issue open while a row is too old.
"""
from __future__ import annotations

import argparse
import json
import math
import re
import subprocess
import sys
from datetime import date, datetime, timezone
from pathlib import Path

LEDGER = "docs/evidence/platform-perf.json"
CLASSES = ("heavy-queue", "warm-full", "docs-only")
STALE_DAYS = 30
AGE_LABEL = "platform-evidence-age"
AGE_TITLE = "The platform measurements are more than 30 days old"

# The CI Postgres pin. The contract is the version (the estate standard is postgres:19); the
# registry prefix is transport — #2451 moved it behind mirror.gcr.io and a literal needle refused
# every merge in the queue. A prefix (or its absence) must not change the verdict; the version must.
PG_IMAGE_PIN = r"PG_IMAGE:\s+\S*postgres:19\b"


class CheckError(Exception):
    """A ledger or evidence problem the check refuses."""


def today_utc() -> date:
    return datetime.now(timezone.utc).date()


def parse_date(value, where: str) -> date:
    try:
        return date.fromisoformat(value)
    except (TypeError, ValueError):
        raise CheckError(f"{where}: missing or invalid date {value!r} (want YYYY-MM-DD)")


def require(mapping, key, where: str):
    if not isinstance(mapping, dict) or key not in mapping:
        raise CheckError(f"{where}: missing {key}")
    return mapping[key]


def require_int(mapping, key, where: str, minimum: int = 0) -> int:
    value = require(mapping, key, where)
    if isinstance(value, bool) or not isinstance(value, int) or value < minimum:
        raise CheckError(f"{where}: {key} must be an integer >= {minimum}, got {value!r}")
    return value


def load(path: str) -> dict:
    try:
        text = Path(path).read_text()
    except FileNotFoundError:
        raise CheckError(f"ledger not found: {path}")
    try:
        doc = json.loads(text)
    except json.JSONDecodeError as exc:
        raise CheckError(f"{path}: invalid JSON: {exc}")
    if not isinstance(doc, dict):
        raise CheckError(f"{path}: the ledger must be a JSON object")
    return doc


def nearest_rank_p95(values: list[int]) -> int:
    ordered = sorted(values)
    rank = max(1, math.ceil(0.95 * len(ordered)))
    return ordered[rank - 1]


def check_budget(doc: dict, cls: str) -> str:
    """Return the one-line verdict; raise CheckError when the budget is unmeasured."""
    budget = (doc.get("budgets") or {}).get(cls)
    if not isinstance(budget, dict):
        raise CheckError(f"UNMEASURED: budget {cls} is absent from the ledger")
    name = budget.get("name") or cls
    limit = require_int(budget, "limit_s", f"budget {cls}", minimum=1)

    if cls == "heavy-queue":
        samples = budget.get("samples") or []
        if not samples:
            raise CheckError(f"UNMEASURED: budget {cls} ({name}) has no queue samples")
        queues = []
        for i, sample in enumerate(samples):
            where = f"budget {cls} sample {i}"
            run_id = require_int(sample, "run_id", where, minimum=1)
            queues.append(require_int(sample, "queue_s", where))
            parse_date(require(sample, "date", where), where)
            require(sample, "job", where)
        p95 = nearest_rank_p95(queues)
        over = sum(1 for q in queues if q > limit)
        verdict = "met" if p95 <= limit else "MISSED"
        note = ""
        if over:
            note = f"; {over}/{len(queues)} sample(s) over the limit, max {max(queues)}s — none dropped"
        return f"{cls}: p95 {p95}s over {len(queues)} samples (limit {limit}s) -> {verdict}{note}"

    best = budget.get("best")
    if not isinstance(best, dict):
        raise CheckError(f"UNMEASURED: budget {cls} ({name}) has no best measurement")
    duration = require_int(best, "duration_s", f"budget {cls} best", minimum=1)
    run_id = require_int(best, "run_id", f"budget {cls} best", minimum=1)
    parse_date(require(best, "date", f"budget {cls} best"), f"budget {cls} best")
    verdict = "met" if duration <= limit else "MISSED"
    if cls == "warm-full":
        shard = require(best, "shard", f"budget {cls} best")
        return (
            f"{cls}: best {duration}s run {run_id} shard {shard} (limit {limit}s) -> {verdict}"
        )
    check = require(best, "first_required_check", f"budget {cls} best")
    return (
        f"{cls}: best {duration}s run {run_id} first required check '{check}' "
        f"(limit {limit}s) -> {verdict}"
    )


def fresh(day: date, where: str, old: list[tuple[str, date]]) -> None:
    """Add a row that is too old to `old`; refuse a date that no measurement can have."""
    age = (today_utc() - day).days
    if age < 0:
        raise CheckError(f"{where}: the date {day} lies in the future")
    if age > STALE_DAYS:
        old.append((where, day))


def read_source(path: str, needles: list[str], where: str) -> None:
    try:
        text = Path(path).read_text()
    except FileNotFoundError:
        raise CheckError(f"{where}: {path} is missing")
    for needle in needles:
        if needle not in text:
            raise CheckError(f"{where}: {path} no longer contains {needle!r}")


def read_source_re(path: str, pattern: str, where: str) -> None:
    try:
        text = Path(path).read_text()
    except FileNotFoundError:
        raise CheckError(f"{where}: {path} is missing")
    if not re.search(pattern, text, re.MULTILINE):
        raise CheckError(f"{where}: {path} no longer matches {pattern!r}")


def check_evidence(doc: dict) -> tuple[list[str], list[tuple[str, date]]]:
    """Validate the evidence; return the verdict lines and the rows that are too old."""
    old: list[tuple[str, date]] = []
    lines: list[str] = []
    evidence = doc.get("evidence")
    if not isinstance(evidence, dict):
        raise CheckError("evidence: the 'evidence' object is missing")

    findings = doc.get("findings") or []
    if not isinstance(findings, list):
        raise CheckError("findings: must be a list")

    # ── cache (PERF.5) ─────────────────────────────────────────────────────────────────────
    cache = evidence.get("cache")
    if not isinstance(cache, dict):
        raise CheckError("evidence cache: missing")
    runs = cache.get("runs") or []
    if len(runs) < 2:
        raise CheckError("evidence cache: needs two consecutive preflight runs, found "
                         f"{len(runs)}")
    for i, run in enumerate(runs):
        where = f"evidence cache run {i}"
        require_int(run, "run_id", where, minimum=1)
        require(run, "workflow", where)
        restore = require(run, "restore", where)
        if restore not in ("hit", "miss"):
            raise CheckError(f"{where}: restore must be hit or miss, got {restore!r}")
        fresh(parse_date(require(run, "date", where), where), where, old)
    sccache = cache.get("sccache")
    if not isinstance(sccache, dict) or sccache.get("state") not in ("hit-rate", "absent"):
        raise CheckError("evidence cache: sccache must carry state hit-rate or absent")
    if sccache["state"] == "hit-rate":
        require_int(sccache, "hit_rate_pct", "evidence cache sccache", minimum=0)
        require_int(sccache, "run_id", "evidence cache sccache", minimum=1)
    else:
        require(sccache, "evidence", "evidence cache sccache")
    docker = cache.get("docker")
    if not isinstance(docker, dict) or docker.get("state") not in ("hit", "absent"):
        raise CheckError("evidence cache: docker must carry state hit or absent")
    require(docker, "evidence", "evidence cache docker")
    require(cache, "save", "evidence cache")
    # the mechanism must still be the one the ledger says it measured
    read_source(
        ".github/workflows/preflight.yml",
        ["nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml@", "cache_shared_key"],
        "evidence cache",
    )
    lines.append(
        "cache: 2 preflight runs recorded (restore "
        + "/".join(run["restore"] for run in runs)
        + "); sccache "
        + sccache["state"]
        + "; docker cache "
        + docker["state"]
    )

    # ── database (PERF.6) ──────────────────────────────────────────────────────────────────
    database = evidence.get("database")
    if not isinstance(database, dict):
        raise CheckError("evidence database: missing")
    image = require(database, "image", "evidence database")
    if image != "postgres:19":
        raise CheckError(
            f"evidence database: image is {image!r}; the estate standard is postgres:19"
        )
    service = database.get("service")
    if not isinstance(service, dict):
        raise CheckError("evidence database: the service row is missing")
    for key in ("start", "readiness", "teardown"):
        require(service, key, "evidence database service")
    require_int(service, "run_id", "evidence database service", minimum=1)
    fresh(parse_date(require(service, "date", "evidence database service"),
                     "evidence database service"), "evidence database service", old)
    guard = database.get("cross_process_guard")
    if not isinstance(guard, dict):
        raise CheckError("evidence database: cross_process_guard is missing")
    require(guard, "mechanism", "evidence database guard")
    require(guard, "advisory_lock", "evidence database guard")
    require(guard, "source", "evidence database guard")
    if not any(f.get("kind") == "database-image-pin" for f in findings):
        raise CheckError(
            "evidence database: a non-19 harness pin must be reported as a finding "
            "(kind database-image-pin)"
        )
    read_source(
        ".github/workflows/ci-public.yml",
        ["docker run -d --rm --name ci-pg", "pg_isready"],
        "evidence database",
    )
    read_source_re(".github/workflows/ci-public.yml", PG_IMAGE_PIN, "evidence database")
    read_source("scripts/db-roles.sql", ["pg_advisory_xact_lock"],
                "evidence database guard")
    lines.append(
        f"database: image {image} (workflow pin); service+teardown run {service['run_id']}; "
        "guard recorded; harness fallback image recorded as a finding"
    )

    # ── concurrency (PERF.7) ──────────────────────────────────────────────────────────────
    concurrency = evidence.get("concurrency")
    if not isinstance(concurrency, dict):
        raise CheckError("evidence concurrency: missing")
    nextest = concurrency.get("nextest")
    if not isinstance(nextest, dict):
        raise CheckError("evidence concurrency: the nextest row is missing")
    for key in ("version", "partition", "test_threads", "groups", "source"):
        require(nextest, key, "evidence concurrency nextest")
    fresh(parse_date(require(nextest, "date", "evidence concurrency nextest"),
                     "evidence concurrency nextest"), "evidence concurrency nextest", old)
    classifier = concurrency.get("classifier")
    if not isinstance(classifier, dict):
        raise CheckError("evidence concurrency: the classifier row is missing")
    for key in ("job", "final_gate", "final_gate_needs", "verdict"):
        require(classifier, key, "evidence concurrency classifier")
    verdict = require(classifier, "verdict", "evidence concurrency classifier")
    require_int(verdict, "run_id", "evidence concurrency verdict", minimum=1)
    require(verdict, "conclusion", "evidence concurrency verdict")
    fresh(parse_date(require(verdict, "date", "evidence concurrency verdict"),
                     "evidence concurrency verdict"), "evidence concurrency verdict", old)
    read_source(
        ".config/nextest.toml", ["test-groups", "max-threads = 1"],
        "evidence concurrency nextest",
    )
    read_source(
        ".github/workflows/ci-public.yml",
        # #3374: the runtime-balanced shard plan replaced `--partition count:N/8` with a
        # per-shard filterset (`--filterset-out` from shard_plan.py); the classifier and checks
        # wiring are unchanged.
        ["NEXTEST_TEST_THREADS", "--filterset-out", "shard_plan.py", "classify:", "checks:"],
        "evidence concurrency classifier",
    )
    lines.append(
        "concurrency: nextest "
        + str(nextest["version"])
        + " bounded (partition "
        + str(nextest["partition"])
        + "), classifier final gate '"
        + str(classifier["final_gate"])
        + "' run "
        + str(verdict["run_id"])
        + " "
        + str(verdict["conclusion"])
    )

    # ── gate text (PERF.8 / PERF.9) ───────────────────────────────────────────────────────
    gate_text = evidence.get("gate_text")
    if not isinstance(gate_text, dict):
        raise CheckError("evidence gate_text: missing")
    no_timers = gate_text.get("no_timers")
    if not isinstance(no_timers, dict):
        raise CheckError("evidence gate_text: the no_timers row is missing")
    scope = require(no_timers, "scope", "evidence gate_text no_timers")
    for needle in ("setInterval", "crates/*/src", "apps/server/src"):
        if needle not in scope:
            raise CheckError(
                f"evidence gate_text no_timers: scope must name the product source ({needle})"
            )
    receipt = Path(require(no_timers, "receipt", "evidence gate_text no_timers"))
    if not receipt.is_file():
        raise CheckError(f"evidence gate_text no_timers: receipt {receipt} is missing")
    receipt_text = receipt.read_text()
    if scope not in receipt_text:
        raise CheckError("evidence gate_text no_timers: the receipt does not record the scope")
    fresh(parse_date(require(no_timers, "date", "evidence gate_text no_timers"),
                     "evidence gate_text no_timers"), "evidence gate_text no_timers", old)
    retired = gate_text.get("rbuild")
    if not isinstance(retired, dict):
        raise CheckError("evidence gate_text: the rbuild row is missing")
    files = retired.get("files") or []
    if len(files) < 2:
        raise CheckError("evidence gate_text rbuild: S19 and S20 must both be listed")
    route = require(retired, "route", "evidence gate_text rbuild")
    if route != ".github/workflows/preflight.yml":
        raise CheckError(
            "evidence gate_text rbuild: the route must name .github/workflows/preflight.yml"
        )
    read_source(
        "docs/plans/slices/S06-control-plane.md",
        [scope, str(receipt)],
        "evidence gate_text no_timers",
    )
    lines.append("gate_text: no-timers scope + receipt recorded; S19/S20 route is preflight.yml")

    return lines, old


def gh(*args: str) -> str:
    return subprocess.run(["gh", *args], capture_output=True, text=True, check=True).stdout


def age_issue(repo: str, old: list[tuple[str, date]], apply: bool) -> str:
    """Keep ONE issue: open while a row is too old, closed once every row is recent."""
    rows = json.loads(gh("issue", "list", "--repo", repo, "--label", AGE_LABEL, "--state", "all",
                         "--limit", "100", "--json", "number,state,body"))
    issue = min(rows, key=lambda row: row["number"]) if rows else None
    is_open = issue is not None and issue["state"].lower() == "open"
    body = "\n".join([
        f"These rows of `{LEDGER}` are more than {STALE_DAYS} days old:",
        "",
        *(f"- {where}: measured on {day}" for where, day in old),
        "",
        "Measure them again on recent runs and record the run numbers and the results. Do not change",
        "a date without a measurement. This issue closes itself once every row is recent.",
    ])
    if old:
        act = "create" if issue is None else "update" if is_open else "reopen"
        if act == "update" and (issue["body"] or "").strip() == body:
            act = "none"
    else:
        act = "close" if is_open else "none"
    if act == "none" or not apply:
        return f"age issue: {act}" + ("" if act == "none" else " (dry run, nothing written)")
    if act == "create":
        gh("label", "create", AGE_LABEL, "--repo", repo, "--force", "--color", "FBCA04",
           "--description", "A platform measurement is too old")
        gh("issue", "create", "--repo", repo, "--title", AGE_TITLE, "--label", AGE_LABEL, "--body", body)
        return "age issue: create"
    number = str(issue["number"])
    if act == "close":
        gh("issue", "close", number, "--repo", repo, "--comment", "Every measurement is recent again.")
    else:
        gh("issue", "edit", number, "--repo", repo, "--body", body)
        if act == "reopen":
            gh("issue", "reopen", number, "--repo", repo)
    return f"age issue: {act} #{number}"


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="check the CI speed budgets and platform evidence")
    parser.add_argument("--check", action="store_true", help="validate the ledger (default)")
    parser.add_argument("--budget", choices=CLASSES, help="restrict the budget check to one class")
    parser.add_argument(
        "--evidence",
        metavar="FILE",
        nargs="?",
        const=LEDGER,
        help="also validate the cache/database/concurrency evidence in FILE",
    )
    parser.add_argument("--age-issue", metavar="REPO",
                        help="keep one issue in REPO while an evidence row is too old")
    parser.add_argument("--apply", action="store_true", help="with --age-issue: write, not only report")
    args = parser.parse_args(argv)
    if not args.check and not args.evidence and not args.age_issue:
        parser.error("nothing to do: pass --check, --evidence and/or --age-issue")

    path = args.evidence or LEDGER
    try:
        doc = load(path)
        wanted = (args.budget,) if args.budget else CLASSES
        lines = [check_budget(doc, cls) for cls in wanted]
        old: list[tuple[str, date]] = []
        if args.evidence or args.age_issue:
            evidence, old = check_evidence(doc)
            lines += evidence
    except CheckError as exc:
        print(f"perf-budgets: {exc}", file=sys.stderr)
        return 1
    for line in lines:
        print(line)
    misses = sum(1 for line in lines if "-> MISSED" in line)
    if misses:
        print(f"perf-budgets: {misses} missed budget(s) recorded above; the measurement is valid")
    for where, day in old:
        print(f"perf-budgets: TOO OLD {where}: measured on {day}, limit {STALE_DAYS} days (reported)")
    if args.age_issue:
        try:
            print(age_issue(args.age_issue, old, args.apply))
        except (subprocess.CalledProcessError, json.JSONDecodeError) as exc:
            print(f"perf-budgets: GitHub call failed: {getattr(exc, 'stderr', None) or exc}", file=sys.stderr)
            return 1
    print("perf-budgets: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
