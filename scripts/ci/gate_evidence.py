#!/usr/bin/env python3
"""Shared helpers for content-bound clause-gate evidence (owner decision D3).

Evidence records WHAT was exercised, not WHEN: ``--check`` compares the recorded
``test_files`` and ``source_files`` sha256 digests, the named ``filters``, the
recorded ``exit``/``tests_passed`` and the ``output_digest`` against the current
tree. ``commit`` is audit metadata only and is never compared to HEAD, so a
recorded run survives an unrelated commit or a squash merge and goes stale the
moment the tested tests or source files change.

Standard library only. The gate scripts load this file explicitly by path because
they run under ``python3 -I`` (isolated mode omits the script directory from
``sys.path``).
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import shlex
import subprocess
from pathlib import Path

SCHEMA = "gate-evidence/v1"
DIGEST = re.compile(r"^sha256:[0-9a-f]{64}$")


def sha256_bytes(blob: bytes) -> str:
    return "sha256:" + hashlib.sha256(blob).hexdigest()


def sha256_file(path: Path) -> str:
    return sha256_bytes(path.read_bytes())


def file_digests(root: Path, paths) -> dict[str, str]:
    """sha256 digests of ``paths`` (repo-relative) under ``root``, in path order."""
    digests: dict[str, str] = {}
    for relative in paths:
        path = root / relative
        if not path.is_file():
            raise FileNotFoundError(f"{relative} is missing under {root}")
        digests[relative] = sha256_file(path)
    return digests


def output_digest(text: str) -> str:
    return sha256_bytes(text.encode("utf-8", "replace"))


def current_head(root: Path) -> str:
    """The recording commit; audit metadata only (never compared to HEAD)."""
    completed = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        return ""
    return completed.stdout.strip()


def display_path(path: Path, root: Path) -> str:
    try:
        return str(path.resolve().relative_to(root.resolve()))
    except ValueError:
        return str(path)


def write_evidence(path: Path, evidence: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(evidence, indent=2) + "\n", encoding="utf-8")


def validation_problems(
    evidence: dict,
    *,
    filters,
    test_files: dict[str, str],
    source_files: dict[str, str],
) -> list[str]:
    """Compare a content-bound evidence object with the current gate and tree."""
    expected_filters = list(filters)
    problems: list[str] = []
    if evidence.get("schema") != SCHEMA:
        problems.append(
            f"the evidence schema is {evidence.get('schema')!r}, not {SCHEMA!r}"
        )
    if evidence.get("filters") != expected_filters:
        problems.append("the evidence's filters are not the gate's named tests")
    if evidence.get("exit") != 0:
        problems.append(f"the recorded run exited {evidence.get('exit')!r}, not 0")
    if evidence.get("tests_passed") != expected_filters:
        problems.append("the recorded run did not pass every named test")
    for field, expected, phrase in (
        ("test_files", test_files, "a test file has changed since the recorded run"),
        (
            "source_files",
            source_files,
            "a tested source file has changed since the recorded run",
        ),
    ):
        recorded = evidence.get(field)
        if not isinstance(recorded, dict):
            problems.append(f"the evidence carries no {field.replace('_', ' ')} digests")
        elif recorded != expected:
            problems.append(phrase)
    if not DIGEST.fullmatch(str(evidence.get("output_digest") or "")):
        problems.append("the evidence carries no sha256 output digest")
    return problems


# ── gate integrity: ignored/skipped mapped tests, content binding, snapshot freshness ───────

CONTENT_SCHEMA = "gate-content/v1"
BINDING_SCHEMA = "gate-binding/v1"
IGNORE_ATTRIBUTE = re.compile(r"#\s*\[\s*ignore\b")
JS_EXTENSIONS = (".js", ".jsx", ".ts", ".tsx", ".mjs", ".cjs")


def _strip_line_comments(text: str) -> str:
    return "\n".join(
        line.split("//", 1)[0] if "//" in line else line for line in text.splitlines()
    )


def _bracket_balance(text: str) -> int:
    """Open brackets minus close brackets, ignoring quoted strings."""
    balance = 0
    quote = None
    escaped = False
    for char in text:
        if quote:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == quote:
                quote = None
            continue
        if char in ('"', "'", "`"):
            quote = char
        elif char in "[({":
            balance += 1
        elif char in "])}":
            balance -= 1
    return balance


def _item_start(source: str, fn_pos: int) -> int:
    """Walk back over Rust item modifiers (pub, async, unsafe, const, extern)."""
    index = fn_pos
    while True:
        cursor = index
        while cursor > 0 and source[cursor - 1].isspace():
            cursor -= 1
        # pub(crate)/pub(super)
        if cursor > 0 and source[cursor - 1] == ")":
            opening = source.rfind("(", 0, cursor)
            if opening >= 2 and source[opening - 3 : opening] == "pub":
                index = opening - 3
                continue
        end = cursor
        while cursor > 0 and (source[cursor - 1].isalnum() or source[cursor - 1] == "_"):
            cursor -= 1
        word = source[cursor:end]
        if word in ("pub", "async", "unsafe", "const", "extern", "default"):
            index = cursor
            continue
        return index


def _attributes_before(source: str, pos: int) -> str:
    """The attribute/comment block immediately preceding an item at ``pos``."""
    line_start = source.rfind("\n", 0, pos) + 1
    prefix = source[line_start:pos]
    collected: list[str] = []
    if prefix.strip():
        collected.append(prefix)
    depth = _bracket_balance(prefix)
    previous = source[: max(line_start - 1, 0)].splitlines()
    for line in reversed(previous):
        stripped = line.strip()
        if depth > 0:
            collected.append(line)
            depth += _bracket_balance(line)
            continue
        if not stripped or stripped.startswith("//") or stripped.startswith("/*") or stripped.startswith("*"):
            if collected:
                collected.append(line)
            continue
        if stripped.startswith("#["):
            collected.append(line)
            depth += _bracket_balance(line)
            continue
        if stripped.endswith("*/"):
            collected.append(line)
            continue
        break
    return "\n".join(reversed(collected))


def rust_test_ignored(source: str, name: str) -> bool:
    """Whether the named Rust fn carries ``#[ignore]`` (on/between attribute lines or same line)."""
    pattern = re.compile(rf"\bfn\s+{re.escape(name)}\s*\(")
    for match in pattern.finditer(source):
        start = _item_start(source, match.start())
        attrs = _attributes_before(source, start)
        if IGNORE_ATTRIBUTE.search(_strip_line_comments(attrs)):
            return True
    return False


def js_test_skipped(source: str, name: str) -> bool:
    """Whether the named JS/TS test or suite is skipped or focused."""
    escaped = re.escape(name)
    quote = r"(['\"`])"
    patterns = (
        rf"(?:test|it|describe)\s*\.\s*(?:skip|only)\s*\(\s*{quote}{escaped}\1",
        rf"(?:xdescribe|xtest|xit|fdescribe|ftest|fit)\s*\(\s*{quote}{escaped}\1",
    )
    return any(re.search(pattern, source) for pattern in patterns)


def _normalise_ref(ref) -> tuple[str, str] | None:
    if isinstance(ref, str):
        if "::" not in ref:
            return None
        path, name = ref.split("::", 1)
        return (path.strip(), name.strip())
    if isinstance(ref, (tuple, list)):
        if len(ref) == 2 and all(isinstance(item, str) for item in ref):
            return (ref[0], ref[1])
        if len(ref) >= 3 and all(isinstance(item, str) for item in ref):
            kind, path, name = ref[-3], ref[-2], ref[-1]
            if kind in ("test", "p2p", "e2e", "node", "unit", "spec"):
                return (path, name)
    return None


def ignored_test_problems(root: Path, refs) -> list[str]:
    """Refuse mapped tests that are disabled (Rust ``#[ignore]`` or JS/TS skip/focus)."""
    root = Path(root)
    problems: list[str] = []
    seen: set[tuple[str, str]] = set()
    cache: dict[str, str | None] = {}
    for raw in refs:
        pair = _normalise_ref(raw)
        if pair is None:
            continue
        path, name = pair
        if not path or not name or (path, name) in seen:
            continue
        seen.add((path, name))
        suffix = Path(path).suffix.lower()
        if suffix != ".rs" and suffix not in JS_EXTENSIONS:
            continue
        source = cache.get(path)
        if path not in cache:
            file_path = root / path
            source = file_path.read_text(encoding="utf-8") if file_path.is_file() else None
            cache[path] = source
        if source is None:
            continue
        if suffix == ".rs" and rust_test_ignored(source, name):
            problems.append(
                f"{path}::{name} is marked #[ignore] — an ignored test proves nothing"
            )
        elif suffix in JS_EXTENSIONS and js_test_skipped(source, name):
            problems.append(
                f"{path}::{name} is skipped or focused (.skip/.only/xit/fit) — "
                "an ignored test proves nothing"
            )
    return problems


def mapped_refs(namespace) -> tuple[str, ...]:
    """Extract the ``file::test`` references a gate maps, uniformly across gate shapes."""
    refs: list[str] = []
    seen: set[str] = set()

    def add(value: str) -> None:
        if value and value not in seen:
            seen.add(value)
            refs.append(value)

    def add_pair(path, name) -> None:
        if isinstance(path, str) and isinstance(name, str) and path.strip() and name.strip():
            add(f"{path.strip()}::{name.strip()}")

    raw_refs = namespace.get("REFS")
    if isinstance(raw_refs, (list, tuple)):
        for item in raw_refs:
            if isinstance(item, str) and "::" in item:
                add(item)

    clauses = namespace.get("CLAUSES")
    if isinstance(clauses, dict):
        for entries in clauses.values():
            if isinstance(entries, dict):
                entries = entries.get("tests") or ()
            if isinstance(entries, str):
                if "::" in entries:
                    add(entries)
                continue
            if not isinstance(entries, (list, tuple)):
                continue
            for entry in entries:
                if isinstance(entry, str):
                    if "::" in entry:
                        add(entry)
                elif isinstance(entry, (list, tuple)):
                    if len(entry) == 2 and all(isinstance(x, str) for x in entry):
                        add_pair(entry[0], entry[1])
                    elif len(entry) == 3 and all(isinstance(x, str) for x in entry):
                        kind, path, name = entry
                        if kind == "test":
                            add_pair(path, name)
    elif isinstance(clauses, (list, tuple)):
        for entry in clauses:
            if isinstance(entry, str) and "::" in entry:
                add(entry)

    tests = namespace.get("TESTS")
    if isinstance(tests, (list, tuple)) and tests and all(isinstance(x, str) for x in tests):
        if all("::" in x for x in tests):
            for item in tests:
                add(item)
        else:
            test_rel = namespace.get("TEST_REL")
            if isinstance(test_rel, str):
                for item in tests:
                    add_pair(test_rel, item)
            else:
                files = [
                    f
                    for f in (namespace.get("TEST_FILES") or ())
                    if isinstance(f, str) and f.endswith(".rs") and "/tests/" in f and not f.endswith("/mod.rs")
                ]
                if len(files) == 1:
                    for item in tests:
                        add_pair(files[0], item)
    return tuple(refs)


def binding_filters(namespace) -> list[str]:
    raw_refs = namespace.get("REFS")
    if isinstance(raw_refs, (list, tuple)):
        return [str(item) for item in raw_refs]
    tests = namespace.get("TESTS")
    if isinstance(tests, (list, tuple)) and tests and all(isinstance(x, str) for x in tests):
        if all("::" in x for x in tests):
            return [str(item) for item in tests]
        test_rel = namespace.get("TEST_REL")
        if isinstance(test_rel, str):
            return [f"{test_rel}::{item}" for item in tests]
    return list(mapped_refs(namespace))


def binding_test_file_paths(namespace, root: Path) -> list[str]:
    files = namespace.get("TEST_FILES")
    if isinstance(files, (list, tuple)) and files:
        return [str(item) for item in files]
    paths: list[str] = []
    seen: set[str] = set()
    root = Path(root)
    for ref in mapped_refs(namespace):
        path = ref.split("::", 1)[0]
        if path and path not in seen and (root / path).is_file():
            seen.add(path)
            paths.append(path)
    return paths


def binding_source_file_paths(namespace, root: Path) -> list[str]:
    root = Path(root)
    source_files = namespace.get("SOURCE_FILES")
    if isinstance(source_files, (list, tuple)):
        return [str(item) for item in source_files]
    provider = namespace.get("source_file_paths")
    if callable(provider):
        try:
            return [str(item) for item in provider(root)]
        except TypeError:
            pass
    globs = namespace.get("SOURCE_GLOBS")
    if isinstance(globs, (list, tuple)):
        found: set[str] = set()
        for pattern in globs:
            for path in root.glob(str(pattern)):
                if not path.is_file():
                    continue
                relative = path.relative_to(root).as_posix()
                if relative.startswith("apps/walk/src/") and relative.endswith(".test.js"):
                    continue
                found.add(relative)
        return sorted(found)
    return []


def project_key(namespace) -> str:
    manifest = namespace.get("MANIFEST")
    if manifest is not None:
        return Path(str(manifest)).stem
    project = namespace.get("PROJECT_KEY")
    if isinstance(project, str) and project:
        return project
    check_id = namespace.get("CHECK_ID")
    if isinstance(check_id, str):
        for suffix in ("-capability-gate", "-gate"):
            if check_id.endswith(suffix) and len(check_id) > len(suffix):
                return check_id[: -len(suffix)]
    return ""


def binding_payload(root: Path, namespace, check_id: str | None = None, script: str | None = None) -> dict:
    """The machine-readable content binding a gate exposes via ``--binding``."""
    root = Path(root)
    filters = binding_filters(namespace)
    test_paths = binding_test_file_paths(namespace, root)
    source_paths = binding_source_file_paths(namespace, root)
    test_files = file_digests(root, test_paths) if test_paths else {}
    source_files = file_digests(root, source_paths) if source_paths else {}
    if script is None:
        raw_file = namespace.get("__file__")
        script = display_path(Path(raw_file), root) if raw_file else ""
    return {
        "schema": BINDING_SCHEMA,
        "check_id": check_id or str(namespace.get("CHECK_ID") or ""),
        "project": project_key(namespace),
        "script": script,
        "filters": filters,
        "test_files": test_files,
        "source_files": source_files,
    }


def current_snapshot_dir(root: Path) -> Path:
    raw = os.environ.get("VERIFY_SNAPSHOT")
    if raw:
        path = Path(raw)
        return path if path.is_absolute() else Path(root) / path
    return Path(root) / "docs" / "design" / "data"


def current_snapshot_revision(
    root: Path, snapshot_directory: Path | None = None
) -> tuple[str | None, list[str]]:
    base = Path(snapshot_directory) if snapshot_directory else current_snapshot_dir(root)
    manifest = base / "manifest.json"
    if not manifest.is_file():
        return None, [f"the snapshot manifest {display_path(manifest, Path(root))} is missing"]
    try:
        data = json.loads(manifest.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        return None, [f"the snapshot manifest is not JSON: {error}"]
    if not isinstance(data, dict):
        return None, ["the snapshot manifest is not a JSON object"]
    revision = data.get("git_sha")
    if not isinstance(revision, str) or not revision.strip():
        return None, ["the snapshot manifest carries no git_sha"]
    return revision.strip(), []


def snapshot_freshness_problems(
    receipt: dict, root: Path, snapshot_directory: Path | None = None
) -> list[str]:
    """Refuse a receipt recorded against a different (older) snapshot revision."""
    current, problems = current_snapshot_revision(root, snapshot_directory)
    if problems:
        return problems
    if not isinstance(receipt, dict):
        return ["the receipt is not a JSON object"]
    snapshot = receipt.get("snapshot")
    recorded = snapshot.get("git_sha") if isinstance(snapshot, dict) else None
    if not isinstance(recorded, str) or not recorded.strip():
        return ["the receipt records no snapshot.git_sha"]
    recorded = recorded.strip()
    if recorded != current:
        return [
            f"the receipt is stale: it records snapshot {recorded}, "
            f"not the snapshot {current} being verified"
        ]
    return []


def content_block_problems(
    row: dict,
    *,
    filters,
    test_files: dict[str, str],
    source_files: dict[str, str] | None = None,
    expected_snapshot_sha: str | None = None,
) -> list[str]:
    """Compare a receipt row's content block with the gate's current binding."""
    expected_filters = [str(item) for item in filters]
    expected_test_files = dict(test_files)
    expected_source_files = dict(source_files) if source_files else {}
    problems: list[str] = []
    if not isinstance(row, dict):
        return ["the receipt carries no check row"]
    content = row.get("content")
    if not isinstance(content, dict):
        return ["the receipt carries no content block"]
    if content.get("schema") != CONTENT_SCHEMA:
        problems.append(
            f"the content block schema is {content.get('schema')!r}, not {CONTENT_SCHEMA!r}"
        )
    if content.get("filters") != expected_filters:
        problems.append("the content block's filters are not the gate's named tests")
    recorded_tests = content.get("test_files")
    if not isinstance(recorded_tests, dict):
        problems.append("the content block carries no test file digests")
    elif recorded_tests != expected_test_files:
        changed = sorted(
            path
            for path in set(expected_test_files) | set(recorded_tests)
            if recorded_tests.get(path) != expected_test_files.get(path)
        )
        detail = ", ".join(changed[:6]) + ("…" if len(changed) > 6 else "")
        problems.append(
            f"a test file has changed since the receipt was recorded: {detail}"
        )
    recorded_sources = content.get("source_files")
    if expected_source_files:
        if not isinstance(recorded_sources, dict):
            problems.append("the content block carries no tested source digests")
        elif recorded_sources != expected_source_files:
            changed = sorted(
                path
                for path in set(expected_source_files) | set(recorded_sources)
                if recorded_sources.get(path) != expected_source_files.get(path)
            )
            detail = ", ".join(changed[:6]) + ("…" if len(changed) > 6 else "")
            problems.append(
                f"a tested source file has changed since the receipt was recorded: {detail}"
            )
    elif recorded_sources is not None:
        if not isinstance(recorded_sources, dict):
            problems.append("the content block's source files is not an object")
        elif recorded_sources:
            problems.append("the content block records source files the gate does not define")
    if content.get("exit") != 0:
        problems.append(f"the content block records exit {content.get('exit')!r}, not 0")
    if content.get("tests_passed") != expected_filters:
        problems.append("the content block did not pass every named test")
    digest = content.get("output_digest")
    if not DIGEST.fullmatch(str(digest or "")):
        problems.append("the content block carries no sha256 output digest")
    elif "stdout" not in row and "stderr" not in row:
        problems.append(
            "the receipt records no output content (stdout/stderr) to bind the output digest"
        )
    else:
        expected_digest = output_digest(str(row.get("stdout") or "") + str(row.get("stderr") or ""))
        if digest != expected_digest:
            problems.append(
                "the content block's output digest does not match the recorded command output"
            )
    if expected_snapshot_sha is not None:
        snapshot = content.get("snapshot")
        recorded_sha = snapshot.get("git_sha") if isinstance(snapshot, dict) else None
        if not isinstance(recorded_sha, str) or not recorded_sha.strip():
            problems.append("the content block carries no snapshot revision")
        elif recorded_sha.strip() != expected_snapshot_sha:
            problems.append(
                f"the content block records snapshot {recorded_sha}, "
                f"not the snapshot {expected_snapshot_sha} being verified"
            )
    return problems


# Backwards/alternative name for callers describing the same binding.
content_binding_problems = content_block_problems


def project_receipt_path(root: Path, namespace, receipt_path=None) -> Path:
    root = Path(root)
    if receipt_path is not None:
        candidate = Path(receipt_path)
        return candidate if candidate.is_absolute() else root / candidate
    evidence = namespace.get("EVIDENCE")
    key = project_key(namespace)
    if isinstance(evidence, (str, Path)):
        candidate = Path(evidence)
        resolved = candidate if candidate.is_absolute() else root / candidate
        if resolved.is_file():
            return resolved
        if key and candidate.name == f"{key}.json":
            return resolved
        if key and candidate == root / "docs" / "evidence" / "rework" / f"{key}.json":
            return candidate
    if key:
        return root / "docs" / "evidence" / "rework" / f"{key}.json"
    return root / "docs" / "evidence" / "rework" / "unknown.json"


def project_receipt_problems(
    root: Path,
    namespace,
    receipt_path=None,
    snapshot_directory: Path | None = None,
    check_id: str | None = None,
) -> list[str]:
    """Validate the gate command check row's content block in docs/evidence/rework/<KEY>.json."""
    root = Path(root)
    cid = check_id or str(namespace.get("CHECK_ID") or "")
    try:
        binding = binding_payload(root, namespace, check_id=cid)
    except (FileNotFoundError, OSError, ValueError) as error:
        return [f"the gate binding could not be computed: {error}"]
    path = project_receipt_path(root, namespace, receipt_path)
    if not path.is_file():
        return [f"no evidence at {display_path(path, root)}; run verify-project.py"]
    try:
        receipt = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        return [f"the evidence is not JSON: {error}"]
    if not isinstance(receipt, dict):
        return ["the evidence is not a JSON object"]
    rows = [
        row
        for row in receipt.get("checks", [])
        if isinstance(row, dict) and str(row.get("id")) == cid
    ]
    problems: list[str] = []
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {cid} check row(s)")
        return problems
    row = rows[0]
    if row.get("result") != "pass":
        problems.append(f"the receipt records {cid} as {row.get('result')!r}")
    if row.get("exit") not in (None, 0):
        problems.append(f"the receipt records {cid} exit {row.get('exit')!r}, not 0")
    problems.extend(snapshot_freshness_problems(receipt, root, snapshot_directory))
    current_sha, _snapshot_problems = current_snapshot_revision(root, snapshot_directory)
    problems.extend(
        content_block_problems(
            row,
            filters=binding["filters"],
            test_files=binding["test_files"],
            source_files=binding["source_files"],
            expected_snapshot_sha=current_sha,
        )
    )
    return problems


def gate_script_from_command(root: Path, command: str) -> Path | None:
    try:
        tokens = shlex.split(str(command))
    except ValueError:
        tokens = str(command).split()
    for token in tokens:
        candidate = token.strip("'\"")
        name = Path(candidate).name
        if not (name.startswith("check-") and name.endswith("-gate.py")):
            continue
        path = Path(candidate)
        if not path.is_absolute():
            path = Path(root) / path
        if path.is_file():
            return path
    return None


def binding_from_script(root: Path, script_path: Path) -> dict:
    completed = subprocess.run(
        ["python3", "-I", str(script_path), "--binding"],
        cwd=str(root),
        capture_output=True,
        text=True,
        timeout=120,
        check=False,
    )
    if completed.returncode != 0:
        raise RuntimeError(
            f"{Path(script_path).name} --binding exited {completed.returncode}: "
            f"{(completed.stderr or completed.stdout).strip()[:300]}"
        )
    data = json.loads(completed.stdout)
    if not isinstance(data, dict):
        raise RuntimeError(f"{Path(script_path).name} --binding did not print a JSON object")
    return data


def content_block_for_command(
    root: Path,
    command: str,
    *,
    snapshot_revision: str | None = None,
    snapshot_generated_at: str | None = None,
    exit_code: int = 0,
    stdout: str = "",
    stderr: str = "",
    passed: bool = True,
) -> dict | None:
    """The content block verify-project records for a gate command check.

    Returns ``None`` when the command does not invoke a ``scripts/check-*-gate.py`` script.
    """
    script = gate_script_from_command(root, command)
    if script is None:
        return None
    output_digest_value = output_digest(str(stdout or "") + str(stderr or ""))
    snapshot = {"git_sha": snapshot_revision, "generated_at": snapshot_generated_at}
    try:
        binding = binding_from_script(root, script)
    except (OSError, ValueError, RuntimeError, json.JSONDecodeError) as error:
        return {
            "schema": CONTENT_SCHEMA,
            "check_id": "",
            "script": display_path(script, Path(root)),
            "filters": [],
            "test_files": {},
            "source_files": {},
            "exit": exit_code,
            "tests_passed": [],
            "output_digest": output_digest_value,
            "snapshot": snapshot,
            "error": str(error),
        }
    filters = list(binding.get("filters") or [])
    ok = bool(passed) and exit_code == 0
    return {
        "schema": CONTENT_SCHEMA,
        "check_id": binding.get("check_id") or "",
        "script": binding.get("script") or display_path(script, Path(root)),
        "filters": filters,
        "test_files": dict(binding.get("test_files") or {}),
        "source_files": dict(binding.get("source_files") or {}),
        "exit": exit_code,
        "tests_passed": filters if ok else [],
        "output_digest": output_digest_value,
        "snapshot": snapshot,
    }


def write_snapshot_manifest(directory: Path, git_sha: str) -> Path:
    """Write a minimal snapshot manifest fixture (tests)."""
    base = Path(directory)
    base.mkdir(parents=True, exist_ok=True)
    path = base / "manifest.json"
    path.write_text(
        json.dumps({"git_sha": git_sha, "generated_at": "2026-12-18T00:00:00Z"}),
        encoding="utf-8",
    )
    return path


def content_bound_receipt(
    root: Path,
    namespace,
    receipt: dict,
    *,
    snapshot_sha: str | None = None,
    row_id: str | None = None,
) -> dict:
    """Return a copy of a project receipt whose gate row carries a valid content block."""
    clone = json.loads(json.dumps(receipt))
    cid = str(row_id or namespace.get("CHECK_ID") or "")
    if snapshot_sha is None:
        snapshot_sha = str((clone.get("snapshot") or {}).get("git_sha") or "0" * 40)
    clone.setdefault("snapshot", {})["git_sha"] = snapshot_sha
    rows = [
        row
        for row in clone.get("checks", [])
        if isinstance(row, dict) and str(row.get("id")) == cid
    ]
    if rows:
        row = rows[0]
    else:
        row = {
            "id": cid,
            "kind": "command",
            "severity": "P0",
            "description": "",
        }
        clone.setdefault("checks", []).append(row)
    row.setdefault("stdout", "")
    row.setdefault("stderr", "")
    row["result"] = "pass"
    row["exit"] = 0
    binding = binding_payload(root, namespace, check_id=cid)
    filters = list(binding["filters"])
    row["content"] = {
        "schema": CONTENT_SCHEMA,
        "check_id": cid,
        "script": binding["script"],
        "filters": filters,
        "test_files": dict(binding["test_files"]),
        "source_files": dict(binding["source_files"]),
        "exit": 0,
        "tests_passed": filters,
        "output_digest": output_digest(str(row.get("stdout") or "") + str(row.get("stderr") or "")),
        "snapshot": {"git_sha": snapshot_sha},
    }
    return clone


def stage_receipt_fixture(
    root: Path,
    namespace,
    receipt: dict,
    base_dir: Path,
    *,
    snapshot_sha: str = "f" * 40,
    row_id: str | None = None,
) -> dict:
    """Prepare a temp snapshot manifest (VERIFY_SNAPSHOT) and a content-bound receipt."""
    snapshot = Path(base_dir) / "snapshot" / "data"
    write_snapshot_manifest(snapshot, snapshot_sha)
    os.environ["VERIFY_SNAPSHOT"] = str(snapshot)
    return content_bound_receipt(
        root, namespace, receipt, snapshot_sha=snapshot_sha, row_id=row_id
    )
