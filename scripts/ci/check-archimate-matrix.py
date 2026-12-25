#!/usr/bin/env python3
"""Offline replay check for the ArchiMate 3.2 relationship-legality matrix.

Compares the transcribed matrix in `crates/domain/src/profile/archimate.rs`
(`ELEMENT_KINDS`, `RELATIONSHIP_KINDS`, `MATRIX_TARGETS`, `RELATIONSHIP_MATRIX`,
`relationship_allowed`) against the committed registry snapshot in
`docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/registry-matrix.json`.

Reads local files only: no network, no clock, no database, no cargo compile, Python standard
library only. Run with `python3 -I`.

  python3 -I scripts/ci/check-archimate-matrix.py
  python3 -I scripts/ci/check-archimate-matrix.py --snapshot PATH --rs PATH
  python3 -I scripts/ci/check-archimate-matrix.py --self-test

Exit codes: 0 pass, 1 check failed, 2 usage error.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

EXPECTED_CONCEPTS = 61
EXPECTED_RELATIONSHIPS = 11
EXPECTED_ROWS = 671
EXPECTED_TRIPLES = 11443

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_RS = ROOT / "crates/domain/src/profile/archimate.rs"
DEFAULT_SNAPSHOT = (
    ROOT
    / "docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22"
    / "registry-matrix.json"
)


def static_body(text: str, name: str, errors: list[str]) -> str:
    match = re.search(rf"pub static {name}\b[^=]*=\s*&\[(.*?)\];", text, re.S)
    if not match:
        errors.append(f"archimate.rs: static {name} block not found")
        return ""
    return match.group(1)


def parse_rust(path: Path) -> tuple[dict, list[str]]:
    """Parse the Rust profile statics into plain Python data."""
    errors: list[str] = []
    data: dict = {
        "elements": [],
        "relationships": [],
        "relationship_rules": [],
        "targets": [],
        "rows": {},
        "text": "",
    }
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"archimate.rs unreadable ({path}): {exc}")
        return data, errors
    data["text"] = text

    el_body = static_body(text, "ELEMENT_KINDS", errors)
    el_matches = re.findall(
        r'ElementKind\s*\{\s*kind:\s*"([a-z0-9_]+)",\s*layer:\s*Some\(Layer::[A-Za-z]+\)\s*,?\s*\}',
        el_body,
        re.S,
    )
    el_structs = len(re.findall(r"\bElementKind\s*\{", el_body))
    if len(el_matches) != el_structs:
        errors.append(
            f"ELEMENT_KINDS has {el_structs} struct literals but {len(el_matches)} parseable entries"
        )
    data["elements"] = el_matches

    rel_body = static_body(text, "RELATIONSHIP_KINDS", errors)
    rel_matches = re.findall(
        r'RelationshipKind\s*\{\s*kind:\s*"([a-z0-9_]+)",\s*rule:\s*RelationshipRule::([A-Za-z]+)\s*,?\s*\}',
        rel_body,
        re.S,
    )
    rel_structs = len(re.findall(r"\bRelationshipKind\s*\{", rel_body))
    if len(rel_matches) != rel_structs:
        errors.append(
            f"RELATIONSHIP_KINDS has {rel_structs} struct literals but {len(rel_matches)} parseable entries"
        )
    data["relationships"] = [kind for kind, _rule in rel_matches]
    data["relationship_rules"] = rel_matches

    targets_body = static_body(text, "MATRIX_TARGETS", errors)
    targets = re.findall(r'"([a-z0-9_]+)"', targets_body)
    data["targets"] = targets

    matrix_body = static_body(text, "RELATIONSHIP_MATRIX", errors)
    rows: dict[tuple[str, str], int] = {}
    for raw_line in matrix_body.splitlines():
        line = raw_line.strip()
        if not line or line.startswith("//"):
            continue
        line = line.rstrip(",").strip()
        match = re.fullmatch(
            r'\("([a-z0-9_]+)",\s*"([a-z0-9_]+)",\s*(0x[0-9a-fA-F_]+|\d+)\)', line
        )
        if not match:
            errors.append(f"RELATIONSHIP_MATRIX has an unparseable line: {line[:120]!r}")
            continue
        source, relationship = match.group(1), match.group(2)
        mask = int(match.group(3).replace("_", ""), 0)
        key = (source, relationship)
        if key in rows:
            errors.append(f"RELATIONSHIP_MATRIX repeats row ({source}, {relationship})")
            continue
        rows[key] = mask
    data["rows"] = rows
    return data, errors


def parse_snapshot(path: Path) -> tuple[dict, list[str]]:
    """Parse and structurally validate the committed registry snapshot."""
    errors: list[str] = []
    data: dict = {
        "ruleset_id": "",
        "reference": {},
        "license_notice": "",
        "concepts": [],
        "relationship_types": [],
        "matrix": {},
        "triples": set(),
        "rows": {},
    }
    try:
        obj = json.loads(path.read_text(encoding="utf-8"))
    except OSError as exc:
        errors.append(f"snapshot unreadable ({path}): {exc}")
        return data, errors
    except json.JSONDecodeError as exc:
        errors.append(f"snapshot is not valid JSON ({path}): {exc}")
        return data, errors
    if not isinstance(obj, dict):
        errors.append("snapshot root is not a JSON object")
        return data, errors

    for key in ("ruleset_id", "reference", "license_notice", "concepts", "relationship_types", "matrix"):
        if key not in obj:
            errors.append(f"snapshot lacks required key {key!r}")

    ruleset_id = obj.get("ruleset_id")
    if not isinstance(ruleset_id, str) or not ruleset_id.strip():
        errors.append("snapshot ruleset_id is missing or empty")
    else:
        data["ruleset_id"] = ruleset_id

    reference = obj.get("reference")
    if not isinstance(reference, dict) or not reference:
        errors.append("snapshot reference is missing or not a non-empty object")
    else:
        data["reference"] = reference

    license_notice = obj.get("license_notice")
    if not isinstance(license_notice, str) or not license_notice.strip():
        errors.append("snapshot license_notice is missing or empty")
    elif "Permission is hereby granted" not in license_notice:
        errors.append("snapshot license_notice does not carry the MIT permission text")
    else:
        data["license_notice"] = license_notice

    concepts = obj.get("concepts")
    if not isinstance(concepts, list) or not all(isinstance(x, str) and x for x in concepts):
        errors.append("snapshot concepts is not a list of non-empty strings")
        concepts = []
    elif len(set(concepts)) != len(concepts):
        errors.append("snapshot concepts lists a name twice")
    data["concepts"] = concepts

    relationships = obj.get("relationship_types")
    if not isinstance(relationships, list) or not all(isinstance(x, str) and x for x in relationships):
        errors.append("snapshot relationship_types is not a list of non-empty strings")
        relationships = []
    elif len(set(relationships)) != len(relationships):
        errors.append("snapshot relationship_types lists a name twice")
    data["relationship_types"] = relationships

    matrix = obj.get("matrix")
    if not isinstance(matrix, dict) or not matrix:
        errors.append("snapshot matrix is missing or empty")
        matrix = {}
    concept_set = set(concepts)
    rel_set = set(relationships)
    rows: dict[tuple[str, str], list[str]] = {}
    triples: set[tuple[str, str, str]] = set()
    for key, targets in matrix.items():
        if not isinstance(key, str) or key.count("|") != 1:
            errors.append(f"snapshot matrix key is malformed: {key!r}")
            continue
        source, relationship = key.split("|")
        if source not in concept_set:
            errors.append(f"snapshot matrix row {key!r} names an unknown source concept {source!r}")
            continue
        if relationship not in rel_set:
            errors.append(
                f"snapshot matrix row {key!r} names an unknown relationship {relationship!r}"
            )
            continue
        if not isinstance(targets, list) or not all(isinstance(t, str) for t in targets):
            errors.append(f"snapshot matrix row {key!r} targets is not a list of strings")
            continue
        if not targets:
            errors.append(f"snapshot matrix row {key!r} has no targets")
            continue
        if len(set(targets)) != len(targets):
            errors.append(f"snapshot matrix row {key!r} repeats a target")
        bad = [t for t in targets if t not in concept_set]
        if bad:
            errors.append(f"snapshot matrix row {key!r} names unknown targets {sorted(bad)[:5]}")
            continue
        if (source, relationship) in rows:
            errors.append(f"snapshot matrix repeats row ({source}, {relationship})")
            continue
        rows[(source, relationship)] = targets
        for target in targets:
            triples.add((source, relationship, target))
    data["matrix"] = matrix
    data["rows"] = rows
    data["triples"] = triples
    return data, errors


def check_paths(rs_path: Path, snapshot_path: Path) -> list[str]:
    """Return a list of FAIL messages; empty means the Rust matrix matches the snapshot."""
    errors: list[str] = []
    rust, rust_errors = parse_rust(rs_path)
    snap, snap_errors = parse_snapshot(snapshot_path)
    errors.extend(rust_errors)
    errors.extend(snap_errors)

    elements = rust["elements"]
    relationships = rust["relationships"]
    targets = rust["targets"]
    rows = rust["rows"]

    # --- Rust structural checks -------------------------------------------------
    if len(elements) != EXPECTED_CONCEPTS:
        errors.append(f"Rust ELEMENT_KINDS has {len(elements)} kinds, expected {EXPECTED_CONCEPTS}")
    if len(set(elements)) != len(elements):
        errors.append("Rust ELEMENT_KINDS repeats a kind")
    if len(relationships) != EXPECTED_RELATIONSHIPS:
        errors.append(
            f"Rust RELATIONSHIP_KINDS has {len(relationships)} kinds, expected {EXPECTED_RELATIONSHIPS}"
        )
    if len(set(relationships)) != len(relationships):
        errors.append("Rust RELATIONSHIP_KINDS repeats a kind")
    for kind, rule in rust["relationship_rules"]:
        if rule != "Matrix":
            errors.append(f"Rust relationship {kind!r} carries rule {rule!r}, expected Matrix")
    if len(targets) != EXPECTED_CONCEPTS:
        errors.append(f"Rust MATRIX_TARGETS has {len(targets)} kinds, expected {EXPECTED_CONCEPTS}")
    if len(set(targets)) != len(targets):
        errors.append("Rust MATRIX_TARGETS repeats a kind")
    if len(rows) != EXPECTED_ROWS:
        errors.append(f"Rust RELATIONSHIP_MATRIX has {len(rows)} rows, expected {EXPECTED_ROWS}")

    element_set = set(elements)
    rel_set = set(relationships)
    target_set = set(targets)
    for source, relationship in rows:
        if source not in element_set:
            errors.append(f"Rust matrix row source {source!r} is not in ELEMENT_KINDS")
        if relationship not in rel_set:
            errors.append(f"Rust matrix row relationship {relationship!r} is not in RELATIONSHIP_KINDS")
    for (source, relationship), mask in rows.items():
        if mask < 0:
            errors.append(f"Rust matrix row ({source}, {relationship}) has a negative mask")
        elif len(targets) and mask >= (1 << len(targets)):
            errors.append(
                f"Rust matrix row ({source}, {relationship}) has bits above MATRIX_TARGETS ({mask:#x})"
            )

    rust_triples: set[tuple[str, str, str]] = set()
    for (source, relationship), mask in rows.items():
        for bit, target in enumerate(targets):
            if (mask >> bit) & 1:
                rust_triples.add((source, relationship, target))
    if len(rust_triples) != EXPECTED_TRIPLES:
        errors.append(
            f"Rust RELATIONSHIP_MATRIX decodes {len(rust_triples)} allowed triples, expected {EXPECTED_TRIPLES}"
        )
    rust_rows = set(rows)

    # --- Snapshot structural checks --------------------------------------------
    concepts = snap["concepts"]
    snap_rels = snap["relationship_types"]
    snap_triples = snap["triples"]
    if len(concepts) != EXPECTED_CONCEPTS:
        errors.append(f"snapshot has {len(concepts)} concepts, expected {EXPECTED_CONCEPTS}")
    if len(snap_rels) != EXPECTED_RELATIONSHIPS:
        errors.append(
            f"snapshot has {len(snap_rels)} relationship types, expected {EXPECTED_RELATIONSHIPS}"
        )
    if len(snap["rows"]) != EXPECTED_ROWS:
        errors.append(f"snapshot matrix has {len(snap['rows'])} rows, expected {EXPECTED_ROWS}")
    if len(snap_triples) != EXPECTED_TRIPLES:
        errors.append(
            f"snapshot matrix carries {len(snap_triples)} allowed triples, expected {EXPECTED_TRIPLES}"
        )

    # --- Names and order --------------------------------------------------------
    missing_kinds = sorted(set(concepts) - element_set)
    extra_kinds = sorted(element_set - set(concepts))
    if missing_kinds or extra_kinds:
        errors.append(
            f"concept name sets differ: missing_from_rust={missing_kinds[:20]} extra_in_rust={extra_kinds[:20]}"
        )
    missing_rels = sorted(set(snap_rels) - rel_set)
    extra_rels = sorted(rel_set - set(snap_rels))
    if missing_rels or extra_rels:
        errors.append(
            f"relationship name sets differ: missing_from_rust={missing_rels} extra_in_rust={extra_rels}"
        )
    if targets != concepts:
        if set(targets) == set(concepts):
            first = next(
                (i for i, (a, b) in enumerate(zip(targets, concepts)) if a != b),
                min(len(targets), len(concepts)),
            )
            errors.append(
                "MATRIX_TARGETS order differs from the snapshot concept order "
                f"(first index {first}: {targets[first:first + 2]!r} != {concepts[first:first + 2]!r})"
            )
        else:
            errors.append("MATRIX_TARGETS names differ from snapshot concepts")

    # --- Full triple-set equality (both directions) -----------------------------
    missing_in_rust = snap_triples - rust_triples
    extra_in_rust = rust_triples - snap_triples
    if missing_in_rust:
        errors.append(
            f"{len(missing_in_rust)} triple(s) present in the snapshot are missing in Rust"
        )
        for triple in sorted(missing_in_rust)[:10]:
            errors.append(
                f"missing in Rust: ({triple[0]}, {triple[1]}, {triple[2]})"
            )
    if extra_in_rust:
        errors.append(
            f"{len(extra_in_rust)} triple(s) present in Rust are extra against the snapshot"
        )
        for triple in sorted(extra_in_rust)[:10]:
            errors.append(
                f"extra in Rust: ({triple[0]}, {triple[1]}, {triple[2]})"
            )

    snap_rows = set(snap["rows"])
    missing_rows = snap_rows - rust_rows
    extra_rows = rust_rows - snap_rows
    if missing_rows or extra_rows:
        errors.append(
            f"matrix row sets differ: missing_rows={sorted(missing_rows)[:10]} "
            f"extra_rows={sorted(extra_rows)[:10]}"
        )

    # --- Re-implement relationship_allowed from the parsed Rust matrix and compare
    # at every cell of the 61 x 11 x 61 grid.
    target_index = {kind: i for i, kind in enumerate(targets)}

    def rust_predicate(relationship: str, source: str, target: str) -> bool:
        bit = target_index.get(target)
        if bit is None:
            return False
        mask = rows.get((source, relationship))
        return mask is not None and ((mask >> bit) & 1) == 1

    concept_set = set(concepts)
    predicate_diffs = 0
    for source in concepts:
        for relationship in snap_rels:
            for target in concepts:
                expected = (source, relationship, target) in snap_triples
                got = rust_predicate(relationship, source, target)
                if got != expected:
                    predicate_diffs += 1
                    if predicate_diffs <= 10:
                        errors.append(
                            "decoded predicate differs at "
                            f"({source}, {relationship}, {target}): rust={got} snapshot={expected}"
                        )
    if predicate_diffs:
        errors.append(f"decoded predicate differs at {predicate_diffs} grid cell(s)")

    # --- relationship_allowed source must dispatch through the parsed matrix ----
    text = rust["text"]
    fn = re.search(
        r"pub fn relationship_allowed\s*\([^)]*\)\s*->\s*bool\s*\{(.*?)\n\}",
        text,
        re.S,
    )
    if not fn:
        errors.append("archimate.rs lacks `pub fn relationship_allowed`")
    else:
        body = fn.group(1)
        if not re.search(r"MATRIX_TARGETS\s*\.\s*iter\s*\(\s*\)\s*\.\s*position", body):
            errors.append("relationship_allowed does not resolve the target bit via MATRIX_TARGETS")
        if not re.search(r"RELATIONSHIP_MATRIX\s*\.\s*iter\s*\(\s*\)\s*\.\s*any", body):
            errors.append("relationship_allowed does not scan RELATIONSHIP_MATRIX")
        if not re.search(r"\(\s*mask\s*>>\s*bit\s*\)\s*&\s*1\s*==\s*1", body):
            errors.append("relationship_allowed does not test the matrix mask bit")

    # Summary values pinned by the harness (ARCHMTX.1).
    if not errors:
        print(
            f"ok: archimate-matrix concepts={len(concepts)} relationships={len(snap_rels)} "
            f"rows={len(rows)} allowed_triples={len(rust_triples)} mismatches=0 "
            f"ruleset={snap['ruleset_id']}"
        )
    return errors


def run_cli(snapshot: Path, rs: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            sys.executable,
            "-I",
            str(Path(__file__).resolve()),
            "--snapshot",
            str(snapshot),
            "--rs",
            str(rs),
        ],
        capture_output=True,
        text=True,
    )


def self_test(rs: Path, snapshot: Path) -> int:
    errors: list[str] = []

    baseline = run_cli(snapshot, rs)
    if baseline.returncode != 0:
        errors.append(
            f"baseline check failed before tampering (rc={baseline.returncode}): "
            f"{(baseline.stdout + baseline.stderr).strip()[:400]}"
        )
    else:
        print("ok: self-test baseline snapshot passes")

    try:
        obj = json.loads(snapshot.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        errors.append(f"self-test cannot read snapshot {snapshot}: {exc}")
        obj = None

    if obj is not None:
        matrix = obj.get("matrix")
        concepts = obj.get("concepts")
        if not isinstance(matrix, dict) or not matrix or not isinstance(concepts, list):
            errors.append("self-test snapshot lacks a usable matrix/concepts")
        else:
            with tempfile.TemporaryDirectory(prefix="archimate-matrix-selftest.") as tmp:
                tmpdir = Path(tmp)

                # Negative fixture 1: remove one allowed triple from a row with >= 2 targets.
                remove_obj = json.loads(json.dumps(obj))
                removed = None
                for key in sorted(remove_obj["matrix"]):
                    targets = remove_obj["matrix"][key]
                    if isinstance(targets, list) and len(targets) >= 2:
                        removed = targets.pop()
                        break
                if removed is None:
                    errors.append("self-test could not find a row to drop one triple from")
                else:
                    path = tmpdir / "snapshot-removed.json"
                    path.write_text(json.dumps(remove_obj, indent=2) + "\n", encoding="utf-8")
                    result = run_cli(path, rs)
                    merged = result.stdout + result.stderr
                    if result.returncode == 0:
                        errors.append("self-test removed-triple snapshot was accepted (vacuous checker)")
                    elif "FAIL:" not in merged:
                        errors.append(
                            "self-test removed-triple snapshot failed without a FAIL line: "
                            f"{merged.strip()[:300]}"
                        )
                    else:
                        print(
                            f"ok: self-test removed triple rejected (rc={result.returncode}, "
                            f"target={removed!r})"
                        )

                # Negative fixture 2: add one illegal triple to a row.
                add_obj = json.loads(json.dumps(obj))
                added = None
                for key in sorted(add_obj["matrix"]):
                    targets = add_obj["matrix"][key]
                    if isinstance(targets, list):
                        missing = [c for c in concepts if c not in targets]
                        if missing:
                            added = missing[0]
                            targets.append(added)
                            break
                if added is None:
                    errors.append("self-test could not find a row to add one triple to")
                else:
                    path = tmpdir / "snapshot-added.json"
                    path.write_text(json.dumps(add_obj, indent=2) + "\n", encoding="utf-8")
                    result = run_cli(path, rs)
                    merged = result.stdout + result.stderr
                    if result.returncode == 0:
                        errors.append("self-test added-triple snapshot was accepted (vacuous checker)")
                    elif "FAIL:" not in merged:
                        errors.append(
                            "self-test added-triple snapshot failed without a FAIL line: "
                            f"{merged.strip()[:300]}"
                        )
                    else:
                        print(
                            f"ok: self-test added triple rejected (rc={result.returncode}, "
                            f"target={added!r})"
                        )

    if errors:
        for line in errors:
            print(f"FAIL: {line}", file=sys.stderr)
        return 1
    print("ok: self-test archimate matrix checker is not vacuous")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Offline replay check of crates/domain/src/profile/archimate.rs "
        "against the committed ArchiMate 3.2 registry matrix snapshot."
    )
    parser.add_argument("--snapshot", type=Path, default=DEFAULT_SNAPSHOT, help="registry snapshot JSON")
    parser.add_argument("--rs", type=Path, default=DEFAULT_RS, help="archimate.rs profile source")
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="tamper one triple in a temp snapshot copy and assert the checker fails",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test(args.rs, args.snapshot)

    errors = check_paths(args.rs, args.snapshot)
    if errors:
        for line in errors:
            print(f"FAIL: {line}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
