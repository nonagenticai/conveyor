#!/usr/bin/env bash
# WP-M4.1 — target discovery/enrichment recording: migration 0261, discovery.* actions, store,
# seeded procedure definition, tests and docs.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_discovery.sh DISC.1
#   bash scripts/ci/tests/merqi_discovery.sh DISC.2
#   bash scripts/ci/tests/merqi_discovery.sh DISC.3
#   bash scripts/ci/tests/merqi_discovery.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: DISC.<n> ...` / `FAIL: DISC.<n> ...` line and exits non-zero on
# failure; unknown scenario exits 2. Negative fixtures mutate the real file contents in memory
# only and require each tampered migration/action/store/test/doc/definition fixture to be
# refused for the intended reason.
#
# @verify=DISC.1 migration 0261 defines the tenant-scoped append-only discovery_record table
#                 (ENABLE+FORCE RLS, tenant_isolation policy, composite tenant FKs to campaign
#                 and icp_profile, owner/creator FKs, company/contact counts, payload, append-only
#                 trigger refusing UPDATE/DELETE) and is expand-only; negative fixtures (dropped
#                 RLS/policy, single-column FK, dropped trigger, removed column, destructive DROP)
#                 are refused.
# @verify=DISC.2 discovery.record/get/list declare closed schemas; discovery.record reuses the
#                 existing sales_pipeline typed-card store path (crm_company/crm_contact cards,
#                 contact_company_link) plus trace links and the append-only discovery_record,
#                 validates the campaign/profile/owner and every cited active tenant evidence
#                 document before writing, refuses missing/inactive/non-evidence sources, bought
#                 list/unknown kinds, unproven explicit consent and reserved attributes with named
#                 errors, makes no external call, and is tenant-scoped; tests bind DISC.1-3.
#                 Negative fixtures (bought-list variant injected, caller bought_list field,
#                 evidence/category check dropped, consent rule dropped, tenant scope dropped,
#                 store path dropped, trace link dropped, scope lightened, refusal test dropped)
#                 are refused.
# @verify=DISC.3 docs record the local discovery recording build, the seeded procedure
#                 definition (seed/content-produce-procedures.json row plus
#                 docs/plans/merqi/M4/discovery-procedure.json; registered actions
#                 research.web_capture/analyse.site/discovery.record, no-bought-lists and
#                 evidence-required rules) with BDD story, Gherkin DISC.1-3 and every live clause
#                 live-pending (no live discovery claim); negative fixtures (dropped @verify tag,
#                 live-pending upgraded, dropped story/action/migration/table/definition mention,
#                 definition rule or step tampered, seed row or step tampered) are refused.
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
if TAG not in ("DISC.1", "DISC.2", "DISC.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0261_campaign_performance_discovery.sql"
FOLLOWUP = "migrations/0265_tenant_composite_document_and_board_list_fks.sql"
ACTIONS = "crates/actions/src/discovery.rs"
STORE = "crates/store/src/discovery.rs"
TESTS = "crates/actions/tests/discovery.rs"
DESIGN = "docs/plans/merqi/M4/architecture-design.md"
NOTE = "docs/plans/merqi/M4/discovery.md"
DEF = "docs/plans/merqi/M4/discovery-procedure.json"
SEED = "seed/content-produce-procedures.json"

REQUIRED_FILES = {
    "DISC.1": [MIGRATION, FOLLOWUP],
    "DISC.2": [ACTIONS, STORE, TESTS],
    "DISC.3": [DESIGN, NOTE, DEF, SEED],
}

EXPECTED_DISCOVERY_COLUMNS = [
    "id",
    "tenant_id",
    "campaign_id",
    "icp_profile_id",
    "board_id",
    "list_id",
    "owner_id",
    "company_count",
    "contact_count",
    "payload",
    "created_by",
    "created_at",
]

EXPECTED_ACTIONS = [
    "discovery.record",
    "discovery.get",
    "discovery.list",
]

EXPECTED_STEPS = [
    "research.web_capture",
    "analyse.site",
    "discovery.record",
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
    found = {}
    for match in re.finditer(r"#\[crate::action\((.*?)\)\]\s*async fn", text, re.S):
        decl = match.group(1)
        name_match = re.search(r'name\s*=\s*"([^"]+)"', decl)
        if name_match:
            found[name_match.group(1)] = decl
    return found


def migration_problems(text):
    problems = []
    if not text.strip():
        return ["migration file is empty"]
    table = re.search(r"CREATE TABLE discovery_record\s*\((.*?)\n\);", text, re.S)
    if not table:
        problems.append("migration must CREATE TABLE discovery_record")
        body = ""
    else:
        body = table.group(1)
    for column in EXPECTED_DISCOVERY_COLUMNS:
        if not re.search(rf"^\s*{column}\s+", body, re.M):
            problems.append(f"discovery_record lacks column {column}")
    if not has(text, r"ALTER TABLE discovery_record\s+ENABLE ROW LEVEL SECURITY"):
        problems.append("discovery_record must ENABLE ROW LEVEL SECURITY")
    if not has(text, r"ALTER TABLE discovery_record\s+FORCE ROW LEVEL SECURITY"):
        problems.append("discovery_record must FORCE ROW LEVEL SECURITY")
    if not has(
        text,
        r"CREATE POLICY tenant_isolation ON discovery_record\s+FOR ALL\s+"
        r"USING \(tenant_id = app_current_tenant\(\)\)\s+"
        r"WITH CHECK \(tenant_id = app_current_tenant\(\)\)",
    ):
        problems.append(
            "discovery_record needs a tenant_isolation policy on app_current_tenant()"
        )
    if not has(
        text,
        r"FOREIGN KEY \(tenant_id, campaign_id\)\s+REFERENCES campaign \(tenant_id, id\)",
    ):
        problems.append(
            "discovery_record needs a composite tenant FK to campaign (tenant_id, id)"
        )
    if not has(
        text,
        r"FOREIGN KEY \(tenant_id, icp_profile_id\)\s+REFERENCES icp_profile \(tenant_id, id\)",
    ):
        problems.append(
            "discovery_record needs a composite tenant FK to icp_profile (tenant_id, id)"
        )
    if not has(text, r"CHECK \(company_count >= 0\)") or not has(
        text, r"CHECK \(contact_count >= 0\)"
    ):
        problems.append(
            "discovery_record needs non-negative company_count and contact_count checks"
        )
    if not has(text, r"CREATE FUNCTION refuse_discovery_record_rewrite\(\) RETURNS trigger"):
        problems.append(
            "discovery_record needs the refuse_discovery_record_rewrite trigger function"
        )
    if not has(
        text,
        r"CREATE TRIGGER discovery_record_append_only\s+"
        r"BEFORE UPDATE OR DELETE ON discovery_record\s+"
        r"FOR EACH ROW\s+EXECUTE FUNCTION refuse_discovery_record_rewrite\(\)",
    ):
        problems.append(
            "discovery_record needs the append-only BEFORE UPDATE OR DELETE trigger discovery_record_append_only"
        )
    if re.search(r"\bDROP\s+(TABLE|COLUMN|CONSTRAINT)\b", text, re.I):
        problems.append("migration is not expand-only: DROP found")
    if re.search(r"\bTRUNCATE\b", text, re.I):
        problems.append("migration is not expand-only: TRUNCATE found")
    if re.search(r"\bDELETE FROM\b", text, re.I):
        problems.append("migration is not expand-only: DELETE FROM found")
    return problems


def action_problems(text):
    problems = []
    decls = action_decls(text)
    for name in EXPECTED_ACTIONS:
        if name not in decls:
            problems.append(f"{ACTIONS} must declare the {name} action")
    if "discovery.record" in decls:
        decl = decls["discovery.record"]
        for expected in (
            'scopes = ["cards:write"]',
            'effect = "write"',
            "idempotent = false",
            'tenancy = "tenant"',
        ):
            if expected not in decl:
                problems.append(f"discovery.record declaration must carry {expected}")
    for name in ("discovery.get", "discovery.list"):
        if name in decls:
            decl = decls[name]
            for expected in (
                'scopes = ["cards:read"]',
                'effect = "read"',
                "idempotent = true",
                'tenancy = "tenant"',
            ):
                if expected not in decl:
                    problems.append(f"{name} declaration must carry {expected}")
    struct = re.search(r"pub struct DiscoveryRecordIn\s*\{(.*?)\n\}", text, re.S)
    if not struct:
        problems.append(f"{ACTIONS} must define DiscoveryRecordIn")
    else:
        body = struct.group(1)
        for field in (
            "campaign_id",
            "icp_profile_id",
            "board_id",
            "list_id",
            "owner_id",
            "companies",
            "contacts",
        ):
            if not re.search(rf"\bpub {field}:\s*[^,]+", body):
                problems.append(f"DiscoveryRecordIn must declare pub {field}")
        if re.search(
            r"\bpub\s+(bought_list|buyer_list|purchased_list|consent|sources|evidence)\s*:",
            body,
        ):
            problems.append(
                "DiscoveryRecordIn must not accept a bought-list, consent or raw evidence override field"
            )
        if "deny_unknown_fields" not in text[: struct.start()][-120:]:
            problems.append(
                "DiscoveryRecordIn must carry serde(deny_unknown_fields)"
            )
    if re.search(r"\bBoughtList\b|bought_list\s*,", text):
        problems.append(
            "DiscoverySourceKind must not carry a BoughtList/bought_list variant"
        )
    for variant in ("WebCapture", "ResearchEvidence", "SiteAnalysis", "ConsentRecord"):
        if not re.search(rf"\b{variant}\s*,", text):
            problems.append(
                f"DiscoverySourceKind must declare the {variant} variant"
            )
    for variant in ("ExplicitConsent", "PublicBusinessContact", "NotRecorded"):
        if not re.search(rf"\b{variant}\s*,", text):
            problems.append(
                f"DiscoveryConsentBasis must declare the {variant} variant"
            )
    record = fn_block(text, "async fn discovery_record(")
    if not record:
        problems.append(f"{ACTIONS} must define the discovery_record handler")
    else:
        checks = [
            (
                "get_campaign_management_tx(&mut *tx, ctx.tenant, input.campaign_id)",
                "discovery.record must read the campaign tenant-scoped",
            ),
            (
                "get_profile_tx(&mut *tx, ctx.tenant, input.icp_profile_id)",
                "discovery.record must read the ICP target profile tenant-scoped",
            ),
            (
                '"target_profile_mismatch"',
                "discovery.record must refuse a campaign anchored to another target profile with target_profile_mismatch",
            ),
            (
                "is_tenant_member_tx(&mut *tx, ctx.tenant, input.owner_id)",
                "discovery.record must require an active tenant owner",
            ),
            (
                '"discovery_empty"',
                "discovery.record must refuse an empty discovery run with discovery_empty",
            ),
            (
                '"discovery_consent_evidence_required"',
                "discovery.record must require a consent_record source for explicit_consent",
            ),
            (
                "insert_typed_card_tx(",
                "discovery.record must write typed cards through insert_typed_card_tx",
            ),
            (
                "COMPANY_CARD_TYPE_CODE",
                "discovery.record must write crm_company cards",
            ),
            (
                "CONTACT_CARD_TYPE_CODE",
                "discovery.record must write crm_contact cards",
            ),
            (
                "insert_company_tx(",
                "discovery.record must write the typed company row",
            ),
            (
                "insert_contact_tx(",
                "discovery.record must write the typed contact row",
            ),
            (
                "insert_contact_company_link_tx(",
                "discovery.record must link the contact to its company through contact_company_link",
            ),
            (
                "link_card_evidence_traces(",
                "discovery.record must write campaign/card -> evidence trace links",
            ),
            (
                "insert_discovery_record_tx(",
                "discovery.record must append the discovery_record row",
            ),
            (
                "ctx.tenant",
                "discovery.record must bind ctx.tenant",
            ),
        ]
        for needle, message in checks:
            if needle not in record:
                if needle == "link_card_evidence_traces(" and "link_card_evidence_traces" in text:
                    continue
                problems.append(message)
    for needle, message in (
        (
            '"discovery_source_required"',
            "discovery.record must refuse an item with no evidence source",
        ),
        (
            '"discovery_source_missing"',
            "discovery.record must refuse a missing or foreign source document with discovery_source_missing",
        ),
        (
            '"discovery_source_inactive"',
            "discovery.record must refuse an inactive source document with discovery_source_inactive",
        ),
        (
            "document.category.as_deref() != Some(EVIDENCE_CATEGORY)",
            "discovery.record must refuse a non-evidence source with discovery_source_not_evidence",
        ),
        (
            '"discovery_source_not_evidence"',
            "discovery.record must name discovery_source_not_evidence for a non-evidence source",
        ),
        (
            '"reserved_attribute"',
            "discovery.record must refuse reserved attributes with reserved_attribute",
        ),
    ):
        if needle not in text:
            problems.append(message)
    if "insert_trace_link_if_absent_tx(" not in text:
        problems.append(
            "discovery.record must write trace links with insert_trace_link_if_absent_tx"
        )
    if "reqwest" in text or "ureq::" in text or "http://" in text or "https://" in text:
        problems.append(
            "discovery.rs must make no external call of its own beyond registered actions"
        )
    for name, handler in (
        ("discovery.get", "async fn discovery_get("),
        ("discovery.list", "async fn discovery_list("),
    ):
        if not fn_block(text, handler):
            problems.append(f"{ACTIONS} must define the {name} handler")
    get_fn = fn_block(text, "async fn discovery_get(")
    if get_fn and not (
        "get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)" in get_fn
        and "get_discovery_record_tx(" in get_fn
        and "input.discovery_id" in get_fn
    ):
        problems.append(
            "discovery.get must be tenant and campaign scoped by input.campaign_id/input.discovery_id"
        )
    list_fn = fn_block(text, "async fn discovery_list(")
    if list_fn and not (
        "list_discovery_records_tx(" in list_fn
        and "input.campaign_id" in list_fn
        and "ctx.tenant" in list_fn
    ):
        problems.append(
            "discovery.list must be tenant and campaign scoped and return Page<DiscoveryRecordOut>"
        )
    return problems


def store_problems(text):
    problems = []
    for function in (
        "insert_discovery_record_tx",
        "get_discovery_record_tx",
        "list_discovery_records_tx",
    ):
        if not has(text, rf"pub async fn {function}\("):
            problems.append(f"{STORE} must define pub async fn {function}")
    insert = fn_block(text, "pub async fn insert_discovery_record_tx(")
    if insert:
        for needle, message in (
            ("INSERT INTO discovery_record", "insert_discovery_record_tx must insert discovery_record"),
            ("new.campaign_id", "insert_discovery_record_tx must store the campaign id"),
            ("new.icp_profile_id", "insert_discovery_record_tx must store the icp profile id"),
            ("new.payload", "insert_discovery_record_tx must store the payload"),
            ("tenant_id", "insert_discovery_record_tx must bind tenant_id"),
        ):
            if needle not in insert:
                problems.append(message)
    get_fn = fn_block(text, "pub async fn get_discovery_record_tx(")
    if get_fn and not (
        "tenant_id = $1" in get_fn and "campaign_id = $2" in get_fn and "id = $3" in get_fn
    ):
        problems.append(
            "get_discovery_record_tx must bind tenant_id, campaign_id and id"
        )
    list_fn = fn_block(text, "pub async fn list_discovery_records_tx(")
    if list_fn and not (
        "tenant_id = $1" in list_fn
        and "campaign_id = $2" in list_fn
        and "ORDER BY created_at DESC, id DESC" in list_fn
    ):
        problems.append(
            "list_discovery_records_tx must be tenant/campaign-scoped newest-first"
        )
    return problems


def test_problems(text):
    problems = []
    if not text.strip():
        return [f"{TESTS} is empty"]
    for tag in ("DISC.1", "DISC.2", "DISC.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{TESTS} must bind @verify={tag}")
    tests = re.findall(r"#\[(?:tokio::)?test", text)
    if len(tests) < 3:
        problems.append(f"{TESTS} must carry at least three tests")
    for name in EXPECTED_ACTIONS:
        if f'"{name}"' not in text:
            problems.append(f"{TESTS} must exercise {name}")
    for needle, message in (
        ("discovery_source_required", "tests must cover the missing-source refusal"),
        ("discovery_source_missing", "tests must cover a missing/foreign source document refusal"),
        ("discovery_source_inactive", "tests must cover an inactive source refusal"),
        ("discovery_source_not_evidence", "tests must cover a non-evidence (bought-list/arbitrary) source refusal"),
        ("bought_list", "tests must cover the closed source-kind refusal"),
        ("discovery_consent_evidence_required", "tests must cover the explicit-consent evidence rule"),
        ("target_profile_mismatch", "tests must cover a campaign/target-profile mismatch"),
        ("reserved_attribute", "tests must cover the reserved attribute refusal"),
        ("23514", "tests must cover the append-only discovery_record refusal"),
        ("relrowsecurity", "tests must assert RLS is enabled"),
        ("relforcerowsecurity", "tests must assert RLS is forced"),
        ("conveyor_actions::registry::registry()", "tests must inspect the closed input schema"),
        ("discovery-procedure.json", "tests must inspect the seeded procedure definition"),
        ("content-produce-procedures.json", "tests must inspect the seeded procedure row"),
        ("process_seed::apply_all", "tests must assert the seeded procedure publishes"),
        ("crm_company", "tests must assert the crm_company typed card"),
        ("crm_contact", "tests must assert the crm_contact typed card"),
        ("contact_company_link", "tests must assert the typed contact-company link"),
        ("trace_link", "tests must assert the campaign/card/evidence trace links"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def note_problems(text):
    problems = []
    if not text.strip():
        return [f"{NOTE} is empty"]
    if "As a marketing operator" not in text or "so that" not in text:
        problems.append(
            f"{NOTE} must carry the BDD user story (As a ... I want ... so that ...)"
        )
    if "Feature: A target is discovered, enriched and recorded as typed cards" not in text:
        problems.append(f"{NOTE} must carry the Feature block")
    for tag in ("DISC.1", "DISC.2", "DISC.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{NOTE} must carry @verify={tag}")
    if text.count("Scenario:") < 3:
        problems.append(f"{NOTE} must carry three @verify Scenario blocks")
    for keyword in ("Given", "When", "Then"):
        if keyword not in text:
            problems.append(f"{NOTE} Gherkin must use {keyword}")
    for needle, message in (
        ("discovery.record", "documentation must name discovery.record"),
        ("discovery.get", "documentation must name discovery.get"),
        ("discovery.list", "documentation must name discovery.list"),
        ("migrations/0261_campaign_performance_discovery.sql", "documentation must name migration 0261"),
        ("discovery_record", "documentation must name the discovery_record table"),
        ("research.web_capture", "documentation must name research.web_capture"),
        ("analyse.site", "documentation must name analyse.site"),
        ("webscraper.scrape_url", "documentation must name the existing webscraper action"),
        ("discovery-procedure.json", "documentation must name the seeded procedure definition"),
        ("seed/content-produce-procedures.json", "documentation must name the seeded procedure row"),
        ("evidence", "documentation must record the evidence requirement"),
        ("bought", "documentation must state the no-bought-lists rule"),
    ):
        if needle not in text:
            problems.append(f"{NOTE}: {message}")
    if "live-pending" not in text:
        problems.append(f"{NOTE} must keep every live clause live-pending")
    if "live-verified" in text or "live complete" in text or "live-complete" in text:
        problems.append(
            f"{NOTE} must not claim a live-verified or live-complete clause"
        )
    return problems


def design_problems(text):
    problems = []
    if not text.strip():
        return [f"{DESIGN} is empty"]
    for needle, message in (
        ("discovery.record", "design must name discovery.record"),
        ("discovery.get", "design must name discovery.get"),
        ("discovery.list", "design must name discovery.list"),
        ("discovery-procedure.json", "design must name the prepared procedure definition"),
        ("migrations/0261_campaign_performance_discovery.sql", "design must name migration 0261"),
        ("docs/plans/merqi/M4/discovery.md", "design must reference the discovery acceptance note"),
        ("category = 'evidence'", "design must record the evidence rule"),
        ("bought", "design must state the no-bought-lists rule"),
    ):
        if needle not in text:
            problems.append(f"{DESIGN}: {message}")
    if "live-pending" not in text:
        problems.append(f"{DESIGN} must keep every live clause live-pending")
    if "live-verified" in text or "live complete" in text or "live-complete" in text:
        problems.append(
            f"{DESIGN} must not claim a live-verified or live-complete clause"
        )
    return problems


def definition_problems(text):
    problems = []
    if not text.strip():
        return [f"{DEF} is empty"]
    try:
        data = json.loads(text)
    except Exception as exc:
        return [f"{DEF} is not valid JSON: {exc}"]
    if data.get("status") != "seeded":
        problems.append(
            f"{DEF} status must be seeded once the procedure is in the process seed"
        )
    procedure = data.get("procedure", {})
    if procedure.get("key") != "merqi.marketing.target_discovery":
        problems.append(
            f"{DEF} must carry procedure.key merqi.marketing.target_discovery"
        )
    steps = procedure.get("steps", [])
    actions = [step.get("action") for step in steps if isinstance(step, dict)]
    for expected in EXPECTED_STEPS:
        if expected not in actions:
            problems.append(
                f"{DEF} seeded procedure must name action {expected}"
            )
    if len(actions) != len(EXPECTED_STEPS):
        problems.append(
            f"{DEF} seeded procedure must carry exactly the steps {EXPECTED_STEPS}"
        )
    related = [
        entry.get("action")
        for entry in data.get("related_actions", [])
        if isinstance(entry, dict)
    ]
    for expected in (
        "webscraper.scrape_url",
        "webscraper.scrape_bulk",
        "research.web_capture",
        "analyse.site",
        "company.create",
        "contact.create",
        "lead.capture",
    ):
        if expected not in related:
            problems.append(f"{DEF} related_actions must name {expected}")
    rules = data.get("rules", {})
    if rules.get("no_bought_lists") is not True:
        problems.append(f"{DEF} rules.no_bought_lists must be true")
    if rules.get("evidence_required") is not True:
        problems.append(f"{DEF} rules.evidence_required must be true")
    kinds = rules.get("closed_source_kinds", [])
    if "bought_list" in kinds or any("bought" in str(kind) for kind in kinds):
        problems.append(f"{DEF} closed_source_kinds must not include bought_list")
    for kind in ("web_capture", "research_evidence", "site_analysis", "consent_record"):
        if kind not in kinds:
            problems.append(f"{DEF} closed_source_kinds must include {kind}")
    if not isinstance(rules.get("seed_wiring"), str) or not rules["seed_wiring"].strip():
        problems.append(
            f"{DEF} rules must record the seed_wiring that installs the content-procedure row"
        )
    if "no_seed_edit" in rules:
        problems.append(f"{DEF} rules must not keep the no_seed_edit handoff")
    return problems


def seed_problems(text):
    problems = []
    if not text.strip():
        return [f"{SEED} is empty"]
    try:
        document = json.loads(text)
    except Exception as exc:
        return [f"{SEED} is not valid JSON: {exc}"]
    rows = []
    for section in ("stages", "procedures"):
        for row in document.get(section, []):
            if isinstance(row, dict) and row.get("key") == "merqi.marketing.target_discovery":
                rows.append((section, row))
    if len(rows) != 1:
        problems.append(
            f"{SEED} must carry the merqi.marketing.target_discovery row exactly once "
            f"(found {len(rows)})"
        )
        return problems
    section, row = rows[0]
    if section != "procedures":
        problems.append(
            f"{SEED} merqi.marketing.target_discovery must live in the procedures array"
        )
    steps = row.get("steps", [])
    actions = [step.get("action") for step in steps if isinstance(step, dict)]
    if actions != EXPECTED_STEPS:
        problems.append(
            f"{SEED} target discovery steps must be {EXPECTED_STEPS} in order (got {actions})"
        )
    if not isinstance(row.get("title"), str) or not row["title"].strip():
        problems.append(f"{SEED} target discovery row must carry a title")
    if not isinstance(row.get("description"), str) or not row["description"].strip():
        problems.append(f"{SEED} target discovery row must carry a description")
    for index, step in enumerate(steps):
        if not isinstance(step, dict):
            continue
        if not isinstance(step.get("input_template"), dict):
            problems.append(
                f"{SEED} target discovery step {index + 1} must carry an input_template"
            )
        if not isinstance(step.get("inspection"), dict) or not step.get("inspection"):
            problems.append(
                f"{SEED} target discovery step {index + 1} must carry an inspection"
            )
        if not isinstance(step.get("acceptance_criteria"), list) or not step.get("acceptance_criteria"):
            problems.append(
                f"{SEED} target discovery step {index + 1} must carry acceptance_criteria"
            )
        if not isinstance(step.get("outputs"), list) or not step.get("outputs"):
            problems.append(
                f"{SEED} target discovery step {index + 1} must name its outputs"
            )
    if len(steps) == 3:
        if steps[1].get("input_template", {}).get("document_id") != "{{steps.1.output.document_id}}":
            problems.append(
                f"{SEED} target discovery step 2 must read steps.1.output.document_id"
            )
        step3 = steps[2].get("input_template", {})
        for field in (
            "campaign_id",
            "icp_profile_id",
            "board_id",
            "list_id",
            "owner_id",
            "companies",
            "contacts",
        ):
            if field not in step3:
                problems.append(
                    f"{SEED} target discovery step 3 must pass {field}"
                )
    return problems


def followup_problems(text):
    problems = []
    flat = " ".join(text.split())
    for col, parent in (("board_id", "board"), ("list_id", "list")):
        if f"FOREIGN KEY (tenant_id, {col}) REFERENCES {parent} (tenant_id, id)" not in flat:
            problems.append(
                f"0265 must add the tenant-composite FK discovery_record.{col} -> {parent}(tenant_id, id)"
            )
    return problems


def consent_meta_problems(action_src, test_src):
    problems = []
    if 'discovery_consent_document_required' not in action_src:
        problems.append(
            "discovery.record must refuse a consent_record label on a document whose "
            "meta.kind is not consent_record"
        )
    if 'discovery_consent_document_required' not in test_src:
        problems.append("discovery test must cover the relabeled consent_record refusal")
    return problems


def base_errors(data):
    if TAG == "DISC.1":
        return migration_problems(data[MIGRATION]) + followup_problems(data[FOLLOWUP])
    if TAG == "DISC.2":
        return (
            action_problems(data[ACTIONS])
            + store_problems(data[STORE])
            + test_problems(data[TESTS])
            + consent_meta_problems(data[ACTIONS], data[TESTS])
        )
    return (
        note_problems(data[NOTE])
        + design_problems(data[DESIGN])
        + definition_problems(data[DEF])
        + seed_problems(data[SEED])
    )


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

if TAG == "DISC.1":
    fixtures = [
        (
            "RLS enable dropped",
            "ENABLE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE discovery_record ENABLE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "RLS force dropped",
            "FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE discovery_record FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "tenant policy dropped",
            "tenant_isolation policy",
            replace_in(
                MIGRATION,
                "CREATE POLICY tenant_isolation ON discovery_record FOR ALL",
                "-- policy removed",
            ),
        ),
        (
            "campaign FK single-column",
            "composite tenant FK to campaign",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, campaign_id)",
                "FOREIGN KEY (campaign_id)",
            ),
        ),
        (
            "icp profile FK single-column",
            "composite tenant FK to icp_profile",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, icp_profile_id)",
                "FOREIGN KEY (icp_profile_id)",
            ),
        ),
        (
            "company count check dropped",
            "non-negative company_count and contact_count checks",
            replace_in(
                MIGRATION,
                "company_count  int NOT NULL DEFAULT 0 CHECK (company_count >= 0),",
                "company_count  int NOT NULL DEFAULT 0,",
            ),
        ),
        (
            "append-only trigger removed",
            "append-only BEFORE UPDATE OR DELETE trigger",
            replace_in(
                MIGRATION,
                "CREATE TRIGGER discovery_record_append_only",
                "-- trigger removed",
            ),
        ),
        (
            "destructive DROP added",
            "expand-only",
            regex_in(MIGRATION, r"\Z", "\nDROP TABLE campaign;\n"),
        ),
        (
            "payload column removed",
            "lacks column payload",
            regex_in(
                MIGRATION,
                r"\n\s*payload\s+jsonb NOT NULL DEFAULT '\{\}'::jsonb",
                "",
            ),
        ),
        (
            "tenant isolation column removed",
            "lacks column tenant_id",
            regex_in(
                MIGRATION,
                r"\n\s*tenant_id\s+uuid NOT NULL DEFAULT app_current_tenant\(\),",
                "",
            ) ,
        ),
    ]
    summary = (
        "migration 0261 defines the tenant-scoped append-only discovery_record table "
        "(ENABLE+FORCE RLS, tenant_isolation policy, composite tenant FKs to campaign and "
        "icp_profile, counts/payload, append-only trigger) and is expand-only"
    )
elif TAG == "DISC.2":
    fixtures = [
        (
            "bought-list variant injected",
            "must not carry a BoughtList/bought_list variant",
            replace_in(ACTIONS, "    ConsentRecord,\n", "    ConsentRecord,\n    BoughtList,\n"),
        ),
        (
            "caller bought_list field injected",
            "must not accept a bought-list, consent or raw evidence override field",
            insert_struct(ACTIONS, "DiscoveryRecordIn", "    pub bought_list: Option<Value>,"),
        ),
        (
            "campaign tenant read dropped",
            "read the campaign tenant-scoped",
            replace_in(
                ACTIONS,
                "get_campaign_management_tx(&mut *tx, ctx.tenant, input.campaign_id)",
                "get_campaign_management_tx(&mut *tx, ctx.tenant, Uuid::nil())",
            ),
        ),
        (
            "profile tenant read dropped",
            "read the ICP target profile tenant-scoped",
            replace_in(
                ACTIONS,
                "get_profile_tx(&mut *tx, ctx.tenant, input.icp_profile_id)",
                "get_profile_tx(&mut *tx, ctx.tenant, Uuid::nil())",
            ),
        ),
        (
            "evidence category check dropped",
            "refuse a non-evidence source with discovery_source_not_evidence",
            replace_in(
                ACTIONS,
                "document.category.as_deref() != Some(EVIDENCE_CATEGORY)",
                "false",
            ),
        ),
        (
            "consent evidence rule dropped",
            "require a consent_record source for explicit_consent",
            replace_in(
                ACTIONS,
                '"discovery_consent_evidence_required"',
                '"consent_bad"',
            ),
        ),
        (
            "source missing refusal code changed",
            "missing or foreign source document with discovery_source_missing",
            replace_in(ACTIONS, '"discovery_source_missing"', '"source_bad"'),
        ),
        (
            "typed card store path dropped",
            "write typed cards through insert_typed_card_tx",
            replace_in(ACTIONS, "insert_typed_card_tx(", "insert_card_missing("),
        ),
        (
            "contact company link dropped",
            "link the contact to its company through contact_company_link",
            replace_in(
                ACTIONS,
                "insert_contact_company_link_tx(",
                "insert_link_missing(",
            ),
        ),
        (
            "discovery record insert dropped",
            "append the discovery_record row",
            replace_in(ACTIONS, "insert_discovery_record_tx(", "insert_record_missing("),
        ),
        (
            "trace link writer dropped",
            "write trace links with insert_trace_link_if_absent_tx",
            replace_in(
                ACTIONS,
                "insert_trace_link_if_absent_tx(",
                "insert_trace_missing(",
            ),
        ),
        (
            "store tenant scope dropped",
            "bind tenant_id, campaign_id and id",
            replace_in(STORE, "WHERE tenant_id = $1", "WHERE tenant_id = tenant_id"),
        ),
        (
            "get read scope lightened",
            'discovery.get declaration must carry scopes = ["cards:read"]',
            regex_in(
                ACTIONS,
                r'(name = "discovery\.get",\s+version = 1,\s+kind = "internal",\s+)'
                r'scopes = \["cards:read"\]',
                r'\1scopes = ["cards:write"]',
            ),
        ),
        (
            "refusal test assertion dropped",
            "tests must cover the missing-source refusal",
            replace_in(TESTS, "discovery_source_required", "source_other"),
        ),
        (
            "discovery @verify tag dropped",
            "@verify=DISC.2",
            replace_in(TESTS, "@verify=DISC.2", "@verify=REMOVED"),
        ),
    ]
    summary = (
        "discovery.record/get/list reuse the sales_pipeline typed-card store path with closed "
        "schemas, active tenant evidence sources, closed source kinds (no bought list), consent "
        "evidence rule, trace links and the append-only discovery_record; tests bind DISC.1-3"
    )
else:
    fixtures = [
        (
            "note @verify tag removed",
            "@verify=DISC.2",
            replace_in(NOTE, "@verify=DISC.2", "@verify=REMOVED"),
        ),
        (
            "note live-pending upgraded",
            "live-pending",
            replace_in(NOTE, "live-pending", "live-verified"),
        ),
        (
            "note user story removed",
            "BDD user story",
            replace_in(NOTE, "As a marketing operator", "Marketing operator"),
        ),
        (
            "note action name removed",
            "name discovery.record",
            replace_in(NOTE, "discovery.record", "discovery.unknown"),
        ),
        (
            "note migration removed",
            "name migration 0261",
            replace_in(
                NOTE,
                "migrations/0261_campaign_performance_discovery.sql",
                "removed.sql",
            ),
        ),
        (
            "note table name removed",
            "discovery_record table",
            replace_in(NOTE, "discovery_record", "unknown_table"),
        ),
        (
            "note scenario removed",
            "three @verify Scenario blocks",
            regex_in(NOTE, r"Scenario:", "Case:"),
        ),
        (
            "design action name removed",
            "design must name discovery.record",
            replace_in(DESIGN, "discovery.record", "discovery.unknown"),
        ),
        (
            "design migration removed",
            "design must name migration 0261",
            replace_in(
                DESIGN,
                "migrations/0261_campaign_performance_discovery.sql",
                "removed.sql",
            ),
        ),
        (
            "design live-pending upgraded",
            "live-pending",
            replace_in(DESIGN, "live-pending", "live-verified"),
        ),
        (
            "definition no-bought-lists rule dropped",
            "rules.no_bought_lists must be true",
            replace_in(DEF, '"no_bought_lists": true', '"no_bought_lists": false'),
        ),
        (
            "definition evidence rule dropped",
            "rules.evidence_required must be true",
            replace_in(DEF, '"evidence_required": true', '"evidence_required": false'),
        ),
        (
            "definition bought_list kind injected",
            "closed_source_kinds must not include bought_list",
            replace_in(
                DEF,
                '"consent_record"\n    ],',
                '"consent_record",\n      "bought_list"\n    ],',
            ),
        ),
        (
            "definition capture step replaced",
            "seeded procedure must name action research.web_capture",
            replace_in(DEF, '"action": "research.web_capture"', '"action": "unknown.action"'),
        ),
        (
            "definition analyse step removed",
            "seeded procedure must name action analyse.site",
            replace_in(DEF, '"action": "analyse.site"', '"action": "analyse.unknown"'),
        ),
        (
            "definition seed wiring note removed",
            "seed_wiring",
            replace_in(DEF, '"seed_wiring":', '"seed_pending":'),
        ),
        (
            "definition seeded status reverted",
            "status must be seeded",
            replace_in(
                DEF,
                '"status": "seeded"',
                '"status": "prepared-for-seed-coordination"',
            ),
        ),
        (
            "seed discovery procedure key changed",
            "merqi.marketing.target_discovery row",
            replace_in(
                SEED,
                '"key": "merqi.marketing.target_discovery"',
                '"key": "merqi.marketing.removed"',
            ),
        ),
        (
            "seed discovery step action changed",
            "target discovery steps must be",
            replace_in(
                SEED,
                '"action": "discovery.record"',
                '"action": "unknown.action"',
            ),
        ),
    ]
    summary = (
        "docs and the seeded procedure definition record the local discovery recording build, "
        "the content-procedure seed row, registered action steps, closed "
        "sources/no-bought-lists/evidence rules, BDD story and Gherkin DISC.1-3 with every live "
        "clause live-pending"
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
  DISC.1 | DISC.2 | DISC.3) run_check "$scenario" ;;
  "")
    run_check DISC.1
    run_check DISC.2
    run_check DISC.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_discovery.sh DISC.1|DISC.2|DISC.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_discovery: FAIL" >&2
  exit 1
fi
