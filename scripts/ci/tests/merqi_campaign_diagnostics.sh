#!/usr/bin/env bash
# WP-M5 (C2) — campaign-scoped diagnostics: migration 0255, store/actions, tests and docs.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_campaign_diagnostics.sh CDIAG.1
#   bash scripts/ci/tests/merqi_campaign_diagnostics.sh CDIAG.2
#   bash scripts/ci/tests/merqi_campaign_diagnostics.sh CDIAG.3
#   bash scripts/ci/tests/merqi_campaign_diagnostics.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: CDIAG.<n> ...` / `FAIL: CDIAG.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. Negative fixtures mutate the real file contents in
# memory only and require each tampered migration/action/store/test/doc fixture to be refused
# for the intended reason.
#
# @verify=CDIAG.1 migration 0255 defines the tenant-scoped append-only campaign_diagnostic table
#                 (RLS ENABLE + FORCE, tenant_isolation policy, tenant-composite FKs to campaign
#                 and action_invocation, unique (tenant_id, analyse_action_invocation_id),
#                 append-only trigger, pinned analyse provenance, measured count columns and
#                 summary) and is expand-only; negative fixtures (dropped RLS/policy, single-
#                 column FK, non-unique invocation index, dropped trigger, weakened analyse
#                 guard, destructive DROP, dropped summary column) are refused.
# @verify=CDIAG.2 campaign.diagnose/get/list extend the campaign.* family: diagnose requires
#                 campaign_id and analyse_action_invocation_id only (no caller metric/summary),
#                 refuses missing/foreign/failed/non-analyse/predating invocations and
#                 foreign/absent campaigns before writing, pins provenance from the invocation
#                 row, measures read-time counts in the store, maps a duplicate invocation to
#                 409 campaign_diagnostic_exists and scopes every read to the tenant; tests
#                 bind CDIAG.1–CDIAG.3; negative fixtures (dropped analyse/outcome guards,
#                 injected metric field, dropped tenant read, changed duplicate code, dropped
#                 source table, unpinned action, lightened read scope, dropped refusal test) are
#                 refused.
# @verify=CDIAG.3 docs record the local campaign-scoped diagnostics with provenance and the BDD
#                 story/Gherkin scenarios CDIAG.1–CDIAG.3, while every live clause stays
#                 live-pending (no live diagnostic, document or performance run claimed);
#                 negative fixtures (dropped @verify tag, live-pending upgraded to live-verified,
#                 dropped story/action/migration/provenance/scenario) are refused.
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
if TAG not in ("CDIAG.1", "CDIAG.2", "CDIAG.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0255_campaign_diagnostics.sql"
ACTIONS = "crates/actions/src/campaign.rs"
STORE = "crates/store/src/campaign.rs"
TESTS = "crates/actions/tests/campaign_diagnostics.rs"
PERF_DOC = "docs/plans/merqi/M5B/acceptance/performance.md"
WAVE_D = "docs/plans/merqi/wave-d/README.md"

REQUIRED_FILES = {
    "CDIAG.1": [MIGRATION],
    "CDIAG.2": [ACTIONS, STORE, TESTS],
    "CDIAG.3": [PERF_DOC, WAVE_D],
}

EXPECTED_COLUMNS = [
    "id",
    "tenant_id",
    "campaign_id",
    "analyse_action_invocation_id",
    "action",
    "input_hash",
    "outcome",
    "period_start",
    "period_end",
    "leads_count",
    "consented_count",
    "qualified_count",
    "handovers_count",
    "conversions",
    "inference_calls",
    "cost_usd",
    "measures",
    "summary",
    "created_by",
    "created_at",
]

EXPECTED_ACTIONS = [
    "campaign.diagnose",
    "campaign.diagnostics_get",
    "campaign.diagnostics_list",
]

EXPECTED_STORE_FUNCTIONS = [
    "measure_campaign_tx",
    "insert_campaign_diagnostic_tx",
    "get_campaign_diagnostic_tx",
    "list_campaign_diagnostics_tx",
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


def migration_problems(text):
    problems = []
    if not text.strip():
        return ["migration file is empty"]
    table = re.search(
        r"CREATE TABLE campaign_diagnostic\s*\((.*?)\n\);", text, re.S
    )
    if not table:
        problems.append("migration must CREATE TABLE campaign_diagnostic")
        body = ""
    else:
        body = table.group(1)
    for column in EXPECTED_COLUMNS:
        if not re.search(rf"^\s*{column}\s+", body, re.M):
            problems.append(f"campaign_diagnostic lacks column {column}")
    if not has(
        text, r"ALTER TABLE campaign_diagnostic\s+ENABLE ROW LEVEL SECURITY"
    ):
        problems.append(
            "campaign_diagnostic must ENABLE ROW LEVEL SECURITY"
        )
    if not has(
        text, r"ALTER TABLE campaign_diagnostic\s+FORCE ROW LEVEL SECURITY"
    ):
        problems.append(
            "campaign_diagnostic must FORCE ROW LEVEL SECURITY"
        )
    if not has(
        text,
        r"CREATE POLICY tenant_isolation ON campaign_diagnostic\s+FOR ALL\s+"
        r"USING \(tenant_id = app_current_tenant\(\)\)\s+"
        r"WITH CHECK \(tenant_id = app_current_tenant\(\)\)",
    ):
        problems.append(
            "campaign_diagnostic needs a tenant_isolation policy on app_current_tenant()"
        )
    if not has(
        text,
        r"ALTER TABLE campaign\s+ADD CONSTRAINT campaign_tenant_id_key UNIQUE \(tenant_id, id\)",
    ):
        problems.append(
            "campaign needs the additive tenant-composite key campaign_tenant_id_key UNIQUE (tenant_id, id)"
        )
    if not has(
        text,
        r"ALTER TABLE action_invocation\s+ADD CONSTRAINT action_invocation_tenant_id_key UNIQUE \(tenant_id, id\)",
    ):
        problems.append(
            "action_invocation needs the additive tenant-composite key action_invocation_tenant_id_key UNIQUE (tenant_id, id)"
        )
    if not has(
        text,
        r"FOREIGN KEY \(tenant_id, campaign_id\)\s+REFERENCES campaign \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_diagnostic needs a composite tenant FK to campaign (tenant_id, id)"
        )
    if not has(
        text,
        r"FOREIGN KEY \(tenant_id, analyse_action_invocation_id\)\s+"
        r"REFERENCES action_invocation \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_diagnostic needs a composite tenant FK to action_invocation (tenant_id, id)"
        )
    if not has(
        text,
        r"CREATE UNIQUE INDEX uq_campaign_diagnostic_invocation\s+"
        r"ON campaign_diagnostic \(tenant_id, analyse_action_invocation_id\)",
    ):
        problems.append(
            "campaign_diagnostic needs the unique invocation index uq_campaign_diagnostic_invocation on (tenant_id, analyse_action_invocation_id)"
        )
    if not has(
        text, r"action\s+text NOT NULL CHECK \(action LIKE 'analyse\.%'\)"
    ):
        problems.append(
            "campaign_diagnostic must pin analyse.* provenance: action text NOT NULL CHECK (action LIKE 'analyse.%')"
        )
    if not has(
        text, r"outcome\s+text NOT NULL DEFAULT 'ok' CHECK \(outcome = 'ok'\)"
    ):
        problems.append(
            "campaign_diagnostic must pin outcome = 'ok'"
        )
    if not has(
        text,
        r"CREATE FUNCTION refuse_campaign_diagnostic_rewrite\(\) RETURNS trigger",
    ):
        problems.append(
            "campaign_diagnostic needs the refuse_campaign_diagnostic_rewrite trigger function"
        )
    if not has(
        text,
        r"CREATE TRIGGER campaign_diagnostic_append_only\s+"
        r"BEFORE UPDATE OR DELETE ON campaign_diagnostic\s+"
        r"FOR EACH ROW\s+EXECUTE FUNCTION refuse_campaign_diagnostic_rewrite\(\)",
    ):
        problems.append(
            "campaign_diagnostic needs the append-only BEFORE UPDATE OR DELETE trigger campaign_diagnostic_append_only"
        )
    if not has(text, r"ON DELETE SET NULL \(analyse_action_invocation_id\)"):
        problems.append(
            "the invocation FK must detach provenance with ON DELETE SET NULL (analyse_action_invocation_id) so action_invocation.prune does not erase the row"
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
            problems.append(
                f"{ACTIONS} must declare the {name} action"
            )
    if "campaign.diagnose" in decls:
        decl = decls["campaign.diagnose"]
        for expected in (
            'scopes = ["cards:write"]',
            'effect = "write"',
            "idempotent = false",
            'tenancy = "tenant"',
        ):
            if expected not in decl:
                problems.append(
                    f"campaign.diagnose declaration must carry {expected}"
                )
    for name in ("campaign.diagnostics_get", "campaign.diagnostics_list"):
        if name in decls:
            decl = decls[name]
            for expected in (
                'scopes = ["cards:read"]',
                'effect = "read"',
                "idempotent = true",
                'tenancy = "tenant"',
            ):
                if expected not in decl:
                    problems.append(
                        f"{name} declaration must carry {expected}"
                    )
    struct = re.search(
        r"pub struct CampaignDiagnoseIn\s*\{(.*?)\n\}", text, re.S
    )
    if not struct:
        problems.append(f"{ACTIONS} must define CampaignDiagnoseIn")
    else:
        body = struct.group(1)
        if not re.search(r"\bpub campaign_id:\s*Uuid\s*,", body):
            problems.append("CampaignDiagnoseIn must declare pub campaign_id: Uuid")
        if not re.search(
            r"\bpub analyse_action_invocation_id:\s*Uuid\s*,", body
        ):
            problems.append(
                "CampaignDiagnoseIn must declare pub analyse_action_invocation_id: Uuid"
            )
        if re.search(
            r"\bpub\s+(metric|measures|summary|cost_usd|leads_count|consented_count|"
            r"qualified_count|handovers_count|conversions|inference_calls|"
            r"period_start|period_end)\s*:",
            body,
        ):
            problems.append(
                "CampaignDiagnoseIn must not accept any caller-supplied metric, summary or count field"
            )
    diagnose = fn_block(text, "async fn campaign_diagnose(")
    if not diagnose:
        problems.append(f"{ACTIONS} must define the campaign_diagnose handler")
    else:
        checks = [
            (
                "get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)",
                "campaign.diagnose must read the campaign tenant-scoped (get_campaign_tx with ctx.tenant and input.campaign_id)",
            ),
            (
                "get_invocation_tx(&mut *tx, ctx.tenant, input.analyse_action_invocation_id)",
                "campaign.diagnose must read the analyse invocation tenant-scoped (get_invocation_tx with ctx.tenant)",
            ),
            (
                '"action_invocation_missing"',
                "campaign.diagnose must refuse a missing or foreign analyse invocation with action_invocation_missing",
            ),
            (
                'invocation.outcome != "ok"',
                'campaign.diagnose must check outcome != "ok"',
            ),
            (
                '"action_invocation_failed"',
                "campaign.diagnose must refuse a failed invocation with action_invocation_failed",
            ),
            (
                'starts_with("analyse.")',
                "campaign.diagnose must require an analyse.* invocation (starts_with(\"analyse.\"))",
            ),
            (
                '"diagnostic_not_analyse"',
                "campaign.diagnose must refuse a non-analyse invocation with diagnostic_not_analyse",
            ),
            (
                '"diagnostic_invocation_predates_campaign"',
                "campaign.diagnose must refuse an invocation recorded before the campaign with diagnostic_invocation_predates_campaign",
            ),
            (
                "measure_campaign_tx(",
                "campaign.diagnose must call measure_campaign_tx at read time",
            ),
            (
                "insert_campaign_diagnostic_tx(",
                "campaign.diagnose must record the row with insert_campaign_diagnostic_tx",
            ),
            (
                '"provenance"',
                "campaign.diagnose measures must carry the copied provenance block",
            ),
        ]
        for needle, message in checks:
            if needle not in diagnose:
                problems.append(message)
        if "input.analyse_action_invocation_id" not in diagnose:
            problems.append(
                "campaign.diagnose must take the required analyse_action_invocation_id"
            )
    get_handler = fn_block(text, "async fn campaign_diagnostics_get(")
    if not get_handler:
        problems.append(f"{ACTIONS} must define the campaign_diagnostics_get handler")
    else:
        for needle, message in (
            (
                "get_campaign_diagnostic_tx(",
                "campaign.diagnostics_get must call get_campaign_diagnostic_tx",
            ),
            (
                "input.campaign_id",
                "campaign.diagnostics_get must be campaign-scoped by input.campaign_id",
            ),
            (
                "input.diagnostic_id",
                "campaign.diagnostics_get must name input.diagnostic_id",
            ),
            (
                '"such campaign diagnostic"',
                "campaign.diagnostics_get must return not found for an absent or foreign diagnostic",
            ),
            (
                "ctx.tenant",
                "campaign.diagnostics_get must bind ctx.tenant",
            ),
        ):
            if needle not in get_handler:
                problems.append(message)
    list_handler = fn_block(text, "async fn campaign_diagnostics_list(")
    if not list_handler:
        problems.append(
            f"{ACTIONS} must define the campaign_diagnostics_list handler"
        )
    else:
        for needle, message in (
            (
                "list_campaign_diagnostics_tx(",
                "campaign.diagnostics_list must call list_campaign_diagnostics_tx",
            ),
            (
                "input.campaign_id",
                "campaign.diagnostics_list must filter by input.campaign_id",
            ),
            (
                "ctx.tenant",
                "campaign.diagnostics_list must bind ctx.tenant",
            ),
            (
                "Page<CampaignDiagnosticOut>",
                "campaign.diagnostics_list must return Page<CampaignDiagnosticOut>",
            ),
        ):
            if needle not in list_handler:
                problems.append(message)
    if not has(
        text,
        r'E::Exists\s*=>\s*ActionError::new\(\s*409,\s*"campaign_diagnostic_exists"',
    ):
        problems.append(
            "a duplicate invocation diagnostic must map to 409 campaign_diagnostic_exists"
        )
    return problems


def store_problems(text):
    problems = []
    for function in EXPECTED_STORE_FUNCTIONS:
        if not has(text, rf"pub async fn {function}\("):
            problems.append(
                f"{STORE} must define pub async fn {function}"
            )
    measure = fn_block(text, "pub async fn measure_campaign_tx(")
    if measure:
        for needle, message in (
            ("FROM lead l", "measure_campaign_tx must read campaign leads from lead"),
            ("l.campaign_id = $2", "measure_campaign_tx must scope leads to the campaign"),
            ("l.tenant_id = $1", "measure_campaign_tx must bind lead tenant_id"),
            ("FROM lead_qualification lq", "measure_campaign_tx must read qualification rows from lead_qualification"),
            ("lq.tenant_id = $1", "measure_campaign_tx must bind lead_qualification tenant_id"),
            ("latest.band = 'qualified'", "measure_campaign_tx must count the latest qualified band"),
            ("JOIN lead_handover h", "measure_campaign_tx must read handovers from lead_handover"),
            ("h.tenant_id = $1", "measure_campaign_tx must bind lead_handover tenant_id"),
            ("JOIN sales_transition st", "measure_campaign_tx must read conversions from sales_transition"),
            ("st.tenant_id = $1", "measure_campaign_tx must bind sales_transition tenant_id"),
            ("FROM inference_call ic", "measure_campaign_tx must read inference rows for cost_usd"),
            ("ic.tenant_id = $1", "measure_campaign_tx must bind inference_call tenant_id"),
            ("ic.action_invocation_id = $5", "measure_campaign_tx must attribute cost to the provenance invocation"),
            ("LEFT JOIN commercial_price pr", "measure_campaign_tx must derive cost_usd at read time from commercial_price"),
        ):
            if needle not in measure:
                problems.append(message)
    insert = fn_block(text, "pub async fn insert_campaign_diagnostic_tx(")
    if insert:
        for needle, message in (
            ("INSERT INTO campaign_diagnostic", "insert_campaign_diagnostic_tx must insert campaign_diagnostic"),
            ("new.action", "insert_campaign_diagnostic_tx must pin action from the invocation"),
            ("new.input_hash", "insert_campaign_diagnostic_tx must pin input_hash from the invocation"),
            ("new.analyse_action_invocation_id", "insert_campaign_diagnostic_tx must store the analyse invocation id"),
            ("'ok'", "insert_campaign_diagnostic_tx must write outcome 'ok'"),
            ("uq_campaign_diagnostic_invocation", "insert_campaign_diagnostic_tx must map uq_campaign_diagnostic_invocation"),
            ("DiagnosticStoreError::Exists", "insert_campaign_diagnostic_tx must map the unique violation to DiagnosticStoreError::Exists"),
        ):
            if needle not in insert:
                problems.append(message)
    get_fn = fn_block(text, "pub async fn get_campaign_diagnostic_tx(")
    if get_fn and not (
        "tenant_id = $1" in get_fn and "campaign_id = $2" in get_fn
    ):
        problems.append(
            "get_campaign_diagnostic_tx must bind tenant_id and campaign_id"
        )
    list_fn = fn_block(text, "pub async fn list_campaign_diagnostics_tx(")
    if list_fn and not (
        "tenant_id = $1" in list_fn
        and "campaign_id = $2" in list_fn
        and "ORDER BY created_at DESC, id DESC" in list_fn
    ):
        problems.append(
            "list_campaign_diagnostics_tx must be tenant/campaign-scoped newest-first"
        )
    return problems


def test_problems(text):
    problems = []
    if not text.strip():
        return [f"{TESTS} is empty"]
    for tag in ("CDIAG.1", "CDIAG.2", "CDIAG.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{TESTS} must bind @verify={tag}")
    tests = re.findall(r"#\[tokio::test", text)
    if len(tests) < 3:
        problems.append(f"{TESTS} must carry at least three integration tests")
    for name in (
        "campaign.diagnose",
        "campaign.diagnostics_get",
        "campaign.diagnostics_list",
    ):
        if f'"{name}"' not in text:
            problems.append(f"{TESTS} must exercise {name}")
    for needle, message in (
        ("action_invocation_missing", "tests must cover a missing/foreign analyse invocation"),
        ("diagnostic_not_analyse", "tests must cover a non-analyse invocation"),
        ("action_invocation_failed", "tests must cover a failed invocation"),
        ("diagnostic_invocation_predates_campaign", "tests must cover an invocation predating the campaign"),
        ("campaign_diagnostic_exists", "tests must cover the duplicate invocation refusal"),
        ("unknown_field", "tests must prove a caller metric/summary field is refused"),
        ("23503", "tests must cover the composite tenant FK refusal"),
        ("23514", "tests must cover the append-only database refusal"),
        ("relrowsecurity", "tests must assert RLS is enabled"),
        ("relforcerowsecurity", "tests must assert RLS is forced"),
        ("conveyor_actions::registry::registry()", "tests must inspect the closed input schema"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def perf_problems(text):
    problems = []
    if not text.strip():
        return [f"{PERF_DOC} is empty"]
    if "As a campaign owner" not in text or "so that" not in text:
        problems.append(
            f"{PERF_DOC} must carry the BDD user story (As a ... I want ... so that ...)"
        )
    if "Feature: Campaign performance is analysed from recorded facts" not in text:
        problems.append(f"{PERF_DOC} must carry the Feature block")
    for tag in ("CDIAG.1", "CDIAG.2", "CDIAG.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{PERF_DOC} must carry @verify={tag}")
    if text.count("Scenario:") < 3:
        problems.append(
            f"{PERF_DOC} must carry three @verify Scenario blocks"
        )
    for keyword in ("Given", "When", "Then"):
        if keyword not in text:
            problems.append(f"{PERF_DOC} Gherkin must use {keyword}")
    for needle, message in (
        ("campaign.diagnose", "documentation must name campaign.diagnose"),
        ("campaign.diagnostics_get", "documentation must name campaign.diagnostics_get"),
        ("campaign.diagnostics_list", "documentation must name campaign.diagnostics_list"),
        (
            "migrations/0255_campaign_diagnostics.sql",
            "documentation must name migration 0255",
        ),
        ("campaign_diagnostic", "documentation must name the campaign_diagnostic table"),
        ("analyse.*", "documentation must name the analyse.* provenance requirement"),
        ("provenance", "documentation must record provenance"),
    ):
        if needle not in text:
            problems.append(f"{PERF_DOC}: {message}")
    if "live-pending" not in text:
        problems.append(
            f"{PERF_DOC} must keep every live clause live-pending"
        )
    if "live-verified" in text or "live complete" in text:
        problems.append(
            f"{PERF_DOC} must not claim a live-verified or live-complete clause"
        )
    return problems


def wave_d_problems(text):
    problems = []
    if not text.strip():
        return [f"{WAVE_D} is empty"]
    row = re.search(r"^\| \*\*D5\*\* \|.*$", text, re.M)
    if not row:
        problems.append(f"{WAVE_D} must keep the D5 row")
    else:
        for needle in (
            "campaign.diagnose",
            "campaign.diagnostics_get",
            "campaign.diagnostics_list",
            "0255_campaign_diagnostics.sql",
            "live-pending",
        ):
            if needle not in row.group(0):
                problems.append(
                    f"{WAVE_D} D5 row must name {needle}"
                )
    section = re.search(
        r"### D5 — diagnostics measurement tied to the campaign(.*?)\n### ",
        text,
        re.S,
    )
    if not section:
        problems.append(f"{WAVE_D} must keep the D5 diagnostics section")
    else:
        body = section.group(1)
        for needle, message in (
            ("campaign.diagnose", "wave-d D5 must name campaign.diagnose"),
            ("campaign.diagnostics_get", "wave-d D5 must name campaign.diagnostics_get"),
            ("campaign.diagnostics_list", "wave-d D5 must name campaign.diagnostics_list"),
            (
                "0255_campaign_diagnostics.sql",
                "wave-d D5 must name 0255_campaign_diagnostics.sql",
            ),
            ("campaign_diagnostic", "wave-d D5 must name campaign_diagnostic"),
            ("analyse.*", "wave-d D5 must name the analyse.* provenance"),
            ("live-pending", "wave-d D5 must keep the live run live-pending"),
        ):
            if needle not in body:
                problems.append(f"{WAVE_D}: {message}")
        for forbidden in ("live-verified",):
            if forbidden in body:
                problems.append(
                    f"{WAVE_D} D5 must not claim {forbidden}"
                )
    if "merqi_campaign_diagnostics.sh CDIAG.1" not in text:
        problems.append(
            f"{WAVE_D} verification must include merqi_campaign_diagnostics.sh CDIAG.1"
        )
    return problems


def base_errors(data):
    if TAG == "CDIAG.1":
        return migration_problems(data[MIGRATION])
    if TAG == "CDIAG.2":
        return (
            action_problems(data[ACTIONS])
            + store_problems(data[STORE])
            + test_problems(data[TESTS])
        )
    return perf_problems(data[PERF_DOC]) + wave_d_problems(data[WAVE_D])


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

if TAG == "CDIAG.1":
    fixtures = [
        (
            "RLS enable dropped",
            "ENABLE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign_diagnostic ENABLE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "RLS force dropped",
            "FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign_diagnostic FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "tenant policy dropped",
            "tenant_isolation policy",
            replace_in(
                MIGRATION,
                "CREATE POLICY tenant_isolation ON campaign_diagnostic FOR ALL",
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
            "invocation FK single-column",
            "composite tenant FK to action_invocation",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, analyse_action_invocation_id)",
                "FOREIGN KEY (analyse_action_invocation_id)",
            ),
        ),
        (
            "campaign tenant key dropped",
            "campaign_tenant_id_key",
            replace_in(
                MIGRATION,
                "ADD CONSTRAINT campaign_tenant_id_key UNIQUE (tenant_id, id)",
                "ADD CONSTRAINT campaign_tenant_id_key UNIQUE (id)",
            ),
        ),
        (
            "invocation unique index not unique",
            "unique invocation index",
            replace_in(
                MIGRATION,
                "CREATE UNIQUE INDEX uq_campaign_diagnostic_invocation",
                "CREATE INDEX uq_campaign_diagnostic_invocation",
            ),
        ),
        (
            "append-only trigger removed",
            "append-only BEFORE UPDATE OR DELETE trigger",
            replace_in(
                MIGRATION,
                "CREATE TRIGGER campaign_diagnostic_append_only",
                "-- trigger removed",
            ),
        ),
        (
            "analyse provenance guard weakened",
            "analyse.%",
            replace_in(
                MIGRATION,
                "CHECK (action LIKE 'analyse.%')",
                "CHECK (action LIKE '%')",
            ),
        ),
        (
            "destructive DROP added",
            "expand-only",
            regex_in(MIGRATION, r"\Z", "\nDROP TABLE campaign;\n"),
        ),
        (
            "summary column removed",
            "lacks column summary",
            regex_in(
                MIGRATION,
                r"\n\s*summary\s+text NOT NULL CHECK \(btrim\(summary\) <> ''\),",
                "",
            ),
        ),
    ]
    summary = (
        "migration 0255 defines tenant-scoped append-only campaign_diagnostic "
        "(RLS ENABLE+FORCE, tenant_isolation policy, composite tenant FKs to campaign/"
        "action_invocation, unique (tenant_id, analyse_action_invocation_id), append-only "
        "trigger, pinned analyse.* provenance, measured counts + summary) and is expand-only"
    )
elif TAG == "CDIAG.2":
    fixtures = [
        (
            "analyse guard dropped",
            "analyse.* invocation",
            replace_in(ACTIONS, '.starts_with("analyse.")', '.starts_with("")'),
        ),
        (
            "outcome ok guard dropped",
            'outcome != "ok"',
            replace_in(
                ACTIONS, 'invocation.outcome != "ok"', 'invocation.outcome == "never"'
            ),
        ),
        (
            "caller metric field injected",
            "caller-supplied metric",
            insert_struct(ACTIONS, "CampaignDiagnoseIn", "    pub metric: Value,"),
        ),
        (
            "tenant-scoped campaign read dropped",
            "read the campaign tenant-scoped",
            replace_in(
                ACTIONS,
                "get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)",
                "get_campaign_tx(&mut *tx, ctx.tenant, Uuid::nil())",
            ),
        ),
        (
            "duplicate refusal code changed",
            "campaign_diagnostic_exists",
            replace_in(
                ACTIONS, '"campaign_diagnostic_exists"', '"campaign_diag_dup"'
            ),
        ),
        (
            "missing invocation refusal code dropped",
            "action_invocation_missing",
            replace_in(ACTIONS, '"action_invocation_missing"', '"missing_inv"'),
        ),
        (
            "store handover source dropped",
            "lead_handover",
            replace_in(
                STORE, "JOIN lead_handover h", "JOIN lead_handover_missing h"
            ),
        ),
        (
            "pinned invocation action dropped",
            "pin action from the invocation",
            replace_in(STORE, "bind(new.action)", 'bind("fabricated")'),
        ),
        (
            "diagnostics_get read scope lightened",
            'campaign.diagnostics_get declaration must carry scopes = ["cards:read"]',
            regex_in(
                ACTIONS,
                r'(name = "campaign\.diagnostics_get",\s+version = 1,\s+kind = "internal",\s+)'
                r'scopes = \["cards:read"\]',
                r'\1scopes = ["cards:write"]',
            ),
        ),
        (
            "refusal test assertion dropped",
            "tests must cover a non-analyse invocation",
            replace_in(TESTS, "diagnostic_not_analyse", "diagnostic_other"),
        ),
    ]
    summary = (
        "campaign.diagnose/get/list extend the campaign.* family: diagnose takes only "
        "campaign_id + analyse_action_invocation_id, refuses missing/foreign/failed/non-analyse/"
        "predating invocations and foreign/absent campaigns before writing, pins provenance, "
        "measures read-time counts in the store, maps duplicates to 409 "
        "campaign_diagnostic_exists and scopes reads to the tenant; tests bind CDIAG.1-3"
    )
else:
    fixtures = [
        (
            "perf @verify tag removed",
            "@verify=CDIAG.2",
            replace_in(PERF_DOC, "@verify=CDIAG.2", "@verify=REMOVED"),
        ),
        (
            "perf live-pending upgraded",
            "live-pending",
            replace_in(PERF_DOC, "live-pending", "live-verified"),
        ),
        (
            "perf user story removed",
            "BDD user story",
            replace_in(PERF_DOC, "As a campaign owner", "Campaign owner"),
        ),
        (
            "perf action name removed",
            "name campaign.diagnose",
            replace_in(PERF_DOC, "campaign.diagnose", "campaign.unknown"),
        ),
        (
            "perf provenance claim removed",
            "record provenance",
            replace_in(PERF_DOC, "provenance", "origin"),
        ),
        (
            "perf scenario removed",
            "three @verify Scenario blocks",
            regex_in(PERF_DOC, r"Scenario:", "Case:"),
        ),
        (
            "wave-d D5 action removed",
            "wave-d D5 must name campaign.diagnose",
            replace_in(WAVE_D, "campaign.diagnose", "campaign.unknown"),
        ),
        (
            "wave-d D5 live-pending upgraded",
            "wave-d D5 must keep the live run live-pending",
            replace_in(WAVE_D, "live-pending", "done"),
        ),
        (
            "wave-d D5 migration removed",
            "0255_campaign_diagnostics.sql",
            replace_in(WAVE_D, "0255_campaign_diagnostics.sql", "removed.sql"),
        ),
        (
            "wave-d verification command removed",
            "verification must include merqi_campaign_diagnostics.sh CDIAG.1",
            replace_in(WAVE_D, "merqi_campaign_diagnostics.sh CDIAG.1", "removed"),
        ),
    ]
    summary = (
        "docs record the local campaign-scoped diagnostics with provenance and BDD story/"
        "Gherkin CDIAG.1-3, with every live clause live-pending (no live diagnostic, document "
        "or performance run claimed)"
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
  CDIAG.1 | CDIAG.2 | CDIAG.3) run_check "$scenario" ;;
  "")
    run_check CDIAG.1
    run_check CDIAG.2
    run_check CDIAG.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_campaign_diagnostics.sh CDIAG.1|CDIAG.2|CDIAG.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_campaign_diagnostics: FAIL" >&2
  exit 1
fi
