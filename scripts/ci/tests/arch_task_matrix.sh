#!/usr/bin/env bash
# Scenario harness for conveyor#4553 — the `development` project type's seed entry declares
# `architecture_task` with the standard lane-flow matrix row, so the 28 archived ARCH
# work-package cards on `development` projects can be unarchived (archive → intake) and moved
# through Active to Done instead of being refused `409 card-move-not-allowed`
# (`the matrix has no entry for card type architecture_task`).
#
# @verify=MATRIX.1 development declares architecture_task with the it project type's standard lane flow
# @verify=MATRIX.2 the development architecture_task matrix permits the restore and Done path
# @verify=MATRIX.3 the seed change is confined to the development project type
#
# Reads committed files only: no network, no clock, no database, no cargo compile, no live row.
#
# Usage: bash scripts/ci/tests/arch_task_matrix.sh [MATRIX.1|MATRIX.2|MATRIX.3|all]
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

only="${1:-all}"
case "$only" in
  all | MATRIX.1 | MATRIX.2 | MATRIX.3) ;;
  *)
    echo "arch_task_matrix.sh: unknown argument: $only (want MATRIX.1..MATRIX.3 or all)" >&2
    exit 2
    ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import json
import sys
from pathlib import Path

ONLY = sys.argv[1]
LANES = ("intake", "active", "waiting", "done", "archive")
STANDARD = {
    "intake": ["active", "archive"],
    "active": ["waiting", "done", "archive"],
    "waiting": ["active", "archive"],
    "done": ["archive"],
    "archive": ["intake"],
}
# The development project type's card-type set: its process-start types plus architecture_task.
EXPECTED_DEVELOPMENT_CARD_TYPES = {
    "project_start_request_analysis": ("design", True),
    "delivery": ("implement", False),
    "development_bug_fix": ("implement", False),
    "development_chore": ("implement", False),
    "development_feature_new": ("implement", False),
    "development_feature_update": ("implement", False),
    "development_iac_security_patch": ("implement", False),
    "development_poc": ("implement", False),
    "development_security_patch": ("implement", False),
    "development_source_security_patch": ("implement", False),
    "architecture_task": ("design", False),
}


def fail(message: str) -> None:
    print(f"FAIL: {message}", file=sys.stderr)
    raise SystemExit(1)


def require(condition: bool, message: str) -> None:
    if not condition:
        fail(message)


def load() -> dict:
    path = Path.cwd() / "seed" / "catalogue.json"
    require(path.is_file(), f"{path} is absent")
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        fail(f"seed/catalogue.json does not parse: {error}")


def project_types(doc: dict) -> dict[str, dict]:
    rows = {
        entry["code"]: entry
        for entry in doc.get("entries", [])
        if entry.get("kind") == "project_type"
    }
    require(bool(rows), "seed/catalogue.json carries no project_type entries")
    return rows


def check_matrix_1(doc: dict) -> None:
    entries = project_types(doc)
    require("development" in entries, "project_type/development is absent from the seed")
    require("it" in entries, "project_type/it is absent from the seed")
    dev = entries["development"].get("meta", {})
    it = entries["it"].get("meta", {})

    declared = [
        c
        for c in dev.get("card_types", [])
        if isinstance(c, dict) and c.get("code") == "architecture_task"
    ]
    require(
        len(declared) == 1,
        "development.meta.card_types does not declare architecture_task exactly once",
    )
    entry = declared[0]
    require(
        entry.get("phase") == "design",
        f"architecture_task phase is {entry.get('phase')!r}, expected 'design'",
    )
    require(
        entry.get("phase") in dev.get("phases", []),
        f"architecture_task phase {entry.get('phase')!r} is not in development.meta.phases",
    )
    require(
        entry.get("is_entry") is False,
        f"architecture_task is_entry is {entry.get('is_entry')!r}, expected false",
    )

    matrix = dev.get("matrix") or {}
    row = matrix.get("architecture_task")
    require(isinstance(row, dict), "development.meta.matrix has no architecture_task row")
    require(
        row == STANDARD,
        f"development.meta.matrix.architecture_task does not match the standard lane flow: {row}",
    )
    it_row = (it.get("matrix") or {}).get("architecture_task")
    require(
        it_row == STANDARD,
        f"the it project type's architecture_task row is not the standard lane flow: {it_row}",
    )
    require(
        row == it_row,
        "development.meta.matrix.architecture_task differs from the it entry's row",
    )
    print("ok: MATRIX.1 development declares architecture_task with the standard lane flow")


def check_matrix_2(doc: dict) -> None:
    entries = project_types(doc)
    dev = entries.get("development", {}).get("meta", {})
    row = (dev.get("matrix") or {}).get("architecture_task")
    require(isinstance(row, dict), "development.meta.matrix has no architecture_task row")

    require(
        set(row.keys()) == set(LANES),
        f"architecture_task row from-kinds {sorted(row)} != the five lane kinds",
    )
    for source, destinations in row.items():
        require(source in LANES, f"unknown from-kind {source!r}")
        require(
            isinstance(destinations, list) and destinations,
            f"architecture_task row for {source!r} has no destinations",
        )
        for destination in destinations:
            require(
                destination in LANES,
                f"unknown destination {destination!r} from {source!r}",
            )

    # cards.unarchive restores archive -> intake; cards.move to Done goes intake -> active -> done.
    for source, destination in (
        ("archive", "intake"),
        ("intake", "active"),
        ("active", "done"),
        ("done", "archive"),
        ("waiting", "active"),
    ):
        require(
            destination in row.get(source, []),
            f"architecture_task matrix does not allow {source} -> {destination}",
        )
    print("ok: MATRIX.2 development architecture_task matrix permits the restore and Done path")


def check_matrix_3(doc: dict) -> None:
    entries = project_types(doc)
    arch_card_types = sorted(
        code
        for code, entry in entries.items()
        if any(
            isinstance(c, dict) and c.get("code") == "architecture_task"
            for c in (entry.get("meta") or {}).get("card_types", [])
        )
    )
    arch_matrix = sorted(
        code
        for code, entry in entries.items()
        if "architecture_task" in ((entry.get("meta") or {}).get("matrix") or {})
    )
    require(
        arch_card_types == ["development", "it"],
        f"project types declaring architecture_task in card_types: {arch_card_types}",
    )
    require(
        arch_matrix == ["development", "it"],
        f"project types carrying an architecture_task matrix row: {arch_matrix}",
    )

    dev = entries["development"].get("meta", {})
    declared = {
        c.get("code"): (c.get("phase"), c.get("is_entry"))
        for c in dev.get("card_types", [])
        if isinstance(c, dict)
    }
    require(
        declared == EXPECTED_DEVELOPMENT_CARD_TYPES,
        f"development.meta.card_types changed beyond the architecture_task addition: {declared}",
    )
    matrix = dev.get("matrix") or {}
    require(
        sorted(matrix.keys()) == sorted(EXPECTED_DEVELOPMENT_CARD_TYPES),
        f"development.meta.matrix keys do not match its declared card types: {sorted(matrix)}",
    )
    for code, row in matrix.items():
        require(
            row == STANDARD,
            f"development.meta.matrix.{code} is not the standard lane flow: {row}",
        )

    top_card_types = {
        c.get("code")
        for c in doc.get("card_types", [])
        if isinstance(c, dict)
    }
    require(
        "architecture_task" in top_card_types,
        "the top-level card_types seed has no architecture_task definition",
    )
    print("ok: MATRIX.3 the seed change is confined to the development project type")


CHECKS = {
    "MATRIX.1": check_matrix_1,
    "MATRIX.2": check_matrix_2,
    "MATRIX.3": check_matrix_3,
}

doc = load()
selected = list(CHECKS) if ONLY == "all" else [ONLY]
for name in selected:
    CHECKS[name](doc)
if ONLY == "all":
    print("arch_task_matrix: OK")
PY
