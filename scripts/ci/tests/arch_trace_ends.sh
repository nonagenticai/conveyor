#!/usr/bin/env bash
# conveyor#3148 — C-U2: trace_link END_TYPES 10->18 and the trace_link.meta column (R-17).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_trace_ends.sh CU2.1
#   bash scripts/ci/tests/arch_trace_ends.sh CU2.2
#   bash scripts/ci/tests/arch_trace_ends.sh CU2.3
#   bash scripts/ci/tests/arch_trace_ends.sh CU2.4
#   bash scripts/ci/tests/arch_trace_ends.sh CU2.5
#   bash scripts/ci/tests/arch_trace_ends.sh CU2.6
# Reads committed files only: no network, no clock, no database.
#
# @verify=CU2.1 an outcome model_element traces to a benefit_profile (`realises`) and
#                 models.traceability counts one outgoing edge for the element.
# @verify=CU2.2 END_TYPES holds 21 end types including the eleven new ends, and each maps to its
#                 table through end_table.
# @verify=CU2.3 a missing or foreign end (404) and an unknown end type (422 naming the allowed
#                 end types) are refused without writing a trace_link row.
# @verify=CU2.4 a capability row, a strategy_set and a campaign trace to model elements, and
#                 trace_links.list reads the edges in both directions.
# @verify=CU2.5 existing governed_asset -> card trace links read back unchanged and the
#                 migration is additive only.
# @verify=CU2.6 trace_link.meta round-trips through trace_links.create/list, migration 0233
#                 adds the nullable jsonb column with default '{}', and no
#                 architecture_artifact_entry trace end exists.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
case "$scenario" in
  CU2.1 | CU2.2 | CU2.3 | CU2.4 | CU2.5 | CU2.6) ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_trace_ends.sh CU2.1|CU2.2|CU2.3|CU2.4|CU2.5|CU2.6" >&2
    exit 2
    ;;
esac

python3 -I - "$scenario" <<'PY'
import json
import re
import sys

scenario = sys.argv[1]
errors = []


def read(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return handle.read()
    except OSError as error:
        errors.append(f"{path} is unreadable: {error}")
        return ""


def fail_if_errors():
    if errors:
        for error in errors:
            print("FAIL:", error)
        print(f"arch_trace_ends {scenario}: FAIL")
        sys.exit(1)


STORE = "crates/store/src/trace_link.rs"
ACTION = "crates/actions/src/governance/trace.rs"
VIEWS = "crates/actions/src/governance/views.rs"
MODEL = "crates/store/src/model.rs"
LINEAGE = "crates/store/src/lineage.rs"
MIGRATION = "migrations/0233_trace_link_meta.sql"
LEDGER = "crates/store/src/migrate.rs"
TESTS = "crates/actions/tests/trace_link_ends.rs"
LOCK = "served-spec.lock.json"
ACTIONS_DUMP = "docs/design/data/actions.json"

legacy_map = {
    "governed_asset": "governed_asset",
    "card": "card",
    "project": "project",
    "document": "document",
    "feature": "feature",
    "architecture_artifact": "architecture_artifact",
    "run": "run",
    "step": "run_step",
    "artefact": "runner_artefact",
    "evidence": "tool_call",
}
new_map = {
    "model_element": "model_element",
    "benefit_profile": "benefit_profile",
    "programme": "programme",
    "capability": "capability",
    "value_stream": "value_stream",
    "nonfunctional_requirement": "nonfunctional_requirement",
    "strategy_set": "strategy_set",
    "campaign": "campaign",
    "architecture_contract": "architecture_contract",
    "wbs_node": "wbs_node",
    "approval": "approval",
}
expected_map = {**legacy_map, **new_map, "architecture_contract": "architecture_contract"}


def parse_end_types(text):
    match = re.search(
        r"pub\s+const\s+END_TYPES:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\];",
        text,
        re.S,
    )
    if not match:
        errors.append("crates/store/src/trace_link.rs has no END_TYPES const array")
        return None, []
    declared = int(match.group(1))
    names = re.findall(r'"([^"]+)"', match.group(2))
    return declared, names


def parse_end_table(text):
    match = re.search(
        r"fn\s+end_table\(end_type:\s*&str\)\s*->\s*Option<&'static\s+str>\s*\{(.*?)\n\}",
        text,
        re.S,
    )
    if not match:
        errors.append("crates/store/src/trace_link.rs has no end_table function")
        return {}
    arms = dict(re.findall(r'"([^"]+)"\s*=>\s*Some\("([^"]+)"\)', match.group(1)))
    return arms


def strip_sql_comments(text):
    return "\n".join(line.split("--", 1)[0] for line in text.splitlines())


def require(condition, message):
    if not condition:
        errors.append(message)


store_text = read(STORE)
action_text = read(ACTION)
views_text = read(VIEWS)
test_text = read(TESTS)
migration_text = read(MIGRATION)
ledger_text = read(LEDGER)

declared_len, end_types = parse_end_types(store_text)
end_table = parse_end_table(store_text)
migration_sql = strip_sql_comments(migration_text)

if scenario == "CU2.1":
    require("model_element" in end_types, "END_TYPES admits model_element")
    require("benefit_profile" in end_types, "END_TYPES admits benefit_profile")
    require(
        end_table.get("model_element") == "model_element",
        "end_table maps model_element -> model_element",
    )
    require(
        end_table.get("benefit_profile") == "benefit_profile",
        "end_table maps benefit_profile -> benefit_profile",
    )
    model_text = read(MODEL)
    require(
        "from_type = 'model_element'" in model_text
        and "to_type = 'model_element'" in model_text,
        "models.traceability's trace_counts_tx counts model_element on both ends",
    )
    require(
        "check_end_type(\"from_type\"" in action_text
        and "check_end_type(\"to_type\"" in action_text,
        "trace_links.create checks both end types against END_TYPES",
    )
    require(
        "async fn model_element_to_benefit_profile_traces_and_traceability_counts_it("
        in test_text,
        "the CU2.1 test is present in crates/actions/tests/trace_link_ends.rs",
    )
    require(
        '"models.traceability"' in test_text
        and '"model_element"' in test_text
        and '"benefit_profile"' in test_text
        and '"realises"' in test_text
        and 'element["outgoing"], 1' in test_text,
        "the CU2.1 test asserts model_element -> benefit_profile realises and one outgoing edge",
    )

elif scenario == "CU2.2":
    require(declared_len == 21, f"END_TYPES declares [&str; 21], got {declared_len}")
    require(len(end_types) == 21, f"END_TYPES lists 21 values, got {len(end_types)}")
    require(len(set(end_types)) == len(end_types), "END_TYPES has no duplicates")
    require(
        set(end_types) == set(expected_map),
        "END_TYPES is exactly the 21 expected ends: "
        f"missing={sorted(set(expected_map) - set(end_types))}, "
        f"extra={sorted(set(end_types) - set(expected_map))}",
    )
    for end, table in expected_map.items():
        require(
            end_table.get(end) == table,
            f"end_table maps {end} -> {table}, got {end_table.get(end)!r}",
        )
    require(
        set(end_table) == set(expected_map),
        f"end_table has exactly the 21 arms, got off-list {sorted(set(end_table) - set(expected_map))}",
    )
    require(
        "fn end_types_and_end_table_admit_the_twenty_one_ends()" in store_text,
        "the store unit test for END_TYPES/end_table is present",
    )
    require(
        "async fn end_types_admit_the_twenty_one_ends_with_their_tables()" in test_text,
        "the CU2.2 integration test is present",
    )

elif scenario == "CU2.3":
    require(
        'check_end_type("from_type", &input.from_type)?;' in action_text
        and 'check_end_type("to_type", &input.to_type)?;' in action_text,
        "trace_links.create checks from_type and to_type before writing",
    )
    require(
        "END_TYPES.contains(&end_type)" in action_text,
        "check_end_type validates against END_TYPES",
    )
    require(
        "is not a trace end type; expected one of" in action_text
        and 'END_TYPES.join(", ")' in action_text,
        "the unknown-type refusal names the allowed end types",
    )
    require(
        "TraceLinkStoreError::EndNotFound" in action_text
        and "404" in action_text
        and '"not_found"' in action_text,
        "a missing or foreign end is a 404 not_found through the action",
    )
    require(
        "fn ensure_end_tx(" in store_text
        and "end_table(end_type)" in store_text
        and "WHERE tenant_id = $1 AND id = $2" in store_text,
        "the store resolves each end's table inside the caller's tenant",
    )
    require(
        "TraceLinkStoreError::EndNotFound { side, id }" in store_text,
        "an end outside the tenant is EndNotFound",
    )
    for end in new_map:
        require(
            f'"{end}"' in store_text,
            f"the store's error/whitelist text names {end}",
        )
    require(
        "async fn foreign_missing_and_unknown_ends_are_refused_without_a_row()"
        in test_text,
        "the CU2.3 integration test is present",
    )
    require(
        "trace_link_count(&pg, seeded.tenant_id).await, 0" in test_text
        and "SELECT count(*) FROM trace_link" in test_text,
        "the CU2.3 test asserts no trace_link row is written",
    )
    require(
        'foreign.status, 404' in test_text
        and "missing.status, 404" in test_text
        and "unknown.status, 422" in test_text
        and "invalid_value" in test_text,
        "the CU2.3 test asserts 404 for foreign/missing and 422 invalid_value for unknown",
    )

elif scenario == "CU2.4":
    for end in ("capability", "strategy_set", "campaign", "model_element"):
        require(end in end_types, f"END_TYPES admits {end}")
        require(
            end_table.get(end) == end,
            f"end_table maps {end} -> {end}",
        )
    require(
        "from_id = $3" in store_text
        and "to_id = $5" in store_text
        and "$2::text IS NULL OR from_type = $2" in store_text
        and "$4::text IS NULL OR to_type = $4" in store_text,
        "list_trace_links_tx filters by either end (from or to)",
    )
    require(
        "from_id: input.from_id" in action_text and "to_id: input.to_id" in action_text,
        "trace_links.list passes both ends into TraceFilter",
    )
    require(
        "async fn capability_strategy_set_and_campaign_trace_to_model_elements()"
        in test_text,
        "the CU2.4 integration test is present",
    )
    require(
        '"from_type": "capability"' in test_text
        and '"from_type": "strategy_set"' in test_text
        and '"from_type": "campaign"' in test_text
        and '"to_type": "model_element"' in test_text
        and '"kind": "traces"' in test_text
        and '"kind": "realises"' in test_text,
        "the CU2.4 test links capability/strategy_set/campaign -> model_element with the right kinds",
    )
    require(
        '"from_type": "capability", "from_id": ends.capability' in test_text
        and '"to_type": "model_element", "to_id": capability_element' in test_text,
        "the CU2.4 test lists the capability edge from both ends",
    )

elif scenario == "CU2.5":
    require(declared_len == 21 and len(end_types) == 21, "END_TYPES holds 21 ends")
    for end, table in legacy_map.items():
        require(end in end_types, f"END_TYPES keeps the legacy end {end}")
        require(
            end_table.get(end) == table,
            f"the legacy mapping {end} -> {table} is unchanged",
        )
    require(
        "ALTER TABLE trace_link" in migration_sql
        and re.search(
            r"ADD\s+COLUMN\s+meta\s+jsonb\s+DEFAULT\s+'\{\}'::jsonb", migration_sql
        ),
        "0233 adds the trace_link.meta jsonb column with default '{}'",
    )
    require(
        not re.search(
            r"\b(DROP|RENAME|TRUNCATE|DELETE|UPDATE)\b|\bALTER\s+COLUMN\b",
            migration_sql,
            re.I,
        ),
        "0233 is additive only (no DROP/RENAME/TRUNCATE/DELETE/UPDATE/ALTER COLUMN)",
    )
    for column in ("id", "from_type", "from_id", "to_type", "to_id", "kind", "meta", "created_at"):
        require(
            re.search(rf"\b{column}\b", re.search(r"const COLUMNS: &str = \"(.*?)\";", store_text, re.S).group(1))
            if re.search(r"const COLUMNS: &str = \"(.*?)\";", store_text, re.S)
            else False,
            f"TraceLinkRecord COLUMNS selects {column}",
        )
    require(
        "COALESCE(meta, '{}'::jsonb) AS meta" in store_text,
        "the store reads a NULL meta as '{}'",
    )
    require(
        "async fn existing_governed_asset_trace_links_are_unchanged()" in test_text,
        "the CU2.5 integration test is present",
    )
    require(
        'row["from_type"], "governed_asset"' in test_text
        and 'row["to_type"], "card"' in test_text
        and 'row["kind"], "traces"' in test_text
        and 'row["meta"]' in test_text,
        "the CU2.5 test reads a governed_asset -> card row back unchanged",
    )

elif scenario == "CU2.6":
    require(
        "ALTER TABLE trace_link" in migration_sql
        and re.search(
            r"ADD\s+COLUMN\s+meta\s+jsonb\s+DEFAULT\s+'\{\}'::jsonb", migration_sql
        ),
        "0233 adds trace_link.meta jsonb DEFAULT '{}'::jsonb",
    )
    add_clause = re.search(
        r"ADD\s+COLUMN\s+meta\s+jsonb([^;]*);", migration_sql, re.S
    )
    require(
        add_clause is not None and "NOT NULL" not in add_clause.group(1).upper(),
        "trace_link.meta is nullable",
    )
    require(
        '(233, "trace link meta".to_owned())' in ledger_text,
        "the migration ledger embeds (233, \"trace link meta\")",
    )
    require(
        "architecture_artifact_entry" not in end_types
        and "architecture_artifact_entry" not in end_table
        and "architecture_artifact_entry" not in migration_sql,
        "no architecture_artifact_entry trace end exists",
    )
    new_struct = re.search(r"pub struct NewTraceLink \{(.*?)\n\}", store_text, re.S)
    record_struct = re.search(r"pub struct TraceLinkRecord \{(.*?)\n\}", store_text, re.S)
    create_in = re.search(r"pub struct TraceLinkCreateIn \{(.*?)\n\}", views_text, re.S)
    out_struct = re.search(r"pub struct TraceLinkOut \{(.*?)\n\}", views_text, re.S)
    require(
        new_struct is not None and "pub meta: serde_json::Value" in new_struct.group(1),
        "NewTraceLink carries meta",
    )
    require(
        record_struct is not None and "pub meta: serde_json::Value" in record_struct.group(1),
        "TraceLinkRecord carries meta",
    )
    require(
        create_in is not None
        and "pub meta: Option<Value>" in create_in.group(1)
        and '#[serde(default, skip_serializing_if = "Option::is_none")]' in create_in.group(1),
        "TraceLinkCreateIn accepts optional meta",
    )
    require(
        out_struct is not None and "pub meta: Value" in out_struct.group(1),
        "TraceLinkOut returns meta",
    )
    require(
        "meta: record.meta.clone()" in action_text,
        "trace_link_out returns record.meta",
    )
    require(
        "Some(meta) if meta.is_object()" in action_text
        and 'invalid(\n                "meta"' in action_text
        and "input.meta" in action_text,
        "trace_links.create validates and writes input.meta",
    )
    inserts = re.findall(r"INSERT INTO trace_link \((.*?)\)", store_text, re.S)
    require(
        len(inserts) >= 2 and all("meta" in clause for clause in inserts),
        "both trace_link writers insert meta",
    )
    require(
        store_text.count(".bind(&input.meta)") >= 2,
        "both trace_link writers bind input.meta",
    )
    require(
        "async fn trace_link_meta_round_trips_through_create_and_list()" in test_text,
        "the CU2.6 integration test is present",
    )
    require(
        '"meta": meta' in test_text
        and 'created["meta"], meta' in test_text
        and 'items[0]["meta"], meta' in test_text
        and "is_nullable" in test_text
        and "architecture_artifact_entry" in test_text,
        "the CU2.6 test round-trips meta and asserts the column and the absent entry end",
    )
    lock_text = read(LOCK)
    actions_text = read(ACTIONS_DUMP)
    try:
        lock = json.loads(lock_text)["operations"]
        actions_dump = json.loads(actions_text)["actions"]
    except (ValueError, KeyError) as error:
        errors.append(f"the served-spec lock or actions dump is unreadable: {error}")
    else:
        stale = {
            "POST /api/actions/trace_links.create/invocations":
                "3608914773648c41b0dda46f682b4f240c4b612f986d9cab1160918001c835b2",
            "POST /api/actions/trace_links.list/invocations":
                "25cbadcfd3a5a2f4100b2538d1b1d1564114a8271829b3fee1a33d5f62a14aef",
            "POST /api/actions/trace_links.view/invocations":
                "e03e5bd47de65e01295a695aec4a63f1ef6f8a71055838b52f2d4ab76d62e861",
        }
        for key, old_hash in stale.items():
            require(key in lock, f"served-spec.lock.json names {key}")
            require(
                lock.get(key) != old_hash,
                f"served-spec.lock.json was regenerated for {key}",
            )
        for name in (
            "trace_links.create",
            "trace_links.delete",
            "trace_links.list",
            "trace_links.view",
        ):
            require(name in actions_dump, f"docs/design/data/actions.json names {name}")

fail_if_errors()
print(f"ok: {scenario} arch_trace_ends")
PY
