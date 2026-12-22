#!/usr/bin/env python3
"""check-ignored-tests — every `#[ignore]` in a Rust test must be declared or referenced.

An `#[ignore]` test is silently skipped by default; CI never runs `--ignored`, so an ignore with
no owner, marker or linked issue is evidence of a hole, not a skipped check. This static check:

  * parses every `#[ignore]` attribute in `*.rs` under the repository root (never compiles, runs
    nothing, reads no database);
  * reports every `#[ignore` occurrence with its file, owner, test name and status — including
    prose mentions in doc comments, counted separately so the raw grep and the real attributes are
    both visible;
  * passes an ignore when it carries a linked issue/unit reference (`#1234`, `issue/1234`,
    `unit 12`, or an `ignored-tests: <marker>` comment) in its reason or adjacent lines, or when
    `scripts/ci/ignored-tests.json` declares it by file + test name with an owner and marker;
  * fails (exit 1) on a new unreferenced ignore, a malformed attribute, or an invalid declaration;
  * makes `proof_bridge_witnesses.rs` and `search_eval.rs` explicit: their declared dispositions
    and counts are always printed, never silently skipped.

    check-ignored-tests.py [--root DIR] [--registry PATH | --no-registry] [--json]
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_REGISTRY = Path(__file__).resolve().with_name("ignored-tests.json")
SKIP_DIRS = frozenset({".git", "target", "node_modules", "dist", ".worktrees", "__pycache__"})

ATTRIBUTE_RE = re.compile(
    r"#\[\s*ignore(?:\s*=\s*\"(?P<reason>(?:[^\"\\]|\\.)*)\")?\s*\]"
)
FN_RE = re.compile(r"\b(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)")
REFERENCE_RE = re.compile(
    r"(?<![\w/])#\d+\b"
    r"|\b(?:issue|unit|bug|conveyor)\s*#?\d+\b"
    r"|\b(?:issue|unit)/\d+\b"
    r"|\bignored-tests?:\s*[A-Za-z0-9_.:-]+"
)
EXPLICIT_FILES = frozenset(
    {
        "crates/actions/tests/proof_bridge_witnesses.rs",
        "crates/api/tests/search_eval.rs",
    }
)


def default_owner(rel: str) -> str:
    parts = Path(rel).parts
    if len(parts) >= 2 and parts[0] in {"crates", "apps"}:
        return parts[1]
    return parts[0] if parts else "unknown"


def owner_for(rel: str, owners: dict[str, str]) -> str:
    for prefix in sorted(owners, key=len, reverse=True):
        if rel == prefix or rel.startswith(prefix.rstrip("/") + "/"):
            return str(owners[prefix])
    return default_owner(rel)


def load_registry(path: Path | None) -> tuple[dict[str, dict], dict[str, str], list[str]]:
    """(declared by file, owners, registry errors)."""
    if path is None:
        return {}, {}, []
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return {}, {}, [f"registry {path} is unreadable: {error}"]
    if not isinstance(data, dict) or data.get("schema") != "ignored-tests-registry/v1":
        return {}, {}, [f"registry {path} is not an `ignored-tests-registry/v1` record"]
    owners = data.get("owners") if isinstance(data.get("owners"), dict) else {}
    owners = {str(k): str(v) for k, v in owners.items()}
    declared: dict[str, dict] = {}
    errors: list[str] = []
    for index, entry in enumerate(data.get("declared") or []):
        if not isinstance(entry, dict):
            errors.append(f"declared[{index}] is not an object")
            continue
        file_rel = str(entry.get("file") or "")
        owner = str(entry.get("owner") or "")
        marker = str(entry.get("marker") or "")
        tests = entry.get("tests") if isinstance(entry.get("tests"), list) else []
        if not file_rel or not owner or not marker or not tests:
            errors.append(
                f"declared[{index}] ({file_rel or 'no file'}) requires file, owner, marker and tests"
            )
            continue
        declared[file_rel] = {
            "file": file_rel,
            "owner": owner,
            "marker": marker,
            "explicit": bool(entry.get("explicit")),
            "disposition": str(entry.get("disposition") or ""),
            "tests": {str(t) for t in tests},
        }
        if file_rel in EXPLICIT_FILES and not entry.get("explicit"):
            errors.append(f"{file_rel} must be marked explicit in the registry")
    return declared, owners, errors


def _find_test_name(lines: list[str], index: int) -> str | None:
    for j in range(index + 1, min(len(lines), index + 16)):
        stripped = lines[j].strip()
        if not stripped or stripped.startswith("#[") or stripped.startswith("//"):
            continue
        match = FN_RE.search(stripped)
        if match:
            return match.group(1)
        return None
    return None


def _linked_reference(lines: list[str], index: int, reason: str) -> str | None:
    window = [reason]
    for j in range(max(0, index - 3), min(len(lines), index + 3)):
        window.append(lines[j])
    for text in window:
        match = REFERENCE_RE.search(text)
        if match:
            return match.group(0)
    return None


def scan(root: Path) -> list[dict]:
    """Every `#[ignore` occurrence in Rust files under root, sorted by file and line."""
    occurrences: list[dict] = []
    for path in sorted(root.rglob("*.rs")):
        try:
            rel = path.relative_to(root).as_posix()
        except ValueError:
            rel = path.as_posix()
        if any(part in SKIP_DIRS for part in Path(rel).parts):
            continue
        try:
            lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError:
            continue
        for index, line in enumerate(lines):
            if "#[ignore" not in line:
                continue
            stripped = line.lstrip()
            is_prose = stripped.startswith("//")
            occurrence = {
                "file": rel,
                "line": index + 1,
                "prose": is_prose,
                "text": stripped.strip()[:240],
                "test": None,
                "reason": "",
                "malformed": False,
                "reference": None,
            }
            if not is_prose:
                match = ATTRIBUTE_RE.search(line)
                if not match:
                    occurrence["malformed"] = True
                else:
                    occurrence["reason"] = match.group("reason") or ""
                    occurrence["test"] = _find_test_name(lines, index)
                    occurrence["reference"] = _linked_reference(
                        lines, index, occurrence["reason"]
                    )
            occurrences.append(occurrence)
    return occurrences


def evaluate(
    occurrences: list[dict],
    declared: dict[str, dict],
    owners: dict[str, str],
) -> dict:
    rows: list[dict] = []
    failures: list[str] = []
    for occurrence in occurrences:
        rel = occurrence["file"]
        owner = owner_for(rel, owners)
        entry = declared.get(rel)
        if occurrence["prose"]:
            status = "prose"
            row = {
                **occurrence,
                "owner": owner,
                "status": status,
                "marker": entry["marker"] if entry else "",
                "declared": bool(entry),
            }
            rows.append(row)
            continue
        test = occurrence["test"] or ""
        is_declared = bool(entry and test and test in entry["tests"])
        reference = occurrence["reference"]
        if occurrence["malformed"]:
            status = "malformed"
            failures.append(
                f"{rel}:{occurrence['line']} malformed `#[ignore` attribute ({test or 'no test'})"
            )
        elif is_declared and reference:
            status = "declared+referenced"
        elif is_declared:
            status = "declared"
        elif reference:
            status = "referenced"
        else:
            status = "unreferenced"
            failures.append(
                f"{rel}:{occurrence['line']} {test or 'unknown test'} [{owner}] has no linked "
                "issue/unit reference and no declared marker in scripts/ci/ignored-tests.json"
            )
        row = {
            **occurrence,
            "owner": owner,
            "status": status,
            "marker": entry["marker"] if is_declared else "",
            "declared": is_declared,
            "disposition": entry["disposition"] if is_declared else "",
            "explicit": bool(entry and entry["explicit"] and is_declared),
        }
        rows.append(row)

    # Report stale declarations (a declared test no longer ignored) without failing: the registry
    # is an honest baseline, not a permanent lock on deleting an obsolete ignore.
    seen_tests: dict[str, set[str]] = {}
    for row in rows:
        if not row["prose"] and row["test"]:
            seen_tests.setdefault(row["file"], set()).add(row["test"])
    stale: list[str] = []
    for rel, entry in sorted(declared.items()):
        for test in sorted(entry["tests"] - seen_tests.get(rel, set())):
            stale.append(f"{entry['marker']} declares {rel}::{test}, but no such ignore exists")

    return {
        "occurrences": rows,
        "failures": failures,
        "stale": stale,
        "attributes": sum(1 for row in rows if not row["prose"]),
        "prose": sum(1 for row in rows if row["prose"]),
        "files": len({row["file"] for row in rows}),
        "declared": sum(1 for row in rows if row["status"] in {"declared", "declared+referenced"}),
        "referenced": sum(1 for row in rows if row["status"] in {"referenced", "declared+referenced"}),
        "unreferenced": sum(1 for row in rows if row["status"] == "unreferenced"),
        "explicit": [
            {**entry, "tests": sorted(entry["tests"])}
            for entry in declared.values()
            if entry["explicit"]
        ],
    }


def render(result: dict, registry_errors: list[str]) -> None:
    rows = result["occurrences"]
    print(
        f"ignored-tests: {len(rows)} occurrence(s) in {result['files']} file(s) — "
        f"{result['attributes']} #[ignore] attribute(s) "
        f"({result['declared']} declared, {result['referenced']} referenced, "
        f"{result['unreferenced']} unreferenced), {result['prose']} prose mention(s)"
    )
    explicit = result["explicit"]
    print("explicit ignores (never silently skipped):")
    for entry in sorted(explicit, key=lambda e: e["file"]):
        count = sum(
            1
            for row in rows
            if row["file"] == entry["file"] and not row["prose"] and row["declared"]
        )
        print(
            f"  {entry['file']} [{entry['owner']}] {count} attribute(s) "
            f"marker={entry['marker']} — {entry['disposition']}"
        )
    for rel in sorted(
        {row["file"] for row in rows} | {entry["file"] for entry in explicit}
    ):
        file_rows = [row for row in rows if row["file"] == rel]
        owner = file_rows[0]["owner"] if file_rows else default_owner(rel)
        attrs = sum(1 for row in file_rows if not row["prose"])
        prose = sum(1 for row in file_rows if row["prose"])
        marker = next((row["marker"] for row in file_rows if row["marker"]), "")
        print(
            f"  {rel} [{owner}] attributes={attrs} prose={prose}"
            + (f" marker={marker}" if marker else "")
        )
        for row in file_rows:
            kind = "prose" if row["prose"] else (row["test"] or "unknown-test")
            ref = f" ref={row['reference']}" if row.get("reference") else ""
            note = f" — {row['disposition']}" if row.get("disposition") else ""
            print(f"    L{row['line']} {kind}: {row['status']}{ref}{note}")
    for note in result["stale"]:
        print(f"  stale: {note}")
    for error in registry_errors:
        print(f"  registry error: {error}")
    for failure in result["failures"]:
        print(f"FAIL: {failure}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", default=str(REPO_ROOT), metavar="DIR")
    parser.add_argument("--registry", default=str(DEFAULT_REGISTRY), metavar="PATH")
    parser.add_argument("--no-registry", action="store_true")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    root = Path(args.root)
    if not root.is_dir():
        print(f"check-ignored-tests: {root} is not a directory", file=sys.stderr)
        return 2
    registry_path = None if args.no_registry else Path(args.registry)
    declared, owners, registry_errors = load_registry(registry_path)
    occurrences = scan(root)
    result = evaluate(occurrences, declared, owners)
    if args.json:
        print(json.dumps({**result, "registry_errors": registry_errors}, indent=2, sort_keys=True))
    else:
        render(result, registry_errors)
    return 1 if (result["failures"] or registry_errors) else 0


if __name__ == "__main__":
    sys.exit(main())
