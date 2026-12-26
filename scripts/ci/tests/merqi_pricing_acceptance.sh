#!/usr/bin/env bash
# WP-PRICE — pricing engine quote snapshots, versioned proposal/contract document templates and
# non-electronic-signature acceptance events (local build-out, live-pending).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.1
#   bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.2
#   bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.3
#   bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.4
#   bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING   # runs all four scenarios
#   bash scripts/ci/tests/merqi_pricing_acceptance.sh           # runs all four scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: PRICING.<n> ...` / `FAIL: PRICING.<n> ...` line and exits
# non-zero on failure; unknown scenario exits 2. Negative fixtures mutate the real file contents
# in memory only and require each tampered migration/store/action/test/doc fixture to be refused
# for the intended reason.
#
# @verify=PRICING.1 migration 0260_pricing_acceptance.sql defines five tenant-scoped tables
#                 (sales_quote, sales_quote_line, sales_document_template,
#                 sales_proposal_acceptance, sales_contract_acceptance) with RLS ENABLE + FORCE,
#                 tenant_isolation policy on app_current_tenant(), tenant-composite FKs, the
#                 additive approval_decision_tenant_id_key, deterministic discount/tax/total
#                 arithmetic CHECKs, template version/source CHECKs, e_signature_claimed = false
#                 and accepted_by_kind = 'human' pins, append-only triggers and expand-only
#                 shape; negative fixtures (dropped RLS/policy, single-column FKs, dropped keys,
#                 weakened checks, dropped append-only trigger, destructive DROP/GRANT) refused.
# @verify=PRICING.2 crates/store/src/pricing.rs implements deterministic integer pricing math
#                 (no float), quote snapshot helpers, versioned template helpers and
#                 version-pinned acceptance inserts; crates/actions/src/pricing.rs declares the
#                 12 new internal tenant-scoped actions (pricing.quote_compute/get/list,
#                 pricing.template_set/get/list, proposal.accept/acceptance_get/acceptance_list,
#                 contract.accept/acceptance_get/acceptance_list) requiring a person actor,
#                 current version pinning, approved distinct-human gate, non-e-signature pin and
#                 immutable template versioning; crates/actions/tests/proposals_acceptance.rs
#                 binds PRICING.2; negative fixtures (removed action, float injected, dropped
#                 basis/person/version checks, changed refusal codes, e-signature upgraded,
#                 dropped tenant filter, self-approval probe, lightened scope) refused.
# @verify=PRICING.3 docs record the local WP-PRICE build honestly (migration, store, actions,
#                 tests, harness, prepared seed template binding, integration pending) with the
#                 BDD story, INVEST readiness and per-scenario Definition of Done, while every
#                 live clause stays live-pending and no electronic signature is claimed (no
#                 fabricated live/e-signature claim); negative fixtures (dropped @verify tag,
#                 live-pending upgraded, dropped story/action/migration/preflight status,
#                 dropped INVEST/DoD/scenarios, dropped non-e-signature non-claim, dropped 0260
#                 from docs) refused.
# @verify=PRICING.4 the owner-directed sales-acceptance → ERP invoice bridge is built locally
#                 (2026-12-25): migration 0330_sales_acceptance_invoice_bridge.sql adds the
#                 nullable tenant-composite FK + per-acceptance UNIQUE link on erp_invoice;
#                 crates/store/src/erp.rs implements create_invoice_from_acceptance_tx;
#                 crates/actions/src/erp/invoice.rs declares erp.invoice_from_acceptance
#                 (erp:write) mapping an accepted sales contract to a draft receivable invoice
#                 with the typed refusals invoice_exists (409, existing id),
#                 sales_contract_amount_zero (422) and erp_contract_not_active (409); tests
#                 bind @verify=PRICING.4 and both docs record the built disposition; negative
#                 fixtures (renamed action, renamed refusal, removed store function, weakened FK,
#                 dropped UNIQUE, NOT NULL column, stale "designed, not built" doc wording,
#                 removed doc action, removed test @verify) refused. actions.json is regenerated
#                 separately (WP-8), so this scenario checks source only.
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
if TAG not in ("PRICING.1", "PRICING.2", "PRICING.3", "PRICING.4"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0260_pricing_acceptance.sql"
FOLLOWUP = "migrations/0265_tenant_composite_document_and_board_list_fks.sql"
ACTIONS = "crates/actions/src/pricing.rs"
STORE = "crates/store/src/pricing.rs"
TESTS = "crates/actions/tests/proposals_acceptance.rs"
SEED_TEMPLATES = "seed/sales-templates.json"
SEED_RS = "crates/store/src/seed.rs"
SALES_ACTIONS = "crates/actions/src/sales_pipeline.rs"
SALES_STORE = "crates/store/src/sales_pipeline.rs"
SALES_TESTS = "crates/actions/tests/sales_pipeline.rs"
DESIGN_NOTE = "docs/plans/merqi/wave-e/pricing-acceptance.md"
M3_DOC = "docs/plans/merqi/M3/acceptance/proposal-contract.md"
WAVE_E_DOC = "docs/plans/merqi/wave-e/proposals-pricing-contracts.md"
HARNESS = "scripts/ci/tests/merqi_pricing_acceptance.sh"
INVOICE_ACTION = "crates/actions/src/erp/invoice.rs"
ERP_STORE = "crates/store/src/erp.rs"
BRIDGE_MIGRATION = "migrations/0330_sales_acceptance_invoice_bridge.sql"
BRIDGE_TESTS = "crates/actions/tests/sales_invoice_bridge.rs"

REQUIRED_FILES = {
    "PRICING.1": [MIGRATION, FOLLOWUP],
    "PRICING.2": [
        ACTIONS,
        STORE,
        TESTS,
        SEED_TEMPLATES,
        SEED_RS,
        SALES_ACTIONS,
        SALES_STORE,
        SALES_TESTS,
    ],
    "PRICING.3": [DESIGN_NOTE, M3_DOC, WAVE_E_DOC],
    "PRICING.4": [
        BRIDGE_MIGRATION,
        INVOICE_ACTION,
        ERP_STORE,
        BRIDGE_TESTS,
        WAVE_E_DOC,
        M3_DOC,
    ],
}

TABLES = [
    "sales_quote",
    "sales_quote_line",
    "sales_document_template",
    "sales_proposal_acceptance",
    "sales_contract_acceptance",
]

TABLE_COLUMNS = {
    "sales_quote": [
        "id", "tenant_id", "title", "pricing_basis_id", "basis_document_id",
        "basis_document_version", "proposal_id", "contract_id", "opportunity_id",
        "currency", "discount_bps", "tax_bps", "subtotal_cents", "discount_cents",
        "tax_cents", "total_cents", "line_count", "content_hash", "created_by",
        "created_at",
    ],
    "sales_quote_line": [
        "id", "tenant_id", "quote_id", "position", "description", "quantity",
        "unit_amount_cents", "line_total_cents", "created_at",
    ],
    "sales_document_template": [
        "id", "tenant_id", "template_key", "template_kind", "version", "title",
        "body_template", "document_id", "document_version", "content_hash",
        "created_by", "created_at",
    ],
    "sales_proposal_acceptance": [
        "id", "tenant_id", "proposal_id", "proposal_version", "document_id",
        "document_version", "approval_id", "decision_id", "accepted_by",
        "accepted_by_kind", "accepted_by_role", "accepted_at", "terms_snapshot",
        "content_hash", "note", "e_signature_claimed",
    ],
    "sales_contract_acceptance": [
        "id", "tenant_id", "contract_id", "contract_version", "document_id",
        "document_version", "approval_id", "decision_id", "accepted_by",
        "accepted_by_kind", "accepted_by_role", "accepted_at", "terms_snapshot",
        "content_hash", "note", "e_signature_claimed",
    ],
}

EXPECTED_ACTIONS = {
    "pricing.quote_compute": ('["documents:write"]', "write", "false"),
    "pricing.quote_get": ('["documents:read"]', "read", "true"),
    "pricing.quote_list": ('["documents:read"]', "read", "true"),
    "pricing.template_set": ('["documents:write"]', "write", "false"),
    "pricing.template_get": ('["documents:read"]', "read", "true"),
    "pricing.template_list": ('["documents:read"]', "read", "true"),
    "proposal.accept": ('["documents:write"]', "write", "false"),
    "proposal.acceptance_get": ('["documents:read"]', "read", "true"),
    "proposal.acceptance_list": ('["documents:read"]', "read", "true"),
    "contract.accept": ('["documents:write"]', "write", "false"),
    "contract.acceptance_get": ('["documents:read"]', "read", "true"),
    "contract.acceptance_list": ('["documents:read"]', "read", "true"),
}

EXPECTED_STORE_FUNCTIONS = [
    "line_total_cents",
    "sum_line_totals_cents",
    "compute_quote_totals",
    "insert_quote_tx",
    "insert_quote_line_tx",
    "get_quote_tx",
    "list_quotes_tx",
    "list_quote_lines_tx",
    "current_template_version_tx",
    "insert_template_tx",
    "get_template_by_id_tx",
    "get_template_version_tx",
    "list_templates_tx",
    "person_membership_role_tx",
    "human_approval_decision_tx",
    "insert_proposal_acceptance_tx",
    "get_proposal_acceptance_by_id_tx",
    "get_proposal_acceptance_by_proposal_tx",
    "list_proposal_acceptances_tx",
    "insert_contract_acceptance_tx",
    "get_contract_acceptance_by_id_tx",
    "get_contract_acceptance_by_contract_tx",
    "list_contract_acceptances_tx",
]

FORBIDDEN_LIVE = (
    (re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
     "live status claimed done"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "live claimed true"),
    (re.compile(r"(?i)\bno live-pending\b"), "live-pending dropped"),
    (re.compile(r"(?i)\bstatus\s*[:=]\s*`?(?:done|complete|completed|shipped|delivered)\b"),
     "status claimed done"),
)

FORBIDDEN_DOC_CLAIMS = (
    "live-verified",
    "live complete",
    "live-complete",
    "proven live",
    "e_signature_claimed = true",
    "electronic signature completed",
)


def read_text(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def flat(text):
    return re.sub(r"\s+", " ", text)


def contains_ws(text, needle):
    return flat(needle) in flat(text)


def has(text, pattern, flags=re.S):
    return re.search(pattern, text, flags) is not None


def table_body(text, name):
    match = re.search(rf"CREATE TABLE {name}\s*\((.*?)\n\);", text, re.S)
    return match.group(1) if match else ""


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


def frontmatter(text):
    if not text.startswith("---\n"):
        return None
    end = text.find("\n---\n", 4)
    if end < 0:
        return None
    fm = {}
    for line in text[4:end].splitlines():
        if not line.strip() or line.lstrip().startswith("#") or ":" not in line:
            continue
        key, value = line.split(":", 1)
        fm[key.strip()] = value.strip()
    return fm


def composite_fk(body, local_cols, target, ref_cols="tenant_id, id"):
    pattern = (
        rf"FOREIGN KEY\s*\({re.escape(local_cols)}\)\s*REFERENCES\s+"
        rf"{re.escape(target)}\s*\({re.escape(ref_cols)}\)"
    )
    return re.search(pattern, body) is not None


def rls_problems(text, table):
    problems = []
    if not has(text, rf"ALTER TABLE {table}\s+ENABLE ROW LEVEL SECURITY"):
        problems.append(f"{table} must ENABLE ROW LEVEL SECURITY")
    if not has(text, rf"ALTER TABLE {table}\s+FORCE ROW LEVEL SECURITY"):
        problems.append(f"{table} must FORCE ROW LEVEL SECURITY")
    if not has(
        text,
        rf"CREATE POLICY tenant_isolation ON {table}\s+FOR ALL\s+"
        rf"USING \(tenant_id = app_current_tenant\(\)\)\s+"
        rf"WITH CHECK \(tenant_id = app_current_tenant\(\)\)",
    ):
        problems.append(f"{table} needs a tenant_isolation policy on app_current_tenant()")
    return problems


# ── PRICING.1 ─────────────────────────────────────────────────────────────────────────────

def migration_problems(text):
    problems = []
    if not text.strip():
        return ["migration file is empty"]
    for table in TABLES:
        body = table_body(text, table)
        if not body:
            problems.append(f"migration must CREATE TABLE {table}")
        else:
            for column in TABLE_COLUMNS[table]:
                if not re.search(rf"^\s*{column}\s+", body, re.M):
                    problems.append(f"{table} lacks column {column}")
            if not has(
                body,
                r"FOREIGN KEY\s*\(tenant_id\)\s*REFERENCES tenant \(id\) ON DELETE CASCADE",
            ):
                problems.append(f"{table} needs the tenant FK to tenant (id) ON DELETE CASCADE")
        problems.extend(rls_problems(text, table))

    if not has(
        text,
        r"ALTER TABLE approval_decision\s+ADD CONSTRAINT approval_decision_tenant_id_key\s+"
        r"UNIQUE \(tenant_id, id\)",
    ):
        problems.append(
            "migration needs the additive approval_decision_tenant_id_key UNIQUE (tenant_id, id)"
        )

    quote = table_body(text, "sales_quote")
    for local_cols, target in (
        ("tenant_id, pricing_basis_id", "pricing_basis"),
        ("tenant_id, proposal_id", "sales_proposal"),
        ("tenant_id, contract_id", "sales_contract"),
        ("tenant_id, opportunity_id", "opportunity"),
    ):
        if quote and not composite_fk(quote, local_cols, target):
            problems.append(
                f"sales_quote needs a composite tenant FK ({local_cols}) to {target} (tenant_id, id)"
            )
    quote_line = table_body(text, "sales_quote_line")
    if quote_line and not composite_fk(quote_line, "tenant_id, quote_id", "sales_quote"):
        problems.append(
            "sales_quote_line needs a composite tenant FK (tenant_id, quote_id) to sales_quote"
        )
    proposal_acc = table_body(text, "sales_proposal_acceptance")
    for local_cols, target in (
        ("tenant_id, proposal_id", "sales_proposal"),
        ("tenant_id, approval_id", "approval"),
        ("tenant_id, decision_id", "approval_decision"),
    ):
        if proposal_acc and not composite_fk(proposal_acc, local_cols, target):
            problems.append(
                f"sales_proposal_acceptance needs a composite tenant FK ({local_cols}) to {target}"
            )
    contract_acc = table_body(text, "sales_contract_acceptance")
    for local_cols, target in (
        ("tenant_id, contract_id", "sales_contract"),
        ("tenant_id, approval_id", "approval"),
        ("tenant_id, decision_id", "approval_decision"),
    ):
        if contract_acc and not composite_fk(contract_acc, local_cols, target):
            problems.append(
                f"sales_contract_acceptance needs a composite tenant FK ({local_cols}) to {target}"
            )
    if re.search(
        r"FOREIGN KEY\s*\((proposal_id|contract_id|approval_id|decision_id|"
        r"pricing_basis_id|opportunity_id|quote_id)\)",
        text,
    ):
        problems.append(
            "migration must not declare a single-column tenant FK to a tenant-scoped parent"
        )

    for needle, message in (
        (
            "CONSTRAINT sales_quote_tenant_id_key UNIQUE (tenant_id, id)",
            "sales_quote needs CONSTRAINT sales_quote_tenant_id_key UNIQUE (tenant_id, id)",
        ),
        (
            "CONSTRAINT sales_quote_line_position_key UNIQUE (tenant_id, quote_id, position)",
            "sales_quote_line needs its (tenant_id, quote_id, position) unique key",
        ),
        (
            "CONSTRAINT sales_document_template_version_key UNIQUE (tenant_id, template_kind, template_key, version)",
            "sales_document_template needs its (tenant_id, template_kind, template_key, version) unique key",
        ),
        (
            "CONSTRAINT sales_proposal_acceptance_proposal_key UNIQUE (tenant_id, proposal_id)",
            "sales_proposal_acceptance needs sales_proposal_acceptance_proposal_key UNIQUE (tenant_id, proposal_id)",
        ),
        (
            "CONSTRAINT sales_contract_acceptance_contract_key UNIQUE (tenant_id, contract_id)",
            "sales_contract_acceptance needs sales_contract_acceptance_contract_key UNIQUE (tenant_id, contract_id)",
        ),
    ):
        if not contains_ws(text, needle):
            problems.append(message)

    for needle, message in (
        (
            "CHECK (discount_cents = floor((subtotal_cents::numeric * discount_bps + 5000) / 10000)::bigint)",
            "sales_quote needs the deterministic discount_cents = floor(...) CHECK",
        ),
        (
            "CHECK (tax_cents = floor(((subtotal_cents - discount_cents)::numeric * tax_bps + 5000) / 10000)::bigint)",
            "sales_quote needs the deterministic tax_cents = floor(...) CHECK",
        ),
        (
            "CHECK (total_cents = subtotal_cents - discount_cents + tax_cents)",
            "sales_quote needs the total_cents = subtotal_cents - discount_cents + tax_cents CHECK",
        ),
        (
            "CHECK (line_total_cents = quantity::bigint * unit_amount_cents)",
            "sales_quote_line needs the line_total_cents = quantity * unit_amount_cents CHECK",
        ),
        (
            "CHECK (quantity >= 1)",
            "sales_quote_line needs a quantity >= 1 CHECK",
        ),
        (
            "CHECK (unit_amount_cents > 0)",
            "sales_quote_line needs a unit_amount_cents > 0 CHECK",
        ),
        (
            "CHECK (discount_bps BETWEEN 0 AND 10000)",
            "sales_quote needs a discount_bps 0..=10000 CHECK",
        ),
        (
            "CHECK (tax_bps BETWEEN 0 AND 10000)",
            "sales_quote needs a tax_bps 0..=10000 CHECK",
        ),
        (
            "CHECK ((body_template IS NOT NULL) <> (document_id IS NOT NULL))",
            "sales_document_template needs the exactly one of body_template or document_id CHECK",
        ),
        (
            "CHECK ((document_id IS NULL) = (document_version IS NULL))",
            "sales_document_template needs the document_id/document_version shape CHECK",
        ),
        (
            "template_kind IN ('proposal', 'contract')",
            "sales_document_template template_kind must be proposal or contract",
        ),
        (
            "CHECK (e_signature_claimed = false)",
            "acceptance needs CHECK (e_signature_claimed = false)",
        ),
        (
            "CHECK (accepted_by_kind = 'human')",
            "acceptance needs CHECK (accepted_by_kind = 'human')",
        ),
        (
            "CHECK (btrim(terms_snapshot) <> '')",
            "acceptance needs a non-blank terms_snapshot CHECK",
        ),
        (
            "CHECK (content_hash ~ '^[0-9a-f]{64}$')",
            "acceptance needs a 64-hex content_hash CHECK",
        ),
    ):
        if not contains_ws(text, needle):
            problems.append(message)

    if not has(
        text,
        r"CREATE FUNCTION refuse_pricing_acceptance_rewrite\(\) RETURNS trigger",
    ):
        problems.append(
            "migration needs the refuse_pricing_acceptance_rewrite trigger function"
        )
    for table in TABLES:
        if not has(
            text,
            rf"CREATE TRIGGER {table}_append_only\s+"
            rf"BEFORE UPDATE OR DELETE ON {table}\s+"
            rf"FOR EACH ROW\s+"
            rf"EXECUTE FUNCTION refuse_pricing_acceptance_rewrite\(\)",
        ):
            problems.append(
                f"{table} needs the append-only BEFORE UPDATE OR DELETE trigger {table}_append_only"
            )
    if re.search(r"\bDROP\s+(TABLE|COLUMN|CONSTRAINT)\b", text, re.I):
        problems.append("migration is not expand-only: DROP found")
    if re.search(r"\bTRUNCATE\b", text, re.I):
        problems.append("migration is not expand-only: TRUNCATE found")
    if re.search(r"\bDELETE FROM\b", text, re.I):
        problems.append("migration is not expand-only: DELETE FROM found")
    if re.search(r"(?im)^\s*(GRANT|REVOKE)\b", text):
        problems.append("migration must not GRANT/REVOKE (grants-runtime.sql does)")
    return problems


# ── PRICING.2 ─────────────────────────────────────────────────────────────────────────────

def store_problems(text):
    problems = []
    if not text.strip():
        return [f"{STORE} is empty"]
    if "#![forbid(unsafe_code)]" not in text:
        problems.append(f"{STORE} must declare #![forbid(unsafe_code)]")
    if re.search(r"\b(f32|f64)\b", text):
        problems.append(f"{STORE} pricing math must not use floating point (f32/f64)")
    for function in EXPECTED_STORE_FUNCTIONS:
        if not has(text, rf"pub (?:async )?fn {re.escape(function)}\("):
            problems.append(f"{STORE} must define pub fn/async fn {function}")
    for needle, message in (
        ("i128::from", f"{STORE} must use wide integer arithmetic (i128::from)"),
        ("checked_mul", f"{STORE} must use checked arithmetic (checked_mul)"),
        ("checked_add", f"{STORE} must use checked arithmetic (checked_add)"),
        ("+ 5_000", f"{STORE} must pin half-up rounding (+ 5_000)"),
        ("/ 10_000", f"{STORE} must pin basis-point division (/ 10_000)"),
    ):
        if needle not in text:
            problems.append(message)
    if text.count("tenant.as_uuid()") < 18:
        problems.append(f"{STORE} queries do not bind tenant.as_uuid() throughout")
    if re.search(r"\b(INSERT INTO approval|UPDATE approval)\b", text):
        problems.append(f"{STORE} must not write a second approval store")
    if re.search(r"\b(INSERT INTO approval_decision|UPDATE approval_decision)\b", text):
        problems.append(f"{STORE} must not decide an approval")

    insert_proposal = fn_block(text, "pub async fn insert_proposal_acceptance_tx(")
    for needle, message in (
        ("p.version = $9", "insert_proposal_acceptance_tx must pin the current proposal version"),
        ("p.document_version = $11", "insert_proposal_acceptance_tx must pin the governed document version"),
        ("p.approval_id = $12", "insert_proposal_acceptance_tx must pin the approved gate"),
        ("'human'", "insert_proposal_acceptance_tx must pin accepted_by_kind human"),
        (", false", "insert_proposal_acceptance_tx must pin e_signature_claimed false"),
        ("sales_proposal_acceptance_proposal_key", "insert_proposal_acceptance_tx must map the proposal acceptance unique conflict"),
    ):
        if insert_proposal and needle not in insert_proposal:
            problems.append(message)
    insert_contract = fn_block(text, "pub async fn insert_contract_acceptance_tx(")
    for needle, message in (
        ("c.version = $9", "insert_contract_acceptance_tx must pin the current contract version"),
        ("c.document_version = $11", "insert_contract_acceptance_tx must pin the governed document version"),
        ("c.approval_id = $12", "insert_contract_acceptance_tx must pin the approved gate"),
        ("sales_contract_acceptance_contract_key", "insert_contract_acceptance_tx must map the contract acceptance unique conflict"),
    ):
        if insert_contract and needle not in insert_contract:
            problems.append(message)
    for function in (
        "get_quote_tx",
        "list_quotes_tx",
        "list_quote_lines_tx",
        "current_template_version_tx",
        "get_template_by_id_tx",
        "get_template_version_tx",
        "list_templates_tx",
        "get_proposal_acceptance_by_id_tx",
        "get_proposal_acceptance_by_proposal_tx",
        "list_proposal_acceptances_tx",
        "get_contract_acceptance_by_id_tx",
        "get_contract_acceptance_by_contract_tx",
        "list_contract_acceptances_tx",
    ):
        block = fn_block(text, f"pub async fn {function}(")
        if block and "tenant_id = $1" not in block:
            problems.append(f"{function} must bind tenant_id = $1")
    membership = fn_block(text, "pub async fn person_membership_role_tx(")
    for needle, message in (
        ("JOIN app_user", "person_membership_role_tx must join app_user"),
        ("u.kind = 'human'", "person_membership_role_tx must require a human app_user"),
        ("m.tenant_id = $1", "person_membership_role_tx must bind tenant_id"),
    ):
        if membership and needle not in membership:
            problems.append(message)
    decision = fn_block(text, "pub async fn human_approval_decision_tx(")
    for needle, message in (
        ("decision = 'approve'", "human_approval_decision_tx must require an approve decision"),
        ("decided_by_kind = 'human'", "human_approval_decision_tx must require a human decision"),
    ):
        if decision and needle not in decision:
            problems.append(message)
    return problems


def seed_template_problems(seed_text, seed_rs, store_text):
    problems = []
    try:
        document = json.loads(seed_text)
    except Exception as error:
        return [f"{SEED_TEMPLATES} is not valid JSON: {error}"]
    if document.get("version") != 1:
        problems.append(f"{SEED_TEMPLATES} must declare version 1")
    rows = {
        row.get("template_key"): row
        for row in (document.get("templates") or [])
        if isinstance(row, dict)
    }
    for key, kind, title, body in (
        (
            "proposal.default",
            "proposal",
            "Default proposal template",
            "# Proposal\n\nPrepared for {{opportunity.name}}.\n",
        ),
        (
            "contract.default",
            "contract",
            "Default contract template",
            "# Contract\n\nTerms for {{opportunity.name}}.\n",
        ),
    ):
        row = rows.get(key)
        if row is None:
            problems.append(f"{SEED_TEMPLATES} must carry the {key} template")
            continue
        if row.get("template_kind") != kind:
            problems.append(f"{SEED_TEMPLATES} {key} must be a {kind} template")
        if row.get("title") != title:
            problems.append(f"{SEED_TEMPLATES} {key} title must be {title!r}")
        if row.get("body_template") != body:
            problems.append(f"{SEED_TEMPLATES} {key} body_template must be {body!r}")
        if not row.get("body_template", "").strip():
            problems.append(f"{SEED_TEMPLATES} {key} body_template must not be blank")
    for needle, message in (
        (
            'include_str!("../../../seed/sales-templates.json")',
            f"{STORE} must embed seed/sales-templates.json",
        ),
        (
            "pub async fn seed_sales_templates_tx(",
            f"{STORE} must define seed_sales_templates_tx",
        ),
        (
            "current_template_version_tx(",
            "seed_sales_templates_tx must check the current template version",
        ),
        (
            "insert_template_tx(",
            "seed_sales_templates_tx must insert template versions",
        ),
        (
            "if current > 0 {",
            "seed_sales_templates_tx must skip a key that already has a version",
        ),
    ):
        if needle not in store_text:
            problems.append(message)
    if "seed_sales_templates_tx(" not in seed_rs:
        problems.append(f"{SEED_RS} seed_catalogue must install the default templates")
    return problems


def binding_problems(sales_actions, sales_store, sales_tests):
    problems = []
    for needle, message in (
        (
            "pub struct OpportunityStepDocumentIn",
            f"{SALES_ACTIONS} must keep OpportunityStepDocumentIn",
        ),
        (
            "pub template_key: Option<String>",
            f"{SALES_ACTIONS} OpportunityStepDocumentIn must accept optional template_key",
        ),
        (
            "pub template_version: Option<TemplateVersionRef>",
            f"{SALES_ACTIONS} OpportunityStepDocumentIn must accept optional template_version",
        ),
        (
            "crate::pricing::normalize_template_key(",
            f"{SALES_ACTIONS} must normalise template_key",
        ),
        (
            "get_template_version_tx(",
            f"{SALES_ACTIONS} must resolve templates through pricing.template_get's store lookup",
        ),
        (
            "compose_sales_template(",
            f"{SALES_ACTIONS} must compose the document body from the template",
        ),
        (
            '"template_kind_mismatch"',
            f"{SALES_ACTIONS} must refuse a template kind mismatch with template_kind_mismatch",
        ),
        (
            '"template_not_found"',
            f"{SALES_ACTIONS} must refuse a missing template with template_not_found",
        ),
        (
            '"template_version_not_found"',
            f"{SALES_ACTIONS} must refuse a missing template version with template_version_not_found",
        ),
        (
            '"template_document_version_mismatch"',
            f"{SALES_ACTIONS} must pin a document-backed template version",
        ),
        (
            'invalid("body", "required", "must not be empty")',
            f"{SALES_ACTIONS} must keep the existing body-required behaviour when no template is named",
        ),
        (
            'meta["template"]',
            f"{SALES_ACTIONS} must record the template binding in document meta",
        ),
    ):
        if needle not in sales_actions:
            problems.append(message)
    for needle, message in (
        (
            'template_key: Some("proposal.default")',
            f"{SALES_STORE} M3 proposal step must bind proposal.default",
        ),
        (
            'template_key: Some("contract.default")',
            f"{SALES_STORE} M3 contract step must bind contract.default",
        ),
        (
            'template_version: Some("current")',
            f"{SALES_STORE} M3 step binding must pin the current template version",
        ),
    ):
        if needle not in sales_store:
            problems.append(message)
    for needle, message in (
        (
            "pricing_2_seeded_sales_templates_compose_step_documents",
            f"{SALES_TESTS} must carry the seeded template and step composition test",
        ),
        (
            "@verify=PRICING.2",
            f"{SALES_TESTS} must bind @verify=PRICING.2 on the template test",
        ),
        (
            '"opportunity.step_document"',
            f"{SALES_TESTS} must exercise opportunity.step_document with templates",
        ),
        (
            "template_kind_mismatch",
            f"{SALES_TESTS} must cover the template kind mismatch refusal",
        ),
        (
            "template_not_found",
            f"{SALES_TESTS} must cover the missing template refusal",
        ),
        (
            "template_version_not_found",
            f"{SALES_TESTS} must cover the missing template version refusal",
        ),
        (
            "Prepared for ",
            f"{SALES_TESTS} must assert the composed proposal body",
        ),
    ):
        if needle not in sales_tests:
            problems.append(message)
    return problems


def action_problems(text):
    problems = []
    if not text.strip():
        return [f"{ACTIONS} is empty"]
    if "#![forbid(unsafe_code)]" not in text:
        problems.append(f"{ACTIONS} must declare #![forbid(unsafe_code)]")
    if re.search(r"\b(f32|f64)\b", text):
        problems.append(f"{ACTIONS} must not use floating point (f32/f64)")
    decls = action_decls(text)
    if len(decls) != len(EXPECTED_ACTIONS):
        problems.append(
            f"{ACTIONS} must declare exactly {len(EXPECTED_ACTIONS)} actions (found {len(decls)})"
        )
    for name, (scopes, effect, idempotent) in EXPECTED_ACTIONS.items():
        if name not in decls:
            problems.append(f"{ACTIONS} must declare the {name} action")
            continue
        decl = decls[name]
        for needle, message in (
            ('kind = "internal"', f"{name} must be kind internal"),
            ('tenancy = "tenant"', f"{name} must be tenancy tenant"),
            (f"scopes = {scopes}", f"{name} declaration must carry scopes = {scopes}"),
            (f'effect = "{effect}"', f'{name} declaration must carry effect = "{effect}"'),
            (f"idempotent = {idempotent}", f"{name} declaration must carry idempotent = {idempotent}"),
        ):
            if needle not in decl:
                problems.append(message)
    for needle, message in (
        ("require_approved_pricing_basis_tx(", "pricing.quote_compute must require the approved pricing basis"),
        ("compute_quote_totals(", "pricing.quote_compute must call compute_quote_totals"),
        ("line_total_cents(", "pricing.quote_compute must call line_total_cents"),
        ("insert_quote_tx(", "pricing.quote_compute must insert the quote snapshot"),
        ("insert_quote_line_tx(", "pricing.quote_compute must insert the quote lines"),
        ("insert_template_tx(", "pricing.template_set must insert a template version"),
        ("current_template_version_tx(", "pricing.template_set must read the current template version"),
        ("template_version_conflict", "template versioning must refuse a stale base version with template_version_conflict"),
        ("template_document_version_mismatch", "document template version mismatch must be refused"),
        ("ctx.actor_kind != \"user\"", "acceptance must require a person actor (acceptance_requires_person)"),
        ("acceptance_requires_person", "acceptance must refuse a machine principal with acceptance_requires_person"),
        ("person_membership_role_tx(", "acceptance must require an active tenant human membership"),
        ("human_approval_decision_tx(", "acceptance must record the human approval decision reference"),
        ("approved_document_for_gate_tx(", "acceptance must require the approved distinct-human gate"),
        ("PROPOSAL_APPROVE_GATE", "proposal.accept must use the proposal.approve gate"),
        ("CONTRACT_APPROVE_GATE", "contract.accept must use the contract.approve gate"),
        ("proposal_not_approved", "proposal.accept must refuse an unapproved proposal"),
        ("contract_not_approved", "contract.accept must refuse an unapproved contract"),
        ("sha256_hex(&terms_snapshot)", "acceptance must pin the terms snapshot sha256 content hash"),
        ("terms_snapshot", "acceptance must record the terms snapshot"),
        ("proposal_version_superseded", "proposal.accept must refuse a superseded version with proposal_version_superseded"),
        ("contract_version_superseded", "contract.accept must refuse a superseded version with contract_version_superseded"),
        ("proposal_already_accepted", "proposal.accept must refuse a duplicate with proposal_already_accepted"),
        ("contract_already_accepted", "contract.accept must refuse a duplicate with contract_already_accepted"),
        ("e_signature_claimed: false", "acceptance output must pin e_signature_claimed: false"),
        ("discount_bps", "pricing.quote_compute must accept discount_bps"),
        ("tax_bps", "pricing.quote_compute must accept tax_bps"),
        ("subtotal_cents", "quote output must expose subtotal_cents"),
        ("discount_cents", "quote output must expose discount_cents"),
        ("tax_cents", "quote output must expose tax_cents"),
        ("total_cents", "quote output must expose total_cents"),
        ("base_version", "pricing.template_set must accept base_version"),
        ("body_template", "templates must carry a body_template"),
        ("document_id", "templates must carry a governed document_id"),
        ("pricing_basis_version_mismatch", "quote compute must refuse a stale basis version"),
    ):
        if needle not in text:
            problems.append(message)
    if "proposal.version != input.expected_version" not in text:
        problems.append("proposal.accept must pin the current version")
    if "contract.version != input.expected_version" not in text:
        problems.append("contract.accept must pin the current version")
    if "e_signature_claimed: true" in text:
        problems.append("actions must not claim an electronic signature (e_signature_claimed: true)")
    if "record_decision_tx" in text or "ApprovalStatus::Approved" in text:
        problems.append("actions must not decide or self-approve: record_decision_tx/approved present")
    if re.search(r"\b(INSERT INTO approval|UPDATE approval)\b", text):
        problems.append("actions must use the approval store, never a second approval store")
    if "Router::new" in text or ".route(" in text:
        problems.append("the action module must not add a route")
    if "studio.proposal_decide" in text:
        problems.append("must not reuse studio.proposal_decide")
    return problems


def test_problems(text):
    problems = []
    if not text.strip():
        return [f"{TESTS} is empty"]
    if "@verify=PRICING.2" not in text:
        problems.append(f"{TESTS} must bind @verify=PRICING.2")
    if "Runtime pending preflight" not in text:
        problems.append(f"{TESTS} must state runtime pending preflight")
    if len(re.findall(r"#\[tokio::test", text)) < 4:
        problems.append(f"{TESTS} must carry at least four integration tests")
    if "fn pricing_2_" not in text:
        problems.append(f"{TESTS} must name pricing_2 test functions")
    for action in EXPECTED_ACTIONS:
        if f'"{action}"' not in text:
            problems.append(f"{TESTS} must exercise {action}")
    for needle, message in (
        ("proposal_version_superseded", "tests must cover superseded proposal version refusal"),
        ("contract_version_superseded", "tests must cover superseded contract version refusal"),
        ("proposal_already_accepted", "tests must cover a duplicate proposal acceptance refusal"),
        ("contract_already_accepted", "tests must cover a duplicate contract acceptance refusal"),
        ("acceptance_requires_person", "tests must cover the machine-principal acceptance refusal"),
        ("e_signature_claimed", "tests must cover the non-e-signature pin"),
        ("terms_snapshot", "tests must cover the terms snapshot"),
        ("content_hash", "tests must cover the content hash"),
        ("subtotal_cents", "tests must cover subtotal_cents"),
        ("discount_cents", "tests must cover discount_cents"),
        ("tax_cents", "tests must cover tax_cents"),
        ("total_cents", "tests must cover total_cents"),
        ("pricing_basis_unapproved", "tests must cover the unapproved basis refusal"),
        ("pricing_basis_version_mismatch", "tests must cover the stale basis version refusal"),
        ("template_version_conflict", "tests must cover the template version conflict"),
        ("template_document_version_mismatch", "tests must cover the template document version mismatch"),
        ("begin_scoped_read_only", "tests must cover tenant-scoped forced RLS reads"),
        ("23514", "tests must cover the append-only trigger refusal"),
        ("sales_proposal_acceptance", "tests must cover sales_proposal_acceptance"),
        ("sales_contract_acceptance", "tests must cover sales_contract_acceptance"),
        ("sales_document_template", "tests must cover sales_document_template"),
        ("sales_quote", "tests must cover sales_quote"),
    ):
        if needle not in text:
            problems.append(message)
    if "cross-tenant" not in text.lower():
        problems.append("tests must cover cross-tenant scoping")
    return problems


# ── PRICING.3 ─────────────────────────────────────────────────────────────────────────────

LOCAL_TERMS = (
    "migrations/0260_pricing_acceptance.sql",
    "sales_quote",
    "sales_quote_line",
    "sales_document_template",
    "sales_proposal_acceptance",
    "sales_contract_acceptance",
    "crates/store/src/pricing.rs",
    "crates/actions/src/pricing.rs",
    "crates/actions/tests/proposals_acceptance.rs",
    "scripts/ci/tests/merqi_pricing_acceptance.sh",
    "pricing.quote_compute",
    "pricing.quote_get",
    "pricing.quote_list",
    "pricing.template_set",
    "pricing.template_get",
    "pricing.template_list",
    "proposal.accept",
    "proposal.acceptance_get",
    "proposal.acceptance_list",
    "contract.accept",
    "contract.acceptance_get",
    "contract.acceptance_list",
    "locally built source",
    "deployed 2026-12-25",
    "live-pending",
    "2026-12-22",
)


def design_note_problems(text):
    problems = []
    if not text.strip():
        return [f"{DESIGN_NOTE} is empty"]
    fm = frontmatter(text)
    if fm is None:
        problems.append(f"{DESIGN_NOTE}: missing frontmatter")
    else:
        expected = {
            "document": "merqi/wave-e/pricing-acceptance",
            "status": "draft",
            "project": "M3",
            "owner": "solution-architect",
            "reviewer": "programme-architect",
            "review_date": "2027-01-15",
            "wave": "E",
            "live_status": "live-pending",
        }
        for key, value in expected.items():
            if fm.get(key) != value:
                problems.append(
                    f"{DESIGN_NOTE}: frontmatter {key} must be {value!r} (got {fm.get(key)!r})"
                )
    if "As a tenant sales operator" not in text or "so that" not in text:
        problems.append(f"{DESIGN_NOTE} must carry the BDD user story (As a ... so that ...)")
    if "Feature:" not in text:
        problems.append(f"{DESIGN_NOTE} must carry the Feature block")
    for tag in ("PRICING.1", "PRICING.2", "PRICING.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{DESIGN_NOTE} must carry @verify={tag}")
    if text.count("Scenario:") < 3:
        problems.append(f"{DESIGN_NOTE} must carry three @verify Scenario blocks")
    for keyword in ("Given", "When", "Then"):
        if not re.search(rf"(?im)^\s*{keyword}\b", text):
            problems.append(f"{DESIGN_NOTE} Gherkin must use {keyword}")
    if "Definition of Ready (INVEST)" not in text or "INVEST" not in text:
        problems.append(f"{DESIGN_NOTE} must carry the INVEST Definition of Ready")
    for criterion in ("Independent", "Negotiable", "Valuable", "Estimable", "Small", "Testable"):
        if not re.search(rf"^\|\s*{criterion}\s*\|", text, re.M):
            problems.append(f"{DESIGN_NOTE} INVEST table must carry {criterion}")
    if "Definition of Done" not in text:
        problems.append(f"{DESIGN_NOTE} must carry the per-scenario Definition of Done")
    for tag in ("PRICING.1", "PRICING.2", "PRICING.3"):
        if f"merqi_pricing_acceptance.sh {tag}" not in text:
            problems.append(f"{DESIGN_NOTE} DoD must name merqi_pricing_acceptance.sh {tag}")
    if "no electronic signature is claimed" not in text.lower():
        problems.append(f"{DESIGN_NOTE} must state no electronic signature is claimed")
    if "non-electronic-signature" not in text:
        problems.append(f"{DESIGN_NOTE} must record the non-electronic-signature acceptance event")
    for needle in (
        "seed/sales-templates.json",
        "seed/processes/types/crm_lead.yaml",
        "opportunity.step_document",
        "template_key",
        "template_version",
        "M3 procedure descriptor",
        "seed_catalogue",
    ):
        if needle not in text:
            problems.append(
                f"{DESIGN_NOTE} must record the applied seed/template binding ({needle})"
            )
    for stale in (
        "Prepared seed/template binding (not applied)",
        "Integration pending",
        "prepared pending peer seed coordination",
    ):
        if stale in text:
            problems.append(f"{DESIGN_NOTE} still carries stale wording: {stale!r}")
    for needle in LOCAL_TERMS:
        if needle not in text:
            problems.append(f"{DESIGN_NOTE} must name {needle}")
    for forbidden in FORBIDDEN_DOC_CLAIMS:
        if forbidden.lower() in text.lower():
            problems.append(f"{DESIGN_NOTE} must not claim {forbidden!r}")
    for pattern, label in FORBIDDEN_LIVE:
        if pattern.search(text):
            problems.append(f"{DESIGN_NOTE}: forbidden live claim ({label})")
    return problems


def m3_doc_problems(text):
    problems = []
    if not text.strip():
        return [f"{M3_DOC} is empty"]
    for needle in (
        "0253",
        "crates/actions/src/proposals.rs",
        "crates/store/src/proposals.rs",
        "live-pending",
        "2026-12-22",
        "0260",
        "migrations/0260_pricing_acceptance.sql",
        "crates/store/src/pricing.rs",
        "crates/actions/src/pricing.rs",
        "crates/actions/tests/proposals_acceptance.rs",
        "scripts/ci/tests/merqi_pricing_acceptance.sh",
        "pricing.quote_compute",
        "pricing.template_set",
        "proposal.accept",
        "contract.accept",
        "e_signature_claimed",
        "no electronic signature is claimed",
        "seed/processes/types/crm_lead.yaml",
        "opportunity.step_document",
        "seed/sales-templates.json",
        "template_key",
        "template_version",
        "M3 procedure descriptor",
        "deployed 2026-12-25",
    ):
        haystack = text.lower() if needle == needle.lower() and needle.startswith("no electronic") else text
        if needle not in haystack:
            problems.append(f"{M3_DOC} must name {needle!r}")
    for stale in (
        "prepared pending peer seed coordination",
        "seed-owned template binding",
    ):
        if stale in text:
            problems.append(f"{M3_DOC} still carries stale wording: {stale!r}")
    if "There is no `proposal.*` or `contract.*` action" in text:
        problems.append(f"{M3_DOC}: still claims no proposal.*/contract.* action exists")
    if text.count("live-pending") < 4:
        problems.append(f"{M3_DOC} must keep every live clause live-pending")
    for forbidden in FORBIDDEN_DOC_CLAIMS:
        if forbidden.lower() in text.lower():
            problems.append(f"{M3_DOC} must not claim {forbidden!r}")
    for pattern, label in FORBIDDEN_LIVE:
        if pattern.search(text):
            problems.append(f"{M3_DOC}: forbidden live claim ({label})")
    return problems


def wave_e_doc_problems(text):
    problems = []
    if not text.strip():
        return [f"{WAVE_E_DOC} is empty"]
    fm = frontmatter(text)
    if fm is None:
        problems.append(f"{WAVE_E_DOC}: missing frontmatter")
    else:
        for key, value in (
            ("document", "merqi/wave-e/proposals-pricing-contracts"),
            ("status", "draft"),
            ("owner", "solution-architect"),
            ("reviewer", "SRO"),
            ("review_date", "2027-01-15"),
            ("live_status", "live-pending"),
        ):
            if fm.get(key) != value:
                problems.append(
                    f"{WAVE_E_DOC}: frontmatter {key} must be {value!r} (got {fm.get(key)!r})"
                )
    for needle in (
        "0253",
        "0260",
        "migrations/0260_pricing_acceptance.sql",
        "crates/store/src/pricing.rs",
        "crates/actions/src/pricing.rs",
        "crates/actions/tests/proposals_acceptance.rs",
        "scripts/ci/tests/merqi_pricing_acceptance.sh",
        "pricing.quote_compute",
        "pricing.quote_get",
        "pricing.quote_list",
        "pricing.template_set",
        "pricing.template_get",
        "pricing.template_list",
        "proposal.accept",
        "proposal.acceptance_get",
        "proposal.acceptance_list",
        "contract.accept",
        "contract.acceptance_get",
        "contract.acceptance_list",
        "pricing-acceptance.md",
        "locally built source",
        "deployed 2026-12-25",
        "live-pending",
        "e_signature_claimed",
        "email_suppression",
        "pricing.basis_create",
        "proposal.create",
        "contract.submit",
        "Definition of Done",
        "INVEST",
        "As a ",
        "seed/sales-templates.json",
        "template_key",
        "template_version",
        "M3 procedure descriptor",
        "opportunity.step_document",
        "erp.invoice_create",
        "crates/actions/src/erp/invoice.rs",
        "migrations/0243_erp_register.sql",
        "erp.invoice_from_acceptance",
        "crates/store/src/erp.rs",
        "migrations/0330_sales_acceptance_invoice_bridge.sql",
        "built 2026-12-25",
        "sales_contract_amount_zero",
        "invoice_exists",
        "erp_contract_not_active",
        "terms_snapshot_sha256",
    ):
        if needle not in text:
            problems.append(f"{WAVE_E_DOC} must name {needle!r}")
    for stale in (
        "prepared pending peer seed coordination",
        "WP-PRICE integration pending",
        "reported for the integration pass",
        "no invoice workflow",
        "designed, not built",
        "owner decision pending",
        "no sales-acceptance to invoice bridge",
        "no sales-acceptance invoice bridge",
    ):
        if stale in text:
            problems.append(f"{WAVE_E_DOC} still carries stale wording: {stale!r}")
    if "no pricing.*" in text.lower():
        problems.append(f"{WAVE_E_DOC}: still claims no pricing.* action exists")
    if "no electronic signature is claimed" not in text.lower():
        problems.append(f"{WAVE_E_DOC} must state no electronic signature is claimed")
    if text.count("live-pending") < 3:
        problems.append(f"{WAVE_E_DOC} must keep every live clause live-pending")
    for forbidden in FORBIDDEN_DOC_CLAIMS:
        if forbidden.lower() in text.lower():
            problems.append(f"{WAVE_E_DOC} must not claim {forbidden!r}")
    for pattern, label in FORBIDDEN_LIVE:
        if pattern.search(text):
            problems.append(f"{WAVE_E_DOC}: forbidden live claim ({label})")
    return problems


def bridge_migration_problems(text):
    problems = []
    flat_text = flat(text)
    if (
        "ALTER TABLE erp_invoice ADD COLUMN sales_contract_acceptance_id uuid"
        not in flat_text
    ):
        problems.append(
            f"{BRIDGE_MIGRATION} must add a nullable column "
            "sales_contract_acceptance_id uuid to erp_invoice"
        )
    if "sales_contract_acceptance_id uuid NOT NULL" in flat_text:
        problems.append(
            f"{BRIDGE_MIGRATION} must add a nullable column "
            "(existing invoices have no acceptance)"
        )
    composite = (
        "FOREIGN KEY (tenant_id, sales_contract_acceptance_id) REFERENCES "
        "sales_contract_acceptance (tenant_id, id)"
    )
    if composite not in flat_text:
        problems.append(
            f"{BRIDGE_MIGRATION}: erp_invoice sales_contract_acceptance_id must be a "
            "tenant-composite FK to sales_contract_acceptance (tenant_id, id)"
        )
    if "UNIQUE (tenant_id, sales_contract_acceptance_id)" not in flat_text:
        problems.append(
            f"{BRIDGE_MIGRATION} must add UNIQUE (tenant_id, sales_contract_acceptance_id)"
        )
    for forbidden in (
        "DISABLE ROW LEVEL SECURITY",
        "NO FORCE ROW LEVEL SECURITY",
        "DROP COLUMN",
    ):
        if forbidden in flat_text.upper():
            problems.append(f"{BRIDGE_MIGRATION} must not {forbidden.lower()}")
    return problems


def bridge_action_problems(text):
    problems = []
    decls = action_decls(text)
    decl = decls.get("erp.invoice_from_acceptance")
    if decl is None:
        problems.append(
            f"{INVOICE_ACTION} must declare erp.invoice_from_acceptance"
        )
    else:
        for needle in (
            'scopes = ["erp:write"]',
            'effect = "write"',
            'tenancy = "tenant"',
        ):
            if needle not in decl:
                problems.append(
                    f"erp.invoice_from_acceptance declaration must carry {needle!r}"
                )
    for needle in (
        "InvoiceFromAcceptanceIn",
        "InvoiceFromAcceptanceOut",
        "acceptance_id",
        "due_at",
        "issued_at",
        "erp_contract_id",
        "sales_contract_acceptance_id",
        "terms_snapshot_sha256",
    ):
        if needle not in text:
            problems.append(f"{INVOICE_ACTION} must name {needle!r}")
    for label, literal in (
        ("invoice_exists", '"invoice_exists"'),
        ("sales_contract_amount_zero", '"sales_contract_amount_zero"'),
        ("erp_contract_not_active", '"erp_contract_not_active"'),
    ):
        if literal not in text:
            problems.append(f"{INVOICE_ACTION} must name {label!r}")
    return problems


def bridge_store_problems(text):
    problems = []
    for needle in (
        "pub async fn create_invoice_from_acceptance_tx",
        "AcceptanceInvoiceError",
        "InvoiceExists",
        "SalesContractAmountZero",
        "ErpContractNotActive",
        "sales_contract_acceptance_id",
        "terms_snapshot_sha256",
        '"source": "sales_acceptance"',
    ):
        if needle not in text:
            problems.append(f"{ERP_STORE} must name {needle!r}")
    return problems


def bridge_test_problems(text):
    problems = []
    if "@verify=PRICING.4" not in text:
        problems.append(f"{BRIDGE_TESTS} must bind @verify=PRICING.4")
    for needle in (
        "erp.invoice_from_acceptance",
        "invoice_exists",
        "sales_contract_amount_zero",
        "erp_contract_not_active",
        "erp_contract_id",
        "erp.invoice_get",
    ):
        if needle not in text:
            problems.append(f"{BRIDGE_TESTS} must name {needle!r}")
    return problems


def bridge_docs_problems(wave_text, m3_text):
    problems = []
    for doc, text in ((WAVE_E_DOC, wave_text), (M3_DOC, m3_text)):
        flat_text = flat(text)
        for needle in (
            "erp.invoice_from_acceptance",
            "0330_sales_acceptance_invoice_bridge.sql",
            "sales_contract_amount_zero",
            "invoice_exists",
            "erp_contract_not_active",
            "2026-12-25",
        ):
            if needle not in flat_text:
                problems.append(f"{doc} must name {needle!r}")
        lowered = flat_text.lower()
        for stale in (
            "designed, not built",
            "owner decision pending",
            "no invoice workflow",
            "no sales-acceptance to invoice bridge",
            "no sales-acceptance invoice bridge",
        ):
            if stale in lowered:
                problems.append(f"{doc} still carries stale wording: {stale!r}")
    return problems


def followup_problems(text):
    problems = []
    flat = " ".join(text.split())
    for needle, label in (
        ("FOREIGN KEY (tenant_id, basis_document_id) REFERENCES document (tenant_id, id)",
         "sales_quote basis_document_id must be a tenant-composite FK to document (0265)"),
        ("ALTER TABLE sales_document_template DROP CONSTRAINT sales_document_template_document_fk",
         "0265 must replace the template document FK"),
        ("ALTER TABLE sales_proposal_acceptance DROP CONSTRAINT sales_proposal_acceptance_document_fk",
         "0265 must replace the proposal acceptance document FK"),
        ("ALTER TABLE sales_contract_acceptance DROP CONSTRAINT sales_contract_acceptance_document_fk",
         "0265 must replace the contract acceptance document FK"),
    ):
        if needle not in flat:
            problems.append(label)
    if flat.count("FOREIGN KEY (tenant_id, document_id) REFERENCES document (tenant_id, id)") < 3:
        problems.append(
            "0265 must make all three document_id FKs (template, proposal, contract acceptance) "
            "tenant-composite to document (tenant_id, id)"
        )
    return problems


def base_errors(data):
    if TAG == "PRICING.1":
        return migration_problems(data[MIGRATION]) + followup_problems(data[FOLLOWUP])
    if TAG == "PRICING.2":
        return (
            store_problems(data[STORE])
            + action_problems(data[ACTIONS])
            + test_problems(data[TESTS])
            + seed_template_problems(
                data[SEED_TEMPLATES], data[SEED_RS], data[STORE]
            )
            + binding_problems(
                data[SALES_ACTIONS], data[SALES_STORE], data[SALES_TESTS]
            )
        )
    if TAG == "PRICING.4":
        return (
            bridge_migration_problems(data[BRIDGE_MIGRATION])
            + bridge_action_problems(data[INVOICE_ACTION])
            + bridge_store_problems(data[ERP_STORE])
            + bridge_test_problems(data[BRIDGE_TESTS])
            + bridge_docs_problems(data[WAVE_E_DOC], data[M3_DOC])
        )
    return (
        design_note_problems(data[DESIGN_NOTE])
        + m3_doc_problems(data[M3_DOC])
        + wave_e_doc_problems(data[WAVE_E_DOC])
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
    if not text.strip() and not any(rel in error for error in errors):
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

if TAG == "PRICING.1":
    fixtures = [
        (
            "RLS enable dropped",
            "must ENABLE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE sales_quote ENABLE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "RLS force dropped",
            "must FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE sales_document_template FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "tenant policy dropped",
            "needs a tenant_isolation policy",
            replace_in(
                MIGRATION,
                "CREATE POLICY tenant_isolation ON sales_proposal_acceptance FOR ALL",
                "-- policy removed",
            ),
        ),
        (
            "proposal FK single-column",
            "single-column tenant FK",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, proposal_id)",
                "FOREIGN KEY (proposal_id)",
            ),
        ),
        (
            "approval FK single-column",
            "single-column tenant FK",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, approval_id)",
                "FOREIGN KEY (approval_id)",
            ),
        ),
        (
            "decision FK single-column",
            "single-column tenant FK",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, decision_id)",
                "FOREIGN KEY (decision_id)",
            ),
        ),
        (
            "approval_decision tenant key removed",
            "approval_decision_tenant_id_key",
            replace_in(
                MIGRATION,
                "ADD CONSTRAINT approval_decision_tenant_id_key UNIQUE (tenant_id, id)",
                "-- removed",
            ),
        ),
        (
            "acceptance unique key weakened",
            "sales_proposal_acceptance_proposal_key",
            replace_in(
                MIGRATION,
                "CONSTRAINT sales_proposal_acceptance_proposal_key UNIQUE (tenant_id, proposal_id)",
                "CONSTRAINT sales_proposal_acceptance_proposal_key UNIQUE (proposal_id)",
            ),
        ),
        (
            "template version key weakened",
            "sales_document_template needs its",
            replace_in(
                MIGRATION,
                "UNIQUE (tenant_id, template_kind, template_key, version)",
                "UNIQUE (template_key, version)",
            ),
        ),
        (
            "e-signature pin weakened",
            "e_signature_claimed = false",
            replace_in(
                MIGRATION,
                "CHECK (e_signature_claimed = false)",
                "CHECK (e_signature_claimed = true)",
            ),
        ),
        (
            "accepted_by_kind pin weakened",
            "accepted_by_kind = 'human'",
            replace_in(
                MIGRATION,
                "CHECK (accepted_by_kind = 'human')",
                "CHECK (accepted_by_kind IN ('human', 'agent'))",
            ),
        ),
        (
            "template source shape dropped",
            "body_template or document_id",
            replace_in(
                MIGRATION,
                "CHECK ((body_template IS NOT NULL) <> (document_id IS NOT NULL))",
                "CHECK (true)",
            ),
        ),
        (
            "discount math check weakened",
            "discount_cents = floor",
            replace_in(
                MIGRATION,
                "CHECK (discount_cents = floor((subtotal_cents::numeric * discount_bps + 5000) / 10000)::bigint)",
                "CHECK (discount_cents >= 0)",
            ),
        ),
        (
            "tax math check weakened",
            "tax_cents = floor",
            replace_in(
                MIGRATION,
                "CHECK (tax_cents = floor(((subtotal_cents - discount_cents)::numeric * tax_bps + 5000) / 10000)::bigint)",
                "CHECK (tax_cents >= 0)",
            ),
        ),
        (
            "total shape check weakened",
            "total_cents = subtotal_cents - discount_cents + tax_cents",
            replace_in(
                MIGRATION,
                "CHECK (total_cents = subtotal_cents - discount_cents + tax_cents)",
                "CHECK (total_cents >= 0)",
            ),
        ),
        (
            "append-only trigger removed",
            "sales_proposal_acceptance_append_only",
            replace_in(
                MIGRATION,
                "CREATE TRIGGER sales_proposal_acceptance_append_only",
                "-- trigger removed",
            ),
        ),
        (
            "append-only trigger removed from quote",
            "sales_quote_append_only",
            replace_in(
                MIGRATION,
                "CREATE TRIGGER sales_quote_append_only",
                "-- trigger removed",
            ),
        ),
        (
            "destructive DROP added",
            "expand-only",
            regex_in(MIGRATION, r"\Z", "\nDROP TABLE sales_quote;\n"),
        ),
        (
            "GRANT added",
            "must not GRANT/REVOKE",
            regex_in(MIGRATION, r"\Z", "\nGRANT SELECT ON sales_quote TO public;\n"),
        ),
    ]
    summary = (
        "migration 0260 defines five tenant-scoped pricing/template/acceptance tables "
        "(RLS ENABLE+FORCE, tenant_isolation policy, composite tenant FKs, additive "
        "approval_decision tenant key, deterministic math CHECKs, append-only triggers) and is "
        "expand-only"
    )
elif TAG == "PRICING.2":
    fixtures = [
        (
            "action declaration removed",
            "must declare the proposal.accept action",
            replace_in(ACTIONS, 'name = "proposal.accept"', 'name = "proposal.accepted"'),
        ),
        (
            "acceptance action removed",
            "must declare the contract.acceptance_list action",
            replace_in(
                ACTIONS,
                'name = "contract.acceptance_list"',
                'name = "contract.acceptance_show"',
            ),
        ),
        (
            "float injected into store math",
            "must not use floating point",
            regex_in(STORE, r"\Z", "\nfn _float_probe(x: f64) -> f64 { x }\n"),
        ),
        (
            "float injected into actions",
            "must not use floating point",
            regex_in(ACTIONS, r"\Z", "\nfn _float_probe(x: f32) -> f32 { x }\n"),
        ),
        (
            "approved pricing basis check removed",
            "quote_compute must require the approved pricing basis",
            replace_in(
                ACTIONS,
                "require_approved_pricing_basis_tx(&mut *tx, ctx.tenant, &basis, action).await?;",
                "// basis check removed",
            ),
        ),
        (
            "person actor check removed",
            "must require a person actor",
            replace_in(
                ACTIONS,
                'if ctx.actor_kind != "user" || ctx.actor_id.is_nil() {',
                "if false {",
            ),
        ),
        (
            "proposal version pin removed",
            "proposal.accept must pin the current version",
            replace_in(
                ACTIONS,
                "if proposal.version != input.expected_version {",
                "if false {",
            ),
        ),
        (
            "contract version pin removed",
            "contract.accept must pin the current version",
            replace_in(
                ACTIONS,
                "if contract.version != input.expected_version {",
                "if false {",
            ),
        ),
        (
            "superseded refusal code changed",
            "proposal_version_superseded",
            replace_in(ACTIONS, "proposal_version_superseded", "proposal_stale"),
        ),
        (
            "duplicate acceptance code changed",
            "proposal_already_accepted",
            replace_in(ACTIONS, "proposal_already_accepted", "proposal_duplicate"),
        ),
        (
            "e-signature pin upgraded",
            "must not claim an electronic signature",
            replace_in(ACTIONS, "e_signature_claimed: false,", "e_signature_claimed: true,"),
        ),
        (
            "template version conflict code changed",
            "template_version_conflict",
            replace_in(ACTIONS, "template_version_conflict", "template_conflict"),
        ),
        (
            "tenant filter dropped in acceptance read",
            "get_proposal_acceptance_by_proposal_tx must bind tenant_id = $1",
            replace_in(
                STORE,
                "WHERE tenant_id = $1 AND proposal_id = $2",
                "WHERE tenant_id IS NOT NULL AND proposal_id = $2",
            ),
        ),
        (
            "proposal acceptance version pin dropped in store",
            "insert_proposal_acceptance_tx must pin the current proposal version",
            replace_in(STORE, "p.version = $9", "p.version >= $9"),
        ),
        (
            "self-approval probe injected",
            "actions must not decide or self-approve",
            regex_in(
                ACTIONS,
                r"\Z",
                "\nfn _self_approval_probe() { let _ = record_decision_tx(); }\n",
            ),
        ),
        (
            "test @verify marker removed",
            "must bind @verify=PRICING.2",
            replace_in(TESTS, "@verify=PRICING.2", "@verify=REMOVED"),
        ),
        (
            "proposal.accept scope lightened",
            "proposal.accept declaration must carry scopes",
            replace_in(
                ACTIONS,
                '    name = "proposal.accept",\n'
                "    version = 1,\n"
                '    kind = "internal",\n'
                '    scopes = ["documents:write"],',
                '    name = "proposal.accept",\n'
                "    version = 1,\n"
                '    kind = "internal",\n'
                '    scopes = ["documents:read"],',
            ),
        ),
        (
            "default proposal template removed from seed",
            "must carry the proposal.default template",
            replace_in(SEED_TEMPLATES, '"proposal.default"', '"proposal.removed"'),
        ),
        (
            "seed_catalogue template install removed",
            "seed_catalogue must install the default templates",
            replace_in(SEED_RS, "seed_sales_templates_tx(&mut tx, tenant)", "// removed"),
        ),
        (
            "step_document template lookup removed",
            "resolve templates through pricing.template_get",
            replace_in(
                SALES_ACTIONS,
                "get_template_version_tx(",
                "removed_template_lookup(",
            ),
        ),
        (
            "step_document kind mismatch code changed",
            "template_kind_mismatch",
            replace_in(
                SALES_ACTIONS,
                '"template_kind_mismatch"',
                '"template_kind_wrong"',
            ),
        ),
        (
            "step_document body required check removed",
            "must keep the existing body-required behaviour",
            replace_in(
                SALES_ACTIONS,
                'invalid("body", "required", "must not be empty")',
                'invalid("body", "required", "changed")',
            ),
        ),
        (
            "M3 proposal template binding removed",
            "M3 proposal step must bind proposal.default",
            replace_in(
                SALES_STORE,
                'template_key: Some("proposal.default")',
                "template_key: None",
            ),
        ),
        (
            "seeded template step test removed",
            "must carry the seeded template and step composition test",
            replace_in(
                SALES_TESTS,
                "pricing_2_seeded_sales_templates_compose_step_documents",
                "pricing_2_removed",
            ),
        ),
    ]
    summary = (
        "store/actions/tests implement deterministic integer pricing math, quote snapshots, "
        "version-pinned person/approval-gated non-e-signature acceptance, immutable template "
        "versioning, the seeded default templates and opportunity.step_document template "
        "composition; tests bind PRICING.2"
    )
elif TAG == "PRICING.4":
    fixtures = [
        (
            "bridge action declaration renamed",
            "must declare erp.invoice_from_acceptance",
            replace_in(
                INVOICE_ACTION,
                'name = "erp.invoice_from_acceptance"',
                'name = "erp.invoice_unknown"',
            ),
        ),
        (
            "bridge action scope lightened",
            "declaration must carry",
            replace_in(
                INVOICE_ACTION,
                '    name = "erp.invoice_from_acceptance",\n'
                "    version = 1,\n"
                '    kind = "internal",\n'
                '    scopes = ["erp:write"],',
                '    name = "erp.invoice_from_acceptance",\n'
                "    version = 1,\n"
                '    kind = "internal",\n'
                '    scopes = ["portfolio:read"],',
            ),
        ),
        (
            "bridge action refusal code renamed",
            "must name 'invoice_exists'",
            replace_in(INVOICE_ACTION, '"invoice_exists"', '"invoice_duplicate"'),
        ),
        (
            "bridge store function removed",
            "must name 'pub async fn create_invoice_from_acceptance_tx'",
            replace_in(
                ERP_STORE,
                "pub async fn create_invoice_from_acceptance_tx",
                "pub async fn removed_bridge",
            ),
        ),
        (
            "bridge migration composite FK weakened",
            "tenant-composite FK to sales_contract_acceptance (tenant_id, id)",
            replace_in(
                BRIDGE_MIGRATION,
                "FOREIGN KEY (tenant_id, sales_contract_acceptance_id)\n"
                "    REFERENCES sales_contract_acceptance (tenant_id, id)",
                "FOREIGN KEY (sales_contract_acceptance_id)\n"
                "    REFERENCES sales_contract_acceptance (id)",
            ),
        ),
        (
            "bridge migration UNIQUE dropped",
            "must add UNIQUE (tenant_id, sales_contract_acceptance_id)",
            replace_in(
                BRIDGE_MIGRATION,
                "UNIQUE (tenant_id, sales_contract_acceptance_id)",
                "UNIQUE (sales_contract_acceptance_id)",
            ),
        ),
        (
            "bridge migration column made NOT NULL",
            "must add a nullable column",
            replace_in(
                BRIDGE_MIGRATION,
                "ADD COLUMN sales_contract_acceptance_id uuid;",
                "ADD COLUMN sales_contract_acceptance_id uuid NOT NULL;",
            ),
        ),
        (
            "bridge test @verify marker removed",
            "must bind @verify=PRICING.4",
            replace_in(BRIDGE_TESTS, "@verify=PRICING.4", "@verify=REMOVED"),
        ),
        (
            "bridge doc action removed",
            "must name 'erp.invoice_from_acceptance'",
            replace_in(
                WAVE_E_DOC,
                "erp.invoice_from_acceptance",
                "erp.invoice_unknown",
            ),
        ),
        (
            "bridge doc refusal code removed",
            "must name 'invoice_exists'",
            replace_in(M3_DOC, "invoice_exists", "invoice_duplicate"),
        ),
        (
            "bridge doc stale designed wording restored",
            "stale wording: 'designed, not built'",
            regex_in(WAVE_E_DOC, r"\Z", "\n\ndesigned, not built\n"),
        ),
    ]
    summary = (
        "migration 0291 adds the nullable tenant-composite acceptance link on erp_invoice, "
        "erp.invoice_from_acceptance maps an accepted sales contract to a draft receivable "
        "invoice with typed refusals, tests bind PRICING.4 and both docs record the built "
        "disposition"
    )
else:
    fixtures = [
        (
            "design @verify tag removed",
            "must carry @verify=PRICING.2",
            replace_in(DESIGN_NOTE, "@verify=PRICING.2", "@verify=REMOVED"),
        ),
        (
            "design live-pending upgraded",
            "must not claim 'live-verified'",
            replace_in(DESIGN_NOTE, "live-pending", "live-verified"),
        ),
        (
            "design user story removed",
            "BDD user story",
            replace_in(DESIGN_NOTE, "As a tenant sales operator", "A tenant sales operator"),
        ),
        (
            "design action name removed",
            "must name pricing.quote_compute",
            replace_in(DESIGN_NOTE, "pricing.quote_compute", "pricing.unknown"),
        ),
        (
            "design migration name removed",
            "must name migrations/0260_pricing_acceptance.sql",
            replace_in(
                DESIGN_NOTE,
                "migrations/0260_pricing_acceptance.sql",
                "removed.sql",
            ),
        ),
        (
            "design deployed 2026-12-25 claim removed",
            "deployed 2026-12-25",
            replace_in(DESIGN_NOTE, "deployed 2026-12-25", "verdict complete"),
        ),
        (
            "design INVEST dropped",
            "INVEST",
            replace_in(DESIGN_NOTE, "Definition of Ready (INVEST)", "Definition of Ready"),
        ),
        (
            "design Definition of Done dropped",
            "Definition of Done",
            replace_in(DESIGN_NOTE, "Definition of Done", "Completion"),
        ),
        (
            "design Scenario blocks removed",
            "three @verify Scenario blocks",
            regex_in(DESIGN_NOTE, r"Scenario:", "Case:"),
        ),
        (
            "design non-e-signature non-claim removed",
            "no electronic signature is claimed",
            regex_in(
                DESIGN_NOTE,
                r"(?i)no electronic signature is claimed",
                "an acceptance is recorded",
            ),
        ),
        (
            "m3 doc 0260 removed",
            "must name '0260'",
            replace_in(M3_DOC, "0260", "0000"),
        ),
        (
            "m3 doc non-claim removed",
            "no electronic signature is claimed",
            regex_in(
                M3_DOC,
                r"(?i)no electronic signature is\s+claimed",
                "an acceptance is recorded",
            ),
        ),
        (
            "m3 doc live-pending upgraded",
            "must not claim 'live-verified'",
            replace_in(M3_DOC, "live-pending", "live-verified"),
        ),
        (
            "wave-e doc 0260 removed",
            "must name '0260'",
            replace_in(WAVE_E_DOC, "0260", "0000"),
        ),
        (
            "wave-e doc live-pending upgraded",
            "must not claim 'live-verified'",
            replace_in(WAVE_E_DOC, "live-pending", "live-verified"),
        ),
        (
            "wave-e doc invoice target removed",
            "must name 'erp.invoice_create'",
            replace_in(WAVE_E_DOC, "erp.invoice_create", "erp.invoice_unknown"),
        ),
        (
            "wave-e doc stale no-invoice wording restored",
            "stale wording: 'no invoice workflow'",
            regex_in(WAVE_E_DOC, r"\Z", "\n\nno invoice workflow\n"),
        ),
        (
            "design applied seed template removed",
            "applied seed/template binding",
            replace_in(DESIGN_NOTE, "seed/sales-templates.json", "removed.json"),
        ),
        (
            "design stale integration wording restored",
            "stale wording",
            regex_in(DESIGN_NOTE, r"\Z", "\n- Integration pending.\n"),
        ),
        (
            "m3 doc seed template removed",
            "must name 'seed/sales-templates.json'",
            replace_in(M3_DOC, "seed/sales-templates.json", "removed.json"),
        ),
        (
            "wave-e doc seed template removed",
            "must name 'seed/sales-templates.json'",
            replace_in(WAVE_E_DOC, "seed/sales-templates.json", "removed.json"),
        ),
    ]
    summary = (
        "docs record the local WP-PRICE build honestly (migration, store, actions, tests, "
        "harness, applied seed template binding and step composition, landed integration "
        "wiring) with BDD story, INVEST and per-scenario DoD, no electronic signature "
        "claimed, and every live clause live-pending"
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
  PRICING.1 | PRICING.2 | PRICING.3 | PRICING.4) run_check "$scenario" ;;
  PRICING | "")
    run_check PRICING.1
    run_check PRICING.2
    run_check PRICING.3
    run_check PRICING.4
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_pricing_acceptance.sh PRICING.1|PRICING.2|PRICING.3|PRICING.4|PRICING" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_pricing_acceptance: FAIL" >&2
  exit 1
fi
