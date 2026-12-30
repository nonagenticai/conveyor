#!/usr/bin/env python3
"""Compare one committed evidence file with the GitHub run it names. A reviewer runs this once.

    python3 -I scripts/ci/evidence_review.py docs/evidence/rework/T0/ci-evidence.json

The file is a reading aid: anyone can write one. With read-only `gh` calls this checks that

  * the run exists here, is a successful run of the workflow that makes this kind of evidence, and
    ran at the commit in the file;
  * for `wp-test-evidence.json`, its job succeeded and its artifact holds exactly these bytes; for
    `ci-evidence.json`, which has no artifact, the run's log holds each recorded output line and
    shows each listed test as passed;
  * the code (CODE below) at that commit, as GitHub holds it, is that of HEAD.

It does not show that the workflow and its scripts were honest at that commit: read them there. No
CI job runs it. The proof authority is conveyor's own record of each commit on main (#4598, #4596).

Exit 0 no difference, 1 a difference, 2 GitHub or git could not be read, or a wrong call.
"""

from __future__ import annotations

import importlib.util
import io
import json
import subprocess
import sys
import zipfile
from pathlib import Path

sys.dont_write_bytecode = True
CODE = ("crates", "migrations", "Cargo.lock", "Cargo.toml", "rust-toolchain.toml")
RECEIPT_FILE, RECEIPT_JOB = "wp-test-evidence.json", "work-package-tests"

_spec = importlib.util.spec_from_file_location("ci_evidence_pin", Path(__file__).resolve().parent / "ci_evidence_pin.py")
evidence = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(evidence)
API = f"repos/{evidence.REPOSITORY}"


class Difference(Exception):
    """GitHub answered, and the answer is not what the file says."""


def call(*argv: str) -> bytes:
    done = subprocess.run(argv, capture_output=True, timeout=120, check=False)
    if done.returncode != 0:
        error = done.stderr.decode("utf-8", "replace").strip()
        if argv[0] == "gh" and "(HTTP 404)" in error:
            raise Difference(f"GitHub has no {argv[-1]}")
        raise RuntimeError(f"`{' '.join(argv)}` exited {done.returncode}: {error[:300]}")
    return done.stdout


def github(path: str) -> dict:
    return json.loads(call("gh", "api", f"{API}/{path}"))


def same(what: str, found: object, *wanted: object) -> None:
    if found not in wanted:
        raise Difference(f"{what} is {found!r}, not {' or '.join(map(repr, wanted))}")


def check_run(path: str, document: dict, workflow: str, *events: str) -> None:
    run = github(path)
    same("the run's repository", (run.get("repository") or {}).get("full_name"), evidence.REPOSITORY)
    same("the run's head repository", (run.get("head_repository") or {}).get("full_name"), evidence.REPOSITORY)
    same("the run's workflow", run.get("path"), workflow)
    same("the run's event", run.get("event"), *events)
    same("the run's commit", run.get("head_sha"), document["commit"])
    same("the run's conclusion", run.get("conclusion"), "success")


def check_receipt(raw: bytes, receipt: dict) -> None:
    for problem in evidence.receipt_header_problems(receipt):
        raise Difference(problem)
    run = f"actions/runs/{receipt['run_id']}"
    attempt = f"{run}/attempts/{receipt['run_attempt']}"
    check_run(attempt, receipt, ".github/workflows/gate-evidence.yml", "workflow_dispatch")
    jobs = github(f"{attempt}/jobs?per_page=100")["jobs"]
    same(f"the job {RECEIPT_JOB}", [job["conclusion"] for job in jobs if job["name"] == RECEIPT_JOB], ["success"])
    name = f"wp-test-evidence-{receipt['commit']}-{receipt['run_attempt']}"
    found = [row for row in github(f"{run}/artifacts?per_page=100&name={name}")["artifacts"] if row["name"] == name]
    same(f"the number of artifacts {name}", len(found), 1)
    if found[0]["expired"]:
        raise RuntimeError(f"the artifact {name} has expired, so there is nothing to compare the file with")
    with zipfile.ZipFile(io.BytesIO(call("gh", "api", f"{API}/actions/artifacts/{found[0]['id']}/zip"))) as archive:
        same("the artifact's content", archive.namelist(), [RECEIPT_FILE])
        if archive.read(RECEIPT_FILE) != raw:
            raise Difference(f"the file differs from the artifact {name}")


def check_pin(pin: dict) -> None:
    run_id, tests, stdout = (pin.get(field) for field in ("run_id", "tests_passed", "stdout"))
    if not (isinstance(run_id, str) and run_id.isdecimal() and isinstance(stdout, str) and stdout.strip()
            and isinstance(tests, list) and tests and all(isinstance(test, str) for test in tests)):
        raise Difference("the pin has no run id, no recorded output or no list of passed tests")
    same("the pin's head_sha", pin.get("head_sha"), pin["commit"])
    check_run(f"actions/runs/{run_id}", pin, ".github/workflows/ci-public.yml", "merge_group", "push")
    tree = evidence.Tree(Path.cwd(), pin["commit"])
    if tree.problem:
        raise RuntimeError(f"{tree.problem}; fetch it first")
    run = evidence.fetch_run_document(evidence.REPOSITORY, run_id, tests, tree.root)
    log = set(run["stdout"].splitlines())
    # The producer cuts a long log to its end, so one line of the pin may be the end of a log line.
    absent = [line for line in stdout.splitlines() if line.strip() and line not in log]
    if len(absent) > 1 or (absent and not (len(stdout) >= evidence.MAX_STDOUT_CHARS and any(
            line.endswith(absent[0]) for line in log))):
        raise Difference(f"{len(absent)} recorded output lines are not in the run's log, first {absent[0][:200]!r}")
    unproven = sorted(set(tests) - set(run["tests_passed"]))
    if unproven:
        raise Difference(f"the run's log does not show as passed: {', '.join(unproven)}")


def check_code(commit: str) -> None:
    then = {row["path"]: row["sha"] for row in github(f"git/trees/{commit}")["tree"]}
    listed = call("git", "ls-tree", "--full-tree", "HEAD").decode().splitlines()
    now = {path: entry.split()[2] for entry, path in (line.split("\t", 1) for line in listed)}
    changed = [path for path in CODE if path not in now or then.get(path) != now[path]]
    if changed:
        raise Difference(f"changed between {commit[:12]} and HEAD: {', '.join(changed)}")


def main(argv: list[str]) -> int:
    if len(argv) != 1 or not Path(argv[0]).is_file():
        print("usage: evidence_review.py <evidence file>", file=sys.stderr)
        return 2
    raw, codes = Path(argv[0]).read_bytes(), {0}
    try:
        document = json.loads(raw)
    except ValueError:
        document = None
    if not isinstance(document, dict) or not evidence.HEX40.fullmatch(str(document.get("commit"))):
        print("DIFFERENT: the file is not a JSON object that names a 40-hex commit")
        return 1
    receipt = document.get("schema") == evidence.RECEIPT_SCHEMA
    for what, check in (
        ("the run", lambda: check_receipt(raw, document) if receipt else check_pin(document)),
        ("the code", lambda: check_code(document["commit"])),
    ):
        try:
            same("the schema", document.get("schema"), evidence.RECEIPT_SCHEMA, evidence.SCHEMA)
            check()
            print(f"same: {what}")
        except Difference as problem:
            codes.add(1)
            print(f"DIFFERENT: {what}: {problem}")
        except (RuntimeError, OSError, subprocess.TimeoutExpired, ValueError, LookupError, TypeError,
                AttributeError, zipfile.BadZipFile) as problem:
            codes.add(2)
            print(f"CANNOT READ: {what}: {type(problem).__name__}: {problem}")
    return 1 if 1 in codes else max(codes)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
