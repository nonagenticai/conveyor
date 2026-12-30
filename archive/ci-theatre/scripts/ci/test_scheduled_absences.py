#!/usr/bin/env python3
"""Tests for the scheduled-absence rule in `scripts/generate-standards.py` (#1492).

The standard's scope (`scope.through_tranche`) keeps a project's artefacts `scheduled` rather
than `due`; before this unit the row carried no date, so the 20 scheduled TOGAF absences were
invisible to every finding rule. This file carries the unit's three scenario ids:

* `sched-absence.1` — the classification: a project above the declared tranche scope is
  `scheduled` and one inside it is `due`; the record-level split (41 due + 20 scheduled) is the
  unit's DoD evidence, run against the regenerated pack.
* `sched-absence.2` — every scheduled artefact carries `scheduled_for`, the ISO review date of
  its tranche.
* `sched-absence.3` — generation refuses a scheduled artefact that names no date, and the
  generator's own `--self-test` covers both the refusal and the dated path.

Standalone: no database, no network, no Rust build. Each case prints one PASS line; the
process exits 0 only when every case passed.
"""

from __future__ import annotations

import importlib.util
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "generate-standards.py"

CASES: list = []


def case(fn):
    CASES.append(fn)
    return fn


def generator():
    spec = importlib.util.spec_from_file_location("generate_standards", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def tranche_snapshot() -> dict:
    return {
        "msp": {
            "tranches": [
                {"id": "t1", "number": 1, "review_at": "2026-11-21T19:51:16+00:00"},
                {"id": "t9", "number": 9, "review_at": "2026-11-30T00:00:00+00:00"},
                {"id": "t13", "number": 13, "review_at": "2026-12-03T00:00:00+00:00"},
            ]
        }
    }


@case
def scheduled_project_is_past_the_scope() -> None:
    # sched-absence.1: a project above the declared tranche is scheduled; inside it is due.
    gen = generator()
    above = {"kind": "project", "id": "p", "key": "T99", "meta": {"tranche": 9}}
    inside = {"kind": "project", "id": "p", "key": "T1", "meta": {"tranche": 1}}
    assert gen.due_state(above, 8) == "scheduled"
    assert gen.due_state(inside, 8) == "due"
    assert gen.due_state({"kind": "programme"}, 8) == "due"


@case
def scheduled_artefact_names_its_tranche_review_date() -> None:
    # sched-absence.2: the row carries the tranche's review date, not an invented one.
    gen = generator()
    snapshot = tranche_snapshot()
    assert gen.tranche_review_at(snapshot, 9) == "2026-11-30"
    assert gen.tranche_review_at(snapshot, 13) == "2026-12-03"
    assert gen.tranche_review_at(snapshot, 4) is None
    assert gen.tranche_review_at({"msp": {}}, 9) is None
    # A planned tranche recorded before its review date exists still carries its creation
    # date, so its scheduled artefacts stay dated instead of refusing the pack; a non-planned
    # tranche with no date stays refused.
    planned = {"msp": {"tranches": [
        {"id": "t17", "number": 17, "state": "planned",
         "created_at": "2026-12-20T08:11:50+00:00", "review_at": None, "authorised_at": None},
        {"id": "t18", "number": 18, "state": "authorised",
         "created_at": "2026-12-20T08:11:50+00:00", "review_at": None, "authorised_at": None},
    ]}}
    assert gen.tranche_review_at(planned, 17) == "2026-12-20"
    assert gen.tranche_review_at(planned, 18) is None
    gen.check_scheduled_dates([
        {"id": "a", "due_state": "scheduled", "scheduled_for": "2026-11-30"},
        {"id": "b", "due_state": "due", "scheduled_for": None},
    ])


@case
def undated_scheduled_artefact_is_refused() -> None:
    # sched-absence.3: a scheduled artefact with no date fails generation by name.
    gen = generator()
    try:
        gen.check_scheduled_dates([
            {"id": "a", "due_state": "scheduled", "scheduled_for": "2026-11-30"},
            {"id": "std-togaf-waiver-t99", "due_state": "scheduled", "scheduled_for": None},
        ])
    except gen.GenerationError as exc:
        assert "std-togaf-waiver-t99" in str(exc), exc
    else:
        raise AssertionError("an undated scheduled artefact must be refused")


@case
def self_test_covers_the_rule() -> None:
    # The generator's own self-test builds the undated fixture (refused) and the dated one.
    proc = subprocess.run(
        [sys.executable, str(SCRIPT), "--self-test"], capture_output=True, text=True,
    )
    assert proc.returncode == 0, proc.stderr
    assert "self-test case due-set-and-status OK" in proc.stdout, proc.stdout[-400:]


def main() -> int:
    failures = 0
    for fn in CASES:
        try:
            fn()
        except Exception as exc:  # noqa: BLE001 - the runner reports every failure, then exits 1.
            failures += 1
            print(f"FAIL {fn.__name__}: {exc!r}")
        else:
            print(f"PASS {fn.__name__}")
    print(f"{len(CASES)} cases, {failures} failed")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
