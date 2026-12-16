#!/usr/bin/env python3
"""check-data-quality.py — data quality rules, read-time measures and data incidents.

Offline checker for conveyor#2782 (C2 H1-D2; DA-R10). It reads committed files and the
data-governance fixture only: no network, no clock, no database.

    --check       verify the migration, catalogue, store/action sources and fixture
    --read-model  compute the fixture's read-time measures and recorded incidents as JSON
    --self-test   pure-rule fixture matrix; no repository files are read
    --root PATH   run against another checkout (fixtures/tests)
    --fixture P   fixture path (default scripts/ci/tests/fixtures/data-governance/quality_rules.json)

The measures mirror the SQL the store runs at read time (SPEC_V2 D37 — metrics are read-time,
never stored): `not_null` counts NULLs in the target column, `unique` counts duplicate non-NULL
values, `row_count` counts rows. The newest threshold version is the one evaluated.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

MIGRATION = "migrations/0202_data_quality.sql"
CATALOGUE = "docs/design/architecture/data-entities.json"
ACTIONS_SRC = "crates/actions/src/data_quality.rs"
STORE_SRC = "crates/store/src/data_quality.rs"
DEFAULT_FIXTURE = "scripts/ci/tests/fixtures/data-governance/quality_rules.json"

EXPECTED_TABLES = ("data_quality_rule", "data_quality_threshold", "data_incident")
EXPECTED_ACTIONS = {
    "data.quality_rule_set": ("write", "governance:write"),
    "data.quality_rule_list": ("read", "governance:read"),
    "data.quality_rule_measure": ("write", "governance:write"),
    "data.incident_open": ("write", "governance:write"),
    "data.incident_close": ("write", "governance:write"),
    "data.incident_list": ("read", "governance:read"),
}
COMPARISONS = ("lt", "lte", "gt", "gte", "eq", "ne")
RULE_KINDS = ("not_null", "unique", "row_count")
AUTHORED_TABLE_FIELDS = ("definition", "glossary_term", "owner", "classification", "retention_class")
AUTHORED_COLUMN_FIELDS = ("definition", "glossary_term", "owner", "classification", "retention_class")


def metric_like(name: str) -> bool:
    """A table carrying metric/measure naming would be a second metric store (D37)."""
    lowered = name.lower()
    return "metric" in lowered or "measure" in lowered


def migration_tables(text: str) -> set[str]:
    """The tables a migration creates (comments are stripped so prose cannot fake one)."""
    stripped = re.sub(r"--[^\n]*", "", text)
    stripped = re.sub(r"/\*.*?\*/", "", stripped, flags=re.S)
    return set(re.findall(r"CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?([a-z_][a-z0-9_]*)", stripped, re.I))


def migration_table_gaps(tables: set[str]) -> list[str]:
    gaps: list[str] = []
    expected = set(EXPECTED_TABLES)
    for table in sorted(expected - tables):
        gaps.append(f"migration {MIGRATION} does not create `{table}`")
    for table in sorted(tables - expected):
        gaps.append(f"migration {MIGRATION} creates unexpected table `{table}`")
    for table in sorted(tables):
        if metric_like(table):
            gaps.append(
                f"migration {MIGRATION} adds stored metric-like table `{table}`; D37 forbids a stored metric"
            )
    return gaps


def passes(comparison: str, measured: float, threshold: float) -> bool:
    if comparison == "lt":
        return measured < threshold
    if comparison == "lte":
        return measured <= threshold
    if comparison == "gt":
        return measured > threshold
    if comparison == "gte":
        return measured >= threshold
    if comparison == "eq":
        return measured == threshold
    if comparison == "ne":
        return measured != threshold
    raise ValueError(f"unknown comparison {comparison!r}")


def compute_measure(rule: dict, records: dict) -> float:
    kind = rule["kind"]
    if kind not in RULE_KINDS:
        raise ValueError(f"unknown rule kind {kind!r}")
    rows = records.get(rule["target_table"])
    if not isinstance(rows, list):
        raise ValueError(f"fixture has no record rows for target table {rule['target_table']!r}")
    if kind == "row_count":
        if rule.get("target_column"):
            raise ValueError("row_count is a table-level rule; target_column must be null")
        return float(len(rows))
    column = rule.get("target_column")
    if not column:
        raise ValueError(f"{kind} requires a target_column")
    if kind == "not_null":
        return float(sum(1 for row in rows if row.get(column) is None))
    values = [row.get(column) for row in rows if row.get(column) is not None]
    keys = [json.dumps(value, sort_keys=True) for value in values]
    return float(len(keys) - len(set(keys)))


def latest_threshold(rule: dict) -> dict:
    thresholds = rule.get("thresholds")
    if not isinstance(thresholds, list) or not thresholds:
        raise ValueError(f"rule {rule.get('key')!r} has no threshold versions")
    versions = [threshold.get("version") for threshold in thresholds]
    if any(not isinstance(version, int) or version < 1 for version in versions):
        raise ValueError(f"rule {rule.get('key')!r} has a malformed threshold version")
    if len(set(versions)) != len(versions):
        raise ValueError(f"rule {rule.get('key')!r} repeats a threshold version")
    return max(thresholds, key=lambda threshold: threshold["version"])


def evaluate_fixture(fixture: dict) -> tuple[dict, list[str]]:
    gaps: list[str] = []
    if fixture.get("schema_version") != "data-quality/v1":
        gaps.append("fixture schema_version is not data-quality/v1")
    records = fixture.get("records")
    if not isinstance(records, dict):
        gaps.append("fixture records must be an object of target tables")
        records = {}
    rules = fixture.get("rules")
    if not isinstance(rules, list) or not rules:
        gaps.append("fixture rules must be a non-empty array")
        rules = []
    for rule in rules:
        key = rule.get("key", "")
        if not key:
            gaps.append("fixture rule has no key")
            continue
        if not str(rule.get("owner", "")).strip():
            gaps.append(f"fixture rule {key} has no owner")
        try:
            latest_threshold(rule)
        except ValueError as error:
            gaps.append(str(error))

    measures = []
    for rule in rules:
        if not rule.get("key") or not rule.get("thresholds"):
            continue
        try:
            value = compute_measure(rule, records)
            threshold = latest_threshold(rule)
        except ValueError as error:
            gaps.append(str(error))
            continue
        comparison = threshold["comparison"]
        if comparison not in COMPARISONS:
            gaps.append(f"rule {rule['key']} has unknown comparison {comparison!r}")
            continue
        threshold_value = float(threshold["value"])
        compliant = passes(comparison, value, threshold_value)
        measures.append(
            {
                "rule_id": rule.get("id", rule["key"]),
                "key": rule["key"],
                "kind": rule["kind"],
                "target_table": rule["target_table"],
                "target_column": rule.get("target_column"),
                "systemic": bool(rule.get("systemic", False)),
                "value": value,
                "comparison": comparison,
                "threshold_value": threshold_value,
                "threshold_version": threshold["version"],
                "breached": not compliant,
            }
        )

    incidents = fixture.get("incidents", [])
    if not isinstance(incidents, list):
        gaps.append("fixture incidents must be an array")
        incidents = []
    by_key = {measure["key"]: measure for measure in measures}
    for incident in incidents:
        ident = incident.get("id", "?")
        if not str(incident.get("owner", "")).strip():
            gaps.append(f"incident {ident} has no owner")
        status = incident.get("status")
        if status not in ("open", "closed"):
            gaps.append(f"incident {ident} status {status!r} is not open or closed")
        if status == "closed" and not str(incident.get("resolution", "")).strip():
            gaps.append(f"closed incident {ident} has no resolution")
        if status == "closed" and incident.get("systemic") and not str(incident.get("kata_id", "")).strip():
            gaps.append(f"systemic closed incident {ident} does not link a kata (DATA-GOV.4)")
        observed = incident.get("observed")
        if not isinstance(observed, dict):
            gaps.append(f"incident {ident} has no observed breach evidence")
            continue
        rule_key = incident.get("rule_key")
        measure = by_key.get(rule_key)
        if measure is None:
            gaps.append(f"incident {ident} names unknown rule {rule_key!r}")
            continue
        for field in ("value", "comparison", "threshold_value", "threshold_version"):
            if observed.get(field) != measure[field]:
                gaps.append(
                    f"incident {ident} observed {field} {observed.get(field)!r} disagrees with "
                    f"the read-time measure {measure[field]!r}"
                )
        if status == "open" and not measure["breached"]:
            gaps.append(f"open incident {ident} names a rule that did not breach")
        if incident.get("systemic") != measure["systemic"]:
            gaps.append(f"incident {ident} systemic flag disagrees with rule {rule_key}")

    for measure in measures:
        if not measure["breached"]:
            continue
        matching = [
            incident
            for incident in incidents
            if incident.get("rule_key") == measure["key"]
            and isinstance(incident.get("observed"), dict)
            and incident["observed"].get("value") == measure["value"]
            and incident["observed"].get("threshold_version") == measure["threshold_version"]
        ]
        if not matching:
            gaps.append(
                f"breached rule {measure['key']} names no recorded data incident with the "
                f"observed value {measure['value']} and threshold version "
                f"{measure['threshold_version']} (DATA-GOV.3)"
            )
    return {"measures": measures, "incidents": incidents}, gaps


def action_blocks(source: str) -> dict[str, str]:
    blocks: dict[str, str] = {}
    for match in re.finditer(r"#\[crate::action\((.*?)\)\]", source, flags=re.S):
        body = match.group(1)
        name = re.search(r'name\s*=\s*"([^"]+)"', body)
        if name:
            blocks[name.group(1)] = body
    return blocks


def action_source_gaps(source: str) -> list[str]:
    gaps: list[str] = []
    blocks = action_blocks(source)
    for name in sorted(set(EXPECTED_ACTIONS) - set(blocks)):
        gaps.append(f"action {name} is not declared in {ACTIONS_SRC}")
    for name in sorted(set(blocks) - set(EXPECTED_ACTIONS)):
        gaps.append(f"action {name} is unexpected in {ACTIONS_SRC}")
    for name, (effect, scope) in EXPECTED_ACTIONS.items():
        body = blocks.get(name)
        if body is None:
            continue
        for token in (
            'kind = "internal"',
            f'effect = "{effect}"',
            f'scopes = ["{scope}"]',
            'confirm = "none"',
            'tenancy = "tenant"',
        ):
            if token not in body:
                gaps.append(f"action {name} declaration lacks {token}")
    for token in ("http://", "https://", "/api/"):
        if token in source:
            gaps.append(f"{ACTIONS_SRC} must not add a private endpoint ({token})")
    return gaps


def store_source_gaps(source: str) -> list[str]:
    gaps: list[str] = []
    for token in (
        "count(*)",
        "count(",
        "IS NULL",
        "information_schema.columns",
        "data_quality_rule",
        "data_quality_threshold",
        "data_incident",
        "measure_rule_tx",
        "insert_incident_tx",
        "find_open_incident_for_rule_tx",
        "kata_id",
        "project_register_item_id",
    ):
        if token not in source:
            gaps.append(f"{STORE_SRC} lacks {token!r} (read-time measure or incident link)")
    for token in ("measure_value", "data_quality_measure", "data_metric", "stored_value"):
        if token in source:
            gaps.append(f"{STORE_SRC} names a stored measure ({token!r}); D37 forbids it")
    return gaps


def migration_gaps(text: str) -> list[str]:
    gaps = migration_table_gaps(migration_tables(text))
    for table in EXPECTED_TABLES:
        for token in (
            f"ALTER TABLE {table} FORCE ROW LEVEL SECURITY",
            f"CREATE POLICY tenant_isolation ON {table}",
            f"COMMENT ON TABLE {table}",
            "REFERENCES tenant (id)",
        ):
            if token not in text:
                gaps.append(f"migration {MIGRATION} lacks {token!r} for `{table}`")
    for token in (
        "UNIQUE (tenant_id, rule_id, version)",
        "REFERENCES kata (id)",
        "REFERENCES project_register_item (id)",
        "data_incident_systemic_kata",
        "kata_id",
        "project_register_item_id",
    ):
        if token not in text:
            gaps.append(f"migration {MIGRATION} lacks {token!r}")
    return gaps


def catalogue_gaps(catalogue: dict) -> list[str]:
    gaps: list[str] = []
    entities = catalogue.get("entities", [])
    glossary = {entry.get("term") for entry in catalogue.get("glossary", [])}
    created = [entry for entry in entities if entry.get("created_in") == "0202_data_quality.sql"]
    names = {entry.get("table") for entry in created}
    expected = set(EXPECTED_TABLES)
    for table in sorted(expected - names):
        gaps.append(f"catalogue has no entity created in 0202_data_quality.sql for `{table}`")
    for table in sorted(names - expected):
        gaps.append(f"catalogue names unexpected unit table `{table}`")
    for entry in created:
        table = entry.get("table", "?")
        if metric_like(table):
            gaps.append(f"catalogue adds stored metric-like table `{table}`; D37 forbids it")
        for field in AUTHORED_TABLE_FIELDS:
            if not str(entry.get(field, "")).strip():
                gaps.append(f"catalogue table `{table}` lacks authored {field}")
        if entry.get("glossary_term") not in glossary:
            gaps.append(f"catalogue table `{table}` names unknown glossary term")
        for column in entry.get("columns", []):
            name = column.get("name", "?")
            for field in AUTHORED_COLUMN_FIELDS:
                if not str(column.get(field, "")).strip():
                    gaps.append(f"catalogue column `{table}.{name}` lacks authored {field}")
            if column.get("glossary_term") not in glossary:
                gaps.append(f"catalogue column `{table}.{name}` names unknown glossary term")
    return gaps


def check_repository(root: Path, fixture_path: Path) -> list[str]:
    gaps: list[str] = []
    migration_path = root / MIGRATION
    if not migration_path.exists():
        gaps.append(f"migration {MIGRATION} is absent")
        migration_text = ""
    else:
        migration_text = migration_path.read_text(encoding="utf-8")
        gaps.extend(migration_gaps(migration_text))

    catalogue_path = root / CATALOGUE
    if not catalogue_path.exists():
        gaps.append(f"catalogue {CATALOGUE} is absent")
    else:
        catalogue = json.loads(catalogue_path.read_text(encoding="utf-8"))
        gaps.extend(catalogue_gaps(catalogue))
        if migration_text:
            catalogue_unit = {
                entry.get("table")
                for entry in catalogue.get("entities", [])
                if entry.get("created_in") == "0202_data_quality.sql"
            }
            if migration_tables(migration_text) != catalogue_unit:
                gaps.append(
                    "the 0202 migration table set and the catalogue's 0202 entities disagree: "
                    f"{sorted(migration_tables(migration_text))} vs {sorted(catalogue_unit)}"
                )

    actions_path = root / ACTIONS_SRC
    if not actions_path.exists():
        gaps.append(f"{ACTIONS_SRC} is absent")
    else:
        gaps.extend(action_source_gaps(actions_path.read_text(encoding="utf-8")))

    store_path = root / STORE_SRC
    if not store_path.exists():
        gaps.append(f"{STORE_SRC} is absent")
    else:
        gaps.extend(store_source_gaps(store_path.read_text(encoding="utf-8")))

    if not fixture_path.exists():
        gaps.append(f"fixture {fixture_path} is absent")
    else:
        fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
        _model, fixture_gaps = evaluate_fixture(fixture)
        gaps.extend(fixture_gaps)
    return gaps


def self_test() -> int:
    fixture = {
        "schema_version": "data-quality/v1",
        "rules": [
            {
                "key": "r1", "kind": "not_null", "target_table": "t", "target_column": "c",
                "owner": "owner", "systemic": False,
                "thresholds": [
                    {"version": 1, "comparison": "lte", "value": 1},
                    {"version": 2, "comparison": "lte", "value": 0},
                ],
            },
            {
                "key": "r2", "kind": "row_count", "target_table": "t", "target_column": None,
                "owner": "owner", "systemic": True,
                "thresholds": [{"version": 1, "comparison": "gte", "value": 5}],
            },
        ],
        "records": {"t": [{"c": None}, {"c": None}, {"c": "x"}]},
        "incidents": [],
    }
    model, gaps = evaluate_fixture(fixture)
    measure = {item["key"]: item for item in model["measures"]}
    assert measure["r1"]["value"] == 2.0 and measure["r1"]["breached"]
    assert measure["r1"]["threshold_version"] == 2, "the newest threshold version is used"
    assert measure["r2"]["value"] == 3.0 and measure["r2"]["breached"]
    assert any("breached rule r1 names no recorded data incident" in gap for gap in gaps), gaps
    assert any("breached rule r2 names no recorded data incident" in gap for gap in gaps), gaps

    # comparisons
    for comparison, expected in [
        ("lt", False), ("lte", True), ("gt", False), ("gte", True), ("eq", True), ("ne", False)
    ]:
        assert passes(comparison, 5.0, 5.0) is expected, comparison

    # unique counts duplicate non-NULL values
    unique = {
        "key": "u", "kind": "unique", "target_table": "t", "target_column": "c",
        "owner": "owner", "systemic": False,
        "thresholds": [{"version": 1, "comparison": "lte", "value": 0}],
    }
    assert compute_measure(unique, {"t": [{"c": "a"}, {"c": "a"}, {"c": None}]}) == 1.0

    # a matching open incident satisfies the breach
    fixture["incidents"] = [
        {
            "id": "i1", "rule_key": "r1", "kind": "quality_breach", "systemic": False,
            "status": "open", "owner": "owner",
            "observed": {"value": 2.0, "comparison": "lte", "threshold_value": 0.0,
                         "threshold_version": 2},
        },
        {
            "id": "i2", "rule_key": "r2", "kind": "quality_breach", "systemic": True,
            "status": "closed", "owner": "owner", "resolution": "fixed",
            "kata_id": "kata-1",
            "observed": {"value": 3.0, "comparison": "gte", "threshold_value": 5.0,
                         "threshold_version": 1},
        },
    ]
    model, gaps = evaluate_fixture(fixture)
    assert not gaps, gaps
    assert len(model["measures"]) == 2

    # DATA-GOV.4: a systemic closed incident without a kata is refused
    fixture["incidents"][1].pop("kata_id")
    _model, gaps = evaluate_fixture(fixture)
    assert any("does not link a kata" in gap for gap in gaps), gaps

    # no stored metric table (D37)
    assert migration_table_gaps({"data_quality_rule", "data_quality_threshold", "data_incident"}) == []
    assert any(
        "stored metric-like table" in gap
        for gap in migration_table_gaps(
            {"data_quality_rule", "data_quality_threshold", "data_incident", "data_quality_measure"}
        )
    )
    assert metric_like("data_quality_measure") and not metric_like("data_incident")

    blocks = action_blocks(
        '#[crate::action(\n name = "data.incident_list",\n kind = "internal",\n'
        ' effect = "read",\n scopes = ["governance:read"],\n confirm = "none",\n'
        ' tenancy = "tenant"\n)]\nasync fn x() {}\n'
    )
    assert set(blocks) == {"data.incident_list"}
    assert action_source_gaps(
        '#[crate::action(name = "data.incident_list", kind = "internal", effect = "read", '
        'scopes = ["governance:read"], confirm = "none", tenancy = "tenant")]'
    ), "missing declared actions must be a gap"
    print("self-test: all cases pass")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="check the repository")
    parser.add_argument("--read-model", action="store_true", help="evaluate the fixture")
    parser.add_argument("--self-test", action="store_true", help="run the pure fixture matrix")
    parser.add_argument("--root", default=str(ROOT))
    parser.add_argument("--fixture", default=None)
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.check and not args.read_model:
        parser.error("one of --check, --read-model or --self-test is required")
    root = Path(args.root)
    fixture_path = Path(args.fixture) if args.fixture else root / DEFAULT_FIXTURE
    if args.read_model:
        if not fixture_path.exists():
            print(f"FAIL: fixture {fixture_path} is absent", file=sys.stderr)
            return 1
        fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
        model, gaps = evaluate_fixture(fixture)
        model["gaps"] = gaps
        print(json.dumps(model, indent=2, sort_keys=True))
        if gaps:
            for gap in gaps:
                print(f"FAIL: {gap}", file=sys.stderr)
            return 1
        return 0
    gaps = check_repository(root, fixture_path)
    for gap in gaps:
        print(f"FAIL: {gap}")
    if gaps:
        print(f"data quality: {len(gaps)} gap(s)", file=sys.stderr)
        return 1
    print("data quality: rules, read-time measures, incidents, catalogue and fixture clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
