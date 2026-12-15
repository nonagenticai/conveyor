#![forbid(unsafe_code)]
//! M7 retirement evidence: recorded toolkit probes and the signed drop register (conveyor#2634).
//!
//! `tools.probe` records each measured probe result in `toolkit_probe`; the signed drop entry
//! (`tools.drop_sign`) rests on the latest recorded probe being `live` and records the owner
//! decision beside it; the live absence probe (`tools.absence_probe`) closes the entry with a
//! `not_found` observation. Every query carries the tenant explicitly and the tables are
//! ENABLE/FORCE RLS with the `tenant_isolation` policy (migration 0185).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a retirement-evidence row could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum RetirementStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One recorded probe result for a toolkit version.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ToolkitProbeRow {
    /// The probe row's id.
    pub id: Uuid,
    /// The toolkit version row that was probed.
    pub toolkit_id: Uuid,
    /// The toolkit's callable prefix.
    pub toolkit_key: String,
    /// The toolkit revision probed.
    pub toolkit_version: i64,
    /// `live | unreachable | unconfigured`.
    pub probe: String,
    /// The destination's HTTP status, when it answered.
    pub http_status: Option<i32>,
    /// Wall-clock latency of the probe request.
    pub latency_ms: Option<i64>,
    /// Why the probe is not `live`, or the internal-toolkit note.
    pub detail: Option<String>,
    /// When the probe ran.
    pub probed_at: DateTime<Utc>,
}

/// A probe result to record.
pub struct NewToolkitProbe<'a> {
    /// The toolkit version row that was probed.
    pub toolkit_id: Uuid,
    /// The toolkit's callable prefix.
    pub toolkit_key: &'a str,
    /// The toolkit revision probed.
    pub toolkit_version: i64,
    /// `live | unreachable | unconfigured`.
    pub probe: &'a str,
    /// The destination's HTTP status, when it answered.
    pub http_status: Option<i32>,
    /// Wall-clock latency of the probe request.
    pub latency_ms: Option<i64>,
    /// Why the probe is not `live`.
    pub detail: Option<&'a str>,
}

/// Record one probe result and return its row.
pub async fn record_probe(
    conn: &mut PgConnection,
    tenant: TenantId,
    probe: &NewToolkitProbe<'_>,
) -> Result<ToolkitProbeRow, RetirementStoreError> {
    let row: ToolkitProbeRow = sqlx::query_as(
        "INSERT INTO toolkit_probe
             (tenant_id, toolkit_id, toolkit_key, toolkit_version, probe, http_status,
              latency_ms, detail)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id, toolkit_id, toolkit_key, toolkit_version, probe, http_status,
                   latency_ms, detail, probed_at",
    )
    .bind(tenant.as_uuid())
    .bind(probe.toolkit_id)
    .bind(probe.toolkit_key)
    .bind(probe.toolkit_version)
    .bind(probe.probe)
    .bind(probe.http_status)
    .bind(probe.latency_ms)
    .bind(probe.detail)
    .fetch_one(conn)
    .await?;
    Ok(row)
}

/// The newest recorded probe for one toolkit version.
pub async fn latest_probe(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_key: &str,
    toolkit_version: i64,
) -> Result<Option<ToolkitProbeRow>, RetirementStoreError> {
    let row: Option<ToolkitProbeRow> = sqlx::query_as(
        "SELECT id, toolkit_id, toolkit_key, toolkit_version, probe, http_status,
                latency_ms, detail, probed_at
           FROM toolkit_probe
          WHERE tenant_id = $1 AND toolkit_key = $2 AND toolkit_version = $3
          ORDER BY probed_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_key)
    .bind(toolkit_version)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// One signed (or closed) drop-register entry.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct DropEntryRow {
    /// The entry's id.
    pub id: Uuid,
    /// The toolkit version row dropped.
    pub toolkit_id: Uuid,
    /// The toolkit's callable prefix.
    pub toolkit_key: String,
    /// The toolkit revision dropped.
    pub toolkit_version: i64,
    /// The published owner decision that authorised the drop.
    pub decision_ref: Uuid,
    /// The passing probe result the signature rests on.
    pub probe_result: String,
    /// The destination's HTTP status at signing time.
    pub probe_http_status: Option<i32>,
    /// When the entry was signed.
    pub signed_at: DateTime<Utc>,
    /// `signed | closed`.
    pub status: String,
    /// The live absence probe's outcome (`not_found`) once closed.
    pub absence_result: Option<String>,
    /// The destination's HTTP status during the absence probe.
    pub absence_http_status: Option<i32>,
    /// When the absence probe ran.
    pub absence_probed_at: Option<DateTime<Utc>>,
    /// When the entry was closed.
    pub closed_at: Option<DateTime<Utc>>,
    /// The row lock.
    pub version: i64,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A drop-register entry to sign.
pub struct NewDropEntry<'a> {
    /// The toolkit version row dropped.
    pub toolkit_id: Uuid,
    /// The toolkit's callable prefix.
    pub toolkit_key: &'a str,
    /// The toolkit revision dropped.
    pub toolkit_version: i64,
    /// The published owner decision that authorised the drop.
    pub decision_ref: Uuid,
    /// The passing probe result the signature rests on.
    pub probe_result: &'a str,
    /// The destination's HTTP status at signing time.
    pub probe_http_status: Option<i32>,
}

const DROP_ENTRY_COLUMNS: &str = "id, toolkit_id, toolkit_key, toolkit_version, decision_ref, \
     probe_result, probe_http_status, signed_at, status, absence_result, absence_http_status, \
     absence_probed_at, closed_at, version, updated_at";

/// Insert one signed drop-register entry and return its row.
pub async fn insert_drop_entry(
    conn: &mut PgConnection,
    tenant: TenantId,
    entry: &NewDropEntry<'_>,
) -> Result<DropEntryRow, RetirementStoreError> {
    let sql = format!(
        "INSERT INTO tool_drop_entry
             (tenant_id, toolkit_id, toolkit_key, toolkit_version, decision_ref, probe_result,
              probe_http_status)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {DROP_ENTRY_COLUMNS}"
    );
    let row: DropEntryRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(entry.toolkit_id)
        .bind(entry.toolkit_key)
        .bind(entry.toolkit_version)
        .bind(entry.decision_ref)
        .bind(entry.probe_result)
        .bind(entry.probe_http_status)
        .fetch_one(conn)
        .await?;
    Ok(row)
}

/// Drop-register entries for one tenant, newest first, optionally filtered by toolkit key and
/// status.
pub async fn drop_entries(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_key: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<DropEntryRow>, RetirementStoreError> {
    let sql = format!(
        "SELECT {DROP_ENTRY_COLUMNS}
           FROM tool_drop_entry
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR toolkit_key = $2)
            AND ($3::text IS NULL OR status = $3)
          ORDER BY signed_at DESC, id DESC"
    );
    let rows: Vec<DropEntryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(toolkit_key)
        .bind(status)
        .fetch_all(conn)
        .await?;
    Ok(rows)
}

/// The newest drop-register entry for one toolkit key.
pub async fn latest_drop_entry(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_key: &str,
) -> Result<Option<DropEntryRow>, RetirementStoreError> {
    let sql = format!(
        "SELECT {DROP_ENTRY_COLUMNS}
           FROM tool_drop_entry
          WHERE tenant_id = $1 AND toolkit_key = $2
          ORDER BY signed_at DESC, id DESC
          LIMIT 1"
    );
    let row: Option<DropEntryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(toolkit_key)
        .fetch_optional(conn)
        .await?;
    Ok(row)
}

/// The drop-register entry for one toolkit version, when one was signed.
pub async fn drop_entry_by_version(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_key: &str,
    toolkit_version: i64,
) -> Result<Option<DropEntryRow>, RetirementStoreError> {
    let sql = format!(
        "SELECT {DROP_ENTRY_COLUMNS}
           FROM tool_drop_entry
          WHERE tenant_id = $1 AND toolkit_key = $2 AND toolkit_version = $3"
    );
    let row: Option<DropEntryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(toolkit_key)
        .bind(toolkit_version)
        .fetch_optional(conn)
        .await?;
    Ok(row)
}

/// Close one signed drop-register entry with the absence probe's `not_found` result.
///
/// Returns `None` when the entry is not a `signed` row in this tenant (already closed or absent),
/// so a second probe cannot rewrite or reopen a closed row.
pub async fn close_drop_entry(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    absence_result: &str,
    absence_http_status: Option<i32>,
    absence_probed_at: DateTime<Utc>,
) -> Result<Option<DropEntryRow>, RetirementStoreError> {
    let sql = format!(
        "UPDATE tool_drop_entry
            SET status = 'closed',
                absence_result = $3,
                absence_http_status = $4,
                absence_probed_at = $5,
                closed_at = now(),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'signed'
          RETURNING {DROP_ENTRY_COLUMNS}"
    );
    let row: Option<DropEntryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(absence_result)
        .bind(absence_http_status)
        .bind(absence_probed_at)
        .fetch_optional(conn)
        .await?;
    Ok(row)
}

/// Whether `decision_ref` names a published decision document in this tenant.
pub async fn decision_is_published(
    conn: &mut PgConnection,
    tenant: TenantId,
    decision_ref: Uuid,
) -> Result<bool, RetirementStoreError> {
    let authorised: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM document
          WHERE tenant_id = $1 AND id = $2
            AND status = 'active' AND published_at IS NOT NULL AND category = 'decision'",
    )
    .bind(tenant.as_uuid())
    .bind(decision_ref)
    .fetch_optional(conn)
    .await?;
    Ok(authorised.is_some())
}
