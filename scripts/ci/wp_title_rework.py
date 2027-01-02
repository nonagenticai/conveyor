#!/usr/bin/env python3
"""Retitle open work-package anchors and `wp:`-labelled task issues to the readable convention.

Owner direction 2026-12-27: "WP UUID" issue naming is terrible — move the UUID to the end of the
title. The convention lives in `scripts/ci/wp_titles.py`:

    WP anchor:  T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - <wp8>
    Task:       T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - IS<index> - <IssueName> - <wp8>

This tool computes the new title for every OPEN issue that carries a `work-package` label (an
anchor) or a valid A3 `wp:<uuid>` label (a task), defaults to a dry-run that performs zero GitHub
writes, applies only `gh issue edit --title`, leaves closed and unlabelled issues untouched, and
is idempotent: a second run plans zero retitles.

IS index: per work package, ordered by issue number among the open task issues (IS0, IS1, ...).
WP index: per project, ordered by (parent phase position, work-package position, uuid).

CLI:
    python3 scripts/ci/wp_title_rework.py --plan PATH [--repo OWNER/NAME] [--json]
    python3 scripts/ci/wp_title_rework.py --plan PATH --issues FILE [--report PATH]
    python3 scripts/ci/wp_title_rework.py --plan PATH --apply [--issues FILE] [--report PATH]
    python3 scripts/ci/wp_title_rework.py --plan PATH --report-check PATH [--json]
Exit codes: 0 ok / report-check passed, 1 report-check gap or apply failure, 2 unreadable input
or usage error.
"""

from __future__ import annotations

import argparse
import collections
import datetime
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any, Callable

sys.path.insert(0, str(Path(__file__).resolve().parent))
import wp_titles  # noqa: E402  (the one readable title model)

SCHEMA = "wp-title-rework/v1"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_REPO = "nonagenticai/conveyor"
ANCHOR_LABEL = "work-package"
WP_LABEL_PREFIX = "wp:"
UUID_RE = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
CONVENTION = {
    "anchor_title": (
        "T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - <wp8>"
    ),
    "task_title": (
        "T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - "
        "IS<index> - <IssueName> - <wp8>"
    ),
    "wp_index": "per project, ordered by (parent phase position, work-package position, uuid)",
    "is_index": "per work package, ordered by issue number",
    "wp8": "first 8 hex characters of the WBS work_package UUID",
}


class InputError(Exception):
    """Unreadable input or usage defect (exit 2)."""


def sha256_file(path: str | Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _load_json(path: str | Path) -> Any:
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise InputError(f"cannot read {path}: {error}") from error


def labels_of(item: dict[str, Any]) -> list[str]:
    names: list[str] = []
    for label in item.get("labels") or []:
        if isinstance(label, str):
            name = label.strip()
        elif isinstance(label, dict) and isinstance(label.get("name"), str):
            name = label["name"].strip()
        else:
            continue
        if name and name not in names:
            names.append(name)
    return names


def normalize_issue(item: dict[str, Any]) -> dict[str, Any]:
    return {
        "number": int(item["number"]),
        "title": str(item.get("title") or ""),
        "state": str(item.get("state") or "").strip().upper(),
        "labels": labels_of(item),
    }


def wp_labels(labels: list[str], titles: wp_titles.TitleModel) -> tuple[list[str], list[str]]:
    """(valid A3 wp uuids, invalid/unknown wp label names) on one issue."""
    valid: list[str] = []
    invalid: list[str] = []
    for label in labels:
        if not label.startswith(WP_LABEL_PREFIX):
            continue
        suffix = label[len(WP_LABEL_PREFIX) :]
        if not UUID_RE.match(suffix) or not titles.has_wp(suffix):
            invalid.append(label)
            continue
        if suffix not in valid:
            valid.append(suffix)
    return valid, invalid


def plan_titles(
    plan: dict[str, Any],
    issues: list[dict[str, Any]],
) -> dict[str, Any]:
    """Pure planning over the open issues: one row per anchor or `wp:`-labelled task issue."""
    titles = wp_titles.build_title_model(plan)
    open_issues = [
        normalize_issue(item)
        for item in issues
        if isinstance(item, dict) and str(item.get("state") or "").strip().upper() == "OPEN"
    ]
    open_issues.sort(key=lambda item: item["number"])

    rows: list[dict[str, Any]] = []
    task_wp_by_issue: dict[int, str] = {}
    for issue in open_issues:
        labels = issue["labels"]
        valid, invalid = wp_labels(labels, titles)
        is_anchor = ANCHOR_LABEL in labels
        if not is_anchor and not valid and not invalid:
            continue  # not an anchor and carries no wp: label at all
        row: dict[str, Any] = {
            "number": issue["number"],
            "title_before": issue["title"],
            "kind": "anchor" if is_anchor else "task",
            "work_package": None,
            "wp_index": None,
            "is_index": None,
            "title_after": None,
            "action": "skip",
            "reason": None,
        }
        if is_anchor:
            if len(valid) != 1:
                row["reason"] = "anchor_no_valid_wp_label" if not valid else "anchor_multiple_wp_labels"
            else:
                wp = valid[0]
                row["work_package"] = wp
                row["wp_index"] = titles.wp_index(wp)
                row["title_after"] = titles.anchor_title(wp)
                row["action"] = "retitle" if row["title_after"] != issue["title"] else "unchanged"
            rows.append(row)
            continue
        # a task issue: exactly one valid A3 wp label resolves it
        if len(valid) == 1:
            task_wp_by_issue[issue["number"]] = valid[0]
            row["work_package"] = valid[0]
            rows.append(row)
        elif valid:
            row["reason"] = "multiple_wp_labels"
            rows.append(row)
        else:
            row["reason"] = "unknown_wp_label"
            rows.append(row)

    indices = wp_titles.task_indices({n: w for n, w in task_wp_by_issue.items()})
    for row in rows:
        if row["kind"] != "task" or not row["work_package"]:
            continue
        wp = row["work_package"]
        is_index = indices[row["number"]]
        identity = titles.identity(wp)
        name = wp_titles.extract_task_name(row["title_before"], identity, wp[:8])
        row["is_index"] = is_index
        row["title_after"] = titles.task_title(wp, is_index, name)
        row["action"] = "retitle" if row["title_after"] != row["title_before"] else "unchanged"

    return {
        "schema": SCHEMA,
        "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "convention": CONVENTION,
        "issues": rows,
        "summary": summarize(rows),
    }


def summarize(rows: list[dict[str, Any]]) -> dict[str, Any]:
    counts: dict[str, Any] = collections.Counter()
    for row in rows:
        counts[f"{row['kind']}_total"] += 1
        counts[f"{row['kind']}_{row['action']}"] += 1
        if row["reason"]:
            counts[f"skip_{row['reason']}"] += 1
    planned = sum(1 for row in rows if row["action"] == "retitle")
    return {
        "issues_examined": len(rows),
        "anchors_total": counts.get("anchor_total", 0),
        "anchors_retitled": counts.get("anchor_retitle", 0),
        "anchors_unchanged": counts.get("anchor_unchanged", 0),
        "anchors_skipped": counts.get("anchor_skip", 0),
        "tasks_total": counts.get("task_total", 0),
        "tasks_retitled": counts.get("task_retitle", 0),
        "tasks_unchanged": counts.get("task_unchanged", 0),
        "tasks_skipped": counts.get("task_skip", 0),
        "planned_retitles": planned,
        "skip_reasons": {
            key[len("skip_") :]: value
            for key, value in sorted(counts.items())
            if key.startswith("skip_")
        },
    }


# --------------------------------------------------------------------------- live IO


def run_gh(argv: list[str]) -> str:
    proc = subprocess.run(["gh", *argv], capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"gh {' '.join(argv)} failed: {proc.stderr.strip()}")
    return proc.stdout


def _flatten_pages(raw: str) -> list[dict[str, Any]]:
    parsed = json.loads(raw or "[]")
    pages: list[Any] = parsed if isinstance(parsed, list) else [parsed]
    items: list[dict[str, Any]] = []
    for page in pages:
        if isinstance(page, list):
            items.extend(it for it in page if isinstance(it, dict))
        elif isinstance(page, dict):
            items.append(page)
    return [it for it in items if "pull_request" not in it]


def load_open_issues(
    repo: str, runner: Callable[[list[str]], str] = run_gh
) -> list[dict[str, Any]]:
    raw = runner(["api", "--paginate", "--slurp", f"repos/{repo}/issues?state=open&per_page=100"])
    return [normalize_issue(item) for item in _flatten_pages(raw)]


def apply_titles(
    rows: list[dict[str, Any]],
    repo: str,
    runner: Callable[[list[str]], str] = run_gh,
) -> dict[str, Any]:
    applied: list[dict[str, Any]] = []
    failed: list[dict[str, Any]] = []
    write_calls = 0
    for row in rows:
        if row["action"] != "retitle":
            continue
        argv = ["issue", "edit", str(row["number"]), "--repo", repo, "--title", row["title_after"]]
        try:
            runner(argv)
            write_calls += 1
            applied.append(
                {"issue": row["number"], "title": row["title_after"], "kind": row["kind"]}
            )
        except RuntimeError as error:
            failed.append({"issue": row["number"], "title": row["title_after"], "error": str(error)})
    return {
        "performed": True,
        "method": "gh issue edit --title",
        "applied_count": len(applied),
        "applied": applied,
        "failed": failed,
        "write_calls": write_calls,
    }


# --------------------------------------------------------------------------- report check


def check_report(report: Any, plan: dict[str, Any]) -> list[str]:
    problems: list[str] = []
    if not isinstance(report, dict):
        return ["report is not a JSON object"]
    if report.get("schema") != SCHEMA:
        problems.append(f"schema is {report.get('schema')!r}, expected {SCHEMA!r}")
    titles = wp_titles.build_title_model(plan)
    rows = report.get("issues")
    if not isinstance(rows, list):
        return problems + ["issues is not a list"]
    numbers: set[int] = set()
    task_indices: dict[str, list[tuple[int, int]]] = collections.defaultdict(list)
    summary = report.get("summary") or {}
    counts: dict[str, Any] = collections.Counter()
    for row in rows:
        if not isinstance(row, dict):
            problems.append("a row is not an object")
            continue
        number = row.get("number")
        if not isinstance(number, int) or isinstance(number, bool):
            problems.append("a row has no integer issue number")
            continue
        if number in numbers:
            problems.append(f"issue #{number} appears twice")
        numbers.add(number)
        kind = row.get("kind")
        action = row.get("action")
        if kind not in ("anchor", "task"):
            problems.append(f"issue #{number} has unknown kind {kind!r}")
            continue
        counts[f"{kind}_total"] += 1
        counts[f"{kind}_{action}"] += 1
        wp = row.get("work_package")
        if wp:
            if not titles.has_wp(wp):
                problems.append(f"issue #{number} names unknown work package {wp!r}")
                continue
            if kind == "anchor":
                expected = titles.anchor_title(wp)
                if row.get("title_after") != expected:
                    problems.append(
                        f"anchor #{number} title_after {row.get('title_after')!r} != {expected!r}"
                    )
                if action == "retitle" and row.get("title_after") == row.get("title_before"):
                    problems.append(f"anchor #{number} is retitle but titles are equal")
            else:
                is_index = row.get("is_index")
                if not isinstance(is_index, int) or isinstance(is_index, bool) or is_index < 0:
                    problems.append(f"task #{number} has no integer is_index")
                    continue
                task_indices[wp].append((number, is_index))
                identity = titles.identity(wp)
                name = wp_titles.extract_task_name(
                    str(row.get("title_after") or ""), identity, wp[:8]
                )
                expected = titles.task_title(wp, is_index, name)
                if row.get("title_after") != expected:
                    problems.append(
                        f"task #{number} title_after {row.get('title_after')!r} != {expected!r}"
                    )
                if not str(row.get("title_after") or "").endswith(wp[:8]):
                    problems.append(f"task #{number} title does not end with the wp8 {wp[:8]}")
        elif action == "retitle":
            problems.append(f"issue #{number} is retitle without a work package")

    for wp, pairs in task_indices.items():
        ordered = sorted(pairs)
        expected_indices = list(range(len(ordered)))
        got = [idx for _, idx in ordered]
        if got != expected_indices:
            problems.append(
                f"task IS indices for {wp} are {got} in issue order, expected {expected_indices}"
            )

    expected_summary = summarize(rows) if rows and all(isinstance(r, dict) for r in rows) else {}
    for key in (
        "issues_examined",
        "anchors_total",
        "anchors_retitled",
        "anchors_unchanged",
        "anchors_skipped",
        "tasks_total",
        "tasks_retitled",
        "tasks_unchanged",
        "tasks_skipped",
        "planned_retitles",
    ):
        if summary.get(key) != expected_summary.get(key):
            problems.append(f"summary.{key} {summary.get(key)!r} != {expected_summary.get(key)!r}")
    return problems


# --------------------------------------------------------------------------- CLI


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--plan", default=DEFAULT_PLAN)
    parser.add_argument("--repo", default=DEFAULT_REPO)
    parser.add_argument("--issues", help="recorded open-issues JSON (offline; default: live gh)")
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--report", help="write the report JSON here")
    parser.add_argument("--report-check", help="check a committed report offline against the plan")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)

    plan_path = Path(args.plan)
    plan = _load_json(plan_path)
    if not isinstance(plan, dict):
        raise InputError(f"plan {plan_path} is not a JSON object")

    if args.report_check:
        report = _load_json(args.report_check)
        problems = check_report(report, plan)
        if problems:
            for problem in problems:
                print(f"GAP: {problem}", file=sys.stderr)
            return 1
        print(f"ok: report matches the plan ({args.report_check})")
        return 0

    if args.issues:
        raw = _load_json(args.issues)
        if not isinstance(raw, list):
            raise InputError(f"--issues {args.issues} is not a JSON list")
        issues = [normalize_issue(item) for item in raw if isinstance(item, dict)]
        source = {"kind": "file", "path": args.issues}
    else:
        issues = load_open_issues(args.repo)
        source = {"kind": "live", "repo": args.repo}

    planned = plan_titles(plan, issues)
    report: dict[str, Any] = {
        "schema": SCHEMA,
        "generated_at": planned["generated_at"],
        "repo": args.repo,
        "plan": {
            "path": str(args.plan),
            "sha256": sha256_file(plan_path),
        },
        "convention": CONVENTION,
        "inputs": {"issues": source},
        "issues": planned["issues"],
        "summary": planned["summary"],
        "dry_run": not args.apply,
        "apply": {
            "performed": False,
            "method": "gh issue edit --title",
            "applied_count": 0,
            "applied": [],
            "failed": [],
            "write_calls": 0,
            "idempotence_rerun": None,
        },
    }

    if args.apply:
        outcome = apply_titles(report["issues"], args.repo)
        report["apply"] = outcome
        report["dry_run"] = False
        # idempotence: re-plan with the new titles; it must plan zero retitles
        after = []
        for item in issues:
            updated = dict(item)
            match = next(
                (row for row in report["issues"] if row["number"] == item["number"]), None
            )
            if match and match.get("title_after"):
                updated["title"] = match["title_after"]
            after.append(updated)
        rerun = plan_titles(plan, after)
        report["apply"]["idempotence_rerun"] = {
            "planned_retitles": rerun["summary"]["planned_retitles"],
            "changed_issues": sum(1 for row in rerun["issues"] if row["action"] == "retitle"),
        }

    if args.report:
        Path(args.report).parent.mkdir(parents=True, exist_ok=True)
        Path(args.report).write_text(json.dumps(report, indent=1) + "\n", encoding="utf-8")

    if args.json:
        print(json.dumps(report, indent=2, ensure_ascii=False))
    else:
        summary = report["summary"]
        print(
            f"{'apply' if args.apply else 'dry-run'}: anchors={summary['anchors_total']} "
            f"retitled={summary['anchors_retitled']} unchanged={summary['anchors_unchanged']} "
            f"skipped={summary['anchors_skipped']} | tasks={summary['tasks_total']} "
            f"retitled={summary['tasks_retitled']} unchanged={summary['tasks_unchanged']} "
            f"skipped={summary['tasks_skipped']} | planned_retitles={summary['planned_retitles']}"
        )
        if args.apply:
            apply_section = report["apply"]
            print(
                f"applied={apply_section['applied_count']} "
                f"failed={len(apply_section['failed'])} "
                f"write_calls={apply_section['write_calls']} "
                f"idempotence_rerun={apply_section['idempotence_rerun']}"
            )
    if args.apply and report["apply"]["failed"]:
        return 1
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except InputError as error:
        print(f"wp_title_rework.py: {error}", file=sys.stderr)
        raise SystemExit(2)
