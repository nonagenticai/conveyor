#![forbid(unsafe_code)]
//! C1-D1 — the standing process-performance baseline store (decision 0042, Option A).
//!
//! `improvement_baseline` is an append-only, versioned record of a configuration subject's
//! process-performance baseline: one row per (tenant, subject kind + ref, version) carrying the
//! instrument, the held-out split digest, the noise band, the pinned configuration refs, the
//! pinned `metric_threshold` (level, version) and the reasoning/source evidence. The upsert
//! appends the next version for the subject under an advisory lock; an earlier version is never
//! updated or deleted (scripts/grants-runtime.sql revokes UPDATE/DELETE for the runtime role).
//!
//! Every function is `_tx` and binds `tenant_id` explicitly: the caller already opened the
//! tenant-scoped transaction (CONTRACT §7) and the table also carries FORCE ROW LEVEL SECURITY.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The six configuration subjects C1 baselines (decision 0042, C1-D1).
pub const SUBJECT_KINDS: [&str; 6] = ["role", "job", "process", "procedure", "prompt", "tool"];

/// The three instrument kinds a baseline may pin (eval version, benchmark suite or contract).
pub const INSTRUMENT_KINDS: [&str; 3] = ["eval", "benchmark", "contract"];

/// The maturity levels `metric_threshold` is versioned per (migration 0059).
pub const THRESHOLD_LEVELS: [&str; 6] = ["C0", "C1", "C2", "C3", "C4", "C5"];

/// One `improvement_baseline` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BaselineRecord {
    /// The row id.
    pub id: Uuid,
    /// One of [`SUBJECT_KINDS`].
    pub subject_kind: String,
    /// The configuration subject's reference in the tenant.
    pub subject_ref: String,
    /// The baseline version, assigned per (tenant, subject_kind, subject_ref).
    pub version: i64,
    /// One of [`INSTRUMENT_KINDS`].
    pub instrument_kind: String,
    /// The eval version id, when `instrument_kind = eval`.
    pub instrument_version_id: Option<Uuid>,
    /// The benchmark suite or contract tool id, when `instrument_kind != eval`.
    pub instrument_id: Option<Uuid>,
    /// The instrument version string; required for benchmark and contract baselines.
    pub instrument_version: Option<String>,
    /// The baseline measurement.
    pub baseline_measurement: f64,
    /// The noise band the measurement is compared within.
    pub noise_band: f64,
    /// The held-out split digest.
    pub split_digest: String,
    /// The pinned configuration refs (a JSON object).
    pub pinned_refs: Value,
    /// The `metric_threshold` level the baseline pins (`C0`–`C5`).
    pub threshold_level: String,
    /// The `metric_threshold` version at that level.
    pub threshold_version: i64,
    /// Why this baseline exists and how it was taken.
    pub reasoning: String,
    /// The source evidence refs (a JSON object).
    pub source_evidence: Value,
    /// The user who recorded the baseline, when known.
    pub created_by: Option<Uuid>,
    /// When the baseline version was recorded.
    pub created_at: DateTime<Utc>,
}

/// A baseline version to append.
#[derive(Clone, Debug)]
pub struct NewBaseline<'a> {
    /// One of [`SUBJECT_KINDS`].
    pub subject_kind: &'a str,
    /// The configuration subject's reference.
    pub subject_ref: &'a str,
    /// One of [`INSTRUMENT_KINDS`].
    pub instrument_kind: &'a str,
    /// The eval version id, when `instrument_kind = eval`.
    pub instrument_version_id: Option<Uuid>,
    /// The benchmark suite or contract tool id, when `instrument_kind != eval`.
    pub instrument_id: Option<Uuid>,
    /// The instrument version string.
    pub instrument_version: Option<&'a str>,
    /// The baseline measurement.
    pub baseline_measurement: f64,
    /// The noise band.
    pub noise_band: f64,
    /// The held-out split digest.
    pub split_digest: &'a str,
    /// The pinned configuration refs.
    pub pinned_refs: Value,
    /// The metric_threshold level.
    pub threshold_level: &'a str,
    /// The metric_threshold version.
    pub threshold_version: i64,
    /// Why this baseline exists and how it was taken.
    pub reasoning: &'a str,
    /// The source evidence refs.
    pub source_evidence: Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// One eval version's baseline-relevant facts.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct EvalVersionBaselineInstrument {
    /// The locked held-out split digest (`None` when the split is not locked).
    pub split_sha256: Option<String>,
}

/// One benchmark suite's baseline-relevant facts.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BenchmarkSuiteBaselineInstrument {
    /// The suite's locked dataset seed hash.
    pub seed_sha256: String,
}

const BASELINE_COLUMNS: &str = "id, subject_kind, subject_ref, version, instrument_kind, \
    instrument_version_id, instrument_id, instrument_version, baseline_measurement, noise_band, \
    split_digest, pinned_refs, threshold_level, threshold_version, reasoning, source_evidence, \
    created_by, created_at";

/// Append the next version of a subject's baseline.
///
/// The version is `coalesce(max(version), 0) + 1` over (tenant, subject_kind, subject_ref),
/// computed under an advisory lock so concurrent writers cannot race the same version number.
/// Earlier versions remain untouched.
pub async fn upsert_baseline_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewBaseline<'_>,
) -> Result<BaselineRecord, sqlx::Error> {
    let lock_key = format!(
        "improvement_baseline:{}:{}:{}",
        tenant.as_uuid(),
        input.subject_kind,
        input.subject_ref
    );
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(lock_key.as_str())
        .execute(&mut *conn)
        .await?;

    let sql = format!(
        "INSERT INTO improvement_baseline
             (tenant_id, subject_kind, subject_ref, version, instrument_kind,
              instrument_version_id, instrument_id, instrument_version, baseline_measurement,
              noise_band, split_digest, pinned_refs, threshold_level, threshold_version,
              reasoning, source_evidence, created_by)
         SELECT $1, $2, $3, coalesce(max(version), 0) + 1, $4, $5, $6, $7, $8, $9, $10,
                $11, $12, $13, $14, $15, $16
           FROM improvement_baseline
          WHERE tenant_id = $1 AND subject_kind = $2 AND subject_ref = $3
         RETURNING {BASELINE_COLUMNS}"
    );
    sqlx::query_as::<_, BaselineRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.subject_kind)
        .bind(input.subject_ref)
        .bind(input.instrument_kind)
        .bind(input.instrument_version_id)
        .bind(input.instrument_id)
        .bind(input.instrument_version)
        .bind(input.baseline_measurement)
        .bind(input.noise_band)
        .bind(input.split_digest)
        .bind(&input.pinned_refs)
        .bind(input.threshold_level)
        .bind(input.threshold_version)
        .bind(input.reasoning)
        .bind(&input.source_evidence)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one baseline version by id.
pub async fn get_baseline_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<BaselineRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {BASELINE_COLUMNS}
           FROM improvement_baseline
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as::<_, BaselineRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read one version of a subject's baseline; `version = None` reads the latest version.
pub async fn get_baseline_by_subject_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_ref: &str,
    version: Option<i64>,
) -> Result<Option<BaselineRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {BASELINE_COLUMNS}
           FROM improvement_baseline
          WHERE tenant_id = $1
            AND subject_kind = $2
            AND subject_ref = $3
            AND ($4::bigint IS NULL OR version = $4)
          ORDER BY version DESC, created_at DESC, id DESC
          LIMIT 1"
    );
    sqlx::query_as::<_, BaselineRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(subject_kind)
        .bind(subject_ref)
        .bind(version)
        .fetch_optional(&mut *conn)
        .await
}

/// One keyset page of baseline versions, newest first, with optional subject/instrument filters.
pub async fn list_baselines_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: Option<&str>,
    subject_ref: Option<&str>,
    instrument_kind: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<BaselineRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {BASELINE_COLUMNS}
           FROM improvement_baseline
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR subject_kind = $2)
            AND ($3::text IS NULL OR subject_ref = $3)
            AND ($4::text IS NULL OR instrument_kind = $4)
            AND ($5::timestamptz IS NULL OR (created_at, id) < ($5, $6))
          ORDER BY created_at DESC, id DESC
          LIMIT $7"
    );
    sqlx::query_as::<_, BaselineRecord>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(subject_kind)
        .bind(subject_ref)
        .bind(instrument_kind)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit)
        .fetch_all(&mut *conn)
        .await
}

/// One eval version's split digest in this tenant; `None` when the version does not exist here.
pub async fn eval_version_baseline_instrument_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
) -> Result<Option<EvalVersionBaselineInstrument>, sqlx::Error> {
    sqlx::query_as(
        "SELECT split_sha256
           FROM eval_version
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(version_id)
    .fetch_optional(&mut *conn)
    .await
}

/// One benchmark suite's locked seed hash in this tenant; `None` when the suite does not exist.
pub async fn benchmark_suite_baseline_instrument_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    suite_id: Uuid,
) -> Result<Option<BenchmarkSuiteBaselineInstrument>, sqlx::Error> {
    sqlx::query_as(
        "SELECT seed_sha256
           FROM benchmark_suite
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(suite_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Whether a published contract tool exists in this tenant and carries an output schema.
///
/// `None` means no such published tool (or toolkit) exists; `Some(false)` means the tool
/// records no output contract; `Some(true)` means the tool is a usable contract instrument.
pub async fn published_tool_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tool_id: Uuid,
) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT (t.output_schema IS NOT NULL)
           FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
          WHERE t.tenant_id = $1
            AND t.id = $2
            AND t.status = 'published'
            AND k.status = 'published'",
    )
    .bind(tenant.as_uuid())
    .bind(tool_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Whether the named `metric_threshold` (level, version) exists in this tenant.
pub async fn metric_threshold_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    level: &str,
    version: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM metric_threshold
             WHERE tenant_id = $1 AND level = $2 AND version = $3
         )",
    )
    .bind(tenant.as_uuid())
    .bind(level)
    .bind(version)
    .fetch_one(&mut *conn)
    .await
}
