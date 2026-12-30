#!/usr/bin/env python3
"""Produce a `gate-evidence/v1` CI evidence pin at the implementation merge SHA (B4).

`scripts/verify-project.py` (`ci_evidence_pin_problems`) accepts a CI behavioural check only
when `docs/evidence/rework/<KEY>/ci-evidence.json` binds a successful CI run to the tree:
`gate-evidence/v1` schema, the check's filters, `exit: 0`, `tests_passed == filters`,
`test_files`/`source_files` sha256 digests of the current tree, a 40-hex `run_id`, `commit`
and `head_sha` equal to the merge SHA, and `output_digest == sha256(stdout + stderr)`. No
producer existed, so the eight manifests that call `--ci-evidence-pin` all got exit 3.

This script is that producer. It reads a CI run (an offline run document with `--run-file`,
or a live GitHub Actions run with `--repo owner/name --run-id N`), refuses unless the run
succeeded at the merge SHA and passed every named filter, digests the filter targets and the
named source files as git holds them at the merge SHA (never the working tree), and writes the
pin. On any refusal it prints the reasons and exits 1 without writing a pin.

A Rust filter is proven only by a nextest PASS line in the recorded output that carries the exact
binary and test path the crate at the merge SHA gives it; a test of the same name in another
module or crate proves nothing. A run document's own `tests_passed` is not enough for it.

`test_proof_problems` and `receipt_problems` are the strict offline readers of a pin and of a
`wp-test-evidence/v1` receipt, for a check that rests on one named test. They read format, names and
digests; a file written by hand can satisfy both. `evidence_review.py` compares a file with its run.

The offline run document is a JSON object:

    {
      "run_id": "12345",              // required
      "head_sha": "<40-hex>",         // required; must equal --merge-sha
      "conclusion": "success",        // required: success | passed | pass
      "status": "completed",          // optional; when present must be completed
      "exit": 0,                      // optional; when present must be 0
      "filters": ["<target>"],        // optional; when present must cover --filter
      "tests_passed": ["<target>"],   // required; must cover every --filter
      "stdout": "...",                // required
      "stderr": "...",                // optional
      "ran_at": "..."                 // optional
    }

stdlib only; `gate_evidence.py` is loaded by path from this script's directory.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import importlib.util
import json
import posixpath
import re
import subprocess
import sys
import tomllib
from pathlib import Path

SCHEMA = "gate-evidence/v1"
HEX40 = re.compile(r"^[0-9a-f]{40}$")
KEY_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")
PASS_CONCLUSIONS = ("success", "passed", "pass")
MAX_STDOUT_CHARS = 200_000
RECEIPT_SCHEMA = "wp-test-evidence/v1"
REPOSITORY = "nonagenticai/conveyor"

_HERE = Path(__file__).resolve().parent


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location("conveyor_gate_evidence", _HERE / "gate_evidence.py")
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load gate_evidence.py from {_HERE}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()


def output_digest(text: str) -> str:
    return "sha256:" + hashlib.sha256(str(text).encode("utf-8", "replace")).hexdigest()


def _relative(path: str) -> str | None:
    """`path` as a normal path inside the tree, or None when it is empty, absolute or escapes."""
    if not isinstance(path, str) or not path.strip():
        return None
    clean = posixpath.normpath(path.strip())
    return None if clean.startswith(("/", "..")) else clean


class Tree:
    """The files of one commit, read from git."""

    def __init__(self, root: Path, sha: str) -> None:
        self.root, self.sha = Path(root), str(sha)
        known = HEX40.fullmatch(self.sha) and self._git("cat-file", "-t", self.sha) == b"commit\n"
        self.problem = "" if known else (
            f"commit {self.sha or '(none)'} is not in this repository, so its files cannot be read"
        )

    def _git(self, *argv: str) -> bytes | None:
        done = subprocess.run(["git", "-C", str(self.root), *argv], capture_output=True, check=False)
        return done.stdout if done.returncode == 0 else None

    def read(self, path: str) -> str | None:
        blob = self._git("cat-file", "blob", f"{self.sha}:{path}")
        return None if blob is None else blob.decode("utf-8", "replace")

    def digest(self, path: str) -> str | None:
        blob = self._git("cat-file", "blob", f"{self.sha}:{path}")
        return None if blob is None else gate_evidence.sha256_bytes(blob)

    def files(self, directory: str) -> list[str]:
        listed = self._git("ls-tree", "-r", "-z", "--name-only", self.sha, "--", f"{directory}/")
        return sorted(name for name in (listed or b"").decode("utf-8", "replace").split("\0") if name)


def _digests(names: list[str], tree: Tree, what: str) -> tuple[dict[str, str], list[str]]:
    """sha256 digests, at the tree's commit, of the named files and of every file under a directory."""
    if tree.problem:
        return {}, [tree.problem]
    files: dict[str, str] = {}
    problems: list[str] = []
    for name in names:
        path = _relative(name)
        if path is None:
            problems.append(f"{what} {name!r} is empty, absolute or outside the tree")
            continue
        digest = tree.digest(path)
        members = [path] if digest else tree.files(path)
        if not members:
            problems.append(f"{what} {name!r} does not exist at {tree.sha}")
        for member in members:
            files[member] = digest or tree.digest(member)
    return files, problems


def resolve_test_targets(filters: list[str], tree: Tree) -> tuple[dict[str, str], list[str]]:
    """Digests for every file a `--filter` target names, plus any problems."""
    return _digests([str(item).split("::", 1)[0] for item in filters], tree, "filter target")


def resolve_source_files(source_paths: list[str], tree: Tree) -> tuple[dict[str, str], list[str]]:
    """Digests for the tested source files (files or directories), plus any problems."""
    return _digests(source_paths, tree, "source file")


def validate_run(run: dict, *, merge_sha: str, filters: list[str]) -> list[str]:
    """Why a CI run document does not prove a successful run at the merge SHA."""
    problems: list[str] = []
    if not isinstance(run, dict):
        return ["the run document is not a JSON object"]
    run_id = run.get("run_id")
    if isinstance(run_id, bool) or not isinstance(run_id, (str, int)) or not str(run_id).strip():
        problems.append("the run document records no run_id")
    head_sha = str(run.get("head_sha") or "").strip()
    if not HEX40.fullmatch(head_sha):
        problems.append(f"the run head_sha {run.get('head_sha')!r} is not a 40-hex commit")
    elif head_sha != merge_sha:
        problems.append(
            f"the run head_sha {head_sha} is not the merge SHA {merge_sha}: "
            "CI at another commit does not prove this merge"
        )
    conclusion = str(run.get("conclusion") or "").strip().lower()
    if conclusion not in PASS_CONCLUSIONS:
        problems.append(
            f"the run conclusion is {run.get('conclusion')!r}, not one of {list(PASS_CONCLUSIONS)}"
        )
    status = run.get("status")
    if status is not None and str(status).strip().lower() != "completed":
        problems.append(f"the run status is {status!r}, not completed")
    exit_code = run.get("exit")
    if exit_code is not None and exit_code != 0:
        problems.append(f"the run exited {exit_code!r}, not 0")
    run_filters = run.get("filters")
    if run_filters is not None:
        if not isinstance(run_filters, list):
            problems.append("the run filters is not a list")
        else:
            for required in filters:
                if required not in run_filters:
                    problems.append(f"the run did not run the filter {required!r}")
    passed = run.get("tests_passed")
    if not isinstance(passed, list) or not all(isinstance(item, str) for item in passed):
        problems.append("the run document records no tests_passed list")
    else:
        for required in filters:
            if required not in passed:
                problems.append(f"the run did not record the filter {required!r} as passed")
    if not isinstance(run.get("stdout"), str):
        problems.append("the run document records no stdout string")
    if run.get("stderr") is not None and not isinstance(run.get("stderr"), str):
        problems.append("the run stderr is not a string")
    return problems


def build_pin(
    *,
    project: str,
    check_id: str,
    merge_sha: str,
    filters: list[str],
    run: dict,
    tree_root: Path,
    source_files: list[str],
    ran_at: str,
) -> tuple[dict | None, list[str]]:
    """The `gate-evidence/v1` pin document for a run, or the problems that refuse it."""
    problems: list[str] = []
    if not KEY_RE.fullmatch(str(project or "")):
        problems.append(f"project {project!r} is not a valid manifest key")
    if not filters:
        problems.append("at least one --filter is required")
    if not HEX40.fullmatch(str(merge_sha or "")):
        problems.append(f"merge sha {merge_sha!r} is not a 40-hex commit")
    if not source_files:
        problems.append("at least one --source-file is required")
    if problems:
        return None, problems
    problems.extend(validate_run(run, merge_sha=merge_sha, filters=filters))
    tree = Tree(tree_root, merge_sha)
    test_files, test_problems = resolve_test_targets(filters, tree)
    problems.extend(test_problems)
    source_digests, source_problems = resolve_source_files(source_files, tree)
    problems.extend(source_problems)
    if problems:
        return None, problems
    stdout = str(run.get("stdout") or "")
    proof: list[str] = []
    for required in filters:
        if not is_rust_filter(required):
            continue
        lines = pass_lines(stdout, required, tree)
        if not lines:
            problems.append(f"the run output has no PASS line of the filter {required!r}")
        proof.extend(line for line in lines if line not in proof)
    if problems:
        return None, problems
    tail = stdout[-MAX_STDOUT_CHARS:]
    # A long log is cut to its end; the PASS lines that prove the filters are kept in front of it.
    lost = [line for line in proof if line not in tail]
    stdout = "".join(f"{line}\n" for line in lost) + tail
    stderr = str(run.get("stderr") or "")
    pin = {
        "schema": SCHEMA,
        "project": project,
        "check_id": check_id or "",
        "run_id": str(run.get("run_id")),
        "commit": merge_sha,
        "head_sha": merge_sha,
        "ran_at": ran_at,
        "filters": list(filters),
        "exit": 0,
        "conclusion": str(run.get("conclusion")).strip().lower(),
        "tests_passed": list(filters),
        "test_files": test_files,
        "source_files": source_digests,
        "stdout": stdout,
        "stderr": stderr[-MAX_STDOUT_CHARS:],
    }
    pin["output_digest"] = output_digest(pin["stdout"] + pin["stderr"])
    return pin, []


# One nextest PASS line: `PASS [ 4.446s] ( 458/1216) <binary> <test-path>`. The log line
# carries a job/step/timestamp prefix, so the pattern is searched, never anchored.
NEXTEST_PASS_RE = re.compile(
    r"\bPASS\b\s*\[[^\]]*\]\s*\(\s*\d+/\d+\)\s+(\S+)\s+(\S+)"
)


def is_rust_filter(required: str) -> bool:
    return required.endswith("/") or required.split("::", 1)[0].endswith(".rs")


def rust_target(path: str, tree: Tree) -> tuple[str, str, str] | None:
    """(package, `lib` or the test target, module) that holds a Rust test file, from its crate.

    The module is empty for the root file of a target. None when the crate does not build the file
    into one of its test targets or its library.
    """
    for parent in Path(path).parents:
        text = tree.read((parent / "Cargo.toml").as_posix())
        document = tomllib.loads(text) if text else {}
        package = document.get("package") or {}
        if package.get("name"):
            break
    else:
        return None
    name, relative = str(package["name"]), Path(path).relative_to(parent).as_posix()
    if relative.startswith("src/"):
        parts = relative.removeprefix("src/").removesuffix(".rs").split("/")
        if parts[0] in ("main", "bin"):
            return None
        return name, "lib", "::".join(part for part in parts if part not in ("lib", "mod"))
    targets = {
        str(row.get("path") or f"tests/{row.get('name')}.rs"): str(row.get("name"))
        for row in document.get("test") or []
    }
    if package.get("autotests", True):
        for item in tree.files((parent / "tests").as_posix()):
            own = Path(item).relative_to(parent)
            if own.suffix == ".rs" and len(own.parts) == 2:
                targets.setdefault(own.as_posix(), own.stem)
    if relative in targets:
        return name, targets[relative], ""
    for root_file, target in targets.items():
        source = tree.read((parent / root_file).as_posix()) or ""
        folder = posixpath.dirname(root_file)
        for match in re.finditer(
            r'^(?:#\[path = "([^"]+)"\]\s*)?(?:#\[[^\]]*\]\s*)*(?:pub )?mod (\w+);', source, re.M
        ):
            named = posixpath.normpath(posixpath.join(folder, match[1] or f"{match[2]}.rs"))
            if named == relative:
                return name, target, match[2]
    return None


def rust_test(test: str, tree: Tree) -> tuple[str, str, str] | None:
    """(package, target, full test path) of a `path::test` filter."""
    path, _, name = test.partition("::")
    target = rust_target(path, tree)
    if target is None or not name:
        return None
    return target[0], target[1], "::".join(part for part in (target[2], name) if part)


def pass_lines(stdout: str, required: str, tree: Tree) -> list[str]:
    """The nextest PASS lines of exactly the tests a Rust filter names.

    * `path::test` names one test, by binary and full test path;
    * a `.rs` file names every test of its module;
    * a directory names every test of the `.rs` files directly in it.
    """
    wanted: list[tuple[str, str, bool]] = []
    if required.endswith("/"):
        folder = required.rstrip("/")
        paths = [item for item in tree.files(folder) if posixpath.dirname(item) == folder]
    else:
        paths = [required.split("::", 1)[0]]
    for path in paths:
        target = rust_target(path, tree) if path.endswith(".rs") else None
        if target is None:
            continue
        binary = target[0] if target[1] == "lib" else f"{target[0]}::{target[1]}"
        if "::" in required:
            wanted.append((binary, (rust_test(required, tree) or ("", "", ""))[2], True))
        else:
            wanted.append((binary, f"{target[2]}::" if target[2] else "", False))
    lines: list[str] = []
    for line in str(stdout or "").splitlines():
        match = NEXTEST_PASS_RE.search(line)
        if match and any(
            match[1] == binary and (match[2] == name if exact else match[2].startswith(name))
            for binary, name, exact in wanted
        ):
            lines.append(line)
    return lines


def passed_filters(stdout: str, filters: list[str] | None, tree: Tree | None = None) -> list[str]:
    """The filters a CI log proves passed.

    A Rust filter needs a PASS line of the tests it names (`pass_lines`), so without a tree it
    proves nothing. A `<script>::<id>` filter is never proven by a log. Any other filter keeps the
    substring rule: its basename on a line that carries PASS, passed or ok.
    """
    lines = str(stdout or "").splitlines()
    passed: list[str] = []
    for required in filters or []:
        if is_rust_filter(required):
            if tree is not None and pass_lines(stdout, required, tree):
                passed.append(required)
            continue
        name = Path(required).name
        if name and "::" not in required and any(
            name in line and re.search(r"\b(PASS|passed|ok)\b", line) for line in lines
        ):
            passed.append(required)
    return passed


def _working_file_problems(path: str, tree: Tree) -> list[str]:
    """The test file must be the same in git at the run's commit and in the working tree."""
    at_run = tree.digest(path)
    if at_run is None:
        return [f"{path} does not exist at {tree.sha}"]
    here = tree.root / path
    if not here.is_file() or gate_evidence.sha256_file(here) != at_run:
        return [f"{path} is not the file that ran at {tree.sha}"]
    return []


def test_proof_problems(pin: dict, test: str, root: Path) -> list[str]:
    """Why a pin is not a consistent record of a pass of exactly `test`; empty when it is.

    Stricter than `verify-project.py:ci_evidence_pin_problems`, which every project's pin must
    pass: this also reads git and the recorded output. It does not show that the run exists: it
    cannot tell a recorded output from one written by hand.
    """
    commit = str(pin.get("commit") or "")
    problems: list[str] = []
    if pin.get("head_sha") != commit:
        problems.append("the pin's commit and head_sha differ")
    if str(pin.get("conclusion") or "").lower() not in PASS_CONCLUSIONS:
        problems.append(f"the pin records the run conclusion {pin.get('conclusion')!r}, not success")
    if not str(pin.get("run_id") or "").strip():
        problems.append("the pin records no run id")
    tree = Tree(root, commit)
    if tree.problem:
        return [*problems, tree.problem]
    path = test.split("::", 1)[0]
    if path not in (pin.get("test_files") or {}):
        problems.append(f"the pin records no digest of {path}")
    for field in ("test_files", "source_files"):
        for name, digest in (pin.get(field) or {}).items():
            if _relative(name) != name or tree.digest(name) != digest:
                problems.append(f"the pinned digest of {name} is not that of the file at {commit}")
    problems.extend(_working_file_problems(path, tree))
    if not pass_lines(str(pin.get("stdout") or ""), test, tree):
        problems.append(f"the recorded output has no PASS line of {test}")
    return problems


def receipt_header_problems(receipt: object) -> list[str]:
    """Why a document has not the form of a `wp-test-evidence/v1` receipt that records a pass here.

    `wp_test_evidence.py` writes `run_id` and `run_attempt` as strings, `ref` from the branch or tag
    of a dispatch, and `passed: true` only when every named test passed.
    """
    if not isinstance(receipt, dict):
        return ["the receipt is not a JSON object"]
    if receipt.get("schema") != RECEIPT_SCHEMA:
        return [f"the receipt schema is {receipt.get('schema')!r}, not {RECEIPT_SCHEMA!r}"]
    problems: list[str] = []
    if receipt.get("repository") != REPOSITORY:
        problems.append(f"the receipt is for repository {receipt.get('repository')!r}")
    ref, commit = receipt.get("ref"), receipt.get("commit")
    if not isinstance(ref, str) or not re.fullmatch(r"refs/(?:heads|tags)/\S+", ref):
        problems.append(f"the receipt's ref {ref!r} is not a branch or a tag")
    for field in ("run_id", "run_attempt"):
        value = receipt.get(field)
        if not isinstance(value, str) or not re.fullmatch(r"[1-9][0-9]*", value):
            problems.append(f"the receipt records no {field}")
    if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
        problems.append("the receipt records no 40-hex commit")
    if receipt.get("passed") is not True:
        problems.append(f"the receipt records passed as {receipt.get('passed')!r}, not true")
    rows = receipt.get("tests")
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        problems.append("the receipt's tests are not a list of objects")
    return problems


def receipt_problems(receipt: dict, test: str, root: Path) -> list[str]:
    """Why a `wp-test-evidence/v1` receipt is not a consistent record of a pass of exactly `test`.

    It does not show that the run exists: a receipt written by hand with the right names passes.
    """
    problems = receipt_header_problems(receipt)
    if problems:
        return problems
    tree = Tree(root, receipt["commit"])
    if tree.problem:
        return [*problems, tree.problem]
    problems.extend(_working_file_problems(test.split("::", 1)[0], tree))
    named = rust_test(test, tree)
    if named is None:
        return [*problems, f"no test target of its crate holds {test} at {tree.sha}"]
    rows = [
        row for row in receipt["tests"]
        if (row.get("package"), row.get("target"), row.get("test")) == named
    ]
    full = "/".join(named)
    if len(rows) != 1:
        problems.append(f"the receipt records {full} {len(rows)} times, not once")
    for row in rows:
        if row.get("result") != "ok":
            problems.append(f"the receipt records {full} as {row.get('result')!r}, not ok")
        elif type(row.get("cargo_exit")) is not int or row["cargo_exit"] != 0 or row.get("summary_agrees") is not True:
            problems.append(f"the cargo run of {full} failed or its summary does not match")
    return problems


def fetch_run_document(
    repo: str,
    run_id: str,
    filters: list[str] | None = None,
    tree_root: Path | None = None,
) -> dict:
    """Read one GitHub Actions run and its log through `gh` (live path).

    `tests_passed` names only the filters the log proves passed (`passed_filters`, with the test
    names of the run's own commit); a filter the log does not show as passed is left out, so
    validation refuses it.
    """
    metadata = subprocess.run(
        ["gh", "api", f"repos/{repo}/actions/runs/{run_id}"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=60,
    )
    if metadata.returncode != 0:
        raise RuntimeError(
            f"gh api actions/runs/{run_id} exited {metadata.returncode}: "
            f"{(metadata.stderr or metadata.stdout).strip()[:300]}"
        )
    doc = json.loads(metadata.stdout)
    log = subprocess.run(
        ["gh", "run", "view", str(run_id), "--repo", repo, "--log"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=120,
    )
    if log.returncode != 0:
        raise RuntimeError(
            f"gh run view --log exited {log.returncode}: "
            f"{(log.stderr or log.stdout).strip()[:300]}"
        )
    stdout = log.stdout or ""
    tree = Tree(tree_root, str(doc.get("head_sha") or "")) if tree_root is not None else None
    passed = passed_filters(stdout, filters, tree)
    return {
        "run_id": str(doc.get("id") or run_id),
        "head_sha": str(doc.get("head_sha") or ""),
        "conclusion": str(doc.get("conclusion") or ""),
        "status": str(doc.get("status") or ""),
        "stdout": stdout,
        "stderr": log.stderr or "",
        "tests_passed": passed,
        "ran_at": str(doc.get("updated_at") or ""),
    }


def self_test() -> int:
    sha = "b" * 40
    problems: list[str] = []
    run = {
        "run_id": "1",
        "head_sha": sha,
        "conclusion": "success",
        "status": "completed",
        "exit": 0,
        "tests_passed": ["tests/x.rs::a"],
        "stdout": "PASS tests/x.rs::a",
        "stderr": "",
    }
    if validate_run(run, merge_sha=sha, filters=["tests/x.rs::a"]):
        problems.append("a successful run at the merge sha must validate")
    if not validate_run(run, merge_sha="c" * 40, filters=["tests/x.rs::a"]):
        problems.append("a run at another commit must be refused")
    if output_digest("ab") != "sha256:" + hashlib.sha256(b"ab").hexdigest():
        problems.append("output_digest must hash the concatenated output")
    for problem in problems:
        print(f"ci_evidence_pin self-test FAIL: {problem}", file=sys.stderr)
    if not problems:
        print("ci_evidence_pin self-test ok")
    return 1 if problems else 0


def pin_path(tree_root: Path, project: str) -> Path:
    return tree_root / "docs" / "evidence" / "rework" / project / "ci-evidence.json"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Write a gate-evidence/v1 CI evidence pin at the merge SHA"
    )
    parser.add_argument("--project", help="manifest key the pin is for")
    parser.add_argument("--merge-sha", default="", help="implementation merge SHA (40-hex)")
    parser.add_argument(
        "--filter", action="append", default=[], dest="filters",
        help="the manifest check's --filter target (repeatable)",
    )
    parser.add_argument(
        "--source-file", action="append", default=[], dest="source_files",
        help="tested source file or directory, relative to the tree root (repeatable)",
    )
    parser.add_argument("--check-id", default="", help="the manifest [[check]] id, when named")
    parser.add_argument("--run-file", type=Path, default=None, help="offline CI run document")
    parser.add_argument("--repo", default="", help="live path: owner/name for `gh`")
    parser.add_argument("--run-id", default="", help="live path: Actions run id for `gh`")
    parser.add_argument("--tree-root", type=Path, default=Path.cwd())
    parser.add_argument("--out", type=Path, default=None)
    parser.add_argument("--ran-at", default="")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.project:
        print("ci_evidence_pin: --project is required", file=sys.stderr)
        return 2
    tree_root = args.tree_root.resolve()
    if args.run_file is not None:
        try:
            run = json.loads(args.run_file.read_text(encoding="utf-8"))
        except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
            print(f"ci_evidence_pin: run file {args.run_file} is unreadable: {error}", file=sys.stderr)
            return 2
    elif args.repo and args.run_id:
        try:
            run = fetch_run_document(
                args.repo, args.run_id, list(args.filters), tree_root
            )
        except (RuntimeError, subprocess.TimeoutExpired, json.JSONDecodeError) as error:
            print(f"ci_evidence_pin: live run read failed: {error}", file=sys.stderr)
            return 2
    else:
        print(
            "ci_evidence_pin: pass --run-file PATH, or --repo owner/name --run-id N",
            file=sys.stderr,
        )
        return 2
    ran_at = args.ran_at or str((run or {}).get("ran_at") or "").strip() or (
        datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    )
    pin, problems = build_pin(
        project=args.project,
        check_id=args.check_id,
        merge_sha=str(args.merge_sha or "").strip(),
        filters=list(args.filters),
        run=run,
        tree_root=tree_root,
        source_files=list(args.source_files),
        ran_at=ran_at,
    )
    if problems or pin is None:
        for problem in problems:
            print(f"ci_evidence_pin: refused: {problem}", file=sys.stderr)
        return 1
    out_path = args.out if args.out is not None else pin_path(tree_root, args.project)
    out_path = out_path if out_path.is_absolute() else (tree_root / out_path)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(pin, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(
        f"ci_evidence_pin: wrote {out_path} — project {args.project} run {pin['run_id']} "
        f"head {pin['commit']} filters {len(pin['filters'])} "
        f"test_files {len(pin['test_files'])} source_files {len(pin['source_files'])} "
        f"output_digest {pin['output_digest']}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
