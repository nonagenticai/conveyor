#!/usr/bin/env python3
"""scenario_attest_main — which acceptance scenarios ran and passed on this `main` commit? (#4598)

`scenario_attest.py` judges a pull request at its head. `main` merges by squash, so that head never
reaches `main` and its record says nothing about the merged commit. This producer runs on the push
to `main` and reads the results of the merge-queue run that tested the SAME commit.

One push can bring several commits, and each gets a record of its own. The commits come from the push
event, so nobody can choose one.

A work package merges into its project branch without a merge queue. On a push to `project/<KEY>` the
results come from the merged pull request instead, when it tested exactly the files of the merge
commit (#4596).

Every `[[scenario]]` row of every `acceptance/programme/*.toml` gets one row in the record. The
row's `test` field names the test that proves it:

    crates/<crate>/tests/<file>.rs::<fn>            read from the queue run's nextest JUnit
    crates/<crate>/src/<file>.rs::<mods>::<fn>      the same, for a unit test
    apps/web/e2e/<file>.spec.ts::@verify=<id>       read from the queue run's Playwright JUnit
    scripts/ci/tests/test_<x>.py::<Class>[.<method>]  a unittest class, run here
    scripts/ci/tests/<x>.sh::<id>                   a harness, run here

Each row carries an `evidence_class`, and only `executed` can pass. Every test needs an entry in
`scenario-evidence-review.json`: a result file cannot show whether a test ran the feature, only
looked at the source, or asserted nothing. The entry approves the content of the test file and names
the scenarios it proves. Every test helper file it uses, also through another helper, needs an entry of
its own. A row must also name its work package.

A test that ends early is reported as passed too. So its own output must not say that it skipped
itself, its body must not hold an empty `return`, and its entry must state that it never skips.

    scenario_attest_main.py --commits "$GITHUB_OUTPUT"        # in the workflow: what was pushed
    scenario_attest_main.py --commit SHA --out record.json    # in the workflow: one commit of it
    scenario_attest_main.py --commit SHA --dry-run            # report only, never writes a record
    scenario_attest_main.py --hash 'scripts/ci/tests/test_x.py::X'   # what to review, with sha256

Exit 0: a record was written, or this commit has none to give (named in a notice).
Exit 1: the evidence is damaged or the record is invalid. Nothing is written.
"""

from __future__ import annotations

import argparse
import ast
import functools
import hashlib
import importlib.util
import io
import json
import os
import re
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
import unittest
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import harness_kinds  # noqa: E402
import scenario_attest as attest  # noqa: E402 — the strict command parser and the minimal env

SCHEMA = "scenario-attestation/v1"
# `wp` is the live WBS node id, the one `wbs.get` finds. The plan has its own ids for the same
# packages, and most `wp:` issue labels carry those.
PLAN_FILE = "docs/plans/architecture/a3-remediation-plan.json"
SNAPSHOT_FILE = "docs/design/data/msp.json"
WP_NONE, WP_INVALID = "no package named", "invalid"
WP_UNCHECKED = "existence not checked"
WP_IN, WP_NOT_IN = "in the snapshot", "not in the snapshot"
WP_CHECKS = (WP_NONE, WP_INVALID, WP_UNCHECKED, WP_IN, WP_NOT_IN)
REVIEW_SCHEMA = "scenario-evidence-review/v1"
REVIEW_FILE = "scripts/ci/scenario-evidence-review.json"
# What a reviewer states about a test, and about a helper file.
TEST_CLAIMS = {"never_skips": "the test cannot end early"}
HELPER_CLAIMS = {
    "no_silent_skip": "it cannot end or skip a test without saying so",
    "no_swallowed_error": "it hides no error from the test",
    "no_weakened_assertion": "no assertion it makes was made weaker",
}
MANIFEST_DIR = "acceptance/programme"
PRODUCER = ".github/workflows/scenario-attest-main.yml"
PROJECT_PRODUCER = ".github/workflows/scenario-attest-project.yml"
CI_WORKFLOW = ".github/workflows/ci-public.yml"
WEB_WORKFLOW = ".github/workflows/web.yml"
QUEUE_BRANCH = "gh-readonly-queue/main/"
PROJECT_REF = re.compile(r"refs/heads/(project/([A-Za-z0-9][A-Za-z0-9._-]*))")
# The jobs that also run when only a pull request's text was changed. Such a run tests nothing.
TEXT_JOBS = {"classify", "pr-contract", "checks"}
WEB_ROOT = "apps/web/e2e/"

# executed: the bound test ran. Every other class is a refusal that says why.
CLASSES = frozenset(
    {
        "executed",
        "offline-behavioural",
        "source-seam",
        "receipt-read",
        "unreviewed",
        "not-run",
        "unbound",
    }
)
MAX_ZIP = 32 * 1024 * 1024
MAX_XML = 64 * 1024 * 1024
# The most commits of one push that get a record.
MAX_PUSH = 20
# The job may take 25 minutes: 10 to wait for the queue's runs (`--wait`), 8 to run tests here, and
# the rest for the checkout, this file's own tests and the downloads.
EXEC_TIMEOUT = 120
EXEC_BUDGET = 480
# How a test says that it did not run. Every such notice of the Rust tests on 2026-12-30 matches.
SKIP_RE = re.compile(r"^\s*skipp(?:ed|ing)\b|; skipping\b|\bNOT[- ]RUN\b", re.IGNORECASE | re.MULTILINE)

SHA_RE = re.compile(r"[0-9a-f]{40}")
UUID_RE = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}")
ID_RE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._:/-]*")
RUST_RE = re.compile(r"((?:crates|apps)/[A-Za-z0-9_./-]+\.rs)::((?:\w+::)*\w+)")
WEB_RE = re.compile(r"(apps/web/e2e/[A-Za-z0-9_./-]+\.spec\.ts)::@verify=(\S+)")
PYTHON_RE = re.compile(r"(scripts/(?:[A-Za-z0-9_-]+/)*test_\w+\.py)::([A-Za-z_]\w*(?:\.\w+)?)")
HARNESS_RE = re.compile(r"(scripts/ci/tests/[A-Za-z0-9_.-]+\.sh)::(\S+)")


class NoRecord(Exception):
    """This commit has no usable result. Nothing is wrong with the evidence: exit 0, no record."""


class Refused(Exception):
    """The evidence is damaged, ambiguous or does not belong to this commit: exit 1, no record."""


# ── GitHub ─────────────────────────────────────────────────────────────────────────────────────


class GitHub:
    """The read calls this producer makes, through `gh` (which drops the token on a redirect)."""

    def __init__(self, repo: str):
        self.repo = repo

    def _call(self, path: str) -> bytes:
        try:
            done = subprocess.run(
                ["gh", "api", f"repos/{self.repo}{path}"], capture_output=True, timeout=60, check=False
            )
        except subprocess.TimeoutExpired as error:
            raise Refused(f"GitHub read {path or '/'} did not finish in 60s") from error
        if done.returncode != 0:
            note = done.stderr.decode("utf-8", "replace").strip()[:300]
            raise Refused(f"GitHub read {path or '/'} failed: {note}")
        return done.stdout

    def json(self, path: str) -> dict:
        try:
            value = json.loads(self._call(path))
        except json.JSONDecodeError as error:
            raise Refused(f"GitHub answered {path} with something that is not JSON") from error
        if not isinstance(value, dict):
            raise Refused(f"GitHub answered {path} with something that is not an object")
        return value

    def list(self, path: str) -> list:
        try:
            value = json.loads(self._call(path))
        except json.JSONDecodeError as error:
            raise Refused(f"GitHub answered {path} with something that is not JSON") from error
        if not isinstance(value, list):
            raise Refused(f"GitHub answered {path} with something that is not a list")
        return value

    def bytes(self, path: str) -> bytes:
        return self._call(path)


def pushed(root: Path, event: dict) -> list[str]:
    """The commits that one push put on its branch, oldest first, from GitHub's own push event.

    The merge queue can put several commits on `main` in one push. Commits that came in through a
    merge commit are not the branch's own and are left out.
    """
    before, after = str(event.get("before") or ""), str(event.get("after") or "")
    if not SHA_RE.fullmatch(before) or not SHA_RE.fullmatch(after) or not int(after, 16):
        raise Refused("the push event does not name the commits before and after the push")
    if not int(before, 16):
        return [after]  # a new branch: its older commits were pushed elsewhere
    within = subprocess.run(
        ["git", "-C", str(root), "merge-base", "--is-ancestor", before, after],
        capture_output=True, check=False,
    )
    if within.returncode != 0:
        raise NoRecord(f"the push replaced {before}, which {after} does not hold")
    found = _git(root, "rev-list", "--first-parent", "--reverse", f"{before}..{after}").decode().split()
    if len(found) > MAX_PUSH:
        raise NoRecord(f"the push brought {len(found)} commits, more than {MAX_PUSH}")
    return found


def list_commits(root: Path, event: dict) -> list[str]:
    """The commits of a push that get a job of their own, each with the producer it has itself."""
    out = []
    for commit in pushed(root, event):
        if _git(root, "ls-tree", "--name-only", commit, "--", PROJECT_PRODUCER):
            out.append(commit)
        else:
            note("notice", "", f"no scenario record for {commit}: its producer is an older version")
    return out


def push_event(env) -> dict:
    """GitHub's event of this run, which must be a push to `main` or a project branch."""
    ref = env.get("GITHUB_REF") or ""
    if env.get("GITHUB_EVENT_NAME") != "push" or not (
        ref == "refs/heads/main" or PROJECT_REF.fullmatch(ref)
    ):
        raise Refused("a record is written only by the workflow run of a push to main or project/<KEY>")
    try:
        event = json.loads(Path(env.get("GITHUB_EVENT_PATH") or "").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise Refused(f"the push event cannot be read: {error}") from error
    if not isinstance(event, dict) or (event.get("ref"), event.get("after")) != (ref, env.get("GITHUB_SHA")):
        raise Refused("the push event is not the one of this run")
    return event


def queue_run(api, workflow: str, commit: str, repo_id: int, wait: int = 0, sleep=time.sleep) -> dict:
    """The successful merge-queue run of `workflow` for exactly this commit."""
    file = workflow.rsplit("/", 1)[-1]
    deadline = time.monotonic() + wait
    while True:
        listed = api.json(
            f"/actions/workflows/{file}/runs?event=merge_group&head_sha={commit}&per_page=100"
        )
        runs = listed.get("workflow_runs") or []
        if not runs:
            raise NoRecord(f"{file} has no merge-queue run for {commit}")
        for run in runs:
            check_run(run, workflow, commit, repo_id)
        if all(run.get("status") == "completed" for run in runs):
            break
        if time.monotonic() >= deadline:
            raise NoRecord(f"the merge-queue run of {file} for {commit} has not finished")
        sleep(20)
    bad = [run for run in runs if run.get("conclusion") != "success"]
    if bad:
        raise NoRecord(
            f"merge-queue run {bad[0].get('id')} of {file} for {commit} concluded "
            f"{bad[0].get('conclusion')!r}, not success"
        )
    return max(runs, key=lambda run: run["id"])


def check_run(run: dict, workflow: str, commit: str, repo_id: int, branch: str = "") -> None:
    """Refuse a run that is not this repository's own run of this workflow and commit.

    It must be the merge queue's, or that of the pull request whose `branch` is given.
    """
    facts = {
        "workflow": (run.get("path"), workflow),
        "event": (run.get("event"), "pull_request" if branch else "merge_group"),
        "commit": (run.get("head_sha"), commit),
        "repository": ((run.get("repository") or {}).get("id"), repo_id),
        "head repository": ((run.get("head_repository") or {}).get("id"), repo_id),
    }
    for name, (got, want) in facts.items():
        if got != want:
            raise Refused(f"run {run.get('id')}: its {name} is {got!r}, expected {want!r}")
    if branch:
        if run.get("head_branch") != branch:
            raise Refused(f"run {run.get('id')}: {run.get('head_branch')!r} is not {branch!r}")
    elif not str(run.get("head_branch") or "").startswith(QUEUE_BRANCH):
        raise Refused(f"run {run.get('id')}: {run.get('head_branch')!r} is not a merge-queue branch")


def artifacts(api, run: dict, pattern: str) -> list[dict]:
    """The run's artifacts whose name matches, the newest per name (a rerun uploads again)."""
    found: dict[str, dict] = {}
    page = 1
    while True:
        rows = api.json(f"/actions/runs/{run['id']}/artifacts?per_page=100&page={page}").get(
            "artifacts"
        ) or []
        for row in rows:
            name = str(row.get("name") or "")
            if re.fullmatch(pattern, name) and (
                name not in found or row["id"] > found[name]["id"]
            ):
                found[name] = row
        if len(rows) < 100:
            break
        page += 1
    for row in found.values():
        owner = row.get("workflow_run") or {}
        if owner.get("id") != run["id"] or owner.get("head_sha") != run["head_sha"]:
            raise Refused(f"artifact {row['name']} does not belong to run {run['id']}")
        if row.get("expired") is not False:
            raise Refused(f"artifact {row['name']} of run {run['id']} has expired")
    return [found[name] for name in sorted(found)]


def junit_of(api, artifact: dict) -> list[dict]:
    """The test cases of one JUnit artifact, after checking the bytes against GitHub's digest."""
    name = artifact["name"]
    if int(artifact.get("size_in_bytes") or 0) > MAX_ZIP:
        raise Refused(f"artifact {name} is larger than {MAX_ZIP} bytes")
    raw = api.bytes(f"/actions/artifacts/{artifact['id']}/zip")
    if artifact.get("digest") != "sha256:" + hashlib.sha256(raw).hexdigest():
        raise Refused(f"artifact {name} does not match its digest")
    try:
        with zipfile.ZipFile(io.BytesIO(raw)) as archive:
            members = archive.infolist()
            if len(members) != 1 or not members[0].filename.endswith(".xml"):
                raise Refused(f"artifact {name} does not hold exactly one XML file")
            if members[0].file_size > MAX_XML:
                raise Refused(f"artifact {name} unpacks to more than {MAX_XML} bytes")
            text = archive.read(members[0])
        if b"<!DOCTYPE" in text or b"<!ENTITY" in text:
            raise Refused(f"artifact {name} declares XML entities")
        root = ET.fromstring(text)
    except (zipfile.BadZipFile, ET.ParseError) as error:
        raise Refused(f"artifact {name} cannot be read: {error}") from error
    return [
        {
            "classname": case.get("classname") or "",
            "name": case.get("name") or "",
            # A retried test keeps its first failure as `flakyFailure`; a clean pass has none.
            "marks": sorted(
                {child.tag for child in case} - {"system-out", "system-err", "properties"}
            ),
            "said": "\n".join(
                "".join(child.itertext()) for child in case if child.tag in ("system-out", "system-err")
            ),
        }
        for case in root.iter("testcase")
    ]


def collect(api, workflow: str, pattern: str, commit: str, repo_id: int, wait: int) -> tuple[dict, list]:
    """(source facts, test cases) of one workflow's queue run for this commit."""
    return results(api, queue_run(api, workflow, commit, repo_id, wait), pattern, repo_id)


def results(api, run: dict, pattern: str, repo_id: int, branch: str = "") -> tuple[dict, list]:
    """(source facts, test cases) of one run."""
    workflow, commit = run["path"], run["head_sha"]
    files = artifacts(api, run, pattern)
    if not files:
        kind = "pull request" if branch else "merge-queue"
        raise NoRecord(f"{kind} run {run['id']} holds no test results (its tests were skipped)")
    cases = [case for artifact in files for case in junit_of(api, artifact)]
    # A rerun that started while the files were read may have replaced them.
    again = api.json(f"/actions/runs/{run['id']}")
    check_run(again, workflow, commit, repo_id, branch)
    if (again.get("run_attempt"), again.get("conclusion")) != (run.get("run_attempt"), "success"):
        raise Refused(f"run {run['id']} was rerun while its results were read")
    source = {
        "workflow": workflow,
        "run_id": run["id"],
        "run_attempt": run["run_attempt"],
        "artifacts": [{k: item[k] for k in ("id", "name", "digest")} for item in files],
    }
    return source, cases


# ── a merge into a project branch ──────────────────────────────────────────────────────────────


def merged_pull(api, root: Path, commit: str, project: str, repo_id: int, tries: int = 4,
                sleep=time.sleep) -> dict:
    """The one pull request of a work package whose merge into `project` is this commit."""
    while True:
        found = [
            pull for pull in api.list(f"/commits/{commit}/pulls?per_page=100")
            if pull.get("merged_at") and pull.get("merge_commit_sha") == commit
        ]
        tries -= 1
        # GitHub may link the commit to its pull request a moment after the push.
        if found or not tries:
            break
        sleep(15)
    if len(found) != 1:
        raise NoRecord(f"{len(found)} merged pull requests have {commit} as merge commit, not one")
    pull, key = found[0], project.partition("/")[2]
    base, head = pull.get("base") or {}, pull.get("head") or {}
    name = str(head.get("ref") or "")
    short = re.fullmatch(rf"wp/{re.escape(key)}-([0-9a-f]{{8}})-.+", name)
    if base.get("ref") != project or not short:
        raise NoRecord(
            f"pull request {pull.get('number')} merged {name!r} into {base.get('ref')!r}, not a "
            f"branch wp/{key}-<package>-<slug> into {project}"
        )
    # Packages that were made within a minute share the eight characters in the branch name.
    words = re.split(r"[^0-9a-f-]+", str(pull.get("body") or "").lower())
    packages = {word for word in words if UUID_RE.fullmatch(word) and word.startswith(short.group(1))}
    if len(packages) != 1:
        raise NoRecord(
            f"the text of pull request {pull.get('number')} names {len(packages)} work packages with "
            f"a full id that starts with {short.group(1)}, not one"
        )
    for side in (base, head):
        if (side.get("repo") or {}).get("id") != repo_id:
            raise Refused(f"pull request {pull.get('number')} is not within this repository")
    tree = _git(root, "rev-parse", f"{commit}^{{tree}}").decode().strip()
    tested = (api.json(f"/git/commits/{head['sha']}").get("tree") or {}).get("sha")
    if tested != tree:
        raise NoRecord(
            f"the files of {commit} are not those that pull request {pull['number']} had: {AGAIN}"
        )
    return {
        "branch": project, "key": key, "package": packages.pop(), "pull_request": pull["number"],
        "head_branch": name, "head": head["sha"], "tree": tree,
    }


AGAIN = (
    "the project branch had moved on. Before merging, update the pull request's branch from the "
    "project branch and let its tests run again. After the merge only a new pull request helps"
)


def pull_run(api, workflow: str, pull: dict, repo_id: int) -> dict:
    """The newest run of `workflow` that tested the pull request's last commit."""
    file = workflow.rsplit("/", 1)[-1]
    listed = api.json(
        f"/actions/workflows/{file}/runs?event=pull_request&head_sha={pull['head']}&per_page=100"
    )
    runs = listed.get("workflow_runs") or []
    if listed.get("total_count", len(runs)) > len(runs):
        raise Refused(f"{pull['head']} has more runs of {file} than one page holds")
    for run in sorted(runs, key=lambda run: str(run.get("run_started_at")), reverse=True):
        jobs = api.json(
            f"/actions/runs/{run['id']}/attempts/{run['run_attempt']}/jobs?per_page=100"
        ).get("jobs") or []
        ran = {job.get("name"): job.get("conclusion") for job in jobs
               if job.get("conclusion") != "skipped"}
        if ran.get("classify") == "success" and set(ran) <= TEXT_JOBS:
            continue
        check_run(run, workflow, pull["head"], repo_id, pull["head_branch"])
        if (run.get("status"), run.get("conclusion")) != ("completed", "success"):
            raise NoRecord(
                f"the newest test run {run['id']} of {file} for {pull['head']} is "
                f"{run.get('status')} {run.get('conclusion')}"
            )
        return run
    raise NoRecord(f"no run of {file} tested {pull['head']}")


def collect_pull(api, workflow: str, pattern: str, pull: dict, repo_id: int) -> tuple[dict, list]:
    """(source facts, test cases) of the pull request's run, which tested the merged files."""
    run = pull_run(api, workflow, pull, repo_id)
    if not artifacts(api, run, f"tested-tree-{pull['tree']}"):
        raise NoRecord(f"run {run['id']} did not test the files of the merge commit: {AGAIN}")
    return results(api, run, pattern, repo_id, pull["head_branch"])


def _git(root: Path, *args: str) -> bytes:
    done = subprocess.run(["git", "-C", str(root), *args], capture_output=True, check=False)
    if done.returncode != 0:
        raise Refused(f"git {args[0]} failed: {_line(done.stderr.decode('utf-8', 'replace'))}")
    return done.stdout


class Before:
    """The review list and the manifests as an earlier commit has them."""

    def __init__(self, root: Path, commit: str):
        self.commit = commit
        listed = _git(
            root, "ls-tree", "-r", "--name-only", "-z", commit, "--", MANIFEST_DIR, REVIEW_FILE
        )
        names = [name for name in listed.decode().split("\0") if name]
        text = {name: _git(root, "show", f"{commit}:{name}").decode("utf-8") for name in names}
        empty = json.dumps({"schema": REVIEW_SCHEMA, "tests": {}, "helpers": {}})
        self.tests, self.helpers = _entries(text.pop(REVIEW_FILE, empty))
        self.manifests = {
            name: _toml(name, body) for name, body in text.items() if name.endswith(".toml")
        }

    def has(self, row: dict) -> bool:
        return row["written"] in (self.manifests.get(row["manifest"], {}).get("scenario") or [])

    def lost(self, root: Path) -> list[str]:
        """What this commit has and the tree changed or left out. Both may only grow."""
        tests, helpers = _entries((root / REVIEW_FILE).read_text(encoding="utf-8"))
        out = [
            f"{REVIEW_FILE}: {kind} {key}"
            for kind, then, now in (("test", self.tests, tests), ("helper", self.helpers, helpers))
            for key in then if now.get(key) != then[key]
        ]
        for name, then in self.manifests.items():
            path = root / name
            now = _toml(name, path.read_text(encoding="utf-8")) if path.is_file() else {}
            for field, value in then.items():
                if not isinstance(value, list):
                    out += [f"{name}: {field}"] * (now.get(field) != value)
                    continue
                left = now.get(field) if isinstance(now.get(field), list) else []
                out += [
                    f"{name}: {field} {item.get('id', '') if isinstance(item, dict) else item}"
                    for item in value if item not in left
                ]
        return [_line(item) for item in out]


def _toml(name: str, text: str) -> dict:
    try:
        return tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        raise Refused(f"{name} cannot be read: {error}") from error


def grown(root: Path, pull: dict, commit: str, rows: list[dict]) -> Before:
    """`main` as the project branch last took it, after checking what was added since.

    The review list and the manifests may only grow, both since `main` and in this pull request. A
    row that this pull request adds must be of its own project and work package.
    """
    main_commit = _git(root, "merge-base", "origin/main", commit).decode().strip()
    main, earlier = Before(root, main_commit), Before(root, f"{commit}^1")
    for before, who in ((main, "main"), (earlier, pull["branch"])):
        lost = before.lost(root)
        if lost:
            raise Refused(f"changed or removed what {who} already had: {'; '.join(lost)}")
    for row in rows:
        if main.has(row) or earlier.has(row):
            continue
        given = row["wp"] if isinstance(row["wp"], list) else [row["wp"]]
        if row["project"] != pull["key"] or pull["package"] not in given:
            raise Refused(
                f"{row['manifest']}: {row['id']} was added for another project or work package than "
                f"that of {pull['head_branch']}"
            )
    return main


def not_on(main: Before | None, root: Path, row: dict) -> list[str]:
    """What proves this row and is not on `main` yet, so nobody judged it for `main`."""
    if not main:
        return []
    out = [] if main.has(row) else [f"the row {row['id']} in {row['manifest']}"]
    if row["test"] and row["test"] not in main.tests:
        out.append(f"the review entry of {row['test']}")
    try:
        used = helpers_of(root, row["test"]) if row["test"] else []
    except (LookupError, OSError, UnicodeDecodeError):
        used = []  # such a test has no valid entry, so its row proves nothing
    return out + [f"the review entry of helper {path}" for path in used if path not in main.helpers]


# ── the manifests and the review list ──────────────────────────────────────────────────────────


def read_manifests(root: Path) -> tuple[dict[str, str], list[dict]]:
    """({manifest: sha256}, every scenario row) of every acceptance manifest on this commit."""
    digests: dict[str, str] = {}
    rows: list[dict] = []
    for path in sorted((root / MANIFEST_DIR).glob("*.toml")):
        relative = path.relative_to(root).as_posix()
        raw = path.read_bytes()
        digests[relative] = "sha256:" + hashlib.sha256(raw).hexdigest()
        try:
            document = tomllib.loads(raw.decode("utf-8"))
        except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
            raise Refused(f"{relative} cannot be read: {error}") from error
        project = str((document.get("project") or {}).get("key") or "")
        for index, row in enumerate(document.get("scenario") or [], start=1):
            if not isinstance(row, dict):
                raise Refused(f"{relative}: scenario row {index} is not a table")
            identifier = re.sub(
                r"^@verify\s*[=:]\s*", "", str(row.get("id") or row.get("verify") or "").strip()
            )
            if not ID_RE.fullmatch(identifier) or not project:
                raise Refused(f"{relative}: scenario row {index} has no valid id or project key")
            text = str(row.get("description") or row.get("purpose") or "")
            rows.append(
                {
                    "id": identifier,
                    "project": project,
                    "manifest": relative,
                    "description_sha256": hashlib.sha256(text.encode("utf-8")).hexdigest(),
                    "test": str(row.get("test") or "").strip(),
                    "command": str(row.get("command") or "").strip(),
                    "wp": row.get("wp"),
                    "written": row,
                }
            )
    if not rows:
        raise Refused(f"no scenario row was found under {MANIFEST_DIR}")
    return digests, rows


def plan_ids(root: Path) -> set[str]:
    """Every WBS id of the tracked plan. None of them is the id of a live WBS node."""
    try:
        nodes = json.loads((root / PLAN_FILE).read_text(encoding="utf-8"))["wbs_nodes"]
        return {str(node["id"]).lower() for node in nodes}
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise Refused(f"{PLAN_FILE} cannot be read, so plan ids cannot be told apart: {error}") from error


def snapshot_ids(root: Path) -> set[str] | None:
    """The live work packages of the rendered snapshot; None when there is none, as in CI."""
    file = root / SNAPSHOT_FILE
    if not file.is_file():
        return None
    try:
        nodes = json.loads(file.read_text(encoding="utf-8"))["wbs_nodes"]
        return {str(node["id"]) for node in nodes if node.get("kind") == "work_package"}
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        raise Refused(f"{SNAPSHOT_FILE} cannot be read: {error}") from error


def packages(given: object, plan: set[str], snapshot: set[str] | None) -> tuple[list[str], str, str]:
    """(work packages, what was checked, why it is invalid) of one row's `wp`."""
    if given is None:
        return [], WP_NONE, "the manifest row names no `wp`, so it proves nothing for any package"
    named = given if isinstance(given, list) else [given]
    if not named:
        return [], WP_INVALID, "`wp` is an empty list"
    for value in named:
        if isinstance(value, str) and value.lower().removeprefix("wp:") in plan:
            return [], WP_INVALID, (
                f"`wp` {_line(value)} is a plan id, as used in `wp:` issue labels. Use the live WBS "
                "node id of the same package, the one `wbs.get` finds"
            )
        if not isinstance(value, str) or not UUID_RE.fullmatch(value):
            return [], WP_INVALID, f"`wp` {_line(value)!r} is not a lowercase UUID of a live WBS node"
    if len(set(named)) != len(named):
        return [], WP_INVALID, "`wp` names a package twice"
    if snapshot is None:
        return named, WP_UNCHECKED, ""
    if set(named) <= snapshot:
        return named, WP_IN, ""
    return named, WP_NOT_IN, f"`wp` {_line(named)} is no work package of the live record's snapshot"


def read_review(root: Path) -> tuple[dict[str, dict], dict[str, str], dict[str, str]]:
    """(the test entries that count, {test: why} of the others, {helper file: why} of bad entries).

    An entry approves content, not a name. A test's entry counts only together with a valid entry of
    every helper file the test uses, so a changed helper needs one renewal and not one per test.
    """
    try:
        text = (root / REVIEW_FILE).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        raise Refused(f"{REVIEW_FILE} cannot be read: {error}") from error
    tests, helpers = _entries(text)
    bad = {path: _helper_fault(root, path, entry) for path, entry in helpers.items()}
    faults = {}
    for key, entry in tests.items():
        why = _fault(root, key, entry)
        if not why:
            try:
                used = helpers_of(root, key)
            except (LookupError, OSError, UnicodeDecodeError) as error:
                why = f"does not count: {error}"
            else:
                why = "; ".join(
                    f"does not count: the helper {path} "
                    + (bad[path] if path in helpers else "has no entry under `helpers`")
                    for path in used
                    if path not in helpers or bad[path]
                )
        faults[key] = why
    return (
        {key: entry for key, entry in tests.items() if not faults[key]},
        {key: why for key, why in faults.items() if why},
        {path: why for path, why in bad.items() if why},
    )


def _entries(text: str) -> tuple[dict[str, object], dict[str, object]]:
    """({test: entry}, {helper file: entry}) as written."""
    def once(pairs: list[tuple[str, object]]) -> dict[str, object]:
        if len({key for key, _ in pairs}) != len(pairs):
            raise ValueError("a key is given twice")
        return dict(pairs)

    try:
        document = json.loads(text, object_pairs_hook=once)
    except ValueError as error:
        raise Refused(f"{REVIEW_FILE} cannot be read: {error}") from error
    if not isinstance(document, dict) or document.get("schema") != REVIEW_SCHEMA:
        raise Refused(f"{REVIEW_FILE} is not a {REVIEW_SCHEMA} document")
    tests, helpers = document.get("tests"), document.get("helpers")
    if not isinstance(tests, dict) or not isinstance(helpers, dict):
        raise Refused(f"{REVIEW_FILE} needs both `tests` and `helpers`")
    return tests, helpers


def _signed(root: Path, path: str, entry: object, claims: dict[str, str]) -> str:
    """Why an entry is incomplete, or approves other content than `path` has now; or ''."""
    if not isinstance(entry, dict):
        return "has an entry that is not an object"
    for field in ("reason", "reviewed_by"):
        if not isinstance(entry.get(field), str) or not entry[field].strip():
            return f"has an entry without {field}"
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", str(entry.get("reviewed_at") or "")):
        return "has an entry without a reviewed_at date (YYYY-MM-DD)"
    for field, meaning in claims.items():
        if entry.get(field) is not True:
            return f"has an entry that does not state `{field}: true` ({meaning})"
    if not re.fullmatch(r"[0-9a-f]{64}", str(entry.get("sha256") or "")):
        return "has an entry without a valid sha256 (64 lowercase hex digits)"
    if hashlib.sha256((root / path).read_bytes()).hexdigest() != entry["sha256"]:
        return (
            f"changed after {entry['reviewed_by']} reviewed it on {entry['reviewed_at']}. To renew the "
            f"entry, have the change reviewed, then set sha256 (shasum -a 256 {path}), reviewed_by and "
            "reviewed_at"
        )
    return ""


def _fault(root: Path, key: str, entry: object) -> str:
    """Why one test's own entry does not count, or ''. Its helpers are judged apart."""
    if not _names_something(root, key):
        return "names nothing in this tree"
    ids = entry.get("ids") if isinstance(entry, dict) else None
    if isinstance(entry, dict) and (
        not isinstance(ids, list) or not ids or not all(isinstance(one, str) for one in ids)
    ):
        return "has an entry without `ids`, the scenarios this test proves"
    return _signed(root, key.partition("::")[0], entry, TEST_CLAIMS)


def _helper_fault(root: Path, path: str, entry: object) -> str:
    if ".." in path.split("/") or path.startswith("/") or not (root / path).is_file():
        return "names no file in this tree"
    return _signed(root, path, entry, HELPER_CLAIMS)


_line = attest.log_line


def note(level: str, file: str, text: object) -> None:
    """One GitHub annotation. Row data in it cannot start a second command."""
    where = f" file={re.sub(r'[^A-Za-z0-9._/-]', '_', file)}" if file else ""
    print(f"::{level}{where}::{_line(text).replace('%', '%25')}")


def check_review(root: Path, base: str) -> int:
    """The PR check: show every changed entry, fail on a fault in what this pull request binds.

    A pull request that only changes a helper stays green: the rows that depend on the helper stop
    counting until its entry is renewed, and a warning names them.
    """
    def git(*args: str) -> subprocess.CompletedProcess:
        return subprocess.run(["git", "-C", str(root), *args], capture_output=True, check=False)

    fork = git("merge-base", base, "HEAD")
    if fork.returncode != 0:
        raise Refused(f"no common commit with {base}: {_line(fork.stderr.decode())}")
    start = fork.stdout.decode().strip()

    def before(path: str) -> bytes | None:
        shown = git("show", f"{start}:{path}")
        return shown.stdout if shown.returncode == 0 else None

    listed = git("diff", "--name-only", "--no-renames", "-z", start)
    if listed.returncode != 0:
        raise Refused(f"the changes since {start} cannot be listed: {_line(listed.stderr.decode())}")
    changed = {name for name in listed.stdout.decode().split("\0") if name}
    good, faults, bad = read_review(root)
    now = _entries((root / REVIEW_FILE).read_text(encoding="utf-8"))
    empty = json.dumps({"schema": REVIEW_SCHEMA, "tests": {}, "helpers": {}})
    then = _entries((before(REVIEW_FILE) or empty.encode()).decode())
    lines, failed = [], False
    for kind, new, old in (("test", now[0], then[0]), ("helper", now[1], then[1])):
        for key in sorted({*new, *old}):
            if key in new and key in old and new[key] == old[key]:
                continue
            if key not in new:
                lines.append(f"review entry REMOVED: {kind} {_line(key)}")
                continue
            fields = new[key] if isinstance(new[key], dict) else {}
            also = key.partition("::")[0] in changed
            lines.append(
                f"review entry {'CHANGED' if key in old else 'ADDED'}: {kind} {_line(key)}"
                f" | file {'ALSO CHANGED in this pull request' if also else 'unchanged'}"
                + (f" | proves {_line(fields.get('ids'))}" if kind == "test" else "")
                + f" | sha256 {_line(fields.get('sha256'))}"
                f" | `reviewed_by` says {_line(fields.get('reviewed_by'))} on {_line(fields.get('reviewed_at'))}"
                f" | {_line(fields.get('reason'))}"
            )
    for line in lines:
        note("notice", REVIEW_FILE, line)
    rows = read_manifests(root)[1]
    bound: set[str] = set()  # the tests of every row this pull request adds or changes
    for path in {row["manifest"] for row in rows} & changed:
        old_rows = _rows_as_written(before(path))
        bound |= {
            row["test"] for row in rows
            if row["manifest"] == path and row["written"] not in old_rows
        }
    for path, why in bad.items():
        # A stale entry is no fault of this pull request unless it wrote the entry.
        caused = now[1][path] != then[1].get(path)
        failed = failed or caused
        note("error" if caused else "warning", REVIEW_FILE, f"helper {path} {why}")
    for key, why in faults.items():
        own = key not in then[0] or now[0][key] != then[0][key] or key.partition("::")[0] in changed
        caused = own or key in bound
        failed = failed or caused
        ids = [row["id"] for row in rows if row["test"] == key]
        packages_hit = sorted({_line(row["wp"]) for row in rows if row["test"] == key and row["wp"]})
        lost = (
            f" -- scenarios that do not count until this is renewed: {', '.join(ids)}; work packages: "
            f"{', '.join(packages_hit) or 'none named'}. If one of these packages is already accepted, "
            "its proof no longer holds for new commits" if ids else " -- no scenario names this test"
        )
        note("error" if caused else "warning", REVIEW_FILE, f"{key} {why}{lost}")
    plan, snapshot = plan_ids(root), snapshot_ids(root)
    for row in rows:
        why = packages(row["wp"], plan, snapshot)[2]
        # A row without `test` proves nothing yet, so it may leave `wp` out.
        if why and (row["test"] or row["wp"] is not None):
            caused = row["manifest"] in changed
            failed = failed or caused
            note("error" if caused else "warning", row["manifest"], f"{row['id']}: {why}")
    print(
        f"{REVIEW_FILE}: {len(good)} of {len(now[0])} test entries and {len(now[1]) - len(bad)} of "
        f"{len(now[1])} helper entries count; {len(lines)} changed since {start}"
    )
    if lines and os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as handle:
            handle.write("".join(f"- {line}\n" for line in ["Evidence review list:", *lines]))
    return 1 if failed else 0


def _rows_as_written(raw: bytes | None) -> list[dict]:
    """The scenario rows of a manifest on the base; none when it was missing or damaged there."""
    try:
        return list(tomllib.loads((raw or b"").decode("utf-8")).get("scenario") or [])
    except (UnicodeDecodeError, tomllib.TOMLDecodeError, TypeError):
        return []


def _names_something(root: Path, key: str) -> bool:
    path, _, name = key.partition("::")
    file = root / path
    if ".." in path.split("/") or not file.is_file():
        return False
    if RUST_RE.fullmatch(key):
        return name.rsplit("::", 1)[-1] in rust_items(file)
    if WEB_RE.fullmatch(key):
        return bool(_tag(name.removeprefix("@verify=")).search(file.read_text(encoding="utf-8")))
    if PYTHON_RE.fullmatch(key):
        want, _, method = name.partition(".")
        for node in ast.parse(file.read_text(encoding="utf-8")).body:
            if isinstance(node, ast.ClassDef) and node.name == want:
                return not method or any(getattr(item, "name", "") == method for item in node.body)
        return False
    # A script's filters are its own business: an unknown one never prints `ok: <id>`.
    return bool(HARNESS_RE.fullmatch(key))


def _tag(identifier: str) -> re.Pattern:
    return re.compile(rf"(?<![A-Za-z0-9._:/@-])@verify={re.escape(identifier)}(?![A-Za-z0-9._:/-])")


# ── the helper files a test uses ───────────────────────────────────────────────────────────────

RUST_TOKEN_RE = re.compile(
    r"""//[^\n]*|/\*.*?\*/|b?r(\#*)".*?"\1|b?"(?:\\.|[^"\\])*"|'(?:\\[^']+|[^'\\])'""", re.DOTALL
)
# Not `&'static str` and not `*const T`: those are types, not items.
ITEM_RE = re.compile(
    r"(?<![*'\w])(?:(?:const\s+)?fn|const|static|macro_rules!)\s+(?:mut\s+)?(\w+)"
)
MOD_RE = re.compile(
    r"""(?:\#\[path\s*=\s*"([^"]+)"\]\s*)?(?:\#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;"""
)
HELPER_NAME_RE = re.compile(r"^(?:tests?|testing|testkit|fixtures?|mocks?)(?:_|$)|_(?:testkit|testing|fixtures?|mocks?)$")
WEB_ENDS = (".ts", ".tsx", ".js", ".mjs", ".json")
INCLUDE_RE = re.compile(r"""\binclude!\s*[(\[{]\s*(?:"([^"]+)"\s*[)\]}])?""")
# `return;`, `return Ok(());`, or either one ending a match arm or a block.
RETURN_RE = re.compile(r"\breturn\s*(?:Ok\s*\(\s*\(\s*\)\s*\)\s*)?[;,})]")


def _mask(text: str, strings: bool) -> str:
    """Blank comments (and strings) with spaces, so offsets and brace counts stay right."""

    def blank(match: re.Match) -> str:
        token = match.group(0)
        if not strings and not token.startswith(("//", "/*")):
            return token
        return re.sub(r"[^\n]", " ", token)

    return RUST_TOKEN_RE.sub(blank, text)


def _paths(code: str, roots: str) -> list[str]:
    """What masked Rust source names after one of `roots`: `a::b` or a whole `use` tree."""
    trees = re.findall(rf"\buse\s+(?:::\s*)?(?:{roots})\b([^;]*);", code)
    return trees + re.findall(rf"\b(?:{roots})((?:\s*::\s*\w+)+)", code)


@functools.lru_cache(maxsize=None)
def rust_items(file: Path) -> dict[str, list[str]]:
    """{name: [source]} of every function, constant and local macro in one Rust file."""
    text = file.read_text(encoding="utf-8")
    masked, code = _mask(text, True), _mask(text, False)
    items: dict[str, list[str]] = {}
    for match in ITEM_RE.finditer(masked):
        end = match.end()
        depth = 0
        constant = not re.match(r"(?:const\s+)?fn\b|macro_rules!", match.group(0))
        while end < len(masked):
            char = masked[end]
            if char in "{([":
                depth += 1
            elif char in "})]":
                depth -= 1
                if depth == 0 and char == "}" and not constant:
                    break
            elif char == ";" and depth == 0:
                break
            end += 1
        items.setdefault(match.group(1), []).append(code[match.start() : end + 1])
    return items


@functools.lru_cache(maxsize=None)
def modules(entry: Path) -> dict[str, list[Path]]:
    """{name: files} of the modules one Rust file declares; `#[path]` may leave the crate."""
    out: dict[str, list[Path]] = {}
    text = entry.read_text(encoding="utf-8")
    if not re.search(r"\bmod\s+\w+\s*;", text):
        return out
    for given, module in MOD_RE.findall(_mask(text, False)):
        nested = f"{entry.stem}/{module}"
        options = [given] if given else [
            f"{module}.rs", f"{module}/mod.rs", f"{nested}.rs", f"{nested}/mod.rs"
        ]
        files = [(entry.parent / option).resolve() for option in options]
        out.setdefault(module, []).extend(file for file in files if file.is_file())
    return out


@functools.lru_cache(maxsize=None)
def workspace_crates(root: Path) -> str:
    """The Rust names of this repository's crates, as alternatives of a pattern."""
    names = set()
    for file in [*root.glob("crates/*/Cargo.toml"), *root.glob("apps/*/Cargo.toml")]:
        names.add(str(tomllib.loads(file.read_text(encoding="utf-8"))["package"]["name"]).replace("-", "_"))
    return "|".join(sorted(names)) or "(?!)"


@functools.lru_cache(maxsize=None)
def _declared(crate: Path) -> dict[str, set[Path]]:
    """{name: files} of every module the test crate's top-level files declare."""
    out: dict[str, set[Path]] = {}
    for entry in sorted((crate / "tests").glob("*.rs")):
        for module, files in modules(entry).items():
            out.setdefault(module, set()).update(files)
    return out


@functools.lru_cache(maxsize=None)
def _uses(root: Path, crate: Path, path: Path) -> frozenset[Path]:
    """The helper files one Rust test file names itself; LookupError for one that cannot be found."""
    text, here = path.read_text(encoding="utf-8"), path.name
    code, own, declared = _mask(text, True), modules(path), _declared(crate)
    out: set[Path] = set()

    def add(module: str, files: list[Path] | set[Path]) -> None:
        if not files:
            raise LookupError(f"{here} uses the module `{module}`, whose file cannot be found")
        out.update(files)

    for module, files in own.items():
        add(module, files)
    for given in INCLUDE_RE.findall(_mask(text, False)):
        target = (path.parent / given).resolve()
        if not given or not target.is_file():
            raise LookupError(f"{here} includes code that cannot be found")
        out.add(target)
    named = set(re.findall(r"\w+|\*", " ".join(_paths(code, "crate|super|self"))))
    for module, files in declared.items():
        if module in named or ("*" in named and re.search(rf"\b{module}\s*::", code)):
            add(module, files)
    for first in re.findall(r"\bcrate\s*::\s*(\w+)", code):
        if first not in declared and first not in own:
            raise LookupError(f"{here} uses `crate::{first}`, which is no module of the test crate")
    crates = workspace_crates(root)
    helper = [name for name in crates.split("|") if HELPER_NAME_RE.search(name) and re.search(rf"\b{name}\b", code)]
    helper += [w for w in re.findall(r"\w+", " ".join(_paths(code, crates))) if HELPER_NAME_RE.search(w)]
    if helper:
        raise LookupError(
            f"{here} uses the test helper `{helper[0]}` of a product crate, which has no entry of its "
            "own; move it to tests/"
        )
    return frozenset(out)


def rust_helpers(root: Path, crate: Path, file: Path) -> set[Path]:
    """Every test helper file that a test of `tests/` can reach, directly or through another one.

    A file counts with all the modules it declares, and with every module of the test crate it names
    after `crate::`, `super::` or `self::`. What cannot be found is an error, never left out.
    """
    seen: set[Path] = set()
    todo = [file]
    while todo:
        path = todo.pop()
        if path not in seen:
            seen.add(path)
            todo.extend(_uses(root, crate, path))
    return seen - {file}


def text_helpers(root: Path, file: Path) -> set[Path]:
    """Every test helper file that a script, Python or browser test names, also through another."""
    seen: set[Path] = set()
    todo = [file]
    while todo:
        path = todo.pop()
        if path in seen:
            continue
        seen.add(path)
        text, here = path.read_text(encoding="utf-8"), path.name
        if path.suffix == ".py":
            todo += _named_scripts(root, path, text)
            for node in ast.walk(ast.parse(text)):
                if isinstance(node, ast.Import):
                    names = [alias.name for alias in node.names]
                elif isinstance(node, ast.ImportFrom):
                    names = [node.module or ""]
                else:
                    continue
                for name in (name.partition(".")[0] for name in names):
                    neighbour = path.parent / f"{name}.py"
                    if neighbour.is_file():
                        todo.append(neighbour)
                    elif name not in sys.stdlib_module_names and not _is_script(root, f"{name}.py"):
                        raise LookupError(f"{here} imports `{name}`, which cannot be found")
        elif path.suffix in WEB_ENDS:
            imports = set(re.findall(r"""\b(?:from|import|require)\s*\(?\s*["'`](\.[^"'`\n]*)["'`]""", text))
            for given in imports | set(re.findall(r"""["'`](\.\.?/[^"'`\n]+)["'`]""", text)):
                options = [(path.parent / f"{given}{end}").resolve() for end in ("", *WEB_ENDS, "/index.ts")]
                found = [option for option in options if option.is_file()]
                if found:
                    todo.append(found[0])
                elif given in imports:
                    raise LookupError(f"{here} imports `{given}`, which cannot be found")
        else:  # a shell script, or what one reads in under any name
            code = _shell_code(text)
            todo += _named_scripts(root, path, code)
            for given in _read_in(code):
                found = _written_path(root, given)
                if len(found) != 1:
                    raise LookupError(
                        f"{here} reads in {_line(given)}, which names {len(found)} files of this "
                        "repository; write a path that names exactly one"
                    )
                todo += found
    return seen - {file}


# One shell word, on one line: quoted parts, `$(...)`, `${...}` and plain characters, joined.
SHELL_WORD = (
    r"""(?:"(?:\\.|[^"\\\n])*"|'[^'\n]*'|\$\((?:[^()]|\([^()]*\))*\)|\$\{[^}]*\}|[^\s;&|<>()"'`])+"""
)
# Where a command may start: a line, a separator, a quote (`bash -c "..."`), a keyword, an assignment.
SHELL_START = (
    r"""(?:^|[;&|(){}`!"']|\b(?:then|do|else|elif|if|while|until|time|command|builtin|exec|env)\b)[ \t]*"""
    rf"(?:\w+=(?:{SHELL_WORD})?[ \t]+)*"
)
SOURCE_RE = re.compile(rf"{SHELL_START}(?:(?:command|builtin)[ \t]+)?(?:source|\.)[ \t]+({SHELL_WORD}|<\([^)]*\))", re.M)
# `source` before a file name counts anywhere, whatever stands in front of it.
SOURCE_FILE_RE = re.compile(rf"\bsource[ \t]+(?=\S*\.(?:sh|bash|inc)\b)({SHELL_WORD})")
EVAL_RE = re.compile(rf"{SHELL_START}eval[ \t]+((?:{SHELL_WORD}[ \t]*)*)", re.M)
EVAL_FILE_RE = re.compile(rf"\$\([ \t]*(?:cat[ \t]+|<[ \t]*)({SHELL_WORD})[ \t]*\)")
PYTHON_BODY_RE = re.compile(
    r"""^([^\n]*\bpython3?\b[^\n|;&]*<<-?[ \t]*(['"])(\w+)\2[^\n]*\n).*?^[ \t]*\3[ \t]*$""", re.M | re.S
)
RUN_RE = re.compile(rf"\b(?:bash|sh|python3?)[ \t]+(?:-\S+[ \t]+)*({SHELL_WORD})")


def _shell_code(text: str) -> str:
    """A shell script without comments, its continued lines joined.

    Quotes are followed within a line only: text in a here-document may hold a lone apostrophe. What
    follows a `#` stays when a quote may be open there, which can only add a file or a refusal.
    """
    out = []
    for line in re.sub(r"\\\n", " ", text).split("\n"):
        quote, at, end = "", 0, len(line)
        while at < len(line):
            char = line[at]
            if char == "\\" and quote != "'":
                at += 1
            elif quote:
                quote = "" if char == quote else quote
            elif char in "'\"":
                quote = char
            elif char == "#" and (at == 0 or line[at - 1] in " \t;&|()"):
                # An odd number of quotes may close a string that an earlier line opened; the
                # apostrophe of "doesn't" does not.
                rest = re.sub(r"(?<=[a-z])'(?=[a-z])", "", line[at:])
                end = at if rest.count('"') % 2 == 0 and rest.count("'") % 2 == 0 else end
                break
            at += 1
        out.append(line[:end])
    return "\n".join(out)


def _read_in(code: str) -> list[str]:
    """Every file, as written, whose text a shell script runs as its own: `source`, `.`, `eval`.

    The body of a quoted here-document that Python reads is no shell, so `source = 1` in it is none.
    """
    code = PYTHON_BODY_RE.sub(r"\1", code)
    out = SOURCE_RE.findall(code) + SOURCE_FILE_RE.findall(code)
    for rest in EVAL_RE.findall(code):
        out += EVAL_FILE_RE.findall(rest)
        if not EVAL_FILE_RE.search(rest) or re.search(r"[$`]", EVAL_FILE_RE.sub("", rest)):
            out.append(f"eval {rest}")
    return sorted(set(out))


@functools.lru_cache(maxsize=None)
def _files(root: Path) -> dict[str, list[str]]:
    """{file name: paths} of what git does not ignore; of every file outside a repository."""
    done = subprocess.run(
        ["git", "-C", str(root), "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        capture_output=True, check=False,
    )
    if done.returncode == 0:
        names = {name for name in done.stdout.decode().split("\0") if name}
    else:
        names = {path.relative_to(root).as_posix() for path in root.rglob("*") if path.is_file()}
    out: dict[str, list[str]] = {}
    for name in sorted(names):
        out.setdefault(name.rpartition("/")[2], []).append(name)
    return out


def _written_path(root: Path, word: str) -> list[Path]:
    """The repository files a shell word can mean: those whose path ends in what is written.

    The working directory is not known, so a path that ends two files is ambiguous. A leading
    `$DIR/` or `$(...)/` may stand for any directory. Everything else that is not literal names none.
    """
    plain = re.sub(r"[\"']", "", word)
    match = re.fullmatch(r"(?:.*(?:\$\w+|\$[@*#?$!-]|[)}])(?=/))?([\w./@+-]+)", plain, re.DOTALL)
    if not match or (plain.startswith("/") and match[1] == plain):
        return []
    parts = [part for part in match[1].split("/") if part not in ("", ".")]
    while parts and parts[0] == "..":
        parts.pop(0)
    if not parts or ".." in parts:
        return []
    ending = "/".join(parts)
    return [
        (root / name).resolve() for name in _files(root).get(parts[-1], [])
        if (name == ending or name.endswith(f"/{ending}")) and (root / name).is_file()
    ]


def _named_scripts(root: Path, path: Path, text: str) -> list[Path]:
    """The test scripts a script names or runs: its neighbours, and any below scripts/ci/tests/."""
    words = set(re.findall(r"[\w./-]*[\w-]\.(?:py|sh|bash|inc)\b", text)) | set(RUN_RE.findall(text))
    tests = root / "scripts/ci/tests"
    out = {path.parent / Path(word).name for word in words if (path.parent / Path(word).name).is_file()}
    for word in words:
        out |= {found for found in _written_path(root, f"$D/{word}" if word.startswith("/") else word)
                if tests in found.parents}
    return sorted(out)


@functools.lru_cache(maxsize=None)
def _is_script(root: Path, name: str) -> list[Path]:
    """The repository scripts of that file name: the product of a script test, or what it sources."""
    return sorted(root.glob(f"scripts/**/{name}")) + sorted(root.glob(f"docs/design/scripts/**/{name}"))


@functools.lru_cache(maxsize=None)
def helpers_of(root: Path, key: str) -> list[str]:
    """The helper files of one test reference, as paths; LookupError when one cannot be found."""
    root = root.resolve()
    file = (root / key.partition("::")[0]).resolve()
    if not file.is_file():
        raise LookupError(f"{key} names a missing file")
    if not RUST_RE.fullmatch(key):
        found = text_helpers(root, file)
    else:
        crate = next((p for p in file.parents if (p / "Cargo.toml").is_file()), root)
        # A unit test lives in the product file it tests; what that file uses is the product.
        found = rust_helpers(root, crate, file) if crate / "tests" in file.parents else set()
    outside = [path for path in found if root not in path.parents]
    if outside:
        raise LookupError(f"{key} uses {outside[0].name}, which is outside this repository")
    return sorted(path.relative_to(root).as_posix() for path in found)


def bounded(argv: list[str], root: Path, seconds: float) -> tuple[int, str, str]:
    """(exit code, stdout, stderr). At the time limit every process it started is stopped too."""
    with subprocess.Popen(
        argv, cwd=root, env=attest._exec_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        text=True, errors="replace", start_new_session=True,
    ) as child:
        try:
            out, err = child.communicate(timeout=max(seconds, 1))
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.communicate()
            raise
    return child.returncode, out, err


def rust_target(root: Path, path: str, tail: str) -> tuple[Path, str, str]:
    """(crate directory, JUnit classname, JUnit test name) of a `path.rs::test` reference."""
    file = root / path
    if not file.is_file():
        raise LookupError(f"{path} does not exist on this commit")
    crate = next((p for p in file.parents if (p / "Cargo.toml").is_file()), None)
    if crate is None or crate == root:
        raise LookupError(f"{path} belongs to no crate")
    cargo = tomllib.loads((crate / "Cargo.toml").read_text(encoding="utf-8"))
    package = cargo["package"]["name"]
    inner = file.relative_to(crate).as_posix()
    if inner.startswith("src/"):
        parts = inner[len("src/") : -len(".rs")].split("/")
        if parts == ["main"] or parts[0] == "bin":
            raise LookupError(f"{path} is a binary; name a test of the library or of tests/")
        if parts[-1] in ("lib", "mod"):
            parts.pop()
        return crate, package, "::".join([*parts, tail])
    found = set()
    targets = [t for t in cargo.get("test") or [] if t.get("path")]
    for target in targets:
        if target["path"] == inner:
            found.add((f"{package}::{target['name']}", tail))
            continue
        entry = crate / target["path"]
        if not entry.is_file():
            continue
        code = _mask(entry.read_text(encoding="utf-8"), False)
        for given, module in MOD_RE.findall(code):
            options = [given] if given else [f"{module}.rs", f"{module}/mod.rs"]
            if any((entry.parent / option).resolve() == file.resolve() for option in options):
                found.add((f"{package}::{target['name']}", f"{module}::{tail}"))
    if not found and cargo["package"].get("autotests", True) and inner.count("/") == 1:
        found.add((f"{package}::{file.stem}", tail))
    if len(found) != 1:
        raise LookupError(f"{path} is built into {len(found)} test binaries, expected one")
    return (crate, *found.pop())


# ── one row ────────────────────────────────────────────────────────────────────────────────────


def judged(cases: list[dict], what: str) -> tuple[str, bool, str]:
    """(class, passed, detail) of the one JUnit case a row is bound to."""
    if not cases:
        return "not-run", False, f"{what} is not in the results: it did not run"
    if len(cases) > 1:
        return "not-run", False, f"{what} matches {len(cases)} results, expected one"
    if cases[0]["marks"] == ["skipped"]:
        return "not-run", False, f"{what} was skipped"
    if SKIP_RE.search(cases[0]["said"]):
        return "not-run", False, f"{what} says in its own output that it skipped itself"
    if cases[0]["marks"]:
        return "executed", False, f"{what} did not pass cleanly ({', '.join(cases[0]['marks'])})"
    return "executed", True, f"{what} ran and passed"


def unnamed(root: Path, command: str) -> tuple[str, bool, str]:
    """A row with no `test`: say what its command is, never run it."""
    tokens = command.split()
    path = root / tokens[1] if len(tokens) > 1 else None
    if path is None or not path.is_file():
        return "unbound", False, "the manifest row names no `test`"
    kind = harness_kinds.classify_path(path, root)["kind"]
    kind = "unreviewed" if kind == "executed" else kind
    return kind, False, f"the manifest row names no `test`; its command is a {kind} script"


class OutOfTime(Exception):
    """The time for tests run by this producer was used up."""


class Judge:
    """Decides one row at a time against the results of this commit."""

    def __init__(self, root: Path, review: dict[str, dict], rust: list[dict], web: list[dict] | None,
                 faults: dict[str, str] | None = None):
        self.root, self.review, self.web, self.faults = root, review, web, faults or {}
        self.rust: dict[tuple[str, str], list[dict]] = {}
        for case in rust:
            self.rust.setdefault((case["classname"], case["name"]), []).append(case)
        self.deadline = time.monotonic() + EXEC_BUDGET

    def row(self, row: dict) -> tuple[str, bool, str]:
        test = row["test"]
        if not test:
            return unnamed(self.root, row["command"])
        for pattern, judge in (
            (RUST_RE, self._rust),
            (WEB_RE, self._web),
            (PYTHON_RE, self._python),
            (HARNESS_RE, self._harness),
        ):
            match = pattern.fullmatch(test)
            if match:
                if ".." in match.group(1).split("/"):
                    break
                try:
                    return judge(row, match.group(1), match.group(2))
                except OutOfTime:
                    return "not-run", False, "the time for tests run by this producer was used up"
        return "unbound", False, f"`{test}` is not a test reference this producer knows"

    def entry(self, row: dict) -> dict | None:
        """The valid entry of this very test, when it names this very scenario."""
        entry = self.review.get(row["test"])
        return entry if entry and row["id"] in entry["ids"] else None

    def _unreviewed(self, row: dict, path: str) -> tuple[str, bool, str] | None:
        if not (self.root / path).is_file():
            return "unbound", False, f"{path} does not exist on this commit"
        if row["test"] not in self.review:
            why = self.faults.get(row["test"])
            return "unreviewed", False, f"`{row['test']}` has no valid entry in {REVIEW_FILE}" + (
                f": it {why}" if why else ""
            )
        if not self.entry(row):
            return "unreviewed", False, f"the entry of `{row['test']}` does not name {row['id']} in `ids`"
        return None

    def _rust(self, row: dict, path: str, tail: str) -> tuple[str, bool, str]:
        try:
            _crate, classname, name = rust_target(self.root, path, tail)
        except LookupError as error:
            return "unbound", False, str(error)
        function = tail.rsplit("::", 1)[-1]
        bodies = rust_items(self.root / path).get(function)
        if not bodies:
            return "unbound", False, f"{path} defines no `{function}`"
        refusal = self._unreviewed(row, path)
        if refusal:
            return refusal
        if any(RETURN_RE.search(_mask(body, True)) for body in bodies):
            return "not-run", False, f"`{function}` holds an empty `return`, so it may end before it tests"
        cases = self.rust.get((classname, name), [])
        if len(cases) == 1 and not cases[0]["marks"] and not cases[0]["said"].strip():
            return "not-run", False, f"the results hold no output of {name}, so a skip would not show"
        return judged(cases, f"{classname} {name}")

    def _web(self, row: dict, path: str, identifier: str) -> tuple[str, bool, str]:
        if identifier != row["id"]:
            return "unbound", False, f"the test names @verify={identifier}, not this row's id"
        refusal = self._unreviewed(row, path)
        if refusal:
            return refusal
        if self.web is None:
            return "not-run", False, "the browser suite did not run for this commit"
        tag = _tag(identifier)
        inner = path[len(WEB_ROOT) :]
        cases = [c for c in self.web if c["classname"] == inner and tag.search(c["name"])]
        return judged(cases, f"{path} @verify={identifier}")

    def _run(self, argv: list[str]) -> tuple[int, str, str]:
        """Run one reviewed test within what is left of the budget."""
        left = self.deadline - time.monotonic()
        if left <= 0:
            raise OutOfTime
        return bounded(argv, self.root, min(EXEC_TIMEOUT, left))

    def _python(self, row: dict, path: str, name: str) -> tuple[str, bool, str]:
        refusal = self._unreviewed(row, path)
        if refusal:
            return refusal
        with tempfile.TemporaryDirectory() as scratch:
            report = Path(scratch) / "report.json"
            try:
                _code, out, err = self._run(
                    [sys.executable, "-I", str(Path(__file__).resolve()),
                     "--run-unittest", path, name, str(report)]
                )
                results = json.loads(report.read_text(encoding="utf-8"))
            except subprocess.TimeoutExpired:
                return "executed", False, f"{path}::{name} did not finish in time"
            except (OSError, json.JSONDecodeError):
                return "not-run", False, f"{path}::{name} could not be run"
        if results and set(results.values()) == {"skipped"}:
            return "not-run", False, f"{path}::{name} was skipped"
        if not results:
            return "not-run", False, f"{path}::{name} ran no test"
        bad = sorted(test for test, outcome in results.items() if outcome != "passed")
        if bad:
            return "executed", False, f"{path}::{name}: {bad[0]} {results[bad[0]]}"
        if SKIP_RE.search(f"{out}\n{err}"):
            return "not-run", False, f"{path}::{name} says in its own output that it skipped itself"
        return "executed", True, f"{path}::{name} ran and passed ({', '.join(sorted(results))})"

    def _harness(self, row: dict, path: str, identifier: str) -> tuple[str, bool, str]:
        if identifier != row["id"]:
            return "unbound", False, f"the test runs filter {identifier}, not this row's id"
        refusal = self._unreviewed(row, path)
        if refusal:
            return refusal
        argv, _path, _name, problem = attest._parse_harness(f"bash {path} {identifier}", self.root)
        if argv is None:
            return "unbound", False, problem
        try:
            code, out, err = self._run(argv)
        except subprocess.TimeoutExpired:
            return "executed", False, f"{path} {identifier} did not finish in time"
        said = [line.split() for line in out.splitlines()]
        passed = any(words[:2] == ["ok:", identifier] for words in said)
        failed = any(words[:1] == ["FAIL:"] for words in said)
        if code != 0 or failed or not passed:
            return "executed", False, f"{path} {identifier} exited {code} without a clean `ok: {identifier}`"
        if SKIP_RE.search(f"{out}\n{err}"):
            return "not-run", False, f"{path} {identifier} says in its own output that it skipped itself"
        return "executed", True, f"{path} {identifier} ran and passed"


def run_unittest(path: str, name: str, report: str) -> int:
    """Child process: run one TestCase class or method and write {test: outcome}."""
    spec = importlib.util.spec_from_file_location("attested_test", Path(path).resolve())
    module = importlib.util.module_from_spec(spec)
    sys.modules["attested_test"] = module
    spec.loader.exec_module(module)
    case = getattr(module, name.split(".")[0], None)
    if not (isinstance(case, type) and issubclass(case, unittest.TestCase)):
        return 2
    outcomes: dict[str, str] = {}

    class Result(unittest.TestResult):
        def note(self, test, outcome: str) -> None:
            key = getattr(test, "_testMethodName", None) or str(test)
            if outcomes.get(key, "passed") == "passed":
                outcomes[key] = outcome

        def addSuccess(self, test):
            self.note(test, "passed")

        def addFailure(self, test, err):
            self.note(test, "failed")

        def addError(self, test, err):
            self.note(test, "raised an error")

        def addSkip(self, test, reason):
            self.note(test, "skipped")

        def addExpectedFailure(self, test, err):
            self.note(test, "failed as expected")

        def addUnexpectedSuccess(self, test):
            self.note(test, "passed unexpectedly")

        def addSubTest(self, test, subtest, err):
            if err is not None:
                self.note(test, "failed")

    unittest.defaultTestLoader.loadTestsFromName(name, module).run(Result())
    Path(report).write_text(json.dumps(outcomes), encoding="utf-8")
    return 0


# ── the record ─────────────────────────────────────────────────────────────────────────────────


def problems(record: dict) -> list[str]:
    """Why a record may not be published; empty when it may."""
    out = [] if record.get("schema") == SCHEMA else ["the schema is wrong"]
    if not SHA_RE.fullmatch(str(record.get("commit") or "")):
        out.append("the commit is not a full SHA")
    rows = record.get("scenarios")
    if not isinstance(rows, list) or not rows:
        return [*out, "there are no scenario rows"]
    seen: set[str] = set()
    for row in rows:
        name = row.get("id")
        if row.get("evidence_class") not in CLASSES:
            out.append(f"{name}: evidence class {row.get('evidence_class')!r} is missing or unknown")
        if not isinstance(row.get("passed"), bool):
            out.append(f"{name}: `passed` is not true or false")
        if row.get("passed") and row.get("evidence_class") != "executed":
            out.append(f"{name}: passed without being executed")
        if row.get("passed") and name in seen:
            out.append(f"{name}: passed although the id is declared more than once")
        seen.add(name)
        named, check = row.get("work_packages"), row.get("work_package_check")
        if check not in WP_CHECKS:
            out.append(f"{name}: work package check {check!r} is missing or unknown")
        elif not isinstance(named, list) or bool(named) == (check in (WP_NONE, WP_INVALID)):
            out.append(f"{name}: the work packages do not agree with {check!r}")
        if row.get("passed") and check not in (WP_UNCHECKED, WP_IN):
            out.append(f"{name}: passed without a valid work package")
        if row.get("passed") and not row.get("review"):
            out.append(f"{name}: passed without a review entry")
    return out


def build(api, root: Path, repo: str, commit: str, producer: dict, wait: int = 0,
          project: str = "") -> dict:
    """The record of one commit on `main`, or on the branch `project`."""
    facts = api.json("")
    if str(facts.get("full_name") or "").lower() != repo.lower():
        raise Refused(f"GitHub names this repository {facts.get('full_name')!r}, not {repo!r}")
    if facts.get("default_branch") != "main":
        raise Refused(f"the default branch is {facts.get('default_branch')!r}, not main")
    repo_id = facts["id"]
    digests, rows = read_manifests(root)
    review, faults, stale = read_review(root)
    for path, why in stale.items():
        note("warning", REVIEW_FILE, f"helper {path} {why}")
    for key, why in faults.items():
        note("warning", REVIEW_FILE, f"{key} {why}")
    plan, snapshot = plan_ids(root), snapshot_ids(root)
    until = time.monotonic() + wait
    pull = merged_pull(api, root, commit, project, repo_id) if project else None
    base = grown(root, pull, commit, rows) if pull else None
    if pull:
        source, rust = collect_pull(api, CI_WORKFLOW, r"junit-\d+", pull, repo_id)
    else:
        source, rust = collect(api, CI_WORKFLOW, r"junit-\d+", commit, repo_id, wait)
    sources = [source]
    web = None
    try:
        if pull:
            web_source, web = collect_pull(
                api, WEB_WORKFLOW, f"web-junit-{pull['head']}", pull, repo_id
            )
        else:
            web_source, web = collect(
                api, WEB_WORKFLOW, f"web-junit-{commit}", commit, repo_id, max(0, until - time.monotonic())
            )
        sources.append(web_source)
    except NoRecord as reason:
        print(f"browser results: {_line(reason)}")
    judge = Judge(root, review, rust, web, faults)
    count: dict[str, int] = {}
    for row in rows:
        count[row["id"]] = count.get(row["id"], 0) + 1
    scenarios = []
    for row in rows:
        if count[row["id"]] > 1:
            verdict = ("unbound", False, f"the id is declared {count[row['id']]} times")
        else:
            verdict = judge.row(row)
        named, check, why = packages(row["wp"], plan, snapshot)
        if why and (check == WP_INVALID or verdict[1]):
            verdict = ("unbound", False, why)
        scenarios.append(
            {
                "id": row["id"],
                "project": row["project"],
                "work_packages": named,
                "work_package_check": check,
                "manifest": row["manifest"],
                "description_sha256": row["description_sha256"],
                "test": row["test"],
                "evidence_class": verdict[0],
                "passed": verdict[1],
                "detail": verdict[2],
                "review": judge.entry(row),
                "not_on_main": not_on(base, root, row),
            }
        )
    return {
        "schema": SCHEMA,
        "repository": {"id": repo_id, "full_name": facts["full_name"]},
        "commit": commit,
        "producer": producer,
        "project": {**pull, "compared_with": base.commit} if pull and base else None,
        "sources": sources,
        "manifests": digests,
        "scenarios": scenarios,
    }


def summary(record: dict) -> str:
    rows = record["scenarios"]
    kinds: dict[str, int] = {}
    for row in rows:
        kinds[row["evidence_class"]] = kinds.get(row["evidence_class"], 0) + 1
    lines = [
        f"{sum(row['passed'] for row in rows)} of {len(rows)} scenarios ran and passed on "
        f"{record['commit']}",
        *(f"- {kind}: {number}" for kind, number in sorted(kinds.items())),
        "- work packages: " + ", ".join(
            f"{sum(r['work_package_check'] == check for r in rows)} {check}" for check in WP_CHECKS
        ),
        *(f"- not passed: {r['id']} — {r['detail']}" for r in rows
          if (r["test"] or r["work_package_check"] == WP_INVALID) and not r["passed"]),
    ]
    return "\n".join(_line(line) for line in lines)


def main() -> int:
    if len(sys.argv) == 5 and sys.argv[1] == "--run-unittest":
        return run_unittest(*sys.argv[2:])
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", ""))
    parser.add_argument("--commit", default=os.environ.get("GITHUB_SHA", ""))
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[2]))
    parser.add_argument("--wait", type=int, default=0, help="seconds to wait for the queue run")
    parser.add_argument("--out", help="where the record is written")
    parser.add_argument("--check-review", metavar="BASE", help="only check the review list and `wp` fields against BASE")
    parser.add_argument("--hash", metavar="TEST", help="print the sha256 of TEST's file and of every helper file it uses")
    parser.add_argument("--dry-run", action="store_true", help="report only; write no record")
    parser.add_argument("--commits", metavar="OUTPUT", help="add the push's commits to this step output file")
    args = parser.parse_args()
    env = os.environ
    project = PROJECT_REF.fullmatch(env.get("GITHUB_REF") or "")
    try:
        if args.hash:
            if not _names_something(Path(args.root), args.hash):
                raise Refused(f"{args.hash} names no test in this tree")
            root, own = Path(args.root), args.hash.partition("::")[0]
            for path in [own, *helpers_of(root, args.hash)]:
                kind = "test" if path == own else "helper"
                print(f"{hashlib.sha256((root / path).read_bytes()).hexdigest()}  {kind} {path}")
            return 0
        if args.check_review:
            return check_review(Path(args.root), args.check_review)
        if args.commits:
            try:
                commits = list_commits(Path(args.root), push_event(env))
            except NoRecord as reason:
                note("notice", "", f"no scenario record for this push: {reason}")
                commits = []
            with open(args.commits, "a", encoding="utf-8") as handle:
                handle.write(f"commits={json.dumps(commits)}\n")
            print(f"commits of this push that get a record: {', '.join(commits) or 'none'}")
            return 0
        if not SHA_RE.fullmatch(args.commit) or not args.repo:
            raise Refused("a repository and a full commit SHA are required")
        if bool(args.out) == args.dry_run:
            raise Refused("give either --out or --dry-run")
        if not args.dry_run:
            event = push_event(env)
            head = subprocess.run(
                ["git", "-C", args.root, "rev-parse", "HEAD"], capture_output=True, text=True, check=True
            ).stdout.strip()
            if head != args.commit:
                raise Refused(f"the checkout is at {head}, not at the pushed commit {args.commit}")
            if args.commit not in pushed(Path(args.root), event):
                raise Refused(f"{args.commit} did not come with this push")
        producer = {
            "workflow": PROJECT_PRODUCER if project else PRODUCER,
            "run_id": int(env.get("GITHUB_RUN_ID") or 0),
            "run_attempt": int(env.get("GITHUB_RUN_ATTEMPT") or 0),
        }
        record = build(
            GitHub(args.repo), Path(args.root), args.repo, args.commit, producer, args.wait,
            project.group(1) if project else "",
        )
        found = problems(record)
        if found:
            raise Refused("; ".join(found))
    except NoRecord as reason:
        note("notice", "", f"no scenario record for {args.commit}: {reason}")
        return 0
    except (Refused, LookupError) as reason:
        note("error", "", f"scenario attestation refused: {reason}")
        return 1
    text = summary(record)
    print(text)
    if env.get("GITHUB_STEP_SUMMARY"):
        with open(env["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as handle:
            handle.write(text + "\n")
    if args.out:
        Path(args.out).write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
