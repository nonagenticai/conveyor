#!/usr/bin/env python3
"""Compare every changed `wp-test-evidence.json` with the GitHub run it names.

A receipt is a file, so someone can write one by hand. The offline readers
(`ci_evidence_pin.receipt_problems`) cannot see that; the `wp-evidence-github` job of
ci-public.yml runs this on a pull request that changes a receipt. A receipt is accepted only when

  * it is a well-formed `wp-test-evidence/v1` receipt of this repository that records a pass;
  * the run it names exists here, is a dispatch of gate-evidence.yml, and its attempt, head SHA,
    ref and successful conclusion are those in the file;
  * the job `work-package-tests` succeeded in that attempt;
  * the artifact that job uploaded still exists and holds exactly the committed bytes.

An expired or missing artifact is a refusal: nothing is left to compare the file with. Run the
named tests again and commit the new receipt.

What this cannot detect: a run on a branch that had changed gate-evidence.yml or
wp_test_evidence.py. A dispatch runs the branch's own copy, so review those files at the run's
commit. It does not read `ci-evidence.json` pins.

    wp_evidence_github.py --base <sha> --head <sha>

Read-only `gh api` GETs. Exit 0 accepted or nothing to check, 1 refused, 2 the diff or the API
could not be read.
"""

from __future__ import annotations

import argparse
import importlib.util
import io
import json
import os
import subprocess
import sys
import time
import zipfile
from pathlib import Path

sys.dont_write_bytecode = True
FILE = "wp-test-evidence.json"
WORKFLOW = ".github/workflows/gate-evidence.yml"
EVENT = "workflow_dispatch"
JOB = "work-package-tests"
#: A receipt holds a few hundred bytes per test; nothing near this size is one.
MAX_BYTES = 4 * 1024 * 1024


def _load(name: str):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).resolve().parent / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


pin = _load("ci_evidence_pin")
API = f"repos/{pin.REPOSITORY}/actions"


class ApiError(RuntimeError):
    """The answer could not be read; this says nothing about the receipt."""


class NotFound(RuntimeError):
    """GitHub answered that the object does not exist (404) or is gone (410)."""


class GitHub:
    """`gh api` GETs, retried: a flake must not refuse an honest receipt."""

    def get(self, path: str) -> bytes:
        error = ""
        for attempt in range(3):
            if attempt:
                time.sleep(float(os.environ.get("WP_EVIDENCE_RETRY_DELAY", "5")))
            try:
                done = subprocess.run(["gh", "api", path], capture_output=True, timeout=60, check=False)
            except (OSError, subprocess.TimeoutExpired) as problem:
                error = str(problem)
                continue
            if done.returncode == 0:
                return done.stdout
            error = done.stderr.decode("utf-8", "replace").strip()
            if "(HTTP 404)" in error or "(HTTP 410)" in error:
                raise NotFound(path)
        raise ApiError(f"cannot read {path}: {error}")


def _object(client, path: str) -> dict:
    try:
        document = json.loads(client.get(path))
    except ValueError as error:
        raise ApiError(f"{path} did not answer JSON: {error}") from error
    if not isinstance(document, dict):
        raise ApiError(f"{path} did not answer a JSON object")
    return document


def _rows(document: dict, field: str, path: str) -> list[dict]:
    rows = document.get(field)
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        raise ApiError(f"{path} answered no list of {field}")
    return rows


def artifact_name(receipt: dict) -> str:
    """The name gate-evidence.yml gives the artifact: its commit and attempt."""
    return f"wp-test-evidence-{receipt['commit']}-{receipt['run_attempt']}"


def run_problems(receipt: dict, run: dict) -> list[str]:
    """Where the run GitHub holds differs from the one the receipt describes."""
    # `refs/heads/x` or `refs/tags/x`, already checked; GitHub gives only the short name.
    short = receipt["ref"].split("/", 2)[2]
    problems = []
    for what, found, want in (
        ("repository", (run.get("repository") or {}).get("full_name"), pin.REPOSITORY),
        ("head repository", (run.get("head_repository") or {}).get("full_name"), pin.REPOSITORY),
        ("workflow", run.get("path"), WORKFLOW),
        ("event", run.get("event"), EVENT),
        ("id", str(run.get("id")), receipt["run_id"]),
        ("attempt", str(run.get("run_attempt")), receipt["run_attempt"]),
        ("head SHA", run.get("head_sha"), receipt["commit"]),
        ("branch or tag", run.get("head_branch"), short),
        ("status", run.get("status"), "completed"),
        ("conclusion", run.get("conclusion"), "success"),
    ):
        if found != want:
            problems.append(f"the run's {what} is {found!r}, not {want!r}")
    return problems


def artifact_bytes(blob: bytes) -> bytes | None:
    """The one file of the artifact's zip; None when the zip holds anything else."""
    try:
        with zipfile.ZipFile(io.BytesIO(blob)) as archive:
            entries = archive.infolist()
            if [entry.filename for entry in entries] != [FILE] or entries[0].file_size > MAX_BYTES:
                return None
            return archive.read(entries[0])
    except (zipfile.BadZipFile, NotImplementedError, RuntimeError, EOFError):
        return None


def evidence_problems(raw: bytes, client) -> list[str]:
    """Why the committed bytes are not the receipt of a passing run on GitHub; empty when they are."""
    try:
        receipt = json.loads(raw)
    except (ValueError, RecursionError):
        return ["it is not JSON"]
    problems = pin.receipt_header_problems(receipt)
    if problems:
        return problems
    label = f"run {receipt['run_id']} attempt {receipt['run_attempt']}"
    attempt = f"{API}/runs/{receipt['run_id']}/attempts/{receipt['run_attempt']}"
    try:
        run = _object(client, attempt)
    except NotFound:
        return [f"{label} does not exist in {pin.REPOSITORY}"]
    problems = run_problems(receipt, run)
    if problems:
        return problems
    path = f"{attempt}/jobs?per_page=100"
    jobs = [row.get("conclusion") for row in _rows(_object(client, path), "jobs", path) if row.get("name") == JOB]
    if jobs != ["success"]:
        return [f"the job {JOB} of {label} finished {jobs or 'never: there is no such job'}, not once with success"]
    name = artifact_name(receipt)
    path = f"{API}/runs/{receipt['run_id']}/artifacts?per_page=100&name={name}"
    found = [row for row in _rows(_object(client, path), "artifacts", path) if row.get("name") == name]
    again = "nothing is left to compare the file with; run the named tests again and commit the new receipt"
    if not found:
        return [f"{label} has no artifact {name}: {again}"]
    if len(found) != 1:
        return [f"{label} has {len(found)} artifacts {name}, not one"]
    if found[0].get("expired") is not False:
        return [f"the artifact {name} of {label} has expired: {again}"]
    if type(found[0].get("id")) is not int:
        raise ApiError(f"{path} answered an artifact without an id")
    try:
        blob = client.get(f"{API}/artifacts/{found[0]['id']}/zip")
    except NotFound:
        return [f"the artifact {name} of {label} cannot be downloaded any more: {again}"]
    recorded = artifact_bytes(blob)
    if recorded is None:
        return [f"the artifact {name} of {label} is not a zip of one {FILE}"]
    if recorded != raw:
        return [f"the committed file differs from the artifact {name} of {label}"]
    return []


def _git(*argv: str) -> bytes:
    done = subprocess.run(["git", *argv], capture_output=True, check=False)
    if done.returncode != 0:
        raise ApiError(f"git {argv[0]} exited {done.returncode}: {done.stderr.decode('utf-8', 'replace').strip()}")
    return done.stdout


def changed_receipts(base: str, head: str) -> tuple[list[str], list[str]]:
    """(added or changed, removed) receipts of the pull request `base...head`."""
    for sha in (base, head):
        if not pin.HEX40.fullmatch(sha):
            raise ApiError(f"{sha!r} is not a 40-hex commit")
    fields = _git("diff", "--name-status", "--no-renames", "-z", f"{base}...{head}").decode("utf-8", "surrogateescape")
    rows = fields.split("\0")[:-1]
    changed: list[str] = []
    removed: list[str] = []
    for status, path in zip(rows[::2], rows[1::2], strict=True):
        if path.rsplit("/", 1)[-1] == FILE:
            (removed if status == "D" else changed).append(path)
    return changed, removed


def check(base: str, head: str, client) -> int:
    changed, removed = changed_receipts(base, head)
    for path in removed:
        print(f"{path!r}: removed, so there is nothing to compare")
    failed = 0
    for path in changed:
        problems = evidence_problems(_git("cat-file", "blob", f"{head}:{path}"), client)
        failed += bool(problems)
        for problem in problems:
            print(f"::error title=wp-evidence-github::{path!r}: {problem}")
        if not problems:
            print(f"ok: {path!r} is the artifact of the run it names")
    if not changed:
        print(f"ok: no {FILE} is added or changed")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--base", required=True, help="the pull request's base SHA")
    parser.add_argument("--head", required=True, help="the pull request's head SHA")
    args = parser.parse_args()
    try:
        return check(args.base, args.head, GitHub())
    except ApiError as error:
        print(f"::error title=wp-evidence-github::{error}")
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
