#!/usr/bin/env python3
"""check-data-governance.py — the data ownership, classification and retention governance gate.

WHY THIS FILE EXISTS
--------------------
conveyor#2782 (C2 data governance and management, H1-D1/H1-D2/P3; DA-R03, DA-R08) requires:

  * ownership rows (owner and steward per domain/context/table/column), a closed
    classification vocabulary with per table/column assignment, and a retention class per
    table/object/knowledge class with the enforcing path and evidence, approved through the
    existing gate;
  * a governance coverage read model over the catalogued tables that counts every table with an
    owner, a classification and a retention class and names any table missing one;
  * a refusal of a retention class/policy with no enforcing path, naming the policy and the
    missing enforcing path;
  * a gate that refuses an ungoverned catalogued table while a fully governed table passes.

The authored source is ``docs/design/architecture/data-governance.json`` (mirrored into the
``data_classification_class``, ``data_retention_class``, ``data_asset_ownership``,
``data_classification`` and ``data_retention_policy`` tables by
``migrations/0210_data_governance.sql``). The coverage read model is computed over the
catalogue ``docs/design/architecture/data-entities.json``.

Modes:
  --read-model  print the governance coverage read model (coverage counts and every missing
                table, the vocabularies and the counts of governance rows)
  --check       validate the vocabularies, governance rows, approval states, retention
                enforcing paths and the catalogue coverage; exit 1 naming every gap
  --self-test   fixture matrix for the refusal paths (no repository writes)

Exit codes: 0 clean, 1 a named gap or refusal, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import copy
import json
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_GOVERNANCE = ROOT / "docs/design/architecture/data-governance.json"
DEFAULT_CATALOGUE = ROOT / "docs/design/architecture/data-entities.json"

SCHEMA = "data-governance/v1"
CLASSIFICATIONS = ("public", "internal", "confidential", "restricted")
RETENTION_CLASSES = (
    "permanent",
    "tenant-lifetime",
    "operational",
    "snapshot-window",
    "external-policy",
)
SCOPE_KINDS = ("domain", "context", "table", "column")
SUBJECT_KINDS = ("table", "object", "knowledge_class")
APPROVAL_STATES = ("pending", "approved", "rejected")


def _nonempty(value: Any) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _read_json(path: Path) -> tuple[Any | None, str | None]:
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as error:
        return None, f"{path}: {error}"
    try:
        return json.loads(raw), None
    except json.JSONDecodeError as error:
        return None, f"{path} is not JSON: {error}"


def _path_exists(path_text: str) -> bool:
    path = Path(path_text)
    if not path.is_absolute():
        path = ROOT / path
    return path.exists()


def _catalogue_index(catalogue: Any) -> tuple[dict, list[str]]:
    """Index the catalogue tables and columns; return (index, structural gaps)."""
    gaps: list[str] = []
    index: dict[str, Any] = {
        "tables": {},
        "contexts": set(),
        "classifications": [],
        "retention_classes": [],
        "external_stores": [],
    }
    if not isinstance(catalogue, dict):
        return index, ["the catalogue document is not a JSON object"]
    index["contexts"] = set((catalogue.get("contexts") or {}).keys())
    index["classifications"] = list(catalogue.get("classifications") or [])
    index["retention_classes"] = list(catalogue.get("retention_classes") or [])
    index["external_stores"] = list(catalogue.get("external_stores") or [])
    entities = catalogue.get("entities")
    if not isinstance(entities, list):
        return index, ["the catalogue has no entities list"]
    for entry in entities:
        if not isinstance(entry, dict):
            continue
        table = entry.get("table")
        if not _nonempty(table):
            continue
        columns = {
            column.get("name")
            for column in (entry.get("columns") or [])
            if isinstance(column, dict) and _nonempty(column.get("name"))
        }
        index["tables"][table] = {"entry": entry, "columns": columns}
    return index, gaps


def _approval_gaps(label: str, row: dict, require_approved: bool = True) -> list[str]:
    gaps: list[str] = []
    state = row.get("approval_state")
    if state not in APPROVAL_STATES:
        gaps.append(f"{label} has invalid approval_state {state!r}")
        return gaps
    if require_approved and state != "approved":
        gaps.append(f"{label} is not approved through the gate (approval_state={state!r})")
    if state == "approved":
        if not _nonempty(row.get("approved_by")) or not _nonempty(row.get("approved_at")):
            gaps.append(f"{label} is approved without approved_by and approved_at")
    return gaps


def _validate(governance: Any, catalogue: Any) -> tuple[list[str], dict]:
    gaps: list[str] = []
    read_model: dict[str, Any] = {
        "schema_version": SCHEMA,
        "coverage": {
            "total": 0,
            "governed": 0,
            "owned": 0,
            "classified": 0,
            "retained": 0,
            "missing": [],
        },
        "classifications": [],
        "retention_classes": [],
        "ownership_rows": 0,
        "classification_assignments": 0,
        "retention_policies": 0,
    }
    if not isinstance(governance, dict):
        return ["the governance document is not a JSON object"], read_model
    if governance.get("schema_version") != SCHEMA:
        gaps.append(f"`schema_version` is not {SCHEMA!r}")

    index, catalogue_gaps = _catalogue_index(catalogue)
    gaps.extend(catalogue_gaps)
    tables: dict[str, Any] = index["tables"]
    contexts: set[str] = index["contexts"]

    # ── closed classification vocabulary ───────────────────────────────────────────────────
    classes_raw = governance.get("classifications")
    if not isinstance(classes_raw, list) or not classes_raw:
        gaps.append("the classification vocabulary is empty")
        classes_raw = []
    class_codes: list[str] = []
    seen_classes: set[str] = set()
    for position, row in enumerate(classes_raw):
        if not isinstance(row, dict):
            gaps.append(f"classification row {position} is not an object")
            continue
        code = row.get("code")
        if not _nonempty(code):
            gaps.append(f"classification row {position} has no code")
            continue
        code = code.strip()
        if code in seen_classes:
            gaps.append(f"classification {code!r} appears twice in the vocabulary")
            continue
        seen_classes.add(code)
        class_codes.append(code)
        if code not in CLASSIFICATIONS:
            gaps.append(
                f"classification {code!r} is not in the closed vocabulary "
                f"({', '.join(CLASSIFICATIONS)})"
            )
        for field in ("label", "description"):
            if not _nonempty(row.get(field)):
                gaps.append(f"classification {code!r} has no {field}")
        if not isinstance(row.get("personal_data_default"), bool):
            gaps.append(f"classification {code!r} has no boolean personal_data_default")
        rank = row.get("sensitivity_rank")
        if not isinstance(rank, int) or isinstance(rank, bool) or rank < 1:
            gaps.append(f"classification {code!r} has no positive integer sensitivity_rank")
    if index["classifications"] and class_codes != list(index["classifications"]):
        gaps.append(
            "the classification vocabulary does not match the catalogue's closed set: "
            f"{class_codes} vs {index['classifications']}"
        )
    read_model["classifications"] = sorted(class_codes)

    # ── closed retention-class vocabulary ──────────────────────────────────────────────────
    retention_raw = governance.get("retention_classes")
    if not isinstance(retention_raw, list) or not retention_raw:
        gaps.append("the retention-class vocabulary is empty")
        retention_raw = []
    retention_codes: list[str] = []
    seen_retention: set[str] = set()
    for position, row in enumerate(retention_raw):
        if not isinstance(row, dict):
            gaps.append(f"retention-class row {position} is not an object")
            continue
        code = row.get("code")
        if not _nonempty(code):
            gaps.append(f"retention-class row {position} has no code")
            continue
        code = code.strip()
        if code in seen_retention:
            gaps.append(f"retention class {code!r} appears twice in the vocabulary")
            continue
        seen_retention.add(code)
        retention_codes.append(code)
        if code not in RETENTION_CLASSES:
            gaps.append(
                f"retention class {code!r} is not in the closed vocabulary "
                f"({', '.join(RETENTION_CLASSES)})"
            )
        for field in ("label", "description"):
            if not _nonempty(row.get(field)):
                gaps.append(f"retention class {code!r} has no {field}")
    if index["retention_classes"] and retention_codes != list(index["retention_classes"]):
        gaps.append(
            "the retention-class vocabulary does not match the catalogue's closed set: "
            f"{retention_codes} vs {index['retention_classes']}"
        )
    read_model["retention_classes"] = sorted(retention_codes)
    class_vocab = set(class_codes)
    retention_vocab = set(retention_codes)

    # ── ownership rows ─────────────────────────────────────────────────────────────────────
    ownership_raw = governance.get("ownership")
    if not isinstance(ownership_raw, list):
        gaps.append("the ownership rows are not a list")
        ownership_raw = []
    table_owner: dict[str, str] = {}
    context_owner: dict[str, str] = {}
    seen_ownership: set[tuple[str, str]] = set()
    for position, row in enumerate(ownership_raw):
        if not isinstance(row, dict):
            gaps.append(f"ownership row {position} is not an object")
            continue
        kind = row.get("scope_kind")
        name = row.get("scope_name")
        label = f"ownership row {position} ({kind}:{name})"
        if kind not in SCOPE_KINDS:
            gaps.append(f"{label} has invalid scope_kind {kind!r}")
            continue
        if not _nonempty(name):
            gaps.append(f"{label} has no scope_name")
            continue
        name = name.strip()
        key = (kind, name)
        if key in seen_ownership:
            gaps.append(f"ownership row for {kind}:{name} appears twice")
            continue
        seen_ownership.add(key)
        if not _nonempty(row.get("owner")):
            gaps.append(f"{label} has no owner")
        if not _nonempty(row.get("steward")):
            gaps.append(f"{label} has no steward")
        gaps.extend(_approval_gaps(label, row))
        if kind == "context" and contexts and name not in contexts:
            gaps.append(f"{label} names unknown catalogue context {name!r}")
        elif kind == "table" and tables and name not in tables:
            gaps.append(f"{label} names uncatalogued table {name!r}")
        elif kind == "column":
            if "." not in name:
                gaps.append(f"{label} column scope_name must be table.column")
            else:
                table, column = name.split(".", 1)
                if tables and table not in tables:
                    gaps.append(f"{label} names uncatalogued table {table!r}")
                elif tables and column not in tables[table]["columns"]:
                    gaps.append(f"{label} names unknown column {name!r}")
        if row.get("approval_state") == "approved":
            if _nonempty(row.get("owner")):
                if kind == "table":
                    table_owner[name] = row["owner"].strip()
                elif kind == "context":
                    context_owner[name] = row["owner"].strip()
    read_model["ownership_rows"] = len(ownership_raw)

    # ── classification assignments ─────────────────────────────────────────────────────────
    assignments_raw = governance.get("classification_assignments")
    if not isinstance(assignments_raw, list):
        gaps.append("the classification assignments are not a list")
        assignments_raw = []
    table_classification: dict[str, str] = {}
    seen_assignment: set[tuple[str, str]] = set()
    for position, row in enumerate(assignments_raw):
        if not isinstance(row, dict):
            gaps.append(f"classification assignment {position} is not an object")
            continue
        table = row.get("table")
        column = row.get("column")
        label = f"classification assignment {position} ({table}.{column or '*'})"
        if not _nonempty(table):
            gaps.append(f"{label} has no table")
            continue
        table = table.strip()
        if column is not None and not _nonempty(column):
            gaps.append(f"{label} has an empty column")
            continue
        column = column.strip() if isinstance(column, str) else ""
        key = (table, column)
        if key in seen_assignment:
            gaps.append(f"classification assignment for {table}.{column or '*'} appears twice")
            continue
        seen_assignment.add(key)
        if tables and table not in tables:
            gaps.append(f"{label} names uncatalogued table {table!r}")
        elif tables and column and column not in tables[table]["columns"]:
            gaps.append(f"{label} names unknown column {table}.{column}")
        classification = row.get("classification")
        if classification not in class_vocab:
            gaps.append(f"{label} names unknown classification {classification!r}")
        if not isinstance(row.get("personal_data"), bool):
            gaps.append(f"{label} has no boolean personal_data")
        gaps.extend(_approval_gaps(label, row))
        if row.get("approval_state") == "approved" and not column and classification in class_vocab:
            table_classification[table] = classification
    read_model["classification_assignments"] = len(assignments_raw)

    # ── retention policies ─────────────────────────────────────────────────────────────────
    policies_raw = governance.get("retention_policies")
    if not isinstance(policies_raw, list):
        gaps.append("the retention policies are not a list")
        policies_raw = []
    seen_policy: set[str] = set()
    seen_subject: set[tuple[str, str]] = set()
    table_retention: dict[str, str] = {}
    class_enforced: set[str] = set()
    for position, row in enumerate(policies_raw):
        if not isinstance(row, dict):
            gaps.append(f"retention policy row {position} is not an object")
            continue
        name = row.get("policy")
        kind = row.get("subject_kind")
        subject = row.get("subject_name")
        label = f"retention policy {name!r}"
        if not _nonempty(name):
            gaps.append(f"retention policy row {position} has no policy name")
            continue
        name = name.strip()
        if name in seen_policy:
            gaps.append(f"retention policy {name!r} appears twice")
            continue
        seen_policy.add(name)
        if kind not in SUBJECT_KINDS:
            gaps.append(f"{label} has invalid subject_kind {kind!r}")
        if not _nonempty(subject):
            gaps.append(f"{label} has no subject_name")
            continue
        subject = subject.strip()
        if kind in SUBJECT_KINDS:
            key = (kind, subject)
            if key in seen_subject:
                gaps.append(f"{label} repeats the subject {kind}:{subject}")
            seen_subject.add(key)
        if kind == "table" and subject != "*" and tables and subject not in tables:
            gaps.append(f"{label} names uncatalogued table {subject!r}")
        rclass = row.get("retention_class")
        if rclass not in retention_vocab:
            gaps.append(f"{label} names unknown retention_class {rclass!r}")
        enforcing_path = row.get("enforcing_path")
        if not _nonempty(enforcing_path):
            gaps.append(
                f"{label} (class {rclass!r}, {kind}:{subject}) has no enforcing_path: "
                "a retention class/policy without an implementing deletion or prune path is refused"
            )
        elif not _path_exists(enforcing_path.strip()):
            gaps.append(
                f"{label} names enforcing_path {enforcing_path!r}, which does not exist"
            )
        evidence = row.get("evidence")
        if not _nonempty(evidence):
            gaps.append(f"{label} has no evidence for its enforcing path")
        elif not _path_exists(evidence.strip()):
            gaps.append(f"{label} names evidence {evidence!r}, which does not exist")
        gaps.extend(_approval_gaps(label, row))
        if (
            row.get("approval_state") == "approved"
            and rclass in retention_vocab
            and _nonempty(enforcing_path)
            and _nonempty(evidence)
        ):
            class_enforced.add(rclass)
            if kind == "table" and subject != "*":
                table_retention[subject] = rclass
    read_model["retention_policies"] = len(policies_raw)

    # ── governance coverage over the catalogued tables ─────────────────────────────────────
    entities = (
        list(tables.items())
        if tables
        else sorted(
            (
                (entry.get("table"), {"entry": entry, "columns": set()})
                for entry in (catalogue.get("entities") if isinstance(catalogue, dict) else [])
                if isinstance(entry, dict) and _nonempty(entry.get("table"))
            )
        )
    )
    total = 0
    owned = classified = retained = governed = 0
    missing_tables: list[dict] = []
    for table, data in entities:
        total += 1
        entry = data["entry"]
        context = entry.get("context")
        owner = table_owner.get(table) or context_owner.get(context) or entry.get("owner")
        classification = table_classification.get(table) or entry.get("classification")
        if table in table_retention:
            retention = table_retention[table]
        else:
            retention = entry.get("retention_class")
        missing: list[str] = []
        if not _nonempty(owner):
            missing.append("owner")
        else:
            owned += 1
        if classification not in class_vocab:
            missing.append("classification")
        else:
            classified += 1
        if retention not in retention_vocab:
            missing.append("retention_class")
        elif retention not in class_enforced:
            missing.append("retention_enforcing_path")
        else:
            retained += 1
        if missing:
            missing_tables.append({"table": table, "missing": missing})
        else:
            governed += 1
    read_model["coverage"] = {
        "total": total,
        "governed": governed,
        "owned": owned,
        "classified": classified,
        "retained": retained,
        "missing": missing_tables,
    }
    # Every table missing governance is a named gap in --check.
    for item in missing_tables:
        gaps.append(
            f"catalogued table {item['table']!r} has no {', '.join(item['missing'])}"
        )

    # External stores carry a retention class that must be backed by an enforcing path too.
    for store in index["external_stores"]:
        if not isinstance(store, dict):
            continue
        name = store.get("store", "<unnamed>")
        rclass = store.get("retention_class")
        if rclass not in retention_vocab:
            gaps.append(f"external store {name!r} names unknown retention_class {rclass!r}")
        elif rclass not in class_enforced:
            gaps.append(
                f"external store {name!r} retention class {rclass!r} has no enforcing_path policy"
            )

    return gaps, read_model


def _self_test() -> int:
    governance, error = _read_json(DEFAULT_GOVERNANCE)
    if error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 2
    catalogue, error = _read_json(DEFAULT_CATALOGUE)
    if error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 2
    failures: list[str] = []

    def check(name: str, condition: bool) -> None:
        if condition:
            print(f"ok: {name}")
        else:
            failures.append(name)
            print(f"FAIL: {name}")

    gaps, model = _validate(governance, catalogue)
    check("live governance is clean", gaps == [])
    check(
        "coverage counts every catalogued table",
        model["coverage"]["total"] == len((catalogue or {}).get("entities", []))
        and model["coverage"]["governed"] == model["coverage"]["total"],
    )

    missing = copy.deepcopy(catalogue)
    target = missing["entities"][0]
    name = target["table"]
    target["owner"] = ""
    target["classification"] = ""
    target["retention_class"] = ""
    unowned = copy.deepcopy(governance)
    unowned["ownership"] = []
    gaps, model = _validate(unowned, missing)
    check(
        "an ungoverned table is named with every missing field",
        any(
            item["table"] == name
            and set(item["missing"]) == {"owner", "classification", "retention_class"}
            for item in model["coverage"]["missing"]
        )
        and any(name in gap and "owner" in gap for gap in gaps),
    )

    no_path = copy.deepcopy(governance)
    no_path["retention_policies"].append(
        {
            "policy": "retention.fixture-no-path",
            "subject_kind": "table",
            "subject_name": name,
            "retention_class": "operational",
            "enforcing_path": "",
            "evidence": "apps/server/tests/prune.rs",
            "approval_state": "approved",
            "approved_by": "owner",
            "approved_at": "2026-12-16T00:00:00Z",
        }
    )
    gaps, _ = _validate(no_path, catalogue)
    check(
        "a retention policy with no enforcing path is refused naming policy and enforcing_path",
        any(
            "retention.fixture-no-path" in gap and "enforcing_path" in gap for gap in gaps
        ),
    )

    pending = copy.deepcopy(governance)
    pending["ownership"][0]["approval_state"] = "pending"
    gaps, _ = _validate(pending, catalogue)
    check("an unapproved governance row is refused", any("not approved" in gap for gap in gaps))

    duplicate = copy.deepcopy(governance)
    duplicate["classifications"].append(copy.deepcopy(duplicate["classifications"][0]))
    gaps, _ = _validate(duplicate, catalogue)
    check("a duplicate classification is refused", any("appears twice" in gap for gap in gaps))

    if failures:
        print(f"self-test: {len(failures)} failure(s)", file=sys.stderr)
        return 1
    print("self-test: all cases pass")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--read-model", action="store_true", help="print the coverage read model")
    group.add_argument("--check", action="store_true", help="validate governance rows and coverage")
    group.add_argument("--self-test", action="store_true", help="run the refusal fixtures")
    parser.add_argument("--data", default=str(DEFAULT_GOVERNANCE), help="governance JSON document")
    parser.add_argument("--catalogue", default=str(DEFAULT_CATALOGUE), help="data-entities JSON")
    args = parser.parse_args(argv)

    if args.self_test:
        return _self_test()

    governance, error = _read_json(Path(args.data))
    if error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 2
    catalogue, error = _read_json(Path(args.catalogue))
    if error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 2

    gaps, read_model = _validate(governance, catalogue)

    if args.read_model:
        print(json.dumps(read_model, indent=2, sort_keys=True))
        return 0

    if args.check:
        if gaps:
            for gap in gaps:
                print(f"FAIL: {gap}", file=sys.stderr)
            return 1
        coverage = read_model["coverage"]
        print(
            f"data governance: {coverage['total']} tables, {coverage['governed']} governed, "
            f"{read_model['ownership_rows']} ownership rows, "
            f"{read_model['classification_assignments']} classification assignments, "
            f"{read_model['retention_policies']} retention policies, clean"
        )
        return 0

    return 2


if __name__ == "__main__":
    raise SystemExit(main())
