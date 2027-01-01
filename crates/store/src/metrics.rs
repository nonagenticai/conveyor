#![forbid(unsafe_code)]
//! T11 — the metrics read models over the existing ledgers (SPEC_V2 §7.5, §11.9; issue #84).
//!
//! Every function is `_tx`: the caller already opened a tenant-scoped transaction. Nothing here
//! stores a metric: the threshold and reconciliation writers store configuration and verdicts,
//! and every figure is an aggregate over `approval`, `benefit_profile`/`benefit_transition`,
//! `programme_tranche`/`programme_tranche_review`, `run` and `inference_call` at read time (D37).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The one read-time price of a tool call (SPEC_V2 §7.5, D52): the `tool_call` ledger row's
/// recorded cost, or zero when the destination priced none. Every tool-spend figure — the
/// inference usage report, `metrics.usage` and `billing.summary` — sums this expression over the
/// ledger at read time; none stores a roll-up. The enclosing statement must name `tool_call` as
/// `tc` and aggregate the values itself.
pub(crate) const TOOL_CALL_PRICE: &str = "coalesce(tc.cost, 0)";

/// The metrics store's failures.
#[derive(Debug, thiserror::Error)]
pub enum MetricsStoreError {
    /// A concurrent writer took the next threshold version.
    #[error("the metric threshold changed concurrently; re-read and retry")]
    Conflict,
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One stored threshold version.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ThresholdRecord {
    pub id: Uuid,
    pub level: String,
    pub version: i64,
    pub metrics: Value,
    pub note: String,
    pub created_at: DateTime<Utc>,
}

/// One gate's governance counts over a window.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GateCount {
    pub gate: String,
    pub approved: i64,
    pub rejected: i64,
    pub decided: i64,
    pub with_evidence: i64,
    /// Refusals the gate made in the window, from the ledger the engine writes after a call is
    /// refused (v1-w4b-5) — rejections are only one of the ways a gate says no.
    pub refused: i64,
    pub latency_seconds: Option<f64>,
}

/// One benefit profile, its latest transition and its latest reading (0071). The evaluation
/// fields are `None` when the profile has no `benefit_measurement` row.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct BenefitRow {
    pub id: Uuid,
    pub reference: String,
    pub status: String,
    pub baseline: Option<Value>,
    pub target: Option<Value>,
    pub baseline_measured_at: Option<DateTime<Utc>>,
    pub post_measured_at: Option<DateTime<Utc>>,
    /// When the transition was enacted; a `post` reading after this makes the benefit realised.
    pub enacted_at: Option<DateTime<Utc>>,
    /// The kind of the latest measurement (`baseline | interim | post`).
    pub measurement_kind: Option<String>,
    /// The latest measurement's target and actual values.
    pub measurement_target: Option<f64>,
    pub measurement_actual: Option<f64>,
    /// When the latest measurement was taken.
    pub measurement_measured_at: Option<DateTime<Utc>>,
    /// The latest `baseline` reading's actual value, used to orient a reduction target.
    pub baseline_actual: Option<f64>,
}

/// One programme risk row and its review date.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ProgrammeRiskRow {
    pub id: Uuid,
    pub code: String,
    pub title: String,
    pub severity: Option<String>,
    pub probability: Option<String>,
    pub impact: Option<i32>,
    pub status: String,
    pub owner_job_id: Option<Uuid>,
    pub review_at: Option<chrono::NaiveDate>,
}

/// One benefit put at risk by a non-met project dependency.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct BenefitAtRisk {
    pub reference: String,
    pub via_project: String,
}

/// One tranche and its latest review decision.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TrancheRow {
    pub id: Uuid,
    pub number: i32,
    pub state: String,
    pub decision: Option<String>,
}

/// Run counts over a window.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RunTotals {
    pub total: i64,
    pub failed: i64,
}

/// Token totals over a window.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TokenTotals {
    pub tokens: i64,
}

/// The latest version of each configured level, in C0–C5 order.
pub async fn latest_thresholds_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ThresholdRecord>, MetricsStoreError> {
    let rows = sqlx::query_as::<_, ThresholdRecord>(
        "SELECT DISTINCT ON (level) id, level, version, metrics, note, created_at
           FROM metric_threshold
          WHERE tenant_id = $1
          ORDER BY level, version DESC",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// Serialise the writers of one tenant's thresholds until the transaction ends.
///
/// The ladder is several rows and its first write decides whether the platform defaults are
/// installed at all, so a uniqueness rule per level is not enough to keep two writers apart.
pub(crate) async fn lock_thresholds_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("metric_threshold:{}", tenant.as_uuid()))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Insert the next version of one level. The version is per (tenant, level); an edit is a new
/// row, never an update, so a computed level can always name the version it used.
pub async fn insert_threshold_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    level: &str,
    metrics: &Value,
    note: &str,
    actor: Option<Uuid>,
) -> Result<ThresholdRecord, MetricsStoreError> {
    lock_thresholds_tx(&mut *conn, tenant).await?;
    let sql = "INSERT INTO metric_threshold (tenant_id, level, version, metrics, note, created_by)
               SELECT $1, $2, coalesce(max(version), 0) + 1, $3, $4, $5
                 FROM metric_threshold
                WHERE tenant_id = $1 AND level = $2
               RETURNING id, level, version, metrics, note, created_at";
    sqlx::query_as::<_, ThresholdRecord>(AssertSqlSafe(sql.to_owned()))
        .bind(tenant.as_uuid())
        .bind(level)
        .bind(metrics)
        .bind(note)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| match error {
            sqlx::Error::Database(ref db) if db.is_unique_violation() => {
                MetricsStoreError::Conflict
            }
            other => MetricsStoreError::Database(other),
        })
}

/// The governance counts per gate over `[since, until)`; the never-refused rule reads these.
/// Record one refused gate call (v1-w4b-5). Called by the engine's failure bookkeeping, in the
/// committed short transaction that also records the invocation and the audit event — a refusal
/// rolls the handler's own transaction back, so this cannot be written there.
pub async fn record_gate_refusal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    action: &str,
    reason: &str,
) -> Result<(), MetricsStoreError> {
    sqlx::query(
        "INSERT INTO gate_refusal (tenant_id, gate, action, reason)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(gate)
    .bind(action)
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn gate_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<Vec<GateCount>, MetricsStoreError> {
    let sql = "WITH refusals AS (
                   SELECT gate, count(*)::bigint AS refused
                     FROM gate_refusal
                    WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3
                    GROUP BY gate
               )
               SELECT a.gate,
                      count(*) FILTER (WHERE a.status = 'approved')::bigint AS approved,
                      count(*) FILTER (WHERE a.status = 'rejected')::bigint AS rejected,
                      count(*) FILTER (WHERE a.status IN ('approved', 'rejected'))::bigint AS decided,
                      count(*) FILTER (WHERE a.status IN ('approved', 'rejected')
                        AND ((a.meta ? 'evidence_ref' AND btrim(a.meta ->> 'evidence_ref') <> '')
                          OR (jsonb_typeof(a.meta -> 'evidence') = 'array'
                              AND jsonb_array_length(a.meta -> 'evidence') > 0)))::bigint AS with_evidence,
                      coalesce(r.refused, 0)::bigint AS refused,
                      (avg(extract(epoch FROM (a.updated_at - a.created_at)))
                        FILTER (WHERE a.status IN ('approved', 'rejected')))::double precision AS latency_seconds
                 FROM approval a
                 LEFT JOIN refusals r ON r.gate = a.gate
                WHERE a.tenant_id = $1 AND a.created_at >= $2 AND a.created_at < $3
                GROUP BY a.gate, r.refused
                ORDER BY a.gate";
    Ok(
        sqlx::query_as::<_, GateCount>(AssertSqlSafe(sql.to_owned()))
            .bind(tenant.as_uuid())
            .bind(since)
            .bind(until)
            .fetch_all(&mut *conn)
            .await?,
    )
}

/// The programme's benefit profiles with their latest transition and latest measurement.
pub async fn benefit_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<BenefitRow>, MetricsStoreError> {
    let sql = "SELECT b.id, b.reference, b.status, b.baseline, b.target,
                      t.baseline_measured_at, t.post_measured_at, t.enacted_at,
                      m.kind AS measurement_kind,
                      m.target_value AS measurement_target,
                      m.actual_value AS measurement_actual,
                      m.measured_at AS measurement_measured_at,
                      bm.actual_value AS baseline_actual
                 FROM benefit_profile b
                 LEFT JOIN LATERAL (
                     SELECT baseline_measured_at, post_measured_at, enacted_at
                       FROM benefit_transition
                      WHERE benefit_id = b.id AND tenant_id = b.tenant_id
                      ORDER BY created_at DESC, id DESC
                      LIMIT 1
                 ) t ON true
                 LEFT JOIN LATERAL (
                     SELECT kind, target_value::double precision AS target_value,
                            actual_value::double precision AS actual_value, measured_at
                       FROM benefit_measurement
                      WHERE benefit_id = b.id AND tenant_id = b.tenant_id
                      ORDER BY measured_at DESC, id DESC
                      LIMIT 1
                 ) m ON true
                 LEFT JOIN LATERAL (
                     SELECT actual_value::double precision AS actual_value
                       FROM benefit_measurement
                      WHERE benefit_id = b.id AND tenant_id = b.tenant_id AND kind = 'baseline'
                      ORDER BY measured_at DESC, id DESC
                      LIMIT 1
                 ) bm ON true
                WHERE b.tenant_id = $1 AND b.programme_id = $2 AND b.status <> 'retired'
                ORDER BY b.reference";
    Ok(
        sqlx::query_as::<_, BenefitRow>(AssertSqlSafe(sql.to_owned()))
            .bind(tenant.as_uuid())
            .bind(programme_id)
            .fetch_all(&mut *conn)
            .await?,
    )
}

/// Whether this tenant has any non-retired benefit profile — the evidence a threshold naming
/// `benefits.*` must be calibrated against before it is stored (AS-20 svc-20.2).
pub async fn has_benefit_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<bool, MetricsStoreError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1 FROM benefit_profile
              WHERE tenant_id = $1 AND status <> 'retired'
         )",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await?;
    Ok(exists)
}

/// The programme's risk register (0070), reviewed by date. A risk with no review date sorts
/// last: it is not overdue, but it is not scheduled either.
pub async fn programme_risk_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<ProgrammeRiskRow>, MetricsStoreError> {
    let sql = "SELECT id, code, title, severity, probability, impact, status, owner_job_id,
                      review_at
                 FROM project_register_item
                WHERE tenant_id = $1 AND programme_id = $2 AND kind = 'risk'
                ORDER BY review_at NULLS LAST, created_at DESC, id DESC";
    Ok(
        sqlx::query_as::<_, ProgrammeRiskRow>(AssertSqlSafe(sql.to_owned()))
            .bind(tenant.as_uuid())
            .bind(programme_id)
            .fetch_all(&mut *conn)
            .await?,
    )
}

/// The benefits whose map names an output of a project that a non-met dependency points at.
pub async fn benefit_at_risk_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<BenefitAtRisk>, MetricsStoreError> {
    let sql = "SELECT DISTINCT b.reference, p.key AS via_project
                 FROM project_dependency d
                 JOIN project p ON p.id = d.to_project AND p.tenant_id = d.tenant_id
                 JOIN benefit_link l ON l.tenant_id = d.tenant_id AND l.programme_id = d.programme_id
                 JOIN benefit_profile b ON b.id = l.benefit_id AND b.tenant_id = l.tenant_id
                WHERE d.tenant_id = $1 AND d.programme_id = $2
                  AND d.status <> 'met'
                  AND (l.output_ref = p.key OR l.output_ref = p.name)
                ORDER BY b.reference";
    Ok(
        sqlx::query_as::<_, BenefitAtRisk>(AssertSqlSafe(sql.to_owned()))
            .bind(tenant.as_uuid())
            .bind(programme_id)
            .fetch_all(&mut *conn)
            .await?,
    )
}

/// The programme's tranches and their latest recorded review decision.
pub async fn tranche_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<TrancheRow>, MetricsStoreError> {
    let sql = "SELECT t.id, t.number, t.state, r.decision
                 FROM programme_tranche t
                 LEFT JOIN LATERAL (
                     SELECT decision
                       FROM programme_tranche_review
                      WHERE tranche_id = t.id AND tenant_id = t.tenant_id
                      ORDER BY reviewed_at DESC, id DESC
                      LIMIT 1
                 ) r ON true
                WHERE t.tenant_id = $1 AND t.programme_id = $2
                ORDER BY t.number";
    Ok(
        sqlx::query_as::<_, TrancheRow>(AssertSqlSafe(sql.to_owned()))
            .bind(tenant.as_uuid())
            .bind(programme_id)
            .fetch_all(&mut *conn)
            .await?,
    )
}

/// Run counts over `[since, until)`.
pub async fn run_totals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<RunTotals, MetricsStoreError> {
    let sql = "SELECT count(*)::bigint AS total,
                      count(*) FILTER (WHERE status = 'failed')::bigint AS failed
                 FROM run
                WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3";
    Ok(
        sqlx::query_as::<_, RunTotals>(AssertSqlSafe(sql.to_owned()))
            .bind(tenant.as_uuid())
            .bind(since)
            .bind(until)
            .fetch_one(&mut *conn)
            .await?,
    )
}

/// Rework counts over `[since, until)`: the terms of the rework rate.
#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct ReworkTotals {
    /// Every run in the window — the ratio's denominator.
    pub total: i64,
    /// The runs that were rework: a retry, or a run an approval returned.
    pub rework: i64,
}

/// Rework is derived at read time from the run and approval rows, never stored (D37).
///
/// A run is rework when the card was executed again on a later attempt (`run.attempt > 1`, the
/// sequence [`super::run::next_attempt_for_card_tx`] derives) or when an [`approval`] on it has
/// `status = 'rejected'` — the card was returned. Both counts are returned beside each other so a
/// caller can expose the ratio with its own terms; the rate itself is the caller's division.
pub async fn rework_totals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<ReworkTotals, MetricsStoreError> {
    let row = sqlx::query_as::<_, ReworkTotals>(
        "SELECT count(*)::bigint AS total,
                count(*) FILTER (
                    WHERE r.attempt > 1
                       OR EXISTS (
                           SELECT 1
                             FROM approval a
                            WHERE a.tenant_id = r.tenant_id
                              AND a.run_id = r.id
                              AND a.status = 'rejected'
                       ))::bigint AS rework
           FROM run r
          WHERE r.tenant_id = $1 AND r.created_at >= $2 AND r.created_at < $3
            AND ($4::uuid IS NULL OR r.project_id = $4)",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row)
}

/// Tokens recorded in the inference ledger over `[since, until)`.
pub async fn token_totals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<TokenTotals, MetricsStoreError> {
    let sql = "SELECT coalesce(sum(prompt_tokens + completion_tokens), 0)::bigint AS tokens
                 FROM inference_call
                WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3";
    Ok(
        sqlx::query_as::<_, TokenTotals>(AssertSqlSafe(sql.to_owned()))
            .bind(tenant.as_uuid())
            .bind(since)
            .bind(until)
            .fetch_one(&mut *conn)
            .await?,
    )
}

// ── metering levels and the run drill-down (P1.2/P1.3) ───────────────────────────────────

/// One metering row at a level. `cost_usd` is derived at read time from `commercial_price`;
/// `tool_cost_usd` is the same read-time derivation over the `tool_call` ledger (the recorded
/// per-call price, [`TOOL_CALL_PRICE`], summed — never a stored roll-up). A call whose
/// attribution is missing lands under `unattributed`.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageRow {
    pub key: String,
    pub calls: i64,
    pub tool_calls: i64,
    pub tokens: i64,
    pub cost_usd: f64,
    pub tool_cost_usd: f64,
    pub priced_calls: i64,
    pub unpriced_calls: i64,
    pub runs: i64,
    /// The third D52 source (T19, #606): accepted attendance × closed duration, at the same
    /// grain as tokens and tool calls.
    pub participant_hours: f64,
}

/// One run step's spend.
#[derive(Debug, Clone, PartialEq)]
pub struct StepUsage {
    pub step_id: Option<Uuid>,
    pub action: Option<String>,
    pub position: Option<i32>,
    pub tokens: i64,
    pub cost_usd: f64,
    pub tool_cost_usd: f64,
}

/// One inference call at the drill-down grain.
#[derive(Debug, Clone, PartialEq)]
pub struct CallUsage {
    pub id: Uuid,
    pub model: String,
    pub tokens: i64,
    pub cost_usd: Option<f64>,
    pub created_at: DateTime<Utc>,
}

/// One tool call at the drill-down grain.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolCallUsage {
    pub id: Uuid,
    pub tool_key: String,
    pub cost_usd: Option<f64>,
    pub created_at: DateTime<Utc>,
}

/// The run's total and its drill-down.
#[derive(Debug, Clone, PartialEq)]
pub struct RunDrilldown {
    pub run_id: Uuid,
    pub tokens: i64,
    pub cost_usd: f64,
    pub tool_cost_usd: f64,
    pub steps: Vec<StepUsage>,
    pub calls: Vec<CallUsage>,
    pub tool_calls: Vec<ToolCallUsage>,
}

/// The closed metering level set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeteringLevel {
    Tenant,
    Department,
    Programme,
    Project,
    Job,
    Run,
    Step,
    Call,
}

impl MeteringLevel {
    /// Parse the action's level spelling.
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "tenant" => Self::Tenant,
            "department" => Self::Department,
            "programme" => Self::Programme,
            "project" => Self::Project,
            "job" => Self::Job,
            "run" => Self::Run,
            "step" => Self::Step,
            "call" => Self::Call,
            _ => return None,
        })
    }

    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::Department => "department",
            Self::Programme => "programme",
            Self::Project => "project",
            Self::Job => "job",
            Self::Run => "run",
            Self::Step => "step",
            Self::Call => "call",
        }
    }

    /// The grouping expression over the attributed CTEs. `priced` exposes `id`, `run_id`,
    /// `run_step_id`, `caller_kind`, `project_id`, `job_binding_id`, `programme_id` and
    /// `department`.
    fn key(self) -> &'static str {
        match self {
            Self::Tenant => "'tenant'",
            Self::Department => "coalesce(department, 'unattributed')",
            Self::Programme => "coalesce(programme_id::text, 'unattributed')",
            Self::Project => "coalesce(project_id::text, 'unattributed')",
            Self::Job => "coalesce(job_binding_id::text, 'unattributed')",
            Self::Run => "coalesce(run_id::text, 'unattributed')",
            Self::Step => "coalesce(run_step_id::text, 'unattributed')",
            Self::Call => "id::text",
        }
    }
}

/// The per-level attribution filter, applied to the run/project/programme columns.
fn level_filter(level: MeteringLevel, filter: Option<Uuid>) -> (String, bool) {
    let Some(id) = filter else {
        return (String::new(), false);
    };
    let clause = match level {
        MeteringLevel::Programme => " AND programme_id = $4",
        MeteringLevel::Project => " AND project_id = $4",
        MeteringLevel::Job => " AND job_binding_id = $4",
        MeteringLevel::Run | MeteringLevel::Step | MeteringLevel::Call => " AND run_id = $4",
        MeteringLevel::Tenant | MeteringLevel::Department => "",
    };
    (clause.to_owned(), !clause.is_empty() && id != Uuid::nil())
}

/// Every metering level recomputes from the ledgers; no row is stored.
pub async fn usage_by_level_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    level: MeteringLevel,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
    filter: Option<Uuid>,
) -> Result<Vec<UsageRow>, MetricsStoreError> {
    let key = level.key();
    // `caller_kind = 'other'` is the synthetic/administrative caller: it is its own explicit
    // bucket, never a project's usage, even when the call carries a run.
    let inference_key = match level {
        MeteringLevel::Project => {
            "CASE WHEN caller_kind = 'other' THEN 'unattributed' \
             ELSE coalesce(project_id::text, 'unattributed') END"
        }
        _ => key,
    };
    let (filter_clause, has_filter) = level_filter(level, filter);
    let inference = format!(
        "WITH priced AS (
             SELECT ic.id, ic.run_id, ic.run_step_id, ic.caller_kind, r.project_id,
                    r.job_binding_id, p.programme_id,
                    coalesce(dep.name, 'unattributed') AS department,
                    (ic.prompt_tokens + ic.completion_tokens)::bigint AS tokens,
                    CASE
                        WHEN pr.model IS NULL THEN NULL
                        WHEN pr.unit = 'token' THEN
                            (ic.prompt_tokens::numeric * pr.input_usd_per_1m
                             + ic.completion_tokens::numeric * pr.output_usd_per_1m) / 1000000
                        WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * pr.unit_usd
                        ELSE NULL
                    END AS cost
               FROM inference_call ic
               LEFT JOIN run r ON r.id = ic.run_id
               LEFT JOIN project p ON p.id = r.project_id
               LEFT JOIN job_binding jb ON jb.id = r.job_binding_id
               LEFT JOIN job_department jd ON jd.job_id = jb.job_id AND jd.is_primary
               LEFT JOIN department dep ON dep.id = jd.department_id
               LEFT JOIN commercial_price pr
                      ON pr.model = coalesce(ic.served_model, ic.model)
                     AND ((pr.unit = 'token' AND ic.usage_unit IS NULL) OR pr.unit = ic.usage_unit)
              WHERE ic.tenant_id = $1 AND ic.created_at >= $2 AND ic.created_at < $3{filter_clause}
         )
         SELECT {inference_key} AS key,
                count(*)::bigint AS calls,
                coalesce(sum(tokens), 0)::bigint AS tokens,
                coalesce(round(sum(cost), 6), 0)::double precision AS cost_usd,
                count(cost)::bigint AS priced_calls,
                (count(*) - count(cost))::bigint AS unpriced_calls,
                count(DISTINCT run_id)::bigint AS runs
           FROM priced
          GROUP BY 1
          ORDER BY 1"
    );
    let tools = format!(
        "WITH attributed AS (
             SELECT tc.id, tc.run_id, tc.run_step_id, r.project_id, r.job_binding_id,
                    p.programme_id,
                    coalesce(dep.name, 'unattributed') AS department,
                    {TOOL_CALL_PRICE}::numeric AS cost
               FROM tool_call tc
               LEFT JOIN run r ON r.id = tc.run_id
               LEFT JOIN project p ON p.id = r.project_id
               LEFT JOIN job_binding jb ON jb.id = r.job_binding_id
               LEFT JOIN job_department jd ON jd.job_id = jb.job_id AND jd.is_primary
               LEFT JOIN department dep ON dep.id = jd.department_id
              WHERE tc.tenant_id = $1 AND tc.created_at >= $2 AND tc.created_at < $3
                AND tc.status <> 'refused'{filter_clause}
         )
         SELECT {key} AS key,
                count(*)::bigint AS tool_calls,
                coalesce(round(sum(cost), 6), 0)::double precision AS cost_usd,
                count(DISTINCT run_id)::bigint AS runs
           FROM attributed
          GROUP BY 1
          ORDER BY 1"
    );
    let mut rows: BTreeMap<String, UsageRow> = BTreeMap::new();
    for row in fetch_inference_level(
        &mut *conn, &inference, tenant, since, until, filter, has_filter,
    )
    .await?
    {
        rows.insert(row.key.clone(), row);
    }
    for (key, tool_calls, cost, runs) in
        fetch_tool_level(&mut *conn, &tools, tenant, since, until, filter, has_filter).await?
    {
        let row = rows.entry(key.clone()).or_insert_with(|| UsageRow {
            key,
            calls: 0,
            tool_calls: 0,
            tokens: 0,
            cost_usd: 0.0,
            tool_cost_usd: 0.0,
            priced_calls: 0,
            unpriced_calls: 0,
            runs: 0,
            participant_hours: 0.0,
        });
        row.tool_calls += tool_calls;
        row.tool_cost_usd = cost;
        row.runs = row.runs.max(runs);
    }
    // The third source: a closed meeting's accepted seats × its actual duration (capped by the
    // type's timebox). Run/step/call have no meeting grain, so they carry no hours.
    if !matches!(
        level,
        MeteringLevel::Run | MeteringLevel::Step | MeteringLevel::Call
    ) {
        let hours = format!(
            "WITH attended AS (
                 SELECT m.id,
                        NULL::uuid AS run_id,
                        NULL::uuid AS run_step_id,
                        b.project_id,
                        CASE WHEN a.participant_kind = 'job_binding'
                             THEN a.participant_id END AS job_binding_id,
                        p.programme_id,
                        coalesce(dep.name, 'unattributed') AS department,
                        EXTRACT(EPOCH FROM least(m.closed_at - m.opens_at, t.timebox))
                            / 3600.0 AS hours
                   FROM meeting m
                   JOIN meeting_type t ON t.id = m.meeting_type_id
                        AND t.tenant_id = m.tenant_id
                   JOIN meeting_attendance a ON a.meeting_id = m.id
                        AND a.tenant_id = m.tenant_id
                        AND a.response_state = 'accepted' AND a.seat <> 'observer'
                   JOIN card c ON c.id = m.card_id AND c.tenant_id = m.tenant_id
                   JOIN board b ON b.id = c.board_id AND b.tenant_id = m.tenant_id
                   JOIN project p ON p.id = b.project_id AND p.tenant_id = m.tenant_id
                   LEFT JOIN job_binding jb ON a.participant_kind = 'job_binding'
                        AND jb.id = a.participant_id AND jb.tenant_id = m.tenant_id
                   LEFT JOIN job_department jd ON jd.job_id = jb.job_id AND jd.is_primary
                   LEFT JOIN department dep ON dep.id = coalesce(a.department_id, jd.department_id)
                        AND dep.tenant_id = m.tenant_id
                  WHERE m.tenant_id = $1 AND m.status = 'closed'
                    AND m.closed_at IS NOT NULL AND m.opens_at IS NOT NULL
                    AND m.closed_at >= $2 AND m.closed_at < $3{filter_clause}
             )
             SELECT {key} AS key,
                    coalesce(sum(hours), 0)::double precision AS participant_hours
               FROM attended
              GROUP BY 1
              ORDER BY 1"
        );
        for (key, participant_hours) in
            fetch_hours_level(&mut *conn, &hours, tenant, since, until, filter, has_filter).await?
        {
            let row = rows.entry(key.clone()).or_insert_with(|| UsageRow {
                key,
                calls: 0,
                tool_calls: 0,
                tokens: 0,
                cost_usd: 0.0,
                tool_cost_usd: 0.0,
                priced_calls: 0,
                unpriced_calls: 0,
                runs: 0,
                participant_hours: 0.0,
            });
            row.participant_hours = participant_hours;
        }
    }
    Ok(rows.into_values().collect())
}

async fn fetch_hours_level(
    conn: &mut PgConnection,
    sql: &str,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
    filter: Option<Uuid>,
    has_filter: bool,
) -> Result<Vec<(String, f64)>, MetricsStoreError> {
    let mut query = sqlx::query_as::<_, (String, f64)>(AssertSqlSafe(sql.to_owned()))
        .bind(tenant.as_uuid())
        .bind(since)
        .bind(until);
    if has_filter {
        query = query.bind(filter);
    }
    Ok(query.fetch_all(&mut *conn).await?)
}

#[derive(Debug, sqlx::FromRow)]
struct InferenceLevelRow {
    key: String,
    calls: i64,
    tokens: i64,
    cost_usd: f64,
    priced_calls: i64,
    unpriced_calls: i64,
    runs: i64,
}

async fn fetch_inference_level(
    conn: &mut PgConnection,
    sql: &str,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
    filter: Option<Uuid>,
    has_filter: bool,
) -> Result<Vec<UsageRow>, MetricsStoreError> {
    let mut query = sqlx::query_as::<_, InferenceLevelRow>(AssertSqlSafe(sql.to_owned()))
        .bind(tenant.as_uuid())
        .bind(since)
        .bind(until);
    if has_filter {
        query = query.bind(filter);
    }
    Ok(query
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(|row| UsageRow {
            key: row.key,
            calls: row.calls,
            tool_calls: 0,
            tokens: row.tokens,
            cost_usd: row.cost_usd,
            tool_cost_usd: 0.0,
            priced_calls: row.priced_calls,
            unpriced_calls: row.unpriced_calls,
            runs: row.runs,
            participant_hours: 0.0,
        })
        .collect())
}

#[derive(Debug, sqlx::FromRow)]
struct ToolLevelRow {
    key: String,
    tool_calls: i64,
    cost_usd: f64,
    runs: i64,
}

async fn fetch_tool_level(
    conn: &mut PgConnection,
    sql: &str,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
    filter: Option<Uuid>,
    has_filter: bool,
) -> Result<Vec<(String, i64, f64, i64)>, MetricsStoreError> {
    let mut query = sqlx::query_as::<_, ToolLevelRow>(AssertSqlSafe(sql.to_owned()))
        .bind(tenant.as_uuid())
        .bind(since)
        .bind(until);
    if has_filter {
        query = query.bind(filter);
    }
    Ok(query
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(|row| (row.key, row.tool_calls, row.cost_usd, row.runs))
        .collect())
}

/// The run's total and the step/call rows it is the sum of (P1.3).
pub async fn run_drilldown_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<RunDrilldown, MetricsStoreError> {
    let total = sqlx::query_as::<_, (i64, f64, f64)>(AssertSqlSafe(format!(
        "SELECT coalesce(sum(ic.prompt_tokens + ic.completion_tokens), 0)::bigint,
                coalesce(round(sum(CASE
                    WHEN pr.model IS NULL THEN NULL
                    WHEN pr.unit = 'token' THEN
                        (ic.prompt_tokens::numeric * pr.input_usd_per_1m
                         + ic.completion_tokens::numeric * pr.output_usd_per_1m) / 1000000
                    WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * pr.unit_usd
                    ELSE NULL END), 6), 0)::double precision,
                coalesce((SELECT round(sum({TOOL_CALL_PRICE}), 6)::double precision
                            FROM tool_call tc
                           WHERE tc.tenant_id = $1 AND tc.run_id = $2), 0)
           FROM inference_call ic
           LEFT JOIN commercial_price pr
                  ON pr.model = coalesce(ic.served_model, ic.model)
                 AND ((pr.unit = 'token' AND ic.usage_unit IS NULL) OR pr.unit = ic.usage_unit)
          WHERE ic.tenant_id = $1 AND ic.run_id = $2"
    )))
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *conn)
    .await?;
    let steps = sqlx::query_as::<_, (Option<Uuid>, Option<String>, Option<i32>, i64, f64, f64)>(
        AssertSqlSafe(format!(
            "WITH calls AS (
             SELECT ic.run_step_id,
                    (ic.prompt_tokens + ic.completion_tokens)::bigint AS tokens,
                    CASE
                        WHEN pr.model IS NULL THEN NULL
                        WHEN pr.unit = 'token' THEN
                            (ic.prompt_tokens::numeric * pr.input_usd_per_1m
                             + ic.completion_tokens::numeric * pr.output_usd_per_1m) / 1000000
                        WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * pr.unit_usd
                        ELSE NULL
                    END AS cost
               FROM inference_call ic
               LEFT JOIN commercial_price pr
                      ON pr.model = coalesce(ic.served_model, ic.model)
                     AND ((pr.unit = 'token' AND ic.usage_unit IS NULL) OR pr.unit = ic.usage_unit)
              WHERE ic.tenant_id = $1 AND ic.run_id = $2
         ), tools AS (
             SELECT tc.run_step_id, {TOOL_CALL_PRICE}::numeric AS cost
               FROM tool_call tc
              WHERE tc.tenant_id = $1 AND tc.run_id = $2
         )
         SELECT s.id, s.action, s.position,
                coalesce(c.tokens, 0)::bigint,
                coalesce(round(c.cost, 6), 0)::double precision,
                coalesce(round(t.cost, 6), 0)::double precision
           FROM run_step s
           LEFT JOIN (SELECT run_step_id, sum(tokens)::bigint AS tokens, sum(cost) AS cost
                        FROM calls GROUP BY run_step_id) c ON c.run_step_id = s.id
           LEFT JOIN (SELECT run_step_id, sum(cost) AS cost
                        FROM tools GROUP BY run_step_id) t ON t.run_step_id = s.id
          WHERE s.tenant_id = $1 AND s.run_id = $2
          ORDER BY s.position, s.id"
        )),
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_all(&mut *conn)
    .await?;
    let calls = sqlx::query_as::<_, (Uuid, String, i64, Option<f64>, DateTime<Utc>)>(
        "SELECT ic.id, coalesce(ic.served_model, ic.model),
                (ic.prompt_tokens + ic.completion_tokens)::bigint,
                CASE
                    WHEN pr.model IS NULL THEN NULL
                    WHEN pr.unit = 'token' THEN
                        (ic.prompt_tokens::numeric * pr.input_usd_per_1m
                         + ic.completion_tokens::numeric * pr.output_usd_per_1m) / 1000000
                    WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * pr.unit_usd
                    ELSE NULL
                END::double precision,
                ic.created_at
           FROM inference_call ic
           LEFT JOIN commercial_price pr
                  ON pr.model = coalesce(ic.served_model, ic.model)
                 AND ((pr.unit = 'token' AND ic.usage_unit IS NULL) OR pr.unit = ic.usage_unit)
          WHERE ic.tenant_id = $1 AND ic.run_id = $2
          ORDER BY ic.created_at, ic.id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_all(&mut *conn)
    .await?;
    let tool_calls = sqlx::query_as::<_, (Uuid, String, Option<f64>, DateTime<Utc>)>(
        "SELECT id, tool_key, cost::double precision, created_at
           FROM tool_call WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(RunDrilldown {
        run_id,
        tokens: total.0,
        cost_usd: total.1,
        tool_cost_usd: total.2,
        steps: steps
            .into_iter()
            .map(|row| StepUsage {
                step_id: row.0,
                action: row.1,
                position: row.2,
                tokens: row.3,
                cost_usd: row.4,
                tool_cost_usd: row.5,
            })
            .collect(),
        calls: calls
            .into_iter()
            .map(|row| CallUsage {
                id: row.0,
                model: row.1,
                tokens: row.2,
                cost_usd: row.3,
                created_at: row.4,
            })
            .collect(),
        tool_calls: tool_calls
            .into_iter()
            .map(|row| ToolCallUsage {
                id: row.0,
                tool_key: row.1,
                cost_usd: row.2,
                created_at: row.3,
            })
            .collect(),
    })
}

// ── the derived cost and the reconciliation record (P2) ──────────────────────────────────

/// The reconciliation row to write. A struct, not ten arguments: the shape is the record.
pub struct NewReconciliation<'a> {
    pub period_start: chrono::NaiveDate,
    pub period_end: chrono::NaiveDate,
    pub conveyor_usd: Option<f64>,
    pub billing_usd: Option<f64>,
    pub delta_usd: Option<f64>,
    pub state: &'a str,
    pub upstream_error: Option<&'a str>,
    pub incident_card_id: Option<Uuid>,
    pub actor: Option<Uuid>,
}

/// Record (or re-record) one period's verdict. The unique period makes a re-run an update.
pub async fn record_reconciliation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: NewReconciliation<'_>,
) -> Result<Uuid, MetricsStoreError> {
    let sql = "INSERT INTO metric_reconciliation
                   (tenant_id, period_start, period_end, conveyor_usd, billing_usd, delta_usd,
                    state, upstream_error, incident_card_id, recorded_by)
               VALUES ($1, $2, $3, $4::double precision, $5::double precision, $6::double precision,
                       $7, $8, $9, $10)
               ON CONFLICT (tenant_id, period_start, period_end) DO UPDATE
                   SET conveyor_usd = EXCLUDED.conveyor_usd,
                       billing_usd = EXCLUDED.billing_usd,
                       delta_usd = EXCLUDED.delta_usd,
                       state = EXCLUDED.state,
                       upstream_error = EXCLUDED.upstream_error,
                       incident_card_id = EXCLUDED.incident_card_id,
                       recorded_by = EXCLUDED.recorded_by,
                       created_at = now()
               RETURNING id";
    Ok(sqlx::query_scalar(AssertSqlSafe(sql.to_owned()))
        .bind(tenant.as_uuid())
        .bind(record.period_start)
        .bind(record.period_end)
        .bind(record.conveyor_usd)
        .bind(record.billing_usd)
        .bind(record.delta_usd)
        .bind(record.state)
        .bind(record.upstream_error)
        .bind(record.incident_card_id)
        .bind(record.actor)
        .fetch_one(&mut *conn)
        .await?)
}

/// One recorded reconciliation period, as the read action serves it.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReconciliationRecord {
    pub period_start: chrono::NaiveDate,
    pub period_end: chrono::NaiveDate,
    pub conveyor_usd: Option<f64>,
    pub billing_usd: Option<f64>,
    pub delta_usd: Option<f64>,
    pub state: String,
    pub upstream_error: Option<String>,
    pub incident_card_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

/// The recorded verdicts, newest period first. The table holds one row per period (its unique
/// constraint makes a re-run an update), so this is the latest state per period; the caller
/// derives the trend from consecutive deltas and reads the incident link from the row.
pub async fn list_reconciliations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    limit: i64,
) -> Result<Vec<ReconciliationRecord>, MetricsStoreError> {
    Ok(sqlx::query_as(
        "SELECT period_start, period_end,
                conveyor_usd::double precision AS conveyor_usd,
                billing_usd::double precision AS billing_usd,
                delta_usd::double precision AS delta_usd,
                state, upstream_error, incident_card_id, created_at
           FROM metric_reconciliation
          WHERE tenant_id = $1
          ORDER BY period_start DESC, period_end DESC
          LIMIT $2",
    )
    .bind(tenant.as_uuid())
    .bind(limit.clamp(1, 365))
    .fetch_all(&mut *conn)
    .await?)
}

/// The conveyor's own derived spend over `[since, until)`: inference cost from the price catalogue
/// plus the ledger's recorded tool cost. Unpriced calls contribute tokens but no money; the
/// reconciliation reports a figure only when both sides can be read (P2.3 never invents a zero).
pub async fn conveyor_cost_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<f64, MetricsStoreError> {
    let inference: f64 = sqlx::query_scalar(
        "SELECT coalesce(round(sum(CASE
                    WHEN pr.model IS NULL THEN NULL
                    WHEN pr.unit = 'token' THEN
                        (ic.prompt_tokens::numeric * pr.input_usd_per_1m
                         + ic.completion_tokens::numeric * pr.output_usd_per_1m) / 1000000
                    WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * pr.unit_usd
                    ELSE NULL END), 6), 0)::double precision
           FROM inference_call ic
           LEFT JOIN commercial_price pr
                  ON pr.model = coalesce(ic.served_model, ic.model)
                 AND ((pr.unit = 'token' AND ic.usage_unit IS NULL) OR pr.unit = ic.usage_unit)
          WHERE ic.tenant_id = $1 AND ic.created_at >= $2 AND ic.created_at < $3",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?;
    let tools: f64 = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT coalesce(round(sum({TOOL_CALL_PRICE}), 6), 0)::double precision
           FROM tool_call tc
          WHERE tc.tenant_id = $1 AND tc.created_at >= $2 AND tc.created_at < $3"
    )))
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?;
    Ok(((inference + tools) * 1_000_000.0).round() / 1_000_000.0)
}

/// One window's usage, as the conveyor's own ledgers report it.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageSummary {
    /// Derived spend over the window: inference from the price catalogue, tools from the ledger.
    pub total_usd: f64,
    /// Model calls recorded in the window.
    pub inference_calls: i64,
    /// Tool calls recorded in the window.
    pub tool_calls: i64,
    /// Calls the price catalogue or the tool ledger could not price. A nonzero count makes the
    /// window's total incomplete: a summary may report it, and a reconciliation must refuse an
    /// exact verdict while it is nonzero (v1-p75-6).
    pub unpriced_calls: i64,
}

/// The ledger summary `billing.summary` serves (issue #450; SPEC_V2 §11.3, #46).
///
/// The Python billing service is not a conveyor dependency: the figure is the same
/// [`conveyor_cost_tx`] derivation the reconciliation already trusts, plus the two call counts.
/// An empty window is a zero with zero calls — never an upstream error.
pub async fn usage_summary_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<UsageSummary, MetricsStoreError> {
    let total_usd = conveyor_cost_tx(&mut *conn, tenant, since, until).await?;
    let inference_calls: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM inference_call
          WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?;
    let tool_calls: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM tool_call
          WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3
            AND status <> 'refused'",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?;
    // A call is unpriced when the cost derivation could not price it: an inference call whose
    // model/unit has no catalogue row, or a tool call the ledger recorded without a cost. The
    // join is the same one `conveyor_cost_tx` uses, so the count names exactly the rows whose
    // contribution to `total_usd` is a silent zero.
    let unpriced_inference: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint
           FROM inference_call ic
           LEFT JOIN commercial_price pr
                  ON pr.model = coalesce(ic.served_model, ic.model)
                 AND ((pr.unit = 'token' AND ic.usage_unit IS NULL) OR pr.unit = ic.usage_unit)
          WHERE ic.tenant_id = $1 AND ic.created_at >= $2 AND ic.created_at < $3
            AND pr.model IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?;
    let unpriced_tools: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM tool_call
          WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3
            AND cost IS NULL
            AND status <> 'refused'",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?;
    Ok(UsageSummary {
        total_usd,
        inference_calls,
        tool_calls,
        unpriced_calls: unpriced_inference + unpriced_tools,
    })
}

// ── the knowledge figures (v1-w1c-6) ────────────────────────────────────────────────────

/// Record one `knowledge.query` retrieval for the pack-hit rate.
///
/// Called by the query handler inside its own transaction: the row exists exactly when the
/// retrieval answered, so the rate's denominator is the number of retrievals, not of queries.
pub async fn record_knowledge_retrieval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    packs: i64,
    hits: i64,
    degraded: bool,
    run_id: Option<Uuid>,
) -> Result<(), MetricsStoreError> {
    sqlx::query(
        "INSERT INTO knowledge_retrieval (tenant_id, capability_id, packs, hits, degraded, run_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .bind(packs)
    .bind(hits)
    .bind(degraded)
    .bind(run_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Retrievals in the window, and those with at least one hit.
pub async fn knowledge_retrieval_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<(i64, i64), MetricsStoreError> {
    Ok(sqlx::query_as(
        "SELECT count(*)::bigint,
                count(*) FILTER (WHERE hits > 0)::bigint
           FROM knowledge_retrieval
          WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?)
}

/// Lessons promoted, and lessons decided (promoted or rejected), by their latest state change.
///
/// `updated_at` is the state transition: a proposal that is still `proposed` is not a decision
/// and never enters the denominator.
pub async fn lesson_promotion_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<(i64, i64), MetricsStoreError> {
    Ok(sqlx::query_as(
        "SELECT count(*) FILTER (WHERE state = 'promoted')::bigint,
                count(*) FILTER (WHERE state IN ('promoted', 'rejected'))::bigint
           FROM lesson
          WHERE tenant_id = $1 AND updated_at >= $2 AND updated_at < $3",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?)
}

// ── flow (P1.1) ─────────────────────────────────────────────────────────────────────────

/// The card-population scope `metrics.flow` reads.
///
/// `project_id` filters the board's project directly. The three feature-scope filters walk the
/// SAFe chain card → feature → tranche → programme; naming any of them excludes a card with no
/// feature, because such a card is outside the chain by definition.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlowFilter {
    pub project_id: Option<Uuid>,
    pub programme_id: Option<Uuid>,
    pub tranche_id: Option<Uuid>,
    pub team_id: Option<Uuid>,
}

impl FlowFilter {
    fn feature_scoped(&self) -> bool {
        self.programme_id.is_some() || self.tranche_id.is_some() || self.team_id.is_some()
    }

    /// The JOIN and WHERE fragments over the card alias `c`, with placeholders from `start`.
    fn fragments(&self, start: usize) -> (String, String, Vec<Uuid>) {
        let mut joins = String::new();
        let mut wheres = String::new();
        let mut binds: Vec<Uuid> = Vec::new();
        if self.feature_scoped() {
            joins.push_str(" JOIN feature f ON f.id = c.feature_id");
        }
        if self.programme_id.is_some() {
            joins.push_str(" JOIN programme_tranche tr ON tr.id = f.tranche_id");
        }
        for (clause, value) in [
            (" AND b.project_id = $", self.project_id),
            (" AND f.tranche_id = $", self.tranche_id),
            (" AND f.team_id = $", self.team_id),
            (" AND tr.programme_id = $", self.programme_id),
        ] {
            if let Some(id) = value {
                let at = start + binds.len();
                wheres.push_str(&format!("{clause}{at}"));
                binds.push(id);
            }
        }
        (joins, wheres, binds)
    }
}

/// The flow metrics, all read-time aggregates over `card`, `list` and the `card.moved` outbox.
#[derive(Debug, Clone, PartialEq)]
pub struct FlowRow {
    pub wip: i64,
    pub throughput: i64,
    pub lead_time_seconds: Option<f64>,
    pub cycle_time_seconds: Option<f64>,
    pub queue_time_seconds: Option<f64>,
    pub block_time_seconds: Option<f64>,
    pub flow_efficiency: Option<f64>,
}

/// WIP is the cards in an `active` or `waiting` list now; the times are over the cards that moved
/// into a `done` list inside the window, using their full event history for the earlier spans.
/// Every named [`FlowFilter`] field narrows the card population; the unfiltered read keeps the
/// plain board rows.
pub async fn flow_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &FlowFilter,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<FlowRow, MetricsStoreError> {
    let (wip_join, wip_where, wip_binds) = filter.fragments(2);
    let wip_sql = format!(
        "SELECT count(*)::bigint
           FROM card c
           JOIN board b ON b.id = c.board_id
           JOIN list l ON l.id = c.list_id{wip_join}
          WHERE c.tenant_id = $1 AND c.archived_at IS NULL
            AND l.kind IN ('active', 'waiting'){wip_where}"
    );
    let mut wip_query = sqlx::query_scalar::<_, i64>(AssertSqlSafe(wip_sql)).bind(tenant.as_uuid());
    for id in wip_binds {
        wip_query = wip_query.bind(id);
    }
    let wip: i64 = wip_query.fetch_one(&mut *conn).await?;
    let (flow_join, flow_where, flow_binds) = filter.fragments(4);
    let flow_sql = format!(
        "WITH done AS (
             SELECT e.aggregate_id AS card_id, min(e.created_at) AS done_at
               FROM event e
               JOIN list l ON l.id = (e.payload ->> 'to_list_id')::uuid
               JOIN card c ON c.id = e.aggregate_id
               JOIN board b ON b.id = c.board_id{flow_join}
              WHERE e.tenant_id = $1 AND e.type = 'card.moved'
                AND e.created_at >= $2 AND e.created_at < $3
                AND l.kind = 'done'{flow_where}
              GROUP BY e.aggregate_id
         ), moves AS (
             SELECT e.aggregate_id AS card_id, e.created_at AS at, l.kind AS to_kind
               FROM event e
               JOIN list l ON l.id = (e.payload ->> 'to_list_id')::uuid
              WHERE e.tenant_id = $1 AND e.type = 'card.moved'
                AND e.aggregate_id IN (SELECT card_id FROM done)
         ), ordered AS (
             SELECT card_id, at, to_kind,
                    lead(at) OVER (PARTITION BY card_id ORDER BY at) AS next_at
               FROM moves
         ), per_card AS (
             SELECT d.card_id, d.done_at, c.created_at,
                    min(o.at) FILTER (WHERE o.to_kind = 'active') AS first_active,
                    coalesce(sum(CASE WHEN o.to_kind = 'waiting'
                        THEN extract(epoch FROM (o.next_at - o.at)) END), 0) AS block_seconds,
                    coalesce(sum(CASE WHEN o.to_kind = 'active'
                        THEN extract(epoch FROM (o.next_at - o.at)) END), 0) AS active_seconds
               FROM done d
               JOIN card c ON c.id = d.card_id
               JOIN ordered o ON o.card_id = d.card_id
              GROUP BY d.card_id, d.done_at, c.created_at
         )
         SELECT count(*)::bigint AS throughput,
                avg(extract(epoch FROM (done_at - created_at)))::double precision AS lead_avg,
                avg(extract(epoch FROM (done_at - first_active)))::double precision AS cycle_avg,
                avg(extract(epoch FROM (first_active - created_at)))::double precision AS queue_avg,
                avg(block_seconds)::double precision AS block_avg,
                avg(active_seconds / NULLIF(extract(epoch FROM (done_at - created_at)), 0))::double precision AS efficiency
           FROM per_card"
    );
    let mut flow_query = sqlx::query_as::<_, FlowAgg>(AssertSqlSafe(flow_sql))
        .bind(tenant.as_uuid())
        .bind(since)
        .bind(until);
    for id in flow_binds {
        flow_query = flow_query.bind(id);
    }
    let row = flow_query.fetch_one(&mut *conn).await?;
    Ok(FlowRow {
        wip,
        throughput: row.throughput,
        lead_time_seconds: row.lead_avg,
        cycle_time_seconds: row.cycle_avg,
        queue_time_seconds: row.queue_avg,
        block_time_seconds: row.block_avg,
        flow_efficiency: row.efficiency,
    })
}

#[derive(Debug, sqlx::FromRow)]
struct FlowAgg {
    throughput: i64,
    lead_avg: Option<f64>,
    cycle_avg: Option<f64>,
    queue_avg: Option<f64>,
    block_avg: Option<f64>,
    efficiency: Option<f64>,
}

// ── blog programme governance (B10, #1722) ───────────────────────────────────────────────

/// One defect class's rework over a window: the checklist row named in a rejected approval's
/// `meta`, the runs in the window (the denominator) and the distinct runs returned under that
/// row (the numerator). The class is a read-time join over the recorded row, never a counter.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReworkClassTotals {
    pub checklist_row: String,
    pub total: i64,
    pub rework: i64,
}

/// Rework grouped by the review checklist row the rejection names (`C1`…`C19`).
///
/// The `rework_totals_tx` terms grouped by defect class: `total` is every run in the window and
/// `rework` is the distinct runs a rejected approval returned under that row. A run rejected on
/// two rows appears in both classes; a rejection with free-text reasons and no `checklist_row`
/// contributes to no class, which is why the class is recorded rather than inferred. Nothing is
/// stored (D37): the grouping is a `GROUP BY` over the approval rows at read time.
pub async fn rework_by_checklist_row_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<Vec<ReworkClassTotals>, MetricsStoreError> {
    let sql = "WITH window_runs AS (
                   SELECT id
                     FROM run
                    WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3
                      AND ($4::uuid IS NULL OR project_id = $4)
               ), classed AS (
                   SELECT DISTINCT a.run_id AS run_id, a.meta ->> 'checklist_row' AS checklist_row
                     FROM approval a
                     JOIN window_runs r ON r.id = a.run_id
                    WHERE a.tenant_id = $1
                      AND a.status = 'rejected'
                      AND a.meta ->> 'checklist_row' ~ '^C([1-9]|1[0-9])$'
               )
               SELECT c.checklist_row,
                      (SELECT count(*) FROM window_runs)::bigint AS total,
                      count(DISTINCT c.run_id)::bigint AS rework
                 FROM classed c
                GROUP BY c.checklist_row
                ORDER BY c.checklist_row";
    Ok(
        sqlx::query_as::<_, ReworkClassTotals>(AssertSqlSafe(sql.to_owned()))
            .bind(tenant.as_uuid())
            .bind(since)
            .bind(until)
            .bind(project_id)
            .fetch_all(&mut *conn)
            .await?,
    )
}

/// One defect class's returns in the window: the checklist row a rejected approval named and the
/// distinct units (cards) returned under it.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ReworkClassUnits {
    pub checklist_row: String,
    /// Distinct units (cards) linked to a rejected approval naming this row.
    pub units: i64,
    /// Rejected approvals naming this row, linked or not.
    pub approvals: i64,
}

/// The RQ-1 rework reading terms over `[since, until)`, derived at read time from the ledgers.
///
/// A unit is a card. `completed_units` is the same done-set [`flow_tx`] counts; `returned_units`
/// is the distinct cards a rejected approval returned, linked directly (`approval.card_id`) or
/// through its run (`run.card_id`). An approval with no unit link is counted in
/// `unlinked_rejections`, never dropped; a rejection that names no checklist row contributes to no
/// class, which is why the class is recorded rather than inferred. Nothing is stored (D37).
#[derive(Debug, Clone, PartialEq)]
pub struct ReworkReading {
    /// Cards that reached a `done` list in the window — the metric's denominator.
    pub completed_units: i64,
    /// Distinct units (cards) returned by a rejected approval in the window — the numerator.
    pub returned_units: i64,
    /// Rejected approvals in the window, linked or not.
    pub returned_approvals: i64,
    /// Rejected approvals in the window with no unit link (no `card_id` and no `run.card_id`).
    pub unlinked_rejections: i64,
    /// Rejected approvals grouped by the checklist row their `meta` names (`C1`…`C19`).
    pub by_defect_class: Vec<ReworkClassUnits>,
    /// Distinct cards with a run retried (`attempt > 1`) in the window — the retry term.
    pub retried_units: i64,
    /// Runs in the window that were rework by [`rework_totals_tx`]'s definition.
    pub rework_runs: i64,
    /// Every run in the window.
    pub total_runs: i64,
}

/// Read the RQ-1 rework terms for the tenant over a window. Writes nothing and stores no roll-up.
pub async fn rework_reading_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<ReworkReading, MetricsStoreError> {
    let completed_units = flow_tx(&mut *conn, tenant, &FlowFilter::default(), since, until)
        .await?
        .throughput;
    let (returned_approvals, returned_units, unlinked_rejections): (i64, i64, i64) =
        sqlx::query_as(
            "WITH rejected AS (
                 SELECT coalesce(a.card_id, r.card_id) AS card_id
                   FROM approval a
                   LEFT JOIN run r ON r.id = a.run_id AND r.tenant_id = a.tenant_id
                  WHERE a.tenant_id = $1
                    AND a.status = 'rejected'
                    AND a.created_at >= $2 AND a.created_at < $3
             )
             SELECT count(*)::bigint,
                    count(DISTINCT card_id)::bigint,
                    count(*) FILTER (WHERE card_id IS NULL)::bigint
               FROM rejected",
        )
        .bind(tenant.as_uuid())
        .bind(since)
        .bind(until)
        .fetch_one(&mut *conn)
        .await?;
    let by_defect_class = sqlx::query_as::<_, ReworkClassUnits>(
        "WITH rejected AS (
             SELECT a.meta ->> 'checklist_row' AS checklist_row,
                    coalesce(a.card_id, r.card_id) AS card_id
               FROM approval a
               LEFT JOIN run r ON r.id = a.run_id AND r.tenant_id = a.tenant_id
              WHERE a.tenant_id = $1
                AND a.status = 'rejected'
                AND a.created_at >= $2 AND a.created_at < $3
                AND a.meta ->> 'checklist_row' ~ '^C([1-9]|1[0-9])$'
         )
         SELECT checklist_row,
                count(DISTINCT card_id)::bigint AS units,
                count(*)::bigint AS approvals
           FROM rejected
          GROUP BY checklist_row
          ORDER BY checklist_row",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_all(&mut *conn)
    .await?;
    let retried_units: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT card_id)::bigint
           FROM run
          WHERE tenant_id = $1 AND created_at >= $2 AND created_at < $3
            AND attempt > 1 AND card_id IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .bind(until)
    .fetch_one(&mut *conn)
    .await?;
    let runs = rework_totals_tx(&mut *conn, tenant, None, since, until).await?;
    Ok(ReworkReading {
        completed_units,
        returned_units,
        returned_approvals,
        unlinked_rejections,
        by_defect_class,
        retried_units,
        rework_runs: runs.rework,
        total_runs: runs.total,
    })
}

/// The blog measures' scope. At least one id narrows the read to the blog programme/its tranche/
/// the article project; an unscoped read is refused by the action (it is not a tenant-wide dump).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlogMetricsFilter {
    pub project_id: Option<Uuid>,
    pub programme_id: Option<Uuid>,
    pub tranche_id: Option<Uuid>,
}

/// The five programme-governance measures, every term derived from ledger rows at read time.
#[derive(Debug, Clone)]
pub struct BlogMetrics {
    /// Average cycle time per article that reached done in the window, from `flow_tx`.
    pub cycle_time_seconds: Option<f64>,
    /// Articles that reached a `done` list in the window — the accepted-article grain.
    pub articles_done: i64,
    /// Rework grouped by the checklist row a rejection named, from `rework_totals_tx`'s terms.
    pub rework_by_class: Vec<ReworkClassTotals>,
    /// Inference + tool spend over the window, at the article project's grain. `None` when the
    /// read is not project-scoped — an unmeasured figure is never reported as zero.
    pub cost_usd: Option<f64>,
    /// `cost_usd` ÷ accepted articles; `None` when either term has no evidence.
    pub cost_per_accepted_article_usd: Option<f64>,
    /// `refused / (decided + refused)` across the gates in the window.
    pub gate_refusal_rate: Option<f64>,
    /// Per-gate counts, the refusal rate's terms.
    pub gates: Vec<GateCount>,
    /// The blog tranche and its latest recorded review decision.
    pub tranche: Option<TrancheRow>,
    /// Cards that reached done in the window, scoped to the blog programme/tranche.
    pub tranche_throughput: i64,
    /// The pilot reads the measures as queries only until the trust threshold (n, window) is
    /// set (B10 § Open questions 4); no cadence automation is permitted before then.
    pub cadence_allowed: bool,
}

/// Compose the blog programme's five measures from the existing read models.
///
/// This is a read: it writes nothing and stores no roll-up (D37, SPEC_V2 §7.5). Cycle time and
/// throughput are `flow_tx` over the blog card population; cost is `usage_by_level_tx` at the
/// project grain over `inference_call` and `tool_call`; the refusal rate is `gate_counts_tx`'s
/// terms; rework is [`rework_by_checklist_row_tx`]; the tranche row is `tranche_rows_tx`'s.
pub async fn blog_metrics_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &BlogMetricsFilter,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<BlogMetrics, MetricsStoreError> {
    let flow = flow_tx(
        &mut *conn,
        tenant,
        &FlowFilter {
            project_id: filter.project_id,
            programme_id: filter.programme_id,
            tranche_id: filter.tranche_id,
            team_id: None,
        },
        since,
        until,
    )
    .await?;
    let rework_by_class =
        rework_by_checklist_row_tx(&mut *conn, tenant, filter.project_id, since, until).await?;
    let gates = gate_counts_tx(&mut *conn, tenant, since, until).await?;
    let decided: i64 = gates.iter().map(|gate| gate.decided).sum();
    let refused: i64 = gates.iter().map(|gate| gate.refused).sum();
    let gate_refusal_rate = if decided + refused == 0 {
        None
    } else {
        Some(refused as f64 / (decided + refused) as f64)
    };
    // Cost is only meaningful at a named project: a programme- or tranche-scoped read has no
    // single usage bucket, and summing every project would charge the blog for unrelated work.
    let cost_usd = match filter.project_id {
        Some(project_id) => {
            let usage = usage_by_level_tx(
                &mut *conn,
                tenant,
                MeteringLevel::Project,
                since,
                until,
                Some(project_id),
            )
            .await?;
            Some(
                usage
                    .iter()
                    .map(|row| row.cost_usd + row.tool_cost_usd)
                    .sum::<f64>(),
            )
        }
        None => None,
    };
    let articles_done = flow.throughput;
    let cost_per_accepted_article_usd = match cost_usd {
        Some(total) if articles_done > 0 => Some(total / articles_done as f64),
        _ => None,
    };
    // The tranche row is the blog tranche when it is named; with one tranche in the programme the
    // roll-up carries that row so the review decision sits beside the throughput.
    let tranche = match filter.programme_id {
        Some(programme_id) => {
            let rows = tranche_rows_tx(&mut *conn, tenant, programme_id).await?;
            match filter.tranche_id {
                Some(tranche_id) => rows.into_iter().find(|row| row.id == tranche_id),
                None if rows.len() == 1 => rows.into_iter().next(),
                None => None,
            }
        }
        None => None,
    };
    Ok(BlogMetrics {
        cycle_time_seconds: flow.cycle_time_seconds,
        articles_done,
        rework_by_class,
        cost_usd,
        cost_per_accepted_article_usd,
        gate_refusal_rate,
        gates,
        tranche,
        tranche_throughput: flow.throughput,
        // Open question 4 fixes the pilot default: the measures are queries only, and a scheduled
        // review or automatic roll-up is refused until the metrics are adjudged trustworthy.
        cadence_allowed: false,
    })
}

// ── predictability (P7.1) ──────────────────────────────────────────────────────────────

/// The PI-cadence scope `metrics.predictability` reads. Every named field narrows the set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PredictabilityFilter {
    pub programme_id: Option<Uuid>,
    pub tranche_id: Option<Uuid>,
    pub cadence_id: Option<Uuid>,
}

/// One team's objective totals in one PI. `measured_planned_value` is the attainment
/// denominator: actual ÷ measured planned, null (never zero) when either side is absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamObjectiveTotals {
    pub team_id: Uuid,
    pub team_key: String,
    pub objective_count: i64,
    pub measured_count: i64,
    pub planned_value: i64,
    pub measured_planned_value: i64,
    pub actual_value: i64,
}

/// One PI cadence and the objective totals of its teams. A PI with no objectives keeps an empty
/// team list; it is still returned, because its missing measurement is the finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PredictabilityRow {
    pub cadence_id: Uuid,
    pub period: String,
    pub starts_on: Option<chrono::NaiveDate>,
    pub ends_on: Option<chrono::NaiveDate>,
    pub teams: Vec<TeamObjectiveTotals>,
}

/// The PI cadences in scope, each with its per-team objective totals, computed on read.
///
/// Planned value is summed over every objective; actual value and its denominator are summed
/// over the measured ones only (`actual_value IS NOT NULL`). The ratio and its null rules are
/// the action's: a store never returns a rate.
pub async fn predictability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &PredictabilityFilter,
) -> Result<Vec<PredictabilityRow>, MetricsStoreError> {
    let mut joins = String::new();
    let mut wheres = String::new();
    let mut binds: Vec<Uuid> = Vec::new();
    if filter.programme_id.is_some() {
        joins.push_str(" JOIN programme_tranche tr ON tr.id = c.tranche_id");
    }
    for (clause, value) in [
        (" AND c.tranche_id = $", filter.tranche_id),
        (" AND c.id = $", filter.cadence_id),
        (" AND tr.programme_id = $", filter.programme_id),
    ] {
        if let Some(id) = value {
            let at = 2 + binds.len();
            wheres.push_str(&format!("{clause}{at}"));
            binds.push(id);
        }
    }
    let cadence_sql = format!(
        "SELECT c.id, c.period, c.starts_on, c.ends_on
           FROM programme_cadence c{joins}
          WHERE c.tenant_id = $1 AND c.kind = 'pi'{wheres}
          ORDER BY c.starts_on NULLS LAST, c.period, c.id"
    );
    let mut cadence_query = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<chrono::NaiveDate>,
            Option<chrono::NaiveDate>,
        ),
    >(AssertSqlSafe(cadence_sql))
    .bind(tenant.as_uuid());
    for id in binds {
        cadence_query = cadence_query.bind(id);
    }
    let cadences = cadence_query.fetch_all(&mut *conn).await?;
    if cadences.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = cadences.iter().map(|(id, ..)| *id).collect();
    let totals = sqlx::query_as::<_, (Uuid, Uuid, String, i64, i64, i64, i64, i64)>(
        "SELECT o.cadence_id, o.team_id, tm.key,
                count(*)::bigint,
                count(o.actual_value)::bigint,
                COALESCE(sum(o.planned_value), 0)::bigint,
                COALESCE(sum(o.planned_value) FILTER (WHERE o.actual_value IS NOT NULL), 0)::bigint,
                COALESCE(sum(o.actual_value), 0)::bigint
           FROM pi_objective o
           JOIN team tm ON tm.id = o.team_id
          WHERE o.tenant_id = $1 AND o.cadence_id = ANY($2)
          GROUP BY o.cadence_id, o.team_id, tm.key
          ORDER BY tm.key, o.team_id",
    )
    .bind(tenant.as_uuid())
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let mut by_cadence: BTreeMap<Uuid, Vec<TeamObjectiveTotals>> = BTreeMap::new();
    for (
        cadence_id,
        team_id,
        team_key,
        objective_count,
        measured_count,
        planned_value,
        measured_planned_value,
        actual_value,
    ) in totals
    {
        by_cadence
            .entry(cadence_id)
            .or_default()
            .push(TeamObjectiveTotals {
                team_id,
                team_key,
                objective_count,
                measured_count,
                planned_value,
                measured_planned_value,
                actual_value,
            });
    }
    Ok(cadences
        .into_iter()
        .map(
            |(cadence_id, period, starts_on, ends_on)| PredictabilityRow {
                cadence_id,
                period,
                starts_on,
                ends_on,
                teams: by_cadence.remove(&cadence_id).unwrap_or_default(),
            },
        )
        .collect())
}
