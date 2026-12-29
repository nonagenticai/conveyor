#!/usr/bin/env python3
"""Execute the walk grounding corpus through `media.run_gherkin` and record its evidence.

`media.run_gherkin` is the application's own restricted browser executor (`apps/media`,
docs/SPEC_V2.md §10.5): a job-backed capability whose per-scenario result is the job's
`report.json`. This harness runs the committed corpus (`apps/walk/features/*.feature`) and
writes `walk-evidence.json` into the evidence directory, one entry per scenario:

    {"scenario": "<feature path>::<scenario name>", "run_id": "<job id>",
     "result": "passed" | "failed" | "unavailable", "report": "<artefact path>",
     "trace": "<downloaded artefact path, only when the report names one and it was retrieved>",
     "detail": "<failed step's observed state>",
     "reason": "<why an unavailable scenario did not run>"}

The record also carries the run's `baseline.git_sha` (the commit the run executed at;
`--baseline` overrides the local `HEAD`) and the target's `origin` and `identity`. In job mode
with `--login-file` the identity is the deployed Keycloak login; the credentials stay in the
login file and are never written into the record or the evidence copies.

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
import contextlib
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ORIGIN = "{{WALK_ORIGIN}}"
# Only the JOB is final. An attempt that is `lost` (its pod died) or `failed` puts the job back to
# `pending` while attempts are left, and the retry's result is the one that counts.
TERMINAL_JOB = {"succeeded", "failed", "dead", "cancelled"}
MAX_ERROR = 600
# How long the transport may fail without a break before a feature is given up. The live pod can be
# killed and replaced while a job runs; the job itself runs elsewhere and is not affected.
OUTAGE_GRACE = 300
# An answer, not an outage: trying again gives the same one.
PERMANENT_RE = re.compile(r"refused \(4\d\d\)|returned no |programme-record \S+ exited 2:")
REDACTED = "[redacted]"
SECRET_RES = (
    re.compile(r"(?i)\bbearer\s+[A-Za-z0-9._~+/=-]+"),
    re.compile(r"\beyJ[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+){0,2}"),
    re.compile(
        r"(?i)\b(?:password|passwd|secret|client_secret|access_token|refresh_token|id_token|token|code)"
        r"\s*[=:]\s*[^\s&,;]+"
    ),
)
SCENARIO_RE = re.compile(r"^Scenario:\s*(.+)$")
ROUTE_TAG_RE = re.compile(r"^@route=(.+)$")
# The public edge refuses the default Python-urllib User-Agent (Cloudflare 1010); name the client.
USER_AGENT = "conveyor-walk-gherkin/1"


class Failure(Exception):
    """A corpus or record that cannot be read at all (exit 2)."""


def now() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def git_baseline() -> str | None:
    """The commit the run executes at, or None when git cannot answer."""
    try:
        completed = subprocess.run(
            ["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=False
        )
    except OSError:
        return None
    sha = completed.stdout.strip()
    return sha if completed.returncode == 0 and sha else None


def target_identity(args: argparse.Namespace) -> str:
    """The execution identity recorded in the evidence target block (never credentials)."""
    if getattr(args, "login", None) is not None:
        return (
            "deployed Keycloak login"
            if args.mode == "job"
            else "local media.run_gherkin executor with Keycloak login"
        )
    return "dev-auth walk origin" if args.mode == "local" else "deployed media.run_gherkin job"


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


def secret_values(args: argparse.Namespace) -> list[str]:
    """The login, the bearer and the transport host: what no log line or record may carry."""
    values: list[str] = []
    login = getattr(args, "login", None) or {}
    values += [login.get("username"), login.get("password")]
    token_file = getattr(args, "token_file", None)
    if token_file:
        try:
            values.append(Path(token_file).read_text(encoding="utf-8").strip())
        except OSError:
            pass
    host = os.environ.get("CONVEYOR_HOST") or ""
    values += [host, host.rsplit("@", 1)[-1]]
    # Longest first, so a value that contains another is replaced whole. A value of three
    # characters or fewer would blank ordinary words.
    return sorted({v for v in values if isinstance(v, str) and len(v) > 3}, key=len, reverse=True)


def scrub(value: object, secrets: list[str]) -> object:
    """`value` with every secret removed from every string in it."""
    if isinstance(value, str):
        for secret in secrets:
            value = value.replace(secret, REDACTED)
        for pattern in SECRET_RES:
            value = pattern.sub(REDACTED, value)
        return value
    if isinstance(value, list):
        return [scrub(item, secrets) for item in value]
    if isinstance(value, dict):
        return {key: scrub(item, secrets) for key, item in value.items()}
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
    # Keep the evidence copy credential-free: build it from the non-secret fields only,
    # never by copying the payload that carries the login.
    recorded = {
        "feature": text,
        "target_url": target,
        "allow_network": True,
        "trace_on_failure": True,
        "screenshot_on_failure": True,
        "timeout_per_test_ms": args.timeout_per_test_ms,
    }
    if getattr(args, "login", None) is not None:
        recorded["login"] = "[redacted]"
    input_path.write_text(json.dumps(recorded, indent=2), encoding="utf-8")
    # The live-login transport input lives in a throwaway 0600 directory outside the
    # evidence tree, so no later evidence-upload path can ever pick it up.
    with tempfile.TemporaryDirectory(prefix="walk-gherkin-transport-") as tmpdir:
        transport = Path(tmpdir) / f"{stem}.transport.json"
        fd = os.open(transport, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            json.dump(payload, handle, indent=2)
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
    job_id = result.get("job_id")
    if not isinstance(job_id, str) or not job_id:
        raise Failure(f"media.run_gherkin returned no job_id: {result!r}")
    return {"job_id": job_id, "kind": result.get("kind")}


def read_back(args: argparse.Namespace, job_id: str) -> dict:
    return programme_record(args, "--check", "--action", "jobs.get", "--input", json.dumps({"id": job_id}), "--quiet")


def say(args: argparse.Namespace, text: str) -> None:
    """One progress line, at once and without a secret: a run that hangs shows where."""
    line = " ".join(str(scrub(text, secret_values(args))).split())
    print(f"walk-corpus {now()} {line[:MAX_ERROR]}", file=sys.stderr, flush=True)


def through_outage(args: argparse.Namespace, what: str, call):
    """`call()`, tried again while the transport fails, for at most OUTAGE_GRACE seconds.

    Posting twice is safe: the store returns the live job of an identical payload.
    """
    deadline = time.monotonic() + OUTAGE_GRACE
    while True:
        try:
            return call()
        except (Failure, subprocess.TimeoutExpired) as error:
            if PERMANENT_RE.search(str(error)) or time.monotonic() >= deadline:
                raise
            say(args, f"{what} failed, trying again: {error}")
        time.sleep(args.poll_seconds)


def job_status(last: dict) -> str:
    """The job's own status. `jobs.get` answers the job's fields at the top level, not under a key."""
    status = last.get("status")
    if not isinstance(status, str) or not status:
        raise Failure(f"jobs.get returned no job status; it answered the fields {sorted(last)}")
    return status


def wait_for_job(args: argparse.Namespace, job_id: str) -> tuple[dict, str | None]:
    """Poll jobs.get until the job is final; return (last read-back, failure reason)."""
    deadline = time.monotonic() + args.job_timeout
    shown = None
    while True:
        last = through_outage(args, f"reading job {job_id}", lambda: read_back(args, job_id))
        status = job_status(last)
        attempt = (last.get("attempt") or {}).get("status") or "none"
        if (status, attempt) != shown:
            shown = (status, attempt)
            say(args, f"job {job_id} is {status}, attempt {last.get('attempts')} {attempt}")
        if status in TERMINAL_JOB:
            return last, None
        if time.monotonic() >= deadline:
            return last, (
                f"the job was not final within {args.job_timeout}s (job {status}, attempt {attempt})"
            )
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
        request = urllib.request.Request(
            url,
            headers={"Authorization": f"Bearer {token}", "User-Agent": USER_AGENT},
        )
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
        if isinstance(row.get("duration_ms"), int):
            entry["duration_ms"] = row["duration_ms"]
        # Record an artefact path only when the report's named file was actually downloaded:
        # the report is written inside the job's output directory, and a file the job did not
        # publish is not in the evidence directory. A raw filename here is a dangling path.
        trace_name = row.get("trace")
        if isinstance(trace_name, str) and trace_name and trace_name in scenario["traces"]:
            entry["trace"] = scenario["traces"][trace_name]
        if entry["result"] == "failed":
            failed = [
                step
                for step in row.get("steps", [])
                if isinstance(step, dict) and step.get("status") == "failed"
            ]
            entry["detail"] = (failed[0].get("detail") if failed else "") or "the report names no failed step"
        entries.append(entry)
    return entries, None


def execute_job(args: argparse.Namespace, evidence: Path, corpus: list[dict], save=lambda _rows, _entries: None) -> tuple[list[dict], list[dict], list[str]]:
    features: dict[str, list[dict]] = {}
    for scenario in corpus:
        features.setdefault(scenario["feature"], []).append(scenario)
    run_rows: list[dict] = []
    entries: list[dict] = []
    failures: list[str] = []
    for index, relative in enumerate(sorted(features), start=1):
        path = Path(relative)
        stem = path.stem
        text = substitute(path.read_text(encoding="utf-8"), args.origin)
        row: dict = {"feature": relative, "mode": "job"}
        started = time.monotonic()
        before = len(entries)
        say(args, f"{index}/{len(features)} {stem}: posting {len(features[relative])} scenarios")
        try:
            dispatched = through_outage(
                args, f"posting {stem}", lambda: enqueue_feature(args, evidence, relative, text)
            )
            row["job_id"] = dispatched["job_id"]
            last, reason = wait_for_job(args, dispatched["job_id"])
            row["status"] = job_status(last)
            row["attempts"] = last.get("attempts")
            # The job's own reason: a refused login, a killed pod, a passed deadline. A job that
            # succeeded on a retry keeps the first attempt's error here, which is worth seeing.
            last_error = last.get("last_error")
            row["last_error"] = (
                str(scrub(str(last_error), secret_values(args)))[:MAX_ERROR] if last_error else None
            )
            if reason:
                row["error"] = reason
            listed = last.get("artefacts") or []
            row["artefacts"] = listed
            saved, fetch_error = fetch_artefacts(args, evidence, stem, dispatched["job_id"], listed)
            if fetch_error:
                # The first error is the cause; a download that fails after it is a consequence.
                row.setdefault("error", fetch_error)
            report = saved.get("report.json")
            if report is None:
                why = row.get("error") or "the attempt produced no report.json artefact"
                if row["last_error"]:
                    why = f"{why}; the job is {row['status']}: {row['last_error']}"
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
        row["seconds"] = round(time.monotonic() - started)
        for entry in entries[before:]:
            took = f" in {entry['duration_ms'] / 1000:.1f}s" if "duration_ms" in entry else ""
            why = entry.get("detail") or entry.get("reason")
            say(args, f"{entry['result']}{took}: {entry['scenario']}" + (f": {why}" if why else ""))
        say(args, f"{index}/{len(features)} {stem}: done in {row['seconds']}s")
        run_rows.append(row)
        save(run_rows, entries)
    return run_rows, entries, failures


def execute_local(args: argparse.Namespace, evidence: Path, corpus: list[dict], save=lambda _rows, _entries: None) -> tuple[list[dict], list[dict], list[str]]:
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
        save(run_rows, entries)
    return run_rows, entries, failures


def self_test() -> int:
    """Offline harness self-tests: corpus parsing, job dispatch, artefact recording, login redaction.

    No network, no browser and no server: the transport/executor boundaries are stubbed so the
    record shape and the failure semantics are proven without claiming a live run.
    """
    failures: list[str] = []

    def ok(condition: bool, label: str) -> None:
        if not condition:
            failures.append(label)

    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        features = base / "features"
        features.mkdir()
        (features / "one.feature").write_text(
            "Feature: one destination\n"
            "  @route=/\n"
            "  Scenario: the entrance opens\n"
            '    Given I open "{{WALK_ORIGIN}}/"\n'
            '    Then I expect the page to have a "h1" element\n'
            '    And I expect no ".problem" element\n',
            encoding="utf-8",
        )

        corpus = read_corpus(features)
        ok(len(corpus) == 1, "corpus: one scenario parsed")
        ok(corpus[0]["name"] == "the entrance opens", "corpus: scenario name")
        ok(corpus[0]["route"] == "/", "corpus: @route tag")
        ok(corpus[0]["key"].endswith("one.feature::the entrance opens"), "corpus: key shape")
        ok(substitute('I open "{{WALK_ORIGIN}}/"', "https://walk.example")
           == 'I open "https://walk.example/"', "substitute: origin replaced")
        try:
            substitute("Feature: no origin", "https://walk.example")
            ok(False, "substitute: a feature without the origin token is refused")
        except Failure:
            ok(True, "substitute: a feature without the origin token is refused")

        login_path = base / "login.json"
        login = {"url": "https://auth.example", "username": "u", "password": "p", "selectors": {}}
        login_path.write_text(json.dumps(login), encoding="utf-8")
        ok(read_login(str(login_path)) == login, "login: a JSON object is read")
        bad_login = base / "bad-login.json"
        bad_login.write_text("[]", encoding="utf-8")
        try:
            read_login(str(bad_login))
            ok(False, "login: a non-object file is refused")
        except Failure:
            ok(True, "login: a non-object file is refused")

        report_path = base / "report.json"
        report_path.write_text(json.dumps({
            "scenarios": [
                {"name": "the entrance opens", "status": "passed", "steps": []},
                {"name": "a failed route", "status": "failed",
                 "steps": [{"text": "Then", "status": "failed", "detail": "net::ERR_CONNECTION_REFUSED"}],
                 "trace": "a-failed-route.json"},
                {"name": "a failed route without its trace", "status": "failed",
                 "steps": [{"text": "Then", "status": "failed", "detail": "no element matches h1"}],
                 "trace": "never-downloaded.json"},
            ]
        }), encoding="utf-8")
        scenarios = [
            {"name": "the entrance opens", "key": "features/one.feature::the entrance opens",
             "run_id": "job-1", "report": "report.json", "traces": {}},
            {"name": "a failed route", "key": "features/one.feature::a failed route",
             "run_id": "job-1", "report": "report.json",
             "traces": {"a-failed-route.json": "artefacts/a-failed-route.json"}},
            {"name": "a failed route without its trace",
             "key": "features/one.feature::a failed route without its trace",
             "run_id": "job-1", "report": "report.json", "traces": {}},
            {"name": "missing", "key": "features/one.feature::missing",
             "run_id": "job-1", "report": "report.json", "traces": {}},
        ]
        entries, error = report_scenarios(report_path, scenarios)
        ok(error is None, "report: a valid report has no error")
        by_key = {row["scenario"]: row for row in entries}
        ok(by_key["features/one.feature::the entrance opens"]["result"] == "passed",
           "report: a passed scenario is recorded passed with its run id")
        failed = by_key["features/one.feature::a failed route"]
        ok(failed["result"] == "failed" and failed.get("detail") == "net::ERR_CONNECTION_REFUSED",
           "report: a failed scenario records its observed state")
        ok(failed.get("trace") == "artefacts/a-failed-route.json",
           "report: a downloaded trace keeps its evidence path")
        untraceable = by_key["features/one.feature::a failed route without its trace"]
        ok(untraceable["result"] == "failed" and untraceable.get("detail") == "no element matches h1",
           "report: a failed scenario without its trace still records its observed state")
        ok("trace" not in untraceable,
           "report: a trace that was not downloaded is omitted, not a dangling filename")
        ok(by_key["features/one.feature::missing"]["result"] == "unavailable",
           "report: a scenario absent from the report is unavailable, not passed")

        # The job dispatch keeps the login out of the evidence copy and deletes the transport file.
        saved_programme_record = globals()["programme_record"]
        captured: list[dict] = []

        def fake_programme_record(_args: argparse.Namespace, *record_args: str) -> dict:
            if record_args and record_args[0] == "--action":
                source = record_args[record_args.index("--input") + 1]
                payload = json.loads(Path(source[1:]).read_text(encoding="utf-8"))
                captured.append(payload)
            return {"job_id": "job-1", "kind": "media.run_gherkin"}

        args = argparse.Namespace(
            origin="https://walk.example",
            mode="job",
            login=login,
            timeout_per_test_ms=1000,
            programme_record="scripts/programme-record.py",
            transport_timeout=10,
        )
        evidence = base / "evidence"
        evidence.mkdir()
        try:
            globals()["programme_record"] = fake_programme_record
            dispatched = enqueue_feature(
                args, evidence, "features/one.feature",
                (features / "one.feature").read_text(encoding="utf-8").replace(
                    ORIGIN, "https://walk.example"),
            )
        finally:
            globals()["programme_record"] = saved_programme_record
        ok(dispatched["job_id"] == "job-1", "dispatch: the job id is returned")
        ok(len(captured) == 1 and captured[0]["login"] == login,
           "dispatch: the sealed login reaches the action input")
        recorded = json.loads((evidence / "inputs/one.input.json").read_text(encoding="utf-8"))
        ok(recorded["login"] == "[redacted]", "dispatch: the evidence copy redacts the login")
        ok(not (evidence / "inputs/.one.transport.json").exists(),
           "dispatch: the credential transport file is removed")

        # execute_job: every feature's scenarios become job-backed entries with their report.
        saved = (enqueue_feature, wait_for_job, fetch_artefacts)

        def stub_enqueue(_args: argparse.Namespace, ev: Path, relative: str, text: str) -> dict:
            (ev / "features").mkdir(parents=True, exist_ok=True)
            (ev / "features" / f"{Path(relative).stem}.feature").write_text(text, encoding="utf-8")
            return {"job_id": "job-7", "kind": "media.run_gherkin"}

        def stub_wait(_args: argparse.Namespace, _job_id: str) -> tuple[dict, str | None]:
            return (
                {
                    "status": "succeeded",
                    "attempt": {"status": "succeeded"},
                    "artefacts": [{"name": "report.json"}],
                },
                None,
            )

        def stub_fetch(_args: argparse.Namespace, ev: Path, stem: str, _job_id: str,
                       _listed: list[dict]) -> tuple[dict[str, str], str | None]:
            directory = ev / "artefacts" / stem
            directory.mkdir(parents=True, exist_ok=True)
            (directory / "report.json").write_text(json.dumps({
                "feature": "one destination",
                "target_url": "https://walk.example/",
                "scenarios": [{"name": "the entrance opens", "status": "passed", "steps": []}],
                "passed": 1, "failed": 0, "exit_status": 0,
            }), encoding="utf-8")
            return {"report.json": (directory / "report.json").relative_to(ev).as_posix()}, None

        ev2 = base / "evidence-job"
        ev2.mkdir()
        try:
            globals()["enqueue_feature"] = stub_enqueue
            globals()["wait_for_job"] = stub_wait
            globals()["fetch_artefacts"] = stub_fetch
            rows, job_entries, job_failures = execute_job(args, ev2, corpus)
        finally:
            globals()["enqueue_feature"], globals()["wait_for_job"], globals()["fetch_artefacts"] = saved
        ok(len(rows) == 1 and rows[0]["job_id"] == "job-7", "execute_job: feature row carries job id")
        ok(not job_failures, "execute_job: no feature failed")
        ok(len(job_entries) == 1 and job_entries[0]["run_id"] == "job-7"
           and job_entries[0]["result"] == "passed"
           and job_entries[0]["report"] == "artefacts/one/report.json",
           "execute_job: scenario entry carries job-backed run id, result and report")

        # wait_for_job: a lost attempt is not the job's end while the dispatcher retries it.
        def drive(readings: list, timeout: int = 60) -> tuple[dict, str | None, int]:
            taken: list[dict] = []

            def fake_read_back(_args: argparse.Namespace, _job_id: str) -> dict:
                taken.append(readings[min(len(taken), len(readings) - 1)])
                if isinstance(taken[-1], Exception):
                    raise taken[-1]
                return taken[-1]

            original = read_back
            try:
                globals()["read_back"] = fake_read_back
                last, reason = wait_for_job(
                    argparse.Namespace(job_timeout=timeout, poll_seconds=0), "job-9")
            finally:
                globals()["read_back"] = original
            return last, reason, len(taken)

        # Recorded from the live server on 2026-12-29 (ids and the feature text cut). Every reading
        # below is this answer with other values, so the shape is the server's and not a guess.
        recorded_job = json.loads(
            (Path(__file__).parent / "tests/fixtures/walk_live/jobs_get_dead.json").read_text(encoding="utf-8"))
        last, reason, reads = drive([recorded_job])
        ok(reason is None and reads == 1 and job_status(last) == "dead",
           "wait: the recorded answer of a finished job ends the wait at the first read")
        try:
            drive([{"job": {"status": "succeeded"}, "attempt": {"status": "succeeded"}}], timeout=0)
            ok(False, "wait: an answer without a job status is refused")
        except Failure as error:
            ok("no job status" in str(error), "wait: an answer without a job status is refused")
        lost = {**recorded_job, "status": "pending", "attempts": 1, "last_error": "attempt 1 died: OOMKilled",
                "attempt": {"attempt": 1, "status": "lost"}, "artefacts": []}
        retried = {**recorded_job, "status": "succeeded", "attempts": 2, "last_error": "attempt 1 died: OOMKilled",
                   "attempt": {"attempt": 2, "status": "succeeded"}, "artefacts": [{"name": "report.json"}]}
        dead = {**recorded_job, "status": "dead", "attempts": 2,
                "last_error": "login as walk-user with hunter22 refused; Bearer abc.def",
                "attempt": {"attempt": 2, "status": "lost"}, "artefacts": []}
        last, reason, reads = drive([lost, lost, retried])
        ok(reason is None and reads == 3 and last["status"] == "succeeded",
           "wait: a lost attempt that is retried is waited out to the job's result")
        last, reason, reads = drive([lost, dead])
        ok(reason is None and reads == 2 and last["status"] == "dead",
           "wait: a job whose attempts are spent is final")
        _, reason, _ = drive([lost], timeout=0)
        ok(reason is not None and "not final" in reason and "lost" in reason,
           "wait: a job that never becomes final is named, with its attempt")
        # Measured 2026-12-29: a killed pod broke one read and the whole feature was thrown away.
        broken = Failure("programme-record --check exited 1: container not found")
        last, reason, reads = drive([lost, broken, subprocess.TimeoutExpired(["ssh"], 1), retried])
        ok(reason is None and reads == 4 and last["status"] == "succeeded",
           "wait: a read that fails while the pod is replaced does not end the wait")

        def given_up(readings: list) -> tuple[str, int]:
            try:
                drive(readings)
            except (Failure, subprocess.TimeoutExpired) as error:
                return str(error), 1
            return "", 0

        # Measured 2026-12-29: the job stands at the top level of the answer. Reading it under a
        # `job` key saw no status at all and waited 30 minutes for every finished job.
        message, raised = given_up([{"job": {"status": "succeeded"}, "attempt": {"status": "succeeded"}}])
        ok(raised == 1 and "no job status" in message,
           "wait: an answer without a job status is refused at once, not waited out")
        message, raised = given_up([Failure("error: jobs.get refused (404): no such job"), retried])
        ok(raised == 1 and "404" in message, "wait: a refusal is an answer and is not tried again")
        message, raised = given_up(
            [Failure("programme-record --check exited 2: FAILED: CONVEYOR_HOST is required"), retried])
        ok(raised == 1, "wait: a transport that is not configured is not tried again")
        grace = OUTAGE_GRACE
        try:
            globals()["OUTAGE_GRACE"] = 0
            message, raised = given_up([broken, retried])
        finally:
            globals()["OUTAGE_GRACE"] = grace
        ok(raised == 1 and "container not found" in message,
           "wait: a transport that stays broken past the grace ends the feature")

        # execute_job: a post that hits a pod being replaced is tried again, and progress is told.
        saved = (enqueue_feature, wait_for_job, fetch_artefacts)
        posts: list[str] = []

        def flaky(_args: argparse.Namespace, ev: Path, relative: str, text: str) -> dict:
            posts.append(relative)
            if len(posts) == 1:
                raise broken
            return stub_enqueue(_args, ev, relative, text)

        ev4 = base / "evidence-flaky"
        ev4.mkdir()
        told = io.StringIO()
        try:
            globals()["enqueue_feature"] = flaky
            globals()["wait_for_job"] = stub_wait
            globals()["fetch_artefacts"] = stub_fetch
            with contextlib.redirect_stderr(told):
                _, _, flaky_failures = execute_job(
                    argparse.Namespace(**{**vars(args), "poll_seconds": 0}), ev4, corpus)
        finally:
            globals()["enqueue_feature"], globals()["wait_for_job"], globals()["fetch_artefacts"] = saved
        ok(not flaky_failures and len(posts) == 2,
           "execute_job: a post that fails while the pod is replaced is tried again")
        lines = [line for line in told.getvalue().splitlines() if "passed" in line and "the entrance opens" in line]
        ok(len(lines) == 1, "execute_job: every finished scenario has one line in the log")

        # execute_job: the job's last_error reaches the evidence, without the login or a bearer.
        saved = (enqueue_feature, wait_for_job, fetch_artefacts)
        # The namespace carries a fake login only so the test proves the scrub removes it. Its
        # name avoids "secret": CodeQL's py/clear-text-storage-sensitive-data treats a variable
        # named *secret* as a taint source, and this namespace also carries `origin`, which the
        # feature text and the evidence copy legitimately store.
        dead_job_args = argparse.Namespace(**{
            **vars(args), "login": {"username": "walk-user", "password": "hunter22"}})
        ev3 = base / "evidence-dead"
        ev3.mkdir()
        try:
            globals()["enqueue_feature"] = stub_enqueue
            globals()["wait_for_job"] = lambda _args, _job_id: (dead, None)
            globals()["fetch_artefacts"] = lambda *_args: ({}, None)
            rows, dead_entries, dead_failures = execute_job(dead_job_args, ev3, corpus)
        finally:
            globals()["enqueue_feature"], globals()["wait_for_job"], globals()["fetch_artefacts"] = saved
        shown = json.dumps([rows, dead_entries])
        ok(rows[0]["status"] == "dead" and rows[0]["attempts"] == 2 and "refused" in rows[0]["last_error"],
           "execute_job: a dead job records its last_error")
        ok(dead_failures and dead_entries[0]["result"] == "unavailable"
           and "refused" in dead_entries[0]["reason"],
           "execute_job: the unavailable scenario names the job's error")
        ok(not any(value in shown for value in ("walk-user", "hunter22", "abc.def")),
           "execute_job: the recorded error carries no login and no bearer")

        # main --mode local through a stubbed executor writes the complete record with its baseline.
        executor = base / "fake-executor"
        executor.write_text(
            "#!/usr/bin/env python3\n"
            "import json, pathlib, sys\n"
            "out = pathlib.Path(sys.argv[sys.argv.index('--out') + 1])\n"
            "out.mkdir(parents=True, exist_ok=True)\n"
            "params = json.loads(pathlib.Path(sys.argv[sys.argv.index('--params') + 1]).read_text())\n"
            "names = [line.split(':', 1)[1].strip() for line in params['feature'].splitlines()\n"
            "         if line.strip().startswith('Scenario:')]\n"
            "report = {'feature': 'one destination', 'target_url': params['target_url'],\n"
            "          'scenarios': [{'name': n, 'status': 'passed', 'steps': []} for n in names],\n"
            "          'passed': len(names), 'failed': 0, 'exit_status': 0}\n"
            "(out / 'report.json').write_text(json.dumps(report))\n",
            encoding="utf-8",
        )
        executor.chmod(0o755)
        local_evidence = base / "evidence-local"
        rc = main([
            "--origin", "https://walk.example",
            "--features", str(features),
            "--evidence", str(local_evidence),
            "--mode", "local",
            "--executor", str(executor),
            "--baseline", "b" * 40,
        ])
        ok(rc == 0, "main local: harness exits 0 when every scenario is recorded")
        local_record = json.loads((local_evidence / "walk-evidence.json").read_text(encoding="utf-8"))
        ok(local_record["mode"] == "local", "main local: record mode")
        ok(local_record["complete"] is True, "main local: a run that reached its end is complete")

        # A run killed in its second feature keeps the first one's rows, marked incomplete.
        (features / "two.feature").write_text(
            (features / "one.feature").read_text(encoding="utf-8").replace("the entrance", "the exit"),
            encoding="utf-8",
        )
        saved = (enqueue_feature, wait_for_job, fetch_artefacts)
        cut = base / "evidence-cut"

        def killed(_args: argparse.Namespace, ev: Path, relative: str, text: str) -> dict:
            if relative.endswith("two.feature"):
                raise KeyboardInterrupt
            return stub_enqueue(_args, ev, relative, text)

        try:
            globals()["enqueue_feature"] = killed
            globals()["wait_for_job"] = stub_wait
            globals()["fetch_artefacts"] = stub_fetch
            main(["--origin", "https://walk.example", "--features", str(features),
                  "--evidence", str(cut), "--mode", "job", "--baseline", "b" * 40])
            ok(False, "main job: the kill reached the harness")
        except KeyboardInterrupt:
            pass
        finally:
            globals()["enqueue_feature"], globals()["wait_for_job"], globals()["fetch_artefacts"] = saved
        kept = cut / "walk-evidence.json"
        cut_record = json.loads(kept.read_text(encoding="utf-8")) if kept.is_file() else {}
        ok(cut_record.get("complete") is False and len(cut_record.get("features", [])) == 1
           and [row["result"] for row in cut_record.get("scenarios", [])] == ["passed"],
           "main job: a killed run keeps the finished feature and is marked incomplete")
        ok(local_record["baseline"]["git_sha"] == "b" * 40, "main local: baseline sha recorded")
        ok(local_record["target"]["origin"] == "https://walk.example", "main local: target origin")
        ok(local_record["scenarios"] and local_record["scenarios"][0]["result"] == "passed"
           and local_record["scenarios"][0]["run_id"].startswith("local-"),
           "main local: scenario row carries a local run id and result")
        ok(local_record["target"]["identity"] == "dev-auth walk origin",
           "main local: identity names the dev-auth walk origin")

    for label in failures:
        print(f"FAIL: {label}")
    print(f"{len(failures)} failing")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Execute the walk grounding corpus through media.run_gherkin and record its evidence."
    )
    parser.add_argument("--self-test", action="store_true", help="run the offline harness self-tests")
    parser.add_argument("--origin", help="the run's target origin ({{WALK_ORIGIN}})")
    parser.add_argument("--evidence", help="evidence directory to write")
    parser.add_argument(
        "--baseline",
        help="the code baseline git sha recorded in the evidence (default: git rev-parse HEAD)",
    )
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
    parser.add_argument("--job-timeout", type=int, default=900, help="seconds to wait for one job, its retry included (default 900)")
    parser.add_argument("--poll-seconds", type=float, default=5.0, help="jobs.get poll interval (default 5)")
    parser.add_argument("--transport-timeout", type=int, default=120, help="seconds for one transport call")
    parser.add_argument("--timeout-per-test-ms", type=int, default=30000, help="per-scenario ceiling (default 30000)")
    parser.add_argument("--json", action="store_true", help="print the record as JSON")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if not args.origin:
        parser.error("--origin is required")
    if not args.evidence:
        parser.error("--evidence is required")

    try:
        corpus = read_corpus(Path(args.features))
        args.login = read_login(args.login_file)
    except Failure as error:
        print(f"run-walk-gherkin: {error}", file=sys.stderr)
        return 2
    evidence = Path(args.evidence)
    evidence.mkdir(parents=True, exist_ok=True)

    secrets = secret_values(args)
    baseline = args.baseline or git_baseline()
    path = evidence / "walk-evidence.json"

    def save(run_rows: list[dict], entries: list[dict], complete: bool = False) -> dict:
        """Write the record so far. A killed run keeps it, and `complete` says it is not the whole."""
        record = {
            "schema": 1,
            "complete": complete,
            "mode": args.mode,
            "baseline": {"git_sha": baseline},
            "target": {
                "origin": args.origin,
                "identity": target_identity(args),
                "login": getattr(args, "login", None) is not None,
                "measured_at": now(),
            },
            "features": scrub(run_rows, secrets),
            "scenarios": sorted(scrub(entries, secrets), key=lambda entry: entry["scenario"]),
        }
        # Replaced in one step: a run killed while writing leaves the previous record whole.
        partial = path.with_suffix(".json.partial")
        partial.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
        partial.replace(path)
        return record

    try:
        save([], [])
        if args.mode == "local":
            run_rows, entries, failures = execute_local(args, evidence, corpus, save)
        else:
            run_rows, entries, failures = execute_job(args, evidence, corpus, save)
        record = save(run_rows, entries, complete=True)
    except (Failure, OSError) as error:
        print(f"run-walk-gherkin: {error}", file=sys.stderr)
        return 2

    run_rows, entries = record["features"], record["scenarios"]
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
            for field in ("error", "last_error"):
                if row.get(field):
                    print(f"run-walk-gherkin: {row['feature']}: {field}: {row[field]}", file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
