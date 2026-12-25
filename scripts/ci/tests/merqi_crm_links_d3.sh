#!/usr/bin/env bash
# WP-M6 — C2 typed CRM links (CRML.1–CRML.2) and D3 deck approval policy (D3POL.1–D3POL.2).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_crm_links_d3.sh CRML.1
#   bash scripts/ci/tests/merqi_crm_links_d3.sh CRML.2
#   bash scripts/ci/tests/merqi_crm_links_d3.sh D3POL.1
#   bash scripts/ci/tests/merqi_crm_links_d3.sh D3POL.2
#   bash scripts/ci/tests/merqi_crm_links_d3.sh        # runs every scenario
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: <id> ...` / `FAIL: <id> ...` line and exits non-zero on failure;
# unknown scenario exits 2. Negative fixtures mutate the file contents in memory only and require
# each tampered migration/store/action/test/doc fixture to be refused for the expected reason.
#
# @verify=CRML.1 migration 0256 defines the tenant-scoped `lead_link` table (ENABLE + FORCE RLS,
#                 tenant_isolation policy, tenant-composite FKs to contact/company, exactly-one
#                 target CHECK, unique active slots and partial unique primary indexes);
#                 `contact.link_lead` / `contact.lead_links` verify the crm_lead and
#                 crm_contact/crm_company card types and tenant scope, and the store helpers bind
#                 tenant_id; tests/crm_typed_links.rs covers CRML.1.
# @verify=CRML.2 `opportunity.create` validates every supplied company_id/contact_id against the
#                 typed lead_link relation (`lead_link_missing`, after the contact/company pair
#                 check `contact_company_link_missing`) and the M3 architecture record corrects the
#                 stale "typed link not built" statement; tests/crm_typed_links.rs and
#                 tests/sales_pipeline.rs cover CRML.2.
# @verify=D3POL.1 `decks.render` and `produce.deck` declare approval_target (target_decks_render /
#                 target_produce_deck) and the approval_policies.get/set paths treat an
#                 approval_target action as governable (get returns the human-only default
#                 required/forbidden/human, never not_applicable; set records the tenant policy);
#                 wave-d/campaigns.json records the D3 policy gate as locally built and still
#                 live-pending; tests/deck_policy.rs covers D3POL.1.
# @verify=D3POL.2 the deck handler enforces the gate before returning/storing an artefact: it
#                 computes the deck/<format>/<sha256> target, honours an earned auto waiver via
#                 approval_policy::waives, and otherwise requires an approved approval via
#                 require_approval_tx (default human-only gate); the M3 acceptance docs correct
#                 the stale paid-gate and proposal/document claims; tests/deck_policy.rs covers
#                 D3POL.2.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$ROOT" "$tag" <<'PY'
import copy
import json
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

MIG = "migrations/0256_crm_typed_links.sql"
STORE = "crates/store/src/sales_pipeline.rs"
ACTIONS = "crates/actions/src/sales_pipeline.rs"
TESTS = "crates/actions/tests/crm_typed_links.rs"
SALES_TESTS = "crates/actions/tests/sales_pipeline.rs"
DECK = "crates/actions/src/deck.rs"
POLICIES = "crates/actions/src/control/policies.rs"
DECK_TESTS = "crates/actions/tests/deck_policy.rs"
DECK_THEME = "crates/actions/tests/deck_theme.rs"
CAMPAIGNS = "docs/plans/merqi/wave-d/campaigns.json"
M3_ARCH = "docs/plans/merqi/M3/architecture-design.md"
M3_PAID = "docs/plans/merqi/M3/acceptance/paid-gate.md"
M3_PROP = "docs/plans/merqi/M3/acceptance/proposal-contract.md"
HARNESS = "scripts/ci/tests/merqi_crm_links_d3.sh"

ALL_FILES = [
    MIG, STORE, ACTIONS, TESTS, SALES_TESTS, DECK, POLICIES, DECK_TESTS,
    DECK_THEME, CAMPAIGNS, M3_ARCH, M3_PAID, M3_PROP, HARNESS,
]

SCENARIOS = ["CRML.1", "CRML.2", "D3POL.1", "D3POL.2"]


def fail(messages):
    for message in messages:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)


def load_texts():
    texts = {}
    errors = []
    for rel in ALL_FILES:
        try:
            texts[rel] = (ROOT / rel).read_text(encoding="utf-8")
        except OSError as exc:
            errors.append(f"{rel} is unreadable: {exc}")
            texts[rel] = ""
    return texts, errors


def require(problems, text, needle, label):
    if needle not in text:
        problems.append(f"{label} lacks {needle!r}")


def forbid(problems, text, needle, label):
    if needle in text:
        problems.append(f"{label} contains forbidden {needle!r}")


def check_migration(text):
    problems = []
    if not text.strip():
        return [f"{MIG} is missing or empty"]
    for table in ("lead_link",):
        require(problems, text, f"CREATE TABLE {table}", MIG)
        require(problems, text, f"ALTER TABLE {table} ENABLE ROW LEVEL SECURITY;", MIG)
        require(problems, text, f"ALTER TABLE {table} FORCE ROW LEVEL SECURITY;", MIG)
        require(problems, text, f"CREATE POLICY tenant_isolation ON {table} FOR ALL", MIG)
    for needle in (
        "CREATE TABLE lead_link (",
        "FOREIGN KEY (tenant_id, contact_id)\n        REFERENCES contact (tenant_id, id) ON DELETE CASCADE",
        "FOREIGN KEY (tenant_id, company_id)\n        REFERENCES company (tenant_id, id) ON DELETE CASCADE",
        "CHECK ((contact_id IS NOT NULL) <> (company_id IS NOT NULL))",
        "UNIQUE (tenant_id, lead_card_id, contact_id)",
        "UNIQUE (tenant_id, lead_card_id, company_id)",
        "CREATE UNIQUE INDEX lead_link_primary_contact_key",
        "CREATE UNIQUE INDEX lead_link_primary_company_key",
        "FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE",
        "relation      text NOT NULL DEFAULT 'associated'",
        "is_primary    boolean NOT NULL DEFAULT false",
        "created_by    uuid",
        "created_at    timestamptz NOT NULL DEFAULT now()",
    ):
        require(problems, text, needle, MIG)
    if len(text.split("FOREIGN KEY")) < 5:
        problems.append(f"{MIG}: too few FOREIGN KEY constraints")
    forbid(problems, text, "DROP TABLE", MIG)
    if "\nGRANT " in text or "\nREVOKE " in text:
        problems.append(f"{MIG}: migration must not GRANT/REVOKE (grants-runtime.sql does)")
    if "USING (tenant_id = app_current_tenant())" not in text or "WITH CHECK (tenant_id = app_current_tenant())" not in text:
        problems.append(f"{MIG}: tenant_isolation policy must bind both USING and WITH CHECK")
    return problems


def check_store(text):
    problems = []
    if not text.strip():
        return [f"{STORE} is missing or empty"]
    for needle in (
        "pub struct LeadLinkRecord",
        "pub struct NewLeadLink",
        "const LEAD_LINK_COLUMNS",
        "pub async fn insert_lead_link_tx",
        "pub async fn get_lead_link_tx",
        "pub async fn get_lead_link_by_lead_contact_tx",
        "pub async fn get_lead_link_by_lead_company_tx",
        "pub async fn list_lead_links_tx",
        "INSERT INTO lead_link",
        "FROM lead_link",
        "WHERE tenant_id = $1",
    ):
        require(problems, text, needle, STORE)
    if text.count("tenant.as_uuid()") < 25:
        problems.append(f"{STORE}: queries do not bind tenant.as_uuid() throughout the new helpers")
    return problems


def check_actions_crm(text):
    problems = []
    if not text.strip():
        return [f"{ACTIONS} is missing or empty"]
    for needle in (
        'name = "contact.link_lead"',
        'name = "contact.lead_links"',
        "pub struct ContactLinkLeadIn",
        "pub struct LeadLinkOut",
        "pub struct ContactLeadLinksIn",
        "fn lead_link_out",
        "store::sales_pipeline::insert_lead_link_tx",
        "store::sales_pipeline::list_lead_links_tx",
        'let action = "contact.link_lead";',
        'let action = "contact.lead_links";',
        "name exactly one of contact_id and company_id, not both",
        "only the associated relation is supported",
        "a lead card cannot be linked to itself",
        "store::campaign::LEAD_CARD_TYPE_CODE",
        "store::sales_pipeline::CONTACT_CARD_TYPE_CODE",
        "store::sales_pipeline::COMPANY_CARD_TYPE_CODE",
        "card_type_mismatch",
    ):
        require(problems, text, needle, ACTIONS)
    if "Router::new" in text or ".route(" in text:
        problems.append(f"{ACTIONS}: must not add a route")
    return problems


def check_actions_opportunity(text):
    problems = []
    if not text.strip():
        return [f"{ACTIONS} is missing or empty"]
    for needle in (
        "lead_link_missing",
        "store::sales_pipeline::get_lead_link_by_lead_company_tx",
        "store::sales_pipeline::get_lead_link_by_lead_contact_tx",
        "call contact.link_lead first",
    ):
        require(problems, text, needle, ACTIONS)
    pair = text.find("contact_company_link_missing")
    lead = text.find("lead_link_missing")
    if pair < 0 or lead < 0:
        problems.append(f"{ACTIONS}: missing the typed link refusal codes")
    elif pair > lead:
        problems.append(f"{ACTIONS}: contact_company_link_missing check must run before lead_link_missing")
    return problems


def check_tests(text):
    problems = []
    if not text.strip():
        return [f"{TESTS} is missing or empty"]
    for needle in (
        "@verify=CRML.1",
        "@verify=CRML.2",
        "crml_1_typed_lead_links_round_trip_and_refusals",
        "crml_1_cross_tenant_link_is_refused",
        "crml_2_opportunity_validates_typed_lead_links",
        "contact.link_lead",
        "contact.lead_links",
        "opportunity.create",
        "lead_link_missing",
        "contact_company_link_missing",
        "Source-complete integration tests",
    ):
        require(problems, text, needle, TESTS)
    return problems


def check_sales_tests(text):
    problems = []
    for needle in (
        "contact.link_lead",
        "link_lead_company",
        "link_lead_contact",
        "lead_link_missing",
        "contact_company_link_missing",
    ):
        require(problems, text, needle, SALES_TESTS)
    return problems


def check_deck(text):
    problems = []
    if not text.strip():
        return [f"{DECK} is missing or empty"]
    for needle in (
        'name = "decks.render"',
        'name = "produce.deck"',
        'approval_target = "target_decks_render"',
        'approval_target = "target_produce_deck"',
        "pub fn deck_approval_target",
        "pub fn target_decks_render",
        "pub fn target_produce_deck",
        '"deck/{}/{}"',
        "async fn enforce_deck_approval_gate",
        "conveyor_store::approval_policy::waives",
        "crate::control::approvals::require_approval_tx",
        "ctx.approval_id",
        "enforce_deck_approval_gate(&mut *tx, ctx, action, input).await?",
    ):
        require(problems, text, needle, DECK)
    render = text.find("let (artefact, pages) = render_artefact(&deck, input.format, &base)?;")
    gate = text.find("enforce_deck_approval_gate(&mut *tx, ctx, action, input).await?")
    if render < 0 or gate < 0:
        problems.append(f"{DECK}: missing the rendered-then-gated call order")
    elif gate < render:
        problems.append(f"{DECK}: the deck approval gate must run after validation/render, before returning or storing bytes")
    return problems


def check_policies(text):
    problems = []
    if not text.strip():
        return [f"{POLICIES} is missing or empty"]
    for needle in (
        "spec.approval_target.is_some()",
        "let target_gated",
        "let policy_governed",
        "!policy_governed",
        "if !policy_governed",
        "if spec.approval_target.is_none()",
        "ApprovalPolicyOut::not_applicable(&input.action)",
        "is not a destructive action or a governed gate",
    ):
        require(problems, text, needle, POLICIES)
    return problems


def campaigns_data(text):
    try:
        return json.loads(text), None
    except json.JSONDecodeError as exc:
        return None, f"{CAMPAIGNS} is not valid JSON: {exc}"


def check_campaigns(text):
    problems = []
    data, error = campaigns_data(text)
    if error:
        return [error]
    if not isinstance(data, dict):
        return [f"{CAMPAIGNS}: top-level is not an object"]
    row = (data.get("rows") or {}).get("D3")
    if not isinstance(row, dict):
        return [f"{CAMPAIGNS}: row D3 is absent"]
    asset = row.get("asset") or {}
    if asset.get("action") != "produce.deck":
        problems.append(f"{CAMPAIGNS}: D3 asset action must remain produce.deck")
    if asset.get("approval_target") != "target_produce_deck":
        problems.append(f"{CAMPAIGNS}: D3 asset approval_target must be target_produce_deck")
    policy = row.get("policy_check")
    if not isinstance(policy, dict):
        return problems + [f"{CAMPAIGNS}: D3 policy_check is absent"]
    if policy.get("subject_action") != "produce.deck":
        problems.append(f"{CAMPAIGNS}: D3 policy_check subject_action must be produce.deck")
    if not str(policy.get("approval_policy_gate", "")).startswith("enforced-locally"):
        problems.append(f"{CAMPAIGNS}: D3 policy_check approval_policy_gate must record enforced-locally")
    if policy.get("approval_target") != "target_produce_deck":
        problems.append(f"{CAMPAIGNS}: D3 policy_check approval_target must be target_produce_deck")
    if policy.get("approval_policies_get") != "required":
        problems.append(f"{CAMPAIGNS}: D3 policy_check approval_policies_get must be required")
    if policy.get("status") != "built-locally-live-pending":
        problems.append(f"{CAMPAIGNS}: D3 policy_check status must be built-locally-live-pending")
    if not str(policy.get("reason", "")).strip():
        problems.append(f"{CAMPAIGNS}: D3 policy_check reason is absent")
    controls = policy.get("enforced_controls")
    if not isinstance(controls, list) or not any(
        isinstance(c, dict) and c.get("name") == "approval_policy" for c in controls
    ):
        problems.append(f"{CAMPAIGNS}: D3 enforced_controls must name the approval_policy control")
    live = row.get("live_run") or {}
    if live.get("status") != "live-pending":
        problems.append(f"{CAMPAIGNS}: D3 live_run status must stay live-pending")
    if live.get("claimed") is not False:
        problems.append(f"{CAMPAIGNS}: D3 live_run claimed must stay false")
    not_claimed = " ".join(data.get("not_claimed") or [])
    if "No approval_policy gate exists for produce.deck" in not_claimed:
        problems.append(f"{CAMPAIGNS}: not_claimed still carries the stale absent-gate claim")
    return problems


def check_deck_tests(text):
    problems = []
    if not text.strip():
        return [f"{DECK_TESTS} is missing or empty"]
    for needle in (
        "@verify=D3POL.1",
        "@verify=D3POL.2",
        "d3pol_1_deck_actions_are_governed_by_approval_policy",
        "d3pol_2_deck_invocation_honours_the_gate",
        "approval_policies.get",
        "approval_policies.set",
        "approval_required",
        "approval_wrong_target",
        "request_approved_deck_gate",
        "deck_target",
        "seed_earned_waiver",
    ):
        require(problems, text, needle, DECK_TESTS)
    return problems


def check_m3_arch(text):
    problems = []
    for needle in (
        "migrations/0256_crm_typed_links.sql",
        "lead_link",
        "contact.link_lead",
        "contact.lead_links",
        "lead_link_missing",
        "contact_company_link_missing",
    ):
        require(problems, text, needle, M3_ARCH)
    forbid(
        problems,
        text,
        "Designed\n  and not built or not measured here: a typed contact/company link relation",
        M3_ARCH,
    )
    return problems


def check_m3_paid(text):
    problems = []
    for needle in (
        "opportunity.paid_step",
        "sales_paid_step",
        "licence_get",
        "0247_sales_pipeline.sql",
        "sales_licence_refused",
    ):
        require(problems, text, needle, M3_PAID)
    forbid(problems, text, "No `sales.*`\n  action generates a paid asset today", M3_PAID)
    forbid(problems, text, "no sales paid step is claimed built", M3_PAID)
    return problems


def check_m3_prop(text):
    problems = []
    for needle in (
        "opportunity.step_document",
        "0247_sales_pipeline.sql",
        "0253_proposals_pricing_contracts.sql",
        "sales.proposal",
        "sales.contract",
    ):
        require(problems, text, needle, M3_PROP)
    forbid(
        problems,
        text,
        "What is still not built.** No proposal/contract document template and no document-generation\n  step",
        M3_PROP,
    )
    return problems


def scenario_problems(tag, texts):
    problems = []
    if tag == "CRML.1":
        problems += check_migration(texts[MIG])
        problems += check_store(texts[STORE])
        problems += check_actions_crm(texts[ACTIONS])
        problems += check_tests(texts[TESTS])
        require(problems, texts[HARNESS], "@verify=CRML.1", HARNESS)
    elif tag == "CRML.2":
        problems += check_actions_opportunity(texts[ACTIONS])
        problems += check_sales_tests(texts[SALES_TESTS])
        problems += check_tests(texts[TESTS])
        problems += check_m3_arch(texts[M3_ARCH])
        require(problems, texts[HARNESS], "@verify=CRML.2", HARNESS)
    elif tag == "D3POL.1":
        problems += check_deck(texts[DECK])
        problems += check_policies(texts[POLICIES])
        problems += check_campaigns(texts[CAMPAIGNS])
        problems += check_deck_tests(texts[DECK_TESTS])
        require(problems, texts[HARNESS], "@verify=D3POL.1", HARNESS)
    elif tag == "D3POL.2":
        problems += check_deck(texts[DECK])
        problems += check_deck_tests(texts[DECK_TESTS])
        problems += check_deck_tests(texts[DECK_TESTS])
        problems += check_m3_paid(texts[M3_PAID])
        problems += check_m3_prop(texts[M3_PROP])
        require(problems, texts[HARNESS], "@verify=D3POL.2", HARNESS)
        require(problems, texts[DECK_THEME], "allow_decks_render", DECK_THEME)
    else:
        fail([f"unknown scenario {tag}"])
    return problems


def claim_d3_mutation(text):
    data = json.loads(text)
    data["rows"]["D3"]["live_run"]["claimed"] = True
    return json.dumps(data, indent=2)


def run_negative_fixtures(tag, texts):
    """Mutated defects must be refused with the intended reason."""
    if tag == "CRML.1":
        fixtures = [
            ("drop FORCE RLS", lambda t: t.__setitem__(MIG, t[MIG].replace("ALTER TABLE lead_link FORCE ROW LEVEL SECURITY;\n", "", 1)), "FORCE ROW LEVEL SECURITY"),
            ("drop tenant-composite contact FK", lambda t: t.__setitem__(MIG, t[MIG].replace("REFERENCES contact (tenant_id, id)", "REFERENCES contact (id)", 1)), "REFERENCES contact (tenant_id, id)"),
            ("drop primary unique index", lambda t: t.__setitem__(MIG, t[MIG].replace("CREATE UNIQUE INDEX lead_link_primary_company_key", "-- removed lead_link_primary_company_key", 1)), "lead_link_primary_company_key"),
            ("drop contact.link_lead action", lambda t: t.__setitem__(ACTIONS, t[ACTIONS].replace('name = "contact.link_lead"', 'name = "contact.link_unknown"', 1)), "contact.link_lead"),
            ("drop CRML.1 tag", lambda t: t.__setitem__(TESTS, t[TESTS].replace("@verify=CRML.1", "@verify=gone")), "CRML.1"),
        ]
    elif tag == "CRML.2":
        fixtures = [
            ("drop lead_link_missing check", lambda t: t.__setitem__(ACTIONS, t[ACTIONS].replace("lead_link_missing", "other_code", 2)), "lead_link_missing"),
            ("drop sales test lead link", lambda t: t.__setitem__(SALES_TESTS, t[SALES_TESTS].replace("link_lead_company", "link_other")), "link_lead_company"),
            ("restore stale not-built claim", lambda t: t.__setitem__(M3_ARCH, t[M3_ARCH] + "\nDesigned\n  and not built or not measured here: a typed contact/company link relation\n"), "typed contact/company link relation"),
            ("drop CRML.2 tag", lambda t: t.__setitem__(TESTS, t[TESTS].replace("@verify=CRML.2", "@verify=gone")), "CRML.2"),
        ]
    elif tag == "D3POL.1":
        fixtures = [
            ("drop produce.deck approval_target", lambda t: t.__setitem__(DECK, t[DECK].replace('approval_target = "target_produce_deck"', 'approval_target = "target_missing"')), "target_produce_deck"),
            ("drop policies target_gated", lambda t: t.__setitem__(POLICIES, t[POLICIES].replace("let target_gated", "let not_governed", 1)), "target_gated"),
            ("revert D3 policy_check to absent", lambda t: t.__setitem__(CAMPAIGNS, t[CAMPAIGNS].replace('"approval_policy_gate": "enforced-locally"', '"approval_policy_gate": "absent"', 1)), "enforced-locally"),
            ("D3 live claimed", lambda t: t.__setitem__(CAMPAIGNS, claim_d3_mutation(t[CAMPAIGNS])), "claimed must stay false"),
            ("invalid campaigns JSON", lambda t: t.__setitem__(CAMPAIGNS, t[CAMPAIGNS].rstrip().rstrip("}")), "not valid JSON"),
            ("drop D3POL.1 tag", lambda t: t.__setitem__(DECK_TESTS, t[DECK_TESTS].replace("@verify=D3POL.1", "@verify=gone")), "D3POL.1"),
        ]
    else:
        fixtures = [
            ("remove require_approval_tx", lambda t: t.__setitem__(DECK, t[DECK].replace("require_approval_tx(&mut *tx, ctx, action, &target, ctx.approval_id)", "let _ = (&target, ctx.approval_id)", 1)), "require_approval_tx"),
            ("remove earned waiver read", lambda t: t.__setitem__(DECK, t[DECK].replace("conveyor_store::approval_policy::waives(&mut *tx, ctx.tenant, action)", "Ok::<bool, conveyor_store::ApprovalPolicyStoreError>(false)", 1)), "approval_policy::waives"),
            ("restore stale paid-gate claim", lambda t: t.__setitem__(M3_PAID, t[M3_PAID] + "\nNo `sales.*`\n  action generates a paid asset today\n"), "paid asset today"),
            ("restore stale no-document claim", lambda t: t.__setitem__(M3_PROP, t[M3_PROP] + "\nWhat is still not built.** No proposal/contract document template and no document-generation\n  step\n"), "document-generation"),
            ("drop D3POL.2 tag", lambda t: t.__setitem__(DECK_TESTS, t[DECK_TESTS].replace("@verify=D3POL.2", "@verify=gone")), "D3POL.2"),
        ]
    refused = 0
    for label, mutate, expected in fixtures:
        mutated = copy.deepcopy(texts)
        mutate(mutated)
        problems = scenario_problems(tag, mutated)
        if not problems:
            fail([f"negative fixture {label!r} was not refused"])
        if expected not in "\n".join(problems):
            fail([
                f"negative fixture {label!r} was refused for the wrong reason: "
                f"{problems!r} (expected {expected!r})"
            ])
        refused += 1
    return refused


texts, errors = load_texts()
if errors:
    fail(errors)
problems = scenario_problems(TAG, texts)
if problems:
    fail(problems)
refused = run_negative_fixtures(TAG, texts)
print(f"ok: {TAG} checks pass; {refused} negative fixtures refused")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  "")
    for tag in CRML.1 CRML.2 D3POL.1 D3POL.2; do
      run_check "$tag"
    done
    ;;
  CRML.1|CRML.2|D3POL.1|D3POL.2)
    run_check "$scenario"
    ;;
  *)
    echo "FAIL: unknown scenario $scenario (expected CRML.1, CRML.2, D3POL.1 or D3POL.2)" >&2
    exit 2
    ;;
esac

exit "$fail"
