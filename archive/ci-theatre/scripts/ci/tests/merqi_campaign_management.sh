#!/usr/bin/env bash
# WP-IGC — campaign management lifecycle, schedule, targets and members: migration 0259,
# store/actions, tests and docs.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_campaign_management.sh CAMGMT.1
#   bash scripts/ci/tests/merqi_campaign_management.sh CAMGMT.2
#   bash scripts/ci/tests/merqi_campaign_management.sh CAMGMT.3
#   bash scripts/ci/tests/merqi_campaign_management.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: CAMGMT.<n> ...` / `FAIL: CAMGMT.<n> ...` line and exits
# non-zero on failure; unknown scenario exits 2. Negative fixtures mutate the real file
# contents in memory only and require each tampered migration/action/store/test/doc fixture to
# be refused for the intended reason.
#
# @verify=CAMGMT.1 migration 0259 adds the campaign management columns (lifecycle_status with
#                 closed CHECK and safe backfill, schedule_start_at/schedule_end_at with window
#                 CHECK, nullable forward-compatible budget_id with no second budget table,
#                 icp_profile_id tenant-composite FK, lifecycle_updated_at) and the tenant-scoped
#                 ENABLE + FORCE RLS tables campaign_transition (append-only trigger),
#                 campaign_target and campaign_member with tenant-composite FKs; expand-only and
#                 negative fixtures (dropped RLS/policy, weakened checks, dropped trigger,
#                 single-column FK, NOT NULL budget_id, second budget table, destructive DROP)
#                 are refused.
# @verify=CAMGMT.2 campaign.update/pause/resume/close/archive/schedule_set/target_add/target_list/
#                 member_add/member_list/transition_list/lifecycle_get extend the campaign.*
#                 family with closed inputs, the closed lifecycle state machine, transition
#                 logging, typed targets, tenant-member assignment, typed refusals and
#                 tenant-scoped stores; existing campaign actions stay declared; tests bind
#                 CAMGMT.1–CAMGMT.3 and negative fixtures are refused.
# @verify=CAMGMT.3 M4 acceptance campaign-run.md records the campaign management build honestly
#                 with a BDD story, Gherkin CAMGMT.1–CAMGMT.3 scenarios, preflight pending and
#                 live-pending clauses while keeping the M4.2 scenario reference; negative
#                 fixtures (dropped @verify tag, live-pending upgraded, dropped story/action/
#                 migration/harness) are refused.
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
if TAG not in ("CAMGMT.1", "CAMGMT.2", "CAMGMT.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0259_icp_gtm_campaign_management.sql"
FOLLOWUP = "migrations/0264_icp_document_composite_fks_and_append_only.sql"
FOLLOWUP2 = "migrations/0266_campaign_budget_fk_and_role_check.sql"
ACTIONS = "crates/actions/src/campaign.rs"
STORE = "crates/store/src/campaign.rs"
TESTS = "crates/actions/tests/campaign_management.rs"
DOC = "docs/plans/merqi/M4/acceptance/campaign-run.md"

REQUIRED_FILES = {
    "CAMGMT.1": [MIGRATION, FOLLOWUP, FOLLOWUP2],
    "CAMGMT.2": [ACTIONS, STORE, TESTS],
    "CAMGMT.3": [DOC],
}

MANAGEMENT_TABLES = ["campaign_transition", "campaign_target", "campaign_member"]

WRITE_ACTIONS = [
    "campaign.update",
    "campaign.pause",
    "campaign.resume",
    "campaign.close",
    "campaign.archive",
    "campaign.schedule_set",
    "campaign.target_add",
    "campaign.member_add",
]
READ_ACTIONS = [
    "campaign.lifecycle_get",
    "campaign.target_list",
    "campaign.member_list",
    "campaign.transition_list",
]
ALL_ACTIONS = WRITE_ACTIONS + READ_ACTIONS
EXISTING_ACTIONS = [
    "campaign.create",
    "campaign.get",
    "campaign.list",
    "campaign.diagnose",
    "campaign.diagnostics_get",
    "campaign.diagnostics_list",
]

TARGET_KINDS = [
    "icp_profile",
    "persona",
    "segment",
    "company",
    "contact",
    "lead",
    "card",
    "custom",
]

STORE_FUNCTIONS = [
    "get_campaign_management_tx",
    "update_campaign_management_tx",
    "set_campaign_lifecycle_tx",
    "set_campaign_schedule_tx",
    "insert_campaign_transition_tx",
    "list_campaign_transitions_tx",
    "insert_campaign_target_tx",
    "list_campaign_targets_tx",
    "insert_campaign_member_tx",
    "list_campaign_members_tx",
    "campaign_target_exists_tx",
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


def strip_sql_comments(text):
    return "\n".join(re.sub(r"--.*$", "", line) for line in text.splitlines())


def table_body(text, table):
    match = re.search(rf"CREATE TABLE {table}\s*\((.*?)\n\);", text, re.S)
    return match.group(1) if match else ""


def norm(text):
    return re.sub(r"\s+", " ", text)


def migration_problems(text):
    problems = []
    if not text.strip():
        return ["migration file is empty"]
    flat = norm(text)
    for column in (
        "ADD COLUMN lifecycle_status text NOT NULL DEFAULT 'active'",
        "ADD COLUMN schedule_start_at timestamptz",
        "ADD COLUMN schedule_end_at timestamptz",
        "ADD COLUMN budget_id uuid",
        "ADD COLUMN icp_profile_id uuid",
        "ADD COLUMN lifecycle_updated_at timestamptz",
    ):
        if not has(flat, re.escape(column)):
            problems.append(f"migration must add the campaign management column: {column}")
    if "ADD COLUMN budget_id uuid NOT NULL" in flat:
        problems.append("campaign.budget_id must be a nullable forward-compatible reference")
    if not has(
        flat,
        r"campaign_lifecycle_status_check CHECK \(lifecycle_status IN \('draft', 'active', 'paused', 'closed', 'archived'\)\)",
    ):
        problems.append(
            "campaign_lifecycle_status_check must allow draft, active, paused, closed, archived"
        )
    if not has(
        flat,
        r"campaign_schedule_window_check CHECK \(schedule_start_at IS NULL OR schedule_end_at IS NULL OR schedule_end_at >= schedule_start_at\)",
    ):
        problems.append(
            "campaign_schedule_window_check must enforce schedule_end_at >= schedule_start_at"
        )
    if not has(
        flat,
        r"campaign_icp_profile_fk FOREIGN KEY \(tenant_id, icp_profile_id\) REFERENCES icp_profile \(tenant_id, id\)",
    ):
        problems.append(
            "campaign.icp_profile_id needs the tenant-composite FK campaign_icp_profile_fk to icp_profile (tenant_id, id)"
        )
    no_force = text.find("ALTER TABLE campaign NO FORCE ROW LEVEL SECURITY;")
    backfill = text.find("UPDATE campaign")
    restore = text.find("ALTER TABLE campaign FORCE ROW LEVEL SECURITY;")
    if no_force < 0 or backfill < 0 or not (no_force < backfill):
        problems.append(
            "the campaign lifecycle backfill must lift FORCE ROW LEVEL SECURITY before the UPDATE"
        )
    if restore < 0 or not (backfill < restore):
        problems.append(
            "campaign FORCE ROW LEVEL SECURITY must be restored after the backfill"
        )
    for table in MANAGEMENT_TABLES:
        body = table_body(text, table)
        if not body:
            problems.append(f"migration must CREATE TABLE {table}")
            continue
        if not re.search(r"\btenant_id\s+uuid NOT NULL DEFAULT app_current_tenant\(\)", body):
            problems.append(
                f"{table} must carry tenant_id uuid NOT NULL DEFAULT app_current_tenant()"
            )
        if not re.search(
            r"FOREIGN KEY \(tenant_id, campaign_id\)\s+REFERENCES campaign \(tenant_id, id\)",
            body,
        ):
            problems.append(f"{table} needs a composite tenant FK to campaign (tenant_id, id)")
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
    transition_body = table_body(text, "campaign_transition")
    if transition_body:
        for status in ("draft", "active", "paused", "closed", "archived"):
            if not re.search(
                rf"from_status IN \([^)]*'{status}'", transition_body
            ) and not re.search(rf"from_status IN \([^)]*'{status}'", norm(transition_body)):
                problems.append(
                    f"campaign_transition.from_status CHECK must allow {status}"
                )
        if not has(
            norm(transition_body),
            r"action text NOT NULL CHECK \(action IN \('update', 'pause', 'resume', 'close', 'archive'\)\)",
        ):
            problems.append(
                "campaign_transition.action CHECK must allow update, pause, resume, close, archive"
            )
    if "CREATE FUNCTION refuse_campaign_transition_rewrite() RETURNS trigger" not in text:
        problems.append(
            "campaign_transition needs the refuse_campaign_transition_rewrite trigger function"
        )
    if not has(
        text,
        r"CREATE TRIGGER campaign_transition_append_only\s+"
        r"BEFORE UPDATE OR DELETE ON campaign_transition\s+"
        r"FOR EACH ROW\s+EXECUTE FUNCTION refuse_campaign_transition_rewrite\(\)",
    ):
        problems.append(
            "campaign_transition needs the append-only BEFORE UPDATE OR DELETE trigger campaign_transition_append_only"
        )
    target_body = table_body(text, "campaign_target")
    if target_body:
        kind_check = re.search(
            r"target_kind text NOT NULL CHECK \(target_kind IN \((.*?)\)\)",
            target_body,
            re.S,
        )
        if not kind_check:
            problems.append("campaign_target must CHECK its closed target_kind vocabulary")
        else:
            listed = re.findall(r"'([^']+)'", kind_check.group(1))
            for kind in TARGET_KINDS:
                if kind not in listed:
                    problems.append(f"campaign_target target_kind CHECK lacks {kind}")
        if "campaign_target_shape CHECK (" not in target_body:
            problems.append(
                "campaign_target needs the campaign_target_shape CHECK (exactly one of target_id / target_ref)"
            )
    if not has(
        text,
        r"CREATE UNIQUE INDEX campaign_target_id_key\s+"
        r"ON campaign_target \(tenant_id, campaign_id, target_kind, target_id\)",
    ):
        problems.append(
            "campaign_target needs the unique index campaign_target_id_key on (tenant_id, campaign_id, target_kind, target_id)"
        )
    if not has(
        text,
        r"CREATE UNIQUE INDEX campaign_target_ref_key\s+"
        r"ON campaign_target \(tenant_id, campaign_id, target_kind, target_ref\)",
    ):
        problems.append(
            "campaign_target needs the unique index campaign_target_ref_key on (tenant_id, campaign_id, target_kind, target_ref)"
        )
    member_body = table_body(text, "campaign_member")
    if member_body:
        if not re.search(
            r"UNIQUE \(tenant_id, campaign_id, user_id, role\)", member_body
        ):
            problems.append(
                "campaign_member needs the unique slot (tenant_id, campaign_id, user_id, role)"
            )
        if not re.search(
            r"FOREIGN KEY \(user_id\) REFERENCES app_user \(id\)", member_body
        ):
            problems.append("campaign_member must reference app_user (id) for user_id")
    stripped = strip_sql_comments(text)
    if re.search(r"CREATE TABLE\s+\w*budget\w*", stripped, re.I):
        problems.append(
            "migration must not create a second budget table (campaign.budget_id is a forward-compatible reference)"
        )
    if re.search(r"REFERENCES\s+\w*budget\w*", stripped, re.I):
        problems.append(
            "campaign.budget_id must not reference a second budget table"
        )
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
    for name in EXISTING_ACTIONS:
        if name not in decls:
            problems.append(f"{ACTIONS} must keep the existing {name} action")
    for name in WRITE_ACTIONS:
        if name in decls:
            decl = decls[name]
            for expected in (
                'scopes = ["cards:write"]',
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
                'scopes = ["cards:read"]',
                'effect = "read"',
                "idempotent = true",
                'tenancy = "tenant"',
            ):
                if expected not in decl:
                    problems.append(f"{name} declaration must carry {expected}")
    for struct_name in (
        "CampaignUpdateIn",
        "CampaignLifecycleIn",
        "CampaignScheduleSetIn",
        "CampaignTargetAddIn",
        "CampaignMemberAddIn",
    ):
        if not has(
            text,
            rf"#\[serde\(deny_unknown_fields\)\]\s*pub struct {struct_name}\b",
        ):
            problems.append(
                f"{struct_name} must be a closed input (#[serde(deny_unknown_fields)])"
            )
    update_struct = re.search(r"pub struct CampaignUpdateIn\s*\{(.*?)\n\}", text, re.S)
    if not update_struct:
        problems.append(f"{ACTIONS} must define CampaignUpdateIn")
    elif re.search(r"\bpub\s+lifecycle_status\s*:", update_struct.group(1)):
        problems.append(
            "CampaignUpdateIn must not accept lifecycle_status (lifecycle moves only through lifecycle actions)"
        )
    for needle, message in (
        ('"campaign_archived"', "closed/archived edits must refuse with campaign_archived"),
        ('"campaign_closed"', "closed edits must refuse with campaign_closed"),
        ('"campaign_status_transition_refused"', "invalid lifecycle moves must refuse with campaign_status_transition_refused"),
        ('"campaign_target_exists"', "duplicate targets must refuse 409 campaign_target_exists"),
        ('"campaign_member_exists"', "duplicate members must refuse 409 campaign_member_exists"),
        ('"no_change"', "campaign.update must refuse an empty update with no_change"),
        ('"not_reviewed"', "campaign.update must refuse an unreviewed brief with not_reviewed"),
        ('"target_missing"', "campaign.target_add must refuse a missing typed target with target_missing"),
        ("CAMPAIGN_TARGET_KINDS", "campaign.target_add must use the closed CAMPAIGN_TARGET_KINDS vocabulary"),
    ):
        if needle not in text:
            problems.append(message)
    lifecycle = fn_block(text, "async fn campaign_lifecycle_transition(")
    if not lifecycle:
        problems.append(f"{ACTIONS} must define the campaign_lifecycle_transition helper")
    else:
        for needle, message in (
            ('("pause", "active") => "paused"', "the pause transition must map active -> paused"),
            ('("resume", "paused") => "active"', "the resume transition must map paused -> active"),
            ('("close", "active" | "paused") => "closed"', "the close transition must map active|paused -> closed"),
            ('("archive", _) => "archived"', "the archive transition must map any non-archived state -> archived"),
            ("set_campaign_lifecycle_tx(", "the lifecycle transition must update through set_campaign_lifecycle_tx"),
            ("append_campaign_transition_tx(", "the lifecycle transition must append a campaign_transition row"),
        ):
            if needle not in lifecycle:
                problems.append(message)
    update_handler = fn_block(text, "async fn campaign_update(")
    if not update_handler:
        problems.append(f"{ACTIONS} must define the campaign_update handler")
    else:
        for needle, message in (
            ("update_campaign_management_tx(", "campaign.update must call update_campaign_management_tx"),
            ("append_campaign_transition_tx(", "campaign.update must append an update transition"),
            ("is_tenant_member_tx(", "campaign.update must validate the accountable seat tenant member"),
            ("not_reviewed", "campaign.update must require a reviewed brief"),
            ("is_nil()", "campaign.update must refuse the nil budget reference"),
            ("get_profile_tx(", "campaign.update must validate icp_profile_id in the tenant"),
            ("ensure_campaign_editable(", "campaign.update must refuse edits on closed/archived campaigns"),
        ):
            if needle not in update_handler:
                problems.append(message)
    schedule_handler = fn_block(text, "async fn campaign_schedule_set(")
    if not schedule_handler:
        problems.append(f"{ACTIONS} must define the campaign_schedule_set handler")
    else:
        for needle, message in (
            ("ends_at < starts_at", "campaign.schedule_set must refuse an inverted window"),
            ("set_campaign_schedule_tx(", "campaign.schedule_set must update through set_campaign_schedule_tx"),
            ("append_campaign_transition_tx(", "campaign.schedule_set must append an update transition"),
            ("ensure_campaign_editable(", "campaign.schedule_set must refuse edits on closed/archived campaigns"),
        ):
            if needle not in schedule_handler:
                problems.append(message)
    target_handler = fn_block(text, "async fn campaign_target_add(")
    if not target_handler:
        problems.append(f"{ACTIONS} must define the campaign_target_add handler")
    else:
        for needle, message in (
            ("CAMPAIGN_TARGET_KINDS.contains(", "campaign.target_add must validate the closed target kinds"),
            ("campaign_target_exists_tx(", "campaign.target_add must validate a typed target id in the tenant"),
            ("insert_campaign_target_tx(", "campaign.target_add must insert through insert_campaign_target_tx"),
            ("ensure_campaign_editable(", "campaign.target_add must refuse edits on closed/archived campaigns"),
        ):
            if needle not in target_handler:
                problems.append(message)
    member_handler = fn_block(text, "async fn campaign_member_add(")
    if not member_handler:
        problems.append(f"{ACTIONS} must define the campaign_member_add handler")
    else:
        for needle, message in (
            ("is_tenant_member_tx(", "campaign.member_add must require an active tenant member"),
            ("insert_campaign_member_tx(", "campaign.member_add must insert through insert_campaign_member_tx"),
            ("ensure_campaign_editable(", "campaign.member_add must refuse edits on closed/archived campaigns"),
        ):
            if needle not in member_handler:
                problems.append(message)
    lifecycle_get = fn_block(text, "async fn campaign_lifecycle_get(")
    if lifecycle_get and "load_campaign_management_tx(" not in lifecycle_get:
        problems.append("campaign.lifecycle_get must load through load_campaign_management_tx")
    return problems


def store_problems(text):
    problems = []
    if not text.strip():
        return [f"{STORE} is empty"]
    if "pub enum CampaignManagementStoreError" not in text:
        problems.append(
            f"{STORE} must define the typed CampaignManagementStoreError"
        )
    for function in STORE_FUNCTIONS:
        if not has(text, rf"pub async fn {function}\("):
            problems.append(f"{STORE} must define pub async fn {function}")
    get_block = fn_block(text, "pub async fn get_campaign_management_tx(")
    if get_block and not (
        "tenant_id = $1 AND id = $2" in get_block
        and "FROM campaign" in get_block
    ):
        problems.append(
            "get_campaign_management_tx must bind tenant_id and id against campaign"
        )
    lifecycle_block = fn_block(text, "pub async fn set_campaign_lifecycle_tx(")
    if lifecycle_block and not (
        "tenant_id = $1 AND id = $2 AND lifecycle_status = $3" in lifecycle_block
    ):
        problems.append(
            "set_campaign_lifecycle_tx must compare-and-set lifecycle_status tenant-scoped"
        )
    for signature in (
        "pub async fn update_campaign_management_tx(",
        "pub async fn set_campaign_schedule_tx(",
        "pub async fn insert_campaign_transition_tx(",
        "pub async fn list_campaign_transitions_tx(",
        "pub async fn insert_campaign_target_tx(",
        "pub async fn list_campaign_targets_tx(",
        "pub async fn insert_campaign_member_tx(",
        "pub async fn list_campaign_members_tx(",
        "pub async fn campaign_target_exists_tx(",
    ):
        block = fn_block(text, signature)
        if block and "tenant_id" not in block:
            problems.append(
                f"{signature.split('(')[0].replace('pub async fn ', '')} must bind tenant_id explicitly"
            )
    for needle, message in (
        ("campaign_target_id_key", "insert_campaign_target_tx must map campaign_target_id_key to TargetExists"),
        ("campaign_target_ref_key", "insert_campaign_target_tx must map campaign_target_ref_key to TargetExists"),
        ("campaign_member_slot_key", "insert_campaign_member_tx must map campaign_member_slot_key to MemberExists"),
        ("FROM icp_profile WHERE tenant_id = $1 AND id = $2", "campaign_target_exists_tx must check icp_profile tenant-scoped"),
        ("FROM icp_persona WHERE tenant_id = $1 AND id = $2", "campaign_target_exists_tx must check icp_persona tenant-scoped"),
        ("FROM icp_segment WHERE tenant_id = $1 AND id = $2", "campaign_target_exists_tx must check icp_segment tenant-scoped"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def test_problems(text):
    problems = []
    if not text.strip():
        return [f"{TESTS} is empty"]
    for tag in ("CAMGMT.1", "CAMGMT.2", "CAMGMT.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{TESTS} must bind @verify={tag}")
    if len(re.findall(r"#\[tokio::test", text)) < 3:
        problems.append(f"{TESTS} must carry at least three integration tests")
    for name in ALL_ACTIONS:
        if f'"{name}"' not in text:
            problems.append(f"{TESTS} must exercise {name}")
    for needle, message in (
        ("campaign_archived", "tests must cover the archived refusal"),
        ("campaign_closed", "tests must cover the closed refusal"),
        ("campaign_status_transition_refused", "tests must cover invalid lifecycle transitions"),
        ("campaign_target_exists", "tests must cover the duplicate target refusal"),
        ("campaign_member_exists", "tests must cover the duplicate member refusal"),
        ("no_change", "tests must cover the empty update refusal"),
        ("not_reviewed", "tests must cover the unreviewed brief refusal"),
        ("target_missing", "tests must cover the missing typed target refusal"),
        ("unknown_field", "tests must prove an unknown input field is refused"),
        ("23514", "tests must cover the database CHECK/trigger refusals"),
        ("23503", "tests must cover the composite tenant FK refusal"),
        ("relrowsecurity", "tests must assert RLS is enabled"),
        ("relforcerowsecurity", "tests must assert RLS is forced"),
        ("campaign_transition", "tests must cover the transition log"),
        ("campaign_target", "tests must cover campaign targets"),
        ("campaign_member", "tests must cover campaign members"),
        ("conveyor_actions::registry::registry()", "tests must inspect the closed input schema"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def doc_problems(text):
    problems = []
    if not text.strip():
        return [f"{DOC} is empty"]
    if "As a campaign operator" not in text or "so that" not in text:
        problems.append(
            f"{DOC} must carry the BDD user story (As a campaign operator ... so that ...)"
        )
    if "Feature: campaign management runs a governed lifecycle" not in text:
        problems.append(f"{DOC} must carry the Feature block")
    if "M4.2" not in text:
        problems.append(f"{DOC} must keep the M4.2 scenario reference")
    for tag in ("CAMGMT.1", "CAMGMT.2", "CAMGMT.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{DOC} must carry @verify={tag}")
    if text.count("Scenario:") < 3:
        problems.append(f"{DOC} must carry three @verify Scenario blocks")
    for keyword in ("Given", "When", "Then"):
        if keyword not in text:
            problems.append(f"{DOC} Gherkin must use {keyword}")
    for name in ALL_ACTIONS:
        if name not in text:
            problems.append(f"documentation must name {name}")
    for needle, message in (
        ("migrations/0259_icp_gtm_campaign_management.sql", "documentation must name migration 0259"),
        ("crates/actions/src/campaign.rs", "documentation must name the campaign action module"),
        ("crates/store/src/campaign.rs", "documentation must name the campaign store module"),
        ("crates/actions/tests/campaign_management.rs", "documentation must name the campaign management tests"),
        ("scripts/ci/tests/merqi_campaign_management.sh", "documentation must name the campaign management harness"),
        ("merged in PR #3449", "documentation must state merged in PR #3449"),
        ("deployed 2026-12-25", "documentation must state deployed 2026-12-25"),
        ("live-pending", "documentation must keep every live clause live-pending"),
    ):
        if needle not in text:
            problems.append(f"{DOC}: {message}")
    if text.count("merqi_campaign_management.sh CAMGMT.") < 3:
        problems.append(
            f"{DOC} Definition of Done must name the three harness commands"
        )
    for forbidden in ("live-verified", "live complete", "live-complete"):
        if forbidden in text.lower():
            problems.append(f"{DOC} must not claim a live-verified or live-complete clause")
    return problems


def followup_problems(text, followup2=""):
    problems = []
    flat = " ".join(text.split())
    for trigger, table in (
        ("campaign_target_append_only", "campaign_target"),
        ("campaign_member_append_only", "campaign_member"),
    ):
        if trigger not in flat or f"BEFORE UPDATE OR DELETE ON {table}" not in flat:
            problems.append(f"0264 must add the append-only trigger {trigger} on {table}")
    flat2 = " ".join(followup2.split())
    if "FOREIGN KEY (tenant_id, budget_id) REFERENCES campaign_budget (tenant_id, id)" not in flat2:
        problems.append("0266 must add the tenant-composite campaign.budget_id FK to campaign_budget")
    if flat2.count("kata_executor") < 2:
        problems.append("0266 must widen both acceptance role CHECKs to include kata_executor")
    return problems


def base_errors(data):
    if TAG == "CAMGMT.1":
        return migration_problems(data[MIGRATION]) + followup_problems(data[FOLLOWUP], data[FOLLOWUP2])
    if TAG == "CAMGMT.2":
        return (
            action_problems(data[ACTIONS])
            + store_problems(data[STORE])
            + test_problems(data[TESTS])
        )
    return doc_problems(data[DOC])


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

if TAG == "CAMGMT.1":
    fixtures = [
        (
            "RLS enable dropped on campaign_target",
            "campaign_target must ENABLE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign_target ENABLE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "RLS force dropped on campaign_member",
            "campaign_member must FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign_member FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "policy dropped on campaign_transition",
            "campaign_transition needs a tenant_isolation policy",
            replace_in(
                MIGRATION,
                "CREATE POLICY tenant_isolation ON campaign_transition FOR ALL",
                "-- policy removed",
            ),
        ),
        (
            "lifecycle check loses paused",
            "campaign_lifecycle_status_check must allow draft, active, paused, closed, archived",
            replace_in(
                MIGRATION,
                "CHECK (lifecycle_status IN ('draft', 'active', 'paused', 'closed', 'archived'))",
                "CHECK (lifecycle_status IN ('draft', 'active', 'closed', 'archived'))",
            ),
        ),
        (
            "schedule window check dropped",
            "campaign_schedule_window_check must enforce schedule_end_at >= schedule_start_at",
            replace_in(
                MIGRATION,
                "    ADD CONSTRAINT campaign_schedule_window_check\n"
                "        CHECK (schedule_start_at IS NULL\n"
                "               OR schedule_end_at IS NULL\n"
                "               OR schedule_end_at >= schedule_start_at),\n",
                "",
            ),
        ),
        (
            "append-only trigger dropped",
            "append-only BEFORE UPDATE OR DELETE trigger campaign_transition_append_only",
            replace_in(
                MIGRATION,
                "CREATE TRIGGER campaign_transition_append_only\n"
                "    BEFORE UPDATE OR DELETE ON campaign_transition\n"
                "    FOR EACH ROW\n"
                "    EXECUTE FUNCTION refuse_campaign_transition_rewrite();",
                "-- trigger removed",
            ),
        ),
        (
            "transition campaign FK single-column",
            "campaign_transition needs a composite tenant FK to campaign",
            replace_in(
                MIGRATION,
                "    CONSTRAINT campaign_transition_campaign_fk\n"
                "        FOREIGN KEY (tenant_id, campaign_id)\n"
                "        REFERENCES campaign (tenant_id, id),",
                "    CONSTRAINT campaign_transition_campaign_fk\n"
                "        FOREIGN KEY (campaign_id)\n"
                "        REFERENCES campaign (id),",
            ),
        ),
        (
            "budget_id made NOT NULL",
            "campaign.budget_id must be a nullable forward-compatible reference",
            replace_in(
                MIGRATION,
                "    ADD COLUMN budget_id uuid,",
                "    ADD COLUMN budget_id uuid NOT NULL,",
            ),
        ),
        (
            "second budget table added",
            "migration must not create a second budget table",
            regex_in(
                MIGRATION,
                r"\Z",
                "\nCREATE TABLE campaign_budget (id uuid PRIMARY KEY);\n",
            ),
        ),
        (
            "FORCE restored dropped after backfill",
            "campaign FORCE ROW LEVEL SECURITY must be restored after the backfill",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign FORCE ROW LEVEL SECURITY;",
                "-- force not restored",
            ),
        ),
        (
            "destructive DROP added",
            "expand-only",
            regex_in(MIGRATION, r"\Z", "\nDROP TABLE campaign;\n"),
        ),
    ]
    summary = (
        "migration 0259 adds the campaign management columns and tenant-scoped ENABLE+FORCE RLS "
        "tables campaign_transition (append-only), campaign_target and campaign_member with "
        "composite tenant FKs, a nullable forward-compatible budget_id and no second budget "
        "table; expand-only"
    )
elif TAG == "CAMGMT.2":
    fixtures = [
        (
            "campaign.pause write scope lightened",
            'campaign.pause declaration must carry scopes = ["cards:write"]',
            regex_in(
                ACTIONS,
                r'(name = "campaign\.pause",\s+version = 1,\s+kind = "internal",\s+)'
                r'scopes = \["cards:write"\]',
                r'\1scopes = ["cards:read"]',
            ),
        ),
        (
            "CampaignUpdateIn opened",
            "CampaignUpdateIn must be a closed input",
            replace_in(
                ACTIONS,
                "#[serde(deny_unknown_fields)]\npub struct CampaignUpdateIn {",
                "pub struct CampaignUpdateIn {",
            ),
        ),
        (
            "update accepts lifecycle_status",
            "CampaignUpdateIn must not accept lifecycle_status",
            replace_in(
                ACTIONS,
                "pub struct CampaignUpdateIn {\n    /// The campaign id.\n    pub campaign_id: Uuid,",
                "pub struct CampaignUpdateIn {\n    /// The campaign id.\n    pub campaign_id: Uuid,\n    pub lifecycle_status: Option<String>,",
            ),
        ),
        (
            "pause transition mapping broken",
            "the pause transition must map active -> paused",
            replace_in(
                ACTIONS,
                '("pause", "active") => "paused"',
                '("pause", "active") => "active"',
            ),
        ),
        (
            "campaign_archived code changed",
            "closed/archived edits must refuse with campaign_archived",
            replace_in(ACTIONS, '"campaign_archived"', '"campaign_locked"'),
        ),
        (
            "target archived guard dropped",
            "campaign.target_add must refuse edits on closed/archived campaigns",
            replace_in(ACTIONS, "ensure_campaign_editable(&current)?;", "let _ = &current;"),
        ),
        (
            "store tenant binding dropped",
            "get_campaign_management_tx must bind tenant_id and id",
            replace_in(
                STORE,
                "FROM campaign WHERE tenant_id = $1 AND id = $2",
                "FROM campaign WHERE id = $2",
            ),
        ),
        (
            "target duplicate index mapping dropped",
            "insert_campaign_target_tx must map campaign_target_id_key",
            replace_in(STORE, "campaign_target_id_key", "other_target_idx"),
        ),
        (
            "member duplicate index mapping dropped",
            "insert_campaign_member_tx must map campaign_member_slot_key",
            replace_in(STORE, "campaign_member_slot_key", "other_member_idx"),
        ),
        (
            "tests drop CAMGMT.2 binding",
            "@verify=CAMGMT.2",
            replace_in(TESTS, "@verify=CAMGMT.2", "@verify=CAMGMT.9"),
        ),
        (
            "tests drop the unknown field check",
            "tests must prove an unknown input field is refused",
            replace_in(TESTS, "unknown_field", "unknown_member"),
        ),
    ]
    summary = (
        "campaign.update/pause/resume/close/archive/schedule_set/target_add/target_list/"
        "member_add/member_list/transition_list/lifecycle_get extend the campaign.* family with "
        "closed inputs, the lifecycle state machine, transition logging, typed targets, tenant "
        "members, typed refusals and tenant-scoped stores; tests bind CAMGMT.1-3"
    )
else:
    fixtures = [
        (
            "doc @verify tag removed",
            "@verify=CAMGMT.2",
            replace_in(DOC, "@verify=CAMGMT.2", "@verify=REMOVED"),
        ),
        (
            "doc live-pending upgraded to live-verified",
            "live-verified",
            replace_in(DOC, "live-pending", "live-verified"),
        ),
        (
            "doc user story removed",
            "BDD user story",
            replace_in(DOC, "As a campaign operator", "The campaign operator"),
        ),
        (
            "doc action name removed",
            "name campaign.pause",
            replace_in(DOC, "campaign.pause", "campaign.unknown"),
        ),
        (
            "doc migration path removed",
            "name migration 0259",
            replace_in(
                DOC,
                "migrations/0259_icp_gtm_campaign_management.sql",
                "migrations/removed.sql",
            ),
        ),
        (
            "doc PR merge status dropped",
            "merged in PR #3449",
            replace_in(DOC, "merged in PR #3449", "pending"),
        ),
        (
            "doc scenario removed",
            "three @verify Scenario blocks",
            regex_in(DOC, r"Scenario:", "Case:"),
        ),
        (
            "doc DoD harness commands removed",
            "Definition of Done must name the three harness commands",
            replace_in(DOC, "merqi_campaign_management.sh CAMGMT.", "harness CAMGMT."),
        ),
        (
            "doc M4.2 marker removed",
            "keep the M4.2 scenario reference",
            replace_in(DOC, "M4.2", "M4"),
        ),
    ]
    summary = (
        "M4 campaign-run.md records the local campaign management build honestly with the BDD "
        "story, Gherkin CAMGMT.1-3 scenarios, the PR #3449 merge/deploy status and live-pending clauses while "
        "keeping the M4.2 scenario reference"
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
  CAMGMT.1 | CAMGMT.2 | CAMGMT.3) run_check "$scenario" ;;
  "")
    run_check CAMGMT.1
    run_check CAMGMT.2
    run_check CAMGMT.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_campaign_management.sh CAMGMT.1|CAMGMT.2|CAMGMT.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_campaign_management: FAIL" >&2
  exit 1
fi
