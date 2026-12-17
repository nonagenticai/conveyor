#!/usr/bin/env python3
"""Execute the walk grounding corpus through `media.run_gherkin` and record its evidence.

`media.run_gherkin` is the application's own restricted browser executor (`apps/media`,
docs/SPEC_V2.md §10.5): a job-backed capability whose per-scenario result is the job's
`report.json`. This harness runs the committed corpus (`apps/walk/features/*.feature`) and
writes `walk-evidence.json` into the evidence directory, one entry per scenario:

    {"scenario": "<feature path>::<scenario name>", "run_id": "<job id>",
     "result": "passed" | "failed" | "unavailable", "report": "<artefact path>",
     "trace": "<artefact path>", "detail": "<failed step's observed state>",
     "reason": "<why an unavailable scenario did not run>"}

`scripts/ci/walk-grounding-check.py --evidence --require-run <dir>` is the reader: it requires
every corpus scenario to carry a run id and result, a failed scenario to carry the report that
shows it, and an unavailable scenario to carry the exact reason. The coverage instrument
(conveyor#1924) joins the same record to the census.

Two execution shapes share the record:

* `--mode job` (default) posts each feature to the deployed `media.run_gherkin` through
  `scripts/programme-record.py` — the same transport the acceptance command uses — reads the
  job back with `jobs.get`, and fetches the attempt's artefacts through the human read path
  `GET /api/jobs/<id>/artefacts/<name>` (a machine-channel bearer from `--token-file`, never
  copied into the record).
* `--mode local` runs the application's own executor binary
  (`conveyor-media-browser --run media.run_gherkin --params <file> --out <dir>`); the
  `report.json` it writes is the same document the job uploads. It is the measured fallback
  when no job can reach the target origin; the record names the mode so a reader is never
  misled about which shape produced a run.

`{{WALK_ORIGIN}}` is substituted with `--origin`; the committed corpus never pins a host.
A scenario that cannot be dispatched is recorded `unavailable` with the exact reason — never
as a pass, and never with an invented run id.

`--login-file` names the JSON login object `{url, username, password, selectors}` the executor
drives once before the first scenario (`RunGherkinIn.login`, sealed by the action in job mode).
It is the deployed Keycloak login; credentials stay in the file and are never written into
`walk-evidence.json` or the feature copies.

Usage:
    python3 scripts/ci/run-walk-gherkin.py --origin http://127.0.0.1:8932 \
        --evidence /tmp/walk-evidence
    python3 scripts/ci/run-walk-gherkin.py --origin http://127.0.0.1:8932 \
        --evidence /tmp/walk-evidence --login-file /run/secrets/walk-login.json
    python3 scripts/ci/run-walk-gherkin.py --origin http://127.0.0.1:8932 \
        --evidence /tmp/walk-evidence --mode local \
        --executor target/debug/conveyor-media-browser

Exit status: 0 every corpus scenario is recorded (passed or failed with its artefacts);
1 one or more scenarios could not be recorded; 2 the corpus or an argument cannot be read.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ORIGIN = "{{WALK_ORIGIN}}"
TERMINAL_ATTEMPT = {"succeeded", "failed", "lost"}
TERMINAL_JOB = {"succeeded", "failed", "dead", "cancelled"}
SCENARIO_RE = re.compile(r"^Scenario:\s*(.+)$")
ROUTE_TAG_RE = re.compile(r"^@route=(.+)$")


class Failure(Exception):
    """A corpus or record that cannot be read at all (exit 2)."""


def now() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def read_corpus(directory: Path) -> list[dict]:
    """The corpus scenarios: `<feature path>::<name>`, its @route tag and its feature text."""
    if not directory.is_dir():
        raise Failure(f"the feature directory {directory} does not exist")
    files = sorted(directory.glob("*.feature"))
    if not files:
        raise Failure(f"no .feature files under {directory}")
    scenarios: list[dict] = []
    for path in files:
        try:
            lines = path.read_text(encoding="utf-8").splitlines()
        except OSError as error:
            raise Failure(f"cannot read {path}: {error}") from error
        feature = None
        current = None
        tags: list[str] = []
        for line in lines:
            stripped = line.strip()
            if stripped.startswith("Feature:"):
                feature = stripped[len("Feature:") :].strip()
                continue
            if stripped.startswith("@"):
                tags = stripped.split()
                continue
            match = SCENARIO_RE.match(stripped)
            if match:
                routes = [t[len("@route=") :] for t in tags if ROUTE_TAG_RE.match(t)]
                current = {
                    "key": f"{path.as_posix()}::{match.group(1).strip()}",
                    "feature": path.as_posix(),
                    "name": match.group(1).strip(),
                    "route": routes[0] if routes else None,
                    "feature_name": feature,
                }
                scenarios.append(current)
                tags = []
        if feature is None:
            raise Failure(f"{path} carries no Feature: line")
    return scenarios


def substitute(text: str, origin: str) -> str:
    if ORIGIN not in text:
        raise Failure("the feature carries no {{WALK_ORIGIN}} token; nothing would be executed")
    return text.replace(ORIGIN, origin)


def read_login(path: str | None) -> dict | None:
    """The login object from `--login-file`, or None when no login was supplied."""
    if path is None:
        return None
    try:
        value = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Failure(f"cannot read the login file {path}: {error}") from error
    if not isinstance(value, dict):
        raise Failure(f"the login file {path} must hold a JSON object")
    return value


def run(command: list[str], stdin: str | None = None, timeout: int | None = None, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command, input=stdin, capture_output=True, text=True, encoding="utf-8", timeout=timeout, env=env
    )


def parse_json_output(text: str) -> dict:
    """The action's JSON from transport output that may carry log lines."""
    stripped = text.strip()
    if not stripped:
        raise Failure("the transport printed no JSON")
    candidates = [stripped] + [
        stripped[offset:]
        for offset, char in enumerate(text)
        if char in "{[" and (offset == 0 or text[offset - 1] == "\n")
    ]
    for candidate in candidates:
        try:
            value = json.loads(candidate)
        except ValueError:
            continue
        if isinstance(value, dict):
            return value
    raise Failure(f"the transport output is not JSON: {stripped[:300]!r}")


def programme_record(args: argparse.Namespace, *record_args: str) -> dict:
    command = [sys.executable, args.programme_record, *record_args]
    completed = run(command, timeout=args.transport_timeout)
    if completed.returncode != 0:
        detail = (completed.stderr or completed.stdout).strip()
        raise Failure(f"programme-record {record_args[0]} exited {completed.returncode}: {detail[:800]}")
    return parse_json_output(completed.stdout)


def enqueue_feature(args: argparse.Namespace, evidence: Path, relative: str, text: str) -> dict:
    """Post one substituted feature to media.run_gherkin and read the job back."""
    stem = Path(relative).stem
    (evidence / "features").mkdir(parents=True, exist_ok=True)
    (evidence / "features" / f"{stem}.feature").write_text(text, encoding="utf-8")
    target = args.origin.rstrip("/") + "/"
    payload = {
        "feature": text,
        "target_url": target,
        "allow_network": True,
        "trace_on_failure": True,
        "screenshot_on_failure": True,
        "timeout_per_test_ms": args.timeout_per_test_ms,
    }
    if getattr(args, "login", None) is not None:
        payload["login"] = args.login
    (evidence / "inputs").mkdir(parents=True, exist_ok=True)
    input_path = evidence / "inputs" / f"{stem}.input.json"
    # Keep the evidence copy credential-free: the login stays in the transport input only.
    recorded = dict(payload)
    if "login" in recorded:
        recorded["login"] = "[redacted]"
    input_path.write_text(json.dumps(recorded, indent=2), encoding="utf-8")
    transport = evidence / "inputs" / f".{stem}.transport.json"
    fd = os.open(transport, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "w", encoding="utf-8") as handle:
        json.dump(payload, handle, indent=2)
    try:
        result = programme_record(
            args,
            "--action",
            "media.run_gherkin",
            "--input",
            f"@{transport}",
            "--read-action",
            "jobs.get",
            "--read-id-from-output",
            "job_id",
            "--evidence",
            str(evidence),
            "--quiet",
        )
    finally:
        transport.unlink(missing_ok=True)
    job_id = result.get("job_id")
    if not isinstance(job_id, str) or not job_id:
        raise Failure(f"media.run_gherkin returned no job_id: {result!r}")
    return {"job_id": job_id, "kind": result.get("kind")}


def read_back(args: argparse.Namespace, job_id: str) -> dict:
    return programme_record(args, "--check", "--action", "jobs.get", "--input", json.dumps({"id": job_id}), "--quiet")


def wait_for_job(args: argparse.Namespace, job_id: str) -> tuple[dict, str | None]:
    """Poll jobs.get until a terminal attempt; return (last read-back, failure reason)."""
    deadline = time.monotonic() + args.job_timeout
    last: dict = {}
    while True:
        last = read_back(args, job_id)
        attempt = last.get("attempt") or {}
        job = last.get("job") or {}
        if attempt.get("status") in TERMINAL_ATTEMPT or job.get("status") in TERMINAL_JOB:
            return last, None
        if time.monotonic() >= deadline:
            status = attempt.get("status") or job.get("status") or "unknown"
            return last, f"the job did not reach a terminal attempt within {args.job_timeout}s (status {status})"
        time.sleep(args.poll_seconds)


def fetch_artefacts(args: argparse.Namespace, evidence: Path, stem: str, job_id: str, listed: list[dict]) -> tuple[dict[str, str], str | None]:
    """Download every listed artefact; return (name -> evidence-relative path, failure reason)."""
    if not args.api_base or not args.token_file:
        return {}, "no --api-base/--token-file: the attempt's artefact bytes were not retrieved"
    try:
        token = Path(args.token_file).read_text(encoding="utf-8").strip()
    except OSError as error:
        return {}, f"cannot read the bearer file {args.token_file}: {error}"
    if not token:
        return {}, f"the bearer file {args.token_file} is empty"
    base = args.api_base.rstrip("/")
    directory = evidence / "artefacts" / stem
    directory.mkdir(parents=True, exist_ok=True)
    saved: dict[str, str] = {}
    for row in listed:
        name = row.get("name") if isinstance(row, dict) else None
        if not isinstance(name, str) or not name:
            continue
        url = f"{base}/api/jobs/{job_id}/artefacts/{urllib.parse.quote(name)}"
        request = urllib.request.Request(url, headers={"Authorization": f"Bearer {token}"})
        try:
            with urllib.request.urlopen(request, timeout=args.transport_timeout) as response:
                body = response.read()
        except urllib.error.HTTPError as error:
            return saved, f"GET {url} answered {error.code}"
        except (urllib.error.URLError, OSError) as error:
            return saved, f"GET {url} failed: {error}"
        (directory / name).write_bytes(body)
        saved[name] = (directory / name).relative_to(evidence).as_posix()
    return saved, None


def report_scenarios(report_path: Path, key_scenarios: list[dict]) -> tuple[list[dict], str | None]:
    """The record entries from one attempt's report.json, or a recorded reason."""
    try:
        report = json.loads(report_path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        return [], f"cannot read the report {report_path}: {error}"
    rows = report.get("scenarios") if isinstance(report, dict) else None
    if not isinstance(rows, list):
        return [], f"the report {report_path} has no scenarios list"
    by_name = {row.get("name"): row for row in rows if isinstance(row, dict)}
    entries: list[dict] = []
    for scenario in key_scenarios:
        row = by_name.get(scenario["name"])
        if row is None:
            entries.append(
                {
                    "scenario": scenario["key"],
                    "run_id": None,
                    "result": "unavailable",
                    "reason": f"the report {report_path.name} carries no scenario {scenario['name']!r}",
                }
            )
            continue
        status = row.get("status")
        entry = {
            "scenario": scenario["key"],
            "run_id": scenario["run_id"],
            "result": "passed" if status == "passed" else "failed",
            "report": scenario["report"],
        }
        if isinstance(row.get("trace"), str) and row["trace"]:
            entry["trace"] = scenario["traces"].get(row["trace"], row["trace"])
        if entry["result"] == "failed":
            failed = [
                step
                for step in row.get("steps", [])
                if isinstance(step, dict) and step.get("status") == "failed"
            ]
            entry["detail"] = (failed[0].get("detail") if failed else "") or "the report names no failed step"
        entries.append(entry)
    return entries, None


def execute_job(args: argparse.Namespace, evidence: Path, corpus: list[dict]) -> tuple[list[dict], list[dict], list[str]]:
    features: dict[str, list[dict]] = {}
    for scenario in corpus:
        features.setdefault(scenario["feature"], []).append(scenario)
    run_rows: list[dict] = []
    entries: list[dict] = []
    failures: list[str] = []
    for relative in sorted(features):
        path = Path(relative)
        stem = path.stem
        text = substitute(path.read_text(encoding="utf-8"), args.origin)
        row: dict = {"feature": relative, "mode": "job"}
        try:
            dispatched = enqueue_feature(args, evidence, relative, text)
            row["job_id"] = dispatched["job_id"]
            last, reason = wait_for_job(args, dispatched["job_id"])
            job = last.get("job") or {}
            attempt = last.get("attempt") or {}
            row["status"] = attempt.get("status") or job.get("status") or "unknown"
            if reason:
                row["error"] = reason
            listed = last.get("artefacts") or []
            row["artefacts"] = listed
            saved, fetch_error = fetch_artefacts(args, evidence, stem, dispatched["job_id"], listed)
            if fetch_error:
                row["error"] = fetch_error
            report = saved.get("report.json")
            if report is None:
                why = row.get("error") or "the attempt produced no report.json artefact"
                for scenario in features[relative]:
                    entries.append(
                        {
                            "scenario": scenario["key"],
                            "run_id": dispatched["job_id"],
                            "result": "unavailable",
                            "reason": f"the per-scenario report was not retrieved: {why}",
                        }
                    )
                failures.append(relative)
            else:
                keyed = [dict(s, run_id=dispatched["job_id"], report=report, traces=saved) for s in features[relative]]
                produced, report_error = report_scenarios(evidence / report, keyed)
                if report_error:
                    for scenario in features[relative]:
                        entries.append(
                            {
                                "scenario": scenario["key"],
                                "run_id": dispatched["job_id"],
                                "result": "unavailable",
                                "reason": report_error,
                            }
                        )
                    failures.append(relative)
                else:
                    entries.extend(produced)
                    row["report"] = report
        except (Failure, OSError, subprocess.TimeoutExpired) as error:
            row["status"] = "unavailable"
            row["error"] = str(error)
            for scenario in features[relative]:
                entries.append(
                    {
                        "scenario": scenario["key"],
                        "result": "unavailable",
                        "reason": str(error),
                    }
                )
            failures.append(relative)
        run_rows.append(row)
    return run_rows, entries, failures


def execute_local(args: argparse.Namespace, evidence: Path, corpus: list[dict]) -> tuple[list[dict], list[dict], list[str]]:
    if not args.executor:
        raise Failure("--mode local needs --executor <path to conveyor-media-browser>")
    features: dict[str, list[dict]] = {}
    for scenario in corpus:
        features.setdefault(scenario["feature"], []).append(scenario)
    run_rows: list[dict] = []
    entries: list[dict] = []
    failures: list[str] = []
    for relative in sorted(features):
        path = Path(relative)
        stem = path.stem
        text = substitute(path.read_text(encoding="utf-8"), args.origin)
        out = evidence / "runs" / stem
        out.mkdir(parents=True, exist_ok=True)
        (evidence / "features").mkdir(parents=True, exist_ok=True)
        (evidence / "features" / f"{stem}.feature").write_text(text, encoding="utf-8")
        payload = {
            "feature": text,
            "target_url": args.origin.rstrip("/") + "/",
            "allow_network": True,
            "trace_on_failure": True,
            "screenshot_on_failure": True,
            "timeout_per_test_ms": args.timeout_per_test_ms,
        }
        run_env: dict[str, str] | None = None
        login_path: Path | None = None
        if getattr(args, "login", None) is not None:
            # The local executor reads `inputs/login.json` from its work directory, the same
            # shape the pod's byte route materialises for the job.
            work = out / "work"
            (work / "inputs").mkdir(parents=True, exist_ok=True)
            login_path = work / "inputs" / "login.json"
            login_path.write_text(json.dumps(args.login, indent=2), encoding="utf-8")
            payload["login"] = "inputs/login.json"
            run_env = {**os.environ, "MEDIA_WORK_DIR": str(work)}
        params = out / f"{stem}.params.json"
        params.write_text(json.dumps(payload, indent=2), encoding="utf-8")
        run_id = f"local-{stem}-{datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%SZ')}"
        row: dict = {"feature": relative, "mode": "local", "job_id": None, "run_id": run_id}
        try:
            completed = run(
                [args.executor, "--run", "media.run_gherkin", "--params", str(params), "--out", str(out)],
                timeout=args.job_timeout,
                env=run_env,
            )
        finally:
            if login_path is not None:
                login_path.unlink(missing_ok=True)
        row["status"] = "succeeded" if completed.returncode == 0 else "failed"
        report = out / "report.json"
        if not report.is_file():
            row["error"] = (completed.stderr or completed.stdout).strip()[:800] or "the executor wrote no report.json"
            for scenario in features[relative]:
                entries.append(
                    {
                        "scenario": scenario["key"],
                        "result": "unavailable",
                        "reason": f"the executor wrote no report.json: {row['error']}",
                    }
                )
            failures.append(relative)
            run_rows.append(row)
            continue
        saved = {"report.json": report.relative_to(evidence).as_posix()}
        for artefact in sorted(out.iterdir()):
            if artefact.name != "report.json" and artefact.is_file():
                saved[artefact.name] = artefact.relative_to(evidence).as_posix()
        row["report"] = saved["report.json"]
        keyed = [dict(s, run_id=run_id, report=saved["report.json"], traces=saved) for s in features[relative]]
        produced, report_error = report_scenarios(report, keyed)
        if report_error:
            for scenario in features[relative]:
                entries.append(
                    {"scenario": scenario["key"], "result": "unavailable", "reason": report_error}
                )
            failures.append(relative)
        else:
            entries.extend(produced)
        run_rows.append(row)
    return run_rows, entries, failures


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Execute the walk grounding corpus through media.run_gherkin and record its evidence."
    )
    parser.add_argument("--origin", required=True, help="the run's target origin ({{WALK_ORIGIN}})")
    parser.add_argument("--evidence", required=True, help="evidence directory to write")
    parser.add_argument("--features", default="apps/walk/features", help="feature directory (default: apps/walk/features)")
    parser.add_argument("--mode", choices=("job", "local"), default="job", help="execution shape (default: job)")
    parser.add_argument("--executor", help="the conveyor-media-browser binary (--mode local)")
    parser.add_argument(
        "--login-file",
        help="JSON login object {url, username, password, selectors} sealed into the job (RunGherkinIn.login)",
    )
    parser.add_argument("--programme-record", default="scripts/programme-record.py", help="the acceptance transport")
    parser.add_argument("--api-base", default=os.environ.get("WALK_API_BASE"), help="API base for artefact downloads")
    parser.add_argument("--token-file", default=os.environ.get("WALK_API_TOKEN_FILE"), help="machine-channel bearer file")
    parser.add_argument("--job-timeout", type=int, default=900, help="seconds to wait for one attempt (default 900)")
    parser.add_argument("--poll-seconds", type=float, default=5.0, help="jobs.get poll interval (default 5)")
    parser.add_argument("--transport-timeout", type=int, default=120, help="seconds for one transport call")
    parser.add_argument("--timeout-per-test-ms", type=int, default=30000, help="per-scenario ceiling (default 30000)")
    parser.add_argument("--json", action="store_true", help="print the record as JSON")
    args = parser.parse_args(argv)

    try:
        corpus = read_corpus(Path(args.features))
        args.login = read_login(args.login_file)
    except Failure as error:
        print(f"run-walk-gherkin: {error}", file=sys.stderr)
        return 2
    evidence = Path(args.evidence)
    evidence.mkdir(parents=True, exist_ok=True)

    try:
        if args.mode == "local":
            run_rows, entries, failures = execute_local(args, evidence, corpus)
        else:
            run_rows, entries, failures = execute_job(args, evidence, corpus)
    except (Failure, OSError) as error:
        print(f"run-walk-gherkin: {error}", file=sys.stderr)
        return 2

    record = {
        "schema": 1,
        "mode": args.mode,
        "target": {
            "origin": args.origin,
            "identity": "dev-auth walk origin" if args.mode == "local" else "deployed media.run_gherkin job",
            "measured_at": now(),
        },
        "features": run_rows,
        "scenarios": sorted(entries, key=lambda entry: entry["scenario"]),
    }
    path = evidence / "walk-evidence.json"
    path.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")

    executed = sum(1 for entry in entries if entry.get("result") in ("passed", "failed"))
    if args.json:
        print(json.dumps(record, indent=2))
    else:
        print(
            f"run-walk-gherkin: {executed} of {len(corpus)} scenarios recorded from "
            f"{len(run_rows)} features through {args.mode} mode; {len(failures)} feature(s) "
            f"with unavailable scenarios; record {path}"
        )
        for row in run_rows:
            if row.get("error"):
                print(f"run-walk-gherkin: {row['feature']}: {row['error']}", file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
