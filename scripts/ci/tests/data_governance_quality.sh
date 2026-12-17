#!/usr/bin/env bash
# conveyor#2782 P2 — data quality rules, read-time measures and data incidents (H1-D2, DA-R10).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/data_governance_quality.sh
# Reads committed files and fixtures only: no network, no clock, no database.
#
# @verify=DATA-GOV.3  a quality rule is measured read time from rows, the threshold is
#                     versioned, and a breach names a recorded data incident; no stored metric
#                     table is added (SPEC_V2 D37)
# @verify=DATA-GOV.4  a systemic breach's incident closes linking a kata (the improvement
#                     path), and the unit's migration/catalogue add no metric table
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

CHECK="scripts/check-data-quality.py"
FIXTURE="scripts/ci/tests/fixtures/data-governance/quality_rules.json"
MIGRATION="migrations/0203_data_quality.sql"
ACTION_SRC="crates/actions/src/data_quality.rs"
STORE_SRC="crates/store/src/data_quality.rs"
CATALOGUE="docs/design/architecture/data-entities.json"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/data-governance-quality.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s %s\n' "$1" "$2"; }
bad() { fail=$((fail + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }

# The unit's migration and catalogue table set: exactly the rule, threshold and incident
# tables; no metric/measure table and no stored measure column on the rule.
no_stored_metric() {
  python3 -I - "$MIGRATION" "$CATALOGUE" <<'PY'
import json, re, sys

migration = open(sys.argv[1], encoding="utf-8").read()
stripped = re.sub(r"--[^\n]*", "", migration)
stripped = re.sub(r"/\*.*?\*/", "", stripped, flags=re.S)
tables = set(re.findall(r"CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?([a-z_][a-z0-9_]*)", stripped, re.I))
expected = {"data_quality_rule", "data_quality_threshold", "data_incident"}
if tables != expected:
    print(f"migration 0203 table set is {sorted(tables)}, expected {sorted(expected)}")
    sys.exit(1)
for table in tables:
    if "metric" in table or "measure" in table:
        print(f"migration adds stored metric-like table {table}")
        sys.exit(1)

catalogue = json.load(open(sys.argv[2], encoding="utf-8"))
unit = [e for e in catalogue.get("entities", []) if e.get("created_in") == "0203_data_quality.sql"]
names = {e.get("table") for e in unit}
if names != expected:
    print(f"catalogue 0203 entity set is {sorted(names)}, expected {sorted(expected)}")
    sys.exit(1)
for entry in unit:
    table = entry["table"]
    if "metric" in table or "measure" in table:
        print(f"catalogue 0203 adds stored metric-like table {table}")
        sys.exit(1)
    columns = {c.get("name") for c in entry.get("columns", [])}
    forbidden = columns & {"value", "measure", "measure_value", "measured_value", "score"}
    if forbidden:
        print(f"{table} carries a stored measure column: {sorted(forbidden)}")
        sys.exit(1)
PY
}

# ── DATA-GOV.3 — seeded rule measured read time; breach names a recorded incident ────────
if python3 -I "$CHECK" --read-model --fixture "$FIXTURE" >"$TMP/read-model.json" 2>"$TMP/read-model.err"; then
  if python3 -I - "$TMP/read-model.json" "$FIXTURE" <<'PY'
import json, sys
model = json.load(open(sys.argv[1], encoding="utf-8"))
fixture = json.load(open(sys.argv[2], encoding="utf-8"))
measures = {m["key"]: m for m in model.get("measures", [])}
rule = measures.get("project_repo_url_not_null")
if rule is None:
    print("the seeded not_null rule was not measured")
    sys.exit(1)
checks = [
    rule["kind"] == "not_null",
    rule["target_table"] == "project",
    rule["target_column"] == "repo_url",
    rule["value"] == 2.0,
    rule["threshold_version"] == 2,
    rule["comparison"] == "lte",
    rule["threshold_value"] == 0.0,
    rule["breached"] is True,
]
if not all(checks):
    print("measure mismatch:", rule)
    sys.exit(1)
# The value is recomputed from the rows: changing the fixture rows changes the value.
records = fixture["records"]["project"]
nulls = sum(1 for row in records if row.get("repo_url") is None)
if float(nulls) != rule["value"]:
    print(f"measured value {rule['value']} is not the row-derived null count {nulls}")
    sys.exit(1)
# The breach names the recorded incident with the observed value and threshold version.
incidents = [i for i in model.get("incidents", []) if i.get("rule_key") == rule["key"]]
if len(incidents) != 1:
    print(f"expected one recorded incident for {rule['key']}, found {len(incidents)}")
    sys.exit(1)
incident = incidents[0]
observed = incident.get("observed", {})
if not (
    incident["status"] == "open"
    and incident["kind"] == "quality_breach"
    and incident["owner"] == fixture["rules"][0]["owner"]
    and observed.get("value") == rule["value"]
    and observed.get("threshold_version") == rule["threshold_version"]
    and observed.get("comparison") == rule["comparison"]
    and observed.get("threshold_value") == rule["threshold_value"]
):
    print("incident mismatch:", incident)
    sys.exit(1)
if not model.get("measures"):
    print("no measure returned")
    sys.exit(1)
PY
  then
    if no_stored_metric >/dev/null 2>"$TMP/metric.err" \
      && python3 -I "$CHECK" --check >/dev/null 2>"$TMP/check.err" \
      && python3 -I - "$ACTION_SRC" "$STORE_SRC" "$MIGRATION" <<'PY'
import pathlib, sys
actions = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
store = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
migration = pathlib.Path(sys.argv[3]).read_text(encoding="utf-8")
checks = [
    'name = "data.quality_rule_measure"' in actions,
    'insert_incident_tx' in actions,
    'find_open_incident_for_rule_tx' in actions,
    '"quality_breach"' in actions,
    'measure_rule_tx' in store,
    'count(*) FILTER (WHERE' in store,
    'IS NULL' in store,
    'data_incident' in migration,
]
if not all(checks):
    print("read-time measure / incident recording source check failed:", checks)
    sys.exit(1)
PY
    then
      ok "DATA-GOV.3" "a quality rule is measured read time from rows with no stored metric table and the breach names a recorded data incident"
    else
      cat "$TMP/metric.err" "$TMP/check.err" 2>/dev/null || true
      bad "DATA-GOV.3" "the stored-metric or read-time measure check failed"
    fi
  else
    bad "DATA-GOV.3" "the read-time measure or incident fixture check failed"
  fi
else
  cat "$TMP/read-model.err" 2>/dev/null || true
  bad "DATA-GOV.3" "evaluating the quality fixture failed"
fi

# ── DATA-GOV.4 — systemic breach closes linking a kata; no metric table added ───────────
if python3 -I "$CHECK" --read-model --fixture "$FIXTURE" >"$TMP/read-model4.json" 2>"$TMP/read-model4.err"; then
  if python3 -I - "$TMP/read-model4.json" <<'PY'
import json, sys
model = json.load(open(sys.argv[1], encoding="utf-8"))
measures = {m["key"]: m for m in model.get("measures", [])}
rule = measures.get("project_row_count_min")
if rule is None:
    print("the systemic row_count rule was not measured")
    sys.exit(1)
if not (
    rule["kind"] == "row_count"
    and rule["systemic"] is True
    and rule["value"] == 3.0
    and rule["comparison"] == "gte"
    and rule["threshold_value"] == 5.0
    and rule["breached"] is True
):
    print("systemic measure mismatch:", rule)
    sys.exit(1)
closed = [
    i for i in model.get("incidents", [])
    if i.get("rule_key") == rule["key"] and i.get("status") == "closed"
]
if len(closed) != 1:
    print(f"expected one closed incident for {rule['key']}, found {len(closed)}")
    sys.exit(1)
incident = closed[0]
if not (
    incident.get("systemic") is True
    and isinstance(incident.get("kata_id"), str)
    and incident["kata_id"].strip() != ""
    and isinstance(incident.get("resolution"), str)
    and incident["resolution"].strip() != ""
):
    print("systemic closed incident does not link a kata:", incident)
    sys.exit(1)
PY
  then
    if no_stored_metric >/dev/null 2>"$TMP/metric4.err" \
      && python3 -I "$CHECK" --self-test >/dev/null 2>"$TMP/selftest.err" \
      && python3 -I "$CHECK" --check >/dev/null 2>"$TMP/check4.err" \
      && python3 -I - "$MIGRATION" "$ACTION_SRC" "$STORE_SRC" <<'PY'
import pathlib, sys
migration = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
actions = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
store = pathlib.Path(sys.argv[3]).read_text(encoding="utf-8")
checks = [
    "REFERENCES kata (id)" in migration,
    "REFERENCES project_register_item (id)" in migration,
    "data_incident_systemic_kata" in migration,
    "kata_id" in migration,
    'name = "data.incident_close"' in actions,
    "systemic_incident_requires_kata" in actions,
    "kata_id" in actions,
    "close_incident_tx" in store,
    "kata_id = COALESCE" in store,
]
if not all(checks):
    print("kata link / systemic close source check failed:", checks)
    sys.exit(1)
PY
    then
      ok "DATA-GOV.4" "a systemic breach's incident closes linking a kata through the improvement path and the unit adds no metric table"
    else
      cat "$TMP/metric4.err" "$TMP/selftest.err" "$TMP/check4.err" 2>/dev/null || true
      bad "DATA-GOV.4" "the kata link or no-metric-table check failed"
    fi
  else
    bad "DATA-GOV.4" "the systemic breach fixture check failed"
  fi
else
  cat "$TMP/read-model4.err" 2>/dev/null || true
  bad "DATA-GOV.4" "evaluating the systemic fixture failed"
fi

echo "data_governance_quality: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
