#!/usr/bin/env bash
# conveyor#3159 — WP-9 (#3159 C-U4, absorbs DU1): strategy/architecture join anchors.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_strategy_join.sh CU4.1
#   bash scripts/ci/tests/arch_strategy_join.sh CU4.2
#   bash scripts/ci/tests/arch_strategy_join.sh CU4.3
#   bash scripts/ci/tests/arch_strategy_join.sh CU4.4
#   bash scripts/ci/tests/arch_strategy_join.sh CU4.5
#   bash scripts/ci/tests/arch_strategy_join.sh CU4.6
#   bash scripts/ci/tests/arch_strategy_join.sh CU4.7
#   bash scripts/ci/tests/arch_strategy_join.sh CU4.8
#
# Reads committed files only — the join-anchors migration, the migration ledger, the data
# catalogue and its generated output, the strategy/campaign action and store sources, the
# registry mirrors and the integration-test sources: no network, no clock, no database, no
# cargo compile. The migration's runtime effect (existing rows unanchored, composite-FK and
# at-most-one-CHECK refusals) is covered by the `strategy_join` / `campaign_join` integration
# tests and the preflight/CI verdict; this harness proves the source and contract shape and
# the statically runnable checks (`check-migration-ledger.py`, `check-data-architecture.py`,
# `check-registry-invariants.py`). Rust compile/runtime results are pending preflight.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=CU4.1 the expand-only join-anchors migration `0275_strategy_architecture_join.sql`
#                 adds the tenant-composite unique keys, the nullable `model` / `strategy_set` /
#                 `campaign` anchors, the composite `model_project_fk`, the at-most-one CHECKs
#                 and the partial indexes; it adds no table and the migrate.rs ledger names
#                 `(274, "strategy architecture join")`; `check-migration-ledger.py --check` is 0.
# @verify=CU4.2 existing rows survive unanchored (every new column nullable, no default, no
#                 backfill/data statements); every new FK is tenant-composite on both sides;
#                 the at-most-one CHECKs reject a double anchor; and the integration tests
#                 assert the composite-FK (23503) and CHECK (23514) refusals with RLS bypassed.
# @verify=CU4.3 every new column in `data-entities.json` (`model.programme_id`,
#                 `model.portfolio_id`, `strategy_set.programme_id`, `strategy_set.portfolio_id`,
#                 `campaign.programme_id`, `campaign.project_id`, `campaign.strategy_set_id`)
#                 carries definition, glossary term, owner, classification and retention class;
#                 the generated physical catalogue block is present;
#                 `python3 -I scripts/check-data-architecture.py --check` exits 0.
# @verify=CU4.4 `StrategySetCreateIn` carries optional `programme_id` / `portfolio_id`,
#                 `StrategySetOut`/`StrategySetRow` and `SET_COLUMNS` return both anchors,
#                 `strategy_set_create` refuses both-anchors and foreign-tenant programme or
#                 portfolio before the governed document is written in the same transaction,
#                 and `strategy_join.rs` covers the anchor round-trip and the composite-FK/
#                 at-most-one refusals.
# @verify=CU4.5 `CampaignCreateIn` requires `strategy_set_id`, `course_of_action_element_id`,
#                 `programme_id` and `project_id`; `campaign_create` validates the strategy set
#                 is tenant-owned and anchored, the element is tenant-owned kind
#                 `course_of_action` in a published model revision whose frozen
#                 `content->'elements'` contains it, and programme/project are tenant-owned;
#                 the campaign insert and the `campaign -> model_element` kind `realises`
#                 trace link are written in the same transaction; `campaign_join.rs` covers the
#                 anchored create and rollback atomicity.
# @verify=CU4.6 `campaign_create` refuses a foreign strategy set, an unanchored strategy set,
#                 a non-`course_of_action` element, an unpublished/draft/post-publish element
#                 and a foreign programme/project before any row is written, and the migration's
#                 composite FKs refuse foreign-tenant anchors with RLS bypassed; the refusal
#                 branches and zero-write assertions are covered in `campaign_join.rs`.
# @verify=CU4.7 `campaign.get` (input `{campaign_id}`) and `campaign.list` return the joined
#                 strategy set, programme, project, course of action and derived lead counts
#                 (`captured`, `qualified` from the latest `lead_qualification.band = 'qualified'`
#                 row per card — not the intake JSON — and `handed_over` from `lead_handover`)
#                 computed by query with no stored count column; the course-of-action join
#                 accepts only `kind = 'course_of_action'` elements present in the model's
#                 published revision `content->'elements'`; both actions are registered in the
#                 registry mirrors and `check-registry-invariants.py --check` exits 0;
#                 `campaign_join.rs` covers the joins, counts 2/1/1, the authoritative
#                 qualification source and the non-COA/unpublished COA join cases.
# @verify=CU4.8 every `campaign.create` call site in `crates/actions/tests/campaign_lead.rs`
#                 supplies the four new anchors, and the fixture helper creates a strategy set,
#                 a published course-of-action element and a programme/project; no other test
#                 calls `campaign.create` without the new fields. The Rust suite's green
#                 verdict is pending preflight/CI (no local compile).
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import copy
import json
import re
import subprocess
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

MIGRATION_REL = "migrations/0275_strategy_architecture_join.sql"
GTM_MIGRATION_REL = "migrations/0249_gtm_engine.sql"
MIGRATE_RS_REL = "crates/store/src/migrate.rs"
CATALOGUE_REL = "docs/design/architecture/data-entities.json"
DOC_REL = "docs/design/architecture/data-architecture.md"
STRATEGY_RS_REL = "crates/actions/src/strategy.rs"
CAMPAIGN_RS_REL = "crates/actions/src/campaign.rs"
STORE_CAMPAIGN_RS_REL = "crates/store/src/campaign.rs"
TRACE_REL = "crates/store/src/trace_link.rs"
STRATEGY_JOIN_TEST_REL = "crates/actions/tests/strategy_join.rs"
CAMPAIGN_JOIN_TEST_REL = "crates/actions/tests/campaign_join.rs"
CAMPAIGN_LEAD_TEST_REL = "crates/actions/tests/campaign_lead.rs"
ACTIONS_JSON_REL = "docs/design/data/actions.json"
REGISTRY_RS_REL = "crates/actions/tests/registry.rs"
PARITY_RS_REL = "crates/actions/tests/parity_http_mcp.rs"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def run(args):
    completed = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def norm(text):
    return re.sub(r"\s+", " ", text).strip()


def strip_sql_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    lines = []
    for line in text.splitlines():
        lines.append(re.sub(r"--.*$", "", line))
    return "\n".join(lines)


def sql_norm(text):
    return norm(strip_sql_comments(text))


def struct_body(src, name):
    match = re.search(rf"(?:pub\s+)?struct\s+{re.escape(name)}\b[^{{]*\{{", src)
    if not match:
        return None
    index = match.end()
    depth = 1
    position = index
    while position < len(src) and depth:
        if src[position] == "{":
            depth += 1
        elif src[position] == "}":
            depth -= 1
        position += 1
    return src[index : position - 1] if depth == 0 else None


def fn_body(src, name):
    match = re.search(rf"\b(?:async\s+)?fn\s+{re.escape(name)}\s*\(", src)
    if not match:
        return None
    start = src.find("{", match.end())
    if start < 0:
        return None
    depth = 1
    position = start + 1
    while position < len(src) and depth:
        if src[position] == "{":
            depth += 1
        elif src[position] == "}":
            depth -= 1
        position += 1
    return src[start + 1 : position - 1] if depth == 0 else None


def balanced_block(src, open_index):
    depth = 0
    index = open_index
    in_string = False
    while index < len(src):
        char = src[index]
        if in_string:
            if char == "\\":
                index += 2
                continue
            if char == '"':
                in_string = False
        elif char == '"':
            in_string = True
        elif char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return src[open_index : index + 1]
        index += 1
    return ""


# ── CU4.1 ────────────────────────────────────────────────────────────────────────────────
# The programme/project tenant-composite unique keys are created in 0249 (the GTM engine
# migration that first references them); 0275 adds only the portfolio key and must not re-add
# the two earlier keys (a duplicate ALTER would fail a fresh migrate).
CU41_EARLY_KEYS = (
    "ALTER TABLE programme ADD CONSTRAINT programme_tenant_id_key UNIQUE (tenant_id, id)",
    "ALTER TABLE project ADD CONSTRAINT project_tenant_id_key UNIQUE (tenant_id, id)",
)

CU41_EXPECTED = [
    "ALTER TABLE portfolio ADD CONSTRAINT portfolio_tenant_id_key UNIQUE (tenant_id, id)",
    "ALTER TABLE model ADD COLUMN programme_id uuid, ADD COLUMN portfolio_id uuid",
    "ALTER TABLE model DROP CONSTRAINT model_project_fk",
    "ALTER TABLE model ADD CONSTRAINT model_project_fk FOREIGN KEY (tenant_id, project_id) "
    "REFERENCES project (tenant_id, id)",
    "ALTER TABLE model ADD CONSTRAINT model_programme_fk FOREIGN KEY (tenant_id, programme_id) "
    "REFERENCES programme (tenant_id, id)",
    "ALTER TABLE model ADD CONSTRAINT model_portfolio_fk FOREIGN KEY (tenant_id, portfolio_id) "
    "REFERENCES portfolio (tenant_id, id)",
    "ALTER TABLE model ADD CONSTRAINT model_scope_anchor_check CHECK "
    "(num_nonnulls(project_id, programme_id, portfolio_id) <= 1)",
    "CREATE INDEX model_programme_idx ON model (tenant_id, programme_id) "
    "WHERE programme_id IS NOT NULL",
    "CREATE INDEX model_portfolio_idx ON model (tenant_id, portfolio_id) "
    "WHERE portfolio_id IS NOT NULL",
    "ALTER TABLE strategy_set ADD COLUMN programme_id uuid, ADD COLUMN portfolio_id uuid",
    "ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_programme_fk FOREIGN KEY "
    "(tenant_id, programme_id) REFERENCES programme (tenant_id, id)",
    "ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_portfolio_fk FOREIGN KEY "
    "(tenant_id, portfolio_id) REFERENCES portfolio (tenant_id, id)",
    "ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_scope_anchor_check CHECK "
    "(num_nonnulls(programme_id, portfolio_id) <= 1)",
    "CREATE INDEX strategy_set_programme_idx ON strategy_set (tenant_id, programme_id) "
    "WHERE programme_id IS NOT NULL",
    "CREATE INDEX strategy_set_portfolio_idx ON strategy_set (tenant_id, portfolio_id) "
    "WHERE portfolio_id IS NOT NULL",
    "ALTER TABLE campaign ADD COLUMN programme_id uuid, ADD COLUMN project_id uuid, "
    "ADD COLUMN strategy_set_id uuid",
    "ALTER TABLE campaign ADD CONSTRAINT campaign_programme_fk FOREIGN KEY "
    "(tenant_id, programme_id) REFERENCES programme (tenant_id, id)",
    "ALTER TABLE campaign ADD CONSTRAINT campaign_project_fk FOREIGN KEY "
    "(tenant_id, project_id) REFERENCES project (tenant_id, id)",
    "ALTER TABLE campaign ADD CONSTRAINT campaign_strategy_set_fk FOREIGN KEY "
    "(tenant_id, strategy_set_id) REFERENCES strategy_set (tenant_id, id)",
    "CREATE INDEX campaign_programme_idx ON campaign (tenant_id, programme_id) "
    "WHERE programme_id IS NOT NULL",
    "CREATE INDEX campaign_project_idx ON campaign (tenant_id, project_id) "
    "WHERE project_id IS NOT NULL",
    "CREATE INDEX campaign_strategy_set_idx ON campaign (tenant_id, strategy_set_id) "
    "WHERE strategy_set_id IS NOT NULL",
]


def cu41_errors(sql, migrate_src, early_sql=""):
    errs = []
    for expected in CU41_EXPECTED:
        if expected not in sql:
            errs.append(f"migration omits {expected!r}")
    for expected in CU41_EARLY_KEYS:
        if expected not in early_sql:
            errs.append(f"{GTM_MIGRATION_REL} omits {expected!r}")
        elif expected in sql:
            errs.append(f"migration re-adds {expected!r} already created by {GTM_MIGRATION_REL}")
    # The keys must precede the first tenant-composite FK that references them in 0249.
    for table in ("programme", "project"):
        key = f"ALTER TABLE {table} ADD CONSTRAINT {table}_tenant_id_key UNIQUE (tenant_id, id)"
        ref = f"REFERENCES {table} (tenant_id, id)"
        if key in early_sql and ref in early_sql and early_sql.index(key) > early_sql.index(ref):
            errs.append(f"0249 references {table} (tenant_id, id) before creating its unique key")
    if re.search(r"\bCREATE\s+TABLE\b", sql, re.I):
        errs.append("migration must not create a new table")
    if re.search(r"\bDROP\s+TABLE\b", sql, re.I):
        errs.append("migration must not drop a table")
    if '(275, "strategy architecture join".to_owned())' not in migrate_src:
        errs.append("migrate.rs ledger omits (275, \"strategy architecture join\")")
    return errs


# ── CU4.2 ────────────────────────────────────────────────────────────────────────────────
def cu42_errors(sql, strategy_test, campaign_test):
    errs = []
    if re.search(r"ADD\s+COLUMN\s+[^,;]*\bNOT\s+NULL\b", sql, re.I):
        errs.append("a new anchor column is NOT NULL; existing rows must survive unanchored")
    if re.search(r"ADD\s+COLUMN\s+[^,;]*\bDEFAULT\b", sql, re.I):
        errs.append("a new anchor column carries a DEFAULT; columns must be nullable add-only")
    if re.search(r"ALTER\s+COLUMN\s+[^;]*SET\s+NOT\s+NULL", sql, re.I):
        errs.append("migration backfills a NOT NULL constraint")
    for statement in sql.split(";"):
        if re.match(r"\s*(?:UPDATE|INSERT\s+INTO|DELETE\s+FROM)\b", statement, re.I):
            errs.append("migration contains a data statement; the anchors must not be backfilled")
    if re.search(r"ROW\s+LEVEL\s+SECURITY|CREATE\s+POLICY|DROP\s+POLICY", sql, re.I):
        errs.append("migration must not change RLS (the three tables already carry forced RLS)")
    foreign_keys = re.findall(
        r"FOREIGN\s+KEY\s*\(([^)]*)\)\s*REFERENCES\s+([a-z_][a-z0-9_]*)\s*\(([^)]*)\)",
        sql,
        re.I,
    )
    if len(foreign_keys) < 8:
        errs.append(f"expected 8 tenant-composite anchor foreign keys, found {len(foreign_keys)}")
    for columns, target, ref_columns in foreign_keys:
        local = [part.strip().lower() for part in columns.split(",")]
        refs = [part.strip().lower() for part in ref_columns.split(",")]
        if "tenant_id" not in local:
            errs.append(f"FK to {target} lacks tenant_id on the local side: ({columns})")
        if refs != ["tenant_id", "id"]:
            errs.append(f"FK to {target} is not tenant-composite: REFERENCES {target} ({ref_columns})")
    if (
        "ALTER TABLE model ADD CONSTRAINT model_project_fk FOREIGN KEY (tenant_id, project_id) "
        "REFERENCES project (tenant_id, id)"
    ) not in sql:
        errs.append("model_project_fk is not the tenant-composite FK")
    for check in (
        "model_scope_anchor_check CHECK (num_nonnulls(project_id, programme_id, portfolio_id) <= 1)",
        "strategy_set_scope_anchor_check CHECK (num_nonnulls(programme_id, portfolio_id) <= 1)",
    ):
        if check not in sql:
            errs.append(f"at-most-one CHECK missing: {check!r}")
    for label, text in (("strategy_join.rs", strategy_test), ("campaign_join.rs", campaign_test)):
        if not text.strip():
            errs.append(f"{label} is missing or empty")
            continue
        if "23503" not in text:
            errs.append(f"{label} does not assert the composite-FK refusal (23503)")
        if "super_pool" not in text:
            errs.append(f"{label} does not write as the superuser to exercise the constraint with RLS bypassed")
    if "23514" not in strategy_test and "23514" not in campaign_test:
        errs.append("neither integration test asserts the at-most-one CHECK refusal (23514)")
    return errs


# ── CU4.3 ────────────────────────────────────────────────────────────────────────────────
REQUIRED_CATALOGUE_COLUMNS = {
    "model": (
        "conveyor-architecture-data-owner",
        ["programme_id", "portfolio_id"],
    ),
    "strategy_set": (
        "conveyor-knowledge-data-owner",
        ["programme_id", "portfolio_id"],
    ),
    "campaign": (
        "conveyor-work-data-owner",
        ["programme_id", "project_id", "strategy_set_id"],
    ),
}


def cu43_errors(catalogue, doc):
    errs = []
    glossary = {
        entry.get("term")
        for entry in catalogue.get("glossary", [])
        if isinstance(entry, dict) and entry.get("term")
    }
    classifications = set(catalogue.get("classifications", []))
    retentions = set(catalogue.get("retention_classes", []))
    entities = {
        entry.get("table"): entry
        for entry in catalogue.get("entities", [])
        if isinstance(entry, dict)
    }
    for table, (owner, columns) in REQUIRED_CATALOGUE_COLUMNS.items():
        entity = entities.get(table)
        if not entity:
            errs.append(f"catalogue is missing the {table} entity")
            continue
        by_name = {
            column.get("name"): column
            for column in entity.get("columns", [])
            if isinstance(column, dict)
        }
        for name in columns:
            column = by_name.get(name)
            if not column:
                errs.append(f"catalogue omits new column {table}.{name}")
                continue
            if not str(column.get("definition", "")).strip():
                errs.append(f"{table}.{name} has no definition")
            term = str(column.get("glossary_term", "")).strip()
            if not term or term not in glossary:
                errs.append(f"{table}.{name} names an unknown/empty glossary term {term!r}")
            if column.get("owner") != owner:
                errs.append(f"{table}.{name} owner is {column.get('owner')!r}, expected {owner!r}")
            if column.get("classification") != "internal" or column.get("classification") not in classifications:
                errs.append(f"{table}.{name} classification is not an allowed internal class")
            if (
                column.get("retention_class") != "tenant-lifetime"
                or column.get("retention_class") not in retentions
            ):
                errs.append(f"{table}.{name} retention_class is not tenant-lifetime")
    if "<!-- BEGIN GENERATED: physical-catalogue" not in doc or "<!-- END GENERATED: physical-catalogue -->" not in doc:
        errs.append("data-architecture.md lacks the generated physical-catalogue block")
    return errs


# ── CU4.4 ────────────────────────────────────────────────────────────────────────────────
def cu44_errors(strategy_src, test_src):
    errs = []
    create_in = struct_body(strategy_src, "StrategySetCreateIn")
    if create_in is None:
        errs.append("StrategySetCreateIn struct not found")
    else:
        for field in ("programme_id", "portfolio_id"):
            if not re.search(rf"\b{field}\s*:\s*Option<Uuid>", create_in):
                errs.append(f"StrategySetCreateIn lacks optional {field}: Option<Uuid>")
    out = struct_body(strategy_src, "StrategySetOut")
    if out is None:
        errs.append("StrategySetOut struct not found")
    else:
        for field in ("programme_id", "portfolio_id"):
            if not re.search(rf"\b{field}\s*:\s*Option<Uuid>", out):
                errs.append(f"StrategySetOut does not return {field}")
    row = struct_body(strategy_src, "StrategySetRow")
    if row is None or not (
        re.search(r"\bprogramme_id\s*:\s*Option<Uuid>", row)
        and re.search(r"\bportfolio_id\s*:\s*Option<Uuid>", row)
    ):
        errs.append("StrategySetRow does not load both anchors")
    columns = re.search(r"const SET_COLUMNS: &str = \"(.*?)\";", strategy_src, re.S)
    if not columns or "programme_id" not in columns.group(1) or "portfolio_id" not in columns.group(1):
        errs.append("SET_COLUMNS does not select programme_id and portfolio_id")
    body = fn_body(strategy_src, "strategy_set_create")
    if body is None:
        errs.append("strategy_set_create function not found")
    else:
        if "input.programme_id.is_some() && input.portfolio_id.is_some()" not in body:
            errs.append("strategy_set_create does not refuse both anchors together")
        for target in ("programme", "portfolio"):
            if f"FROM {target} WHERE tenant_id = $1 AND id = $2" not in norm(body):
                errs.append(f"strategy_set_create does not check {target} tenant ownership")
            if f'ActionError::resource_not_found("such {target}")' not in body:
                errs.append(f"strategy_set_create does not refuse a foreign {target}")
        if not re.search(r"INSERT\s+INTO\s+strategy_set[^;]*programme_id,\s*portfolio_id", norm(body)):
            errs.append("strategy_set_create insert does not write programme_id/portfolio_id")
        if "create_document_tx" not in body or "write_document_revision_tx" not in body:
            errs.append("strategy_set_create does not keep the governed-document create atomic")
        if ".commit(" in body:
            errs.append("strategy_set_create commits mid-transaction")
    out_from_row = fn_body(strategy_src, "set_out_from_row")
    if out_from_row is None or not (
        "programme_id: row.programme_id" in out_from_row
        and "portfolio_id: row.portfolio_id" in out_from_row
    ):
        errs.append("set_out_from_row does not return both anchors")
    for needle in (
        "strategy.set_create",
        "strategy.set_get",
        "programme_id",
        "portfolio_id",
        "23503",
        "23514",
        "support::seed",
        "strategy_set_count",
    ):
        if needle not in test_src:
            errs.append(f"strategy_join.rs does not cover {needle!r}")
    return errs


# ── CU4.5 ────────────────────────────────────────────────────────────────────────────────
def cu45_errors(action_src, store_src, test_src):
    errs = []
    create_in = struct_body(action_src, "CampaignCreateIn")
    if create_in is None:
        errs.append("CampaignCreateIn struct not found")
    else:
        for field in (
            "strategy_set_id",
            "course_of_action_element_id",
            "programme_id",
            "project_id",
        ):
            if not re.search(rf"\b{field}\s*:\s*Uuid\b", create_in):
                errs.append(f"CampaignCreateIn lacks the required {field}: Uuid")
            if re.search(rf"\b{field}\s*:\s*Option<", create_in):
                errs.append(f"CampaignCreateIn makes {field} optional; it is required")
    body = fn_body(action_src, "campaign_create")
    if body is None:
        errs.append("campaign_create function not found")
        return errs
    for needle in (
        "strategy_set_anchor_tx",
        "model_element_kind_tx",
        "published_model_element_revision_tx",
        "programme_exists_tx",
        "project_exists_tx",
        "insert_campaign_tx",
        "insert_trace_link_tx",
        "from_type: \"campaign\"",
        "to_type: \"model_element\"",
        "kind: \"realises\"",
        "!= \"course_of_action\"",
        "\"unpublished\"",
    ):
        if needle not in body:
            errs.append(f"campaign_create body lacks {needle!r}")
    if "insert_campaign_tx" in body and "insert_trace_link_tx" in body:
        if body.index("insert_campaign_tx") > body.index("insert_trace_link_tx"):
            errs.append("the trace link is written before the campaign row")
    if "insert_trace_link_tx" in body:
        tail = body[body.find("insert_trace_link_tx") :]
        if "&mut *tx" not in tail:
            errs.append("the trace link is not written on the caller's transaction")
    if ".commit(" in body:
        errs.append("campaign_create commits mid-transaction")
    record = struct_body(store_src, "CampaignRecord")
    if record is None or not all(
        re.search(rf"\b{field}\s*:\s*Option<Uuid>", record)
        for field in ("programme_id", "project_id", "strategy_set_id")
    ):
        errs.append("store CampaignRecord does not carry the three anchors")
    columns = re.search(r"const CAMPAIGN_COLUMNS: &str = \"(.*?)\";", store_src, re.S)
    if not columns or not all(
        field in columns.group(1) for field in ("programme_id", "project_id", "strategy_set_id")
    ):
        errs.append("store CAMPAIGN_COLUMNS does not read the three anchors")
    store_norm = norm(store_src)
    if not re.search(
        r"INSERT\s+INTO\s+campaign\s*\(tenant_id,\s*name,\s*brief,\s*accountable_seat,\s*"
        r"programme_id,\s*project_id,\s*strategy_set_id\)",
        store_norm,
    ):
        errs.append("store insert_campaign_tx does not write programme_id/project_id/strategy_set_id")
    published = fn_body(store_src, "published_model_element_revision_tx")
    if published is None:
        errs.append("store published_model_element_revision_tx is missing")
    else:
        for needle in (
            "published_revision_id",
            "entity_type = 'model'",
            "status = 'published'",
            "content->'elements'",
            "jsonb_array_elements",
        ):
            if needle not in published:
                errs.append(f"published_model_element_revision_tx lacks {needle!r}")
    for needle in (
        "campaign.create",
        "trace_link",
        "realises",
        "model_element",
        "course_of_action",
        "campaigns_before",
        "trace_links_before",
    ):
        if needle not in test_src:
            errs.append(f"campaign_join.rs does not cover {needle!r}")
    return errs


# ── CU4.6 ────────────────────────────────────────────────────────────────────────────────
def cu46_errors(action_src, test_src, migration_sql):
    errs = []
    body = fn_body(action_src, "campaign_create")
    if body is None:
        errs.append("campaign_create function not found")
        return errs
    for needle in (
        'ActionError::resource_not_found("such strategy set")',
        '"unanchored"',
        'ActionError::resource_not_found("such course-of-action element")',
        '"not_course_of_action"',
        '"unpublished"',
        'ActionError::resource_not_found("such programme")',
        'ActionError::resource_not_found("such project")',
        "strategy_set_anchor_tx",
        "model_element_kind_tx",
        "published_model_element_revision_tx",
        "programme_exists_tx",
        "project_exists_tx",
    ):
        if needle not in body:
            errs.append(f"campaign_create refusal branch missing {needle!r}")
    if "insert_campaign_tx" in body:
        insert_at = body.index("insert_campaign_tx")
        for check in (
            "strategy_set_anchor_tx",
            "model_element_kind_tx",
            "published_model_element_revision_tx",
            "programme_exists_tx",
            "project_exists_tx",
        ):
            if check in body and body.index(check) > insert_at:
                errs.append(f"{check} runs after the campaign insert; refusals must precede writes")
    for needle in (
        "campaign_programme_fk",
        "campaign_project_fk",
        "campaign_strategy_set_fk",
        "FOREIGN KEY (tenant_id, programme_id) REFERENCES programme (tenant_id, id)",
        "FOREIGN KEY (tenant_id, project_id) REFERENCES project (tenant_id, id)",
        "FOREIGN KEY (tenant_id, strategy_set_id) REFERENCES strategy_set (tenant_id, id)",
    ):
        if needle not in migration_sql:
            errs.append(f"migration lacks {needle!r}")
    for needle in (
        "foreign strategy set",
        "unanchored strategy set",
        "non-COA goal element",
        "draft-model element",
        "post-publish element",
        "foreign programme",
        "foreign project",
        "23503",
        "trace_link",
        "campaigns_before",
        "trace_links_before",
        "INSERT INTO campaign",
    ):
        if needle not in test_src:
            errs.append(f"campaign_join.rs does not cover {needle!r}")
    return errs


# ── CU4.7 ────────────────────────────────────────────────────────────────────────────────
def cu47_errors(action_src, store_src, test_src, migration_sql, actions_text, registry_src):
    errs = []
    for name in ("campaign.get", "campaign.list"):
        if f'name = "{name}"' not in action_src:
            errs.append(f"{name} action is not registered in campaign.rs")
    get_in = struct_body(action_src, "CampaignGetIn")
    if get_in is None or not re.search(r"\bcampaign_id\s*:\s*Uuid\b", get_in):
        errs.append("CampaignGetIn lacks campaign_id: Uuid")
    list_in = struct_body(action_src, "CampaignListIn")
    if list_in is None or "#[serde(flatten)]" not in list_in or "pub page: PageIn" not in list_in:
        errs.append("CampaignListIn does not flatten PageIn")
    get_body = fn_body(action_src, "campaign_get")
    if get_body is None or "get_campaign_join_tx" not in get_body:
        errs.append("campaign_get does not read the campaign join")
    list_body = fn_body(action_src, "campaign_list")
    if list_body is None or "list_campaign_joins_tx" not in list_body or "Page {" not in list_body:
        errs.append("campaign_list does not page the campaign joins")
    out = struct_body(action_src, "CampaignOut")
    if out is None:
        errs.append("CampaignOut struct not found")
    else:
        for field in ("strategy_set", "programme", "project", "course_of_action", "lead_counts"):
            if not re.search(rf"\bpub\s+{field}\s*:", out):
                errs.append(f"CampaignOut lacks the {field} field")
    counts = struct_body(action_src, "CampaignLeadCountsOut")
    if counts is None:
        errs.append("CampaignLeadCountsOut struct not found")
    else:
        for field in ("captured", "qualified", "handed_over"):
            if not re.search(rf"\bpub\s+{field}\s*:\s*i64", counts):
                errs.append(f"CampaignLeadCountsOut lacks {field}")
    for needle in ("CampaignJoinRow", "get_campaign_join_tx", "list_campaign_joins_tx"):
        if needle not in store_src:
            errs.append(f"store campaign.rs lacks {needle}")
    store_norm = norm(store_src)
    for needle in (
        "LEFT JOIN strategy_set ss",
        "LEFT JOIN programme pr",
        "LEFT JOIN project pj",
        "trace_link tl",
        "tl.from_type = 'campaign'",
        "tl.to_type = 'model_element'",
        "tl.kind = 'realises'",
        "count(*)",
        "lead_qualification lq",
        "lq.tenant_id = l.tenant_id AND lq.card_id = l.card_id",
        "ORDER BY lq.created_at DESC, lq.id DESC",
        "latest.band = 'qualified'",
        "lead_handover h",
        "h.card_id = l.card_id",
        "AND e.kind = 'course_of_action'",
        "JOIN model m ON m.tenant_id = e.tenant_id AND m.id = e.model_id",
        "JOIN revision r ON r.tenant_id = m.tenant_id AND r.id = m.published_revision_id",
        "r.entity_type = 'model' AND r.entity_id = m.id",
        "r.status = 'published'",
        "content->'elements'",
        "jsonb_array_elements",
        "element.value->>'id' = e.id::text",
    ):
        if needle not in store_norm:
            errs.append(f"store campaign join lacks {needle!r}")
    if not re.search(
        r"ORDER BY lq\.created_at DESC, lq\.id DESC.{0,80}LIMIT 1", store_src, re.S
    ):
        errs.append("latest-qualification subquery lacks LIMIT 1")
    if re.search(r"qualification\s*->>\s*'qualified'", store_src):
        errs.append(
            "qualified count reads the intake qualification JSON instead of lead_qualification"
        )
    if re.search(r"\bc\s*\.\s*(captured|qualified|handed_over|lead_count)", store_src):
        errs.append("campaign join reads a stored count column from campaign")
    if re.search(
        r"ADD\s+COLUMN\s+[^,;]*(captured|qualified|handed_over|lead_count|_count\b)",
        migration_sql,
        re.I,
    ):
        errs.append("migration stores a lead count column on campaign")
    for name in ("campaign.get", "campaign.list"):
        if f'"{name}"' not in actions_text:
            errs.append(f"actions.json lacks {name}")
        if f'"{name}",' not in registry_src:
            errs.append(f"registry.rs EXPECTED lacks {name}")
    try:
        payload = json.loads(actions_text)
        names = set(payload.get("actions", []))
    except json.JSONDecodeError as exc:
        errs.append(f"actions.json is not valid JSON: {exc}")
        names = set()
    for name in ("campaign.get", "campaign.list"):
        if name not in names:
            errs.append(f"actions.json actions list lacks {name}")
    for needle in (
        "campaign.get",
        "campaign.list",
        "lead_counts",
        "captured",
        "qualified",
        "handed_over",
        "lead_handover",
        "lead_qualification",
        "trace_links.create",
        "qualified_count_reads_lead_qualification_not_intake_json",
        "qualified_count_uses_latest_lead_qualification_row",
        "coa_join_reads_only_published_course_of_action_edges",
        "information_schema",
    ):
        if needle not in test_src:
            errs.append(f"campaign_join.rs does not cover {needle!r}")
    return errs


# ── CU4.8 ────────────────────────────────────────────────────────────────────────────────
REQUIRED_CAMPAIGN_KEYS = (
    "strategy_set_id",
    "course_of_action_element_id",
    "programme_id",
    "project_id",
)


def campaign_create_input_blocks(src):
    blocks = []
    for match in re.finditer(r'"campaign\.create"', src):
        start = src.find("json!({", match.end())
        if start < 0:
            continue
        open_index = src.find("{", start)
        blocks.append(balanced_block(src, open_index))
    return blocks


def cu48_errors(lead_src, other_tests):
    errs = []
    blocks = campaign_create_input_blocks(lead_src)
    if len(blocks) < 3:
        errs.append(f"campaign_lead.rs has {len(blocks)} campaign.create call sites; expected 3")
    for index, block in enumerate(blocks, start=1):
        for key in REQUIRED_CAMPAIGN_KEYS:
            if not re.search(rf'"{key}"\s*:', block):
                errs.append(f"campaign_lead.rs call site {index} lacks {key!r}")
    for needle in (
        '"strategy.set_create"',
        '"models.create"',
        '"model_elements.create"',
        '"models.publish"',
        '"course_of_action"',
        "INSERT INTO programme",
        "INSERT INTO project",
        "struct CampaignAnchors",
        "fn campaign_anchors",
    ):
        if needle not in lead_src:
            errs.append(f"campaign_lead.rs fixture lacks {needle!r}")
    for path, text in other_tests:
        # Only a call site invokes the action with a json! input (an allowlist or registry test
        # merely names it); a file that names the action without the call shape is not a call.
        call_site = any(
            "json!(" in text[match.end():match.end() + 120]
            for match in re.finditer(r'"campaign\.create"', text)
        )
        if not call_site:
            continue
        if not all(f'"{key}"' in text for key in REQUIRED_CAMPAIGN_KEYS):
            errs.append(f"{path} calls campaign.create without the four anchors")
    return errs


# ── dispatch ──────────────────────────────────────────────────────────────────────────────
if tag == "CU4.1":
    migration = read(MIGRATION_REL)
    early_migration = read(GTM_MIGRATION_REL)
    migrate_src = read(MIGRATE_RS_REL)
    sql = sql_norm(migration)
    early_sql = sql_norm(early_migration)
    problems = cu41_errors(sql, migrate_src, early_sql)
    for problem in problems:
        error(problem)
    # Negative fixtures: each mutation must be refused.
    mutants = [
        (
            "single-column model_project_fk",
            sql.replace(
                "(tenant_id, project_id) REFERENCES project (tenant_id, id)",
                "(project_id) REFERENCES project (id)",
            ),
        ),
        (
            "missing model at-most-one CHECK",
            sql.replace(
                "CHECK (num_nonnulls(project_id, programme_id, portfolio_id) <= 1)", "CHECK (true)"
            ),
        ),
        (
            "non-partial model index",
            sql.replace("WHERE programme_id IS NOT NULL", "", 1),
        ),
        (
            "missing model_project_fk drop",
            sql.replace("ALTER TABLE model DROP CONSTRAINT model_project_fk", ""),
        ),
    ]
    for label, mutant in mutants:
        if not cu41_errors(mutant, migrate_src, early_sql):
            error(f"negative fixture: cu41_errors accepted {label}")
    if not cu41_errors(
        sql,
        migrate_src,
        re.sub(r"ALTER TABLE programme ADD CONSTRAINT programme_tenant_id_key[^;]*;", "", early_sql),
    ):
        error("negative fixture: cu41_errors accepted a chain missing programme_tenant_id_key")
    if not cu41_errors(
        sql + f" {CU41_EARLY_KEYS[0]};", migrate_src, early_sql
    ):
        error("negative fixture: cu41_errors accepted 0275 re-adding programme_tenant_id_key")
    code, out = run(["python3", "scripts/check-migration-ledger.py", "--check"])
    if code != 0:
        error(f"check-migration-ledger.py --check exited {code}: {out.strip()}")

elif tag == "CU4.2":
    migration = read(MIGRATION_REL)
    sql = sql_norm(migration)
    strategy_test = read(STRATEGY_JOIN_TEST_REL)
    campaign_test = read(CAMPAIGN_JOIN_TEST_REL)
    for problem in cu42_errors(sql, strategy_test, campaign_test):
        error(problem)
    mutants = [
        (
            "NOT NULL anchor column",
            sql.replace("ADD COLUMN portfolio_id uuid", "ADD COLUMN portfolio_id uuid NOT NULL", 1),
        ),
        (
            "defaulted anchor column",
            sql.replace("ADD COLUMN portfolio_id uuid", "ADD COLUMN portfolio_id uuid DEFAULT NULL", 1),
        ),
        (
            "backfill UPDATE",
            sql + " UPDATE model SET programme_id = NULL;",
        ),
        (
            "single-column foreign key",
            sql.replace(
                "FOREIGN KEY (tenant_id, portfolio_id) REFERENCES portfolio (tenant_id, id)",
                "FOREIGN KEY (portfolio_id) REFERENCES portfolio (id)",
            ),
        ),
        (
            "missing strategy_set at-most-one CHECK",
            re.sub(
                r"ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_scope_anchor_check[^;]*;",
                "",
                sql,
            ),
        ),
        (
            "RLS change",
            sql + " ALTER TABLE model NO FORCE ROW LEVEL SECURITY;",
        ),
    ]
    for label, mutant in mutants:
        if not cu42_errors(mutant, strategy_test, campaign_test):
            error(f"negative fixture: cu42_errors accepted {label}")
    if not cu42_errors(
        sql,
        strategy_test.replace("23503", "00000"),
        campaign_test,
    ):
        error("negative fixture: cu42_errors accepted a strategy_join.rs without the FK refusal")

elif tag == "CU4.3":
    raw = read(CATALOGUE_REL)
    try:
        catalogue = json.loads(raw) if raw else {}
    except json.JSONDecodeError as exc:
        error(f"{CATALOGUE_REL} is not valid JSON: {exc}")
        catalogue = {}
    doc = read(DOC_REL)
    for problem in cu43_errors(catalogue, doc):
        error(problem)
    code, out = run(["python3", "-I", "scripts/check-data-architecture.py", "--check"])
    if code != 0:
        error(f"check-data-architecture.py --check exited {code}: {out.strip()}")
    # Negative fixtures against the catalogue shape.
    for label, mutate in (
        (
            "column with no definition",
            lambda c: [col for e in c["entities"] if e["table"] == "campaign"
                       for col in e["columns"] if col["name"] == "strategy_set_id"][0].__setitem__(
                "definition", ""
            ),
        ),
        (
            "unknown glossary term",
            lambda c: [col for e in c["entities"] if e["table"] == "model"
                       for col in e["columns"] if col["name"] == "programme_id"][0].__setitem__(
                "glossary_term", "no_such_term"
            ),
        ),
        (
            "wrong owner",
            lambda c: [col for e in c["entities"] if e["table"] == "strategy_set"
                       for col in e["columns"] if col["name"] == "portfolio_id"][0].__setitem__(
                "owner", "wrong-owner"
            ),
        ),
        (
            "wrong classification",
            lambda c: [col for e in c["entities"] if e["table"] == "campaign"
                       for col in e["columns"] if col["name"] == "project_id"][0].__setitem__(
                "classification", "public"
            ),
        ),
        (
            "wrong retention",
            lambda c: [col for e in c["entities"] if e["table"] == "model"
                       for col in e["columns"] if col["name"] == "portfolio_id"][0].__setitem__(
                "retention_class", "permanent"
            ),
        ),
    ):
        probe = copy.deepcopy(catalogue)
        try:
            mutate(probe)
        except (KeyError, IndexError):
            error(f"negative fixture could not mutate {label}")
            continue
        if not cu43_errors(probe, doc):
            error(f"negative fixture: cu43_errors accepted {label}")
    if not cu43_errors(catalogue, doc.replace("<!-- END GENERATED: physical-catalogue -->", "")):
        error("negative fixture: cu43_errors accepted a missing generated catalogue block")

elif tag == "CU4.4":
    strategy_src = read(STRATEGY_RS_REL)
    test_src = read(STRATEGY_JOIN_TEST_REL)
    for problem in cu44_errors(strategy_src, test_src):
        error(problem)
    if not cu44_errors(strategy_src.replace("pub programme_id: Option<Uuid>,", "", 1), test_src):
        error("negative fixture: cu44_errors accepted StrategySetCreateIn without programme_id")
    if not cu44_errors(strategy_src, test_src.replace("23503", "00000")):
        error("negative fixture: cu44_errors accepted a test without the composite-FK refusal")
    if not cu44_errors(strategy_src.replace("input.programme_id.is_some() && input.portfolio_id.is_some()", "false"), test_src):
        error("negative fixture: cu44_errors accepted a create without the both-anchors refusal")

elif tag == "CU4.5":
    action_src = read(CAMPAIGN_RS_REL)
    store_src = read(STORE_CAMPAIGN_RS_REL)
    test_src = read(CAMPAIGN_JOIN_TEST_REL)
    for problem in cu45_errors(action_src, store_src, test_src):
        error(problem)
    if not cu45_errors(
        action_src.replace('element_kind != "course_of_action"', 'element_kind == "never"'),
        store_src,
        test_src,
    ):
        error("negative fixture: cu45_errors accepted a create without the COA kind check")
    if not cu45_errors(
        action_src,
        store_src.replace("content->'elements'", "content->'views'"),
        test_src,
    ):
        error("negative fixture: cu45_errors accepted a publish check over the wrong content key")
    if not cu45_errors(
        action_src.replace("insert_trace_link_tx", "insert_no_trace_link_tx"),
        store_src,
        test_src,
    ):
        error("negative fixture: cu45_errors accepted a create without the trace link write")
    if not cu45_errors(
        action_src.replace("pub programme_id: Uuid,", "", 1),
        store_src,
        test_src,
    ):
        error("negative fixture: cu45_errors accepted CampaignCreateIn without programme_id")

elif tag == "CU4.6":
    action_src = read(CAMPAIGN_RS_REL)
    test_src = read(CAMPAIGN_JOIN_TEST_REL)
    migration_sql = sql_norm(read(MIGRATION_REL))
    for problem in cu46_errors(action_src, test_src, migration_sql):
        error(problem)
    if not cu46_errors(
        action_src.replace('"unpublished"', '"published_ok"'),
        test_src,
        migration_sql,
    ):
        error("negative fixture: cu46_errors accepted a create without the unpublished refusal")
    if not cu46_errors(
        action_src.replace('ActionError::resource_not_found("such strategy set")', "ActionError::internal()"),
        test_src,
        migration_sql,
    ):
        error("negative fixture: cu46_errors accepted a create without the foreign-set refusal")
    if not cu46_errors(
        action_src,
        test_src.replace("non-COA goal element", "some other element"),
        migration_sql,
    ):
        error("negative fixture: cu46_errors accepted a test without the non-COA case")

elif tag == "CU4.7":
    action_src = read(CAMPAIGN_RS_REL)
    store_src = read(STORE_CAMPAIGN_RS_REL)
    test_src = read(CAMPAIGN_JOIN_TEST_REL)
    migration_sql = sql_norm(read(MIGRATION_REL))
    actions_text = read(ACTIONS_JSON_REL)
    registry_src = read(REGISTRY_RS_REL)
    for problem in cu47_errors(
        action_src, store_src, test_src, migration_sql, actions_text, registry_src
    ):
        error(problem)
    code, out = run(["python3", "scripts/check-registry-invariants.py", "--root", ".", "--check"])
    if code != 0:
        error(f"check-registry-invariants.py --check exited {code}: {out.strip()}")
    if not cu47_errors(
        action_src,
        store_src.replace("latest.band = 'qualified'", "latest.band = 'unqualified'"),
        test_src,
        migration_sql,
        actions_text,
        registry_src,
    ):
        error("negative fixture: cu47_errors accepted a qualified count over the wrong band")
    if not cu47_errors(
        action_src,
        store_src.replace("lead_qualification lq", "lead lq"),
        test_src,
        migration_sql,
        actions_text,
        registry_src,
    ):
        error(
            "negative fixture: cu47_errors accepted a qualified count not reading "
            "lead_qualification"
        )
    # The campaign store carries more than one latest-qualification subquery (the campaign join
    # and the diagnostics measure); the fixture strips every one so the refusal is exercised.
    latest_without_limit, removed_limits = re.subn(
        r"(ORDER BY lq\.created_at DESC, lq\.id DESC.{0,120}?)LIMIT 1",
        r"\1",
        store_src,
        flags=re.S,
    )
    if removed_limits == 0:
        error("negative fixture could not remove LIMIT 1 from the latest-qualification subquery")
    elif not cu47_errors(
        action_src,
        latest_without_limit,
        test_src,
        migration_sql,
        actions_text,
        registry_src,
    ):
        error(
            "negative fixture: cu47_errors accepted a latest-qualification subquery without "
            "LIMIT 1"
        )
    if not cu47_errors(
        action_src,
        store_src.replace("AND e.kind = 'course_of_action'", ""),
        test_src,
        migration_sql,
        actions_text,
        registry_src,
    ):
        error("negative fixture: cu47_errors accepted a CoA join without the kind filter")
    if not cu47_errors(
        action_src,
        store_src.replace("r.status = 'published'", "r.status = 'draft'"),
        test_src,
        migration_sql,
        actions_text,
        registry_src,
    ):
        error(
            "negative fixture: cu47_errors accepted a CoA join without the published-revision "
            "filter"
        )
    if not cu47_errors(
        action_src,
        store_src.replace(
            "element.value->>'id' = e.id::text",
            "element.value->>'id' = '00000000-0000-0000-0000-000000000000'",
        ),
        test_src,
        migration_sql,
        actions_text,
        registry_src,
    ):
        error(
            "negative fixture: cu47_errors accepted a CoA join without the revision-content "
            "membership check"
        )
    if not cu47_errors(
        action_src,
        store_src,
        test_src,
        migration_sql + " ALTER TABLE campaign ADD COLUMN captured_leads bigint;",
        actions_text,
        registry_src,
    ):
        error("negative fixture: cu47_errors accepted a stored lead count column")
    if not cu47_errors(
        action_src,
        store_src,
        test_src,
        migration_sql,
        actions_text.replace('"campaign.get"', '"campaign.get_removed"'),
        registry_src,
    ):
        error("negative fixture: cu47_errors accepted actions.json without campaign.get")
    if not cu47_errors(
        action_src,
        store_src,
        test_src.replace("information_schema", "other_view"),
        migration_sql,
        actions_text,
        registry_src,
    ):
        error("negative fixture: cu47_errors accepted a test without the no-stored-count assertion")

elif tag == "CU4.8":
    lead_src = read(CAMPAIGN_LEAD_TEST_REL)
    other_tests = []
    for path in sorted((ROOT / "crates/actions/tests").glob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        if rel in (CAMPAIGN_LEAD_TEST_REL, PARITY_RS_REL, REGISTRY_RS_REL):
            continue
        if rel == CAMPAIGN_JOIN_TEST_REL:
            other_tests.append((rel, path.read_text(encoding="utf-8")))
            continue
        text = path.read_text(encoding="utf-8")
        if '"campaign.create"' in text:
            other_tests.append((rel, text))
    for problem in cu48_errors(lead_src, other_tests):
        error(problem)
    # Negative fixtures: dropping one key from a call site or the fixture must fail.
    if not cu48_errors(
        lead_src.replace('"strategy_set_id": anchors.strategy_set_id,', "", 1),
        other_tests,
    ):
        error("negative fixture: cu48_errors accepted a campaign.create call without strategy_set_id")
    if not cu48_errors(
        lead_src.replace('"models.publish"', '"models.other"'),
        other_tests,
    ):
        error("negative fixture: cu48_errors accepted a fixture without the model publish")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)

if tag == "CU4.1":
    print(
        "ok: CU4.1 migrations 0249/0275 carry the tenant-composite unique keys (programme and "
        "project at 0249 before their first FK, portfolio at 0275), the nullable "
        "model/strategy_set/campaign anchors, the composite model_project_fk, the at-most-one "
        "CHECKs and the partial indexes; no table is added; "
        "the migrate.rs ledger names (275, \"strategy architecture join\") and "
        "check-migration-ledger.py --check is 0; negative fixtures refused"
    )
elif tag == "CU4.2":
    print(
        "ok: CU4.2 the join-anchors migration is expand-only (nullable anchors, no defaults, "
        "no backfill/data statements, no RLS change); every new FK is tenant-composite and the "
        "at-most-one CHECKs exist; strategy_join.rs/campaign_join.rs assert the composite-FK "
        "(23503) and CHECK (23514) refusals with RLS bypassed; negative fixtures refused "
        "(runtime constraint execution is pending preflight)"
    )
elif tag == "CU4.3":
    print(
        "ok: CU4.3 every new column in data-entities.json carries definition, glossary term, "
        "owner, classification and retention class; the generated physical-catalogue block is "
        "present; check-data-architecture.py --check is 0; negative fixtures refused"
    )
elif tag == "CU4.4":
    print(
        "ok: CU4.4 StrategySetCreateIn accepts optional programme_id/portfolio_id; "
        "StrategySetOut/SetRow/SET_COLUMNS return both anchors; strategy_set_create refuses "
        "both anchors and foreign-tenant programme/portfolio before writing the governed "
        "document in the same transaction; strategy_join.rs covers CU4.4; negative fixtures "
        "refused (Rust compile/runtime pending preflight)"
    )
elif tag == "CU4.5":
    print(
        "ok: CU4.5 CampaignCreateIn requires strategy_set_id, course_of_action_element_id, "
        "programme_id and project_id; campaign_create validates the anchored tenant strategy "
        "set, the tenant-owned course_of_action element in a published revision's frozen "
        "elements, and tenant-owned programme/project; campaign insert and the campaign -> "
        "model_element realises trace link are written in one transaction; campaign_join.rs "
        "covers CU4.5; negative fixtures refused (Rust compile/runtime pending preflight)"
    )
elif tag == "CU4.6":
    print(
        "ok: CU4.6 campaign_create refuses foreign/unanchored strategy sets, non-COA and "
        "unpublished/post-publish elements and foreign programme/project before any row is "
        "written; the migration's composite FKs refuse foreign anchors with RLS bypassed; "
        "campaign_join.rs covers the refusal branches and zero-write assertions; negative "
        "fixtures refused (Rust compile/runtime pending preflight)"
    )
elif tag == "CU4.7":
    print(
        "ok: CU4.7 campaign.get ({campaign_id}) and campaign.list return the joined strategy "
        "set, programme, project and published course_of_action element with derived "
        "capture/qualification/handover counts computed by query (qualified from the latest "
        "lead_qualification band; no stored count column); both actions are in the registry "
        "mirrors and check-registry-invariants.py --check is 0; campaign_join.rs covers the "
        "joins, counts 2/1/1, the authoritative qualification source and the COA join filters; "
        "negative fixtures refused (Rust compile/runtime pending preflight)"
    )
else:
    print(
        "ok: CU4.8 every campaign.create call site in campaign_lead.rs supplies the four new "
        "anchors and the fixture helper creates a strategy set, published course-of-action "
        "element and programme/project; no other test calls campaign.create without them; "
        "negative fixtures refused (Rust suite green verdict pending preflight)"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  CU4.1 | CU4.2 | CU4.3 | CU4.4 | CU4.5 | CU4.6 | CU4.7 | CU4.8) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_strategy_join.sh CU4.1|CU4.2|CU4.3|CU4.4|CU4.5|CU4.6|CU4.7|CU4.8" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_strategy_join: FAIL" >&2
  exit 1
fi
