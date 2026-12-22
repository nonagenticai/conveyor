#![forbid(unsafe_code)]
//! WP-M5B-M4 — campaign-performance governed documents over `campaign_diagnostic` rows.
//!
//! Reads the campaign's append-only diagnostics inside a requested period and records each
//! generated governed performance report as an append-only `campaign_performance_report` row
//! beside the stored `document` row. Every query binds `tenant_id` explicitly; the schema
//! carries FORCE RLS and the report row is fixed at insert (migration 0261's trigger refuses
//! UPDATE and DELETE).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::campaign::CampaignDiagnosticRecord;

const DIAGNOSTIC_IN_WINDOW_SQL: &str = "SELECT id, campaign_id, analyse_action_invocation_id, \
     action, input_hash, outcome, period_start, period_end, leads_count, consented_count, \
     qualified_count, handovers_count, conversions, inference_calls, \
     cost_usd::double precision AS cost_usd, measures, summary, created_by, created_at \
     FROM campaign_diagnostic \
     WHERE tenant_id = $1 \
       AND campaign_id = $2 \
       AND period_start >= $3 \
       AND period_end <= $4 \
     ORDER BY period_end DESC, created_at DESC, id DESC \
     LIMIT $5";

/// The campaign's diagnostics whose measured window lies inside `[period_start, period_end]`.
///
/// A diagnostic row carries its own measured window `[d.period_start, d.period_end)`; a row
/// belongs to the requested period only when that whole window is contained in the request, so
/// the report never silently clips a measurement. Newest measured window first.
pub async fn list_campaign_diagnostics_in_window_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    period_start: DateTime<Utc>,
    period_end: DateTime<Utc>,
    limit: i64,
) -> Result<Vec<CampaignDiagnosticRecord>, sqlx::Error> {
    sqlx::query_as::<_, CampaignDiagnosticRecord>(AssertSqlSafe(DIAGNOSTIC_IN_WINDOW_SQL))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(period_start)
        .bind(period_end)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// One `campaign_performance_report` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignPerformanceReportRecord {
    /// Row id.
    pub id: Uuid,
    /// The campaign measured.
    pub campaign_id: Uuid,
    /// The stored governed `document` row carrying the report body and metadata.
    pub document_id: Uuid,
    /// Start of the requested half-open window.
    pub period_start: DateTime<Utc>,
    /// End of the requested half-open window.
    pub period_end: DateTime<Utc>,
    /// Diagnostics in the window used as sources.
    pub diagnostic_count: i64,
    /// Figures that carry a measured source.
    pub measured_count: i64,
    /// Figures recorded as unmeasured (absent source).
    pub unmeasured_count: i64,
    /// The immutable measured payload (sources, figures, unmeasured entries, diagnostics).
    pub payload: Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A performance report row to insert.
#[derive(Clone, Debug)]
pub struct NewCampaignPerformanceReport<'a> {
    /// The campaign measured.
    pub campaign_id: Uuid,
    /// The stored governed document.
    pub document_id: Uuid,
    /// Start of the requested window.
    pub period_start: DateTime<Utc>,
    /// End of the requested window.
    pub period_end: DateTime<Utc>,
    /// Diagnostics used as sources.
    pub diagnostic_count: i64,
    /// Figures carrying a measured source.
    pub measured_count: i64,
    /// Figures recorded as unmeasured.
    pub unmeasured_count: i64,
    /// The immutable measured payload.
    pub payload: &'a Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const REPORT_COLUMNS: &str = "id, campaign_id, document_id, period_start, period_end, \
                              diagnostic_count, measured_count, unmeasured_count, payload, \
                              created_by, created_at";

/// Insert one append-only performance report row.
pub async fn insert_campaign_performance_report_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewCampaignPerformanceReport<'_>,
) -> Result<CampaignPerformanceReportRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO campaign_performance_report
             (tenant_id, campaign_id, document_id, period_start, period_end,
              diagnostic_count, measured_count, unmeasured_count, payload, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {REPORT_COLUMNS}"
    );
    sqlx::query_as::<_, CampaignPerformanceReportRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.campaign_id)
        .bind(new.document_id)
        .bind(new.period_start)
        .bind(new.period_end)
        .bind(new.diagnostic_count)
        .bind(new.measured_count)
        .bind(new.unmeasured_count)
        .bind(new.payload)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one report of one campaign in the caller's tenant.
pub async fn get_campaign_performance_report_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    report_id: Uuid,
) -> Result<Option<CampaignPerformanceReportRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {REPORT_COLUMNS} FROM campaign_performance_report
          WHERE tenant_id = $1 AND campaign_id = $2 AND id = $3"
    );
    sqlx::query_as::<_, CampaignPerformanceReportRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(report_id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of a campaign's performance reports in the caller's tenant, newest first.
pub async fn list_campaign_performance_reports_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CampaignPerformanceReportRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {REPORT_COLUMNS} FROM campaign_performance_report
          WHERE tenant_id = $1
            AND campaign_id = $2
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    sqlx::query_as::<_, CampaignPerformanceReportRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}
