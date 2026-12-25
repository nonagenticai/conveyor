#![forbid(unsafe_code)]
//! CONTENT WP5 (conveyor#2945) — the content workbench read actions.
//!
//! Two tenant-scoped read actions expose the content pipeline's stored state to the workbench
//! screen without a hand-written API route:
//!
//! * `content.page_list` — the tenant's active content page specs (`documents.meta.page_spec`)
//!   with a summary of the latest page plan, deterministic check state, QA status and delivery
//!   state or PR link;
//! * `content.page_get` — one page by spec document id: spec status, the plan reference,
//!   check findings with their pinned checklist version, QA artifact references and delivery
//!   state or PR link.
//!
//! Both reads are tenant-scoped through the caller's scoped transaction and bind `tenant_id`
//! explicitly, so a page from another tenant is refused (`404`). The reads read stored documents
//! only (`content.page_plan/1`, `content.qa_report/1`, `content.delivery/1`); they mutate nothing.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

use super::checks::CHECKLIST_VERSION;

/// The action name for the page list read.
pub const PAGE_LIST_ACTION: &str = "content.page_list";
/// The action name for the page detail read.
pub const PAGE_GET_ACTION: &str = "content.page_get";
/// The default and maximum number of page summaries one list read returns.
pub const PAGE_LIST_DEFAULT_LIMIT: u32 = 50;
/// The maximum number of page summaries one list read returns.
pub const PAGE_LIST_MAX_LIMIT: u32 = 200;

// ── inputs and outputs ───────────────────────────────────────────────────────────────────

/// `content.page_list` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageListIn {
    /// Restrict to one content channel (`website`, `newsletter`, `video`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    /// Maximum page summaries returned (default 50, cap 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One content page summary in `content.page_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageSummaryOut {
    /// The content spec document id.
    pub document_id: String,
    /// The spec document title.
    pub title: String,
    /// The spec document status (`active`).
    pub document_status: String,
    /// The spec schema (`site.page_spec/2` or legacy `site.page_spec/1`).
    pub schema: String,
    /// The content channel.
    pub channel: String,
    /// The page locale.
    pub locale: String,
    /// The page route.
    pub route: String,
    /// The spec review lifecycle state.
    pub review_status: String,
    /// The latest page-plan digest, when a plan exists.
    pub page_plan_sha: Option<String>,
    /// The latest page-plan document id, when a plan exists.
    pub plan_document_id: Option<String>,
    /// Whether every recorded QA check passed, when a QA report exists.
    pub checks_ok: Option<bool>,
    /// The latest QA report status (`pass` / `fail`), when one exists.
    pub qa_status: Option<String>,
    /// The latest QA report document id, when one exists.
    pub qa_report_document_id: Option<String>,
    /// The delivery state (`committed | pr_open | merge_queued | closed`), when one exists.
    pub delivery_status: Option<String>,
    /// The pull request number, when one exists.
    pub pr_number: Option<u64>,
    /// The pull request URL (the PR link), when one exists.
    pub pr_url: Option<String>,
    /// When the spec document last changed (RFC 3339).
    pub updated_at: String,
}

/// `content.page_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageListOut {
    /// The tenant content page summaries (newest first).
    pub items: Vec<PageSummaryOut>,
    /// How many summaries this read returned.
    pub total: usize,
    /// The applied limit.
    pub limit: u32,
}

/// `content.page_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageGetIn {
    /// The content spec document id.
    pub document_id: Uuid,
}

/// The spec status block of `content.page_get`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SpecStatusOut {
    /// The content spec document id.
    pub document_id: String,
    /// The spec document title.
    pub title: String,
    /// The spec document status (`active`).
    pub document_status: String,
    /// The spec document version.
    pub version: i64,
    /// The spec schema.
    pub schema: String,
    /// The owning tenant slug.
    pub tenant: String,
    /// The mapped domain.
    pub domain: String,
    /// The content channel.
    pub channel: String,
    /// The page locale.
    pub locale: String,
    /// The i18n policy.
    pub i18n: String,
    /// The page route.
    pub route: String,
    /// The spec review lifecycle state.
    pub review_status: String,
    /// The spec target binding, verbatim.
    pub target: Value,
    /// The number of typed content blocks (or legacy sections).
    pub block_count: usize,
    /// When the spec document last changed (RFC 3339).
    pub updated_at: String,
}

/// The plan reference block of `content.page_get`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PlanRefOut {
    /// The page-plan document id.
    pub document_id: String,
    /// The deterministic page-plan digest.
    pub page_plan_sha: String,
    /// The deterministic delivery branch.
    pub branch: String,
    /// The target source page path.
    pub page_path: String,
    /// The page-plan document version.
    pub version: i64,
    /// When the plan was last written (RFC 3339).
    pub created_at: String,
}

/// One deterministic check finding group in `content.page_get`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CheckFindingOut {
    /// The stable check id (`copy`, `evidence`, `figure`, `seo`, `caveats`, …).
    pub check: String,
    /// Whether the check passed.
    pub ok: bool,
    /// The pinned checklist version the check ran under.
    pub checklist_version: String,
    /// The finding objects recorded by the check, verbatim.
    pub findings: Vec<Value>,
}

/// One QA report / artifact reference in `content.page_get`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QaArtifactRefOut {
    /// The QA report document id.
    pub document_id: String,
    /// The QA report document title.
    pub title: String,
    /// The QA report document status.
    pub document_status: String,
    /// The QA report document version.
    pub version: i64,
    /// The QA report schema (`content.qa_report/1`).
    pub schema: String,
    /// The page-plan sha the report binds.
    pub page_plan_sha: Option<String>,
    /// The QA status word (`pass` / `fail`).
    pub status: String,
    /// The QA artifact references recorded in the report, verbatim.
    pub artifacts: Vec<Value>,
    /// When the QA report was last written (RFC 3339).
    pub updated_at: String,
}

/// The delivery state block of `content.page_get`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeliveryStateOut {
    /// The delivery record document id.
    pub document_id: String,
    /// The delivery status (`committed | pr_open | merge_queued | closed`).
    pub status: String,
    /// The deterministic delivery branch.
    pub branch: String,
    /// The head commit sha, when committed.
    pub commit_sha: Option<String>,
    /// The pull request number, when opened.
    pub pr_number: Option<u64>,
    /// The pull request URL (the PR link), when opened.
    pub pr_url: Option<String>,
    /// The page-plan sha the delivery carries.
    pub plan_sha: String,
    /// The merge-queue state, when queued.
    pub merge_state: Option<String>,
    /// The retention policy recorded at closure, when closed.
    pub retention_policy: Option<String>,
    /// When the delivery record was last written (RFC 3339).
    pub updated_at: String,
}

/// `content.page_get` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageGetOut {
    /// The spec status.
    pub spec_status: SpecStatusOut,
    /// The latest page plan for this spec, when rendered.
    pub plan: Option<PlanRefOut>,
    /// The deterministic check findings recorded for the latest QA report.
    pub check_findings: Vec<CheckFindingOut>,
    /// The QA report / artifact references for the latest plan sha.
    pub qa_artifacts: Vec<QaArtifactRefOut>,
    /// The delivery state, when committed or opened.
    pub delivery: Option<DeliveryStateOut>,
    /// The PR link, when a PR was opened (a convenience mirror of `delivery.pr_url`).
    pub pr_link: Option<String>,
}

// ── rows ─────────────────────────────────────────────────────────────────────────────────

#[derive(sqlx::FromRow)]
struct DocumentRow {
    id: Uuid,
    title: String,
    status: String,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

const DOCUMENT_COLUMNS: &str = "id, title, status, meta, version, created_at, updated_at";

fn store_error(error: sqlx::Error, action: &str) -> ActionError {
    tracing::error!(%error, action, "content workbench: read documents");
    ActionError::internal()
}

async fn load_spec_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    channel: Option<&str>,
    limit: i64,
) -> Result<Vec<DocumentRow>, ActionError> {
    let sql = format!(
        "SELECT {DOCUMENT_COLUMNS}
           FROM document
          WHERE tenant_id = $1
            AND status = 'active'
            AND meta ? 'page_spec'
            AND ($2::text IS NULL OR meta->'page_spec'->>'channel' = $2)
          ORDER BY updated_at DESC, id DESC
          LIMIT $3"
    );
    sqlx::query_as::<_, DocumentRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(channel)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await
        .map_err(|error| store_error(error, PAGE_LIST_ACTION))
}

async fn load_linked_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<DocumentRow>, ActionError> {
    let sql = format!(
        "SELECT {DOCUMENT_COLUMNS}
           FROM document
          WHERE tenant_id = $1
            AND status = 'active'
            AND (meta ? 'page_plan' OR meta ? 'qa_report' OR meta ? 'content_delivery')
          ORDER BY updated_at DESC, id DESC"
    );
    sqlx::query_as::<_, DocumentRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(|error| store_error(error, PAGE_LIST_ACTION))
}

async fn load_spec_row_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<DocumentRow, ActionError> {
    let sql = format!(
        "SELECT {DOCUMENT_COLUMNS}
           FROM document
          WHERE tenant_id = $1 AND id = $2 AND status = 'active'"
    );
    let row = sqlx::query_as::<_, DocumentRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| store_error(error, PAGE_GET_ACTION))?;
    let Some(row) = row else {
        return Err(ActionError::resource_not_found("such content page"));
    };
    if row.meta.get("page_spec").is_none() {
        return Err(ActionError::resource_not_found("such content page"));
    }
    Ok(row)
}

// ── pure projections ─────────────────────────────────────────────────────────────────────

fn at<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut current = value;
    for segment in path {
        current = current.get(*segment)?;
    }
    Some(current)
}

fn text_at(value: &Value, path: &[&str], default: &str) -> String {
    at(value, path)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .unwrap_or(default)
        .to_owned()
}

fn optional_text_at(value: &Value, path: &[&str]) -> Option<String> {
    at(value, path)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn spec_value(row: &DocumentRow) -> &Value {
    row.meta.get("page_spec").unwrap_or(&Value::Null)
}

fn spec_block_count(spec: &Value) -> usize {
    spec.get("blocks")
        .and_then(Value::as_array)
        .or_else(|| spec.get("sections").and_then(Value::as_array))
        .map(Vec::len)
        .unwrap_or(0)
}

fn spec_route(spec: &Value) -> String {
    optional_text_at(spec, &["target", "route"])
        .or_else(|| optional_text_at(spec, &["route"]))
        .unwrap_or_else(|| "/".to_owned())
}

fn plan_fields(row: &DocumentRow) -> Option<(String, String, String, String)> {
    let plan = row.meta.get("page_plan")?;
    Some((
        text_at(plan, &["spec_document_id"], ""),
        text_at(plan, &["page_plan_sha"], ""),
        text_at(plan, &["branch"], ""),
        text_at(plan, &["page_path"], ""),
    ))
}

fn qa_page_plan_sha(row: &DocumentRow) -> Option<String> {
    optional_text_at(&row.meta, &["qa_report", "page_plan_sha"])
        .or_else(|| optional_text_at(&row.meta, &["page_plan_sha"]))
}

fn qa_status(row: &DocumentRow) -> Option<String> {
    optional_text_at(&row.meta, &["qa_report", "status"])
}

fn qa_checks_ok(row: &DocumentRow) -> Option<bool> {
    let checks = at(&row.meta, &["qa_report", "checks"])?.as_array()?;
    if checks.is_empty() {
        return None;
    }
    Some(checks.iter().all(|check| check_ok(check)))
}

fn check_ok(check: &Value) -> bool {
    check
        .get("ok")
        .and_then(Value::as_bool)
        .or_else(|| {
            check
                .get("status")
                .and_then(Value::as_str)
                .map(|state| state.eq_ignore_ascii_case("ok") || state.eq_ignore_ascii_case("pass"))
        })
        .unwrap_or(false)
}

fn delivery_plan_id(row: &DocumentRow) -> Option<String> {
    optional_text_at(&row.meta, &["content_delivery", "plan_document_id"])
}

fn delivery_plan_sha(row: &DocumentRow) -> Option<String> {
    optional_text_at(&row.meta, &["content_delivery", "plan_sha"])
        .or_else(|| optional_text_at(&row.meta, &["plan_sha"]))
}

fn delivery_state(row: &DocumentRow) -> Option<DeliveryStateOut> {
    let record = row.meta.get("content_delivery")?;
    Some(DeliveryStateOut {
        document_id: row.id.to_string(),
        status: text_at(record, &["status"], "unknown"),
        branch: text_at(record, &["branch"], ""),
        commit_sha: optional_text_at(record, &["commit_sha"]),
        pr_number: record.get("pr_number").and_then(Value::as_u64),
        pr_url: optional_text_at(record, &["pr_url"]),
        plan_sha: text_at(record, &["plan_sha"], ""),
        merge_state: optional_text_at(record, &["merge_state"]),
        retention_policy: optional_text_at(record, &["retention_policy"]),
        updated_at: row.updated_at.to_rfc3339(),
    })
}

fn check_findings_for(qa: Option<&DocumentRow>) -> Vec<CheckFindingOut> {
    let Some(qa) = qa else {
        return Vec::new();
    };
    let Some(report) = qa.meta.get("qa_report") else {
        return Vec::new();
    };
    let checklist_version = optional_text_at(report, &["checklist_version"])
        .unwrap_or_else(|| CHECKLIST_VERSION.to_owned());
    let mut out = Vec::new();
    if let Some(checks) = report.get("checks").and_then(Value::as_array) {
        for check in checks {
            let name = check
                .get("name")
                .or_else(|| check.get("id"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("check")
                .to_owned();
            let findings = check
                .get("findings")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            out.push(CheckFindingOut {
                check: name,
                ok: check_ok(check),
                checklist_version: checklist_version.clone(),
                findings,
            });
        }
        return out;
    }
    if let Some(findings) = report.get("findings").and_then(Value::as_array) {
        out.push(CheckFindingOut {
            check: "qa".to_owned(),
            ok: text_at(report, &["status"], "") == "pass",
            checklist_version,
            findings: findings.clone(),
        });
    }
    out
}

fn qa_artifact_ref(row: &DocumentRow) -> QaArtifactRefOut {
    let report = row.meta.get("qa_report").unwrap_or(&Value::Null);
    QaArtifactRefOut {
        document_id: row.id.to_string(),
        title: row.title.clone(),
        document_status: row.status.clone(),
        version: row.version,
        schema: text_at(report, &["schema"], "content.qa_report/1"),
        page_plan_sha: qa_page_plan_sha(row),
        status: text_at(report, &["status"], "unknown"),
        artifacts: report
            .get("artifacts")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        updated_at: row.updated_at.to_rfc3339(),
    }
}

struct LinkedDocs<'a> {
    plans: Vec<&'a DocumentRow>,
    qas: Vec<&'a DocumentRow>,
    deliveries: Vec<&'a DocumentRow>,
}

fn split_linked<'a>(rows: &'a [DocumentRow]) -> LinkedDocs<'a> {
    let mut plans = Vec::new();
    let mut qas = Vec::new();
    let mut deliveries = Vec::new();
    for row in rows {
        if row.meta.get("page_plan").is_some() {
            plans.push(row);
        }
        if row.meta.get("qa_report").is_some() {
            qas.push(row);
        }
        if row.meta.get("content_delivery").is_some() {
            deliveries.push(row);
        }
    }
    LinkedDocs {
        plans,
        qas,
        deliveries,
    }
}

fn latest_plan_for<'a>(plans: &[&'a DocumentRow], spec_id: &str) -> Option<&'a DocumentRow> {
    plans
        .iter()
        .copied()
        .find(|plan| plan_fields(plan).is_some_and(|(spec, _, _, _)| spec == spec_id))
}

fn latest_qa_for<'a>(qas: &[&'a DocumentRow], plan_sha: &str) -> Option<&'a DocumentRow> {
    qas.iter()
        .copied()
        .find(|qa| qa_page_plan_sha(qa).as_deref() == Some(plan_sha))
}

fn latest_delivery_for<'a>(
    deliveries: &[&'a DocumentRow],
    plan_id: &str,
    plan_sha: &str,
) -> Option<&'a DocumentRow> {
    deliveries.iter().copied().find(|delivery| {
        delivery_plan_id(delivery).as_deref() == Some(plan_id)
            || delivery_plan_sha(delivery).as_deref() == Some(plan_sha)
    })
}

fn summary_for(row: &DocumentRow, linked: &LinkedDocs<'_>) -> PageSummaryOut {
    let spec = spec_value(row);
    let spec_id = row.id.to_string();
    let plan = latest_plan_for(&linked.plans, &spec_id);
    let (plan_id, plan_sha) = match plan.and_then(|plan| plan_fields(plan)) {
        Some((_, sha, _, _)) => (plan.map(|doc| doc.id.to_string()), Some(sha)),
        None => (None, None),
    };
    let qa = plan_sha
        .as_deref()
        .and_then(|sha| latest_qa_for(&linked.qas, sha));
    let delivery = match (plan_id.as_deref(), plan_sha.as_deref()) {
        (Some(plan_id), Some(plan_sha)) => {
            latest_delivery_for(&linked.deliveries, plan_id, plan_sha)
        }
        _ => None,
    };
    let delivery_out = delivery.and_then(delivery_state);
    PageSummaryOut {
        document_id: spec_id,
        title: row.title.clone(),
        document_status: row.status.clone(),
        schema: text_at(spec, &["schema"], "site.page_spec/2"),
        channel: text_at(spec, &["channel"], "website"),
        locale: text_at(spec, &["locale"], "en-GB"),
        route: spec_route(spec),
        review_status: text_at(spec, &["review_status"], "draft"),
        page_plan_sha: plan_sha,
        plan_document_id: plan_id,
        checks_ok: qa.and_then(qa_checks_ok),
        qa_status: qa.and_then(qa_status),
        qa_report_document_id: qa.map(|doc| doc.id.to_string()),
        delivery_status: delivery_out.as_ref().map(|state| state.status.clone()),
        pr_number: delivery_out.as_ref().and_then(|state| state.pr_number),
        pr_url: delivery_out.as_ref().and_then(|state| state.pr_url.clone()),
        updated_at: row.updated_at.to_rfc3339(),
    }
}

// ── content.page_list ────────────────────────────────────────────────────────────────────

/// List the tenant's content page summaries from stored specs, plans, QA reports and deliveries.
#[crate::action(
    name = "content.page_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_page_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageListIn,
) -> Result<PageListOut, ActionError> {
    let limit = input
        .limit
        .unwrap_or(PAGE_LIST_DEFAULT_LIMIT)
        .clamp(1, PAGE_LIST_MAX_LIMIT);
    let channel = input
        .channel
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let specs = load_spec_rows_tx(&mut *tx, ctx.tenant, channel, i64::from(limit)).await?;
    let linked_rows = load_linked_rows_tx(&mut *tx, ctx.tenant).await?;
    let linked = split_linked(&linked_rows);
    let items: Vec<PageSummaryOut> = specs.iter().map(|row| summary_for(row, &linked)).collect();
    Ok(PageListOut {
        total: items.len(),
        limit,
        items,
    })
}

// ── content.page_get ─────────────────────────────────────────────────────────────────────

/// Read one content page's spec status, check findings, QA artifacts and delivery state.
#[crate::action(
    name = "content.page_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_page_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageGetIn,
) -> Result<PageGetOut, ActionError> {
    let row = load_spec_row_tx(&mut *tx, ctx.tenant, input.document_id).await?;
    let linked_rows = load_linked_rows_tx(&mut *tx, ctx.tenant).await?;
    let linked = split_linked(&linked_rows);
    let spec = spec_value(&row);
    let spec_id = row.id.to_string();
    let spec_status = SpecStatusOut {
        document_id: spec_id.clone(),
        title: row.title.clone(),
        document_status: row.status.clone(),
        version: row.version,
        schema: text_at(spec, &["schema"], "site.page_spec/2"),
        tenant: text_at(spec, &["tenant"], ""),
        domain: text_at(spec, &["domain"], ""),
        channel: text_at(spec, &["channel"], "website"),
        locale: text_at(spec, &["locale"], "en-GB"),
        i18n: text_at(spec, &["i18n"], ""),
        route: spec_route(spec),
        review_status: text_at(spec, &["review_status"], "draft"),
        target: spec.get("target").cloned().unwrap_or(Value::Null),
        block_count: spec_block_count(spec),
        updated_at: row.updated_at.to_rfc3339(),
    };

    let plan = latest_plan_for(&linked.plans, &spec_id);
    let plan_out = plan.and_then(|plan| {
        let (_, page_plan_sha, branch, page_path) = plan_fields(plan)?;
        Some(PlanRefOut {
            document_id: plan.id.to_string(),
            page_plan_sha,
            branch,
            page_path,
            version: plan.version,
            created_at: plan.created_at.to_rfc3339(),
        })
    });
    let plan_sha = plan_out.as_ref().map(|plan| plan.page_plan_sha.clone());
    let qa_refs: Vec<QaArtifactRefOut> = plan_sha
        .as_deref()
        .map(|sha| {
            linked
                .qas
                .iter()
                .copied()
                .filter(|qa| qa_page_plan_sha(qa).as_deref() == Some(sha))
                .map(qa_artifact_ref)
                .collect()
        })
        .unwrap_or_default();
    let latest_qa = plan_sha
        .as_deref()
        .and_then(|sha| latest_qa_for(&linked.qas, sha));
    let check_findings = check_findings_for(latest_qa);
    let delivery = match (plan, plan_sha.as_deref()) {
        (Some(plan), Some(sha)) => {
            latest_delivery_for(&linked.deliveries, &plan.id.to_string(), sha)
                .and_then(delivery_state)
        }
        _ => None,
    };
    let pr_link = delivery.as_ref().and_then(|state| state.pr_url.clone());
    Ok(PageGetOut {
        spec_status,
        plan: plan_out,
        check_findings,
        qa_artifacts: qa_refs,
        delivery,
        pr_link,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_workbench_actions_are_registered_as_tenant_reads() {
        assert_eq!(PAGE_LIST_ACTION, "content.page_list");
        assert_eq!(PAGE_GET_ACTION, "content.page_get");
        for action in [PAGE_LIST_ACTION, PAGE_GET_ACTION] {
            let spec = crate::registry::registry()
                .get(action)
                .unwrap_or_else(|| panic!("{action} is registered"));
            assert_eq!(spec.effect.as_str(), "read", "{action}");
            assert_eq!(spec.scope_names(), vec!["documents:read"], "{action}");
        }
    }

    #[test]
    fn a_check_group_maps_its_ok_flag_and_checklist_version() {
        let row = DocumentRow {
            id: Uuid::nil(),
            title: "QA".to_owned(),
            status: "active".to_owned(),
            meta: json!({
                "qa_report": {
                    "schema": "content.qa_report/1",
                    "status": "pass",
                    "page_plan_sha": "a".repeat(64),
                    "checklist_version": "content.checklist/1",
                    "checks": [
                        {"name": "copy", "ok": true, "findings": []},
                        {"name": "seo", "ok": false, "findings": [{"rule": "seo.broken_link"}]}
                    ],
                    "artifacts": [{"kind": "screenshots", "document_id": "doc-1"}]
                }
            }),
            version: 1,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let findings = check_findings_for(Some(&row));
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].check, "copy");
        assert!(findings[0].ok);
        assert_eq!(findings[1].check, "seo");
        assert!(!findings[1].ok);
        assert_eq!(findings[1].checklist_version, CHECKLIST_VERSION);
        let reference = qa_artifact_ref(&row);
        assert_eq!(reference.artifacts.len(), 1);
        assert_eq!(reference.status, "pass");
        assert_eq!(qa_checks_ok(&row), Some(false));
    }
}
