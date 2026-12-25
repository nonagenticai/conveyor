#!/usr/bin/env python3
"""Check that every migration file's description matches the embedded ledger.

`sqlx::migrate!` renders a migration's filename as its description: the four-digit version is
stripped, the rest of the stem replaces `_` with a space. The ledger in
`crates/store/src/migrate.rs::tests::embedded_migrations_are_exactly_the_s0_set` is a second copy
of that list. A hand-written description that differs in case or spelling is a red test in a
shard, far from the migration that caused it. This checker makes the mismatch a one-second local
failure and `scripts/ci/gate-affected.sh` runs it before every push.

R09 (#1979) adds the second half: the typed evidence ledger's five tables must be named in
`scripts/grants-runtime.sql`, because the migrator re-applies that file and a table it does not
name (or the schema-wide GRANT does not cover) is invisible to `conveyor_runtime`.

    python3 scripts/check-migration-ledger.py --check
    python3 scripts/check-migration-ledger.py --self-test
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEDGER = ROOT / "crates" / "store" / "src" / "migrate.rs"
MIGRATIONS = ROOT / "migrations"
GRANTS = ROOT / "scripts" / "grants-runtime.sql"
LEDGER_FN = "fn embedded_migrations_are_exactly_the_s0_set()"
ENTRY = re.compile(r'\(\s*(\d+),\s*"([^"]+)"\.to_owned\(\)\s*\)')

# R09.3: the five tables 0167_blog_evidence.sql creates.
BLOG_EVIDENCE_TABLES = (
    "blog_claim",
    "blog_artefact",
    "blog_open_question",
    "blog_article_evidence",
    "blog_review",
)


def ledger_entries(text: str) -> list[tuple[int, str]]:
    """The hard-coded `(version, description)` rows inside the ledger test."""
    start = text.index(LEDGER_FN)
    block = text[start:]
    start_vec = block.index("vec![")
    block = block[start_vec : block.index("],", start_vec)]
    return [(int(version), description) for version, description in ENTRY.findall(block)]


def migration_files(directory: Path) -> dict[int, str]:
    """The description `sqlx` derives from each `NNNN_*.sql` filename."""
    files: dict[int, str] = {}
    for path in sorted(directory.glob("[0-9][0-9][0-9][0-9]_*.sql")):
        files[int(path.name[:4])] = path.stem[5:].replace("_", " ")
    return files


def compare(
    entries: list[tuple[int, str]], files: dict[int, str]
) -> list[str]:
    """Return one failure per missing, duplicate or differently-described migration."""
    failures: list[str] = []
    seen: set[int] = set()
    for version, description in entries:
        if version in seen:
            failures.append(f"{version:04d}: the ledger repeats the version")
            continue
        seen.add(version)
        if version not in files:
            failures.append(f"{version:04d}: the ledger names no migration file ({description!r})")
        elif files[version] != description:
            failures.append(
                f"{version:04d}: the ledger says {description!r}, "
                f"the filename says {files[version]!r}"
            )
    for version in sorted(set(files) - seen):
        failures.append(f"{version:04d}: the migration file is missing from the ledger")
    return failures


def grant_failures(text: str) -> list[str]:
    """Return one failure per typed-evidence table the runtime grants do not name."""
    return [
        f"scripts/grants-runtime.sql does not name {table}"
        for table in BLOG_EVIDENCE_TABLES
        if table not in text
    ]


def self_test() -> int:
    cases = [
        ("matching", [(1, "platform")], {1: "platform"}, 0),
        ("mismatch", [(1, "platform")], {1: "domain"}, 1),
        ("missing file", [(1, "platform")], {}, 1),
        ("missing ledger", [], {1: "platform"}, 1),
        (
            "duplicate",
            [(1, "platform"), (1, "platform")],
            {1: "platform"},
            1,
        ),
    ]
    for name, entries, files, expected in cases:
        got = 1 if compare(entries, files) else 0
        assert got == expected, f"{name}: {compare(entries, files)}"
    sample = (
        'fn embedded_migrations_are_exactly_the_s0_set() {'
        ' assert_eq!(vec![(1, "platform".to_owned())], "x"); }'
    )
    assert ledger_entries(sample) == [(1, "platform")], "the ledger parser drifted"
    assert grant_failures(", ".join(BLOG_EVIDENCE_TABLES)) == [], "the grant parser drifted"
    assert grant_failures("blog_claim") != [], "an unnamed table must be a failure"
    print(f"check-migration-ledger: self-test OK ({len(cases) + 3} checks)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare the repository")
    parser.add_argument("--self-test", action="store_true", help="run the fixture matrix")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.check:
        parser.error("one of --check or --self-test is required")

    entries = ledger_entries(LEDGER.read_text(encoding="utf-8"))
    files = migration_files(MIGRATIONS)
    failures = compare(entries, files)
    failures += grant_failures(GRANTS.read_text(encoding="utf-8"))
    for failure in failures:
        print(f"FAIL: {failure}")
    if failures:
        print(
            f"check-migration-ledger: {len(failures)} mismatch(es); fix the ledger or the filename",
            file=sys.stderr,
        )
        return 1
    print(f"check-migration-ledger: {len(files)} migrations match the ledger")
    print(
        "check-migration-ledger: the five blog evidence tables are named in the runtime grants"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
