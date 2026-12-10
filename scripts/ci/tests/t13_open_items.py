#!/usr/bin/env python3
"""TOOL.6 — every open T13 v1 item is carried by a result or an explicit decision.

@verify=TOOL.6

The T13 toolkit-catalogue closure brief names five open v1 items:

    v1-w4a-5, v1-p111-3, v1-p118-2, v1-w4a-6, v1-u5a-tool-idempotency-publish-1

The durable carrier record is `docs/evidence/v1-conformance-findings.json` (schema
`conveyor-v1-findings/v1`): every finding row either carries a `resolved_by` result — a commit,
the test(s), and the evidence — or a `disposition` naming an explicit decision. #2092 also cites
`docs/evidence/closure-open-items.json`; that file was written on #2088/#2113's lanes and never
merged to `main`, so this check reads the finding ledger that `main` actually carries.

A carrier is valid when:

* result — `resolved_by.commit` is non-empty and `resolved_by.evidence` or `resolved_by.test` is
  non-empty; every test named as `path::name` must point at a file that exists in this tree, so a
  carrier cannot cite a test that was deleted.
* decision — `disposition` is a non-empty string.

An item with no ledger row, or with neither carrier, is uncarried: the check prints it by id and
exits non-zero.

Usage:
    python3 -I scripts/ci/tests/t13_open_items.py --check
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

ITEMS = (
    "v1-w4a-5",
    "v1-p118-2",
    "v1-p111-3",
    "v1-w4a-6",
    "v1-u5a-tool-idempotency-publish-1",
)
SCHEMA = "conveyor-v1-findings/v1"
LEDGER = Path("docs/evidence/v1-conformance-findings.json")


def repo_root() -> Path:
    """The repository root, from this file's location (`scripts/ci/tests/`)."""
    return Path(__file__).resolve().parents[3]


def _nonempty(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def test_paths(test: object) -> list[str]:
    """The file paths named by a `test` field; entries may be `path::name` or `a; b`."""
    if not _nonempty(test):
        return []
    paths: list[str] = []
    for entry in str(test).replace(",", ";").split(";"):
        entry = entry.strip()
        if not entry:
            continue
        path = entry.split("::", 1)[0].strip()
        if path and ("/" in path or path.endswith((".rs", ".py", ".sh"))):
            paths.append(path)
    return paths


def carrier(row: dict, root: Path) -> tuple[str, str] | str:
    """The carrier `(kind, detail)` of one finding row, or a reason string when uncarried."""
    resolved = row.get("resolved_by")
    reasons: list[str] = []

    if isinstance(resolved, dict):
        commit = resolved.get("commit")
        evidence = resolved.get("evidence")
        test = resolved.get("test")
        if _nonempty(commit) and (_nonempty(evidence) or _nonempty(test)):
            missing = [path for path in test_paths(test) if not (root / path).is_file()]
            if not missing:
                detail = str(commit).strip()
                named = test_paths(test)
                if named:
                    detail = f"{detail} {named[0]}"
                return ("result", detail)
            reasons.append(f"cited test file(s) missing: {', '.join(missing)}")
        else:
            reasons.append("resolved_by lacks a commit or evidence/test")
    elif resolved is not None:
        reasons.append("resolved_by is not an object")

    disposition = row.get("disposition")
    if _nonempty(disposition):
        return ("decision", str(disposition).strip())

    if not reasons:
        reasons.append("no resolved_by result and no disposition decision")
    return "; ".join(reasons)


def check(root: Path) -> int:
    ledger_path = root / LEDGER
    try:
        ledger = json.loads(ledger_path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        print(f"UNCARRIED ledger: {LEDGER} is missing", file=sys.stderr)
        return 1
    except json.JSONDecodeError as error:
        print(f"UNCARRIED ledger: {LEDGER} is not JSON: {error}", file=sys.stderr)
        return 1

    if ledger.get("schema") != SCHEMA:
        print(
            f"UNCARRIED ledger: {LEDGER} schema is {ledger.get('schema')!r}, expected {SCHEMA!r}",
            file=sys.stderr,
        )
        return 1

    rows = {row.get("id"): row for row in ledger.get("findings", []) if isinstance(row, dict)}

    failures: list[str] = []
    print(f"TOOL.6 open-item ledger — {len(ITEMS)} items from the T13 brief")
    for item in ITEMS:
        row = rows.get(item)
        if row is None:
            failures.append(f"{item}: no ledger row in {LEDGER}")
            print(f"  {item:<38} UNCARRIED  no ledger row")
            continue
        outcome = carrier(row, root)
        if isinstance(outcome, str):
            failures.append(f"{item}: {outcome}")
            print(f"  {item:<38} UNCARRIED  {outcome}")
        else:
            kind, detail = outcome
            print(f"  {item:<38} {kind:<8}  {detail}")

    if failures:
        print("\nuncarried open items:", file=sys.stderr)
        for failure in failures:
            print(f"  {failure}", file=sys.stderr)
        return 1

    print("\nevery open v1 item carries a result or a decision")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="fail (exit 1) when a named item has no result or decision carrier",
    )
    args = parser.parse_args(argv)
    if not args.check:
        parser.error("--check is required: this script is the TOOL.6 acceptance gate")
    return check(repo_root())


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
