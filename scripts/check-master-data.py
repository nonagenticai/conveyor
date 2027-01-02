#!/usr/bin/env python3
"""check-master-data.py — the master entity register, source-of-truth matrix and identity crosswalk.

WHY THIS FILE EXISTS
--------------------
conveyor#2784 (C2 data governance and management, H2-D1/H2-D2; DA-R04) requires:

  * one master entity register row per master entity with canonical key, natural key, one
    system of record and owner, and the SPEC_V2 §10.1 ownership matrix as rows;
  * a cross-system identity crosswalk (entity, record_id) -> (system, external_id) carrying its
    pinned source, deterministic match rule and approval state, with no copied external row and
    no merge without a recorded approval.

The register is also the list that says which table holds which concept (SPEC_V2 §10.1, one record
per fact): an entity is a concept and has exactly one record table. A second table for it is refused,
naming the concept and both tables, and so is a table that no migration creates. The register is
authored, so a table that nobody lists is not seen.

The authored source is ``docs/design/architecture/master-data.json`` (mirrored into the
``master_entity``, ``source_of_truth_matrix`` and ``identity_crosswalk`` tables by
``migrations/0206_master_data.sql``). This checker is the read-time gate the design-pack list
runs; it also accepts a fixture file via ``--data`` so the refusal scenarios are witnessed
without a database.

Modes:
  --read-model  compute the master-data read model as JSON (refuses a malformed register)
  --check       validate the register, matrix and crosswalk; exit 1 naming every gap
  --lookup      resolve one (entity, record_id) to its external identity, source, rule and
                approval state
  --reconcile   report unresolved duplicate external identities; never merges and never writes
  --self-test   fixture matrix for the refusal paths (no repository files needed)

Exit codes: 0 clean, 1 a named gap or refusal, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import copy
import json
import re
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_DATA = ROOT / "docs/design/architecture/master-data.json"
DEFAULT_CATALOGUE = ROOT / "docs/design/architecture/data-entities.json"

REQUIRED_ENTITIES = (
    "tenant",
    "app_user",
    "industry",
    "department",
    "position",
    "job_catalogue",
    "job_release",
    "portfolio",
    "programme",
    "project",
    "capability",
    "job_binding",
    "tool",
    "toolkit",
    "document",
    "gate_kind",
    "catalogue_entry",
    "commercial_price",
    "dependency_registry",
)
REQUIRED_FAMILIES = (
    "tenancy",
    "identity",
    "organisation",
    "programme",
    "capability",
    "tool",
    "document",
    "reference_vocabulary",
)
REQUIRED_SYSTEMS = ("strata", "inference_router", "licensing", "github", "kubernetes")
ALLOWED_ENTRY_KEYS = frozenset(
    {
        "entity",
        "record_id",
        "system",
        "external_id",
        "source",
        "approval_state",
        "match_rule",
        "approved_by",
        "approved_at",
        "merged_into",
    }
)
FORBIDDEN_COPY_KEYS = frozenset(
    {"row", "external_row", "payload", "copy", "copied_row", "snapshot", "record", "data"}
)
FUZZY_WORDS = ("fuzzy", "similar", "levenshtein", "heuristic", "guess", "approx")
ENTITY_RE = re.compile(r"^[a-z][a-z0-9_]*$")  # the CHECK of migration 0206, so one concept has one spelling
KEY_RE = re.compile(r"^[a-z_][a-z0-9_]*(\s*,\s*[a-z_][a-z0-9_]*)*$")
SCHEMA = "master-data/v1"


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


def _catalogue_tables(path: Path) -> tuple[set[str] | None, str | None]:
    data, error = _read_json(path)
    if error:
        return None, error
    tables = {
        entry.get("table")
        for entry in (data or {}).get("entities", [])
        if isinstance(entry, dict) and entry.get("table")
    }
    return tables, None


def _systems_from(raw: Any, row: dict) -> list[str]:
    values: list[Any] = []
    if isinstance(raw, list):
        values.extend(raw)
    elif raw is not None:
        values.append(raw)
    alt = row.get("systems_of_record")
    if isinstance(alt, list):
        values.extend(alt)
    elif alt is not None:
        values.append(alt)
    out: list[str] = []
    for value in values:
        if isinstance(value, str) and value.strip() and value.strip() not in out:
            out.append(value.strip())
    return out


def _tables_from(row: dict) -> list[str]:
    """Every record table a register row names, under either field name, once each."""
    out: list[str] = []
    for raw in (row.get("table"), row.get("record_table")):
        for value in raw if isinstance(raw, list) else [raw]:
            if _nonempty(value) and value.strip() not in out:
                out.append(value.strip())
    return out


def _validate(data: Any, catalogue_tables: set[str] | None) -> tuple[list[str], dict]:
    gaps: list[str] = []
    if not isinstance(data, dict):
        return ["the master-data document is not a JSON object"], {}
    if data.get("schema_version") != SCHEMA:
        gaps.append(f"`schema_version` is not {SCHEMA!r}")

    entities_raw = data.get("entities")
    if not isinstance(entities_raw, list) or not entities_raw:
        gaps.append("the master entity register has no entities")
        entities_raw = []

    entities: dict[str, dict] = {}
    families: dict[str, list[str]] = {}
    for index, row in enumerate(entities_raw):
        if not isinstance(row, dict):
            gaps.append(f"register row {index} is not an object")
            continue
        entity = row.get("entity")
        if not _nonempty(entity):
            gaps.append(f"register row {index} has no entity name")
            continue
        tables = _tables_from(row)
        if entity in entities:
            both = [entities[entity]["table"], *tables]
            gaps.append(f"master entity {entity!r} is registered twice, with tables {', '.join(both)}")
            continue
        if not ENTITY_RE.match(entity):
            gaps.append(f"master entity {entity!r} is not a lowercase name")
        systems = _systems_from(row.get("system_of_record"), row)
        if len(systems) != 1:
            if len(systems) > 1:
                gaps.append(
                    f"master entity {entity!r} declares {len(systems)} systems of record: "
                    f"{', '.join(systems)}"
                )
            else:
                gaps.append(f"master entity {entity!r} has no system of record")
            system = systems[0] if systems else ""
        else:
            system = systems[0]

        for field in ("canonical_key", "natural_key", "owner"):
            if not _nonempty(row.get(field)):
                gaps.append(f"master entity {entity!r} has no {field}")
        for field in ("canonical_key", "natural_key"):
            value = row.get(field)
            if _nonempty(value) and not KEY_RE.match(value.strip()):
                gaps.append(
                    f"master entity {entity!r} {field} {value!r} is not a column list"
                )
        if not tables:
            gaps.append(f"master entity {entity!r} names no record table")
        elif len(tables) > 1:
            gaps.append(
                f"master entity {entity!r} names {len(tables)} record tables: {', '.join(tables)}"
            )
        for table in tables:
            if catalogue_tables is not None and table not in catalogue_tables:
                gaps.append(
                    f"master entity {entity!r} names record table {table!r}, which is not in "
                    "docs/design/architecture/data-entities.json, so no migration creates it"
                )
        family = row.get("family")
        if not _nonempty(family):
            gaps.append(f"master entity {entity!r} has no family")
        else:
            families.setdefault(family, []).append(entity)
        entities[entity] = {
            "entity": entity,
            "family": family if isinstance(family, str) else "",
            "table": tables[0] if tables else "",
            "canonical_key": row.get("canonical_key", ""),
            "natural_key": row.get("natural_key", ""),
            "system_of_record": system,
            "owner": row.get("owner", ""),
            "description": row.get("description", ""),
        }

    for required in REQUIRED_ENTITIES:
        if required not in entities:
            gaps.append(f"required master entity {required!r} is absent from the register")
    for required in REQUIRED_FAMILIES:
        if required not in families:
            gaps.append(f"required master entity family {required!r} is absent from the register")

    # Source-of-truth matrix: rows, not prose; one system of record per entity.
    matrix_raw = data.get("source_of_truth_matrix")
    if not isinstance(matrix_raw, list) or len(matrix_raw) < 10:
        gaps.append(
            "the source-of-truth matrix has fewer than 10 rows; SPEC_V2 §10.1 must be rows"
        )
        matrix_raw = matrix_raw if isinstance(matrix_raw, list) else []
    matrix: list[dict] = []
    concerns: set[str] = set()
    declared_systems: dict[str, list[tuple[str, str]]] = {}
    for index, row in enumerate(matrix_raw):
        if not isinstance(row, dict):
            gaps.append(f"source-of-truth matrix row {index} is not an object")
            continue
        concern = row.get("concern")
        if not _nonempty(concern):
            gaps.append(f"source-of-truth matrix row {index} has no concern")
            continue
        if concern in concerns:
            gaps.append(f"source-of-truth matrix concern {concern!r} appears twice")
            continue
        concerns.add(concern)
        systems = _systems_from(row.get("system_of_record"), row)
        if len(systems) != 1:
            entity = row.get("entity")
            if len(systems) > 1:
                label = f"master entity {entity!r}" if entity else f"concern {concern!r}"
                gaps.append(
                    f"{label} declares {len(systems)} systems of record: {', '.join(systems)}"
                )
            else:
                gaps.append(f"source-of-truth matrix concern {concern!r} has no system of record")
            continue
        system = systems[0]
        if not _nonempty(row.get("consumer")):
            gaps.append(f"source-of-truth matrix concern {concern!r} has no consumer")
        entity = row.get("entity")
        if entity is not None:
            if not isinstance(entity, str) or entity not in entities:
                gaps.append(
                    f"source-of-truth matrix concern {concern!r} names unknown master entity "
                    f"{entity!r}"
                )
            else:
                declared_systems.setdefault(entity, []).append((concern, system))
                registered = entities[entity]["system_of_record"]
                if registered and system != registered:
                    gaps.append(
                        f"master entity {entity!r} declares conflicting systems of record: "
                        f"{registered} and {system}"
                    )
        matrix.append(
            {
                "concern": concern,
                "entity": entity if isinstance(entity, str) else None,
                "system_of_record": system,
                "consumer": row.get("consumer", ""),
            }
        )
    for entity, rows in declared_systems.items():
        unique = []
        for _, system in rows:
            if system not in unique:
                unique.append(system)
        if len(unique) > 1:
            gaps.append(
                f"master entity {entity!r} declares conflicting systems of record: "
                f"{', '.join(unique)}"
            )

    # Crosswalk: deterministic match rules, carried source and approval, no copied row.
    crosswalk = data.get("crosswalk")
    if not isinstance(crosswalk, dict):
        gaps.append("the identity crosswalk is absent")
        crosswalk = {}
    systems_raw = crosswalk.get("systems")
    systems: dict[str, dict] = {}
    if not isinstance(systems_raw, dict):
        gaps.append("the crosswalk declares no systems")
        systems_raw = {}
    for name, spec in systems_raw.items():
        if not isinstance(spec, dict):
            gaps.append(f"crosswalk system {name!r} is not an object")
            continue
        identifiers = spec.get("identifiers")
        if not isinstance(identifiers, list) or not identifiers:
            gaps.append(f"crosswalk system {name!r} declares no identifiers")
        systems[name] = spec
    for required in REQUIRED_SYSTEMS:
        if required not in systems:
            gaps.append(f"required crosswalk system {required!r} is absent")

    rules_raw = crosswalk.get("match_rules")
    rules: dict[tuple[str, str], dict] = {}
    if not isinstance(rules_raw, list) or not rules_raw:
        gaps.append("the crosswalk declares no match rules")
        rules_raw = []
    rule_systems: set[str] = set()
    for index, rule in enumerate(rules_raw):
        if not isinstance(rule, dict):
            gaps.append(f"crosswalk match rule {index} is not an object")
            continue
        name = rule.get("rule")
        system = rule.get("system")
        if not _nonempty(name) or not _nonempty(system):
            gaps.append(f"crosswalk match rule {index} needs a rule and a system")
            continue
        if system not in systems:
            gaps.append(f"crosswalk match rule {name!r} names unknown system {system!r}")
            continue
        if rule.get("deterministic") is not True:
            gaps.append(f"crosswalk match rule {name!r} for {system!r} is not deterministic")
        if any(word in name.lower() for word in FUZZY_WORDS):
            gaps.append(f"crosswalk match rule {name!r} is fuzzy, not deterministic")
        if not _nonempty(rule.get("match_on")):
            gaps.append(f"crosswalk match rule {name!r} has no match_on")
        key = (system, name)
        if key in rules:
            gaps.append(f"crosswalk match rule {name!r} for {system!r} appears twice")
        rules[key] = rule
        rule_systems.add(system)
    for required in REQUIRED_SYSTEMS:
        if required in systems and required not in rule_systems:
            gaps.append(f"crosswalk system {required!r} has no deterministic match rule")

    entries_raw = crosswalk.get("entries", [])
    if not isinstance(entries_raw, list):
        gaps.append("crosswalk entries is not a list")
        entries_raw = []
    entries: list[dict] = []
    seen_refs: dict[tuple[str, str, str], str] = {}
    for index, entry in enumerate(entries_raw):
        if not isinstance(entry, dict):
            gaps.append(f"crosswalk entry {index} is not an object")
            continue
        label = f"{entry.get('entity')}:{entry.get('record_id')}"
        extra = sorted(set(entry) - ALLOWED_ENTRY_KEYS)
        forbidden = sorted(set(entry) & FORBIDDEN_COPY_KEYS)
        if forbidden or extra or any(isinstance(value, (dict, list)) for value in entry.values()):
            detail = forbidden[0] if forbidden else (extra[0] if extra else "payload")
            gaps.append(
                f"crosswalk entry {label} carries field {detail!r}: a copied row is refused; "
                "a crosswalk entry is a pinned reference only"
            )
        for field in ("entity", "record_id", "system", "external_id", "source",
                      "approval_state", "match_rule"):
            if not _nonempty(entry.get(field)):
                gaps.append(f"crosswalk entry {label} has no {field}")
        entity = entry.get("entity")
        if _nonempty(entity) and entity not in entities:
            gaps.append(f"crosswalk entry {label} names unknown master entity {entity!r}")
        system = entry.get("system")
        if _nonempty(system) and system not in systems:
            gaps.append(f"crosswalk entry {label} names unknown system {system!r}")
        rule = entry.get("match_rule")
        if _nonempty(system) and _nonempty(rule) and (system, rule) not in rules:
            gaps.append(
                f"crosswalk entry {label} names match rule {rule!r}, which is not declared "
                f"for system {system!r}"
            )
        approval = entry.get("approval_state")
        if approval not in ("pending", "approved", "rejected"):
            gaps.append(f"crosswalk entry {label} has invalid approval state {approval!r}")
        if approval == "approved":
            if not _nonempty(entry.get("approved_by")) or not _nonempty(entry.get("approved_at")):
                gaps.append(f"crosswalk entry {label} is approved without approver and timestamp")
        if entry.get("merged_into") is not None:
            if approval != "approved" or not _nonempty(entry.get("approved_by")) or not _nonempty(
                entry.get("approved_at")
            ):
                gaps.append(f"crosswalk entry {label} merges without a recorded approval")
            if not _nonempty(entry.get("merged_into")):
                gaps.append(f"crosswalk entry {label} has an empty merged_into")
        ref_key = (str(entity), str(entry.get("record_id")), str(system))
        external = str(entry.get("external_id"))
        if ref_key in seen_refs and seen_refs[ref_key] != external:
            gaps.append(
                f"crosswalk entry {label} maps system {system!r} to two external identities: "
                f"{seen_refs[ref_key]} and {external}"
            )
        seen_refs[ref_key] = external
        entries.append(entry)

    read_model = {
        "schema_version": SCHEMA,
        "entities": entities,
        "families": {key: sorted(value) for key, value in sorted(families.items())},
        "source_of_truth_matrix": matrix,
        "crosswalk": {
            "systems": sorted(systems),
            "match_rules": sorted(f"{system}:{name}" for system, name in rules),
            "entry_count": len(entries),
        },
    }
    return gaps, read_model


def unresolved_duplicates(entries: list[dict]) -> list[dict]:
    """External identities claimed by more than one record ref without an approved merge."""
    groups: dict[tuple[str, str], list[dict]] = {}
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        system = entry.get("system")
        external = entry.get("external_id")
        if not _nonempty(system) or not _nonempty(external):
            continue
        groups.setdefault((system, external), []).append(entry)
    unresolved: list[dict] = []
    for (system, external), rows in sorted(groups.items()):
        claimants = {
            (str(row.get("entity", "")), str(row.get("record_id", "")))
            for row in rows
        }
        if len(claimants) <= 1:
            continue
        canonical = {
            (str(row.get("entity", "")), str(row.get("record_id", "")))
            for row in rows
            if not _nonempty(row.get("merged_into"))
        }
        resolved = len(canonical) == 1
        if resolved:
            canon_entity, canon_record = next(iter(canonical))
            for entity, record in claimants:
                if (entity, record) == (canon_entity, canon_record):
                    continue
                merged = [
                    row
                    for row in rows
                    if str(row.get("entity", "")) == entity
                    and str(row.get("record_id", "")) == record
                    and row.get("merged_into") == canon_record
                    and row.get("approval_state") == "approved"
                    and _nonempty(row.get("approved_by"))
                    and _nonempty(row.get("approved_at"))
                ]
                if not merged:
                    resolved = False
                    break
        if not resolved:
            unresolved.append(
                {
                    "system": system,
                    "external_id": external,
                    "claimants": [f"{entity}:{record}" for entity, record in sorted(claimants)],
                    "reason": "two record refs claim one external identity without an approved merge",
                }
            )
    return unresolved


def _lookup(data: dict, entity: str, record_id: str, system: str | None) -> tuple[int, dict, list[str]]:
    entries = [
        entry
        for entry in data.get("crosswalk", {}).get("entries", [])
        if isinstance(entry, dict)
        and entry.get("entity") == entity
        and entry.get("record_id") == record_id
        and (system is None or entry.get("system") == system)
    ]
    canonical = [entry for entry in entries if not _nonempty(entry.get("merged_into"))]
    candidates = canonical or entries
    if not candidates:
        return 1, {}, [f"no crosswalk entry for {entity}:{record_id}"]
    if len(candidates) > 1:
        systems = ", ".join(sorted(str(entry.get("system")) for entry in candidates))
        return 1, {}, [
            f"crosswalk lookup for {entity}:{record_id} is ambiguous across systems: {systems}"
        ]
    entry = candidates[0]
    out = {
        "entity": entity,
        "record_id": record_id,
        "system": entry.get("system"),
        "external_id": entry.get("external_id"),
        "source": entry.get("source"),
        "match_rule": entry.get("match_rule"),
        "approval_state": entry.get("approval_state"),
    }
    if entry.get("approved_by"):
        out["approved_by"] = entry.get("approved_by")
    if entry.get("approved_at"):
        out["approved_at"] = entry.get("approved_at")
    if entry.get("merged_into"):
        out["merged_into"] = entry.get("merged_into")
    return 0, out, []


def _self_test() -> int:
    base, error = _read_json(DEFAULT_DATA)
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

    gaps, model = _validate(base, None)
    check("live register is valid", gaps == [])
    check("register resolves every required entity", set(REQUIRED_ENTITIES) <= set(model["entities"]))

    two = copy.deepcopy(base)
    for row in two["entities"]:
        if row["entity"] == "project":
            row["system_of_record"] = ["conveyor", "github"]
    gaps, _ = _validate(two, None)
    joined = " ".join(gaps)
    check("two systems of record refused naming entity and both systems",
          any("project" in gap and "conveyor" in gap and "github" in gap for gap in gaps))

    conflict = copy.deepcopy(base)
    conflict["source_of_truth_matrix"].append(
        {
            "concern": "fixture conflicting concern",
            "entity": "project",
            "system_of_record": "github",
            "consumer": "fixture",
        }
    )
    gaps, _ = _validate(conflict, None)
    check("conflicting matrix row refused",
          any("project" in gap and "conveyor" in gap and "github" in gap for gap in gaps))

    mapped = copy.deepcopy(base)
    mapped["crosswalk"]["entries"] = [
        {
            "entity": "capability",
            "record_id": "cap-1",
            "system": "strata",
            "external_id": "pack:delivery@4",
            "source": "capability_knowledge.pack_ref",
            "match_rule": "pinned_reference",
            "approval_state": "approved",
            "approved_by": "owner",
            "approved_at": "2026-12-15T00:00:00Z",
        }
    ]
    gaps, _ = _validate(mapped, None)
    rc, out, why = _lookup(mapped, "capability", "cap-1", None)
    check("lookup returns system, external id, source and approval",
          gaps == [] and rc == 0 and out.get("system") == "strata"
          and out.get("external_id") == "pack:delivery@4"
          and out.get("source") == "capability_knowledge.pack_ref"
          and out.get("approval_state") == "approved")

    dup = copy.deepcopy(mapped)
    dup["crosswalk"]["entries"].append(
        {
            "entity": "capability",
            "record_id": "cap-2",
            "system": "strata",
            "external_id": "pack:delivery@4",
            "source": "capability_knowledge.pack_ref",
            "match_rule": "pinned_reference",
            "approval_state": "pending",
        }
    )
    gaps, _ = _validate(dup, None)
    unresolved = unresolved_duplicates(dup["crosswalk"]["entries"])
    check("duplicate unresolved identity is reported",
          gaps == [] and len(unresolved) == 1
          and unresolved[0]["external_id"] == "pack:delivery@4"
          and unresolved[0]["claimants"] == ["capability:cap-1", "capability:cap-2"])

    copied = copy.deepcopy(mapped)
    copied["crosswalk"]["entries"][0]["row"] = {"id": "external"}
    gaps, _ = _validate(copied, None)
    check("copied row is refused", any("copied row is refused" in gap for gap in gaps))

    if failures:
        print(f"self-test: {len(failures)} failure(s)", file=sys.stderr)
        return 1
    print("self-test: all cases pass")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--read-model", action="store_true", help="print the computed read model")
    group.add_argument("--check", action="store_true", help="validate the register and crosswalk")
    group.add_argument("--lookup", action="store_true", help="resolve one crosswalk entry")
    group.add_argument("--reconcile", action="store_true", help="report unresolved duplicates")
    group.add_argument("--self-test", action="store_true", help="run the refusal fixtures")
    parser.add_argument("--data", default=str(DEFAULT_DATA), help="master-data JSON document")
    parser.add_argument("--catalogue", default=str(DEFAULT_CATALOGUE), help="data-entities JSON")
    parser.add_argument("--entity", help="entity for --lookup")
    parser.add_argument("--record-id", dest="record_id", help="record id for --lookup")
    parser.add_argument("--system", help="optional system filter for --lookup")
    args = parser.parse_args(argv)

    if args.self_test:
        return _self_test()

    data_path = Path(args.data)
    data, error = _read_json(data_path)
    if error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 2
    catalogue_tables, error = _catalogue_tables(Path(args.catalogue))
    if error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 2

    gaps, read_model = _validate(data, catalogue_tables)

    if args.read_model:
        if gaps:
            for gap in gaps:
                print(f"FAIL: {gap}", file=sys.stderr)
            return 1
        print(json.dumps(read_model, indent=2, sort_keys=True))
        return 0

    if args.check:
        if gaps:
            for gap in gaps:
                print(f"FAIL: {gap}", file=sys.stderr)
            return 1
        duplicates = unresolved_duplicates(data.get("crosswalk", {}).get("entries", []))
        if duplicates:
            for item in duplicates:
                print(
                    f"FAIL: unresolved duplicate identity {item['system']}:{item['external_id']} "
                    f"claimed by {', '.join(item['claimants'])}",
                    file=sys.stderr,
                )
            return 1
        print(
            f"master data: {len(read_model['entities'])} entities, "
            f"{len(read_model['source_of_truth_matrix'])} source-of-truth rows, "
            f"{read_model['crosswalk']['entry_count']} crosswalk entries, clean"
        )
        return 0

    if args.lookup:
        if not args.entity or not args.record_id:
            parser.error("--lookup requires --entity and --record-id")
        if gaps:
            for gap in gaps:
                print(f"FAIL: {gap}", file=sys.stderr)
            return 1
        rc, out, why = _lookup(data, args.entity, args.record_id, args.system)
        for gap in why:
            print(f"FAIL: {gap}", file=sys.stderr)
        if rc == 0:
            print(json.dumps(out, indent=2, sort_keys=True))
        return rc

    if args.reconcile:
        if gaps:
            for gap in gaps:
                print(f"FAIL: {gap}", file=sys.stderr)
            return 1
        entries = data.get("crosswalk", {}).get("entries", [])
        duplicates = unresolved_duplicates(entries)
        report = {
            "schema_version": SCHEMA,
            "ok": not duplicates,
            "checked_entries": len(entries),
            "unresolved": duplicates,
        }
        print(json.dumps(report, indent=2, sort_keys=True))
        if duplicates:
            for item in duplicates:
                print(
                    f"FAIL: unresolved duplicate identity {item['system']}:{item['external_id']} "
                    f"claimed by {', '.join(item['claimants'])}",
                    file=sys.stderr,
                )
            return 1
        return 0

    return 2


if __name__ == "__main__":
    raise SystemExit(main())
