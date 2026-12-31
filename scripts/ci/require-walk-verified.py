#!/usr/bin/env python3
"""Refuse a walk coverage record that does not prove every route and action with executed evidence.

Owner decision 2026-12-17: executed scenario evidence replaces the spec-file and source-seam
proxies. A publishable record must carry:

* summary counts where verified-or-excluded equals every registered route (total minus absent)
  and every action, and is not zero;
* an executed-evidence block with scenario counts, job-backed run ids and the baseline git sha;
* a verified row for each route and action carrying that row's job-backed run id and a
  `passed` result (an approved exclusion carries no run id and counts as covered);
* when `--evidence <walk-evidence.json>` is given, the record agrees with that executed record:
  its job mode, its baseline sha, its scenario counts and its run ids;
* when `--expected-sha` is given, the record's baseline sha equals that run's commit sha.

The guard fails loudly and names what is missing; a proxy-only or zero record cannot reach the
`walk-live` ref.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tempfile
from pathlib import Path
from typing import Any

SHA_RE = re.compile(r"^[0-9a-f]{40}$")


def canonical_scenario_key(key: str) -> str:
    """Canonical `<feature>::<scenario>` key, matching build-walk-coverage and the evidence."""
    if "::" not in key:
        return key.replace("\\", "/")
    feature, name = key.split("::", 1)
    feature = feature.replace("\\", "/")
    while feature.startswith("./"):
        feature = feature[2:]
    marker = "apps/walk/features/"
    if marker in feature:
        feature = marker + feature.split(marker, 1)[1]
    elif feature.startswith("features/"):
        feature = "apps/walk/" + feature
    elif "/" not in feature and feature.endswith(".feature"):
        feature = marker + feature
    return f"{feature}::{name}"


def read_json(path: Path, what: str, problems: list[str]) -> Any | None:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        problems.append(f"missing {what} at {path}: {error}")
    except json.JSONDecodeError as error:
        problems.append(f"{what} at {path} is not JSON: {error}")
    return None


def is_count(value: object) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0


def check_summary(record: dict[str, Any], problems: list[str]) -> None:
    summary = record.get("summary")
    if not isinstance(summary, dict):
        problems.append("missing summary counts")
        return
    route_keys = (
        "routes_total",
        "routes_absent",
        "routes_verified",
        "routes_excluded",
    )
    action_keys = ("actions_total", "actions_verified", "actions_excluded")
    valid_routes = True
    for key in route_keys:
        if not is_count(summary.get(key)):
            problems.append(f"summary.{key} is missing or not a count")
            valid_routes = False
    if valid_routes:
        routes_total = summary["routes_total"]
        routes_absent = summary["routes_absent"]
        registered = routes_total - routes_absent
        covered = summary["routes_verified"] + summary["routes_excluded"]
        if routes_total <= 0:
            problems.append("summary: routes_total is 0; refusing an empty population")
        elif registered <= 0:
            problems.append(
                f"summary: {registered} registered routes (total {routes_total}, absent {routes_absent}); refusing a report-less route record"
            )
        elif covered <= 0:
            problems.append("summary: 0 routes verified or excluded; refusing a zero record")
        elif covered != registered:
            problems.append(
                f"summary: routes verified+excluded {covered} != registered {registered} "
                f"(total {routes_total}, absent {routes_absent})"
            )
        if "routes_verified_or_excluded" in summary:
            if summary["routes_verified_or_excluded"] != covered:
                problems.append(
                    "summary: routes_verified_or_excluded "
                    f"{summary['routes_verified_or_excluded']!r} != {covered}"
                )
    valid_actions = True
    for key in action_keys:
        if not is_count(summary.get(key)):
            problems.append(f"summary.{key} is missing or not a count")
            valid_actions = False
    if valid_actions:
        actions_total = summary["actions_total"]
        covered = summary["actions_verified"] + summary["actions_excluded"]
        if actions_total <= 0:
            problems.append("summary: actions_total is 0; refusing an empty population")
        elif covered <= 0:
            problems.append("summary: 0 actions verified or excluded; refusing a zero record")
        elif covered != actions_total:
            problems.append(
                f"summary: actions verified+excluded {covered} != total {actions_total}"
            )
        if "actions_verified_or_excluded" in summary:
            if summary["actions_verified_or_excluded"] != covered:
                problems.append(
                    "summary: actions_verified_or_excluded "
                    f"{summary['actions_verified_or_excluded']!r} != {covered}"
                )


def check_rows(
    record: dict[str, Any], run_ids: dict[str, str], problems: list[str]
) -> list[tuple[str, str | None]]:
    """Check every route and action row; return (kind, name) pairs the record says are verified."""
    verified: list[tuple[str, str | None]] = []
    for kind, key, name_field in (
        ("route", "routes", "walk"),
        ("action", "actions", "name"),
    ):
        rows = record.get(key)
        if not isinstance(rows, list) or not rows:
            problems.append(f"the record has no {key} rows")
            continue
        for row in rows:
            if not isinstance(row, dict):
                problems.append(f"a {kind} row is not an object")
                continue
            name = row.get(name_field) or row.get("pattern")
            status = row.get("status")
            if status == "excluded":
                continue
            if kind == "route" and status == "absent":
                # A destination owned by a not-yet-started sibling is absent from the walk
                # registry; the summary counts only registered routes (total minus absent).
                continue
            if status != "verified":
                problems.append(
                    f"{kind} {name}: status {status!r} is not verified or excluded"
                )
                continue
            verified.append((kind, name if isinstance(name, str) else None))
            run_id = row.get("run_id")
            if not isinstance(run_id, str) or not run_id.strip():
                problems.append(f"{kind} {name}: verified without a job-backed run id")
            elif run_id.startswith("local-"):
                problems.append(f"{kind} {name}: verified with a non-job run id {run_id}")
            elif run_ids and run_id not in run_ids.values():
                problems.append(
                    f"{kind} {name}: run id {run_id} is not in the executed-evidence record run ids"
                )
            if row.get("result") != "passed":
                problems.append(
                    f"{kind} {name}: verified without a recorded passed result (result {row.get('result')!r})"
                )
    return verified


def check_record(
    record: object,
    evidence_path: str | None = None,
    expected_sha: str | None = None,
) -> list[str]:
    problems: list[str] = []
    if not isinstance(record, dict):
        return ["the coverage record is not a JSON object"]

    check_summary(record, problems)

    evidence = record.get("evidence")
    run_ids: dict[str, str] = {}
    baseline_sha: str | None = None
    if not isinstance(evidence, dict):
        problems.append(
            "missing executed-evidence record block (counts, run ids, baseline sha)"
        )
    else:
        if evidence.get("complete") is not True:
            problems.append("the executed-evidence record is incomplete: the corpus stopped before its end")
        counts = evidence.get("counts")
        if not isinstance(counts, dict):
            problems.append("executed-evidence record has no scenario counts")
        else:
            for key in (
                "scenarios_total",
                "scenarios_passed",
                "scenarios_failed",
                "scenarios_unavailable",
            ):
                if not is_count(counts.get(key)):
                    problems.append(f"executed-evidence counts missing {key}")
            if all(is_count(counts.get(key)) for key in (
                "scenarios_total", "scenarios_passed", "scenarios_failed", "scenarios_unavailable"
            )):
                total = counts["scenarios_total"]
                passed = counts["scenarios_passed"]
                failed = counts["scenarios_failed"]
                unavailable = counts["scenarios_unavailable"]
                if total <= 0:
                    problems.append("executed-evidence counts: scenarios_total is 0")
                if passed <= 0:
                    problems.append("executed-evidence counts: scenarios_passed is 0")
                if passed + failed + unavailable > total:
                    problems.append(
                        "executed-evidence counts: passed+failed+unavailable "
                        f"{passed + failed + unavailable} exceeds total {total}"
                    )
        raw_run_ids = evidence.get("run_ids")
        if not isinstance(raw_run_ids, dict) or not raw_run_ids:
            problems.append("executed-evidence record has no run ids")
        else:
            for scenario, run_id in raw_run_ids.items():
                if not isinstance(scenario, str) or "::" not in scenario:
                    problems.append(
                        f"executed-evidence run_ids carries a malformed scenario key {scenario!r}"
                    )
                    continue
                if not isinstance(run_id, str) or not run_id.strip():
                    problems.append(f"executed-evidence run id for {scenario} is empty")
                    continue
                if run_id.startswith("local-"):
                    problems.append(
                        f"executed-evidence run id for {scenario} is not job-backed: {run_id}"
                    )
                    continue
                run_ids[canonical_scenario_key(scenario)] = run_id
        baseline = evidence.get("baseline_sha")
        baseline_sha = baseline if isinstance(baseline, str) else None

    if baseline_sha is None or not SHA_RE.fullmatch(baseline_sha):
        problems.append("missing baseline sha in the executed-evidence record")
    elif expected_sha is not None:
        if not SHA_RE.fullmatch(expected_sha):
            problems.append(f"expected baseline sha {expected_sha!r} is not a 40-hex sha")
        elif baseline_sha != expected_sha:
            problems.append(
                f"baseline sha mismatch: record {baseline_sha} != run {expected_sha}"
            )

    top_baseline = record.get("baseline")
    if isinstance(top_baseline, dict):
        top_sha = top_baseline.get("git_sha")
        if not isinstance(top_sha, str) or not SHA_RE.fullmatch(top_sha):
            problems.append("missing baseline sha in the coverage record baseline block")
        elif baseline_sha and top_sha != baseline_sha:
            problems.append(
                f"baseline sha mismatch: coverage baseline {top_sha} != "
                f"executed-evidence baseline {baseline_sha}"
            )
        elif expected_sha is not None and top_sha != expected_sha:
            problems.append(
                f"baseline sha mismatch: coverage baseline {top_sha} != run {expected_sha}"
            )

    check_rows(record, run_ids, problems)

    if evidence_path is not None:
        path = Path(evidence_path)
        if not path.is_file():
            problems.append(f"missing executed-evidence record at {evidence_path}")
        else:
            data = read_json(path, "executed-evidence record", problems)
            if isinstance(data, dict):
                mode = data.get("mode")
                if mode != "job":
                    problems.append(
                        f"executed-evidence record {evidence_path}: mode {mode!r} is not job"
                    )
                if data.get("complete") is not True:
                    problems.append(
                        f"executed-evidence record {evidence_path} is incomplete: the corpus stopped before its end"
                    )
                baseline = data.get("baseline")
                file_sha = baseline.get("git_sha") if isinstance(baseline, dict) else None
                if not isinstance(file_sha, str) or not SHA_RE.fullmatch(file_sha):
                    problems.append(
                        f"executed-evidence record {evidence_path}: missing baseline git sha"
                    )
                else:
                    if baseline_sha and file_sha != baseline_sha:
                        problems.append(
                            f"baseline sha mismatch: coverage record {baseline_sha} != "
                            f"executed-evidence record {file_sha}"
                        )
                    if expected_sha is not None and file_sha != expected_sha:
                        problems.append(
                            f"baseline sha mismatch: executed-evidence record {file_sha} != "
                            f"run {expected_sha}"
                        )
                rows = data.get("scenarios")
                if not isinstance(rows, list):
                    problems.append(
                        f"executed-evidence record {evidence_path} has no scenarios list"
                    )
                else:
                    passed = failed = unavailable = 0
                    file_run_ids: dict[str, str] = {}
                    for row in rows:
                        if not isinstance(row, dict):
                            problems.append(
                                f"executed-evidence record {evidence_path} carries a non-object scenario row"
                            )
                            continue
                        scenario = row.get("scenario")
                        result = row.get("result")
                        if result == "passed":
                            passed += 1
                        elif result == "failed":
                            failed += 1
                        elif result == "unavailable":
                            unavailable += 1
                        run_id = row.get("run_id")
                        if isinstance(scenario, str) and "::" in scenario and isinstance(run_id, str) and run_id.strip():
                            file_run_ids[canonical_scenario_key(scenario)] = run_id
                    if isinstance(evidence, dict) and isinstance(evidence.get("counts"), dict):
                        recorded_counts = evidence["counts"]
                        actual = {
                            "scenarios_total": len(rows),
                            "scenarios_passed": passed,
                            "scenarios_failed": failed,
                            "scenarios_unavailable": unavailable,
                        }
                        for key, value in actual.items():
                            if recorded_counts.get(key) != value:
                                problems.append(
                                    f"executed-evidence counts mismatch: record {key} "
                                    f"{recorded_counts.get(key)!r} != evidence {value}"
                                )
                    if run_ids and file_run_ids != run_ids:
                        missing = sorted(set(file_run_ids) - set(run_ids))
                        extra = sorted(set(run_ids) - set(file_run_ids))
                        changed = sorted(
                            key for key in set(file_run_ids) & set(run_ids)
                            if file_run_ids[key] != run_ids[key]
                        )
                        detail = []
                        if missing:
                            detail.append(f"missing from coverage {missing[:5]}")
                        if extra:
                            detail.append(f"not in evidence {extra[:5]}")
                        if changed:
                            detail.append(f"different run id {changed[:5]}")
                        problems.append(
                            "executed-evidence run id mismatch: " + "; ".join(detail)
                        )
    return problems


def self_test() -> int:
    failures: list[str] = []

    def ok(condition: bool, label: str) -> None:
        if not condition:
            failures.append(label)

    baseline = "a" * 40
    other_sha = "b" * 40
    scenario = "apps/walk/features/x.feature::/x opens"

    def evidence_data(**overrides: Any) -> dict[str, Any]:
        data: dict[str, Any] = {
            "schema": 1,
            "complete": True,
            "mode": "job",
            "baseline": {"git_sha": baseline},
            "target": {"origin": "https://walk.example", "identity": "deployed Keycloak login"},
            "features": [{"feature": "apps/walk/features/x.feature", "job_id": "job-1",
                          "status": "succeeded"}],
            "scenarios": [{"scenario": scenario, "run_id": "job-1", "result": "passed",
                           "report": "artifacts/report.json"}],
        }
        data.update(overrides)
        return data

    def record_data(**overrides: Any) -> dict[str, Any]:
        data: dict[str, Any] = {
            "schema": 1,
            "summary": {
                "routes_total": 1,
                "routes_absent": 0,
                "routes_registered": 0,
                "routes_verified": 1,
                "routes_excluded": 0,
                "routes_verified_or_excluded": 1,
                "actions_total": 1,
                "actions_ungrounded": 0,
                "actions_registered": 0,
                "actions_verified": 1,
                "actions_excluded": 0,
                "actions_verified_or_excluded": 1,
            },
            "evidence": {
                "record": "walk-evidence.json",
                "mode": "job",
                "complete": True,
                "baseline_sha": baseline,
                "target": {"origin": "https://walk.example"},
                "counts": {
                    "scenarios_total": 1,
                    "scenarios_passed": 1,
                    "scenarios_failed": 0,
                    "scenarios_unavailable": 0,
                    "scenarios_without_run": 0,
                },
                "run_ids": {scenario: "job-1"},
            },
            "routes": [{
                "pattern": "/x", "walk": "/x", "status": "verified",
                "grounded_scenario": scenario, "run_id": "job-1", "result": "passed",
            }],
            "actions": [{
                "name": "x.read", "status": "verified",
                "grounded_scenario": scenario, "run_id": "job-1", "result": "passed",
            }],
        }
        data.update(overrides)
        return data

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        evidence_file = root / "walk-evidence.json"
        evidence_file.write_text(json.dumps(evidence_data()), encoding="utf-8")

        ok(check_record(record_data(), str(evidence_file), baseline) == [],
           "valid: a complete executed record passes with matching baseline sha")
        ok(check_record(record_data(), str(evidence_file)) == [],
           "valid: a complete record passes without an expected sha")

        proxy = record_data()
        del proxy["evidence"]
        proxy["summary"] = {
            **proxy["summary"],
            "routes_verified": 0,
            "routes_verified_or_excluded": 0,
            "routes_registered": 1,
            "actions_verified": 0,
            "actions_verified_or_excluded": 0,
            "actions_registered": 1,
        }
        proxy["routes"] = [{**proxy["routes"][0], "status": "registered",
                            "run_id": None, "result": None}]
        proxy["actions"] = [{**proxy["actions"][0], "status": "registered",
                             "run_id": None, "result": None}]
        problems = check_record(proxy, str(evidence_file), baseline)
        ok(any("missing executed-evidence record block" in p for p in problems),
           "refuse: proxy record without evidence block is named")
        ok(any("0 routes verified or excluded" in p for p in problems),
           "refuse: zero route count is named")
        ok(any("0 actions verified or excluded" in p for p in problems),
           "refuse: zero action count is named")
        ok(any("route /x: status 'registered'" in p for p in problems),
           "refuse: registered route row is named")
        ok(any("action x.read: status 'registered'" in p for p in problems),
           "refuse: registered action row is named")

        for state in (False, None):
            cut = record_data()
            cut["evidence"] = {**cut["evidence"], "complete": state}
            ok(any("incomplete" in p for p in check_record(cut)),
               f"refuse: a coverage record with complete={state} is named")
            cut_file = root / "cut.json"
            cut_file.write_text(json.dumps(evidence_data(complete=state)), encoding="utf-8")
            ok(any("incomplete" in p for p in check_record(record_data(), str(cut_file))),
               f"refuse: an evidence record with complete={state} is named")

        problems = check_record(record_data(), str(evidence_file), other_sha)
        ok(any("baseline sha mismatch" in p and baseline in p and other_sha in p
               for p in problems),
           "refuse: baseline sha mismatch names both shas")

        no_base = record_data()
        no_base["evidence"] = {**no_base["evidence"], "baseline_sha": None}
        problems = check_record(no_base)
        ok(any("missing baseline sha" in p for p in problems),
           "refuse: missing baseline sha is named")

        no_ids = record_data()
        no_ids["evidence"] = {**no_ids["evidence"], "run_ids": {}}
        problems = check_record(no_ids)
        ok(any("no run ids" in p for p in problems),
           "refuse: missing run ids are named")

        no_counts = record_data()
        no_counts["evidence"] = {**no_counts["evidence"], "counts": None}
        problems = check_record(no_counts)
        ok(any("no scenario counts" in p for p in problems),
           "refuse: missing counts are named")

        named_missing = record_data()
        named_missing["routes"] = [{**named_missing["routes"][0], "run_id": None}]
        problems = check_record(named_missing, str(evidence_file), baseline)
        ok(any("route /x: verified without a job-backed run id" in p for p in problems),
           "refuse: a verified route without run id is named")

        wrong_result = record_data()
        wrong_result["actions"] = [{**wrong_result["actions"][0], "result": "failed"}]
        problems = check_record(wrong_result, str(evidence_file), baseline)
        ok(any("action x.read: verified without a recorded passed result" in p
               for p in problems),
           "refuse: a verified action without a passed result is named")

        missing_evidence = check_record(record_data(), str(root / "nope.json"), baseline)
        ok(any("missing executed-evidence record at" in p for p in missing_evidence),
           "refuse: a missing evidence record file is named")

        local_mode = evidence_data(mode="local")
        local_file = root / "local.json"
        local_file.write_text(json.dumps(local_mode), encoding="utf-8")
        problems = check_record(record_data(), str(local_file), baseline)
        ok(any("mode 'local' is not job" in p for p in problems),
           "refuse: a non-job evidence record mode is named")

        local_run = record_data()
        local_run["routes"] = [{**local_run["routes"][0], "run_id": "local-x-1"}]
        problems = check_record(local_run)
        ok(any("non-job run id local-x-1" in p for p in problems),
           "refuse: a local run id is not job-backed")

        mismatch = evidence_data()
        mismatch["scenarios"] = [{**mismatch["scenarios"][0], "run_id": "job-2"}]
        mismatch_file = root / "mismatch.json"
        mismatch_file.write_text(json.dumps(mismatch), encoding="utf-8")
        problems = check_record(record_data(), str(mismatch_file), baseline)
        ok(any("run id mismatch" in p for p in problems),
           "refuse: run ids disagreeing with the evidence are named")

        mismatch_counts = evidence_data()
        mismatch_counts["scenarios"] = [
            {"scenario": scenario, "run_id": "job-1", "result": "passed"},
            {"scenario": "apps/walk/features/y.feature::/y", "run_id": "job-1",
             "result": "passed"},
        ]
        counts_file = root / "counts.json"
        counts_file.write_text(json.dumps(mismatch_counts), encoding="utf-8")
        problems = check_record(record_data(), str(counts_file), baseline)
        ok(any("counts mismatch" in p for p in problems),
           "refuse: counts disagreeing with the evidence are named")

        # An approved exclusion counts as covered without a run id beside a verified row.
        excluded = record_data()
        excluded["summary"] = {
            **excluded["summary"],
            "routes_total": 2,
            "routes_verified": 1,
            "routes_excluded": 1,
            "routes_verified_or_excluded": 2,
            "actions_total": 2,
            "actions_verified": 1,
            "actions_excluded": 1,
            "actions_verified_or_excluded": 2,
        }
        excluded["routes"] = [
            excluded["routes"][0],
            {"pattern": "/y", "walk": "/y", "status": "excluded",
             "run_id": None, "result": None},
        ]
        excluded["actions"] = [
            excluded["actions"][0],
            {"name": "y.write", "status": "excluded", "run_id": None, "result": None},
        ]
        ok(check_record(excluded) == [],
           "valid: an approved exclusion counts as covered without a run id")

        absent = record_data()
        absent["summary"] = {
            **absent["summary"],
            "routes_total": 2,
            "routes_absent": 1,
            "routes_verified": 1,
            "routes_excluded": 0,
            "routes_verified_or_excluded": 1,
        }
        absent["routes"] = [
            absent["routes"][0],
            {"pattern": "/y", "walk": "/y", "status": "absent",
             "run_id": None, "result": None},
        ]
        ok(check_record(absent) == [],
           "valid: an absent census route is not a publication gap")

    for label in failures:
        print(f"FAIL: {label}")
    print(f"{len(failures)} failing")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "record",
        nargs="?",
        default="docs/evidence/walk-coverage.json",
        help="the coverage record to check (default: docs/evidence/walk-coverage.json)",
    )
    parser.add_argument(
        "--evidence",
        help="the executed walk-evidence.json the record must agree with (counts, run ids, baseline sha)",
    )
    parser.add_argument(
        "--expected-sha",
        help="the run's baseline commit sha the record must match",
    )
    parser.add_argument("--self-test", action="store_true", help="run the guard's offline self-tests")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    problems: list[str] = []
    data = read_json(Path(args.record), "walk coverage record", problems)
    if data is not None:
        problems.extend(check_record(data, args.evidence, args.expected_sha))
    if problems:
        for problem in problems:
            print(f"walk coverage: refuse: {problem}", file=sys.stderr)
        return 1
    summary = data["summary"]
    evidence = data["evidence"]
    routes = summary["routes_total"] - summary["routes_absent"]
    print(
        f"walk coverage: {routes} routes and {summary['actions_total']} actions "
        f"verified-or-excluded from executed evidence; baseline {evidence['baseline_sha']}; "
        f"{len(evidence['run_ids'])} run ids"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
