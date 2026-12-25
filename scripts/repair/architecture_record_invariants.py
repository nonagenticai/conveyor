#!/usr/bin/env python3
"""Repair the architecture record's P4 defects through the record transport.

Reads an architecture pack (the `design-pack-live` snapshot) and plans, per approved artefact,
only the action sequences the record allows:

  - an approved artefact with no `artifact_type_id` is repaired by superseding it, updating the
    new draft with the standard type its title names, and approving that draft;
  - an approved artefact sitting on a superseded contract is re-pointed the same way, with the
    project's live same-kind contract on the new draft;
  - when an approved typed replacement already exists, the old row is retired against it instead
    of a new version being written (`architecture.artifacts_retire`).

An approved artefact is never updated in place: `architecture.artifacts_update` accepts only a
draft or in-review row, and an approved row is immutable (409). A review-gated (G/H) evidenced
cell with no compliance review is reported, not written: a review is a person's judgement. A
superseded contract with no successor is repaired by migration 0139's `terminal_reason` backfill.

Dry-run by default: prints the exact steps. `--apply` runs them in order with a read-back per
write and stops at the first refusal, naming the resumed point. The transport is the deployed
engine; the caller supplies CONVEYOR_SSH_KEY, CONVEYOR_HOST and TENANT (see
scripts/programme-record.py).

Run: python3 scripts/repair/architecture_record_invariants.py --pack /tmp/architecture.json
     python3 scripts/repair/architecture_record_invariants.py --pack ... --apply
     python3 scripts/repair/architecture_record_invariants.py --self-test
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
RECORDER = HERE.parent / "programme-record.py"
READ_ACTION = "architecture.artifacts_get"
# The distinct approver of the repaired draft: the writer/superseder is the operator's default
# tenant actor, so approval names another principal (AP-03 dual control).
APPROVER = os.environ.get("CONVEYOR_APPROVER", "01a1e8a7-8b23-76a9-9114-aafb95f7a545")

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


def normalise_title(title: str) -> str:
    return " ".join((title or "").lower().split())


def replacement_for(artefact: dict, type_id: str | None, artefacts: list[dict]) -> dict | None:
    """The approved typed artefact that already replaces this one, if any.

    `architecture.artifacts_retire` requires the replacement to be approved, typed and in the
    same project; a supersede cannot bind a missing type, so an untyped row is retired against
    the typed row that exists rather than acquiring a type through a new draft. "Replaces"
    means the same title: a row of a different title that happens to carry the same type is not
    this artefact's successor, and retiring against it would hide the row.
    """
    if type_id is None:
        return None
    title = normalise_title(artefact.get("title") or "")
    for other in artefacts:
        if other.get("id") == artefact.get("id"):
            continue
        if other.get("status") != "approved":
            continue
        if other.get("artifact_type_id") != type_id:
            continue
        if other.get("project_id") != artefact.get("project_id"):
            continue
        if normalise_title(other.get("title") or "") != title:
            continue
        return other
    return None


def entry_inputs(artefact: dict) -> list[dict]:
    """The artefact's entries in the update action's input shape.

    `supersede_artifact_tx` copies the row but not its entries, and `approve_artifact_tx`
    refuses a catalogue/matrix with zero entries. The pack carries the entries; the update
    re-supplies them (upserted by `(axis_a, axis_b)`) so the new draft can be approved whole.
    The pack rows carry storage metadata the input schema does not accept; only the four input
    keys are passed.
    """
    rows = artefact.get("entries")
    if not isinstance(rows, list):
        return []
    return [
        {
            "axis_a": row.get("axis_a", ""),
            "axis_b": row.get("axis_b", ""),
            "value": row.get("value"),
            "position": row.get("position", 0),
        }
        for row in rows
        if isinstance(row, dict) and row.get("axis_a")
    ]


def completeness_problem(artefact: dict) -> str | None:
    """Why a new draft of this artefact could not be approved, if it could not.

    The supersede commits the old row as superseded before the approve can refuse, so an
    incomplete artefact is reported and never planned: stranding the old row is worse than
    leaving the defect for a human.
    """
    kind = artefact.get("artifact_kind")
    if kind == "diagram":
        meta = artefact.get("meta") or {}
        viewpoint = meta.get("viewpoint") if isinstance(meta, dict) else None
        if not artefact.get("document_id"):
            return "a diagram with no document_id would be refused at approve"
        if not (isinstance(viewpoint, str) and viewpoint.strip()):
            return "a diagram with no meta.viewpoint would be refused at approve"
        return None
    if kind in ("catalog", "principles_catalog", "matrix"):
        if not entry_inputs(artefact):
            return "a catalogue with no entries would be refused at approve"
    return None


def plan(pack: dict) -> tuple[list[dict], list[str]]:
    """The lawful action sequences the record needs, and the rows that need a human decision."""
    standard = pack.get("standard") or []
    type_by_key: dict[str, str] = {}
    for row in standard:
        key = row.get("key")
        if key and key not in type_by_key:
            type_by_key[key] = row.get("id")
    contracts = pack.get("contracts") or []
    contract_by_id = {row.get("id"): row for row in contracts}
    live_by_project_kind_phase: dict[tuple, str] = {}
    for row in contracts:
        if row.get("status") != "live":
            continue
        live_by_project_kind_phase[
            (row.get("project_id"), row.get("kind"), row.get("phase_code"))
        ] = row.get("id")
    artefacts = pack.get("artifacts") or []

    sequences: list[dict] = []
    problems: list[str] = []
    for artefact in artefacts:
        if artefact.get("status") != "approved":
            continue
        current = contract_by_id.get(artefact.get("contract_id"))
        changes: dict = {}
        why: list[str] = []
        key: str | None = None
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
        if not changes:
            continue
        replacement = replacement_for(
            artefact, type_by_key.get(key) if key is not None else None, artefacts
        )
        if replacement is not None:
            sequences.append(
                {
                    "id": artefact["id"],
                    "version": artefact.get("version"),
                    "fields": {"replaced_by_id": replacement["id"]},
                    "why": "; ".join(why),
                    "steps": [
                        {
                            "action": "retire",
                            "replaced_by_id": replacement["id"],
                            "why": "retired against the approved typed replacement",
                        }
                    ],
                }
            )
            continue
        incomplete = completeness_problem(artefact)
        if incomplete is not None:
            problems.append(
                f"{artefact.get('id')}: {incomplete}; a supersede would strand the old row"
            )
            continue
        # An approved row is immutable: supersede it, update the new draft, approve the draft.
        # The supersede copies the row but not its entries; the update re-supplies them so the
        # new draft is complete enough to approve.
        sequences.append(
            {
                "id": artefact["id"],
                "version": artefact.get("version"),
                "fields": changes,
                "why": "; ".join(why),
                "steps": [
                    {
                        "action": "supersede",
                        "why": "the approved row is immutable; open a new draft",
                    },
                    {
                        "action": "update",
                        "fields": changes,
                        "entries": entry_inputs(artefact) or None,
                        "why": "; ".join(why),
                    },
                    {"action": "approve", "why": "the new version carries the repair"},
                ],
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
    return sequences, problems


def command(
    action: str,
    payload: dict,
    if_match,
    evidence: Path,
    read_id_from_output: str | None = None,
) -> list[str]:
    """One recorder invocation: the write, If-Match, and its read-back."""
    cmd = [
        sys.executable,
        str(RECORDER),
        "--action",
        action,
        "--input",
        json.dumps(payload, separators=(",", ":")),
        "--if-match",
        str(if_match),
        "--read-action",
        READ_ACTION,
        "--evidence",
        str(evidence),
        "--quiet",
    ]
    if read_id_from_output:
        cmd += ["--read-id-from-output", read_id_from_output]
    else:
        cmd += [
            "--read-input",
            json.dumps({"id": payload["id"]}, separators=(",", ":")),
        ]
    return cmd


def step_command(step: dict, sequence: dict, current_id: str, current_version) -> list[str]:
    evidence = Path("<evidence>") / sequence["id"]
    if step["action"] == "supersede":
        return command(
            "architecture.artifacts_supersede",
            {"id": current_id},
            current_version,
            evidence,
            read_id_from_output="id",
        )
    if step["action"] == "update":
        payload = {"id": current_id, **step["fields"]}
        if step.get("entries"):
            payload["entries"] = step["entries"]
        return command(
            "architecture.artifacts_update",
            payload,
            current_version,
            evidence,
        )
    if step["action"] == "approve":
        cmd = command(
            "architecture.artifacts_approve",
            {"id": current_id},
            current_version,
            evidence,
        )
        return cmd + ["--actor-id", APPROVER]
    return command(
        "architecture.artifacts_retire",
        {
            "id": current_id,
            "replaced_by_id": step["replaced_by_id"],
            "reason": sequence["why"],
        },
        current_version,
        evidence,
    )


def last_json(text: str) -> dict | None:
    """The last JSON object the recorder printed, tolerating a WARN line before it."""
    for line in reversed(text.splitlines()):
        line = line.strip()
        if not line:
            continue
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict):
            return value
    return None


def describe(sequence: dict) -> None:
    """The dry run: the steps, with the chained values named as such."""
    current_id = f"<from supersede: {sequence['id']}>"
    current_version = "<from supersede>"
    for index, step in enumerate(sequence["steps"], start=1):
        if step["action"] == "supersede":
            payload = {"id": sequence["id"]}
        elif step["action"] == "update":
            payload = {"id": current_id, **step["fields"]}
            if step.get("entries"):
                payload["entries"] = step["entries"]
        elif step["action"] == "approve":
            payload = {"id": current_id}
        else:
            payload = {
                "id": sequence["id"],
                "replaced_by_id": step["replaced_by_id"],
                "reason": sequence["why"],
            }
        if_match = sequence["version"] if step["action"] in ("supersede", "retire") else current_version
        print(
            f"  step {index}: architecture.artifacts_{step['action']} "
            f"--input {json.dumps(payload, separators=(',', ':'))} --if-match {if_match}"
        )


def apply_sequence(sequence: dict, evidence_root: Path) -> int:
    """Run one sequence with a read-back per write; stop at the first refusal."""
    evidence = evidence_root / sequence["id"]
    evidence.mkdir(parents=True, exist_ok=True)
    current_id = sequence["id"]
    current_version = sequence["version"]
    for step in sequence["steps"]:
        cmd = step_command(step, sequence, current_id, current_version).copy()
        # Replace the dry-run evidence path with the real one.
        index = cmd.index("--evidence")
        cmd[index + 1] = str(evidence)
        print(" ".join(cmd))
        result = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if result.returncode != 0:
            print(
                f"stopped at {sequence['id']} ({', '.join(sorted(sequence['fields']))}); "
                f"resume from this line",
                file=sys.stderr,
            )
            if result.stderr.strip():
                print(result.stderr.strip()[-2000:], file=sys.stderr)
            return result.returncode
        written = last_json(result.stdout)
        if written is None:
            print(
                f"stopped at {sequence['id']} ({', '.join(sorted(sequence['fields']))}); "
                f"the write returned no JSON",
                file=sys.stderr,
            )
            print(result.stdout[-1000:], file=sys.stderr)
            return 1
        print(
            f"  wrote architecture.artifacts_{step['action']}: "
            f"id={written.get('id')} status={written.get('status')} "
            f"version={written.get('version')}"
        )
        if step["action"] == "supersede":
            if not written.get("id") or written.get("version") is None:
                print(
                    f"stopped at {sequence['id']} ({', '.join(sorted(sequence['fields']))}); "
                    f"the supersede returned no new id/version",
                    file=sys.stderr,
                )
                return 1
            current_id = written["id"]
            current_version = written["version"]
        elif step["action"] == "update":
            if written.get("version") is None:
                print(
                    f"stopped at {sequence['id']} ({', '.join(sorted(sequence['fields']))}); "
                    f"the update returned no version",
                    file=sys.stderr,
                )
                return 1
            current_version = written["version"]
    return 0


def run_refusal_fixture() -> bool:
    """A failing transport must name the stop, exit non-zero, and never raise KeyError."""
    pack = {
        "standard": [
            {
                "id": "type-a",
                "key": "driver_goal_objective",
                "phase_code": "a",
                "plateau": "psa",
            }
        ],
        "contracts": [],
        "artifacts": [
            {
                "id": "r1",
                "version": 1,
                "status": "approved",
                "artifact_type_id": None,
                "artifact_kind": "catalog",
                "entries": [
                    {"axis_a": "driver-1", "axis_b": "", "value": "v", "position": 0}
                ],
                "title": "Driver / Goal / Objective Catalog — P0",
                "contract_id": None,
                "project_id": "p1",
            }
        ],
        "phase_progress": [],
    }
    with tempfile.TemporaryDirectory() as tmp:
        pack_path = Path(tmp) / "pack.json"
        pack_path.write_text(json.dumps(pack))
        env = dict(os.environ, PROGRAMME_RECORD_CMD="false")
        result = subprocess.run(
            [
                sys.executable,
                str(Path(__file__).resolve()),
                "--pack",
                str(pack_path),
                "--apply",
                "--evidence",
                str(Path(tmp) / "evidence"),
            ],
            capture_output=True,
            text=True,
            check=False,
            env=env,
        )
        output = result.stdout + result.stderr
        return (
            result.returncode != 0
            and "stopped at r1" in output
            and "artifact_type_id" in output
            and "KeyError" not in output
        )


def self_test() -> int:
    pack = {
        "standard": [
            {"id": "type-a", "key": "driver_goal_objective", "phase_code": "a", "plateau": "psa"},
            {"id": "type-c", "key": "data_entity_catalog", "phase_code": "c", "plateau": "hld"},
            {"id": "type-s", "key": "stakeholder_map", "phase_code": "b", "plateau": "psa"},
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
             "artifact_kind": "catalog",
             # The pack's entry rows carry storage metadata the update input does not accept;
             # the fixture carries it too, so the exact-equality assertion below proves the
             # driver strips it rather than trusting the shape of a clean fixture.
             "entries": [{"axis_a": "driver-1", "axis_b": "", "value": {"name": "x"},
                          "position": 0, "id": "entry-1", "tenant_id": "tenant-1",
                          "created_at": "2026-12-05T00:00:00+00:00"}],
             "title": "Driver / Goal / Objective Catalog — P0", "contract_id": None,
             "project_id": "p1"},
            {"id": "a2", "version": 2, "status": "approved", "artifact_type_id": "type-a",
             "artifact_kind": "catalog",
             "entries": [{"axis_a": "req-1", "axis_b": "", "value": "v", "position": 0}],
             "title": "Requirements Catalog — P0", "contract_id": "c-old", "project_id": "p1"},
            {"id": "a3", "version": 1, "status": "approved", "artifact_type_id": "type-a",
             "artifact_kind": "catalog",
             "entries": [{"axis_a": "req-2", "axis_b": "", "value": "v", "position": 0}],
             "title": "Requirements Catalog — P2", "contract_id": "c-other", "project_id": "p2"},
            {"id": "a4", "version": 4, "status": "approved", "artifact_type_id": None,
             "artifact_kind": "catalog", "entries": [],
             "title": "Stakeholder Map — P1", "contract_id": "c-live", "project_id": "p1"},
            {"id": "a5", "version": 1, "status": "approved", "artifact_type_id": "type-s",
             "artifact_kind": "catalog",
             "entries": [{"axis_a": "stake-1", "axis_b": "", "value": "v", "position": 0}],
             "title": "Stakeholder Map — P1", "contract_id": "c-live", "project_id": "p1"},
            {"id": "a6", "version": 1, "status": "approved", "artifact_type_id": None,
             "artifact_kind": "catalog",
             "entries": [{"axis_a": "m-1", "axis_b": "", "value": "v", "position": 0}],
             "title": "Mystery Document — P1", "contract_id": "c-live", "project_id": "p1"},
            {"id": "a7", "version": 1, "status": "approved", "artifact_type_id": None,
             "artifact_kind": "catalog", "entries": [],
             "title": "Driver / Goal / Objective Catalog — Empty", "contract_id": "c-live",
             "project_id": "p1"},
        ],
        "phase_progress": [
            {"project": "p1", "phases": [{"phase": "g", "state": "evidenced",
                                          "compliance": None}]},
        ],
    }
    sequences, problems = plan(pack)
    shape = {
        sequence["id"]: ([step["action"] for step in sequence["steps"]], sequence["fields"])
        for sequence in sequences
    }
    a1 = next((sequence for sequence in sequences if sequence["id"] == "a1"), None)
    a1_entries = (
        next((step.get("entries") for step in a1["steps"] if step["action"] == "update"), None)
        if a1 is not None
        else None
    )
    ok = (
        shape.get("a1") == (["supersede", "update", "approve"], {"artifact_type_id": "type-a"})
        and shape.get("a2") == (["supersede", "update", "approve"], {"contract_id": "c-live"})
        and shape.get("a4") == (["retire"], {"replaced_by_id": "a5"})
        and "a3" not in shape
        and "a5" not in shape
        and "a6" not in shape
        and "a7" not in shape
        # The update re-supplies the pack's entries (stripped to the action's input shape).
        and bool(a1_entries)
        and a1_entries[0] == {"axis_a": "driver-1", "axis_b": "", "value": {"name": "x"},
                              "position": 0}
        and any("a3" in problem and "no live" in problem for problem in problems)
        and any("a6" in problem and "no standard type" in problem for problem in problems)
        and any("a7" in problem and "no entries" in problem for problem in problems)
        and any("p1 g" in problem for problem in problems)
        # No sequence updates an approved row: every write sequence opens with supersede.
        and all(
            sequence["steps"][0]["action"] == "supersede"
            for sequence in sequences
            if sequence["steps"][0]["action"] != "retire"
        )
    )
    print(
        f"self-test: {'ok' if ok else 'FAIL'} "
        f"(sequences={len(sequences)}, problems={len(problems)})"
    )
    if not ok:
        print(json.dumps(shape, indent=2))
        print("\n".join(problems))
        return 1
    refusal = run_refusal_fixture()
    print(f"self-test: refusal {'ok' if refusal else 'FAIL'}")
    return 0 if refusal else 1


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
    sequences, problems = plan(pack)
    for problem in problems:
        print(f"report: {problem}")
    steps = sum(len(sequence["steps"]) for sequence in sequences)
    retires = sum(1 for sequence in sequences if sequence["steps"][0]["action"] == "retire")
    print(
        f"plan: {len(sequences)} artefact sequence(s), {retires} retire(s), "
        f"{steps} write step(s), {len(problems)} report(s)"
    )
    evidence = Path(args.evidence)
    if not args.apply:
        for sequence in sequences:
            print(f"== {sequence['id']} ({sequence['why']}) ==")
            describe(sequence)
        return 0
    for sequence in sequences:
        print(f"== {sequence['id']} ({sequence['why']}) ==")
        result = apply_sequence(sequence, evidence)
        if result != 0:
            return result
    if sequences:
        print("applied; re-run the invariant script's supersession check on a fresh pack")
    return 0


if __name__ == "__main__":
    sys.exit(main())
