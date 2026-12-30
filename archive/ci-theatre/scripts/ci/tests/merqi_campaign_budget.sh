#!/usr/bin/env bash
# WP-CB — campaign-programme spend budget, read-time usage roll-up and crossing approval path.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.1
#   bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.2
#   bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.3
#   bash scripts/ci/tests/merqi_campaign_budget.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: CBUDGET.<n> ...` / `FAIL: CBUDGET.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. Negative fixtures mutate the real file contents in
# memory only and require each tampered migration/action/store/gate/test/doc fixture to be
# refused for the intended reason.
#
# @verify=CBUDGET.1 migration 0258 defines the tenant-scoped campaign_budget and append-only
#                 campaign_budget_approval tables (RLS ENABLE + FORCE, tenant_isolation policy,
#                 tenant-composite FKs to campaign/approval, additive approval tenant key,
#                 unique pending approval index, append-only crossing-link trigger, USD ceiling
#                 and threshold checks) and is expand-only; negative fixtures (dropped RLS/policy,
#                 single-column FK, dropped unique keys/index, dropped trigger, weakened ceiling
#                 check, dropped target column, destructive DROP) are refused.
# @verify=CBUDGET.2 campaign.budget_set/get/list, campaign.usage_get and
#                 campaign.budget_approval_request extend the campaign.* family; the store reads
#                 usage at read time from inference_call/tool_call/usage_event and validates the
#                 existing campaign.budget approval gate; invoke enforce_run_budget and broker
#                 check_spend_budget enforce the campaign budget before dispatch (refusal codes
#                 campaign_budget_exceeded / campaign_budget_approval_required); a caller-supplied
#                 metric is refused; tests bind CBUDGET.2; negative fixtures (removed action,
#                 injected metric/decision field, dropped raise requirement, self-approval,
#                 dropped invoke/broker wiring, changed refusal code, dropped ledger source or
#                 double-count guard, dropped tenant filter, dropped approved check, dropped test
#                 assertions, lightened approval scope) are refused.
# @verify=CBUDGET.3 docs record the local WP-CB build honestly (migration, store, actions,
#                 gate, tests, harness) with the BDD story, INVEST readiness and per-scenario
#                 Definition of Done, while every live clause stays live-pending (no fabricated
#                 live claim); negative fixtures (dropped @verify tag, live-pending upgraded,
#                 dropped story/action/migration, dropped preflight-pending status, dropped
#                 INVEST/DoD/scenario blocks, dropped doc migration) are refused.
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
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1]
if TAG not in ("CBUDGET.1", "CBUDGET.2", "CBUDGET.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0258_campaign_budget.sql"
ACTIONS = "crates/actions/src/campaign_budget.rs"
STORE = "crates/store/src/campaign_budget.rs"
INVOKE = "crates/actions/src/invoke.rs"
BROKER = "crates/actions/src/broker.rs"
TESTS = "crates/actions/tests/campaign_budget.rs"
BUDGET_DOC = "docs/plans/merqi/M5A/acceptance/budget.md"
PAID_DOC = "docs/plans/merqi/M3/acceptance/paid-gate.md"
DESIGN_NOTE = "docs/plans/merqi/wave-e/campaign-budget.md"
HARNESS = "scripts/ci/tests/merqi_campaign_budget.sh"

REQUIRED_FILES = {
    "CBUDGET.1": [MIGRATION],
    "CBUDGET.2": [ACTIONS, STORE, INVOKE, BROKER, TESTS],
    "CBUDGET.3": [DESIGN_NOTE, BUDGET_DOC, PAID_DOC],
}

BUDGET_COLUMNS = [
    "id",
    "tenant_id",
    "campaign_id",
    "ceiling_usd",
    "approval_threshold_usd",
    "version",
    "created_by",
    "created_at",
    "updated_at",
]

APPROVAL_COLUMNS = [
    "id",
    "tenant_id",
    "budget_id",
    "campaign_id",
    "approval_id",
    "trigger_kind",
    "proposed_ceiling_usd",
    "observed_spent_usd",
    "target",
    "requested_by",
    "created_at",
]

EXPECTED_ACTIONS = [
    "campaign.budget_set",
    "campaign.budget_get",
    "campaign.budget_list",
    "campaign.usage_get",
    "campaign.budget_approval_request",
]

EXPECTED_STORE_FUNCTIONS = [
    "get_campaign_budget_tx",
    "list_campaign_budgets_tx",
    "insert_campaign_budget_tx",
    "update_campaign_budget_tx",
    "usage_rollup_tx",
    "assess_budget_tx",
    "run_campaign_budgets_tx",
    "insert_budget_approval_tx",
    "validate_budget_increase_approval_tx",
    "budget_approval_target",
]


def read_text(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def has(text, pattern, flags=re.S):
    return re.search(pattern, text, flags) is not None


def table_body(text, name):
    match = re.search(rf"CREATE TABLE {name}\s*\((.*?)\n\);", text, re.S)
    return match.group(1) if match else ""


def struct_body(text, name):
    match = re.search(rf"pub struct {name}\s*\{{(.*?)\n\}}", text, re.S)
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
        problems.append(
            f"{table} needs a tenant_isolation policy on app_current_tenant()"
        )
    return problems


# ── CBUDGET.1 ─────────────────────────────────────────────────────────────────────────────

def migration_problems(text):
    problems = []
    if not text.strip():
        return ["migration file is empty"]
    budget = table_body(text, "campaign_budget")
    if not budget:
        problems.append("migration must CREATE TABLE campaign_budget")
    else:
        for column in BUDGET_COLUMNS:
            if not re.search(rf"^\s*{column}\s+", budget, re.M):
                problems.append(f"campaign_budget lacks column {column}")
    approval = table_body(text, "campaign_budget_approval")
    if not approval:
        problems.append("migration must CREATE TABLE campaign_budget_approval")
    else:
        for column in APPROVAL_COLUMNS:
            if not re.search(rf"^\s*{column}\s+", approval, re.M):
                problems.append(f"campaign_budget_approval lacks column {column}")
    problems.extend(rls_problems(text, "campaign_budget"))
    problems.extend(rls_problems(text, "campaign_budget_approval"))
    if not has(
        text,
        r"ALTER TABLE approval\s+ADD CONSTRAINT approval_tenant_id_key UNIQUE \(tenant_id, id\)",
    ):
        problems.append(
            "approval needs the additive tenant-composite key approval_tenant_id_key UNIQUE (tenant_id, id)"
        )
    if not has(
        text,
        r"CONSTRAINT campaign_budget_tenant_id_key UNIQUE \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_budget needs CONSTRAINT campaign_budget_tenant_id_key UNIQUE (tenant_id, id)"
        )
    if not has(
        text,
        r"CONSTRAINT campaign_budget_campaign_key UNIQUE \(tenant_id, campaign_id\)",
    ):
        problems.append(
            "campaign_budget needs campaign_budget_campaign_key UNIQUE (tenant_id, campaign_id)"
        )
    if not has(
        text,
        r"CONSTRAINT campaign_budget_approval_tenant_id_key UNIQUE \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_budget_approval needs CONSTRAINT campaign_budget_approval_tenant_id_key UNIQUE (tenant_id, id)"
        )
    if not has(
        text,
        r"CONSTRAINT campaign_budget_approval_approval_key UNIQUE \(tenant_id, approval_id\)",
    ):
        problems.append(
            "campaign_budget_approval needs campaign_budget_approval_approval_key UNIQUE (tenant_id, approval_id)"
        )
    if not has(
        budget,
        r"FOREIGN KEY \(tenant_id, campaign_id\)\s+REFERENCES campaign \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_budget needs a composite tenant FK to campaign (tenant_id, id)"
        )
    if not has(
        approval,
        r"FOREIGN KEY \(tenant_id, budget_id\)\s+REFERENCES campaign_budget \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_budget_approval needs a composite tenant FK to campaign_budget (tenant_id, id)"
        )
    if not has(
        approval,
        r"FOREIGN KEY \(tenant_id, campaign_id\)\s+REFERENCES campaign \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_budget_approval needs a composite tenant FK to campaign (tenant_id, id)"
        )
    if not has(
        approval,
        r"FOREIGN KEY \(tenant_id, approval_id\)\s+REFERENCES approval \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_budget_approval needs a composite tenant FK to approval (tenant_id, id)"
        )
    if re.search(r"FOREIGN KEY \((campaign_id|budget_id|approval_id)\)", text):
        problems.append(
            "migration must not declare a single-column tenant FK to campaign/budget/approval"
        )
    if not has(
        text,
        r"CREATE UNIQUE INDEX uq_approval_campaign_budget_pending\s+"
        r"ON approval \(tenant_id, \(meta->>'campaign_budget_id'\)\)\s+"
        r"WHERE gate = 'campaign\.budget' AND status = 'pending'",
    ):
        problems.append(
            "migration needs the unique pending approval index uq_approval_campaign_budget_pending"
        )
    if not has(
        text,
        r"ceiling_usd\s+numeric\(18,6\) NOT NULL CHECK \(ceiling_usd >= 0\)",
    ):
        problems.append(
            "campaign_budget ceiling_usd must be numeric(18,6) NOT NULL CHECK (ceiling_usd >= 0)"
        )
    if not has(
        text,
        r"approval_threshold_usd\s+numeric\(18,6\)\s+CHECK \(approval_threshold_usd IS NULL\s+"
        r"OR \(approval_threshold_usd >= 0\s+AND approval_threshold_usd <= ceiling_usd\)\)",
    ):
        problems.append(
            "campaign_budget approval_threshold_usd must be nullable and <= ceiling_usd"
        )
    if not has(
        text,
        r"trigger_kind\s+text NOT NULL CHECK \(trigger_kind IN \('ceiling', 'threshold'\)\)",
    ):
        problems.append(
            "campaign_budget_approval trigger_kind must be ceiling or threshold"
        )
    if not has(
        text,
        r"CREATE FUNCTION refuse_campaign_budget_approval_rewrite\(\) RETURNS trigger",
    ):
        problems.append(
            "campaign_budget_approval needs the refuse_campaign_budget_approval_rewrite trigger function"
        )
    if not has(
        text,
        r"CREATE TRIGGER campaign_budget_approval_append_only\s+"
        r"BEFORE UPDATE OR DELETE ON campaign_budget_approval\s+"
        r"FOR EACH ROW\s+EXECUTE FUNCTION refuse_campaign_budget_approval_rewrite\(\)",
    ):
        problems.append(
            "campaign_budget_approval needs the append-only BEFORE UPDATE OR DELETE trigger campaign_budget_approval_append_only"
        )
    if re.search(r"\bDROP\s+(TABLE|COLUMN|CONSTRAINT)\b", text, re.I):
        problems.append("migration is not expand-only: DROP found")
    if re.search(r"\bTRUNCATE\b", text, re.I):
        problems.append("migration is not expand-only: TRUNCATE found")
    if re.search(r"\bDELETE FROM\b", text, re.I):
        problems.append("migration is not expand-only: DELETE FROM found")
    return problems


# ── CBUDGET.2 ─────────────────────────────────────────────────────────────────────────────

def action_problems(text):
    problems = []
    decls = action_decls(text)
    for name in EXPECTED_ACTIONS:
        if name not in decls:
            problems.append(f"{ACTIONS} must declare the {name} action")
    expected = {
        "campaign.budget_set": (
            'scopes = ["cards:write"]',
            'effect = "write"',
            "idempotent = false",
            'tenancy = "tenant"',
        ),
        "campaign.budget_get": (
            'scopes = ["cards:read"]',
            'effect = "read"',
            "idempotent = true",
            'tenancy = "tenant"',
        ),
        "campaign.budget_list": (
            'scopes = ["cards:read"]',
            'effect = "read"',
            "idempotent = true",
            'tenancy = "tenant"',
        ),
        "campaign.usage_get": (
            'scopes = ["cards:read"]',
            'effect = "read"',
            "idempotent = true",
            'tenancy = "tenant"',
        ),
        "campaign.budget_approval_request": (
            'scopes = ["cards:write", "approvals:write"]',
            'effect = "write"',
            "idempotent = false",
            'tenancy = "tenant"',
        ),
    }
    for name, required in expected.items():
        if name in decls:
            for needle in required:
                if needle not in decls[name]:
                    problems.append(f"{name} declaration must carry {needle}")
    set_body = struct_body(text, "CampaignBudgetSetIn")
    if not set_body:
        problems.append(f"{ACTIONS} must define CampaignBudgetSetIn")
    else:
        for field, kind in (
            ("campaign_id", "Uuid"),
            ("ceiling_usd", "f64"),
            ("approval_threshold_usd", "Option<f64>"),
            ("approval_id", "Option<Uuid>"),
        ):
            if not re.search(rf"\bpub {field}:\s*{re.escape(kind)}\s*,", set_body):
                problems.append(
                    f"CampaignBudgetSetIn must declare pub {field}: {kind}"
                )
        if re.search(
            r"\bpub\s+(spent_usd|effective_ceiling_usd|state|inference_cost_usd|"
            r"tool_cost_usd|inference_calls|tool_calls|usage_events|runs|metric)\s*:",
            set_body,
        ):
            problems.append(
                "CampaignBudgetSetIn must not accept a caller-supplied metric or state field"
            )
    for name in ("CampaignBudgetGetIn", "CampaignUsageGetIn"):
        body = struct_body(text, name)
        if not body:
            problems.append(f"{ACTIONS} must define {name}")
            continue
        fields = re.findall(r"\bpub\s+(\w+)\s*:", body)
        if fields != ["campaign_id"]:
            problems.append(
                f"{name} must accept only pub campaign_id (no caller-supplied metric)"
            )
    request_body = struct_body(text, "CampaignBudgetApprovalRequestIn")
    if not request_body:
        problems.append(f"{ACTIONS} must define CampaignBudgetApprovalRequestIn")
    else:
        fields = set(re.findall(r"\bpub\s+(\w+)\s*:", request_body))
        if fields != {"campaign_id", "proposed_ceiling_usd", "reason"}:
            problems.append(
                "CampaignBudgetApprovalRequestIn must accept only campaign_id, proposed_ceiling_usd and reason (no decision or approver field)"
            )
        if re.search(r"\bpub\s+(decision|approver_id|approved_by|status)\s*:", request_body):
            problems.append(
                "CampaignBudgetApprovalRequestIn must not accept a decision, approver or status field"
            )
    if "record_decision_tx" in text:
        problems.append(
            "actions must not decide or self-approve: record_decision_tx present"
        )
    if "ApprovalStatus::Approved" in text or "status = 'approved'" in text:
        problems.append(
            "actions must not write an approved status: a person decides through approvals.decide"
        )
    if re.search(r"\b(INSERT INTO approval|UPDATE approval)\b", text):
        problems.append(
            "actions must use store::approval::insert_approval_tx, never a second approval store"
        )
    set_handler = fn_block(text, "async fn campaign_budget_set(")
    if not set_handler:
        problems.append(f"{ACTIONS} must define the campaign_budget_set handler")
    else:
        for needle, message in (
            (
                "get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)",
                "campaign.budget_set must read the campaign tenant-scoped",
            ),
            (
                'parse_usd("ceiling_usd"',
                "campaign.budget_set must parse ceiling_usd",
            ),
            (
                "budget_approval_target(",
                "campaign.budget_set must compute the canonical approval target",
            ),
            (
                "validate_budget_increase_approval_tx(",
                "campaign.budget_set must validate an approved budget increase before raising the ceiling",
            ),
            (
                '"budget_approval_required"',
                "campaign.budget_set must refuse an unapproved raise with budget_approval_required",
            ),
            (
                "insert_campaign_budget_tx(",
                "campaign.budget_set must insert via insert_campaign_budget_tx",
            ),
            (
                "update_campaign_budget_tx(",
                "campaign.budget_set must update via update_campaign_budget_tx",
            ),
            (
                "assess_budget_tx(",
                "campaign.budget_set must return the assessed budget",
            ),
        ):
            if needle not in set_handler:
                problems.append(message)
    get_handler = fn_block(text, "async fn campaign_budget_get(")
    if not get_handler:
        problems.append(f"{ACTIONS} must define the campaign_budget_get handler")
    else:
        for needle, message in (
            ("get_campaign_tx(", "campaign.budget_get must read the campaign tenant-scoped"),
            ("assess_budget_tx(", "campaign.budget_get must assess the budget"),
            ('"such campaign budget"', "campaign.budget_get must answer not-found for an absent or foreign budget"),
            ("ctx.tenant", "campaign.budget_get must bind ctx.tenant"),
        ):
            if needle not in get_handler:
                problems.append(message)
    list_handler = fn_block(text, "async fn campaign_budget_list(")
    if not list_handler:
        problems.append(f"{ACTIONS} must define the campaign_budget_list handler")
    else:
        for needle, message in (
            ("list_campaign_budgets_tx(", "campaign.budget_list must call list_campaign_budgets_tx"),
            ("Page<CampaignBudgetSummaryOut>", "campaign.budget_list must return Page<CampaignBudgetSummaryOut>"),
            ("ctx.tenant", "campaign.budget_list must bind ctx.tenant"),
        ):
            if needle not in list_handler:
                problems.append(message)
    usage_handler = fn_block(text, "async fn campaign_usage_get(")
    if not usage_handler:
        problems.append(f"{ACTIONS} must define the campaign_usage_get handler")
    else:
        for needle, message in (
            ("get_campaign_tx(", "campaign.usage_get must read the campaign tenant-scoped"),
            ("assess_budget_tx(", "campaign.usage_get must assess the budget"),
            ("usage_rollup_tx(", "campaign.usage_get must call the read-time usage roll-up"),
            ("usage_out(", "campaign.usage_get must return the measured usage output"),
        ):
            if needle not in usage_handler:
                problems.append(message)
        used = set(re.findall(r"input\s*\.\s*(\w+)", usage_handler))
        if used != {"campaign_id"}:
            problems.append(
                "campaign.usage_get must use only input.campaign_id (no caller-supplied metric)"
            )
    request_handler = fn_block(text, "async fn campaign_budget_approval_request(")
    if not request_handler:
        problems.append(f"{ACTIONS} must define the campaign_budget_approval_request handler")
    else:
        for needle, message in (
            ("get_campaign_tx(", "campaign.budget_approval_request must read the campaign tenant-scoped"),
            ("get_campaign_budget_tx(", "campaign.budget_approval_request must read the budget"),
            ('parse_usd("proposed_ceiling_usd"', "campaign.budget_approval_request must parse proposed_ceiling_usd"),
            ("assessment.effective_ceiling_usd", "campaign.budget_approval_request must compare against the effective ceiling"),
            ("budget_approval_target(", "campaign.budget_approval_request must compute the canonical target"),
            ("store::approval::insert_approval_tx(", "campaign.budget_approval_request must open the existing approval store"),
            ("BUDGET_APPROVAL_GATE", "campaign.budget_approval_request must use the campaign.budget gate"),
            ("BUDGET_APPROVAL_KIND", "campaign.budget_approval_request must use the budget approval kind"),
            ("requested_by: recorded_actor(ctx.actor_id)", "campaign.budget_approval_request must set requested_by from the authenticated principal"),
            ("insert_budget_approval_tx(", "campaign.budget_approval_request must record the crossing link"),
            ('"campaign_budget_approval_pending"', "campaign.budget_approval_request must map a pending duplicate to campaign_budget_approval_pending"),
            ('"campaign_budget_missing"', "campaign.budget_approval_request must refuse a campaign without a budget"),
        ):
            if needle not in request_handler:
                problems.append(message)
        used = set(re.findall(r"input\s*\.\s*(\w+)", request_handler))
        if used != {"campaign_id", "proposed_ceiling_usd", "reason"}:
            problems.append(
                "campaign.budget_approval_request must use only campaign_id, proposed_ceiling_usd and reason"
            )
    return problems


def store_problems(text):
    problems = []
    for function in EXPECTED_STORE_FUNCTIONS:
        if not has(text, rf"pub async fn {function}\("):
            if function == "budget_approval_target":
                if not has(text, r"pub fn budget_approval_target\("):
                    problems.append(f"{STORE} must define pub fn {function}")
            else:
                problems.append(f"{STORE} must define pub async fn {function}")
    usage = fn_block(text, "pub async fn usage_rollup_tx(")
    if usage:
        if "INSERT INTO" in usage:
            problems.append(
                "usage_rollup_tx must be read-time only and must not write a second meter"
            )
        for needle, message in (
            ("FROM run r", "usage_rollup_tx must attribute runs from run"),
            ("r.tenant_id = $1", "usage_rollup_tx must bind run tenant_id"),
            ("c.project_id = r.project_id", "usage_rollup_tx must attribute run by campaign project"),
            ("c.lead_card_id = r.card_id", "usage_rollup_tx must attribute run by campaign lead card"),
            ("gtm_run", "usage_rollup_tx must attribute run via gtm_run campaign"),
            ("FROM inference_call ic", "usage_rollup_tx must read inference_call"),
            ("ic.tenant_id = $1", "usage_rollup_tx must bind inference_call tenant_id"),
            ("LEFT JOIN commercial_price p", "usage_rollup_tx must price inference at read time from commercial_price"),
            ("FROM tool_call tc", "usage_rollup_tx must read tool_call"),
            ("tc.tenant_id = $1", "usage_rollup_tx must bind tool_call tenant_id"),
            ("NOT (t.handler_action = ANY($3::text[]))", "usage_rollup_tx must exclude capturing handlers' tool_call cost to avoid double counting"),
            ("FROM usage_event ue", "usage_rollup_tx must read usage_event"),
            ("ue.tenant_id = $1", "usage_rollup_tx must bind usage_event tenant_id"),
            ("priced_inference", "usage_rollup_tx must compute priced inference"),
            ("priced_tools", "usage_rollup_tx must compute priced tools"),
            ("spent_usd", "usage_rollup_tx must return spent_usd"),
        ):
            if needle not in usage:
                problems.append(message)
    assess = fn_block(text, "pub async fn assess_budget_tx(")
    if assess:
        for needle, message in (
            ("get_campaign_budget_tx(", "assess_budget_tx must read the budget"),
            ("usage_rollup_tx(", "assess_budget_tx must call the read-time roll-up"),
            ("campaign_budget_approval", "assess_budget_tx must read the crossing link"),
            ("a.status", "assess_budget_tx must read the approval status"),
            ("target_matches", "assess_budget_tx must require the approval target to match"),
            ('link.status == "approved"', "assess_budget_tx must consider only approved links"),
            ("link.target_matches", "assess_budget_tx must require target_matches for an approved increase"),
            ("effective_ceiling_usd", "assess_budget_tx must compute the effective ceiling"),
            ("pending_approval_id", "assess_budget_tx must report the pending approval"),
        ):
            if needle not in assess:
                problems.append(message)
    run_budgets = fn_block(text, "pub async fn run_campaign_budgets_tx(")
    if run_budgets:
        for needle, message in (
            ("JOIN campaign_budget", "run_campaign_budgets_tx must read only runs with campaign budgets"),
            ("FROM run r", "run_campaign_budgets_tx must read run"),
            ("r.tenant_id = $1", "run_campaign_budgets_tx must bind run tenant_id"),
            ("r.id = $2", "run_campaign_budgets_tx must bind run id"),
            ("c.project_id = r.project_id", "run_campaign_budgets_tx must attribute via campaign project"),
            ("c.lead_card_id = r.card_id", "run_campaign_budgets_tx must attribute via campaign lead card"),
            ("gtm_run", "run_campaign_budgets_tx must attribute via gtm_run"),
            ("assess_budget_tx(", "run_campaign_budgets_tx must assess each campaign budget"),
        ):
            if needle not in run_budgets:
                problems.append(message)
    for function, label in (
        ("get_campaign_budget_tx", "get_campaign_budget_tx"),
        ("list_campaign_budgets_tx", "list_campaign_budgets_tx"),
        ("update_campaign_budget_tx", "update_campaign_budget_tx"),
    ):
        block = fn_block(text, f"pub async fn {function}(")
        if block and "tenant_id = $1" not in block:
            problems.append(f"{label} must bind tenant_id")
    for function in (
        "insert_campaign_budget_tx",
        "insert_budget_approval_tx",
        "run_campaign_budgets_tx",
        "assess_budget_tx",
    ):
        block = fn_block(text, f"pub async fn {function}(")
        if block and ".bind(tenant.as_uuid())" not in block:
            problems.append(f"{function} must bind tenant_id")
    insert_approval = fn_block(text, "pub async fn insert_budget_approval_tx(")
    if insert_approval:
        for needle, message in (
            ("INSERT INTO campaign_budget_approval", "insert_budget_approval_tx must insert the crossing link"),
            ("campaign_budget_approval_approval_key", "insert_budget_approval_tx must map the approval link unique conflict"),
        ):
            if needle not in insert_approval:
                problems.append(message)
    validate = fn_block(text, "pub async fn validate_budget_increase_approval_tx(")
    if validate:
        for needle, message in (
            ("ApprovalUnlinked", "validate_budget_increase_approval_tx must refuse an unlinked approval"),
            ("ApprovalWrongGate", "validate_budget_increase_approval_tx must refuse a wrong gate"),
            ("ApprovalWrongTarget", "validate_budget_increase_approval_tx must refuse a wrong target"),
            ("ApprovalNotApproved", "validate_budget_increase_approval_tx must refuse a non-approved gate"),
            ("row.gate != BUDGET_APPROVAL_GATE", "validate_budget_increase_approval_tx must check the campaign.budget gate"),
            ("row.target.as_deref() != Some(expected_target)", "validate_budget_increase_approval_tx must check the exact target"),
            ('row.status != "approved"', "validate_budget_increase_approval_tx must check the approved status"),
        ):
            if needle not in validate:
                problems.append(message)
    for needle, message in (
        ("CeilingExceeded", "BudgetAssessment must expose the ceiling crossing"),
        ("ApprovalRequired", "BudgetAssessment must expose the threshold crossing"),
        ('"budget_exceeded"', "BudgetAssessment must expose budget_exceeded"),
        ('"approval_threshold_reached"', "BudgetAssessment must expose approval_threshold_reached"),
        ('"within_budget"', "BudgetAssessment must expose within_budget"),
        ("budget_approval_target(", "store must expose the canonical budget approval target"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def wiring_problems(invoke_text, broker_text):
    problems = []
    for needle, message in (
        ("pub(crate) fn campaign_budget_refusal(", "invoke must define campaign_budget_refusal"),
        ('"campaign_budget_exceeded"', "invoke must refuse a crossed ceiling with campaign_budget_exceeded"),
        ('"campaign_budget_approval_required"', "invoke must refuse a crossed threshold with campaign_budget_approval_required"),
        ("async fn enforce_campaign_budget(", "invoke must define enforce_campaign_budget for non-capturing spend"),
    ):
        if needle not in invoke_text:
            problems.append(message)
    enforce = fn_block(invoke_text, "async fn enforce_run_budget(")
    if not enforce:
        problems.append("invoke must define enforce_run_budget")
    else:
        for needle, message in (
            ("store::campaign_budget::run_campaign_budgets_tx(", "enforce_run_budget must consult the campaign budget via run_campaign_budgets_tx"),
            ("campaign_budget_refusal(", "enforce_run_budget must call campaign_budget_refusal"),
        ):
            if needle not in enforce:
                problems.append(message)
    enforce_campaign = fn_block(invoke_text, "async fn enforce_campaign_budget(")
    if enforce_campaign:
        for needle, message in (
            ("store::campaign_budget::run_campaign_budgets_tx(", "enforce_campaign_budget must consult run_campaign_budgets_tx"),
            ("campaign_budget_refusal(", "enforce_campaign_budget must call campaign_budget_refusal"),
        ):
            if needle not in enforce_campaign:
                problems.append(message)
    validate_pos = invoke_text.find("let field_errors = validate_input(&spec.input, &input);")
    enforce_pos = invoke_text.find("enforce_run_budget(pool, registry, tenant, run_id).await?;")
    if validate_pos < 0 or enforce_pos < 0 or enforce_pos > validate_pos:
        problems.append(
            "invoke must enforce the campaign budget before the input is parsed and before dispatch"
        )
    campaign_call_pos = invoke_text.find("enforce_campaign_budget(pool, registry, tenant, run_id).await?;")
    if campaign_call_pos < 0 or campaign_call_pos > validate_pos:
        problems.append(
            "invoke must enforce the campaign budget for spend calls before dispatch"
        )
    broker_check = fn_block(broker_text, "async fn check_spend_budget(")
    if not broker_check:
        problems.append("broker must define check_spend_budget")
    else:
        for needle, message in (
            ("store::campaign_budget::run_campaign_budgets_tx(", "broker check_spend_budget must consult the campaign budget"),
            ("crate::invoke::campaign_budget_refusal(", "broker check_spend_budget must call campaign_budget_refusal"),
        ):
            if needle not in broker_check:
                problems.append(message)
        run_budget_pos = broker_check.find("run_budget_tx(")
        campaign_pos = broker_check.find("store::campaign_budget::run_campaign_budgets_tx(")
        if run_budget_pos < 0 or campaign_pos < 0 or run_budget_pos > campaign_pos:
            problems.append(
                "broker check_spend_budget must check the run budget and then the campaign budget before dispatch"
            )
    if "check_spend_budget(&mut tx, ctx.tenant, &run).await?;" not in broker_text:
        problems.append("broker must call check_spend_budget before dispatch")
    return problems


def test_problems(text):
    problems = []
    if not text.strip():
        return [f"{TESTS} is empty"]
    if "@verify=CBUDGET.2" not in text:
        problems.append(f"{TESTS} must bind @verify=CBUDGET.2")
    tests = re.findall(r"#\[tokio::test", text)
    if len(tests) < 5:
        problems.append(f"{TESTS} must carry at least five integration tests")
    for name in EXPECTED_ACTIONS + ["approvals.decide"]:
        if f'"{name}"' not in text:
            problems.append(f"{TESTS} must exercise {name}")
    for needle, message in (
        ("campaign_budget_exceeded", "tests must cover the ceiling refusal before dispatch"),
        ("campaign_budget_approval_required", "tests must cover the threshold approval refusal"),
        ("budget_approval_required", "tests must cover refusal of a direct ceiling raise"),
        ("campaign_budget_approval_pending", "tests must cover a duplicate pending approval refusal"),
        ("requester cannot decide", "tests must cover requester-cannot-decide"),
        ("unknown_field", "tests must prove a caller metric field is refused"),
        ("relrowsecurity", "tests must assert RLS is enabled"),
        ("relforcerowsecurity", "tests must assert RLS is forced"),
        ("23503", "tests must cover the composite tenant FK refusal"),
        ("INSERT INTO inference_call", "tests must seed a real inference_call ledger row"),
        ("INSERT INTO tool_call", "tests must seed a real tool_call ledger row"),
        ("usage_event", "tests must cover the usage_event ledger"),
        ('"completions.create"', "tests must exercise the paid capturing action"),
        ('"tools.call"', "tests must exercise the broker spend gate"),
        ("router.hits", "tests must assert the refusal precedes the backend and admission reaches it"),
        ("conveyor_actions::registry::registry()", "tests must inspect the closed input schema"),
        ("no_budget", "tests must cover no-budget compatibility"),
        ("dev-b", "tests must cover cross-tenant scoping"),
        ("INSERT INTO campaign_budget", "tests must cover the composite tenant FK on campaign_budget"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


# ── CBUDGET.3 ─────────────────────────────────────────────────────────────────────────────

LOCAL_DOC_TERMS = (
    "migrations/0258_campaign_budget.sql",
    "campaign_budget",
    "campaign_budget_approval",
    "campaign.budget_set",
    "campaign.usage_get",
    "campaign.budget_approval_request",
    "approvals.decide",
    "enforce_run_budget",
    "check_spend_budget",
    "crates/store/src/campaign_budget.rs",
    "crates/actions/src/campaign_budget.rs",
    "crates/actions/tests/campaign_budget.rs",
    "scripts/ci/tests/merqi_campaign_budget.sh",
    "locally built source",
    "merged in PR #3449",
    "deployed 2026-12-25",
    "live-pending",
)

FORBIDDEN_DOC_CLAIMS = (
    "live-verified",
    "live complete",
    "live-complete",
    "proven live",
    "approved_by",
)


def design_note_problems(text):
    problems = []
    if not text.strip():
        return [f"{DESIGN_NOTE} is empty"]
    if "As a campaign operator" not in text or "so that" not in text:
        problems.append(
            f"{DESIGN_NOTE} must carry the BDD user story (As a ... I want ... so that ...)"
        )
    if "Feature: a campaign programme respects its spend budget" not in text:
        problems.append(f"{DESIGN_NOTE} must carry the Feature block")
    for tag in ("CBUDGET.1", "CBUDGET.2", "CBUDGET.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{DESIGN_NOTE} must carry @verify={tag}")
    if text.count("Scenario:") < 3:
        problems.append(f"{DESIGN_NOTE} must carry three @verify Scenario blocks")
    for keyword in ("Given", "When", "Then"):
        if keyword not in text:
            problems.append(f"{DESIGN_NOTE} Gherkin must use {keyword}")
    if "Definition of Ready (INVEST)" not in text or "INVEST" not in text:
        problems.append(f"{DESIGN_NOTE} must carry the INVEST Definition of Ready")
    for criterion in (
        "Independent",
        "Negotiable",
        "Valuable",
        "Estimable",
        "Small",
        "Testable",
    ):
        if not re.search(rf"^\|\s*{criterion}\s*\|", text, re.M):
            problems.append(f"{DESIGN_NOTE} INVEST table must carry {criterion}")
    if "Definition of Done" not in text:
        problems.append(f"{DESIGN_NOTE} must carry the per-scenario Definition of Done")
    for needle in LOCAL_DOC_TERMS:
        if needle not in text:
            problems.append(f"{DESIGN_NOTE} must name {needle}")
    for forbidden in FORBIDDEN_DOC_CLAIMS:
        if forbidden in text:
            problems.append(f"{DESIGN_NOTE} must not claim {forbidden}")
    return problems


def budget_doc_problems(text):
    problems = []
    if not text.strip():
        return [f"{BUDGET_DOC} is empty"]
    for needle in LOCAL_DOC_TERMS:
        if needle not in text:
            problems.append(f"{BUDGET_DOC} must name {needle}")
    if "gap" in text.lower() and "does not evidence a campaign-programme-level budget field" in text:
        problems.append(
            f"{BUDGET_DOC} must record the WP-CB local build instead of the stale gap"
        )
    for forbidden in FORBIDDEN_DOC_CLAIMS:
        if forbidden in text:
            problems.append(f"{BUDGET_DOC} must not claim {forbidden}")
    if text.count("live-pending") < 3:
        problems.append(f"{BUDGET_DOC} must keep every live clause live-pending")
    return problems


def paid_doc_problems(text):
    problems = []
    if not text.strip():
        return [f"{PAID_DOC} is empty"]
    for needle in LOCAL_DOC_TERMS:
        if needle not in text:
            problems.append(f"{PAID_DOC} must name {needle}")
    if "does not evidence a per-programme spend-budget" in text:
        problems.append(
            f"{PAID_DOC} must record the WP-CB local build instead of the stale gap"
        )
    for forbidden in FORBIDDEN_DOC_CLAIMS:
        if forbidden in text:
            problems.append(f"{PAID_DOC} must not claim {forbidden}")
    if text.count("live-pending") < 3:
        problems.append(f"{PAID_DOC} must keep every live clause live-pending")
    return problems


def base_errors(data):
    if TAG == "CBUDGET.1":
        return migration_problems(data[MIGRATION])
    if TAG == "CBUDGET.2":
        bind = []
        if "bind_campaign_budget_tx" not in data[STORE]:
            bind.append(
                f"{STORE} must bind campaign.budget_id when a budget is set (bind_campaign_budget_tx)"
            )
        if "bind_campaign_budget_tx" not in data[ACTIONS]:
            bind.append(f"{ACTIONS} must call bind_campaign_budget_tx after campaign.budget_set")
        return (
            action_problems(data[ACTIONS])
            + store_problems(data[STORE])
            + wiring_problems(data[INVOKE], data[BROKER])
            + test_problems(data[TESTS])
            + bind
        )
    return (
        design_note_problems(data[DESIGN_NOTE])
        + budget_doc_problems(data[BUDGET_DOC])
        + paid_doc_problems(data[PAID_DOC])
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

if TAG == "CBUDGET.1":
    fixtures = [
        (
            "RLS enable dropped",
            "ENABLE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign_budget ENABLE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "RLS force dropped",
            "FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign_budget_approval FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "tenant policy dropped",
            "tenant_isolation policy",
            replace_in(
                MIGRATION,
                "CREATE POLICY tenant_isolation ON campaign_budget FOR ALL",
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
            "approval FK single-column",
            "composite tenant FK to approval",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, approval_id)",
                "FOREIGN KEY (approval_id)",
            ),
        ),
        (
            "campaign unique key weakened",
            "campaign_budget_campaign_key",
            replace_in(
                MIGRATION,
                "UNIQUE (tenant_id, campaign_id)",
                "UNIQUE (campaign_id)",
            ),
        ),
        (
            "approval tenant key weakened",
            "approval_tenant_id_key",
            replace_in(
                MIGRATION,
                "ADD CONSTRAINT approval_tenant_id_key UNIQUE (tenant_id, id)",
                "ADD CONSTRAINT approval_tenant_id_key UNIQUE (id)",
            ),
        ),
        (
            "pending approval index not unique",
            "unique pending approval index",
            replace_in(
                MIGRATION,
                "CREATE UNIQUE INDEX uq_approval_campaign_budget_pending",
                "CREATE INDEX uq_approval_campaign_budget_pending",
            ),
        ),
        (
            "append-only trigger removed",
            "append-only BEFORE UPDATE OR DELETE trigger",
            replace_in(
                MIGRATION,
                "CREATE TRIGGER campaign_budget_approval_append_only",
                "-- trigger removed",
            ),
        ),
        (
            "ceiling check weakened",
            "ceiling_usd",
            replace_in(
                MIGRATION,
                "CHECK (ceiling_usd >= 0)",
                "CHECK (ceiling_usd >= -100)",
            ),
        ),
        (
            "target column removed",
            "lacks column target",
            regex_in(
                MIGRATION,
                r"\n\s*target\s+text NOT NULL CHECK \(btrim\(target\) <> ''\),",
                "",
            ),
        ),
        (
            "destructive DROP added",
            "expand-only",
            regex_in(MIGRATION, r"\Z", "\nDROP TABLE campaign;\n"),
        ),
    ]
    summary = (
        "migration 0258 defines tenant-scoped campaign_budget and append-only "
        "campaign_budget_approval (RLS ENABLE+FORCE, tenant_isolation policy, composite tenant "
        "FKs, additive approval tenant key, unique pending approval index, append-only trigger, "
        "USD ceiling/threshold checks) and is expand-only"
    )
elif TAG == "CBUDGET.2":
    fixtures = [
        (
            "action declaration removed",
            "must declare the campaign.usage_get action",
            replace_in(ACTIONS, 'name = "campaign.usage_get"', 'name = "campaign.usage_fetch"'),
        ),
        (
            "caller metric field injected into usage input",
            "CampaignUsageGetIn must accept only",
            insert_struct(ACTIONS, "CampaignUsageGetIn", "    pub spent_usd: Option<f64>,"),
        ),
        (
            "decision field injected into approval request input",
            "CampaignBudgetApprovalRequestIn must accept only",
            insert_struct(
                ACTIONS,
                "CampaignBudgetApprovalRequestIn",
                "    pub decision: Option<String>,",
            ),
        ),
        (
            "raise requirement dropped",
            "budget_approval_required",
            replace_in(ACTIONS, '"budget_approval_required"', '"budget_open"'),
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
            "invoke campaign gate removed",
            "enforce_run_budget must consult",
            replace_in(
                INVOKE,
                "store::campaign_budget::run_campaign_budgets_tx(",
                "store::campaign_budget::missing_gate_tx(",
            ),
        ),
        (
            "invoke refusal code changed",
            "campaign_budget_exceeded",
            replace_in(INVOKE, '"campaign_budget_exceeded"', '"budget_other"'),
        ),
        (
            "broker campaign gate removed",
            "broker check_spend_budget must consult",
            replace_in(
                BROKER,
                "store::campaign_budget::run_campaign_budgets_tx(",
                "store::campaign_budget::missing_gate_tx(",
            ),
        ),
        (
            "usage_event ledger dropped from roll-up",
            "usage_event",
            replace_in(STORE, "FROM usage_event ue", "FROM usage_event_removed ue"),
        ),
        (
            "capturing handler double-count guard dropped",
            "capturing",
            replace_in(
                STORE,
                "AND NOT (t.handler_action = ANY($3::text[]))",
                "AND true",
            ),
        ),
        (
            "tenant filter dropped in budget read",
            "get_campaign_budget_tx must bind tenant_id",
            replace_in(
                STORE,
                "WHERE tenant_id = $1 AND campaign_id = $2",
                "WHERE tenant_id IS NOT NULL AND campaign_id = $2",
            ),
        ),
        (
            "approved status check dropped",
            "approved",
            replace_in(STORE, 'if row.status != "approved" {', "if false {"),
        ),
        (
            "caller metric refusal test dropped",
            "caller metric field is refused",
            replace_in(TESTS, "unknown_field", "unknown_other"),
        ),
        (
            "requester-cannot-decide test dropped",
            "requester-cannot-decide",
            replace_in(TESTS, "requester cannot decide", "requester other"),
        ),
        (
            "RLS test assertion dropped",
            "RLS is enabled",
            replace_in(TESTS, "relrowsecurity", "rls_enabled"),
        ),
        (
            "approval request scope lightened",
            "approvals:write",
            replace_in(
                ACTIONS,
                'scopes = ["cards:write", "approvals:write"]',
                'scopes = ["cards:write"]',
            ),
        ),
    ]
    summary = (
        "campaign.budget_set/get/list, campaign.usage_get and "
        "campaign.budget_approval_request extend campaign.*; store reads usage at read time from "
        "inference_call/tool_call/usage_event and validates the existing campaign.budget gate; "
        "invoke/broker enforce the campaign budget before dispatch; tests bind CBUDGET.2"
    )
else:
    fixtures = [
        (
            "design @verify tag removed",
            "@verify=CBUDGET.2",
            replace_in(DESIGN_NOTE, "@verify=CBUDGET.2", "@verify=REMOVED"),
        ),
        (
            "design live-pending upgraded",
            "must not claim",
            replace_in(DESIGN_NOTE, "live-pending", "live-verified"),
        ),
        (
            "design user story removed",
            "BDD user story",
            replace_in(DESIGN_NOTE, "As a campaign operator", "A campaign operator"),
        ),
        (
            "design action name removed",
            "campaign.usage_get",
            replace_in(DESIGN_NOTE, "campaign.usage_get", "campaign.unknown"),
        ),
        (
            "design migration name removed",
            "migrations/0258_campaign_budget.sql",
            replace_in(DESIGN_NOTE, "migrations/0258_campaign_budget.sql", "removed.sql"),
        ),
        (
            "design PR merge status removed",
            "merged in PR #3449",
            replace_in(DESIGN_NOTE, "merged in PR #3449", "withdrawn build"),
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
            "budget doc migration removed",
            f"{BUDGET_DOC} must name migrations/0258_campaign_budget.sql",
            replace_in(
                BUDGET_DOC,
                "migrations/0258_campaign_budget.sql",
                "removed.sql",
            ),
        ),
        (
            "budget doc live-pending upgraded",
            f"{BUDGET_DOC} must not claim",
            replace_in(BUDGET_DOC, "live-pending", "live-verified"),
        ),
        (
            "paid doc migration removed",
            f"{PAID_DOC} must name migrations/0258_campaign_budget.sql",
            replace_in(PAID_DOC, "migrations/0258_campaign_budget.sql", "removed.sql"),
        ),
        (
            "paid doc live-pending upgraded",
            f"{PAID_DOC} must not claim",
            replace_in(PAID_DOC, "live-pending", "live-verified"),
        ),
    ]
    summary = (
        "docs record the local WP-CB build honestly (migration, store, actions, gate, tests, "
        "harness) with BDD story, INVEST and per-scenario DoD, with every live clause live-pending"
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
  CBUDGET.1 | CBUDGET.2 | CBUDGET.3) run_check "$scenario" ;;
  "")
    run_check CBUDGET.1
    run_check CBUDGET.2
    run_check CBUDGET.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.1|CBUDGET.2|CBUDGET.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_campaign_budget: FAIL" >&2
  exit 1
fi
