#!/usr/bin/env bash
# WP-M5B-M4 — campaign-performance governed documents and QC findings read model.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.1
#   bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.2
#   bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.3
#   bash scripts/ci/tests/merqi_campaign_performance.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: CPERF.<n> ...` / `FAIL: CPERF.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. Negative fixtures mutate the real file contents in
# memory only and require each tampered migration/action/store/test/doc fixture to be refused
# for the intended reason.
#
# @verify=CPERF.1 migration 0261 adds the additive document_tenant_id_key and the append-only
#                 campaign_performance_report table (tenant-scoped FKs to campaign and document,
#                 ENABLE+FORCE RLS, tenant_isolation policy, unique (tenant_id, document_id),
#                 period shape, measured/unmeasured counts, payload, append-only trigger) and is
#                 expand-only; negative fixtures (dropped RLS/policy, single-column FK, dropped
#                 document key, dropped trigger, removed column, destructive DROP) are refused.
# @verify=CPERF.2 campaign_performance.rs declares campaign.performance_generate (closed input
#                 campaign_id/period_start/period_end, no caller metric/summary),
#                 campaign.performance_report_get/list and campaign.qc_findings_get; the generate
#                 handler composes the document from campaign_diagnostic rows in the window via
#                 create_document_tx and inserts the append-only report row, every figure carries
#                 its source and absent sources are unmeasured/never estimated; the QC read joins
#                 the campaign project anchor to run_step produce.qc output and marks absent
#                 linkage unmeasured; store queries bind tenant_id; tests bind CPERF.1-3.
#                 Negative fixtures (caller metric injected, estimation allowed, source fields
#                 dropped, tenant scope dropped, document store call removed, QC linkage/tenant
#                 dropped, read scope lightened, refusal test dropped) are refused.
# @verify=CPERF.3 docs record the local governed performance document generator and the QC
#                 findings read model with BDD story, Gherkin @verify=CPERF.1..CPERF.3, sources
#                 and window, no_estimation/unmeasured, linkage basis and live-pending clauses
#                 (no live performance/document/discovery claim); negative fixtures (dropped
#                 @verify tag, live-pending upgraded to live-verified, dropped story/action/
#                 migration/table/unmeasured/linkage/scenario) are refused.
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
if TAG not in ("CPERF.1", "CPERF.2", "CPERF.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0261_campaign_performance_discovery.sql"
MIGRATION_QC = "migrations/0282_produce_qc_result.sql"
ACTIONS = "crates/actions/src/campaign_performance.rs"
PRODUCE_QC = "crates/actions/src/produce/qc.rs"
STORE = "crates/store/src/campaign_performance.rs"
QC_STORE = "crates/store/src/qc_read.rs"
TESTS = "crates/actions/tests/campaign_performance.rs"
PERF_DOC = "docs/plans/merqi/M5B/acceptance/performance.md"
QC_DOC = "docs/plans/merqi/M5B/acceptance/qc.md"

REQUIRED_FILES = {
    "CPERF.1": [MIGRATION],
    "CPERF.2": [ACTIONS, PRODUCE_QC, STORE, QC_STORE, MIGRATION_QC, TESTS],
    "CPERF.3": [PERF_DOC, QC_DOC],
}

EXPECTED_REPORT_COLUMNS = [
    "id",
    "tenant_id",
    "campaign_id",
    "document_id",
    "period_start",
    "period_end",
    "diagnostic_count",
    "measured_count",
    "unmeasured_count",
    "payload",
    "created_by",
    "created_at",
]

EXPECTED_ACTIONS = [
    "campaign.performance_generate",
    "campaign.performance_report_get",
    "campaign.performance_report_list",
    "campaign.qc_findings_get",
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
    table = re.search(
        r"CREATE TABLE campaign_performance_report\s*\((.*?)\n\);", text, re.S
    )
    if not table:
        problems.append("migration must CREATE TABLE campaign_performance_report")
        body = ""
    else:
        body = table.group(1)
    for column in EXPECTED_REPORT_COLUMNS:
        if not re.search(rf"^\s*{column}\s+", body, re.M):
            problems.append(f"campaign_performance_report lacks column {column}")
    if not has(
        text,
        r"ALTER TABLE document\s+ADD CONSTRAINT document_tenant_id_key UNIQUE \(tenant_id, id\)",
    ):
        problems.append(
            "migration must add the additive document_tenant_id_key UNIQUE (tenant_id, id)"
        )
    if not has(
        text,
        r"ALTER TABLE campaign_performance_report\s+ENABLE ROW LEVEL SECURITY",
    ):
        problems.append("campaign_performance_report must ENABLE ROW LEVEL SECURITY")
    if not has(
        text,
        r"ALTER TABLE campaign_performance_report\s+FORCE ROW LEVEL SECURITY",
    ):
        problems.append("campaign_performance_report must FORCE ROW LEVEL SECURITY")
    if not has(
        text,
        r"CREATE POLICY tenant_isolation ON campaign_performance_report\s+FOR ALL\s+"
        r"USING \(tenant_id = app_current_tenant\(\)\)\s+"
        r"WITH CHECK \(tenant_id = app_current_tenant\(\)\)",
    ):
        problems.append(
            "campaign_performance_report needs a tenant_isolation policy on app_current_tenant()"
        )
    if not has(
        text,
        r"FOREIGN KEY \(tenant_id, campaign_id\)\s+REFERENCES campaign \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_performance_report needs a composite tenant FK to campaign (tenant_id, id)"
        )
    if not has(
        text,
        r"FOREIGN KEY \(tenant_id, document_id\)\s+REFERENCES document \(tenant_id, id\)",
    ):
        problems.append(
            "campaign_performance_report needs a composite tenant FK to document (tenant_id, id)"
        )
    if not has(
        text,
        r"UNIQUE \(tenant_id, document_id\)",
    ):
        problems.append(
            "campaign_performance_report needs a unique (tenant_id, document_id) key"
        )
    if not has(text, r"campaign_performance_report_period_shape\s+CHECK \(period_end >= period_start\)"):
        problems.append(
            "campaign_performance_report needs the period shape check period_end >= period_start"
        )
    if not has(
        text,
        r"CREATE FUNCTION refuse_campaign_performance_report_rewrite\(\) RETURNS trigger",
    ):
        problems.append(
            "campaign_performance_report needs the refuse_campaign_performance_report_rewrite trigger function"
        )
    if not has(
        text,
        r"CREATE TRIGGER campaign_performance_report_append_only\s+"
        r"BEFORE UPDATE OR DELETE ON campaign_performance_report\s+"
        r"FOR EACH ROW\s+EXECUTE FUNCTION refuse_campaign_performance_report_rewrite\(\)",
    ):
        problems.append(
            "campaign_performance_report needs the append-only BEFORE UPDATE OR DELETE trigger campaign_performance_report_append_only"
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
    if "campaign.performance_generate" in decls:
        decl = decls["campaign.performance_generate"]
        for expected in (
            'scopes = ["cards:write"]',
            'effect = "write"',
            "idempotent = false",
            'tenancy = "tenant"',
        ):
            if expected not in decl:
                problems.append(
                    f"campaign.performance_generate declaration must carry {expected}"
                )
    for name in (
        "campaign.performance_report_get",
        "campaign.performance_report_list",
        "campaign.qc_findings_get",
    ):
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
    struct = re.search(
        r"pub struct CampaignPerformanceGenerateIn\s*\{(.*?)\n\}", text, re.S
    )
    if not struct:
        problems.append(f"{ACTIONS} must define CampaignPerformanceGenerateIn")
    else:
        body = struct.group(1)
        for field in ("campaign_id", "period_start", "period_end"):
            if not re.search(rf"\bpub {field}:\s*[^,]+", body):
                problems.append(
                    f"CampaignPerformanceGenerateIn must declare pub {field}"
                )
        if re.search(
            r"\bpub\s+(metric|metrics|measures|summary|cost_usd|leads_count|"
            r"consented_count|qualified_count|handovers_count|conversions|"
            r"inference_calls|figures|sources|unmeasured)\s*:",
            body,
        ):
            problems.append(
                "CampaignPerformanceGenerateIn must not accept any caller-supplied metric, figure, summary, source or count field"
            )
        if "deny_unknown_fields" not in text[: struct.start()][-120:]:
            problems.append(
                "CampaignPerformanceGenerateIn must carry serde(deny_unknown_fields)"
            )
    generate = fn_block(text, "async fn campaign_performance_generate(")
    if not generate:
        problems.append(f"{ACTIONS} must define the campaign_performance_generate handler")
    else:
        checks = [
            (
                "get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)",
                "campaign.performance_generate must read the campaign tenant-scoped",
            ),
            (
                '"performance_period_invalid"',
                "campaign.performance_generate must refuse an invalid window with performance_period_invalid",
            ),
            (
                "list_campaign_diagnostics_in_window_tx(",
                "campaign.performance_generate must read campaign_diagnostic rows in the window from the store",
            ),
            (
                "PERFORMANCE_REPORT_DOCUMENT_KIND",
                "campaign.performance_generate must use the governed meta kind PERFORMANCE_REPORT_DOCUMENT_KIND",
            ),
            (
                '"no campaign_diagnostic row inside the requested window"',
                "campaign.performance_generate must record absent diagnostics as unmeasured with its reason",
            ),
            (
                '"no_estimation": true',
                "campaign.performance_generate payload must carry no_estimation true",
            ),
            (
                '"input_hash": diagnostic.input_hash',
                "every figure source must carry the pinned invocation input_hash",
            ),
            (
                '"measured_table": measured_table',
                "every figure source must carry the measured table and basis",
            ),
            (
                "create_document_tx(",
                "campaign.performance_generate must store the governed document through create_document_tx",
            ),
            (
                "write_document_revision_tx(",
                "campaign.performance_generate must write the document revision",
            ),
            (
                "emit_document_event(",
                "campaign.performance_generate must emit the document.created event",
            ),
            (
                "insert_campaign_performance_report_tx(",
                "campaign.performance_generate must insert the append-only report row through insert_campaign_performance_report_tx",
            ),
            (
                "ctx.tenant",
                "campaign.performance_generate must bind ctx.tenant",
            ),
        ]
        for needle, message in checks:
            if needle not in generate:
                problems.append(message)
    for name, handler in (
        ("campaign.performance_report_get", "async fn campaign_performance_report_get("),
        ("campaign.performance_report_list", "async fn campaign_performance_report_list("),
        ("campaign.qc_findings_get", "async fn campaign_qc_findings_get("),
    ):
        if not fn_block(text, handler):
            problems.append(f"{ACTIONS} must define the {name} handler")
    qc = fn_block(text, "async fn campaign_qc_findings_get(")
    if qc:
        for needle, message in (
            (
                "get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)",
                "campaign.qc_findings_get must read the campaign tenant-scoped",
            ),
            (
                "list_project_qc_steps_tx(",
                "campaign.qc_findings_get must read recorded produce.qc run steps through list_project_qc_steps_tx",
            ),
            (
                "QC_LINKAGE_BASIS",
                "campaign.qc_findings_get must report the linkage basis",
            ),
            (
                '"unmeasured"',
                "campaign.qc_findings_get must mark absent linkage or steps unmeasured",
            ),
            (
                '"campaign has no project anchor; no project runs can be linked to produce.qc steps"',
                "campaign.qc_findings_get must record an unanchored campaign as unmeasured with its reason",
            ),
            (
                '"no produce.qc run_step exists in the campaign project\'s runs; nothing to report"',
                "campaign.qc_findings_get must record absent produce.qc steps as unmeasured with its reason",
            ),
            (
                "list_direct_qc_results_tx(",
                "campaign.qc_findings_get must read direct produce.qc results through list_direct_qc_results_tx",
            ),
            (
                '"table": "produce_qc_result"',
                "campaign.qc_findings_get must name produce_qc_result as the direct-invocation source",
            ),
            (
                '"table": "run_step"',
                "campaign.qc_findings_get must name run_step.output as the per-step source",
            ),
            (
                "ctx.tenant",
                "campaign.qc_findings_get must bind ctx.tenant",
            ),
        ):
            if needle not in qc:
                problems.append(message)
    if 'campaign.project_id = run.project_id' not in text:
        problems.append(
            "campaign.qc_findings_get must state the linkage basis campaign.project_id = run.project_id"
        )
    return problems


def store_problems(text):
    problems = []
    for function in (
        "list_campaign_diagnostics_in_window_tx",
        "insert_campaign_performance_report_tx",
        "get_campaign_performance_report_tx",
        "list_campaign_performance_reports_tx",
    ):
        if not has(text, rf"pub async fn {function}\("):
            problems.append(f"{STORE} must define pub async fn {function}")
    window = fn_block(text, "pub async fn list_campaign_diagnostics_in_window_tx(")
    if window:
        for needle, message in (
            ("FROM campaign_diagnostic", "list_campaign_diagnostics_in_window_tx must read campaign_diagnostic"),
            ("tenant_id = $1", "list_campaign_diagnostics_in_window_tx must bind tenant_id"),
            ("campaign_id = $2", "list_campaign_diagnostics_in_window_tx must scope to the campaign"),
            ("period_start >= $3", "list_campaign_diagnostics_in_window_tx must select diagnostic.period_start >= period_start"),
            ("period_end <= $4", "list_campaign_diagnostics_in_window_tx must select diagnostic.period_end <= period_end"),
            ("ORDER BY period_end DESC, created_at DESC, id DESC", "list_campaign_diagnostics_in_window_tx must order deterministically"),
        ):
            if needle not in window and needle not in text:
                problems.append(message)
    insert = fn_block(text, "pub async fn insert_campaign_performance_report_tx(")
    if insert:
        for needle, message in (
            ("INSERT INTO campaign_performance_report", "insert_campaign_performance_report_tx must insert campaign_performance_report"),
            ("new.document_id", "insert_campaign_performance_report_tx must store the document id"),
            ("new.payload", "insert_campaign_performance_report_tx must store the measured payload"),
            ("tenant_id, campaign_id, document_id", "insert_campaign_performance_report_tx must bind tenant and campaign"),
        ):
            if needle not in insert:
                problems.append(message)
    get_fn = fn_block(text, "pub async fn get_campaign_performance_report_tx(")
    if get_fn and not (
        "tenant_id = $1" in get_fn and "campaign_id = $2" in get_fn and "id = $3" in get_fn
    ):
        problems.append(
            "get_campaign_performance_report_tx must bind tenant_id, campaign_id and id"
        )
    list_fn = fn_block(text, "pub async fn list_campaign_performance_reports_tx(")
    if list_fn and not (
        "tenant_id = $1" in list_fn
        and "campaign_id = $2" in list_fn
        and "ORDER BY created_at DESC, id DESC" in list_fn
    ):
        problems.append(
            "list_campaign_performance_reports_tx must be tenant/campaign-scoped newest-first"
        )
    if "SELECT id, campaign_id" not in text or "FROM campaign_diagnostic" not in text:
        problems.append(
            "list_campaign_diagnostics_in_window_tx must select campaign_diagnostic columns tenant-scoped"
        )
    return problems


def migration_qc_problems(text):
    problems = []
    if not text.strip():
        return [f"{MIGRATION_QC} is empty"]
    table = re.search(
        r"CREATE TABLE produce_qc_result\s*\((.*?)\n\);", text, re.S
    )
    if not table:
        problems.append(f"{MIGRATION_QC} must CREATE TABLE produce_qc_result")
        body = ""
    else:
        body = table.group(1)
    for column in (
        "id",
        "tenant_id",
        "project_id",
        "action",
        "request_id",
        "actor_id",
        "verdict",
        "findings",
        "evidence",
        "decks",
        "created_at",
    ):
        if not re.search(rf"^\s*{column}\s+", body, re.M):
            problems.append(f"produce_qc_result lacks column {column}")
    for needle, message in (
        ("CHECK (verdict IN ('pass', 'fail'))", "produce_qc_result needs the pass/fail verdict check"),
        ("jsonb_typeof(findings) = 'array'", "produce_qc_result needs the findings array check"),
        ("jsonb_typeof(evidence) = 'array'", "produce_qc_result needs the evidence array check"),
        ("jsonb_typeof(decks) = 'array'", "produce_qc_result needs the decks array check"),
    ):
        if needle not in text:
            problems.append(message)
    if not has(
        text,
        r"ALTER TABLE produce_qc_result\s+ENABLE ROW LEVEL SECURITY",
    ):
        problems.append("produce_qc_result must ENABLE ROW LEVEL SECURITY")
    if not has(
        text,
        r"ALTER TABLE produce_qc_result\s+FORCE ROW LEVEL SECURITY",
    ):
        problems.append("produce_qc_result must FORCE ROW LEVEL SECURITY")
    if not has(
        text,
        r"CREATE POLICY tenant_isolation ON produce_qc_result\s+FOR ALL\s+"
        r"USING \(tenant_id = app_current_tenant\(\)\)\s+"
        r"WITH CHECK \(tenant_id = app_current_tenant\(\)\)",
    ):
        problems.append(
            "produce_qc_result needs a tenant_isolation policy on app_current_tenant()"
        )
    if not has(
        text,
        r"FOREIGN KEY \(tenant_id, project_id\)\s+REFERENCES project \(tenant_id, id\)",
    ):
        problems.append(
            "produce_qc_result needs a composite tenant FK to project (tenant_id, id)"
        )
    if not has(
        text,
        r"FOREIGN KEY \(tenant_id\)\s+REFERENCES tenant \(id\)",
    ):
        problems.append("produce_qc_result needs a tenant FK to tenant (id)")
    if not has(
        text,
        r"CREATE FUNCTION refuse_produce_qc_result_rewrite\(\) RETURNS trigger",
    ):
        problems.append(
            "produce_qc_result needs the refuse_produce_qc_result_rewrite trigger function"
        )
    if not has(
        text,
        r"CREATE TRIGGER produce_qc_result_append_only\s+"
        r"BEFORE UPDATE OR DELETE ON produce_qc_result\s+"
        r"FOR EACH ROW\s+EXECUTE FUNCTION refuse_produce_qc_result_rewrite\(\)",
    ):
        problems.append(
            "produce_qc_result needs the append-only BEFORE UPDATE OR DELETE trigger produce_qc_result_append_only"
        )
    if re.search(r"\bDROP\s+(TABLE|COLUMN|CONSTRAINT)\b", text, re.I):
        problems.append("migration is not expand-only: DROP found")
    if re.search(r"\bTRUNCATE\b", text, re.I):
        problems.append("migration is not expand-only: TRUNCATE found")
    if re.search(r"\bDELETE FROM\b", text, re.I):
        problems.append("migration is not expand-only: DELETE FROM found")
    return problems


def qc_action_problems(text):
    problems = []
    if not text.strip():
        return [f"{PRODUCE_QC} is empty"]
    for needle, message in (
        ("pub jobs: Vec<Uuid>", "produce.qc must keep its media jobs: Vec<Uuid> input"),
        ("pub deck_documents: Vec<Uuid>", "produce.qc must accept deck_documents: Vec<Uuid>"),
        (
            "pub deck_requirements: QcDeckRequirements",
            "produce.qc must accept deck_requirements: QcDeckRequirements",
        ),
        ("pub min_slides: Option<u32>", "QcDeckRequirements must declare min_slides"),
        ("pub max_slides: Option<u32>", "QcDeckRequirements must declare max_slides"),
        ("pub decks: Vec<QcDeckEvidenceOut>", "produce.qc output must carry QcDeckEvidenceOut decks"),
        ('"slides_below_min"', "produce.qc must report slides_below_min"),
        ('"slides_above_max"', "produce.qc must report slides_above_max"),
        ('"not_measured"', "produce.qc must report not_measured"),
        ('"unsupported_evidence"', "produce.qc must report unsupported_evidence"),
        ('"evidence_unavailable"', "produce.qc must report evidence_unavailable"),
        (
            'fetch_bytes(&mut *tx, ctx.tenant, *document_id, "produce.qc")',
            "produce.qc must read stored deck bytes through fetch_bytes",
        ),
        ("project_exists_tx(", "produce.qc must validate project_id tenant-scoped"),
        (
            "insert_direct_qc_result_tx(",
            "produce.qc must persist direct invocation results through insert_direct_qc_result_tx",
        ),
        (
            ".and_then(|usage| usage.run_step_id)",
            "produce.qc must skip direct persistence inside a procedure step (run_step_id)",
        ),
    ):
        if needle not in text:
            problems.append(message)
    if "deck_documents" not in text or "EVIDENCE_KINDS" not in text:
        problems.append("produce.qc must keep media EVIDENCE_KINDS and add deck_documents")
    return problems


def qc_store_problems(text):
    problems = []
    if not has(text, r"pub async fn list_project_qc_steps_tx\("):
        problems.append(f"{QC_STORE} must define pub async fn list_project_qc_steps_tx")
    for needle, message in (
        ("FROM run_step rs", "qc_read must read run_step"),
        ("JOIN run r ON r.tenant_id = rs.tenant_id AND r.id = rs.run_id", "qc_read must join run tenant-scoped"),
        ("rs.tenant_id = $1", "qc_read must bind run_step tenant_id"),
        ("r.project_id = $2", "qc_read must scope to the campaign project anchor"),
        ("rs.action = 'produce.qc'", "qc_read must filter run_step.action = 'produce.qc'"),
        ("rs.output->>'verdict'", "qc_read must read the verdict from run_step.output"),
        ("rs.output->'findings'", "qc_read must read findings from run_step.output"),
        ("COALESCE(rs.output->'decks'", "qc_read must read decks from run_step.output"),
        ("ORDER BY r.created_at DESC", "qc_read must return newest run first"),
        ("INSERT INTO produce_qc_result", "qc_read must insert into produce_qc_result"),
        ("FROM produce_qc_result", "qc_read must read produce_qc_result"),
        ("WHERE tenant_id = $1", "qc_read direct select must bind tenant_id"),
        (
            "AND ($2::uuid IS NULL OR project_id = $2)",
            "qc_read direct select must bind the optional project filter",
        ),
        ("ORDER BY created_at DESC, id DESC", "qc_read must return direct results newest first"),
    ):
        if needle not in text:
            problems.append(message)
    for function in ("insert_direct_qc_result_tx", "list_direct_qc_results_tx"):
        if not has(text, rf"pub async fn {function}\("):
            problems.append(f"{QC_STORE} must define pub async fn {function}")
    return problems


def test_problems(text):
    problems = []
    if not text.strip():
        return [f"{TESTS} is empty"]
    for tag in ("CPERF.1", "CPERF.2", "CPERF.3"):
        if f"@verify={tag}" not in text:
            problems.append(f"{TESTS} must bind @verify={tag}")
    tests = re.findall(r"#\[tokio::test", text)
    if len(tests) < 3:
        problems.append(f"{TESTS} must carry at least three integration tests")
    for name in EXPECTED_ACTIONS:
        if f'"{name}"' not in text:
            problems.append(f"{TESTS} must exercise {name}")
    for needle, message in (
        ("unknown_field", "tests must prove a caller metric/summary field is refused"),
        ("performance_period_invalid", "tests must cover an invalid window refusal"),
        ("no campaign_diagnostic row inside the requested window", "tests must cover the unmeasured diagnostic reason"),
        ("campaign.project_id = run.project_id", "tests must assert the QC linkage basis"),
        ("no project anchor", "tests must cover the unanchored campaign QC unmeasured case"),
        ("no produce.qc run_step", "tests must cover the absent QC step unmeasured case"),
        ("direct_result_count", "tests must cover the direct-invocation result read model"),
        ("23514", "tests must cover the append-only report refusal"),
        ("relrowsecurity", "tests must assert RLS is enabled"),
        ("relforcerowsecurity", "tests must assert RLS is forced"),
        ("conveyor_actions::registry::registry()", "tests must inspect the closed input schema"),
        ("campaign_performance_report", "tests must check the stored report row/document"),
        ("no_estimation", "tests must check the no_estimation payload flag"),
        ("produce_qc_result", "tests must cover the direct produce.qc result persistence"),
        ("list_direct_qc_results_tx", "tests must read direct results through the read model"),
        ("deck_documents", "tests must cover deck-output QC persistence"),
        ("run_step_id", "tests must cover the procedure-step direct-persistence skip"),
    ):
        if needle not in text:
            problems.append(message)
    return problems


def perf_doc_problems(text):
    problems = []
    if not text.strip():
        return [f"{PERF_DOC} is empty"]
    if "As a campaign owner" not in text or "so that" not in text:
        problems.append(
            f"{PERF_DOC} must carry the BDD user story (As a ... I want ... so that ...)"
        )
    if "Feature: Campaign performance is analysed from recorded facts" not in text:
        problems.append(f"{PERF_DOC} must carry the Feature block")
    for tag in ("CDIAG.1", "CDIAG.2", "CDIAG.3", "CPERF.1", "CPERF.2"):
        if f"@verify={tag}" not in text:
            problems.append(f"{PERF_DOC} must carry @verify={tag}")
    if text.count("Scenario:") < 5:
        problems.append(f"{PERF_DOC} must carry the CDIAG and CPERF Scenario blocks")
    for keyword in ("Given", "When", "Then"):
        if keyword not in text:
            problems.append(f"{PERF_DOC} Gherkin must use {keyword}")
    for needle, message in (
        ("campaign.performance_generate", "documentation must name campaign.performance_generate"),
        ("campaign.performance_report_get", "documentation must name campaign.performance_report_get"),
        ("campaign.performance_report_list", "documentation must name campaign.performance_report_list"),
        ("migrations/0261_campaign_performance_discovery.sql", "documentation must name migration 0261"),
        ("campaign_performance_report", "documentation must name the campaign_performance_report table"),
        ("no_estimation", "documentation must name the no_estimation rule"),
        ("unmeasured", "documentation must record unmeasured absences"),
        ("create_document_tx", "documentation must name the document store path"),
        ("CPERF.3", "documentation must reference the QC findings read model CPERF.3"),
        ("campaign.diagnose", "documentation must keep campaign.diagnose"),
        ("migrations/0255_campaign_diagnostics.sql", "documentation must keep migration 0255"),
    ):
        if needle not in text:
            problems.append(f"{PERF_DOC}: {message}")
    if "live-pending" not in text:
        problems.append(f"{PERF_DOC} must keep every live clause live-pending")
    if "live-verified" in text or "live complete" in text or "live-complete" in text:
        problems.append(
            f"{PERF_DOC} must not claim a live-verified or live-complete clause"
        )
    return problems


def qc_doc_problems(text):
    problems = []
    if not text.strip():
        return [f"{QC_DOC} is empty"]
    if "As a campaign owner" not in text or "so that" not in text:
        problems.append(
            f"{QC_DOC} must carry the BDD user story (As a ... I want ... so that ...)"
        )
    if "Feature: QC findings are reachable from the campaign record" not in text:
        problems.append(f"{QC_DOC} must carry the QC findings Feature block")
    if "@verify=CPERF.3" not in text:
        problems.append(f"{QC_DOC} must carry @verify=CPERF.3")
    if "Scenario:" not in text:
        problems.append(f"{QC_DOC} must carry the CPERF.3 Scenario block")
    for keyword in ("Given", "When", "Then"):
        if keyword not in text:
            problems.append(f"{QC_DOC} Gherkin must use {keyword}")
    for needle, message in (
        ("campaign.qc_findings_get", "documentation must name campaign.qc_findings_get"),
        ("campaign.project_id = run.project_id", "documentation must name the linkage basis campaign.project_id = run.project_id"),
        ("run_step.output", "documentation must name run_step.output as the recorded verdict/findings"),
        ("unmeasured", "documentation must record unmeasured sources"),
        ("no project anchor", "documentation must name the unanchored campaign reason"),
        ("produce.qc", "documentation must keep produce.qc"),
        ("0282_produce_qc_result.sql", "documentation must name migration 0282"),
        ("produce_qc_result", "documentation must name the produce_qc_result table"),
        ("deck_documents", "documentation must name the deck_documents input"),
        ("QcDeckRequirements", "documentation must name QcDeckRequirements"),
        ("min_slides", "documentation must name min_slides"),
        ("max_slides", "documentation must name max_slides"),
        ("list_direct_qc_results_tx", "documentation must name the direct read model"),
        ("slides_below_min", "documentation must name slides_below_min"),
        ("unsupported_evidence", "documentation must name unsupported_evidence"),
        ("evidence_unavailable", "documentation must name evidence_unavailable"),
    ):
        if needle not in text:
            problems.append(f"{QC_DOC}: {message}")
    if "live-pending" not in text:
        problems.append(f"{QC_DOC} must keep every live clause live-pending")
    if "live-verified" in text or "live complete" in text or "live-complete" in text:
        problems.append(
            f"{QC_DOC} must not claim a live-verified or live-complete clause"
        )
    return problems


def base_errors(data):
    if TAG == "CPERF.1":
        return migration_problems(data[MIGRATION])
    if TAG == "CPERF.2":
        return (
            action_problems(data[ACTIONS])
            + store_problems(data[STORE])
            + qc_store_problems(data[QC_STORE])
            + migration_qc_problems(data[MIGRATION_QC])
            + qc_action_problems(data[PRODUCE_QC])
            + test_problems(data[TESTS])
        )
    return perf_doc_problems(data[PERF_DOC]) + qc_doc_problems(data[QC_DOC])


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

if TAG == "CPERF.1":
    fixtures = [
        (
            "RLS enable dropped",
            "ENABLE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign_performance_report ENABLE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "RLS force dropped",
            "FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION,
                "ALTER TABLE campaign_performance_report FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "tenant policy dropped",
            "tenant_isolation policy",
            replace_in(
                MIGRATION,
                "CREATE POLICY tenant_isolation ON campaign_performance_report FOR ALL",
                "-- policy removed",
            ),
        ),
        (
            "document tenant key dropped",
            "document_tenant_id_key",
            replace_in(
                MIGRATION,
                "ADD CONSTRAINT document_tenant_id_key UNIQUE (tenant_id, id)",
                "ADD CONSTRAINT document_tenant_id_key UNIQUE (id)",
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
            "document FK single-column",
            "composite tenant FK to document",
            replace_in(
                MIGRATION,
                "FOREIGN KEY (tenant_id, document_id)",
                "FOREIGN KEY (document_id)",
            ),
        ),
        (
            "document unique key dropped",
            "unique (tenant_id, document_id) key",
            replace_in(
                MIGRATION,
                "UNIQUE (tenant_id, document_id)",
                "UNIQUE (document_id)",
            ),
        ),
        (
            "period shape check dropped",
            "period shape check",
            replace_in(
                MIGRATION,
                "CHECK (period_end >= period_start)",
                "CHECK (period_end IS NOT NULL)",
            ),
        ),
        (
            "append-only trigger removed",
            "append-only BEFORE UPDATE OR DELETE trigger",
            replace_in(
                MIGRATION,
                "CREATE TRIGGER campaign_performance_report_append_only",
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
    ]
    summary = (
        "migration 0261 adds the additive document_tenant_id_key and the append-only "
        "campaign_performance_report table (tenant FKs, ENABLE+FORCE RLS, tenant_isolation, "
        "unique document key, period shape, counts/payload, append-only trigger) and is expand-only"
    )
elif TAG == "CPERF.2":
    fixtures = [
        (
            "caller metric field injected",
            "caller-supplied metric",
            insert_struct(ACTIONS, "CampaignPerformanceGenerateIn", "    pub metric: Value,"),
        ),
        (
            "estimation allowed",
            "no_estimation",
            replace_in(ACTIONS, '"no_estimation": true', '"no_estimation": false'),
        ),
        (
            "figure input_hash dropped",
            "pinned invocation input_hash",
            replace_in(ACTIONS, '"input_hash": diagnostic.input_hash,', ""),
        ),
        (
            "measured table source dropped",
            "measured table and basis",
            replace_in(ACTIONS, '"measured_table": measured_table,', ""),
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
            "invalid window refusal dropped",
            "performance_period_invalid",
            replace_in(ACTIONS, '"performance_period_invalid"', '"period_bad"'),
        ),
        (
            "document store call removed",
            "create_document_tx",
            replace_in(ACTIONS, "create_document_tx(", "create_document_missing("),
        ),
        (
            "report row insert removed",
            "insert_campaign_performance_report_tx",
            replace_in(
                ACTIONS,
                "insert_campaign_performance_report_tx(",
                "insert_report_missing(",
            ),
        ),
        (
            "QC linkage basis changed",
            "campaign.project_id = run.project_id",
            replace_in(ACTIONS, "campaign.project_id = run.project_id", "campaign.id = run.id"),
        ),
        (
            "QC unanchored reason dropped",
            "unanchored campaign as unmeasured",
            replace_in(
                ACTIONS,
                "campaign has no project anchor; no project runs can be linked to produce.qc steps",
                "no reason",
            ),
        ),
        (
            "store tenant scope dropped",
            "bind tenant_id",
            replace_in(STORE, "WHERE tenant_id = $1", "WHERE tenant_id = tenant_id"),
        ),
        (
            "QC store action filter dropped",
            "filter run_step.action = 'produce.qc'",
            replace_in(QC_STORE, "rs.action = 'produce.qc'", "rs.action = 'produce.other'"),
        ),
        (
            "QC store project scope dropped",
            "scope to the campaign project anchor",
            replace_in(QC_STORE, "r.project_id = $2", "r.project_id = r.project_id"),
        ),
        (
            "QC read scope lightened",
            'campaign.qc_findings_get declaration must carry scopes = ["cards:read"]',
            regex_in(
                ACTIONS,
                r'(name = "campaign\.qc_findings_get",\s+version = 1,\s+kind = "internal",\s+)'
                r'scopes = \["cards:read"\]',
                r'\1scopes = ["cards:write"]',
            ),
        ),
        (
            "unknown-field test assertion dropped",
            "tests must prove a caller metric/summary field is refused",
            replace_in(TESTS, "unknown_field", "other_field"),
        ),
        (
            "performance @verify tag dropped",
            "@verify=CPERF.2",
            replace_in(TESTS, "@verify=CPERF.2", "@verify=REMOVED"),
        ),
        (
            "QC result migration RLS enable dropped",
            "produce_qc_result must ENABLE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION_QC,
                "ALTER TABLE produce_qc_result ENABLE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "QC result migration RLS force dropped",
            "produce_qc_result must FORCE ROW LEVEL SECURITY",
            replace_in(
                MIGRATION_QC,
                "ALTER TABLE produce_qc_result FORCE ROW LEVEL SECURITY;",
                "",
            ),
        ),
        (
            "QC result migration tenant policy dropped",
            "tenant_isolation policy",
            replace_in(
                MIGRATION_QC,
                "CREATE POLICY tenant_isolation ON produce_qc_result FOR ALL",
                "-- policy removed",
            ),
        ),
        (
            "QC result migration project FK single-column",
            "composite tenant FK to project",
            replace_in(
                MIGRATION_QC,
                "FOREIGN KEY (tenant_id, project_id)",
                "FOREIGN KEY (project_id)",
            ),
        ),
        (
            "QC result migration append-only trigger removed",
            "append-only BEFORE UPDATE OR DELETE trigger",
            replace_in(
                MIGRATION_QC,
                "CREATE TRIGGER produce_qc_result_append_only",
                "-- trigger removed",
            ),
        ),
        (
            "QC result migration decks column removed",
            "lacks column decks",
            regex_in(
                MIGRATION_QC,
                r"\n\s*decks\s+jsonb NOT NULL DEFAULT '\[\]'::jsonb",
                "",
            ),
        ),
        (
            "QC result migration destructive DROP added",
            "expand-only",
            regex_in(MIGRATION_QC, r"\Z", "\nDROP TABLE produce_qc_result;\n"),
        ),
        (
            "QC deck_documents input dropped",
            "must accept deck_documents",
            replace_in(PRODUCE_QC, "pub deck_documents: Vec<Uuid>,", ""),
        ),
        (
            "QC deck_requirements input dropped",
            "must accept deck_requirements",
            replace_in(PRODUCE_QC, "pub deck_requirements: QcDeckRequirements,", ""),
        ),
        (
            "QC slides finding removed",
            "produce.qc must report slides_below_min",
            replace_in(PRODUCE_QC, '"slides_below_min"', '"slides_below"'),
        ),
        (
            "QC deck fetch_bytes removed",
            "produce.qc must read stored deck bytes through fetch_bytes",
            replace_in(
                PRODUCE_QC,
                'fetch_bytes(&mut *tx, ctx.tenant, *document_id, "produce.qc")',
                "fetch_bytes_missing",
            ),
        ),
        (
            "QC direct persistence removed",
            "insert_direct_qc_result_tx",
            replace_in(PRODUCE_QC, "insert_direct_qc_result_tx(", "insert_missing("),
        ),
        (
            "QC procedure-step guard removed",
            "skip direct persistence inside a procedure step",
            replace_in(
                PRODUCE_QC,
                ".and_then(|usage| usage.run_step_id)",
                ".and_then(|usage| usage.run_id)",
            ),
        ),
        (
            "QC direct read function removed",
            "must define pub async fn list_direct_qc_results_tx",
            replace_in(
                QC_STORE,
                "pub async fn list_direct_qc_results_tx(",
                "pub async fn list_missing(",
            ),
        ),
        (
            "QC direct insert function removed",
            "must define pub async fn insert_direct_qc_result_tx",
            replace_in(
                QC_STORE,
                "pub async fn insert_direct_qc_result_tx(",
                "pub async fn insert_missing(",
            ),
        ),
        (
            "QC direct select tenant scope dropped",
            "qc_read direct select must bind tenant_id",
            replace_in(
                QC_STORE,
                "WHERE tenant_id = $1",
                "WHERE tenant_id = tenant_id",
            ),
        ),
        (
            "QC direct select project filter dropped",
            "optional project filter",
            replace_in(
                QC_STORE,
                "AND ($2::uuid IS NULL OR project_id = $2)",
                "AND $2 IS NULL",
            ),
        ),
        (
            "QC direct persistence test dropped",
            "tests must cover the direct produce.qc result persistence",
            replace_in(TESTS, "produce_qc_result", "other_table"),
        ),
        (
            "QC deck persistence test dropped",
            "tests must cover deck-output QC persistence",
            replace_in(TESTS, "deck_documents", "jobs"),
        ),
    ]
    summary = (
        "campaign.performance_generate/get/list and campaign.qc_findings_get: closed input, "
        "sourced figures with unmeasured absences, document + append-only report storage, "
        "QC findings from run_step.output with honest linkage and tenant scoping; tests bind "
        "CPERF.1-3"
    )
else:
    fixtures = [
        (
            "perf @verify tag removed",
            "@verify=CPERF.2",
            replace_in(PERF_DOC, "@verify=CPERF.2", "@verify=REMOVED"),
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
            "name campaign.performance_generate",
            replace_in(PERF_DOC, "campaign.performance_generate", "campaign.unknown"),
        ),
        (
            "perf migration removed",
            "name migration 0261",
            replace_in(
                PERF_DOC,
                "migrations/0261_campaign_performance_discovery.sql",
                "removed.sql",
            ),
        ),
        (
            "perf table name removed",
            "campaign_performance_report table",
            replace_in(PERF_DOC, "campaign_performance_report", "unknown_table"),
        ),
        (
            "perf no_estimation removed",
            "no_estimation rule",
            replace_in(PERF_DOC, "no_estimation", "estimation"),
        ),
        (
            "perf scenario removed",
            "Scenario blocks",
            regex_in(PERF_DOC, r"Scenario:", "Case:"),
        ),
        (
            "qc @verify tag removed",
            "@verify=CPERF.3",
            replace_in(QC_DOC, "@verify=CPERF.3", "@verify=REMOVED"),
        ),
        (
            "qc live-pending upgraded",
            "live-pending",
            replace_in(QC_DOC, "live-pending", "live-verified"),
        ),
        (
            "qc action name removed",
            "name campaign.qc_findings_get",
            replace_in(QC_DOC, "campaign.qc_findings_get", "campaign.unknown"),
        ),
        (
            "qc linkage basis removed",
            "linkage basis campaign.project_id = run.project_id",
            replace_in(
                QC_DOC,
                "campaign.project_id = run.project_id",
                "campaign.id = run.id",
            ),
        ),
        (
            "qc unmeasured removed",
            "record unmeasured sources",
            replace_in(QC_DOC, "unmeasured", "measured"),
        ),
        (
            "qc migration 0282 removed",
            "name migration 0282",
            replace_in(QC_DOC, "0282_produce_qc_result.sql", "removed.sql"),
        ),
        (
            "qc result table removed",
            "name the produce_qc_result table",
            replace_in(QC_DOC, "produce_qc_result", "unknown_table"),
        ),
        (
            "qc deck_documents removed",
            "name the deck_documents input",
            replace_in(QC_DOC, "deck_documents", "jobs"),
        ),
        (
            "qc deck requirements removed",
            "name QcDeckRequirements",
            replace_in(QC_DOC, "QcDeckRequirements", "DeckReq"),
        ),
    ]
    summary = (
        "docs record the local governed performance document generator and the QC findings read "
        "model with BDD story, Gherkin CPERF.1-3, sources/window, no_estimation/unmeasured, "
        "linkage basis and every live clause live-pending"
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
  CPERF.1 | CPERF.2 | CPERF.3) run_check "$scenario" ;;
  "")
    run_check CPERF.1
    run_check CPERF.2
    run_check CPERF.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.1|CPERF.2|CPERF.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_campaign_performance: FAIL" >&2
  exit 1
fi
