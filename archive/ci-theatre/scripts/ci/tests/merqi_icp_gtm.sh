#!/usr/bin/env bash
# WP-IGC — real ICP/profiling and GTM strategy artefacts: migration 0259, store/actions, tests
# and docs.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.1
#   bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.2
#   bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.3
#   bash scripts/ci/tests/merqi_icp_gtm.sh        # runs all three scenarios
#
# Reads committed source, seed and docs only: no network, no clock, no database, no cargo
# compile. Each scenario prints one `ok: ICPGTM.<n> ...` / `FAIL: ICPGTM.<n> ...` line and
# exits non-zero on failure; unknown scenario exits 2. Negative fixtures mutate the real file
# contents in memory only and require each tampered migration/action/store/test/doc fixture to
# be refused for the intended reason.
#
# @verify=ICPGTM.1 migration 0259 defines the tenant-scoped ICP tables (icp_profile, icp_persona,
#                 icp_segment, icp_claim_link) and GTM strategy artefact tables (strategy_artefact,
#                 strategy_artefact_claim) with ENABLE + FORCE RLS, tenant_isolation policies,
#                 tenant-composite FKs, evidence source_document_id columns, monotonic version
#                 columns, the strategy_claim tenant key and a category CHECK over the seven
#                 strategic output-standard categories seeded in seed/output-standard.json;
#                 expand-only and negative fixtures (dropped RLS/policy, single-column FK,
#                 nullable evidence, dropped version, dropped category, dropped claim key,
#                 destructive DROP) are refused.
# @verify=ICPGTM.2 strategy.icp_set/get/list, strategy.persona_set, strategy.segment_set,
#                 strategy.icp_match and strategy.artefact_set/get/list are declared with the
#                 right scopes/effects, closed inputs, evidence/claim validation (source_missing,
#                 source_unapproved, claim_unapproved, claim_missing), governed document linkage
#                 and explicit unmeasured profiling; store/icp.rs and store/strategy_artefact.rs
#                 bind tenant_id; tests bind ICPGTM.1–ICPGTM.3 and negative fixtures are refused.
# @verify=ICPGTM.3 M8 strategy-capability.md and owner-vision-coverage.md (G8) record the local
#                 ICP/artefact build honestly with BDD story/Gherkin ICPGTM.1–ICPGTM.3, preflight
#                 pending and live-pending clauses; negative fixtures (dropped @verify tag,
#                 live-pending upgraded, dropped story, dropped action, dropped migration, dropped
#                 G8 read mention) are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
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
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1]
if TAG not in ("ICPGTM.1", "ICPGTM.2", "ICPGTM.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0259_icp_gtm_campaign_management.sql"
FOLLOWUP = "migrations/0264_icp_document_composite_fks_and_append_only.sql"
ACTIONS = "crates/actions/src/strategy.rs"
STORE_ICP = "crates/store/src/icp.rs"
STORE_ART = "crates/store/src/strategy_artefact.rs"
TESTS = "crates/actions/tests/icp_gtm.rs"
M8 = "docs/plans/merqi/M8/strategy-capability.md"
M0 = "docs/plans/merqi/M0/owner-vision-coverage.md"
SEED = "seed/output-standard.json"
HARNESS = "scripts/ci/tests/merqi_icp_gtm.sh"

REQUIRED_FILES = {
    "ICPGTM.1": [MIGRATION, FOLLOWUP, SEED],
    "ICPGTM.2": [ACTIONS, STORE_ICP, STORE_ART, TESTS],
    "ICPGTM.3": [M8, M0],
}

ICP_TABLES = [
    "icp_profile",
    "icp_persona",
    "icp_segment",
    "icp_claim_link",
    "strategy_artefact",
    "strategy_artefact_claim",
]

STRATEGIC_CATEGORIES = [
    "business-model-canvas",
    "target-operating-model",
    "go-to-market",
    "three-horizon-planning",
    "enterprise-continuum",
    "swot-balanced-scorecard",
    "strategic-workshop-sequence",
]

WRITE_ACTIONS = [
    "strategy.icp_set",
    "strategy.persona_set",
    "strategy.segment_set",
    "strategy.artefact_set",
]
READ_ACTIONS = [
    "strategy.icp_get",
    "strategy.icp_list",
    "strategy.icp_match",
    "strategy.artefact_get",
    "strategy.artefact_list",
]
ALL_ACTIONS = WRITE_ACTIONS + READ_ACTIONS

STORE_ICP_FUNCTIONS = [
    "insert_profile_tx",
    "get_profile_tx",
    "list_profiles_tx",
    "update_profile_tx",
    "insert_persona_tx",
    "get_persona_tx",
    "list_personas_tx",
    "update_persona_tx",
    "insert_segment_tx",
    "get_segment_tx",
    "list_segments_tx",
    "update_segment_tx",
    "insert_claim_link_tx",
    "delete_claim_links_tx",
    "list_claim_ids_tx",
    "latest_icp_evidence_tx",
]

STORE_ART_FUNCTIONS = [
    "insert_artefact_tx",
    "get_artefact_tx",
    "get_artefact_by_category_tx",
    "list_artefacts_tx",
    "update_artefact_tx",
    "insert_artefact_claim_link_tx",
    "delete_artefact_claim_links_tx",
    "list_artefact_claim_ids_tx",
]


def read_text(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def has(text, pattern, flags=re.S):
    return re.search(pattern, text, flags) is not None


def fn_block(text, signature):
    index = text.find(signature)
    if index < 0:
        return ""
    end = text.find("\n}\n", index)
    return text[index : end + 2] if end >= 0 else text[index:]


def action_decls(text):
    """Map action name -> declaration attribute text."""
    found = {}
    for match in re.finditer(r"#\[crate::action\((.*?)\)\]\s*async fn", text, re.S):
        decl = match.group(1)
        name_match = re.search(r'name\s*=\s*"([^"]+)"', decl)
        if name_match:
            found[name_match.group(1)] = decl
    return found


def strip_sql_comments(text):
    return "\n".join(re.sub(r"--.*$", "", line) for line in text.splitlines())


def table_body(text, table):
    match = re.search(rf"CREATE TABLE {table}\s*\((.*?)\n\);", text, re.S)
    return match.group(1) if match else ""


def migration_problems(text, seed_text):
    problems = []
    if not text.strip():
        return ["migration file is empty"]
    # The seven strategic categories must be seeded and pinned by the category CHECK.
    try:
        seed = json.loads(seed_text)
    except json.JSONDecodeError as exc:
        return [f"{SEED} is not valid JSON: {exc}"]
    seed_categories = seed.get("categories", [])
    seed_templates = seed.get("templates", {})
    for category in STRATEGIC_CATEGORIES:
        if category not in seed_categories:
            problems.append(f"{SEED} lacks the strategic category {category}")
        if category not in seed_templates:
            problems.append(f"{SEED} lacks the strategic template {category}")
    for table in ICP_TABLES:
        body = table_body(text, table)
        if not body:
            problems.append(f"migration must CREATE TABLE {table}")
            continue
        if not re.search(r"\btenant_id\s+uuid NOT NULL DEFAULT app_current_tenant\(\)", body):
            problems.append(f"{table} must carry tenant_id uuid NOT NULL DEFAULT app_current_tenant()")
        if not has(text, rf"ALTER TABLE {table}\s+ENABLE ROW LEVEL SECURITY"):
            problems.append(f"{table} must ENABLE ROW LEVEL SECURITY")
        if not has(text, rf"ALTER TABLE {table}\s+FORCE ROW LEVEL SECURITY"):
            problems.append(f"{table} must FORCE ROW LEVEL SECURITY")
        if not has(
            text,
            rf"CREATE POLICY tenant_isolation ON {table}\s+FOR ALL\s+"
            r"USING \(tenant_id = app_current_tenant\(\)\)\s+"
            r"WITH CHECK \(tenant_id = app_current_tenant\(\)\)",
        ):
            problems.append(
                f"{table} needs a tenant_isolation policy on app_current_tenant()"
            )
    if not has(
        text,
        r"ALTER TABLE strategy_claim\s+ADD CONSTRAINT strategy_claim_tenant_id_key "
        r"UNIQUE \(tenant_id, id\)",
    ):
        problems.append(
            "strategy_claim needs the additive tenant-composite key strategy_claim_tenant_id_key UNIQUE (tenant_id, id)"
        )
    composite_fks = [
        ("icp_profile", "strategy_set_id", "strategy_set", "icp_profile needs a composite tenant FK to strategy_set (tenant_id, id)"),
        ("icp_persona", "icp_profile_id", "icp_profile", "icp_persona needs a composite tenant FK to icp_profile (tenant_id, id)"),
        ("icp_segment", "icp_profile_id", "icp_profile", "icp_segment needs a composite tenant FK to icp_profile (tenant_id, id)"),
        ("icp_claim_link", "icp_profile_id", "icp_profile", "icp_claim_link needs a composite tenant FK to icp_profile (tenant_id, id)"),
        ("icp_claim_link", "claim_id", "strategy_claim", "icp_claim_link needs a composite tenant FK to strategy_claim (tenant_id, id)"),
        ("strategy_artefact", "strategy_set_id", "strategy_set", "strategy_artefact needs a composite tenant FK to strategy_set (tenant_id, id)"),
        ("strategy_artefact_claim", "artefact_id", "strategy_artefact", "strategy_artefact_claim needs a composite tenant FK to strategy_artefact (tenant_id, id)"),
        ("strategy_artefact_claim", "claim_id", "strategy_claim", "strategy_artefact_claim needs a composite tenant FK to strategy_claim (tenant_id, id)"),
    ]
    for table, column, target, message in composite_fks:
        body = table_body(text, table)
        if not has(
            body,
            rf"FOREIGN KEY \(tenant_id, {column}\)\s+REFERENCES {target} \(tenant_id, id\)",
        ):
            problems.append(message)
    for table in ("icp_profile", "icp_persona", "icp_segment"):
        body = table_body(text, table)
        if body:
            if not re.search(r"\bsource_document_id\s+uuid NOT NULL", body):
                problems.append(f"{table} must carry source_document_id uuid NOT NULL")
            if not re.search(
                r"\bversion\s+bigint NOT NULL DEFAULT 1 CHECK \(version > 0\)", body
            ):
                problems.append(f"{table} must carry a version column (version bigint NOT NULL DEFAULT 1)")
            if not re.search(
                r"FOREIGN KEY \(source_document_id\) REFERENCES document \(id\)", body
            ):
                problems.append(f"{table} must reference document (id) for source_document_id")
    artefact_body = table_body(text, "strategy_artefact")
    if artefact_body:
        if not re.search(r"\bversion\s+bigint NOT NULL DEFAULT 1 CHECK \(version > 0\)", artefact_body):
            problems.append("strategy_artefact must carry a version column (version bigint NOT NULL DEFAULT 1)")
        if not re.search(r"\bstructure\s+jsonb NOT NULL DEFAULT '\{\}'::jsonb", artefact_body):
            problems.append("strategy_artefact must store structure jsonb NOT NULL DEFAULT '{}'::jsonb")
        if "CHECK (jsonb_typeof(structure) = 'object')" not in artefact_body:
            problems.append("strategy_artefact.structure must be checked as a JSON object")
        category_check = re.search(
            r"category\s+text NOT NULL CHECK \(category IN \((.*?)\)\)",
            artefact_body,
            re.S,
        )
        if not category_check:
            problems.append("strategy_artefact must CHECK its category against the seven strategic categories")
        else:
            listed = re.findall(r"'([^']+)'", category_check.group(1))
            for category in STRATEGIC_CATEGORIES:
                if category not in listed:
                    problems.append(
                        f"strategy_artefact category CHECK lacks {category}"
                    )
    stripped = strip_sql_comments(text)
    if re.search(r"\bDROP\s+(TABLE|COLUMN|CONSTRAINT)\b", stripped, re.I):
        problems.append("migration is not expand-only: DROP found")
    if re.search(r"\bTRUNCATE\b", stripped, re.I):
        problems.append("migration is not expand-only: TRUNCATE found")
    if re.search(r"\bDELETE FROM\b", stripped, re.I):
        problems.append("migration is not expand-only: DELETE FROM found")
    return problems


def action_problems(text):
    problems = []
    decls = action_decls(text)
    for name in ALL_ACTIONS:
        if name not in decls:
            problems.append(f"{ACTIONS} must declare the {name} action")
    for name in WRITE_ACTIONS:
        if name in decls:
            decl = decls[name]
            for expected in (
                'scopes = ["documents:write"]',
                'effect = "write"',
                "idempotent = false",
                'tenancy = "tenant"',
            ):
                if expected not in decl:
                    problems.append(f"{name} declaration must carry {expected}")
    for name in READ_ACTIONS:
        if name in decls:
            decl = decls[name]
            for expected in (
                'scopes = ["documents:read"]',
                'effect = "read"',
                "idempotent = true",
                'tenancy = "tenant"',
            ):
                if expected not in decl:
                    problems.append(f"{name} declaration must carry {expected}")
    if 'name = "strategy.set_list"' not in text:
        problems.append(f"{ACTIONS} must declare the strategy.set_list action")
    closed_inputs = [
        "StrategyIcpSetIn",
        "StrategyIcpGetIn",
        "StrategyPersonaSetIn",
        "StrategySegmentSetIn",
        "StrategyIcpMatchIn",
        "StrategyArtefactSetIn",
        "StrategyArtefactGetIn",
        "StrategySetListIn",
    ]
    for struct_name in closed_inputs:
        if not has(
            text,
            rf"#\[serde\(deny_unknown_fields\)\]\s*pub struct {struct_name}\b",
        ):
            problems.append(
                f"{struct_name} must be a closed input (#[serde(deny_unknown_fields)])"
            )
    match_input = re.search(
        r"pub struct StrategyIcpMatchIn\s*\{(.*?)\n\}", text, re.S
    )
    if not match_input:
        problems.append(f"{ACTIONS} must define StrategyIcpMatchIn")
    else:
        body = match_input.group(1)
        if not re.search(r"\bpub icp_profile_id:\s*Uuid\s*,", body):
            problems.append("StrategyIcpMatchIn must declare pub icp_profile_id: Uuid")
        if not re.search(r"\bpub evidence_document_id:\s*Option<Uuid>\s*,", body):
            problems.append(
                "StrategyIcpMatchIn must declare pub evidence_document_id: Option<Uuid>"
            )
        if re.search(
            r"\bpub\s+(score|metric|metrics|match_count|count|summary|measured|"
            r"evidence_state|approved_claim_ids)\s*:",
            body,
        ):
            problems.append(
                "StrategyIcpMatchIn must not accept any caller-supplied metric, score, count or summary field"
            )
    for needle, message in (
        ('"source_missing"', "strategy.icp_set/persona/segment must refuse a missing source with source_missing"),
        ('"source_unapproved"', "the source must be refused with source_unapproved when not active and published"),
        ("approved_source_tx(", "the source must be validated by approved_source_tx (active + published)"),
        ("claim_approval_holds_tx(", "cited claims must be validated by the canonical claim_approval_holds_tx"),
        ('"claim_unapproved"', "cited claims must refuse 409 claim_unapproved when not approved for use"),
        ('"claim_missing"', "cited claims must refuse 422 claim_missing when absent or from another set"),
        ("is_strategic_artefact_category(", "strategy.artefact_set must validate the category against STRATEGIC_ARTEFACT_CATEGORIES"),
        ('"unknown_strategic_category"', "an unknown artefact category must be refused 422 unknown_strategic_category"),
        ("STRATEGIC_ARTEFACT_CATEGORIES", "strategy artefacts must use the seven strategic categories"),
    ):
        if needle not in text:
            problems.append(message)
    artefact_handler = fn_block(text, "async fn strategy_artefact_set(")
    if not artefact_handler:
        problems.append(f"{ACTIONS} must define the strategy_artefact_set handler")
    else:
        for needle, message in (
            ("create_document_tx(", "strategy.artefact_set must create a governed document"),
            ("update_document_revisioned_tx(", "strategy.artefact_set must update the governed document with a revision"),
            ('category: Some(category.clone())', "the governed document must be tagged with the strategic category"),
            ('"strategy_artefact_id"', "the governed document meta must link the artefact id"),
            ('"structure"', "the governed document meta must store the structure"),
            ("validated_claim_ids_tx(", "strategy.artefact_set must validate cited claims"),
        ):
            if needle not in artefact_handler:
                problems.append(message)
        if "category" in artefact_handler and "Some(category.clone())" not in artefact_handler:
            problems.append("the governed document must carry the strategic category")
    icp_match_handler = fn_block(text, "async fn strategy_icp_match(")
    if not icp_match_handler:
        problems.append(f"{ACTIONS} must define the strategy_icp_match handler")
    else:
        for needle, message in (
            ("latest_icp_evidence_tx(", "strategy.icp_match must read the tenant's latest analyse.icp evidence"),
            ("measured: false", "strategy.icp_match must start from an explicit measured: false state"),
            ('evidence_state: "unmeasured"', "strategy.icp_match must set evidence_state unmeasured when no evidence exists"),
            ('"evidence_not_analyse_icp"', "strategy.icp_match must refuse a non-analyse.icp document with evidence_not_analyse_icp"),
            ("evidence_json(", "strategy.icp_match must read and verify the evidence JSON"),
            ("evidence_string_list(", "strategy.icp_match must parse the evidence segments and fit_signals"),
            ("approved_claim_ids", "strategy.icp_match must report the approved linked claims"),
        ):
            if needle not in icp_match_handler:
                problems.append(message)
    if '"icp_evidence_malformed"' not in text:
        problems.append("strategy.icp_match must refuse malformed evidence with icp_evidence_malformed")
    publish_gate = fn_block(text, "pub(crate) async fn require_publishable_tx(")
    if publish_gate and not (
        "strategy_artefact" in publish_gate
        and "list_artefact_claim_ids_tx(" in publish_gate
        and "claim_unapproved" in publish_gate
    ):
        problems.append(
            "require_publishable_tx must refuse publishing an artefact document while a cited claim is unapproved"
        )
    return problems


def store_icp_problems(text):
    problems = []
    if not text.strip():
        return [f"{STORE_ICP} is empty"]
    if "pub enum IcpStoreError" not in text:
        problems.append(f"{STORE_ICP} must define the typed IcpStoreError")
    for function in STORE_ICP_FUNCTIONS:
        if not has(text, rf"pub async fn {function}\("):
            problems.append(f"{STORE_ICP} must define pub async fn {function}")
    for signature in (
        "pub async fn get_profile_tx(",
        "pub async fn list_profiles_tx(",
        "pub async fn update_profile_tx(",
        "pub async fn get_persona_tx(",
        "pub async fn list_personas_tx(",
        "pub async fn get_segment_tx(",
        "pub async fn list_segments_tx(",
    ):
        block = fn_block(text, signature)
        if block and "tenant_id = $1" not in block:
            problems.append(f"{signature.split('(')[0].replace('pub async fn ', '')} must bind tenant_id explicitly")
    for needle, message in (
        ("icp_profile_tenant_set_name_key", "insert_profile_tx must map icp_profile_tenant_set_name_key to IcpStoreError::ProfileNameExists"),
        ("icp_persona_tenant_profile_name_key", "insert_persona_tx must map icp_persona_tenant_profile_name_key to IcpStoreError::PersonaNameExists"),
        ("icp_segment_tenant_profile_name_key", "insert_segment_tx must map icp_segment_tenant_profile_name_key to IcpStoreError::SegmentNameExists"),
        ("meta->>'kind' = 'icp'", "latest_icp_evidence_tx must select only meta.kind = 'icp' analyse.icp evidence documents"),
        ("status = 'active'", "latest_icp_evidence_tx must require an active evidence document"),
        ("ORDER BY created_at DESC, id DESC", "latest_icp_evidence_tx must return the latest evidence document"),
        ("FROM icp_claim_link WHERE tenant_id = $1 AND icp_profile_id = $2", "delete_claim_links_tx must be tenant- and profile-scoped"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def store_artefact_problems(text):
    problems = []
    if not text.strip():
        return [f"{STORE_ART} is empty"]
    if "pub enum StrategyArtefactStoreError" not in text:
        problems.append(f"{STORE_ART} must define the typed StrategyArtefactStoreError")
    if not has(text, r"pub const STRATEGIC_ARTEFACT_CATEGORIES: \[&str; 7\]"):
        problems.append(f"{STORE_ART} must define STRATEGIC_ARTEFACT_CATEGORIES: [&str; 7]")
    for category in STRATEGIC_CATEGORIES:
        if f'"{category}"' not in text:
            problems.append(f"{STORE_ART} must list the strategic category {category}")
    for function in STORE_ART_FUNCTIONS:
        if not has(text, rf"pub async fn {function}\("):
            problems.append(f"{STORE_ART} must define pub async fn {function}")
    for signature in (
        "pub async fn get_artefact_tx(",
        "pub async fn get_artefact_by_category_tx(",
        "pub async fn list_artefacts_tx(",
        "pub async fn update_artefact_tx(",
    ):
        block = fn_block(text, signature)
        if block and "tenant_id = $1" not in block:
            problems.append(
                f"{signature.split('(')[0].replace('pub async fn ', '')} must bind tenant_id explicitly"
            )
    for needle, message in (
        ("strategy_artefact_tenant_set_category_key", "insert_artefact_tx must map strategy_artefact_tenant_set_category_key to CategoryConflict"),
        ("FROM strategy_artefact WHERE tenant_id = $1 AND id = $2", "the artefact read must bind tenant_id and id"),
        ("AND strategy_set_id = $2 AND category = $3", "get_artefact_by_category_tx must scope by strategy set and category"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def test_problems(text):
    problems = []
    if not text.strip():
        return [f"{TESTS} is empty"]
    for tag in ("ICPGTM.1", "ICPGTM.2", "ICPGTM.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{TESTS} must bind @verify={tag}")
    if len(re.findall(r"#\[tokio::test", text)) < 3:
        problems.append(f"{TESTS} must carry at least three integration tests")
    for name in ALL_ACTIONS:
        if f'"{name}"' not in text:
            problems.append(f"{TESTS} must exercise {name}")
    for needle, message in (
        ("source_missing", "tests must cover the missing source refusal"),
        ("source_unapproved", "tests must cover the unapproved source refusal"),
        ("claim_unapproved", "tests must cover the unapproved claim refusal"),
        ("claim_missing", "tests must cover the missing claim refusal"),
        ("icp_profile_name_conflict", "tests must cover the duplicate profile name refusal"),
        ("icp_persona_name_conflict", "tests must cover the duplicate persona name refusal"),
        ("icp_segment_name_conflict", "tests must cover the duplicate segment name refusal"),
        ("unknown_strategic_category", "tests must cover the unknown artefact category refusal"),
        ("evidence_not_analyse_icp", "tests must cover the non-icp evidence refusal"),
        ("icp_evidence_malformed", "tests must cover malformed evidence"),
        ("unknown_field", "tests must prove a caller metric/score field is refused"),
        ("unmeasured", "tests must prove the explicit unmeasured state"),
        ("measured", "tests must prove the measured profiling read"),
        ("relrowsecurity", "tests must assert RLS is enabled"),
        ("relforcerowsecurity", "tests must assert RLS is forced"),
        ("23503", "tests must cover the composite tenant FK refusal"),
        ("conveyor_actions::registry::registry()", "tests must inspect the closed input schema"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def m8_problems(text):
    problems = []
    if not text.strip():
        return [f"{M8} is empty"]
    if "As a strategy owner" not in text or "so that" not in text:
        problems.append(
            f"{M8} must carry the BDD user story (As a strategy owner ... so that ...)"
        )
    if "Feature: ICP/profiling and GTM strategy artefacts" not in text:
        problems.append(f"{M8} must carry the Feature block")
    for tag in ("ICPGTM.1", "ICPGTM.2", "ICPGTM.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{M8} must carry @verify={tag}")
    if text.count("Scenario:") < 3:
        problems.append(f"{M8} must carry three @verify Scenario blocks")
    for keyword in ("Given", "When", "Then"):
        if keyword not in text:
            problems.append(f"{M8} Gherkin must use {keyword}")
    for name in ALL_ACTIONS:
        if name not in text:
            problems.append(f"documentation must name {name}")
    for needle, message in (
        ("migrations/0259_icp_gtm_campaign_management.sql", "documentation must name migration 0259"),
        ("crates/store/src/icp.rs", "documentation must name the ICP store module"),
        ("crates/store/src/strategy_artefact.rs", "documentation must name the artefact store module"),
        ("crates/actions/tests/icp_gtm.rs", "documentation must name the ICP test module"),
        ("scripts/ci/tests/merqi_icp_gtm.sh", "documentation must name the ICP harness"),
        ("merged in PR #3449", "documentation must state merged in PR #3449"),
        ("deployed 2026-12-25", "documentation must state deployed 2026-12-25"),
        ("live-pending", "documentation must keep every live clause live-pending"),
    ):
        if needle not in text:
            problems.append(f"{M8}: {message}")
    if text.count("merqi_icp_gtm.sh ICPGTM.") < 3:
        problems.append(f"{M8} Definition of Done must name the three harness commands")
    for forbidden in ("live-verified", "live complete", "live-complete"):
        if forbidden in text.lower():
            problems.append(f"{M8} must not claim a live-verified or live-complete clause")
    return problems


def m0_problems(text):
    problems = []
    if not text.strip():
        return [f"{M0} is empty"]
    g8 = re.search(r"^\| G8 \|.*$", text, re.M)
    if not g8:
        problems.append(f"{M0} must keep the G8 row")
    else:
        row = g8.group(0)
        for needle, message in (
            ("locally built source", "G8 row must record the locally built source"),
            ("strategy.artefact_set", "G8 row must name strategy.artefact_set"),
            ("strategy.icp_set", "G8 row must name strategy.icp_set"),
            ("strategy.icp_match", "G8 row must name strategy.icp_match"),
            ("0259", "G8 row must name migration 0259"),
            ("merged in PR #3449", "G8 row must state merged in PR #3449"),
            ("deployed 2026-12-25", "G8 row must state deployed 2026-12-25"),
            ("live-pending", "G8 row must keep the live clause live-pending"),
        ):
            if needle not in row:
                problems.append(f"{M0}: G8 {message}")
        if "**gate** — out of this increment" in row:
            problems.append(f"{M0}: G8 row still records the old unbuilt gate")
        for forbidden in ("live-verified", "live complete", "live-complete"):
            if forbidden in row.lower():
                problems.append(f"{M0}: G8 row must not claim {forbidden}")
    target = re.search(
        r"^\| Strategy \(BMC, Operating Model, GTM\) \|.*$", text, re.M
    )
    if not target:
        problems.append(f"{M0} must keep the Strategy (BMC, Operating Model, GTM) row")
    else:
        row = target.group(0)
        for needle, message in (
            ("strategy.artefact_set", "Strategy target row must name strategy.artefact_set"),
            ("merged in PR #3449", "Strategy target row must state merged in PR #3449"),
            ("deployed 2026-12-25", "Strategy target row must state deployed 2026-12-25"),
            ("live-pending", "Strategy target row must keep the live clause live-pending"),
        ):
            if needle not in row:
                problems.append(f"{M0}: Strategy target row {message}")
    return problems


def followup_problems(text):
    problems = []
    flat = " ".join(text.split())
    for col, table in (
        ("source_document_id", "icp_profile"),
        ("source_document_id", "icp_persona"),
        ("source_document_id", "icp_segment"),
        ("document_id", "strategy_artefact"),
    ):
        if f"FOREIGN KEY (tenant_id, {col}) REFERENCES document (tenant_id, id)" not in flat:
            problems.append(
                f"0264 must make {table}.{col} a tenant-composite FK to document (tenant_id, id)"
            )
    for trigger in ("campaign_target_append_only", "campaign_member_append_only"):
        if trigger not in flat:
            problems.append(f"0264 must add the append-only trigger {trigger}")
    return problems


def hash_check_problems(action_src):
    problems = []
    if "body does not match its recorded content hash" not in action_src:
        problems.append(
            "strategy.rs icp_match must verify the content_hash on the text-body evidence branch"
        )
    return problems


def base_errors(data):
    if TAG == "ICPGTM.1":
        return migration_problems(data[MIGRATION], data[SEED]) + followup_problems(data[FOLLOWUP])
    if TAG == "ICPGTM.2":
        return (
            action_problems(data[ACTIONS])
            + store_icp_problems(data[STORE_ICP])
            + store_artefact_problems(data[STORE_ART])
            + test_problems(data[TESTS])
            + hash_check_problems(data[ACTIONS])
        )
    return m8_problems(data[M8]) + m0_problems(data[M0])


def replace_in(key, old, new):
    def mutate(data):
        if old not in data[key]:
            raise AssertionError(f"fixture pattern not found in {key}: {old!r}")
        data[key] = data[key].replace(old, new)

    return mutate


def regex_in(key, pattern, repl):
    def mutate(data):
        mutated, count = re.subn(pattern, repl, data[key], flags=re.S)
        if count == 0:
            raise AssertionError(f"fixture pattern not found in {key}: {pattern!r}")
        data[key] = mutated

    return mutate


def insert_struct(key, struct_name, line):
    def mutate(data):
        needle = f"pub struct {struct_name} {{"
        if needle not in data[key]:
            raise AssertionError(f"fixture struct not found in {key}: {needle}")
        data[key] = data[key].replace(needle, needle + "\n" + line, 1)

    return mutate


def check_fixtures(fixtures):
    data = dict(texts)
    problems = []
    refused = 0
    for name, needle, mutate in fixtures:
        mutated = copy.deepcopy(data)
        try:
            mutate(mutated)
        except AssertionError as exc:
            problems.append(f"negative fixture {name!r} could not be applied: {exc}")
            continue
        errs = base_errors(mutated)
        if not errs:
            problems.append(f"negative fixture {name!r} was accepted")
        elif not any(needle in error for error in errs):
            problems.append(
                f"negative fixture {name!r} failed for the wrong reason "
                f"(expected {needle!r}, got {errs[:3]})"
            )
        else:
            refused += 1
    return problems, refused


texts = {}
errors = []
for rel in REQUIRED_FILES[TAG]:
    text = read_text(rel, errors)
    if not rel.startswith("migrations/") and not text.strip() and not any(
        rel in error for error in errors
    ):
        errors.append(f"{rel} is empty")
    texts[rel] = text

if errors:
    for error in errors:
        print(f"FAIL: {TAG} {error}")
    raise SystemExit(1)

base = base_errors(texts)
if base:
    for error in base:
        print(f"FAIL: {TAG} {error}")
    raise SystemExit(1)

if TAG == "ICPGTM.1":
    fixtures = [
        (
            "RLS enable dropped on icp_profile",
            "icp_profile must ENABLE ROW LEVEL SECURITY",
            replace_in(MIGRATION, "ALTER TABLE icp_profile ENABLE ROW LEVEL SECURITY;", ""),
        ),
        (
            "RLS force dropped on icp_profile",
            "icp_profile must FORCE ROW LEVEL SECURITY",
            replace_in(MIGRATION, "ALTER TABLE icp_profile FORCE ROW LEVEL SECURITY;", ""),
        ),
        (
            "tenant policy dropped on icp_persona",
            "icp_persona needs a tenant_isolation policy",
            replace_in(
                MIGRATION,
                "CREATE POLICY tenant_isolation ON icp_persona FOR ALL",
                "-- policy removed",
            ),
        ),
        (
            "profile FK single-column",
            "icp_profile needs a composite tenant FK to strategy_set",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, strategy_set_id)\n        REFERENCES strategy_set (tenant_id, id) ON DELETE CASCADE,\n    CONSTRAINT icp_profile_source_document_fk",
                "FOREIGN KEY (strategy_set_id)\n        REFERENCES strategy_set (id) ON DELETE CASCADE,\n    CONSTRAINT icp_profile_source_document_fk",
            ),
        ),
        (
            "evidence source made nullable",
            "icp_profile must carry source_document_id uuid NOT NULL",
            replace_in(
                MIGRATION,
                "    source_document_id uuid NOT NULL,\n    source_ref         text,\n    version            bigint NOT NULL DEFAULT 1 CHECK (version > 0),\n    created_by         uuid,\n    updated_by         uuid,\n    created_at         timestamptz NOT NULL DEFAULT now(),\n    updated_at         timestamptz NOT NULL DEFAULT now(),\n    CONSTRAINT icp_profile_tenant_fk",
                "    source_document_id uuid,\n    source_ref         text,\n    version            bigint NOT NULL DEFAULT 1 CHECK (version > 0),\n    created_by         uuid,\n    updated_by         uuid,\n    created_at         timestamptz NOT NULL DEFAULT now(),\n    updated_at         timestamptz NOT NULL DEFAULT now(),\n    CONSTRAINT icp_profile_tenant_fk",
            ),
        ),
        (
            "segment version column dropped",
            "icp_segment must carry a version column",
            replace_in(
                MIGRATION,
                "    source_ref         text,\n    version            bigint NOT NULL DEFAULT 1 CHECK (version > 0),\n    created_by         uuid,\n    updated_by         uuid,\n    created_at         timestamptz NOT NULL DEFAULT now(),\n    updated_at         timestamptz NOT NULL DEFAULT now(),\n    CONSTRAINT icp_segment_tenant_fk",
                "    source_ref         text,\n    created_by         uuid,\n    updated_by         uuid,\n    created_at         timestamptz NOT NULL DEFAULT now(),\n    updated_at         timestamptz NOT NULL DEFAULT now(),\n    CONSTRAINT icp_segment_tenant_fk",
            ),
        ),
        (
            "strategic category dropped from CHECK",
            "strategy_artefact category CHECK lacks go-to-market",
            replace_in(MIGRATION, "        'go-to-market',\n", ""),
        ),
        (
            "strategy_claim tenant key dropped",
            "strategy_claim needs the additive tenant-composite key",
            replace_in(
                MIGRATION,
                "ALTER TABLE strategy_claim\n    ADD CONSTRAINT strategy_claim_tenant_id_key UNIQUE (tenant_id, id);",
                "-- key removed",
            ),
        ),
        (
            "artefact claim FK single-column",
            "strategy_artefact_claim needs a composite tenant FK to strategy_artefact",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, artefact_id)\n        REFERENCES strategy_artefact (tenant_id, id) ON DELETE CASCADE,",
                "FOREIGN KEY (artefact_id)\n        REFERENCES strategy_artefact (id) ON DELETE CASCADE,",
            ),
        ),
        (
            "destructive DROP added",
            "expand-only",
            regex_in(MIGRATION, r"\Z", "\nDROP TABLE strategy_artefact;\n"),
        ),
    ]
    summary = (
        "migration 0259 defines the tenant-scoped ICP and strategy-artefact tables "
        "(ENABLE+FORCE RLS, tenant_isolation policies, composite tenant FKs, evidence sources, "
        "versions, strategy_claim tenant key, the seven strategic category CHECK aligned with "
        "seed/output-standard.json) and is expand-only"
    )
elif TAG == "ICPGTM.2":
    fixtures = [
        (
            "icp_get read scope lightened",
            'strategy.icp_get declaration must carry scopes = ["documents:read"]',
            regex_in(
                ACTIONS,
                r'(name = "strategy\.icp_get",\s+version = 1,\s+kind = "internal",\s+)'
                r'scopes = \["documents:read"\]',
                r'\1scopes = ["documents:write"]',
            ),
        ),
        (
            "icp_match input opened",
            "StrategyIcpMatchIn must be a closed input",
            replace_in(
                ACTIONS,
                "#[serde(deny_unknown_fields)]\npub struct StrategyIcpMatchIn {",
                "pub struct StrategyIcpMatchIn {",
            ),
        ),
        (
            "strategy.set_list declaration dropped",
            "strategy.set_list",
            replace_in(
                ACTIONS,
                'name = "strategy.set_list"',
                'name = "strategy.set_unknown"',
            ),
        ),
        (
            "StrategySetListIn input opened",
            "StrategySetListIn must be a closed input",
            replace_in(
                ACTIONS,
                "#[serde(deny_unknown_fields)]\npub struct StrategySetListIn {",
                "pub struct StrategySetListIn {",
            ),
        ),
        (
            "caller metric field injected",
            "StrategyIcpMatchIn must not accept any caller-supplied metric",
            insert_struct(ACTIONS, "StrategyIcpMatchIn", "    pub score: f64,"),
        ),
        (
            "claim_unapproved code changed",
            "cited claims must refuse 409 claim_unapproved",
            replace_in(ACTIONS, '"claim_unapproved"', '"claim_not_ready"'),
        ),
        (
            "source_missing code dropped",
            "source_missing",
            replace_in(ACTIONS, '"source_missing"', '"source_absent"'),
        ),
        (
            "artefact category validation removed",
            "unknown_strategic_category",
            replace_in(ACTIONS, '"unknown_strategic_category"', '"unknown_category"'),
        ),
        (
            "artefact governed document create dropped",
            "must create a governed document",
            replace_in(ACTIONS, "create_document_tx(", "create_other_tx("),
        ),
        (
            "unmeasured state dropped",
            "evidence_state unmeasured",
            replace_in(ACTIONS, 'evidence_state: "unmeasured"', 'evidence_state: "unknown"'),
        ),
        (
            "publish gate artefact claim check dropped",
            "require_publishable_tx must refuse publishing an artefact document",
            replace_in(
                ACTIONS,
                "        let claim_ids =\n            store::strategy_artefact::list_artefact_claim_ids_tx(&mut *conn, tenant, artefact_id)\n                .await\n                .map_err(|error| store_error(error, action))?;",
                "        let claim_ids: Vec<Uuid> = Vec::new();",
            ),
        ),
        (
            "icp store tenant binding dropped",
            "get_profile_tx must bind tenant_id explicitly",
            replace_in(
                STORE_ICP,
                "FROM icp_profile WHERE tenant_id = $1 AND id = $2",
                "FROM icp_profile WHERE id = $2",
            ),
        ),
        (
            "icp evidence kind guard weakened",
            "latest_icp_evidence_tx must select only meta.kind = 'icp'",
            replace_in(STORE_ICP, "meta->>'kind' = 'icp'", "meta->>'kind' = 'any'"),
        ),
        (
            "artefact category count reduced",
            "STRATEGIC_ARTEFACT_CATEGORIES: [&str; 7]",
            replace_in(
                STORE_ART,
                "pub const STRATEGIC_ARTEFACT_CATEGORIES: [&str; 7]",
                "pub const STRATEGIC_ARTEFACT_CATEGORIES: [&str; 6]",
            ),
        ),
        (
            "artefact store tenant binding dropped",
            "the artefact read must bind tenant_id and id",
            replace_in(
                STORE_ART,
                "FROM strategy_artefact WHERE tenant_id = $1 AND id = $2",
                "FROM strategy_artefact WHERE id = $2",
            ),
        ),
        (
            "tests drop ICPGTM.2 binding",
            "@verify=ICPGTM.2",
            replace_in(TESTS, "@verify=ICPGTM.2", "@verify=ICPGTM.9"),
        ),
        (
            "tests drop the unapproved claim refusal",
            "tests must cover the unapproved claim refusal",
            replace_in(TESTS, "claim_unapproved", "claim_pending"),
        ),
    ]
    summary = (
        "strategy.icp_*/persona_set/segment_set/icp_match and strategy.artefact_* extend the "
        "strategy.* family with closed inputs, evidence/claim validation, governed document "
        "linkage, explicit unmeasured profiling and tenant-scoped stores; tests bind ICPGTM.1-3"
    )
else:
    fixtures = [
        (
            "M8 @verify tag removed",
            "@verify=ICPGTM.2",
            replace_in(M8, "@verify=ICPGTM.2", "@verify=REMOVED"),
        ),
        (
            "M8 live-pending upgraded to live-verified",
            "live-verified",
            replace_in(M8, "live-pending", "live-verified"),
        ),
        (
            "M8 user story removed",
            "BDD user story",
            replace_in(M8, "As a strategy owner", "The strategy owner"),
        ),
        (
            "M8 action name removed",
            "name strategy.icp_match",
            replace_in(M8, "strategy.icp_match", "strategy.unknown"),
        ),
        (
            "M8 migration path removed",
            "name migration 0259",
            replace_in(
                M8,
                "migrations/0259_icp_gtm_campaign_management.sql",
                "migrations/removed.sql",
            ),
        ),
        (
            "M8 PR merge status dropped",
            "merged in PR #3449",
            replace_in(M8, "merged in PR #3449", "pending"),
        ),
        (
            "M8 scenario removed",
            "three @verify Scenario blocks",
            regex_in(M8, r"Scenario:", "Case:"),
        ),
        (
            "M0 G8 old gate restored",
            "G8 row still records the old unbuilt gate",
            replace_in(
                M0,
                "locally built source — WP-IGC closes the local read gap in source",
                "**gate** — out of this increment; no invented read",
            ),
        ),
        (
            "M0 G8 action name removed",
            "G8 row must name strategy.icp_match",
            replace_in(M0, "strategy.icp_match", "strategy.unknown"),
        ),
        (
            "M0 G8 live-pending upgraded",
            "G8 row must keep the live clause live-pending",
            replace_in(M0, "live-pending", "live-verified"),
        ),
        (
            "M0 G8 migration removed",
            "G8 row must name migration 0259",
            replace_in(M0, "migration 0259", "migration removed"),
        ),
    ]
    summary = (
        "M8 strategy-capability.md and owner-vision-coverage.md (G8) record the local ICP/"
        "artefact build honestly with the BDD story, Gherkin ICPGTM.1-3 scenarios, preflight "
        "pending and live-pending clauses"
    )

problems, refused = check_fixtures(fixtures)
if problems:
    for problem in problems:
        print(f"FAIL: {TAG} {problem}")
    raise SystemExit(1)

print(f"ok: {TAG} {summary}; {refused} negative fixtures refused")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  ICPGTM.1 | ICPGTM.2 | ICPGTM.3) run_check "$scenario" ;;
  "")
    run_check ICPGTM.1
    run_check ICPGTM.2
    run_check ICPGTM.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.1|ICPGTM.2|ICPGTM.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_icp_gtm: FAIL" >&2
  exit 1
fi
