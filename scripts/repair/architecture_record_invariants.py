#!/usr/bin/env python3
"""Repair the architecture record's P4 defects through the record transport.

Reads an architecture pack (the `design-pack-live` snapshot), plans the two repairs that have an
action, and — with `--apply` — performs each write through `scripts/programme-record.py` with a
read-back and an evidence file:

  - an approved artefact with no `artifact_type_id` gets the standard type its title names;
  - an approved artefact sitting on a superseded contract is re-pointed to the project's live
    contract of the same kind and phase, when one exists.

A review-gated (G/H) evidenced cell with no compliance review is reported, not written: the new
snapshot predicate stops counting it, and a review is a person's judgement. A superseded contract
with no successor is repaired by the 0134 migration's `terminal_reason` backfill.

Dry-run by default: prints the exact commands. `--apply` runs them in order and stops at the first
refusal, naming the resumed point. The transport is the deployed engine; the caller supplies
CONVEYOR_SSH_KEY, CONVEYOR_HOST and TENANT (see scripts/programme-record.py).

Run: python3 scripts/repair/architecture_record_invariants.py --pack /tmp/architecture.json
     python3 scripts/repair/architecture_record_invariants.py --pack ... --apply
     python3 scripts/repair/architecture_record_invariants.py --self-test
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

# The title prefix the legacy untyped rows carry, and the standard key it names. The titles are
# the only discriminator: the standard has one mandatory set per phase/plateau, not one type.
TITLE_TYPES = (
    ("driver / goal / objective catalog", "driver_goal_objective"),
    ("driver/goal/objective catalog", "driver_goal_objective"),
    ("driver, goal and objective catalogue", "driver_goal_objective"),
    ("requirements catalog", "requirements_catalog"),
    ("requirements catalogue", "requirements_catalog"),
    ("stakeholder map", "stakeholder_map"),
    ("data entity / data component catalog", "data_entity_catalog"),
    ("data entity/data component catalog", "data_entity_catalog"),
    ("data entity catalogue", "data_entity_catalog"),
    ("technology standards catalog", "technology_standards"),
    ("technology standards catalogue", "technology_standards"),
)


def type_key_for(title: str) -> str | None:
    lowered = (title or "").strip().lower()
    for prefix, key in TITLE_TYPES:
        if lowered.startswith(prefix):
            return key
    return None


def plan(pack: dict) -> tuple[list[dict], list[str]]:
    """The writes the record needs, and the rows that need a human decision."""
    standard = pack.get("standard") or []
    type_by_key = {}
    for row in standard:
        key = row.get("key")
        if key and key not in type_by_key:
            type_by_key[key] = row.get("id")
    contracts = pack.get("contracts") or []
    contract_by_id = {row.get("id"): row for row in contracts}
    live_by_project_kind_phase = {}
    for row in contracts:
        if row.get("status") != "live":
            continue
        live_by_project_kind_phase[
            (row.get("project_id"), row.get("kind"), row.get("phase_code"))
        ] = row.get("id")

    writes: list[dict] = []
    problems: list[str] = []
    for artefact in pack.get("artifacts") or []:
        if artefact.get("status") != "approved":
            continue
        current = contract_by_id.get(artefact.get("contract_id"))
        changes: dict = {}
        why: list[str] = []
        if artefact.get("artifact_type_id") is None:
            key = type_key_for(artefact.get("title") or "")
            if key is None or type_by_key.get(key) is None:
                problems.append(
                    f"{artefact.get('id')}: no standard type for title "
                    f"{artefact.get('title')!r}"
                )
            else:
                changes["artifact_type_id"] = type_by_key[key]
                why.append(f"type {key}")
        if current is not None and current.get("status") == "superseded":
            live = live_by_project_kind_phase.get(
                (artefact.get("project_id"), current.get("kind"), current.get("phase_code"))
            )
            if live is None:
                problems.append(
                    f"{artefact.get('id')}: on a superseded {current.get('kind')} "
                    f"({current.get('id')}) with no live same-kind contract"
                )
            elif live != artefact.get("contract_id"):
                changes["contract_id"] = live
                why.append("re-pointed to the project's live contract")
        if changes:
            # One update per artefact: two updates would share the same If-Match version and the
            # second would be refused as stale.
            writes.append(
                {
                    "id": artefact["id"],
                    "version": artefact.get("version"),
                    "fields": changes,
                    "why": "; ".join(why),
                }
            )
    reviews = [
        (project.get("project"), phase.get("phase"))
        for project in pack.get("phase_progress") or []
        for phase in project.get("phases") or []
        if phase.get("phase") in ("g", "h")
        and phase.get("state") == "evidenced"
        and phase.get("compliance") is None
    ]
    for project, phase in reviews:
        problems.append(
            f"{project} {phase}: evidenced with no compliance review; the snapshot now "
            f"demotes it — a review is a person's act"
        )
    return writes, problems


def command(entry: dict, evidence: Path) -> list[str]:
    return [
        sys.executable,
        "scripts/programme-record.py",
        "--action",
        "architecture.artifacts_update",
        "--input",
        json.dumps({"id": entry["id"], **entry["fields"]}),
        "--read-action",
        "architecture.artifacts_get",
        "--read-input",
        json.dumps({"id": entry["id"]}),
        "--if-match",
        str(entry["version"]),
        "--evidence",
        str(evidence),
    ]


def self_test() -> int:
    pack = {
        "standard": [
            {"id": "type-a", "key": "driver_goal_objective", "phase_code": "a", "plateau": "psa"},
            {"id": "type-c", "key": "data_entity_catalog", "phase_code": "c", "plateau": "hld"},
        ],
        "contracts": [
            {"id": "c-old", "project_id": "p1", "kind": "statement_of_architecture_work",
             "phase_code": "a", "status": "superseded"},
            {"id": "c-live", "project_id": "p1", "kind": "statement_of_architecture_work",
             "phase_code": "a", "status": "live"},
            {"id": "c-other", "project_id": "p2", "kind": "statement_of_architecture_work",
             "phase_code": "a", "status": "superseded"},
        ],
        "artifacts": [
            {"id": "a1", "version": 3, "status": "approved", "artifact_type_id": None,
             "title": "Driver / Goal / Objective Catalog — P0", "contract_id": None,
             "project_id": "p1"},
            {"id": "a2", "version": 2, "status": "approved", "artifact_type_id": "type-a",
             "title": "Requirements Catalog — P0", "contract_id": "c-old", "project_id": "p1"},
            {"id": "a3", "version": 1, "status": "approved", "artifact_type_id": "type-a",
             "title": "Requirements Catalog — P2", "contract_id": "c-other", "project_id": "p2"},
        ],
        "phase_progress": [
            {"project": "p1", "phases": [{"phase": "g", "state": "evidenced",
                                          "compliance": None}]},
        ],
    }
    writes, problems = plan(pack)
    fields = sorted(field for entry in writes for field in entry["fields"])
    ok = (
        fields == ["artifact_type_id", "contract_id"]
        and len(writes) == 2
        and any("a3" in problem and "no live" in problem for problem in problems)
        and any("p1 g" in problem for problem in problems)
    )
    print(f"self-test: {'ok' if ok else 'FAIL'} (writes={fields}, problems={len(problems)})")
    return 0 if ok else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pack", help="the architecture pack JSON")
    parser.add_argument("--apply", action="store_true", help="perform the writes")
    parser.add_argument("--evidence", default="docs/evidence/architecture/2026-12-05-invariants")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.pack:
        parser.error("--pack is required (or --self-test)")
    pack = json.load(open(args.pack))
    writes, problems = plan(pack)
    for problem in problems:
        print(f"report: {problem}")
    print(f"plan: {len(writes)} write(s), {len(problems)} report(s)")
    evidence = Path(args.evidence)
    for entry in writes:
        cmd = command(entry, evidence / entry["id"])
        print(" ".join(cmd))
        if not args.apply:
            continue
        (evidence / entry["id"]).mkdir(parents=True, exist_ok=True)
        result = subprocess.run(cmd, check=False)
        if result.returncode != 0:
            print(f"stopped at {entry['id']} ({entry['field']}); resume from this line",
                  file=sys.stderr)
            return result.returncode
    if args.apply and writes:
        print("applied; re-run the invariant script's supersession check on a fresh pack")
    return 0


if __name__ == "__main__":
    sys.exit(main())
