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
named source files from the tree, and writes the pin. On any refusal it prints the reasons
and exits 1 without writing a pin.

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
import re
import subprocess
import sys
from pathlib import Path

SCHEMA = "gate-evidence/v1"
HEX40 = re.compile(r"^[0-9a-f]{40}$")
KEY_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")
PASS_CONCLUSIONS = ("success", "passed", "pass")
MAX_STDOUT_CHARS = 200_000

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


def _contained(root: Path, relative: str) -> tuple[Path | None, str | None]:
    if not isinstance(relative, str) or not relative.strip():
        return None, "path is empty"
    raw = Path(relative)
    if raw.is_absolute():
        return None, f"{relative!r} is absolute; pin paths must be relative to the tree root"
    resolved_root = root.resolve()
    candidate = (resolved_root / raw).resolve()
    try:
        candidate.relative_to(resolved_root)
    except ValueError:
        return None, f"{relative!r} escapes the tree root {resolved_root}"
    return candidate, None


def resolve_test_targets(filters: list[str], root: Path) -> tuple[dict[str, str], list[str]]:
    """sha256 digests for every file a `--filter` target names, plus any problems."""
    files: dict[str, str] = {}
    problems: list[str] = []
    resolved_root = root.resolve()
    for required in filters:
        if not isinstance(required, str) or not required.strip():
            problems.append(f"a filter is empty: {required!r}")
            continue
        if "::" in required:
            relative = required.split("::", 1)[0].strip()
            path, problem = _contained(root, relative)
            if problem or path is None:
                problems.append(f"filter target {relative!r}: {problem}")
                continue
            if not path.is_file():
                problems.append(f"filter target {relative!r} does not exist in the tree")
                continue
            files[path.relative_to(resolved_root).as_posix()] = gate_evidence.sha256_file(path)
            continue
        if required.endswith("/"):
            directory, problem = _contained(root, required)
            if problem or directory is None:
                problems.append(f"filter target {required!r}: {problem}")
                continue
            if not directory.is_dir():
                problems.append(f"filter target directory {required!r} does not exist in the tree")
                continue
            members = sorted(
                path.relative_to(resolved_root).as_posix()
                for path in directory.rglob("*")
                if path.is_file()
            )
            if not members:
                problems.append(f"filter target directory {required!r} has no files to bind")
            for relative in members:
                files[relative] = gate_evidence.sha256_file(resolved_root / relative)
            continue
        path, problem = _contained(root, required)
        if problem or path is None:
            problems.append(f"filter target {required!r}: {problem}")
            continue
        if not path.is_file():
            problems.append(f"filter target {required!r} does not exist in the tree")
            continue
        files[path.relative_to(resolved_root).as_posix()] = gate_evidence.sha256_file(path)
    return files, problems


def resolve_source_files(source_paths: list[str], root: Path) -> tuple[dict[str, str], list[str]]:
    """sha256 digests for the tested source files (files or directories), plus problems."""
    files: dict[str, str] = {}
    problems: list[str] = []
    resolved_root = root.resolve()
    for relative in source_paths:
        path, problem = _contained(root, relative)
        if problem or path is None:
            problems.append(f"source file {relative!r}: {problem}")
            continue
        if path.is_dir():
            members = sorted(
                item.relative_to(resolved_root).as_posix()
                for item in path.rglob("*")
                if item.is_file()
            )
            if not members:
                problems.append(f"source directory {relative!r} has no files to bind")
            for member in members:
                files[member] = gate_evidence.sha256_file(resolved_root / member)
            continue
        if not path.is_file():
            problems.append(f"source file {relative!r} does not exist in the tree")
            continue
        files[path.relative_to(resolved_root).as_posix()] = gate_evidence.sha256_file(path)
    return files, problems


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


def recorded_stdout(stdout: str, filters: list[str], tree_root: Path) -> str:
    """The run output a pin records: all of it, or an excerpt that still proves every filter.

    A CI log is megabytes and its tail is the last job's teardown, so keeping only the tail
    recorded `tests_passed` beside output that names none of those tests. A long log keeps the
    first line that proves each filter, then a line saying how much was left out, then the tail.
    """
    if len(stdout) <= MAX_STDOUT_CHARS:
        return stdout
    candidates = [
        line for line in stdout.splitlines() if re.search(r"\b(PASS|passed|ok)\b", line)
    ]
    proofs: list[str] = []
    for required in filters:
        proof = next(
            (line for line in candidates if passed_filters(line, [required], tree_root)), None
        )
        if proof is not None and proof not in proofs:
            proofs.append(proof)
    head = "".join(line + "\n" for line in proofs)
    note = "[ci_evidence_pin: {} characters of the run output are not recorded here]\n"
    room = MAX_STDOUT_CHARS - len(head) - len(note) - len(str(len(stdout)))
    tail = stdout[-room:] if room > 0 else ""
    return head + note.format(len(stdout) - len(tail)) + tail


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
    test_files, test_problems = resolve_test_targets(filters, tree_root)
    problems.extend(test_problems)
    source_digests, source_problems = resolve_source_files(source_files, tree_root)
    problems.extend(source_problems)
    if problems:
        return None, problems
    stdout = str(run.get("stdout") or "")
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
        "tests_passed": list(filters),
        "test_files": test_files,
        "source_files": source_digests,
        "stdout": recorded_stdout(stdout, filters, tree_root),
        "stderr": stderr[-MAX_STDOUT_CHARS:],
    }
    pin["output_digest"] = output_digest(pin["stdout"] + pin["stderr"])
    return pin, []


# One nextest PASS line: `PASS [ 4.446s] ( 458/1216) <binary> <test-path>`. The log line
# carries a job/step/timestamp prefix, so the pattern is searched, never anchored.
NEXTEST_PASS_RE = re.compile(
    r"\bPASS\b\s*\[[^\]]*\]\s*\(\s*\d+/\d+\)\s+(\S+)\s+(\S+)"
)


def nextest_passed_paths(stdout: str) -> list[str]:
    """The test path of every nextest PASS line in a CI log (`module::test`)."""
    paths: list[str] = []
    for line in str(stdout or "").splitlines():
        match = NEXTEST_PASS_RE.search(line)
        if match:
            paths.append(match.group(2))
    return paths


def filter_module_roots(required: str, tree_root: Path | None) -> list[str]:
    """Module-path roots a filter names, or [] when the filter is not a Rust target.

    A `.rs` file filter names its own module root (`crates/actions/tests/studio_media.rs` →
    `studio_media`; nextest prints `studio_media::<test>`). A directory filter names the module
    roots of the `.rs` test files it holds (`crates/produce/tests/` → every file stem there).
    """
    if required.endswith("/"):
        if tree_root is None:
            return []
        root = Path(tree_root).resolve()
        directory = (root / required).resolve()
        try:
            directory.relative_to(root)
        except ValueError:
            return []
        if not directory.is_dir():
            return []
        return sorted({path.stem for path in directory.glob("*.rs")})
    if required.endswith(".rs"):
        return [Path(required).stem]
    return []


def passed_filters(
    stdout: str, filters: list[str] | None, tree_root: Path | None = None
) -> list[str]:
    """The filters a CI log proves passed.

    * a `path::test` node filter matches a nextest PASS test path equal to `test` or ending
      `::test` (the node filter stays exact);
    * a `.rs` file filter matches a nextest PASS test path under its module root
      (`<stem>::…`), never a substring of another module (`integrations::registry::…`);
    * a directory filter matches a nextest PASS test path under the module root of any `.rs`
      test file the directory holds;
    * any other filter (a non-Rust spec) keeps the substring rule: its basename on a line that
      carries PASS, passed or ok.
    """
    lines = str(stdout or "").splitlines()
    paths = nextest_passed_paths(stdout)
    passed: list[str] = []
    for required in filters or []:
        if "::" in required:
            name = required.split("::", 1)[1]
            if any(path == name or path.endswith("::" + name) for path in paths):
                passed.append(required)
            continue
        if required.endswith("/") or required.endswith(".rs"):
            # A Rust target filter is matched only through its module roots; with no tree
            # root (or no such directory) a directory filter proves nothing.
            roots = filter_module_roots(required, tree_root)
            if any(
                path == root or path.startswith(root + "::")
                for path in paths
                for root in roots
            ):
                passed.append(required)
            continue
        name = Path(required).name
        if name and any(
            name in line and re.search(r"\b(PASS|passed|ok)\b", line) for line in lines
        ):
            passed.append(required)
    return passed


def fetch_run_document(
    repo: str,
    run_id: str,
    filters: list[str] | None = None,
    tree_root: Path | None = None,
) -> dict:
    """Read one GitHub Actions run and its log through `gh` (live path).

    `tests_passed` names only the filters the log proves passed (`passed_filters`); a filter
    the log does not show as passed is left out, so validation refuses it.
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
    passed = passed_filters(stdout, filters, tree_root)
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
