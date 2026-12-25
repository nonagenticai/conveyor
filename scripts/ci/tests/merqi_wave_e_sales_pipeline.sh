#!/usr/bin/env bash
# Wave E WP-E1 — M3 sales pipeline local build-out (ruling 26 lifted 2026-12-22, local only).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.1
#   ...
#   bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.9
#   bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh        # runs every scenario
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WVE.2.<n> ...` / `FAIL: WVE.2.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2.
#
# @verify=WVE.2.1 the qualified lead -> typed opportunity path is locally built: migration 0247
#                 creates opportunity/company/contact with RLS, the action module declares
#                 opportunity.create/company.create/contact.create and the existing sales.advance
#                 /sales.approve remain; tests/sales_pipeline.rs covers WVE.2.1; doc scenario.
# @verify=WVE.2.2 opportunity.step_document stores a governed versioned document and opens an
#                 approval gate (insert_approval_tx; approvals.decide is the gate), and
#                 opportunity.advance refuses until the approval row is approved; sales_step
#                 carries document_id + approval_id; tests cover WVE.2.2.
# @verify=WVE.2.3 opportunity.paid_step checks the tenant licence (licence_get) BEFORE writing
#                 usage (record_usage_tx, kind sales_paid_step widened on usage_event); tests
#                 cover WVE.2.3.
# @verify=WVE.2.4 sales work rides the existing destinations: the destinations acceptance
#                 document exists, the action source adds no router/route, the doc records no
#                 new walk room; tests cover WVE.2.4.
# @verify=WVE.2.5 the G5 typed contact<->company card link: contact_company_link with the
#                 not-self CHECK, unique key and primary index; contact.link_company verifies the
#                 crm_contact/crm_company card types; contact.links reads back; tests cover
#                 WVE.2.5.
# @verify=WVE.2.6 the M3 procedure set (demo, pricing, proposal, contract, onboarding) is declared
#                 in the store with document/approval/paid flags, seeded as the `sales.m3` content
#                 procedure template bound to M3_PROCEDURE_KEY, and exposed by pipeline.create and
#                 pipeline.get; tests cover WVE.2.6.
# @verify=WVE.2.7 deal.open/deal.close/deal.get over the deal table, with the won close gated on
#                 the approved contract step; tests cover WVE.2.7.
# @verify=WVE.2.8 tenant scoping: every table has ENABLE + FORCE RLS with tenant_isolation, the
#                 store binds tenant.as_uuid(), the actions declare tenancy = "tenant", and the
#                 test covers cross-tenant not-found.
# @verify=WVE.2.9 the local implementation record and BDD delivery item (story, Gherkin @verify,
#                 INVEST DoR, per-scenario DoD) are present and every live clause stays
#                 live-pending; negative fixtures (live_status done, forged claimed: true,
#                 dropped scenario, dropped RLS policy, dropped action, removed licence gate,
#                 invented action token, dropped M3 seed template, mismatched seed key, reordered
#                 seed stages, unknown seed action, dropped template binding) are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"

run_check() {
  local tag="$1"
  if ! python3 -I - "$ROOT" "$tag" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

DOC_REL = "docs/plans/merqi/wave-e/sales-pipeline.md"
MIG_REL = "migrations/0247_sales_pipeline.sql"
STORE_REL = "crates/store/src/sales_pipeline.rs"
ACTIONS_REL = "crates/actions/src/sales_pipeline.rs"
TESTS_REL = "crates/actions/tests/sales_pipeline.rs"
SALES_REL = "crates/actions/src/sales.rs"
DEST_REL = "docs/plans/merqi/M3/acceptance/destinations.md"
ACTIONS_JSON = "docs/design/data/actions.json"
HARNESS_REL = "scripts/ci/tests/merqi_wave_e_sales_pipeline.sh"
SEED_REL = "seed/content-produce-procedures.json"

TABLES = [
    "sales_pipeline",
    "company",
    "contact",
    "contact_company_link",
    "opportunity",
    "deal",
    "sales_step",
]

ACTIONS = [
    "pipeline.create",
    "pipeline.get",
    "pipeline.list",
    "company.create",
    "company.get",
    "company.list",
    "contact.create",
    "contact.get",
    "contact.list",
    "contact.link_company",
    "contact.link_lead",
    "contact.lead_links",
    "contact.links",
    "opportunity.create",
    "opportunity.get",
    "opportunity.list",
    "opportunity.advance",
    "opportunity.step_document",
    "opportunity.paid_step",
    "deal.open",
    "deal.close",
    "deal.get",
    "deal.list",
]

SCENARIO_IDS = [f"WVE.2.{n}" for n in range(1, 10)]

FORBIDDEN_LIVE = [
    (re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
     "live status claimed done"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "live claimed true"),
    (re.compile(r"(?i)\bwave e\b[^.\n]{0,40}\b(?:is|was)\s+(?:done|complete|completed)\b"),
     "wave E claimed done"),
    (re.compile(r"(?i)\bno live-pending\b"), "live-pending dropped"),
    (re.compile(r"(?i)\bstatus\s*[:=]\s*`?(?:done|complete|completed|shipped|delivered)\b"),
     "status claimed done"),
]

ACTION_RE = re.compile(r"^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$")

def fail_and_exit(messages):
    for message in messages:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)

def read_file(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""

def load_actions_json(errors):
    raw = read_file(ACTIONS_JSON, errors)
    if not raw:
        return set()
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as exc:
        errors.append(f"{ACTIONS_JSON} is not valid JSON: {exc}")
        return set()
    entries = data.get("actions") if isinstance(data, dict) else data
    names = set()
    for entry in entries if isinstance(entries, list) else []:
        name = entry.get("name") if isinstance(entry, dict) else entry
        if isinstance(name, str):
            names.add(name)
    if not names:
        errors.append(f"{ACTIONS_JSON} names no actions")
    return names

def split_sections(text):
    sections = {}
    current = None
    buf = []
    for line in text.splitlines():
        if line.startswith("## "):
            if current is not None:
                sections[current] = "\n".join(buf)
            current = line.strip()
            buf = []
        elif current is not None:
            buf.append(line)
    if current is not None:
        sections[current] = "\n".join(buf)
    return sections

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

def check_gherkin(rel, section, problems, require_ids):
    blocks = re.findall(r"```gherkin\s*\n(.*?)```", section, re.S)
    if not blocks:
        problems.append(f"{rel}: no gherkin block in '## Acceptance criteria'")
        return
    seen = []
    for block in blocks:
        lines = block.splitlines()
        for idx, line in enumerate(lines):
            m = re.match(r"^\s*Scenario(?:\s+Outline)?:\s*(.+?)\s*$", line)
            if not m:
                continue
            name = m.group(1)
            prev = ""
            for back in range(idx - 1, -1, -1):
                if lines[back].strip():
                    prev = lines[back].strip()
                    break
            tag_m = re.match(r"^@verify=(WVE\.2\.[0-9]+)$", prev)
            if not tag_m:
                problems.append(f"{rel}: Scenario {name!r} has no @verify=WVE.2.<n> tag")
                continue
            tag = tag_m.group(1)
            seen.append(tag)
            body_lines = []
            for nxt in range(idx + 1, len(lines)):
                if re.match(r"^\s*(?:@verify=|Scenario(?:\s+Outline)?:)", lines[nxt]):
                    break
                body_lines.append(lines[nxt])
            body = "\n".join(body_lines)
            for keyword in ("Given", "When", "Then"):
                if not re.search(rf"(?im)^\s*{keyword}\b", body):
                    problems.append(f"{rel}: Scenario {name!r} is missing a {keyword} step")
    for needed in require_ids:
        if needed not in seen:
            problems.append(f"{rel}: missing @verify scenario {needed}")
    if len(seen) != len(set(seen)):
        problems.append(f"{rel}: duplicate @verify ids")

def doc_problems(text, actions=None):
    rel = DOC_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    fm = frontmatter(text)
    if fm is None:
        problems.append(f"{rel}: missing frontmatter")
    else:
        expected = {
            "document": "merqi/wave-e/sales-pipeline",
            "status": "draft",
            "owner": "solution-architect",
            "reviewer": "SRO",
            "review_date": "2027-01-15",
            "live_status": "live-pending",
        }
        for key, value in expected.items():
            if fm.get(key) != value:
                problems.append(f"{rel}: frontmatter {key} must be {value!r} (got {fm.get(key)!r})")
    sections = split_sections(text)
    required = [
        "## Ruling 26 status",
        "## What exists at HEAD",
        "## What is absent or designed",
        "## Local definition",
        "## Acceptance criteria",
        "## Dependencies and blockers",
        "## Live-pending",
        "## Non-claims",
        "## Local implementation status",
        "## Delivery item (BDD)",
    ]
    for heading in required:
        if heading not in sections or not sections[heading].strip():
            problems.append(f"{rel}: missing or empty section {heading!r}")
    ruling = " ".join(sections.get("## Ruling 26 status", "").lower().split())
    for token in ("2026-12-22", "ruling 26", "local", "no live writes", "live-pending"):
        if token not in ruling:
            problems.append(f"{rel}: '## Ruling 26 status' missing {token!r}")
    check_gherkin(rel, sections.get("## Acceptance criteria", ""), problems, SCENARIO_IDS)
    acceptance = sections.get("## Acceptance criteria", "")
    if "scripts/ci/tests/merqi_wave_e_definitions.sh" not in acceptance:
        problems.append(f"{rel}: acceptance block does not name the Wave E definitions harness")
    if "scripts/ci/tests/merqi_wave_e_sales_pipeline.sh" not in acceptance:
        problems.append(f"{rel}: acceptance block does not name the sales pipeline harness")
    deps = " ".join(sections.get("## Dependencies and blockers", "").lower().split())
    for token in ("M2", "M5A", "ruling 26", "M3", "sales.advance", "sales.approve", "#3164", "#3337"):
        if token.lower() not in deps:
            problems.append(f"{rel}: '## Dependencies and blockers' missing {token!r}")
    live = " ".join(sections.get("## Live-pending", "").lower().split())
    if "live-pending" not in live:
        problems.append(f"{rel}: '## Live-pending' does not state live-pending")
    if "no live state claimed" not in live:
        problems.append(f"{rel}: '## Live-pending' does not state no live state claimed")
    nonclaims = sections.get("## Non-claims", "")
    bullets = [ln for ln in nonclaims.splitlines() if ln.strip().startswith("- ")]
    if len(bullets) < 2:
        problems.append(f"{rel}: '## Non-claims' needs at least two explicit non-claims")
    nonclaims_flat = " ".join(nonclaims.lower().split())
    if "not shipped" not in nonclaims_flat and "and not live" not in nonclaims_flat:
        problems.append(f"{rel}: '## Non-claims' must state the pipeline is not live/shipped")
    if "merged in PR #3449" not in nonclaims_flat and "shipped in `b9b96f9849`" not in nonclaims_flat:
        problems.append(f"{rel}: '## Non-claims' must state the PR #3449 merge/deploy state")
    if "deployed 2026-12-25" not in nonclaims_flat:
        problems.append(f"{rel}: '## Non-claims' must state the 2026-12-25 deployment")
    impl = sections.get("## Local implementation status", "")
    for token in (
        MIG_REL,
        STORE_REL,
        ACTIONS_REL,
        TESTS_REL,
        HARNESS_REL,
        "0247",
        "pending",
        "sales.m3",
        "sales_paid_step",
        "G5",
    ):
        if token not in impl:
            problems.append(f"{rel}: '## Local implementation status' missing {token!r}")
    delivery = sections.get("## Delivery item (BDD)", "")
    for token in ("As a ", "INVEST", "Definition of Done", "WVE.2.1", "WVE.2.9"):
        if token not in delivery:
            problems.append(f"{rel}: '## Delivery item (BDD)' missing {token!r}")
    # What exists at HEAD must not name an unregistered action in backticks.
    exists = sections.get("## What exists at HEAD", "")
    if actions is not None:
        for raw in re.findall(r"`([^`\n]+)`", exists):
            token = raw.strip().rstrip(".,;:)")
            if token.startswith(("docs/", "crates/", "apps/", "migrations/", "scripts/", "seed/", "acceptance/")):
                base = token.split("::", 1)[0]
                base = re.sub(r":\d+(?:-\d+)?$", "", base)
                if base and not (ROOT / base).exists():
                    problems.append(f"{rel}: cited path does not exist: {base}")
            elif ACTION_RE.match(token) and token not in actions:
                problems.append(f"{rel}: action token {token!r} is not in {ACTIONS_JSON} (invented shipped capability)")
    for pattern, label in FORBIDDEN_LIVE:
        if pattern.search(text):
            problems.append(f"{rel}: forbidden live claim ({label})")
    return problems

def migration_problems(text):
    rel = MIG_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    for table in TABLES:
        if not re.search(rf"CREATE TABLE\s+{re.escape(table)}\s*\(", text):
            problems.append(f"{rel}: missing CREATE TABLE {table}")
        if f"ALTER TABLE {table} ENABLE ROW LEVEL SECURITY;" not in text:
            problems.append(f"{rel}: {table} lacks ENABLE ROW LEVEL SECURITY")
        if f"ALTER TABLE {table} FORCE ROW LEVEL SECURITY;" not in text:
            problems.append(f"{rel}: {table} lacks FORCE ROW LEVEL SECURITY")
        if f"CREATE POLICY tenant_isolation ON {table} FOR ALL" not in text:
            problems.append(f"{rel}: {table} lacks the tenant_isolation policy")
    for needle in (
        "CHECK (contact_card_id <> company_card_id)",
        "UNIQUE (tenant_id, contact_card_id, company_card_id)",
        "CREATE UNIQUE INDEX contact_company_link_primary_key",
        "contact_company_link",
        "stage IN ('demo', 'pricing', 'proposal', 'contract', 'onboarding')",
        "document_id   uuid",
        "approval_id   uuid",
        "usage_subject text",
        "paid          boolean NOT NULL DEFAULT false",
        "ALTER TABLE usage_event DROP CONSTRAINT IF EXISTS usage_event_kind_check;",
        "CHECK (kind IN ('tool_call', 'turn', 'email_send', 'sales_paid_step'))",
        "REFERENCES tenant (id) ON DELETE CASCADE",
    ):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    if len(re.findall(r"FOREIGN KEY", text)) < 15:
        problems.append(f"{rel}: too few FOREIGN KEY constraints")
    if re.search(r"(?i)\bDROP\s+TABLE\b", text):
        problems.append(f"{rel}: forward-only migration must not DROP TABLE")
    if re.search(r"(?im)^\s*(GRANT|REVOKE)\b", text):
        problems.append(f"{rel}: migration must not GRANT/REVOKE (grants-runtime.sql does)")
    return problems

def store_problems(text):
    rel = STORE_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    for needle in (
        '#![forbid(unsafe_code)]',
        'M3_PROCEDURE_KEY: &str = "sales.m3"',
        'M3_STAGES: [&str; 5] = ["demo", "pricing", "proposal", "contract", "onboarding"]',
        'SALES_PAID_STEP_USAGE_KIND: &str = "sales_paid_step"',
        'COMPANY_CARD_TYPE_CODE: &str = "crm_company"',
        'CONTACT_CARD_TYPE_CODE: &str = "crm_contact"',
        "requires_document: true",
        "paid: true",
        "pub async fn insert_pipeline_tx",
        "pub async fn insert_company_tx",
        "pub async fn insert_contact_tx",
        "pub async fn insert_contact_company_link_tx",
        "pub async fn insert_opportunity_tx",
        "pub async fn insert_deal_tx",
        "pub async fn insert_sales_step_tx",
        "pub async fn update_opportunity_stage_tx",
        "pub async fn update_deal_closed_tx",
        "pub async fn get_contact_company_link_by_cards_tx",
        "pub async fn attach_step_document_tx",
        "pub async fn mark_step_paid_tx",
        "pub async fn list_pipelines_tx",
        "pub async fn list_companies_tx",
        "pub async fn list_contacts_tx",
        "pub async fn list_opportunities_tx",
        "pub async fn list_deals_tx",
    ):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    if text.count("tenant.as_uuid()") < 20:
        problems.append(f"{rel}: queries do not bind tenant.as_uuid() throughout")
    return problems

def action_problems(text):
    rel = ACTIONS_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    for action in ACTIONS:
        if f'name = "{action}"' not in text:
            problems.append(f"{rel}: missing action declaration {action}")
    decls = re.findall(r"#\[crate::action\((.*?)\)\]", text, re.S)
    if len(decls) != len(ACTIONS):
        problems.append(f"{rel}: expected {len(ACTIONS)} action declarations, found {len(decls)}")
    for block in decls:
        if 'kind = "internal"' not in block:
            problems.append(f"{rel}: an action declaration is not kind internal")
        if 'tenancy = "tenant"' not in block:
            problems.append(f"{rel}: an action declaration is not tenancy tenant")
    for needle in (
        "create_document_tx",
        "write_document_revision_tx",
        "insert_approval_tx",
        "emit_document_event",
        "get_approval_tx",
        '"approved"',
        "sales_self_approval",
        "card.job_binding_id",
        "sales_step_not_approved",
        "sales_step_document_missing",
        "sales_lead_not_handed_over",
        "contact_company_link_missing",
        "lead_link_missing",
        "contact.link_lead",
        "contact.lead_links",
        "sales_licence_refused",
        "403",
        "card_type_mismatch",
        "update_deal_closed_tx",
    ):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    if text.count("sales_self_approval") < 2:
        problems.append(
            f"{rel}: expected the bound-job self-approval check on step_document and deal.close"
        )
    licence = text.find("licence_get")
    usage = text.find("record_usage_tx")
    if licence < 0 or usage < 0:
        problems.append(f"{rel}: missing the licence gate or usage write")
    elif licence > usage:
        problems.append(f"{rel}: licence gate must run before record_usage_tx")
    if "Router::new" in text or ".route(" in text:
        problems.append(f"{rel}: the action module must not add a route")
    return problems

def test_problems(text):
    rel = TESTS_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    for n in range(1, 9):
        sid = f"WVE.2.{n}"
        if f"@verify={sid}" not in text:
            problems.append(f"{rel}: missing @verify={sid}")
        if f"fn wve_2_{n}_" not in text:
            problems.append(f"{rel}: missing test fn for {sid}")
    for needle in (
        "Runtime pending preflight",
        "running.invoke",
        "opportunity.create",
        "contact.link_company",
        "licence_required",
        "sales_licence_refused",
        "sales_self_approval",
        "sales_deal_not_ready",
        "sales_step_document_missing",
    ):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    return problems

def sales_problems(text):
    rel = SALES_REL
    problems = []
    for needle in ('name = "sales.advance"', 'name = "sales.approve"'):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    if "sales_procedure_missing" not in text or "sales_self_approval" not in text:
        problems.append(f"{rel}: missing fail-closed sales.guard codes")
    return problems

def seed_problems(text, store_text, actions):
    rel = SEED_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    try:
        document = json.loads(text)
    except json.JSONDecodeError as exc:
        return [f"{rel}: invalid JSON: {exc}"]
    constant = re.search(r'M3_PROCEDURE_KEY:\s*&str\s*=\s*"([^"]+)"', store_text or "")
    if not constant:
        return [f"{STORE_REL}: missing the M3_PROCEDURE_KEY constant"]
    key = constant.group(1)
    stages_match = re.search(
        r'M3_STAGES:\s*\[&str;\s*\d+\]\s*=\s*\[([^\]]*)\]', store_text or ""
    )
    if not stages_match:
        return [f"{STORE_REL}: missing the M3_STAGES constant"]
    stages = re.findall(r'"([^"]+)"', stages_match.group(1))
    if len(stages) != 5:
        problems.append(f"{STORE_REL}: M3_STAGES must list five stages, found {stages}")
    entries = []
    for section in ("stages", "procedures"):
        rows = document.get(section)
        if not isinstance(rows, list):
            problems.append(f"{rel}: {section} is not an array")
            continue
        for row in rows:
            if isinstance(row, dict) and row.get("key") == key:
                entries.append((section, row))
    if len(entries) != 1:
        problems.append(
            f"{rel}: expected exactly one M3 procedure template bound to "
            f"M3_PROCEDURE_KEY {key!r}, found {len(entries)}"
        )
        return problems
    section, row = entries[0]
    if section != "procedures":
        problems.append(f"{rel}: the M3 template {key!r} must live in the procedures array")
    for field in ("title", "description"):
        if not isinstance(row.get(field), str) or not row[field].strip():
            problems.append(f"{rel}: the M3 template {key!r} lacks a non-empty {field}")
    steps = row.get("steps")
    if not isinstance(steps, list) or not steps:
        problems.append(f"{rel}: the M3 template {key!r} has no steps")
        return problems
    if len(steps) != len(stages):
        problems.append(
            f"{rel}: the M3 template {key!r} has {len(steps)} steps for "
            f"{len(stages)} canonical stages"
        )
    actual_stages = [step.get("stage") for step in steps if isinstance(step, dict)]
    if actual_stages != stages:
        problems.append(
            f"{rel}: the M3 template stage order {actual_stages!r} does not match "
            f"M3_STAGES {stages!r}"
        )
    expected_actions = [
        "opportunity.paid_step",
        "pricing.quote_compute",
        "opportunity.step_document",
        "opportunity.step_document",
        "opportunity.advance",
    ]
    expected_templates = {2: "proposal.default", 3: "contract.default"}
    for index, step in enumerate(steps):
        if not isinstance(step, dict):
            problems.append(f"{rel}: M3 template step {index + 1} is not an object")
            continue
        action = step.get("action")
        if not isinstance(action, str) or not action:
            problems.append(f"{rel}: M3 template step {index + 1} names no action")
            continue
        if action not in actions:
            problems.append(
                f"{rel}: M3 template step {index + 1} action {action!r} is not in {ACTIONS_JSON}"
            )
        if index < len(expected_actions) and action != expected_actions[index]:
            problems.append(
                f"{rel}: M3 template step {index + 1} action {action!r} is not "
                f"{expected_actions[index]!r}"
            )
        if not isinstance(step.get("inspection"), dict):
            problems.append(f"{rel}: M3 template step {index + 1} lacks an inspection")
        if not isinstance(step.get("acceptance_criteria"), list) or not step["acceptance_criteria"]:
            problems.append(f"{rel}: M3 template step {index + 1} lacks acceptance criteria")
        if not isinstance(step.get("outputs"), list) or not step["outputs"]:
            problems.append(f"{rel}: M3 template step {index + 1} lacks outputs")
        template = step.get("input_template")
        if not isinstance(template, dict) or not template:
            problems.append(f"{rel}: M3 template step {index + 1} lacks an input template")
            continue
        if index == 0 and template.get("stage") != "demo":
            problems.append(f"{rel}: M3 template demo step must pin input stage 'demo'")
        if index in expected_templates:
            if template.get("template_key") != expected_templates[index]:
                problems.append(
                    f"{rel}: M3 template {stages[index]} step must bind template_key "
                    f"{expected_templates[index]!r}"
                )
            if template.get("template_version") != "current":
                problems.append(
                    f"{rel}: M3 template {stages[index]} step must bind template_version 'current'"
                )
            if template.get("stage") != stages[index]:
                problems.append(
                    f"{rel}: M3 template {stages[index]} step must pin input stage "
                    f"{stages[index]!r}"
                )
    return problems

def loaded():
    errors = []
    actions = load_actions_json(errors)
    texts = {
        DOC_REL: read_file(DOC_REL, errors),
        MIG_REL: read_file(MIG_REL, errors),
        STORE_REL: read_file(STORE_REL, errors),
        ACTIONS_REL: read_file(ACTIONS_REL, errors),
        TESTS_REL: read_file(TESTS_REL, errors),
        SALES_REL: read_file(SALES_REL, errors),
        SEED_REL: read_file(SEED_REL, errors),
    }
    return errors, actions, texts

def scenario_problems(tag, texts, actions):
    problems = []
    doc = texts[DOC_REL]
    mig = texts[MIG_REL]
    store = texts[STORE_REL]
    act = texts[ACTIONS_REL]
    tests = texts[TESTS_REL]
    seed = texts[SEED_REL]
    if tag == "WVE.2.1":
        problems += doc_problems(doc, actions)
        problems += migration_problems(mig)
        problems += action_problems(act)
        problems += store_problems(store)
        problems += test_problems(tests)
        problems += sales_problems(texts[SALES_REL])
        for needle in ("CREATE TABLE opportunity", "CREATE TABLE company", "CREATE TABLE contact"):
            if needle not in mig:
                problems.append(f"{MIG_REL}: missing {needle!r}")
        if "wve_2_1_missing_sales_procedure_fails_closed" not in tests:
            problems.append(f"{TESTS_REL}: missing the missing-procedure fail-closed test")
    elif tag == "WVE.2.2":
        problems += doc_problems(doc, actions)
        problems += action_problems(act)
        problems += migration_problems(mig)
        problems += test_problems(tests)
        if "opportunity.step_document" not in act or "opportunity.advance" not in act:
            problems.append(f"{ACTIONS_REL}: missing step_document/advance")
        if "wve_2_2_proposal_and_contract_documents_behind_approvals" not in tests:
            problems.append(f"{TESTS_REL}: missing the proposal/contract approval test")
        if "sales.proposal" not in act or "sales.contract" not in act:
            problems.append(f"{ACTIONS_REL}: missing the proposal/contract gate names")
    elif tag == "WVE.2.3":
        problems += doc_problems(doc, actions)
        problems += action_problems(act)
        problems += migration_problems(mig)
        problems += store_problems(store)
        problems += test_problems(tests)
        if "opportunity.paid_step" not in act:
            problems.append(f"{ACTIONS_REL}: missing opportunity.paid_step")
        if "sales_paid_step" not in mig:
            problems.append(f"{MIG_REL}: usage_event kind sales_paid_step is not widened")
        if "sales_licence_refused" not in act:
            problems.append(f"{ACTIONS_REL}: missing the licence refusal code")
        if "wve_2_3_paid_step_is_licence_gated_and_metered" not in tests:
            problems.append(f"{TESTS_REL}: missing the paid-step test")
    elif tag == "WVE.2.4":
        problems += doc_problems(doc, actions)
        problems += action_problems(act)
        problems += test_problems(tests)
        if not (ROOT / DEST_REL).is_file():
            problems.append(f"{DEST_REL}: missing destinations acceptance document")
        low = doc.lower()
        for needle in ("portfolio & plan", "no new walk room", "no new route"):
            if needle not in low:
                problems.append(f"{DOC_REL}: destinations reuse lacks {needle!r}")
        if "Router::new" in act or ".route(" in act:
            problems.append(f"{ACTIONS_REL}: adds a new route")
        if "wve_2_4_sales_work_rides_existing_destinations" not in tests:
            problems.append(f"{TESTS_REL}: missing the destinations reuse test")
    elif tag == "WVE.2.5":
        problems += doc_problems(doc, actions)
        problems += migration_problems(mig)
        problems += action_problems(act)
        problems += test_problems(tests)
        for needle in ("contact_company_link", "contact_card_id", "company_card_id", "is_primary"):
            if needle not in mig:
                problems.append(f"{MIG_REL}: missing typed card relation column {needle!r}")
        if "contact.link_company" not in act or "contact.links" not in act:
            problems.append(f"{ACTIONS_REL}: missing contact.link_company/contact.links")
        if "wve_2_5_typed_contact_company_card_link" not in tests:
            problems.append(f"{TESTS_REL}: missing the typed link test")
    elif tag == "WVE.2.6":
        problems += doc_problems(doc, actions)
        problems += store_problems(store)
        problems += action_problems(act)
        problems += test_problems(tests)
        problems += seed_problems(seed, store, actions)
        for stage in ("demo", "pricing", "proposal", "contract", "onboarding"):
            if f'"{stage}"' not in store:
                problems.append(f"{STORE_REL}: M3 procedure set missing stage {stage!r}")
        if "pipeline.create" not in act or "pipeline.get" not in act:
            problems.append(f"{ACTIONS_REL}: missing pipeline.create/pipeline.get")
        if "wve_2_6_m3_procedure_set_and_stage_order" not in tests:
            problems.append(f"{TESTS_REL}: missing the M3 procedure set test")
        for needle in (
            "m3_procedure_template_is_seeded_in_the_content_seed",
            "seeded_m3_procedure_template_publishes_for_a_tenant",
        ):
            if needle not in tests:
                problems.append(f"{TESTS_REL}: missing the seeded M3 template test {needle}")
    elif tag == "WVE.2.7":
        problems += doc_problems(doc, actions)
        problems += migration_problems(mig)
        problems += action_problems(act)
        problems += test_problems(tests)
        for action in ("deal.open", "deal.close", "deal.get"):
            if action not in act:
                problems.append(f"{ACTIONS_REL}: missing {action}")
        if "CREATE TABLE deal" not in mig:
            problems.append(f"{MIG_REL}: missing the deal table")
        if "wve_2_7_opportunity_handover_and_deal_close" not in tests:
            problems.append(f"{TESTS_REL}: missing the deal open/close test")
    elif tag == "WVE.2.8":
        problems += doc_problems(doc, actions)
        problems += migration_problems(mig)
        problems += store_problems(store)
        problems += action_problems(act)
        problems += test_problems(tests)
        if "wve_2_8_tenant_isolation" not in tests:
            problems.append(f"{TESTS_REL}: missing the tenant isolation test")
        for table in TABLES:
            if f"tenant_isolation ON {table}" not in mig:
                problems.append(f"{MIG_REL}: {table} lacks tenant_isolation")
    elif tag == "WVE.2.9":
        problems += doc_problems(doc, actions)
        problems += migration_problems(mig)
        problems += action_problems(act)
        problems += store_problems(store)
        problems += test_problems(tests)
        problems += seed_problems(seed, store, actions)
    else:
        failures = [f"unknown scenario {tag}"]
        fail_and_exit(failures)
    return problems

def negative_fixtures(texts, actions):
    """Mutated defects must be refused with the intended reason."""
    def mutate_seed(mutator):
        def apply(t):
            document = json.loads(t[SEED_REL])
            mutator(document)
            t[SEED_REL] = json.dumps(document)

        return apply

    def m3_row(document):
        return next(row for row in document["procedures"] if row.get("key") == "sales.m3")

    fixtures = [
        (
            "live_status done",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL].replace("live_status: live-pending", "live_status: done", 1)),
            "live_status must be",
        ),
        (
            "forged claimed true",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL] + "\n\nclaimed: true\n"),
            "forbidden live claim",
        ),
        (
            "dropped WVE.2.5 scenario",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL].replace("@verify=WVE.2.5\n", "", 1)),
            "WVE.2.5",
        ),
        (
            "dropped RLS policy",
            lambda t: t.__setitem__(MIG_REL, t[MIG_REL].replace("CREATE POLICY tenant_isolation ON deal FOR ALL", "CREATE POLICY tenant_isolation ON other_table FOR ALL", 1)),
            "deal",
        ),
        (
            "dropped action declaration",
            lambda t: t.__setitem__(ACTIONS_REL, t[ACTIONS_REL].replace('name = "deal.get"', 'name = "deal.unknown"', 1)),
            "deal.get",
        ),
        (
            "removed licence gate",
            lambda t: t.__setitem__(ACTIONS_REL, t[ACTIONS_REL].replace("licence_get", "licence_absent", 1)),
            "licence",
        ),
        (
            "dropped list read action",
            lambda t: t.__setitem__(
                ACTIONS_REL,
                t[ACTIONS_REL].replace('name = "pipeline.list"', 'name = "pipeline.unknown"', 1),
            ),
            "pipeline.list",
        ),
        (
            "invented shipped action token",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL].replace("## What is absent or designed", "- Invented capability: `contact.respond`.\n\n## What is absent or designed", 1)),
            "not in docs/design/data/actions.json",
        ),
        (
            "missing M3 seed procedure template",
            mutate_seed(lambda d: d.__setitem__(
                "procedures",
                [row for row in d["procedures"] if row.get("key") != "sales.m3"],
            )),
            "expected exactly one M3 procedure template",
        ),
        (
            "mismatched M3 seed template key",
            mutate_seed(lambda d: m3_row(d).__setitem__("key", "sales.unknown")),
            "bound to M3_PROCEDURE_KEY",
        ),
        (
            "reordered M3 seed template stages",
            mutate_seed(lambda d: m3_row(d)["steps"].__setitem__(slice(2, 4), list(reversed(m3_row(d)["steps"][2:4])))),
            "stage order",
        ),
        (
            "unknown action in M3 seed template",
            mutate_seed(lambda d: m3_row(d)["steps"][0].__setitem__("action", "opportunity.unknown")),
            "is not in docs/design/data/actions.json",
        ),
        (
            "dropped M3 proposal template binding",
            mutate_seed(lambda d: m3_row(d)["steps"][2]["input_template"].pop("template_key")),
            "proposal.default",
        ),
        (
            "dropped M3 onboarding step",
            mutate_seed(lambda d: m3_row(d)["steps"].pop()),
            "canonical stages",
        ),
    ]
    accepted = []
    wrong = []
    refused = 0
    base = "\n".join(scenario_problems("WVE.2.9", texts, actions)).lower()
    for name, mutate, expect in fixtures:
        mutated = copy.deepcopy(texts)
        mutate(mutated)
        problems = scenario_problems("WVE.2.9", mutated, actions)
        joined = "\n".join(problems)
        if not problems:
            accepted.append(name)
            continue
        if expect.lower() not in joined.lower():
            wrong.append(f"{name} (expected {expect!r}, got: {joined[:300]})")
            continue
        if joined.lower() == base:
            wrong.append(f"{name} (no new problem)")
            continue
        refused += 1
    errors = []
    if accepted:
        errors.append(f"negative fixtures accepted: {', '.join(accepted)}")
    if wrong:
        errors.append(f"negative fixtures failed for the wrong reason: {'; '.join(wrong)}")
    return errors, refused

errors, actions, texts = loaded()
base = errors + scenario_problems(TAG, texts, actions)
if base:
    fail_and_exit(base)

refused = 0
if TAG == "WVE.2.9":
    fixture_errors, refused = negative_fixtures(texts, actions)
    if fixture_errors:
        fail_and_exit(fixture_errors)

print(
    f"ok: {TAG} local sales pipeline checks passed "
    f"(migration 0247, store, actions, tests, doc live-pending)"
    + (f"; {refused} negative fixtures refused" if TAG == "WVE.2.9" else "")
)
PY
  then
    echo "merqi_wave_e_sales_pipeline: FAIL" >&2
    exit 1
  fi
}

case "$scenario" in
  WVE.2.1 | WVE.2.2 | WVE.2.3 | WVE.2.4 | WVE.2.5 | WVE.2.6 | WVE.2.7 | WVE.2.8 | WVE.2.9)
    run_check "$scenario"
    ;;
  "")
    for tag in WVE.2.1 WVE.2.2 WVE.2.3 WVE.2.4 WVE.2.5 WVE.2.6 WVE.2.7 WVE.2.8 WVE.2.9; do
      run_check "$tag"
    done
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_wave_e_sales_pipeline.sh WVE.2.1|...|WVE.2.9" >&2
    exit 2
    ;;
esac
