#!/usr/bin/env python3
"""scenario_attest_main — which acceptance scenarios ran and passed on this `main` commit? (#4598)

`scenario_attest.py` judges a pull request at its head. `main` merges by squash, so that head never
reaches `main` and its record says nothing about the merged commit. This producer runs on the push
to `main` and reads the results of the merge-queue run that tested the SAME commit.

Every `[[scenario]]` row of every `acceptance/programme/*.toml` gets one row in the record. The
row's `test` field names the test that proves it:

    crates/<crate>/tests/<file>.rs::<fn>            read from the queue run's nextest JUnit
    crates/<crate>/src/<file>.rs::<mods>::<fn>      the same, for a unit test
    apps/web/e2e/<file>.spec.ts::@verify=<id>       read from the queue run's Playwright JUnit
    scripts/ci/tests/test_<x>.py::<Class>[.<method>]  a unittest class, run here
    scripts/ci/tests/<x>.sh::<id>                   a harness, run here

Each row carries an `evidence_class`, and only `executed` can pass. A script, a Python test and a
Rust or browser test that reads files need an entry in `scenario-evidence-review.json`: a result
file cannot show whether they ran the feature or only looked at the source. The `executed` label of
`harness_kinds.py` is not enough, because it is derived from the script's text and is wrong for
scripts that only check that a test exists.

    scenario_attest_main.py --out record.json                 # in the workflow
    scenario_attest_main.py --commit SHA --dry-run            # report only, never writes a record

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
MANIFEST_DIR = "acceptance/programme"
PRODUCER = ".github/workflows/scenario-attest-main.yml"
CI_WORKFLOW = ".github/workflows/ci-public.yml"
WEB_WORKFLOW = ".github/workflows/web.yml"
QUEUE_BRANCH = "gh-readonly-queue/main/"
WEB_ROOT = "apps/web/e2e/"

# executed: the bound test ran. Every other class is a refusal that says why.
CLASSES = frozenset(
    {
        "executed",
        "offline-behavioural",
        "source-seam",
        "receipt-read",
        "file-reading",
        "unreviewed",
        "not-run",
        "unbound",
    }
)
MAX_ZIP = 32 * 1024 * 1024
MAX_XML = 64 * 1024 * 1024
EXEC_TIMEOUT = 120
EXEC_BUDGET = 480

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
        done = subprocess.run(
            ["gh", "api", f"repos/{self.repo}{path}"], capture_output=True, timeout=180, check=False
        )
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

    def bytes(self, path: str) -> bytes:
        return self._call(path)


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


def check_run(run: dict, workflow: str, commit: str, repo_id: int) -> None:
    """Refuse a run that is not this repository's own queue run of this workflow and commit."""
    facts = {
        "workflow": (run.get("path"), workflow),
        "event": (run.get("event"), "merge_group"),
        "commit": (run.get("head_sha"), commit),
        "repository": ((run.get("repository") or {}).get("id"), repo_id),
        "head repository": ((run.get("head_repository") or {}).get("id"), repo_id),
    }
    for name, (got, want) in facts.items():
        if got != want:
            raise Refused(f"run {run.get('id')}: its {name} is {got!r}, expected {want!r}")
    if not str(run.get("head_branch") or "").startswith(QUEUE_BRANCH):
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
        }
        for case in root.iter("testcase")
    ]


def collect(api, workflow: str, pattern: str, commit: str, repo_id: int, wait: int) -> tuple[dict, list]:
    """(source facts, test cases) of one workflow's queue run for this commit."""
    run = queue_run(api, workflow, commit, repo_id, wait)
    files = artifacts(api, run, pattern)
    if not files:
        raise NoRecord(f"merge-queue run {run['id']} holds no test results (its tests were skipped)")
    cases = [case for artifact in files for case in junit_of(api, artifact)]
    # A rerun that started while the files were read may have replaced them.
    again = api.json(f"/actions/runs/{run['id']}")
    check_run(again, workflow, commit, repo_id)
    if (again.get("run_attempt"), again.get("conclusion")) != (run.get("run_attempt"), "success"):
        raise Refused(f"run {run['id']} was rerun while its results were read")
    source = {
        "workflow": workflow,
        "run_id": run["id"],
        "run_attempt": run["run_attempt"],
        "artifacts": [{k: item[k] for k in ("id", "name", "digest")} for item in files],
    }
    return source, cases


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
        return [], WP_NONE, ""
    named = given if isinstance(given, list) else [given]
    if not named:
        return [], WP_INVALID, "`wp` is an empty list; leave it out or name a package"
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
    return named, WP_IN if set(named) <= snapshot else WP_NOT_IN, ""


def read_review(root: Path) -> tuple[dict[str, dict], dict[str, str]]:
    """The entries that count, and {key: why} of those that do not.

    An entry approves content, not a name: `sha256` is that of the whole test file. An entry with
    `reads` is about a shared constant instead: it may include that one data file, whose hash it
    gives, and it never proves a scenario.
    """
    try:
        entries = _entries((root / REVIEW_FILE).read_text(encoding="utf-8"))
    except OSError as error:
        raise Refused(f"{REVIEW_FILE} cannot be read: {error}") from error
    faults = {key: _fault(root, key, entry) for key, entry in entries.items()}
    return (
        {key: entry for key, entry in entries.items() if not faults[key]},
        {key: why for key, why in faults.items() if why},
    )


def _entries(text: str) -> dict[str, object]:
    def once(pairs: list[tuple[str, object]]) -> dict[str, object]:
        if len({key for key, _ in pairs}) != len(pairs):
            raise ValueError("a key is given twice")
        return dict(pairs)

    try:
        document = json.loads(text, object_pairs_hook=once)
    except ValueError as error:
        raise Refused(f"{REVIEW_FILE} cannot be read: {error}") from error
    entries = document.get("tests") if isinstance(document, dict) else None
    if not isinstance(entries, dict) or document.get("schema") != REVIEW_SCHEMA:
        raise Refused(f"{REVIEW_FILE} is not a {REVIEW_SCHEMA} document")
    return entries


def _reviewed_file(key: str, entry: object) -> str:
    reads = entry.get("reads") if isinstance(entry, dict) else None
    return reads if isinstance(reads, str) else key.partition("::")[0]


def _fault(root: Path, key: str, entry: object) -> str:
    """Why one entry does not count, or ''."""
    if not _names_something(root, key):
        return "names nothing in this tree"
    if not isinstance(entry, dict):
        return "is not an object"
    for field in ("reason", "reviewed_by"):
        if not isinstance(entry.get(field), str) or not entry[field].strip():
            return f"gives no {field}"
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", str(entry.get("reviewed_at") or "")):
        return "gives no reviewed_at date (YYYY-MM-DD)"
    if not re.fullmatch(r"[0-9a-f]{64}", str(entry.get("sha256") or "")):
        return "has no valid sha256 (64 lowercase hex digits)"
    path = _reviewed_file(key, entry)
    file = root / path
    if ".." in path.split("/") or not file.is_file():
        return f"names the missing file {path}"
    if "reads" in entry and not _only_includes(root, key, file):
        return f"is not a constant that only includes {path}"
    if hashlib.sha256(file.read_bytes()).hexdigest() != entry["sha256"]:
        return (
            f"no longer counts: {path} changed after {_line(entry['reviewed_by'])} reviewed it on "
            f"{entry['reviewed_at']}. To renew it, have the changed file reviewed again, then set "
            f"sha256 (shasum -a 256 {path}), reviewed_by and reviewed_at"
        )
    return ""


def _only_includes(root: Path, key: str, wanted: Path) -> bool:
    """Is `file.rs::NAME` one constant whose whole value is `include_str!` of `wanted`?"""
    path, _, name = key.partition("::")
    file = root / path
    bodies = rust_items(file).get(name, []) if RUST_RE.fullmatch(key) else []
    if len(bodies) != 1:
        return False
    match = INCLUDE_RE.fullmatch(" ".join(bodies[0].split()))
    if not match:
        return False
    crate = next((p for p in file.parents if (p / "Cargo.toml").is_file()), root)
    found = crate / match["crate"].lstrip("/") if match["crate"] else file.parent / match["file"]
    return found.resolve() == wanted.resolve()


def _line(text: object) -> str:
    """One printable line, so an entry cannot write workflow commands or hide in the log."""
    return " ".join(str(text).split())


def check_review(root: Path, base: str) -> int:
    """The PR check: print every added, changed or removed entry, and fail on a fault it causes."""
    def git(*args: str) -> subprocess.CompletedProcess:
        return subprocess.run(["git", "-C", str(root), *args], capture_output=True, check=False)

    fork = git("merge-base", base, "HEAD")
    if fork.returncode != 0:
        raise Refused(f"no common commit with {base}: {_line(fork.stderr.decode())}")
    start = fork.stdout.decode().strip()

    def before(path: str) -> bytes | None:
        shown = git("show", f"{start}:{path}")
        return shown.stdout if shown.returncode == 0 else None

    def moved(path: str) -> bool:
        file = root / path
        return before(path) != (file.read_bytes() if file.is_file() else None)

    good, faults = read_review(root)
    now = _entries((root / REVIEW_FILE).read_text(encoding="utf-8"))
    then = _entries((before(REVIEW_FILE) or b"").decode() or json.dumps({"schema": REVIEW_SCHEMA, "tests": {}}))
    lines, failed = [], False
    for key in sorted({*now, *then}):
        entry, old = now.get(key), then.get(key)
        if entry == old and key in now and key in then:
            continue
        if key not in now:
            lines.append(f"review entry REMOVED: {_line(key)}")
            continue
        fields = entry if isinstance(entry, dict) else {}
        path = _reviewed_file(key, entry)
        lines.append(
            f"review entry {'CHANGED' if key in then else 'ADDED'}: {_line(key)}"
            f" | {_line(path)} {'ALSO CHANGED in this pull request' if moved(path) else 'unchanged'}"
            f" | sha256 {_line(fields.get('sha256'))}"
            f" | reviewed by {_line(fields.get('reviewed_by'))} on {_line(fields.get('reviewed_at'))}"
            f" | {_line(fields.get('reason'))}"
        )
    for line in lines:
        print(f"::notice file={REVIEW_FILE}::{line}")
    for key, why in faults.items():
        # A fault that is already on the base branch warns: it must not stop every other PR.
        caused = key not in then or now[key] != then[key] or moved(_reviewed_file(key, now[key]))
        caused = caused or moved(key.partition("::")[0])
        failed = failed or caused
        print(f"::{'error' if caused else 'warning'} file={REVIEW_FILE}::{_line(key)} {why}")
    plan, snapshot = plan_ids(root), snapshot_ids(root)
    for row in read_manifests(root)[1]:
        why = packages(row["wp"], plan, snapshot)[2]
        if why:
            caused = moved(row["manifest"])
            failed = failed or caused
            print(f"::{'error' if caused else 'warning'} file={row['manifest']}::{row['id']}: {why}")
    print(f"{REVIEW_FILE}: {len(good)} of {len(now)} entries count; {len(lines)} changed since {start}")
    if lines and os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as handle:
            handle.write("".join(f"- {line}\n" for line in ["Evidence review list:", *lines]))
    return 1 if failed else 0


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


# ── Rust: the exact test, and whether it reads files ───────────────────────────────────────────

RUST_TOKEN_RE = re.compile(
    r"""//[^\n]*|/\*.*?\*/|b?r(\#*)".*?"\1|b?"(?:\\.|[^"\\])*"|'(?:\\[^']+|[^'\\])'""", re.DOTALL
)
RUST_READS_RE = re.compile(
    r"\binclude(?:_str|_bytes)?!|\bCARGO_MANIFEST_DIR\b|\bfs::(?:read|copy|metadata)|\bread_to_string\b"
    r"|\bread_dir\b|\bFile::open\b|\bWalkDir\b|\bglob\("
)
# Not `&'static str` and not `*const T`: those are types, not items.
ITEM_RE = re.compile(
    r"(?<![*'\w])(?:(?:const\s+)?fn|const|static|macro_rules!)\s+(?:mut\s+)?(\w+)"
)
INCLUDE_RE = re.compile(
    r"""(?:const|static) \w+: &(?:'static )?str = include_str!\( ?(?:"(?P<file>[^"]+)"|"""
    r"""concat!\( ?env!\("CARGO_MANIFEST_DIR"\), "(?P<crate>[^"]+)",? ?\)),? ?\);"""
)
PRINT_RE = re.compile(r"\b(?:e?println|e?print|dbg)!\s*\([^()]*(?:\([^()]*\)[^()]*)*\)")
MOD_RE = re.compile(
    r"""(?:\#\[path\s*=\s*"([^"]+)"\]\s*)?(?:\#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;"""
)


def _mask(text: str, strings: bool) -> str:
    """Blank comments (and strings) with spaces, so offsets and brace counts stay right."""

    def blank(match: re.Match) -> str:
        token = match.group(0)
        if not strings and not token.startswith(("//", "/*")):
            return token
        return re.sub(r"[^\n]", " ", token)

    return RUST_TOKEN_RE.sub(blank, text)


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
def modules(entry: Path) -> dict[str, Path]:
    """{name: file} of the modules one test file declares; `#[path]` may leave the crate."""
    out = {}
    for given, module in MOD_RE.findall(_mask(entry.read_text(encoding="utf-8"), False)):
        options = [given] if given else [f"{module}.rs", f"{module}/mod.rs"]
        for option in options:
            if (entry.parent / option).is_file():
                out[module] = (entry.parent / option).resolve()
    return out


@functools.lru_cache(maxsize=None)
def test_sources(crate: Path, file: Path) -> list[Path]:
    """The test's file, every shared `mod.rs` tree beside it, and each sibling module it names."""
    known: dict[str, set[Path]] = {}
    for entry in [*sorted((crate / "tests").glob("*.rs")), file]:
        for module, path in modules(entry).items():
            known.setdefault(module, set()).add(path)
    out, todo = [], [file.resolve()]
    for paths in known.values():
        for path in sorted(paths):
            if path.name == "mod.rs":
                todo.extend(sorted(path.parent.rglob("*.rs")))
    while todo:
        path = todo.pop(0)
        if path in out:
            continue
        out.append(path)
        for module in _modules_named(path):
            todo.extend(sorted(known.get(module, ())))
    return out


@functools.lru_cache(maxsize=None)
def _modules_named(path: Path) -> list[str]:
    code = _mask(path.read_text(encoding="utf-8"), True)
    return sorted(set(re.findall(r"\b(?:crate|super)::(\w+)", code)))


def rust_reads(root: Path, crate: Path, file: Path, function: str, review: dict[str, dict]) -> str:
    """The first file read reachable from the test through the test code it uses, or ''."""
    sources = {path: rust_items(path) for path in test_sources(crate, file)}
    root, file = root.resolve(), file.resolve()
    todo, seen = [(file, function)], set()
    while todo:
        path, name = todo.pop()
        if (path, name) in seen:
            continue
        seen.add((path, name))
        where = f"{path.relative_to(root).as_posix()}::{name}"
        if "reads" in review.get(where, {}):
            continue
        for body in sources[path].get(name, []):
            hit = RUST_READS_RE.search(body)
            if hit:
                return f"{where} uses {hit.group(0)}"
            for used in set(re.findall(r"\b[A-Za-z_]\w*\b", _mask(body, True))):
                # The same file wins; a shared helper is looked up by name.
                homes = [path] if used in sources[path] else [p for p in sources if used in sources[p]]
                todo.extend((home, used) for home in homes)
    return ""


def runs_nothing(body: str) -> bool:
    """A function that calls nothing, or only prints: it passes whatever the product does."""
    inner = _mask(body, True).partition("{")[2]
    return not re.search(r"\w!?\s*\(|\w!\s*[\[{]", PRINT_RE.sub("", inner))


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


class Judge:
    """Decides one row at a time against the results of this commit."""

    def __init__(self, root: Path, review: dict[str, dict], rust: list[dict], web: list[dict] | None):
        self.root, self.review, self.web = root, review, web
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
                return judge(row, match.group(1), match.group(2))
        return "unbound", False, f"`{test}` is not a test reference this producer knows"

    def approved(self, row: dict) -> bool:
        """Is there a valid entry for this very test? A helper's entry proves no scenario."""
        return "reads" not in self.review.get(row["test"], {"reads": ""})

    def _rust(self, row: dict, path: str, tail: str) -> tuple[str, bool, str]:
        try:
            crate, classname, name = rust_target(self.root, path, tail)
        except LookupError as error:
            return "unbound", False, str(error)
        file, function = self.root / path, tail.rsplit("::", 1)[-1]
        if function not in rust_items(file):
            return "unbound", False, f"{path} defines no `{function}`"
        if any(runs_nothing(body) for body in rust_items(file)[function]):
            return "not-run", False, f"`{function}` calls nothing, so it cannot fail"
        if not self.approved(row):
            reads = rust_reads(self.root, crate, file, function, self.review)
            if reads:
                return "file-reading", False, f"the test reads files ({reads}) and is not reviewed"
        return judged(self.rust.get((classname, name), []), f"{classname} {name}")

    def _web(self, row: dict, path: str, identifier: str) -> tuple[str, bool, str]:
        if identifier != row["id"]:
            return "unbound", False, f"the test names @verify={identifier}, not this row's id"
        spec = self.root / path
        if not spec.is_file():
            return "unbound", False, f"{path} does not exist on this commit"
        if not self.approved(row) and re.search(
            r"""["'](?:node:)?fs(?:/promises)?["']""", spec.read_text(encoding="utf-8")
        ):
            return "file-reading", False, f"{path} reads files and the test is not reviewed"
        if self.web is None:
            return "not-run", False, "the browser suite did not run for this commit"
        tag = _tag(identifier)
        inner = path[len(WEB_ROOT) :]
        cases = [c for c in self.web if c["classname"] == inner and tag.search(c["name"])]
        return judged(cases, f"{path} @verify={identifier}")

    def _reviewed(self, row: dict, path: str) -> tuple[str, bool, str] | None:
        if not (self.root / path).is_file():
            return "unbound", False, f"{path} does not exist on this commit"
        if not self.approved(row):
            return "unreviewed", False, f"`{row['test']}` has no valid entry in {REVIEW_FILE}"
        if time.monotonic() >= self.deadline:
            return "not-run", False, "the time for tests run by this producer was used up"
        return None

    def _python(self, row: dict, path: str, name: str) -> tuple[str, bool, str]:
        refusal = self._reviewed(row, path)
        if refusal:
            return refusal
        with tempfile.TemporaryDirectory() as scratch:
            report = Path(scratch) / "report.json"
            try:
                subprocess.run(
                    [sys.executable, "-I", str(Path(__file__).resolve()),
                     "--run-unittest", path, name, str(report)],
                    cwd=self.root, env=attest._exec_env(), timeout=EXEC_TIMEOUT,
                    capture_output=True, check=False,
                )
                results = json.loads(report.read_text(encoding="utf-8"))
            except subprocess.TimeoutExpired:
                return "executed", False, f"{path}::{name} did not finish in {EXEC_TIMEOUT}s"
            except (OSError, json.JSONDecodeError):
                return "not-run", False, f"{path}::{name} could not be run"
        if results and set(results.values()) == {"skipped"}:
            return "not-run", False, f"{path}::{name} was skipped"
        if not results:
            return "not-run", False, f"{path}::{name} ran no test"
        bad = sorted(test for test, outcome in results.items() if outcome != "passed")
        if bad:
            return "executed", False, f"{path}::{name}: {bad[0]} {results[bad[0]]}"
        return "executed", True, f"{path}::{name} ran and passed ({', '.join(sorted(results))})"

    def _harness(self, row: dict, path: str, identifier: str) -> tuple[str, bool, str]:
        if identifier != row["id"]:
            return "unbound", False, f"the test runs filter {identifier}, not this row's id"
        refusal = self._reviewed(row, path)
        if refusal:
            return refusal
        argv, _path, _name, problem = attest._parse_harness(f"bash {path} {identifier}", self.root)
        if argv is None:
            return "unbound", False, problem
        try:
            done = subprocess.run(
                argv, cwd=self.root, env=attest._exec_env(), timeout=EXEC_TIMEOUT,
                capture_output=True, text=True, errors="replace", check=False,
            )
        except subprocess.TimeoutExpired:
            return "executed", False, f"{path} {identifier} did not finish in {EXEC_TIMEOUT}s"
        said = [line.split() for line in done.stdout.splitlines()]
        passed = any(words[:2] == ["ok:", identifier] for words in said)
        failed = any(words[:1] == ["FAIL:"] for words in said)
        if done.returncode != 0 or failed or not passed:
            return "executed", False, f"{path} {identifier} exited {done.returncode} without a clean `ok: {identifier}`"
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
        if row.get("passed") and check == WP_INVALID:
            out.append(f"{name}: passed although its work package is invalid")
    return out


def build(api, root: Path, repo: str, commit: str, producer: dict, wait: int = 0) -> dict:
    """The record of one commit."""
    facts = api.json("")
    if str(facts.get("full_name") or "").lower() != repo.lower():
        raise Refused(f"GitHub names this repository {facts.get('full_name')!r}, not {repo!r}")
    if facts.get("default_branch") != "main":
        raise Refused(f"the default branch is {facts.get('default_branch')!r}, not main")
    repo_id = facts["id"]
    digests, rows = read_manifests(root)
    review, faults = read_review(root)
    for key, why in faults.items():
        print(f"::warning file={REVIEW_FILE}::{_line(key)} {why}")
    plan, snapshot = plan_ids(root), snapshot_ids(root)
    source, rust = collect(api, CI_WORKFLOW, r"junit-\d+", commit, repo_id, wait)
    sources = [source]
    web = None
    try:
        web_source, web = collect(api, WEB_WORKFLOW, f"web-junit-{commit}", commit, repo_id, wait)
        sources.append(web_source)
    except NoRecord as reason:
        print(f"browser results: {reason}")
    judge = Judge(root, review, rust, web)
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
        if why:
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
                "review": review[row["test"]] if judge.approved(row) else None,
            }
        )
    return {
        "schema": SCHEMA,
        "repository": {"id": repo_id, "full_name": facts["full_name"]},
        "commit": commit,
        "producer": producer,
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
    return "\n".join(lines)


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
    parser.add_argument("--dry-run", action="store_true", help="report only; write no record")
    args = parser.parse_args()
    env = os.environ
    try:
        if args.check_review:
            return check_review(Path(args.root), args.check_review)
        if not SHA_RE.fullmatch(args.commit) or not args.repo:
            raise Refused("a repository and a full commit SHA are required")
        if bool(args.out) == args.dry_run:
            raise Refused("give either --out or --dry-run")
        if not args.dry_run:
            if (env.get("GITHUB_EVENT_NAME"), env.get("GITHUB_REF")) != ("push", "refs/heads/main"):
                raise Refused("a record is written only by the workflow run of a push to main")
            head = subprocess.run(
                ["git", "-C", args.root, "rev-parse", "HEAD"], capture_output=True, text=True, check=True
            ).stdout.strip()
            if not head == args.commit == env.get("GITHUB_SHA"):
                raise Refused(f"the checkout is at {head}, not at the pushed commit {args.commit}")
        producer = {
            "workflow": PRODUCER,
            "run_id": int(env.get("GITHUB_RUN_ID") or 0),
            "run_attempt": int(env.get("GITHUB_RUN_ATTEMPT") or 0),
        }
        record = build(GitHub(args.repo), Path(args.root), args.repo, args.commit, producer, args.wait)
        found = problems(record)
        if found:
            raise Refused("; ".join(found))
    except NoRecord as reason:
        print(f"::notice::no scenario record for {args.commit}: {reason}")
        return 0
    except Refused as reason:
        print(f"::error::scenario attestation refused: {reason}")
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
