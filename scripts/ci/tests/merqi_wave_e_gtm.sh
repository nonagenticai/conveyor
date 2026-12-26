#!/usr/bin/env bash
# Wave E.7 (U8) — GTM engine local build-out: migration 0249, store/action modules, tests and doc.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.1
#   ...
#   bash scripts/ci/tests/merqi_wave_e_gtm.sh WVE.7.8
#   bash scripts/ci/tests/merqi_wave_e_gtm.sh            # runs all eight scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WVE.7.<n> ...` / `FAIL: WVE.7.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. The harness validates its own checks with negative
# fixtures.
#
# @verify=WVE.7.1 one GTM loop runs as a governed procedure from an approved strategy set to a
#                 measured outcome: run_start/run_step/run_complete/measurement_record actions,
#                 gtm_run/gtm_run_step/gtm_measurement tables, every step proven by a real
#                 action_invocation row and the loop closing publish -> proof with an analyse.*
#                 measurement; negative fixtures (missing measurement table, missing
#                 run_complete) are refused.
# @verify=WVE.7.2 every campaign created by the engine requires an approved strategy set and a
#                 published course_of_action element, fails closed, and writes the campaign ->
#                 model_element `realises` trace link; negative fixtures (missing published-COA
#                 check, missing realises trace link) are refused.
# @verify=WVE.7.3 the engine stops at qualification and handover (ruling 26): one lead_handover
#                 record, no sales pipeline action or sales stage, no sales_transition; negative
#                 fixtures (injected sales.advance, dropped sales_transition assertion) are
#                 refused.
# @verify=WVE.7.4 tenant A (conveyor) runs first and client tenants reuse the one canonical
#                 `gtm.loop` procedure key and template seeded in
#                 `seed/content-produce-procedures.json` (each tenant materialises its own
#                 RLS-scoped row); no per-tenant fork; negative fixtures (mutated canonical key,
#                 mutated constant, mutated orphaned seeded template) are refused.
# @verify=WVE.7.5 archived Python marketing/sales/growth are not ported; no runtime dependency
#                 exists and the engine rebuilds research and claims on conveyor actions;
#                 negative fixtures (injected python reference, dropped research stage token) are
#                 refused.
# @verify=WVE.7.6 the engine fails closed on unanchored/unapproved anchors (plan_create and
#                 run_start refuse an unapproved strategy set before any row is written) and
#                 writes no approval row or decision (no self-approval); negative fixtures
#                 (injected approvals.decide, dropped unanchored refusal, dropped plan_create
#                 approval check) are refused.
# @verify=WVE.7.7 the cadence is validated by the existing cron parser and a loop step is
#                 refused unless it names a real, successful, stage-accepted invocation; negative
#                 fixtures (dropped cron parser, dropped stage_out_of_order) are refused.
# @verify=WVE.7.8 a measurement records an analyse.* action invocation's provenance (action and
#                 input hash from the invocation row), one measurement per invocation per tenant
#                 (unique (tenant_id, action_invocation_id)), and refuses a non-diagnostics
#                 invocation or a duplicate; negative fixtures (dropped measurement_not_diagnostics,
#                 dropped analyse.* guard) are refused.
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
if TAG == "WVE.7":
    sys.exit(2)

MIGRATION = "migrations/0249_gtm_engine.sql"
STORE = "crates/store/src/gtm.rs"
ACTIONS = "crates/actions/src/gtm.rs"
TESTS = "crates/actions/tests/gtm.rs"
DOC = "docs/plans/merqi/wave-e/u8-gtm-engine.md"
HARNESS = "scripts/ci/tests/merqi_wave_e_gtm.sh"
SEED = "seed/content-produce-procedures.json"

GTM_STAGE_ORDER = [
    "strategy",
    "research",
    "content_plan",
    "placement",
    "demand",
    "handover",
    "diagnostics",
]

TABLES = ["gtm_plan", "gtm_cadence", "gtm_run", "gtm_run_step", "gtm_measurement"]
EXPECTED_ACTIONS = [
    "gtm.plan_create",
    "gtm.plan_get",
    "gtm.plan_list",
    "gtm.cadence_set",
    "gtm.cadence_get",
    "gtm.cadence_list",
    "gtm.run_start",
    "gtm.run_get",
    "gtm.run_list",
    "gtm.run_step",
    "gtm.run_step_get",
    "gtm.run_step_list",
    "gtm.run_complete",
    "gtm.run_fail",
    "gtm.campaign_create",
    "gtm.measurement_record",
    "gtm.measurement_get",
    "gtm.measurement_list",
]
STORE_FUNCTIONS = [
    "insert_plan_tx",
    "get_plan_tx",
    "list_plans_tx",
    "strategy_set_approval_tx",
    "upsert_cadence_tx",
    "get_cadence_tx",
    "list_cadences_tx",
    "mark_cadence_run_tx",
    "insert_run_tx",
    "get_run_tx",
    "list_runs_tx",
    "set_run_campaign_tx",
    "set_run_stage_tx",
    "complete_run_tx",
    "fail_run_tx",
    "insert_step_tx",
    "list_steps_tx",
    "get_step_tx",
    "list_steps_page_tx",
    "get_invocation_tx",
    "insert_measurement_tx",
    "list_measurements_tx",
    "get_measurement_tx",
    "list_all_measurements_tx",
]
FORBIDDEN_ACTION_LITERALS = [
    "approvals.decide",
    "approvals.request",
    "INSERT INTO approval",
    "approval_decision",
    "sales.advance",
    "sales.approve",
    "UPDATE strategy_claim",
    "UPDATE strategy_brand_identity",
]
DOC_FORBIDDEN_LIVE = [
    re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
    re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"),
    re.compile(r"(?i)\bwave e\b[^.\n]{0,40}\b(?:is|was)\s+(?:done|complete|completed)\b"),
    re.compile(r"(?i)\b(?:all|every) live (?:acts?|writes?|checks?) (?:are |were )?(?:done|complete|completed)\b"),
    re.compile(r"(?i)\bno live-pending\b"),
    re.compile(r"(?i)\bstatus\s*[:=]\s*`?(?:done|complete|completed|shipped|delivered)\b"),
]


def load():
    texts = {}
    for rel in (MIGRATION, STORE, ACTIONS, TESTS, DOC, SEED):
        path = ROOT / rel
        texts[rel] = path.read_text(encoding="utf-8") if path.is_file() else None
    return texts


def stage_accepts_action(stage, action):
    if stage == "strategy":
        return action in ("strategy.set_get", "strategy.claim_use")
    if stage == "research":
        return (
            action.startswith("research.")
            or action.startswith("webscraper.")
            or action
            in (
                "analyse.site",
                "analyse.content",
                "analyse.app",
                "analyse.icp",
                "analyse.brand",
                "analyse.assess",
                "analyse.design_tokens",
                "analyse.environment",
            )
        )
    if stage == "content_plan":
        return action.startswith(
            (
                "produce.",
                "decks.",
                "blog.",
                "media.",
                "storyboards.",
                "narration.",
                "music.",
                "captions.",
            )
        )
    if stage == "placement":
        return action.startswith("site.") or action in (
            "blog.publish",
            "blog.verify_start",
            "blog.verify_retrieval",
            "blog.pr_status",
            "documents.create",
        )
    if stage == "demand":
        return action in (
            "campaign.create",
            "gtm.campaign_create",
            "lead.capture",
            "lead.intake",
            "lead.qualify",
            "email.send",
        )
    if stage == "handover":
        return action == "lead.handover"
    if stage == "diagnostics":
        return action.startswith("analyse.")
    return False


def seed_template_problems(text):
    if text is None or not text.strip():
        return [f"{SEED}: missing or empty canonical procedure template file"]
    try:
        document = json.loads(text)
    except Exception as exc:
        return [f"{SEED}: is not valid JSON: {exc}"]
    rows = []
    for section in ("stages", "procedures"):
        for row in document.get(section, []):
            if isinstance(row, dict) and row.get("key") == "gtm.loop":
                rows.append((section, row))
    if len(rows) != 1:
        return [
            f"{SEED}: the canonical gtm.loop procedure template must appear exactly once "
            f"(found {len(rows)})"
        ]
    section, row = rows[0]
    problems = []
    if section != "procedures":
        problems.append(f"{SEED}: gtm.loop template must live in the procedures array")
    if not isinstance(row.get("title"), str) or not row["title"].strip():
        problems.append(f"{SEED}: gtm.loop template must carry a title")
    if not isinstance(row.get("description"), str) or not row["description"].strip():
        problems.append(f"{SEED}: gtm.loop template must carry a description")
    steps = row.get("steps", [])
    if not isinstance(steps, list) or len(steps) != len(GTM_STAGE_ORDER):
        problems.append(
            f"{SEED}: gtm.loop template must carry {len(GTM_STAGE_ORDER)} steps "
            f"(got {len(steps) if isinstance(steps, list) else 0})"
        )
        steps = steps if isinstance(steps, list) else []
    stages = [step.get("stage") for step in steps if isinstance(step, dict)]
    if stages != GTM_STAGE_ORDER:
        problems.append(
            f"{SEED}: gtm.loop template stages must be {GTM_STAGE_ORDER} (got {stages})"
        )
    for index, step in enumerate(steps):
        if not isinstance(step, dict):
            problems.append(f"{SEED}: gtm.loop step {index + 1} must be an object")
            continue
        action = step.get("action")
        if not isinstance(action, str) or not action.strip():
            problems.append(f"{SEED}: gtm.loop step {index + 1} must name an action")
            continue
        stage = step.get("stage")
        if not isinstance(stage, str) or not stage_accepts_action(stage, action):
            problems.append(
                f"{SEED}: gtm.loop step {index + 1} action {action!r} is not accepted by stage {stage!r}"
            )
        if action.startswith("sales."):
            problems.append(
                f"{SEED}: gtm.loop step {index + 1} must not name a sales action {action!r}"
            )
        if not isinstance(step.get("input_template"), dict):
            problems.append(f"{SEED}: gtm.loop step {index + 1} must carry an input_template")
        if not isinstance(step.get("acceptance_criteria"), list) or not step.get("acceptance_criteria"):
            problems.append(
                f"{SEED}: gtm.loop step {index + 1} must carry acceptance_criteria"
            )
        if not isinstance(step.get("outputs"), list) or not step.get("outputs"):
            problems.append(f"{SEED}: gtm.loop step {index + 1} must name its outputs")
    if "sales" in stages:
        problems.append(f"{SEED}: gtm.loop template must not carry a sales stage (ruling 26)")
    return problems


def common_problems(t):
    problems = []
    missing = [rel for rel, text in t.items() if text is None or not text.strip()]
    if missing:
        return [f"{rel}: missing or empty local build-out file" for rel in missing]

    migration = t[MIGRATION]
    store = t[STORE]
    actions = t[ACTIONS]
    tests = t[TESTS]
    doc = t[DOC]
    seed = t[SEED]

    # ── migration ─────────────────────────────────────────────────────────────────────
    if "Expand-only" not in migration or "Forward only" not in migration:
        problems.append(f"{MIGRATION}: must state expand-only and forward-only")
    for table in TABLES:
        if f"CREATE TABLE {table} (" not in migration:
            problems.append(f"{MIGRATION}: CREATE TABLE {table} is missing")
        if f"ALTER TABLE {table} ENABLE ROW LEVEL SECURITY;" not in migration:
            problems.append(f"{MIGRATION}: {table} lacks ENABLE ROW LEVEL SECURITY")
        if f"ALTER TABLE {table} FORCE ROW LEVEL SECURITY;" not in migration:
            problems.append(f"{MIGRATION}: {table} lacks FORCE ROW LEVEL SECURITY")
        if f"CREATE POLICY tenant_isolation ON {table} FOR ALL" not in migration:
            problems.append(f"{MIGRATION}: {table} lacks tenant_isolation policy")
    if migration.count("USING (tenant_id = app_current_tenant())") < len(TABLES):
        problems.append(f"{MIGRATION}: every policy must scope USING on app_current_tenant()")
    if migration.count("WITH CHECK (tenant_id = app_current_tenant())") < len(TABLES):
        problems.append(f"{MIGRATION}: every policy must scope WITH CHECK on app_current_tenant()")
    if "tenant_id        uuid NOT NULL DEFAULT app_current_tenant()" not in migration:
        problems.append(f"{MIGRATION}: tenant_id default app_current_tenant() is missing")
    if "CHECK (procedure_key = 'gtm.loop')" not in migration:
        problems.append(f"{MIGRATION}: gtm_run.procedure_key must be canonical 'gtm.loop'")
    if (
        "FOREIGN KEY (tenant_id, cadence_id)" not in migration
        or "REFERENCES gtm_cadence (tenant_id, id)" not in migration
    ):
        problems.append(f"{MIGRATION}: gtm_run.cadence_id must use the tenant-composite FK")
    if (
        "FOREIGN KEY (tenant_id, run_id)" not in migration
        or "REFERENCES run (tenant_id, id)" not in migration
    ):
        problems.append(f"{MIGRATION}: gtm_run.run_id must use the tenant-composite FK")
    if "FOREIGN KEY (cadence_id)" in migration or "FOREIGN KEY (run_id)" in migration:
        problems.append(f"{MIGRATION}: single-column cadence/run FK must not remain")
    if "ON gtm_measurement (tenant_id, action_invocation_id)" not in migration:
        problems.append(
            f"{MIGRATION}: uq_gtm_measurement_invocation must be (tenant_id, action_invocation_id)"
        )
    stage_block = re.search(
        r"current_stage.*?CHECK \(current_stage IN \((.*?)\)\)", migration, re.S
    )
    if not stage_block:
        problems.append(f"{MIGRATION}: current_stage CHECK is missing")
    elif "'sales'" in stage_block.group(1):
        problems.append(f"{MIGRATION}: a sales stage must not exist (ruling 26)")
    step_stage = re.search(
        r"gtm_run_step[\s\S]*?stage\s+text NOT NULL\s+CHECK \(stage IN \((.*?)\)\)",
        migration,
        re.S,
    )
    if not step_stage:
        problems.append(f"{MIGRATION}: gtm_run_step stage CHECK is missing")
    elif "'sales'" in step_stage.group(1):
        problems.append(f"{MIGRATION}: gtm_run_step must not allow a sales stage")

    # ── store ─────────────────────────────────────────────────────────────────────────
    for function in STORE_FUNCTIONS:
        if f"pub async fn {function}" not in store:
            problems.append(f"{STORE}: pub async fn {function} is missing")
    if "tenant.as_uuid()" not in store:
        problems.append(f"{STORE}: store must bind tenant_id explicitly")
    for table in TABLES:
        if f"FROM {table}" not in store and f"INTO {table}" not in store and f"UPDATE {table}" not in store:
            problems.append(f"{STORE}: no statement touches {table}")

    # ── actions ───────────────────────────────────────────────────────────────────────
    for name in EXPECTED_ACTIONS:
        if f'name = "{name}"' not in actions:
            problems.append(f"{ACTIONS}: action {name} is missing")
    if actions.count("#[crate::action(") < len(EXPECTED_ACTIONS):
        problems.append(f"{ACTIONS}: fewer action declarations than expected")
    if 'kind = "internal"' not in actions:
        problems.append(f"{ACTIONS}: actions must be internal")
    for literal in FORBIDDEN_ACTION_LITERALS:
        if literal in actions:
            problems.append(f"{ACTIONS}: forbidden approval/sales literal {literal!r}")
    if 'GTM_LOOP_PROCEDURE_KEY: &str = "gtm.loop"' not in actions:
        problems.append(f"{ACTIONS}: the one canonical GTM_LOOP_PROCEDURE_KEY = 'gtm.loop' is missing")
    if "stage_accepts_action" not in actions:
        problems.append(f"{ACTIONS}: stage_accepts_action is missing")
    stages_block = re.search(r"GTM_STAGES: \[&str; \d+\] = \[(.*?)\];", actions, re.S)
    if not stages_block:
        problems.append(f"{ACTIONS}: GTM_STAGES is missing")
    else:
        stages = stages_block.group(1)
        for stage in ("strategy", "research", "content_plan", "placement", "demand", "handover", "diagnostics"):
            if f'"{stage}"' not in stages:
                problems.append(f"{ACTIONS}: GTM_STAGES lacks {stage}")
        if '"sales"' in stages:
            problems.append(f"{ACTIONS}: GTM_STAGES must not contain a sales stage")

    # ── tests ─────────────────────────────────────────────────────────────────────────
    for index in range(1, 9):
        tag = f"@verify=WVE.7.{index}"
        if tag not in tests:
            problems.append(f"{TESTS}: missing {tag}")
    for needle in (
        "gtm_loop_closes_strategy_to_measurement",
        "gtm_campaign_requires_approved_strategy_and_published_coa",
        "gtm_handover_stops_at_manual_sales",
        "tenant_a_first_and_client_tenant_reuses_procedure",
        "gtm_engine_has_no_python_marketing_port_dependency",
        "gtm_fails_closed_and_never_self_approves",
        "gtm_cadence_and_step_are_governed",
        "gtm_measurement_requires_analyse_invocation_provenance",
    ):
        if needle not in tests:
            problems.append(f"{TESTS}: test {needle} is missing")
    for needle in ("lead_handover", "sales_transition", "trace_link", "action_invocation"):
        if needle not in tests:
            problems.append(f"{TESTS}: tests do not cover {needle!r}")
    for needle in (
        "gtm_loop_procedure_template_is_seeded_in_the_content_seed",
        "seeded_gtm_loop_template_publishes_for_a_tenant",
    ):
        if needle not in tests:
            problems.append(f"{TESTS}: test {needle} is missing")

    # ── seeded canonical procedure template ─────────────────────────────────────────────
    problems.extend(seed_template_problems(seed))

    # ── doc ───────────────────────────────────────────────────────────────────────────
    for rel in (MIGRATION, STORE, ACTIONS, TESTS, HARNESS, SEED):
        if rel not in doc:
            problems.append(f"{DOC}: local build-out does not name {rel}")
    if "live-pending" not in doc:
        problems.append(f"{DOC}: live-pending status must remain")
    if "live_status: live-pending" not in doc:
        problems.append(f"{DOC}: frontmatter live_status must remain live-pending")
    if "merged in pr #3449" not in doc.lower() or "deployed 2026-12-25" not in doc.lower():
        problems.append(f"{DOC}: PR #3449 merge/deploy status must be recorded")
    if "seed/output-standard.json" not in doc:
        problems.append(f"{DOC}: seed/output-standard.json category gap must be recorded")
    for token in ("go-to-market", "BMC", "operating-model"):
        if token not in doc:
            problems.append(f"{DOC}: output-standard gap must name {token}")
    if "pending" not in doc.lower():
        problems.append(f"{DOC}: pending owner/peer coordination must be recorded")
    for token in ("As a ", "I want", "so that", "INVEST", "Definition of Done"):
        if token not in doc:
            problems.append(f"{DOC}: BDD delivery item lacks {token!r}")
    for index in range(1, 9):
        if f"@verify=WVE.7.{index}" not in doc:
            problems.append(f"{DOC}: acceptance section lacks @verify=WVE.7.{index}")
    for pattern in DOC_FORBIDDEN_LIVE:
        if pattern.search(doc):
            problems.append(f"{DOC}: forbidden live claim ({pattern.pattern})")
    return problems


def scenario_problems(tag, t):
    problems = common_problems(t)
    if t[MIGRATION] is None or t[ACTIONS] is None or t[TESTS] is None or t[DOC] is None:
        return problems
    migration = t[MIGRATION]
    actions = t[ACTIONS]
    tests = t[TESTS]
    doc = t[DOC]

    if tag == "WVE.7.1":
        for needle in ("gtm.run_start", "gtm.run_step", "gtm.run_complete", "gtm.measurement_record"):
            if needle not in actions:
                problems.append(f"{ACTIONS}: WVE.7.1 needs {needle}")
        for table in ("gtm_run", "gtm_run_step", "gtm_measurement"):
            if f"CREATE TABLE {table}" not in migration:
                problems.append(f"{MIGRATION}: WVE.7.1 needs {table}")
        if "action_invocation" not in actions:
            problems.append(f"{ACTIONS}: run_step must require an action_invocation row")
        if "diagnostics measurement" not in doc:
            problems.append(f"{DOC}: WVE.7.1 must record the publish -> proof diagnostics measurement")
        if "gtm_loop_closes_strategy_to_measurement" not in tests:
            problems.append(f"{TESTS}: WVE.7.1 test is missing")
    elif tag == "WVE.7.2":
        for needle in (
            "strategy_set_unapproved",
            "published_model_element_revision_tx",
            "insert_trace_link_tx",
            'from_type: "campaign"',
            'to_type: "model_element"',
            'kind: "realises"',
        ):
            if needle not in actions:
                problems.append(f"{ACTIONS}: WVE.7.2 needs {needle!r}")
        if "realises" not in doc:
            problems.append(f"{DOC}: WVE.7.2 must record the realises trace link")
    elif tag == "WVE.7.3":
        for forbidden in ("sales.advance", "sales.approve"):
            if forbidden in actions:
                problems.append(f"{ACTIONS}: WVE.7.3 forbids {forbidden}")
        if '"handover" => action == "lead.handover"' not in actions:
            problems.append(f"{ACTIONS}: the handover stage must accept only lead.handover")
        if "ruling 26" not in doc:
            problems.append(f"{DOC}: WVE.7.3 must state the ruling 26 boundary")
        if "sales_transition" not in tests:
            problems.append(f"{TESTS}: WVE.7.3 must assert no sales_transition")
    elif tag == "WVE.7.4":
        if 'GTM_LOOP_PROCEDURE_KEY: &str = "gtm.loop"' not in actions:
            problems.append(f"{ACTIONS}: the canonical procedure key must be gtm.loop")
        if "GTM_LOOP_PROCEDURE_KEY" not in actions.split("store::procedure::published_by_key_tx", 1)[-1][:400]:
            problems.append(f"{ACTIONS}: run_start must resolve the canonical GTM_LOOP_PROCEDURE_KEY")
        if "CHECK (procedure_key = 'gtm.loop')" not in migration:
            problems.append(f"{MIGRATION}: gtm_run procedure_key must be CHECKed canonical")
        if "per-tenant fork" not in doc and "per-tenant forked" not in doc:
            problems.append(f"{DOC}: WVE.7.4 must record no per-tenant forked procedure")
        if "seed/content-produce-procedures.json" not in doc:
            problems.append(f"{DOC}: WVE.7.4 must record the seeded canonical gtm.loop template")
        if "gtm_loop_procedure_template_is_seeded_in_the_content_seed" not in tests:
            problems.append(f"{TESTS}: WVE.7.4 must assert the seeded gtm.loop template")
    elif tag == "WVE.7.5":
        lower = actions.lower()
        for forbidden in ("python", "merqi_site", "archived_python", "growth_application"):
            if forbidden in lower:
                problems.append(f"{ACTIONS}: WVE.7.5 forbids {forbidden}")
        for needle in ("research.", "webscraper.", "strategy.set_get", "strategy.claim_use"):
            if needle not in actions:
                problems.append(f"{ACTIONS}: WVE.7.5 must rebuild {needle} on conveyor actions")
        if "not ported" not in doc.lower():
            problems.append(f"{DOC}: WVE.7.5 must record nothing ported")
    elif tag == "WVE.7.6":
        for needle in ("unanchored", "anchor_mismatch", "strategy_set_unapproved"):
            if needle not in actions:
                problems.append(f"{ACTIONS}: WVE.7.6 needs {needle!r}")
        for forbidden in ("approvals.decide", "INSERT INTO approval", "approval_decision"):
            if forbidden in actions:
                problems.append(f"{ACTIONS}: WVE.7.6 forbids self-approval literal {forbidden!r}")
        plan_block = actions.split("async fn gtm_plan_create", 1)[-1].split(
            "async fn gtm_plan_get", 1
        )[0]
        if ".approved()" not in plan_block:
            problems.append(
                f"{ACTIONS}: gtm.plan_create must refuse an unapproved strategy set"
            )
        if "self-approval" not in doc.lower():
            problems.append(f"{DOC}: WVE.7.6 must record no self-approval")
    elif tag == "WVE.7.7":
        for needle in (
            "Cron::parse",
            "next_after",
            "published_by_key_tx",
            "action_invocation_failed",
            "stage_action_mismatch",
            "stage_out_of_order",
            "gtm_step_exists",
        ):
            if needle not in actions:
                problems.append(f"{ACTIONS}: WVE.7.7 needs {needle!r}")
        if "cadence" not in doc.lower():
            problems.append(f"{DOC}: WVE.7.7 must record the engine cadence")
    elif tag == "WVE.7.8":
        for needle in (
            "measurement_not_diagnostics",
            'starts_with("analyse.")',
            "insert_measurement_tx",
            "invocation.input_hash",
            "gtm_measurement_exists",
        ):
            if needle not in actions:
                problems.append(f"{ACTIONS}: WVE.7.8 needs {needle!r}")
    return problems


def insert_into(text, anchor, insertion):
    if anchor not in text:
        return text + "\n" + insertion
    return text.replace(anchor, insertion + "\n" + anchor, 1)


def fixture_mutations(tag):
    """(name, mutator, expected lower-case problem substring)."""
    def drop_action(text, needle):
        return text.replace(needle, "REMOVED", 1)

    def append_action(text, insertion):
        return text + "\n" + insertion

    if tag == "WVE.7.1":
        return [
            (
                "missing measurement table",
                lambda t: t.__setitem__(
                    MIGRATION,
                    t[MIGRATION].replace("CREATE TABLE gtm_measurement (", "CREATE TABLE gtm_note (", 1),
                ),
                "create table gtm_measurement",
            ),
            (
                "missing run_complete action",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace('name = "gtm.run_complete"', 'name = "gtm.run_done"', 1),
                ),
                "gtm.run_complete",
            ),
        ]
    if tag == "WVE.7.2":
        return [
            (
                "missing published COA check",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace("published_model_element_revision_tx", "removed_coa_check"),
                ),
                "published_model_element_revision_tx",
            ),
            (
                "missing realises trace link",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace('kind: "realises"', 'kind: "traces"', 1),
                ),
                "realises",
            ),
        ]
    if tag == "WVE.7.3":
        return [
            (
                "injected sales action",
                lambda t: t.__setitem__(
                    ACTIONS,
                    append_action(t[ACTIONS], "const _FORBIDDEN_SALES: &str = \"sales.advance\";"),
                ),
                "sales.advance",
            ),
            (
                "dropped sales_transition assertion",
                lambda t: t.__setitem__(
                    TESTS,
                    t[TESTS].replace("sales_transition", "pipeline_table"),
                ),
                "sales_transition",
            ),
        ]
    if tag == "WVE.7.4":
        return [
            (
                "mutated canonical procedure key",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace(
                        'GTM_LOOP_PROCEDURE_KEY: &str = "gtm.loop"',
                        'GTM_LOOP_PROCEDURE_KEY: &str = "gtm.loop.client"',
                        1,
                    ),
                ),
                "gtm.loop",
            ),
            (
                "mutated db canonical check",
                lambda t: t.__setitem__(
                    MIGRATION,
                    t[MIGRATION].replace(
                        "CHECK (procedure_key = 'gtm.loop')",
                        "CHECK (procedure_key <> '')",
                        1,
                    ),
                ),
                "procedure_key",
            ),
            (
                "mutated seeded gtm.loop template key",
                lambda t: t.__setitem__(
                    SEED,
                    t[SEED].replace(
                        '"key": "gtm.loop"',
                        '"key": "gtm.loop.client"',
                        1,
                    ),
                ),
                "gtm.loop procedure template",
            ),
            (
                "seeded gtm.loop step action not accepted by stage",
                lambda t: t.__setitem__(
                    SEED,
                    t[SEED].replace(
                        '"action": "lead.handover",\n          "stage": "handover"',
                        '"action": "sales.advance",\n          "stage": "handover"',
                        1,
                    ),
                ),
                "not accepted by stage",
            ),
        ]
    if tag == "WVE.7.5":
        return [
            (
                "injected python reference",
                lambda t: t.__setitem__(
                    ACTIONS,
                    append_action(t[ACTIONS], "// legacy python growth port"),
                ),
                "python",
            ),
            (
                "dropped research action token",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace('action.starts_with("research.")', "false", 1),
                ),
                "research.",
            ),
        ]
    if tag == "WVE.7.6":
        return [
            (
                "injected self-approval",
                lambda t: t.__setitem__(
                    ACTIONS,
                    append_action(t[ACTIONS], "const _SELF_APPROVAL: &str = \"approvals.decide\";"),
                ),
                "approvals.decide",
            ),
            (
                "dropped unanchored refusal",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace('"unanchored"', '"other"'),
                ),
                "unanchored",
            ),
            (
                "dropped plan_create approval check",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace("if !set.approved() {", "if false {", 1),
                ),
                "plan_create must refuse an unapproved strategy set",
            ),
        ]
    if tag == "WVE.7.7":
        return [
            (
                "dropped cron parser",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace("Cron::parse", "parse_cron_elsewhere"),
                ),
                "cron::parse",
            ),
            (
                "dropped stage_out_of_order",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace("stage_out_of_order", "order_problem"),
                ),
                "stage_out_of_order",
            ),
        ]
    if tag == "WVE.7.8":
        return [
            (
                "dropped measurement_not_diagnostics",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace("measurement_not_diagnostics", "measurement_bad"),
                ),
                "measurement_not_diagnostics",
            ),
            (
                "dropped analyse guard",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace('starts_with("analyse.")', 'starts_with("other.")'),
                ),
                'starts_with("analyse.")',
            ),
            (
                "dropped measurement_list action",
                lambda t: t.__setitem__(
                    ACTIONS,
                    t[ACTIONS].replace(
                        'name = "gtm.measurement_list"',
                        'name = "gtm.measurement_note"',
                        1,
                    ),
                ),
                "gtm.measurement_list",
            ),
            (
                "dropped measurement getter",
                lambda t: t.__setitem__(
                    STORE,
                    t[STORE].replace(
                        "pub async fn get_measurement_tx",
                        "pub async fn get_measurement_old",
                        1,
                    ),
                ),
                "get_measurement_tx",
            ),
        ]
    return []


def main():
    texts = load()
    base = scenario_problems(TAG, texts)
    if base:
        for problem in base:
            print(f"FAIL: {TAG} {problem}")
        return 1
    baseline = "\n".join(base).lower()
    refused = 0
    errors = []
    for name, mutate, expected in fixture_mutations(TAG):
        mutated = copy.deepcopy(texts)
        mutate(mutated)
        problems = scenario_problems(TAG, mutated)
        joined = "\n".join(problems)
        if not problems:
            errors.append(f"negative fixture accepted: {name}")
            continue
        new = joined.lower()
        if expected.lower() not in new:
            errors.append(
                f"negative fixture {name!r} failed for the wrong reason (expected {expected!r}, got: {joined[:200]})"
            )
            continue
        if new == baseline:
            errors.append(f"negative fixture {name!r} added no new problem")
            continue
        refused += 1
    if errors:
        for error in errors:
            print(f"FAIL: {TAG} {error}")
        return 1
    print(
        f"ok: {TAG} GTM engine local build-out (migration 0249, store/action modules, "
        f"source-complete tests, doc BDD item, live-pending, PR #3449 merge/deploy); "
        f"{refused} negative fixtures refused"
    )
    return 0


sys.exit(main())
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WVE.7.1 | WVE.7.2 | WVE.7.3 | WVE.7.4 | WVE.7.5 | WVE.7.6 | WVE.7.7 | WVE.7.8)
    run_check "$scenario"
    ;;
  WVE.7 | "")
    run_check WVE.7.1
    run_check WVE.7.2
    run_check WVE.7.3
    run_check WVE.7.4
    run_check WVE.7.5
    run_check WVE.7.6
    run_check WVE.7.7
    run_check WVE.7.8
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_wave_e_gtm.sh [WVE.7.1|...|WVE.7.8|WVE.7]" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_wave_e_gtm: FAIL" >&2
  exit 1
fi
