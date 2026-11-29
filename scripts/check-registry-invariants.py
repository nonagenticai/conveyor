#!/usr/bin/env python3
"""Static registry-invariant check — no Rust compile needed.

Every registered action must be present in four mirrors, and every count must agree:

1. ``crates/actions/tests/registry.rs`` — ``const EXPECTED: [&str; N]`` (the name list and its
   length literal) and ``assert_eq!((internal, external), (N_int, N_ext))`` summing to N;
2. ``crates/api/src/lib.rs`` — ``assert_eq!(registry.len(), N)`` in
   ``every_action_has_a_documented_operation``;
3. ``crates/actions/tests/parity_http_mcp.rs`` — a sample per action (``plain``, ``on_prepared``,
   ``prepared_field``, ``prepared_fields``, ``read_of`` or a ``name: "…"`` literal);
4. ``docs/design/data/actions.json`` — the committed dump.

The ``#[crate::action(name = "…")]`` attributes under ``crates/actions/src`` are the second
opinion: an action declared there but absent from ``EXPECTED`` is a failure. External actions are
declared outside that attribute and are therefore not required to appear in the source scan; the
four mirrors are authoritative.

Reads ``git show <rev>:<path>`` only; it compiles nothing. Two measured #854/PR #986 reds
(2026-11-29) are exactly what this names: a missing parity sample for ``procedures.ingest_batch``
and a ``registry.len()`` literal left at 635 while the registry held 636.

Usage:
    check-registry-invariants.py [--repo DIR] [--rev REV] [--quiet]
    check-registry-invariants.py --self-test
Exit: 0 consistent, 1 mismatch, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Callable

EXPECTED_PATH = "crates/actions/tests/registry.rs"
COUNT_PATH = "crates/api/src/lib.rs"
PARITY_PATH = "crates/actions/tests/parity_http_mcp.rs"
DUMP_PATH = "docs/design/data/actions.json"
SRC_PREFIX = "crates/actions/src/"

ACTION_ATTR = re.compile(r"#\[crate::action\((.*?)\)\]", re.S)
ATTR_NAME = re.compile(r'\bname\s*=\s*"([^"]+)"')
EXPECTED_DECL = re.compile(r"const\s+EXPECTED\s*:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\]\s*;", re.S)
INTERNAL_EXTERNAL = re.compile(
    r"assert_eq!\(\s*\(\s*internal\s*,\s*external\s*\)\s*,\s*\(\s*(\d+)\s*,\s*(\d+)\s*\)"
)
API_COUNT = re.compile(r"assert_eq!\(\s*registry\.len\(\),\s*(\d+)", re.S)
SAMPLE = re.compile(
    r'\b(?:plain|on_prepared|prepared_field|prepared_fields|read_of)\(\s*"([^"]+)"'
)
SAMPLE_NAME_FIELD = re.compile(r'\bname:\s*"([^"]+)"')
ACTION_SHAPE = re.compile(r"^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$")
QUOTED = re.compile(r'"([^"]+)"')


def git(repo: str, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True)


def show(repo: str, rev: str, path: str) -> str | None:
    out = git(repo, "show", f"{rev}:{path}")
    return out.stdout if out.returncode == 0 else None


def strip_comments(text: str) -> str:
    """Drop Rust line and block comments, respecting string literals.

    A sample commented out for triage must not satisfy the parity check; a `//` inside a string
    literal (a URL, say) must not be treated as a comment.
    """
    out: list[str] = []
    i, length = 0, len(text)
    in_string = False
    while i < length:
        ch = text[i]
        if in_string:
            out.append(ch)
            if ch == "\\" and i + 1 < length:
                out.append(text[i + 1])
                i += 2
                continue
            if ch == '"':
                in_string = False
            i += 1
            continue
        if ch == '"':
            in_string = True
            out.append(ch)
            i += 1
            continue
        if ch == "/" and i + 1 < length and text[i + 1] == "/":
            end = text.find("\n", i)
            i = length if end < 0 else end
            continue
        if ch == "/" and i + 1 < length and text[i + 1] == "*":
            end = text.find("*/", i + 2)
            i = length if end < 0 else end + 2
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def check(read: Callable[[str], str | None], list_src: Callable[[], list[str]]) -> list[str]:
    """Return the invariant failures; empty means every mirror agrees."""
    declared: set[str] = set()
    for path in list_src():
        text = read(path) or ""
        for block in ACTION_ATTR.findall(text):
            match = ATTR_NAME.search(block)
            if match:
                declared.add(match.group(1))

    expected_text = read(EXPECTED_PATH)
    count_text = read(COUNT_PATH)
    parity_text = read(PARITY_PATH)
    dump_text = read(DUMP_PATH)
    missing = [
        path
        for path, text in (
            (EXPECTED_PATH, expected_text),
            (COUNT_PATH, count_text),
            (PARITY_PATH, parity_text),
            (DUMP_PATH, dump_text),
        )
        if text is None or not text.strip()
    ]
    if missing:
        raise ValueError(f"a mirror file is missing or empty: {', '.join(missing)}")

    match = EXPECTED_DECL.search(expected_text)
    if not match:
        raise ValueError(f"cannot parse EXPECTED in {EXPECTED_PATH}")
    length_literal, body = int(match.group(1)), match.group(2)
    expected = QUOTED.findall(body)

    api_counts = [int(value) for value in API_COUNT.findall(count_text)]
    if not api_counts:
        raise ValueError(f"cannot parse the registry.len() assertion in {COUNT_PATH}")

    parity_clean = strip_comments(parity_text)
    samples = SAMPLE.findall(parity_clean)
    samples += [name for name in SAMPLE_NAME_FIELD.findall(parity_clean) if ACTION_SHAPE.match(name)]

    errors: list[str] = []

    def duplicates(label: str, values: list[str]) -> None:
        seen: set[str] = set()
        dupes: set[str] = set()
        for value in values:
            if value in seen:
                dupes.add(value)
            seen.add(value)
        if dupes:
            errors.append(f"{label}: duplicate entries {sorted(dupes)}")

    duplicates("EXPECTED", expected)
    expected_set, sample_set = set(expected), set(samples)

    if length_literal != len(expected):
        errors.append(f"EXPECTED length literal is {length_literal}, the list has {len(expected)}")
    if len(expected_set) != len(expected):
        errors.append(f"EXPECTED repeats a name: {len(expected) - len(expected_set)} duplicate(s)")
    if any(value != len(expected) for value in api_counts):
        errors.append(
            f"{COUNT_PATH} asserts registry.len() as {api_counts}, EXPECTED has {len(expected)}"
            " (bump every count literal when a lane adds an action)"
        )

    ie = INTERNAL_EXTERNAL.search(expected_text)
    if ie:
        internal, external = int(ie.group(1)), int(ie.group(2))
        if internal + external != len(expected):
            errors.append(
                f"EXPECTED count assertion ({internal} internal + {external} external = "
                f"{internal + external}) disagrees with the {len(expected)} listed names"
            )
    else:
        errors.append(f"{EXPECTED_PATH}: no `assert_eq!((internal, external), …)` count assertion")

    missing_samples = sorted(expected_set - sample_set)
    unknown_samples = sorted(sample_set - expected_set)
    if missing_samples:
        errors.append(
            f"parity samples missing {len(missing_samples)}: {missing_samples[:8]}"
            f" (add one to samples() in {PARITY_PATH})"
        )
    if unknown_samples:
        errors.append(
            f"parity samples name {len(unknown_samples)} actions not in EXPECTED: {unknown_samples[:8]}"
        )

    undeclared_in_expected = sorted(declared - expected_set)
    if undeclared_in_expected:
        errors.append(
            f"#[crate::action] declared but absent from EXPECTED: {undeclared_in_expected[:8]}"
        )

    try:
        doc = json.loads(dump_text)
    except ValueError as exc:
        raise ValueError(f"{DUMP_PATH}: unreadable JSON: {exc}") from exc
    if not isinstance(doc, dict) or not isinstance(doc.get("actions"), list):
        raise ValueError(f"{DUMP_PATH}: expected an object with an actions array")
    rows = doc["actions"]
    names = [row for row in rows if isinstance(row, str)]
    if len(names) != len(rows):
        raise ValueError(f"{DUMP_PATH}: non-string rows in actions")
    if set(names) != expected_set:
        diff = sorted(expected_set.symmetric_difference(set(names)))
        errors.append(f"{DUMP_PATH} disagrees with EXPECTED on {len(diff)}: {diff[:8]}")
    return errors


def check_paths(root: Path) -> tuple[list[str], int]:
    """Check a plain directory (used by --self-test and by fixtures)."""
    def read(path: str) -> str | None:
        target = root / path
        return target.read_text(encoding="utf-8") if target.is_file() else None

    def list_src() -> list[str]:
        base = root / SRC_PREFIX
        return sorted(str(p.relative_to(root)) for p in base.rglob("*.rs")) if base.is_dir() else []

    errors = check(read, list_src)
    names = _expected_names(read)
    return errors, len(names)


def _expected_names(read: Callable[[str], str | None]) -> list[str]:
    text = read(EXPECTED_PATH) or ""
    match = EXPECTED_DECL.search(text)
    return QUOTED.findall(match.group(2)) if match else []


def write_fixture(root: Path, *, api_count: int, samples: list[str]) -> None:
    """A minimal consistent tree with the given red injected."""
    names = ["a.one", "b.two"]
    (root / "crates/actions/tests").mkdir(parents=True, exist_ok=True)
    (root / "crates/actions/src").mkdir(parents=True, exist_ok=True)
    (root / "crates/api/src").mkdir(parents=True, exist_ok=True)
    (root / "docs/design/data").mkdir(parents=True, exist_ok=True)
    attrs = "\n".join(
        f'#[crate::action(name = "{name}", version = 1)]\nasync fn f{i}() {{}}'
        for i, name in enumerate(names)
    )
    (root / "crates/actions/src/probe.rs").write_text(attrs + "\n", encoding="utf-8")
    (root / EXPECTED_PATH).write_text(
        "const EXPECTED: [&str; 2] = [\n"
        + "".join(f'    "{name}",\n' for name in names)
        + "];\n"
        + "fn t() { assert_eq!((internal, external), (1, 1)); }\n",
        encoding="utf-8",
    )
    (root / COUNT_PATH).write_text(
        f'fn t() {{ assert_eq!(registry.len(), {api_count}, "the live registry"); }}\n',
        encoding="utf-8",
    )
    (root / PARITY_PATH).write_text(
        "fn samples() { vec![\n"
        + "".join(f'    plain("{name}", json!({{}}), None),\n' for name in samples)
        + "]; }\n",
        encoding="utf-8",
    )
    (root / DUMP_PATH).write_text(json.dumps({"version": 1, "actions": names}), encoding="utf-8")


def self_test(quiet: bool = False) -> int:
    import tempfile

    cases = [
        ("clean", dict(api_count=2, samples=["a.one", "b.two"]), [], None),
        ("api-count", dict(api_count=1, samples=["a.one", "b.two"]), ["asserts registry.len()"], None),
        ("parity", dict(api_count=2, samples=["a.one"]), ["b.two"], None),
        ("commented-sample", dict(api_count=2, samples=["a.one", "b.two"]), ["b.two"], "comment"),
        ("dump-missing", dict(api_count=2, samples=["a.one", "b.two"]), ["missing or empty"], "drop"),
        ("dump-not-object", dict(api_count=2, samples=["a.one", "b.two"]), ["actions array"], "shape"),
        ("dump-bad-json", dict(api_count=2, samples=["a.one", "b.two"]), ["unreadable JSON"], "badjson"),
        ("api-two-literals", dict(api_count=2, samples=["a.one", "b.two"]), ["[2, 635]"], "multi"),
    ]
    failed = 0
    with tempfile.TemporaryDirectory() as tmp:
        for name, kwargs, needles, mutate in cases:
            root = Path(tmp) / name
            write_fixture(root, **kwargs)
            parity = root / PARITY_PATH
            if mutate == "comment":
                parity.write_text(
                    parity.read_text(encoding="utf-8").replace(
                        '    plain("b.two"', '    // plain("b.two"'
                    ),
                    encoding="utf-8",
                )
            elif mutate == "drop":
                (root / DUMP_PATH).unlink()
            elif mutate == "shape":
                (root / DUMP_PATH).write_text("[1, 2, 3]", encoding="utf-8")
            elif mutate == "badjson":
                (root / DUMP_PATH).write_text("{not json", encoding="utf-8")
            elif mutate == "multi":
                api = root / COUNT_PATH
                api.write_text(
                    api.read_text(encoding="utf-8")
                    + 'fn u() { assert_eq!(registry.len(), 635, "stale"); }\n',
                    encoding="utf-8",
                )
            try:
                errors, _ = check_paths(root)
            except ValueError as exc:  # unreadable input is an expected failure in these cases
                errors = [str(exc)]
            if needles:
                ok = bool(errors) and all(any(needle in e for e in errors) for needle in needles)
            else:
                ok = not errors
            if not quiet:
                print(f"self-test {name}: {'PASS' if ok else 'FAIL'}" + ("" if ok else f" {errors}"))
            if not ok:
                failed += 1
                if quiet:
                    print(f"self-test {name}: FAIL {errors}")
    return 1 if failed else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default=".", help="git repository to read")
    parser.add_argument("--rev", default="HEAD", help="revision to check")
    parser.add_argument("--quiet", action="store_true")
    parser.add_argument("--self-test", action="store_true", help="run the fixture replay and exit")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test(args.quiet)

    def read(path: str) -> str | None:
        return show(args.repo, args.rev, path)

    def list_src() -> list[str]:
        out = git(args.repo, "ls-tree", "-r", "--name-only", args.rev, "--", SRC_PREFIX)
        if out.returncode != 0:
            raise ValueError(f"cannot list {args.rev}: {out.stderr.strip()}")
        return [p for p in out.stdout.splitlines() if p.endswith(".rs")]

    try:
        errors = check(read, list_src)
        names = _expected_names(read)
    except (OSError, ValueError) as exc:
        print(f"check-registry-invariants: unreadable input: {exc}", file=sys.stderr)
        return 2

    if errors:
        for error in errors:
            print(f"FAIL {error}")
        return 1
    if not args.quiet:
        print(
            f"registry invariants at {args.rev}: {len(names)} actions consistent across "
            "EXPECTED, the api count, the parity samples and the actions dump"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
