#![forbid(unsafe_code)]
//! The inference ledger: the engine's write, the keyset list and the usage aggregate (S16).
//!
//! `inference_call` is written by the engine, never by a handler — the call site already owns the
//! response and the transaction, and a handler-side writer would be a second path for the same
//! fact (CONTRACT §18). The join keys carry no FK on purpose: an FK's RI check runs as the table
//! owner and bypasses RLS (data-arch §2.17), so the engine resolves them in the caller's tenant and
//! the `inference_call_join_key` CHECK keeps the row answerable.
//!
//! Every function takes the caller's already-scoped connection plus the tenant it binds.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::inference::{Usage, UsageGroup, UsageRow, hit_ratio};
use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::metrics::TOOL_CALL_PRICE;

/// Why an inference-ledger operation failed.
#[derive(Debug, thiserror::Error)]
pub enum InferenceStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One row to insert; the engine fills it from the request, the response and the caller's context.
#[derive(Clone, Debug)]
pub struct NewInferenceCall<'a> {
    /// The `action_invocation` this call was made inside.
    pub action_invocation_id: Option<Uuid>,
    /// The request's trace id.
    pub trace_id: Option<&'a str>,
    /// The router's `X-Correlation-Id`, echoed by the provider.
    pub correlation_id: Option<&'a str>,
    /// `copilot | process_step | workflow_step | agent_run | other`.
    pub caller_kind: &'a str,
    /// The run this call executed inside, when any.
    pub run_id: Option<Uuid>,
    /// The `run_step` this call executed for, when any.
    pub run_step_id: Option<Uuid>,
    /// The copilot turn, when any.
    pub conversation_turn_id: Option<Uuid>,
    /// The eval run, when the caller is an eval (`caller_kind = 'eval'`).
    pub eval_run_id: Option<Uuid>,
    /// The compiled prompt family, `<key>@<version>` (e.g. `copilot_system@1`); `None` when no
    /// recipe was compiled for this call.
    pub prompt_ref: Option<&'a str>,
    /// The prompt's version within its family.
    pub prompt_version: Option<&'a str>,
    /// SHA-256 of the rendered prompt; never the body.
    pub prompt_sha256: Option<&'a str>,
    /// The role the call played (`subject | judge | audit | attempt`), when one applies.
    pub call_role: Option<&'a str>,
    /// The requested model alias.
    pub model: &'a str,
    /// The provider's answer, when it names one.
    pub served_model: Option<&'a str>,
    /// The token counts; `None` stores the `unknown` cache class and zeros.
    pub usage: Option<Usage>,
    /// `hit | write | miss | unknown` (derived from `usage` by the domain).
    pub cache_status: &'a str,
    /// The commercial unit for a non-token surface (`image | character | second`); `None` for a
    /// token call.
    pub usage_unit: Option<&'a str>,
    /// The unit count; `None` when the surface could not measure one (unpriced, never $0).
    pub usage_units: Option<Decimal>,
    /// The call's wall time.
    pub latency_ms: i32,
    /// `ok | refused | error | timeout`.
    pub outcome: &'a str,
}

/// One REFUSED call to insert: the refusal arm's row.
///
/// A refusal consumed no tokens, so this struct carries no usage and no served model — the
/// writer stores zero usage, the `unknown` cache class and a NULL unit. What it adds over
/// [`NewInferenceCall`] is the classification: the upstream provider's `status_code` and the
/// `cause` the domain's `classify_upstream_status` derives from it. `cause` is required — a
/// refusal that cannot say why is not a classification.
#[derive(Clone, Debug)]
pub struct NewRefusalCall<'a> {
    /// The `action_invocation` this call was made inside.
    pub action_invocation_id: Option<Uuid>,
    /// The request's trace id.
    pub trace_id: Option<&'a str>,
    /// The router's `X-Correlation-Id`, echoed by the provider.
    pub correlation_id: Option<&'a str>,
    /// `copilot | process_step | workflow_step | agent_run | eval | other`.
    pub caller_kind: &'a str,
    /// The run this call executed inside, when any.
    pub run_id: Option<Uuid>,
    /// The `run_step` this call executed for, when any.
    pub run_step_id: Option<Uuid>,
    /// The copilot turn, when any.
    pub conversation_turn_id: Option<Uuid>,
    /// The eval run, when the caller is an eval (`caller_kind = 'eval'`).
    pub eval_run_id: Option<Uuid>,
    /// The compiled prompt family, `<key>@<version>` (e.g. `copilot_system@1`); `None` when no
    /// recipe was compiled for this call.
    pub prompt_ref: Option<&'a str>,
    /// The prompt's version within its family.
    pub prompt_version: Option<&'a str>,
    /// SHA-256 of the rendered prompt; never the body.
    pub prompt_sha256: Option<&'a str>,
    /// The role the call played (`subject | judge | audit | attempt`), when one applies.
    pub call_role: Option<&'a str>,
    /// The requested model alias.
    pub model: &'a str,
    /// The call's wall time.
    pub latency_ms: i32,
    /// `refused | error | timeout` — never `ok`; a cause and `ok` cannot coexist.
    pub outcome: &'a str,
    /// The upstream provider's HTTP status; `None` when no status was seen.
    pub status_code: Option<i32>,
    /// `entitlement | request | configuration | outage` (the domain's classification).
    pub cause: &'a str,
}

/// One ledger row as the read actions return it.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct InferenceCallRow {
    /// The row id.
    pub id: Uuid,
    /// The invocation it was made inside.
    pub action_invocation_id: Option<Uuid>,
    /// The request trace.
    pub trace_id: Option<String>,
    /// The provider correlation id.
    pub correlation_id: Option<String>,
    /// Who made the call.
    pub caller_kind: String,
    /// The owning run.
    pub run_id: Option<Uuid>,
    /// The owning step.
    pub run_step_id: Option<Uuid>,
    /// The owning copilot turn.
    pub conversation_turn_id: Option<Uuid>,
    /// The owning eval run (S19 §9; `caller_kind = 'eval'`).
    pub eval_run_id: Option<Uuid>,
    /// The prompt family.
    pub prompt_ref: Option<String>,
    /// The prompt version.
    pub prompt_version: Option<String>,
    /// The rendered prompt's hash.
    pub prompt_sha256: Option<String>,
    /// The role the call played (`subject | judge | audit | attempt`); `None` when none applies.
    pub call_role: Option<String>,
    /// The requested model.
    pub model: String,
    /// The provider's model.
    pub served_model: Option<String>,
    /// Input tokens.
    pub prompt_tokens: i32,
    /// Output tokens.
    pub completion_tokens: i32,
    /// Total tokens.
    pub total_tokens: i32,
    /// Cache-write tokens.
    pub cache_creation_input_tokens: i32,
    /// Cache-read tokens.
    pub cache_read_input_tokens: i32,
    /// The four-way class.
    pub cache_status: String,
    /// Wall time.
    pub latency_ms: i32,
    /// The outcome.
    pub outcome: String,
    /// The upstream provider's HTTP status; `None` when no status was recorded.
    pub status_code: Option<i32>,
    /// The refusal's cause class (`entitlement | request | configuration | outage`); `None` on a
    /// successful call.
    pub cause: Option<String>,
    /// The commercial unit for a non-token surface (`image | character | second`); `None` for a
    /// token call.
    pub usage_unit: Option<String>,
    /// The surface's unit count; `None` when the surface could not measure one.
    pub usage_units: Option<Decimal>,
    /// When the call was recorded.
    pub created_at: DateTime<Utc>,
}

const CALL_COLUMNS: &str =
    "id, action_invocation_id, trace_id, correlation_id, caller_kind, run_id,
    run_step_id, conversation_turn_id, eval_run_id, prompt_ref, prompt_version, prompt_sha256,
    call_role, model, served_model, prompt_tokens, completion_tokens, total_tokens,
    cache_creation_input_tokens, cache_read_input_tokens, cache_status, latency_ms, outcome,
    status_code, cause, usage_unit, usage_units, created_at";

/// Insert one call in the caller's scoped transaction.
pub async fn insert_call_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    call: &NewInferenceCall<'_>,
) -> Result<Uuid, InferenceStoreError> {
    let usage = call.usage.unwrap_or_default();
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO inference_call (
             tenant_id, action_invocation_id, trace_id, correlation_id, caller_kind,
             run_id, run_step_id, conversation_turn_id, eval_run_id,
             prompt_ref, prompt_version, prompt_sha256, call_role,
             model, served_model, prompt_tokens, completion_tokens, total_tokens,
             cache_creation_input_tokens, cache_read_input_tokens, cache_status,
             latency_ms, outcome, usage_unit, usage_units
         ) VALUES (
             $1, $2, $3, $4, $5,
             $6, $7, $8, $9,
             $10, $11, $12, $13,
             $14, $15, $16, $17, $18,
             $19, $20, $21,
             $22, $23, $24, $25
         ) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(call.action_invocation_id)
    .bind(call.trace_id)
    .bind(call.correlation_id)
    .bind(call.caller_kind)
    .bind(call.run_id)
    .bind(call.run_step_id)
    .bind(call.conversation_turn_id)
    .bind(call.eval_run_id)
    .bind(call.prompt_ref)
    .bind(call.prompt_version)
    .bind(call.prompt_sha256)
    .bind(call.call_role)
    .bind(call.model)
    .bind(call.served_model)
    .bind(usage.prompt_tokens)
    .bind(usage.completion_tokens)
    .bind(usage.total_tokens)
    .bind(usage.cache_creation_input_tokens)
    .bind(usage.cache_read_input_tokens)
    .bind(call.cache_status)
    .bind(call.latency_ms)
    .bind(call.outcome)
    .bind(call.usage_unit)
    .bind(call.usage_units)
    .fetch_one(&mut *conn)
    .await?;
    Ok(id)
}

/// Insert one REFUSED call in the caller's scoped transaction.
///
/// The refusal arm's row. A refused call consumed no tokens, so every usage column is zero,
/// `cache_status` is `unknown`, the commercial unit columns are NULL and `served_model` is NULL —
/// no model served the request. The column set matches [`insert_call_tx`] plus the two
/// classification columns (`status_code`, `cause`), which stay in sync with `CALL_COLUMNS`.
pub async fn insert_refusal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    call: &NewRefusalCall<'_>,
) -> Result<Uuid, InferenceStoreError> {
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO inference_call (
             tenant_id, action_invocation_id, trace_id, correlation_id, caller_kind,
             run_id, run_step_id, conversation_turn_id, eval_run_id,
             prompt_ref, prompt_version, prompt_sha256, call_role,
             model, served_model, prompt_tokens, completion_tokens, total_tokens,
             cache_creation_input_tokens, cache_read_input_tokens, cache_status,
             latency_ms, outcome, usage_unit, usage_units, status_code, cause
         ) VALUES (
             $1, $2, $3, $4, $5,
             $6, $7, $8, $9,
             $10, $11, $12, $13,
             $14, NULL, 0, 0, 0,
             0, 0, 'unknown',
             $15, $16, NULL, NULL, $17, $18
         ) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(call.action_invocation_id)
    .bind(call.trace_id)
    .bind(call.correlation_id)
    .bind(call.caller_kind)
    .bind(call.run_id)
    .bind(call.run_step_id)
    .bind(call.conversation_turn_id)
    .bind(call.eval_run_id)
    .bind(call.prompt_ref)
    .bind(call.prompt_version)
    .bind(call.prompt_sha256)
    .bind(call.call_role)
    .bind(call.model)
    .bind(call.latency_ms)
    .bind(call.outcome)
    .bind(call.status_code)
    .bind(call.cause)
    .fetch_one(&mut *conn)
    .await?;
    Ok(id)
}

/// One page of the ledger, newest first.
#[derive(Clone, Debug, Default)]
pub struct ListCalls {
    /// Restrict to a caller kind.
    pub caller_kind: Option<String>,
    /// Restrict to one run.
    pub run_id: Option<Uuid>,
    /// Restrict to one eval run.
    pub eval_run_id: Option<Uuid>,
    /// Restrict to the requested model (exact).
    pub model: Option<String>,
    /// Restrict to one cache class.
    pub cache_status: Option<String>,
    /// Inclusive lower bound on `created_at`.
    pub since: Option<DateTime<Utc>>,
    /// The keyset cursor: the last row's `(created_at, id)`.
    pub before: Option<(DateTime<Utc>, Uuid)>,
    /// The page size; the action clamps it.
    pub limit: i64,
}

/// List the tenant's calls, newest first, with a keyset cursor.
pub async fn list_calls_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &ListCalls,
) -> Result<Vec<InferenceCallRow>, InferenceStoreError> {
    let sql = format!(
        "SELECT {CALL_COLUMNS}
           FROM inference_call
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR caller_kind = $2)
            AND ($3::uuid IS NULL OR run_id = $3)
            AND ($4::text IS NULL OR model = $4)
            AND ($5::text IS NULL OR cache_status = $5)
            AND ($6::timestamptz IS NULL OR created_at >= $6)
            AND ($7::timestamptz IS NULL OR (created_at, id) < ($7, $8))
            AND ($10::uuid IS NULL OR eval_run_id = $10)
          ORDER BY created_at DESC, id DESC
          LIMIT $9"
    );
    let rows: Vec<InferenceCallRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(filter.caller_kind.as_deref())
        .bind(filter.run_id)
        .bind(filter.model.as_deref())
        .bind(filter.cache_status.as_deref())
        .bind(filter.since)
        .bind(filter.before.map(|(at, _)| at))
        .bind(filter.before.map(|(_, id)| id))
        .bind(filter.limit)
        .bind(filter.eval_run_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Every ledger row attributed to one eval run, oldest first.
///
/// The eval runner writes `caller_kind = 'eval'` with the run's id for the subject call, its
/// judge calls and (when the provider answered before the failure) billed failed attempts, so
/// this is the one read a cost surface needs. No page: a report prices the whole run or none of
/// it, and a truncated ledger would silently understate spend.
pub async fn eval_run_calls_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    eval_run_id: Uuid,
) -> Result<Vec<InferenceCallRow>, InferenceStoreError> {
    let sql = format!(
        "SELECT {CALL_COLUMNS}
           FROM inference_call
          WHERE tenant_id = $1 AND eval_run_id = $2
          ORDER BY created_at, id"
    );
    let rows: Vec<InferenceCallRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(eval_run_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

#[derive(sqlx::FromRow)]
struct UsageAggregateRow {
    bucket: String,
    calls: i64,
    prompt_tokens: i64,
    completion_tokens: i64,
    hits: i64,
    writes: i64,
    misses: i64,
    unknown: i64,
    priced_calls: i64,
    unpriced_calls: i64,
    latency_ms: i64,
    cost_usd: Decimal,
    tool_calls: i64,
    tool_cost_usd: Decimal,
    unit: Option<String>,
    units: Option<Decimal>,
}

/// The aggregate behind `inference_usage.report`.
///
/// The bucket expression is chosen from the closed [`UsageGroup`] enum — never from input text —
/// so the dynamic SQL has no writable surface. `model` groups on the served model with the
/// requested one as the fallback (owner decision, 2026-11-09). `project` joins the run the call
/// belongs to; a `caller_kind = 'other'` call is the explicit `unattributed` bucket even when it
/// carries a run, and a call with no project is `unattributed` too. `department`, `programme`,
/// `job`, `run` and `step` follow the same joins `metrics.usage` uses (the run's project and
/// programme, its primary job department, the binding, the run and the step), and a call missing
/// the join value is the `unattributed` bucket — a row is never dropped.
///
/// Cost is derived from the ledger and `commercial_price` at read time (SPEC_V2 D52) and is
/// never stored. A model with no price contributes zero to `cost_usd` and is counted in
/// `unpriced_calls` — "no price" must not render as "free".
///
/// A non-token call is priced by its unit (`image`, `character`, `second`); the bucket's
/// `unit`/`units` are reported only when every call in it was priced and they share one kind. A
/// mixed or partially priced bucket keeps an exact USD sum and a NULL unit total — a partial unit
/// count would be a lie.
///
/// Tool spend joins the same bucket from the `tool_call` ledger at read time
/// ([`TOOL_CALL_PRICE`]). It reaches every dimension the ledger can attribute — day, project,
/// department, programme, job, run and step — and is zero on the model/caller/cache/prompt
/// dimensions, which a tool call does not carry. It never changes the inference columns.
pub async fn usage_rows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    group: UsageGroup,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<Vec<UsageRow>, InferenceStoreError> {
    let (bucket, tool_bucket) = match group {
        UsageGroup::Day => (
            "to_char(date_trunc('day', c.created_at AT TIME ZONE 'UTC'), 'YYYY-MM-DD')",
            Some("to_char(date_trunc('day', tc.created_at AT TIME ZONE 'UTC'), 'YYYY-MM-DD')"),
        ),
        UsageGroup::Model => ("coalesce(c.served_model, c.model)", None),
        UsageGroup::CallerKind => ("c.caller_kind", None),
        UsageGroup::CacheStatus => ("c.cache_status", None),
        UsageGroup::PromptSha => ("coalesce(c.prompt_sha256, '')", None),
        UsageGroup::Project => (
            "CASE WHEN c.caller_kind = 'other' THEN 'unattributed' \
             ELSE coalesce(c.project_id::text, 'unattributed') END",
            Some("coalesce(r.project_id::text, 'unattributed')"),
        ),
        UsageGroup::Department => (
            "coalesce(c.department, 'unattributed')",
            Some("coalesce(dep.name, 'unattributed')"),
        ),
        UsageGroup::Programme => (
            "coalesce(c.programme_id::text, 'unattributed')",
            Some("coalesce(p.programme_id::text, 'unattributed')"),
        ),
        UsageGroup::Job => (
            "coalesce(c.job_binding_id::text, 'unattributed')",
            Some("coalesce(r.job_binding_id::text, 'unattributed')"),
        ),
        UsageGroup::Run => (
            "coalesce(c.run_id::text, 'unattributed')",
            Some("coalesce(tc.run_id::text, 'unattributed')"),
        ),
        UsageGroup::Step => (
            "coalesce(c.run_step_id::text, 'unattributed')",
            Some("coalesce(tc.run_step_id::text, 'unattributed')"),
        ),
    };
    usage_rows_for_bucket_tx(conn, tenant, bucket, tool_bucket, since, until).await
}

/// The same priced bucket grouped by the run's **card**.
///
/// The design pack's work-package tiles need a card's spend. This is deliberately not a
/// [`UsageGroup`] variant: the public `inference_usage.report` action's dimension set is a
/// contract, and the pack is its only consumer. The bucket expression is an internal constant.
pub async fn usage_by_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<Vec<UsageRow>, InferenceStoreError> {
    usage_rows_for_bucket_tx(
        conn,
        tenant,
        "coalesce(c.card_id::text, '')",
        Some("coalesce(tc.card_id::text, '')"),
        since,
        until,
    )
    .await
}

/// The one aggregate behind every bucket. `bucket` and `tool_bucket` are closed expressions
/// chosen by an internal caller — never input text — so the dynamic SQL has no writable surface.
/// `tool_bucket` is `None` on a dimension the tool ledger cannot attribute; that bucket's tool
/// columns are then zero rather than a guessed attribution.
async fn usage_rows_for_bucket_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    bucket: &str,
    tool_bucket: Option<&str>,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<Vec<UsageRow>, InferenceStoreError> {
    let tool_cte = match tool_bucket {
        Some(tool_bucket) => format!(
            ", tools AS (
                 SELECT {tool_bucket} AS bucket,
                        count(*)::bigint AS tool_calls,
                        coalesce(round(sum({TOOL_CALL_PRICE}), 6), 0)::numeric(18,6)
                            AS tool_cost_usd
                   FROM tool_call tc
                   LEFT JOIN run r ON r.id = tc.run_id
                   LEFT JOIN project p ON p.id = r.project_id
                   LEFT JOIN job_binding jb ON jb.id = r.job_binding_id
                   LEFT JOIN job_department jd ON jd.job_id = jb.job_id AND jd.is_primary
                   LEFT JOIN department dep ON dep.id = jd.department_id
                  WHERE tc.tenant_id = $1 AND tc.created_at >= $2 AND tc.created_at < $3
                    AND tc.status <> 'refused'
                  GROUP BY 1
             )"
        ),
        None => ", tools AS (
                 SELECT NULL::text AS bucket, 0::bigint AS tool_calls,
                        0::numeric(18,6) AS tool_cost_usd
                  WHERE false
             )"
        .to_owned(),
    };
    let sql = format!(
        "WITH priced AS (
             SELECT ic.*,
                    r.project_id,
                    r.card_id,
                    r.job_binding_id,
                    pj.programme_id,
                    coalesce(dep.name, 'unattributed') AS department,
                    CASE
                        WHEN p.model IS NULL THEN NULL
                        WHEN p.unit = 'token' THEN
                            (ic.prompt_tokens::numeric * p.input_usd_per_1m
                             + ic.completion_tokens::numeric * p.output_usd_per_1m) / 1000000
                        WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * p.unit_usd
                        ELSE NULL
                    END AS row_cost,
                    p.unit AS price_unit,
                    CASE WHEN p.unit = 'token' THEN NULL ELSE ic.usage_units END AS non_token_units
               FROM inference_call ic
               LEFT JOIN commercial_price p
                      ON p.model = coalesce(ic.served_model, ic.model)
                     AND ((p.unit = 'token' AND ic.usage_unit IS NULL) OR p.unit = ic.usage_unit)
               LEFT JOIN run r ON r.id = ic.run_id
               LEFT JOIN project pj ON pj.id = r.project_id
               LEFT JOIN job_binding jb ON jb.id = r.job_binding_id
               LEFT JOIN job_department jd ON jd.job_id = jb.job_id AND jd.is_primary
               LEFT JOIN department dep ON dep.id = jd.department_id
              WHERE ic.tenant_id = $1 AND ic.created_at >= $2 AND ic.created_at < $3
         ), inference AS (
             SELECT {bucket} AS bucket,
                    count(*)::bigint AS calls,
                    coalesce(sum(c.prompt_tokens), 0)::bigint AS prompt_tokens,
                    coalesce(sum(c.completion_tokens), 0)::bigint AS completion_tokens,
                    count(*) FILTER (WHERE c.cache_status = 'hit')::bigint AS hits,
                    count(*) FILTER (WHERE c.cache_status = 'write')::bigint AS writes,
                    count(*) FILTER (WHERE c.cache_status = 'miss')::bigint AS misses,
                    count(*) FILTER (WHERE c.cache_status = 'unknown')::bigint AS unknown,
                    count(row_cost)::bigint AS priced_calls,
                    (count(*) - count(row_cost))::bigint AS unpriced_calls,
                    coalesce(sum(c.latency_ms), 0)::bigint AS latency_ms,
                    coalesce(round(sum(row_cost), 6), 0)::numeric(18,6) AS cost_usd,
                    CASE WHEN count(row_cost) = count(*)
                              AND count(DISTINCT price_unit) = 1
                              AND max(price_unit) <> 'token'
                         THEN max(price_unit) END AS unit,
                    CASE WHEN count(row_cost) = count(*)
                              AND count(DISTINCT price_unit) = 1
                              AND max(price_unit) <> 'token'
                         THEN sum(non_token_units) END AS units
               FROM priced c
              GROUP BY 1
         ){tool_cte}
         SELECT coalesce(i.bucket, t.bucket) AS bucket,
                coalesce(i.calls, 0)::bigint AS calls,
                coalesce(i.prompt_tokens, 0)::bigint AS prompt_tokens,
                coalesce(i.completion_tokens, 0)::bigint AS completion_tokens,
                coalesce(i.hits, 0)::bigint AS hits,
                coalesce(i.writes, 0)::bigint AS writes,
                coalesce(i.misses, 0)::bigint AS misses,
                coalesce(i.unknown, 0)::bigint AS unknown,
                coalesce(i.priced_calls, 0)::bigint AS priced_calls,
                coalesce(i.unpriced_calls, 0)::bigint AS unpriced_calls,
                coalesce(i.latency_ms, 0)::bigint AS latency_ms,
                coalesce(i.cost_usd, 0)::numeric(18,6) AS cost_usd,
                coalesce(t.tool_calls, 0)::bigint AS tool_calls,
                coalesce(t.tool_cost_usd, 0)::numeric(18,6) AS tool_cost_usd,
                i.unit,
                i.units
           FROM inference i
           FULL OUTER JOIN tools t ON t.bucket = i.bucket
          ORDER BY 1"
    );
    let rows: Vec<UsageAggregateRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(since)
        .bind(until)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| UsageRow {
            bucket: row.bucket,
            calls: row.calls,
            prompt_tokens: row.prompt_tokens,
            completion_tokens: row.completion_tokens,
            hits: row.hits,
            writes: row.writes,
            misses: row.misses,
            unknown: row.unknown,
            hit_ratio: hit_ratio(row.hits, row.calls),
            cost_usd: row.cost_usd,
            priced_calls: row.priced_calls,
            unpriced_calls: row.unpriced_calls,
            latency_ms: row.latency_ms,
            tool_calls: row.tool_calls,
            tool_cost_usd: row.tool_cost_usd,
            unit: row.unit,
            units: row.units,
        })
        .collect())
}

/// What one capture attempt did. The engine logs it; a missing row is visible, never an error on
/// a call that already succeeded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaptureOutcome {
    /// True when the ledger row (and its `inference_call.recorded` event) committed.
    pub recorded: bool,
    /// The event-created audit, when this call crossed the tenant's threshold.
    pub audit_started: Option<Uuid>,
    /// Why capture or the cadence trigger failed; the caller's transaction is still usable.
    pub error: Option<String>,
}

/// Write the ledger row and run the after-N-executions trigger inside the CALLER's transaction.
///
/// **This function never returns an error.** Every statement runs under a savepoint: a capture
/// failure rolls back to it, logs, and leaves the action's own bookkeeping (the invocation row,
/// its audit event and the idempotency response) untouched — a model call that succeeded must not
/// become an error because bookkeeping did (S16 trap 2). The trade is a missing ledger row on a
/// genuine failure, logged.
///
/// The cadence trigger has its own savepoint: a failure there keeps the ledger row but removes
/// the queued audit, so the next call can try again rather than leaving an audit with no job.
pub async fn capture_and_maybe_audit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    call: &NewInferenceCall<'_>,
) -> CaptureOutcome {
    let mut outcome = CaptureOutcome::default();

    if let Err(error) = sqlx::query("SAVEPOINT s16_capture")
        .execute(&mut *conn)
        .await
    {
        outcome.error = Some(format!("savepoint: {error}"));
        tracing::warn!(%error, "inference capture: savepoint failed");
        return outcome;
    }
    let recorded = async {
        let id = insert_call_tx(&mut *conn, tenant, call)
            .await
            .map_err(|error| error.to_string())?;
        emit_recorded_event(&mut *conn, tenant, call, id)
            .await
            .map_err(|error| error.to_string())?;
        sqlx::query("RELEASE SAVEPOINT s16_capture")
            .execute(&mut *conn)
            .await
            .map_err(|error| error.to_string())?;
        Ok::<Uuid, String>(id)
    }
    .await;
    match recorded {
        Ok(_) => outcome.recorded = true,
        Err(error) => {
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT s16_capture")
                .execute(&mut *conn)
                .await;
            tracing::warn!(%error, "inference capture failed; the call is unaffected");
            outcome.error = Some(error);
            return outcome;
        }
    }

    let _ = sqlx::query("SAVEPOINT s16_trigger")
        .execute(&mut *conn)
        .await;
    match trigger_cadence(conn, tenant).await {
        Ok(audit) => {
            let _ = sqlx::query("RELEASE SAVEPOINT s16_trigger")
                .execute(&mut *conn)
                .await;
            outcome.audit_started = audit;
        }
        Err(error) => {
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT s16_trigger")
                .execute(&mut *conn)
                .await;
            tracing::warn!(%error, "prompt-audit cadence trigger failed; the ledger row stands");
            outcome.error = Some(error);
        }
    }
    outcome
}

/// The after-N-executions trigger: the ledger is the counter, and the Nth captured call starts one
/// audit. The advisory lock serialises callers that cross the threshold together; the partial
/// unique index is the final guard, so exactly one event-created audit exists at a time.
async fn trigger_cadence(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<Uuid>, String> {
    let settings = crate::prompt_audit::audit_settings_tx(conn, tenant)
        .await
        .map_err(|error| error.to_string())?;
    if !settings.enabled {
        return Ok(None);
    }
    let calls = crate::prompt_audit::calls_since_last_audit_tx(conn, tenant)
        .await
        .map_err(|error| error.to_string())?;
    if settings.due(calls).is_none() {
        return Ok(None);
    }
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("prompt_audit:{}", tenant.as_uuid()))
        .execute(&mut *conn)
        .await
        .map_err(|error| error.to_string())?;
    // Re-read under the lock: the caller that held it before us may have created the audit.
    let calls = crate::prompt_audit::calls_since_last_audit_tx(conn, tenant)
        .await
        .map_err(|error| error.to_string())?;
    let Some(model) = settings.due(calls).map(str::to_owned) else {
        return Ok(None);
    };
    let audit = crate::prompt_audit::NewPromptAudit {
        scope: settings.automatic_scope().to_value(),
        target_model: model,
        prompt_ref: crate::prompt_audit::PROMPT_REF_V1.to_owned(),
        requested_by: None,
    };
    let id = crate::prompt_audit::insert_auto_audit_tx(conn, tenant, &audit)
        .await
        .map_err(|error| error.to_string())?;
    let Some(id) = id else {
        return Ok(None);
    };
    crate::jobs::enqueue_tx(
        conn,
        tenant,
        "prompt_audit.run",
        &format!("prompt_audit:{id}"),
        serde_json::json!({"audit_id": id}),
        None,
        3,
    )
    .await
    .map_err(|error| error.to_string())?;
    Ok(Some(id))
}

/// Append `inference_call.recorded` for one captured row.
async fn emit_recorded_event(
    conn: &mut PgConnection,
    tenant: TenantId,
    call: &NewInferenceCall<'_>,
    id: Uuid,
) -> Result<(), crate::outbox::OutboxError> {
    let event = crate::NewEvent {
        topic: format!("inference_call:{id}"),
        event_type: "inference_call.recorded".to_owned(),
        aggregate_type: "inference_call".to_owned(),
        aggregate_id: id,
        payload: serde_json::json!({
            "id": id,
            "caller_kind": call.caller_kind,
            "model": call.model,
            "cache_status": call.cache_status,
        }),
        correlation_id: None,
        causation_id: None,
    };
    crate::outbox::append_occurrence(conn, tenant, &event)
        .await
        .map(|_| ())
}

/// One run's spend budget and what it has already spent (SPEC_V2 §7.5, §11.3 step 2).
///
/// **Where a budget is declared.** The job's release carries `anatomy.limits` (§4.2: "max
/// iterations, timeout, token and cost budget"), and the binding carries the documented limits
/// override in `job_binding.meta->'limits'`; a run may lower the ceiling in
/// `run.inputs->'limits'`. The key is `cost_budget_usd`, a JSON number of US dollars. This is the
/// shape SPEC_V2 §4.2 already gives the two rows — a second typed column would be a second place
/// to look, and the release is immutable, so the binding's snapshot is the stable default.
///
/// **What counts as spend.** Two ledgers, each call counted once:
///
/// * the outcome price of every `inference_call` the run made — derived at read time from
///   `commercial_price`, exactly as every report derives it (D52), including calls a tool
///   handler made, because those carry the run id the broker forwarded;
/// * `tool_call.cost` for every tool whose handler does **not** capture usage. A capturing
///   handler's money is already the inference rows above, so counting its `tool_call.cost` as
///   well would charge the same call twice.
///
/// An unpriced call contributes nothing: "no price" is not "$0", and the ledger cannot invent a
/// number. `limit_usd = None` means neither row declares a budget, which is the legacy state —
/// the broker treats that as no spend authority, never as unlimited (D45: spend calls need a
/// budget).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunBudget {
    /// The effective ceiling in USD (`min` of the run override and the binding default).
    pub limit_usd: Option<Decimal>,
    /// Tool spend plus derived inference spend already committed against the run.
    pub spent_usd: Decimal,
}

/// Read the run's declared ceiling and its spend to date.
///
/// `captured_handlers` names the registered actions that write an `inference_call` row; their
/// tools' `tool_call.cost` is the same money, so it is not added a second time.
pub async fn run_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    captured_handlers: &[String],
) -> Result<RunBudget, InferenceStoreError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        limit_usd: Option<Decimal>,
        spent_usd: Decimal,
    }
    let row: Row = sqlx::query_as(
        "WITH declared AS (
             SELECT r.id,
                    CASE WHEN jsonb_typeof(r.inputs->'limits'->'cost_budget_usd') = 'number'
                         THEN CASE WHEN (r.inputs->'limits'->>'cost_budget_usd')::numeric >= 0
                                   THEN (r.inputs->'limits'->>'cost_budget_usd')::numeric END
                    END AS run_budget,
                    coalesce(
                        CASE WHEN jsonb_typeof(b.meta->'limits'->'cost_budget_usd') = 'number'
                             THEN CASE WHEN (b.meta->'limits'->>'cost_budget_usd')::numeric >= 0
                                       THEN (b.meta->'limits'->>'cost_budget_usd')::numeric END
                        END,
                        CASE WHEN jsonb_typeof(
                                      b.release_snapshot->'anatomy'->'limits'->'cost_budget_usd'
                                  ) = 'number'
                             THEN CASE WHEN (b.release_snapshot->'anatomy'->'limits'
                                             ->>'cost_budget_usd')::numeric >= 0
                                       THEN (b.release_snapshot->'anatomy'->'limits'
                                             ->>'cost_budget_usd')::numeric END
                        END
                    ) AS binding_budget
               FROM run r
               LEFT JOIN job_binding b
                      ON b.id = r.job_binding_id AND b.tenant_id = r.tenant_id
              WHERE r.tenant_id = $1 AND r.id = $2
         )
         SELECT least(d.run_budget, d.binding_budget) AS limit_usd,
                coalesce((
                    SELECT round(sum(cost), 6)
                      FROM (
                          SELECT CASE
                                     WHEN p.model IS NULL THEN NULL
                                     WHEN p.unit = 'token' THEN
                                         (ic.prompt_tokens::numeric * p.input_usd_per_1m
                                          + ic.completion_tokens::numeric * p.output_usd_per_1m)
                                         / 1000000
                                     WHEN ic.usage_units IS NOT NULL
                                         THEN ic.usage_units * p.unit_usd
                                     ELSE NULL
                                 END AS cost
                            FROM inference_call ic
                            LEFT JOIN commercial_price p
                                   ON p.model = coalesce(ic.served_model, ic.model)
                                  AND ((p.unit = 'token' AND ic.usage_unit IS NULL)
                                       OR p.unit = ic.usage_unit)
                           WHERE ic.tenant_id = $1 AND ic.run_id = $2
                          UNION ALL
                          SELECT tc.cost
                            FROM tool_call tc
                            JOIN tool t
                              ON t.id = tc.tool_id AND t.tenant_id = tc.tenant_id
                           WHERE tc.tenant_id = $1 AND tc.run_id = $2
                             AND NOT (t.handler_action = ANY($3::text[]))
                      ) spend
                ), 0)::numeric(18,6) AS spent_usd
           FROM declared d",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(captured_handlers.to_vec())
    .fetch_one(conn)
    .await?;
    Ok(RunBudget {
        limit_usd: row.limit_usd,
        spent_usd: row.spent_usd,
    })
}

/// What one more model call may cost at most on `model`; `usd` is `None` when it has no price.
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct CallCeiling {
    /// The model.
    pub model: String,
    /// The highest cost in USD, at the ledger's own formula.
    pub usd: Option<Decimal>,
}

/// The highest cost of a call with `prompt_tokens` in and `answer_tokens` out: on the model that
/// is asked, and on every model that already answered this run.
///
/// The ledger prices a call by the model that served it, which the caller does not choose. A
/// router that answered from another model once may do so again, so each of them counts.
pub async fn call_ceilings_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    model: &str,
    prompt_tokens: i64,
    answer_tokens: i64,
) -> Result<Vec<CallCeiling>, InferenceStoreError> {
    Ok(sqlx::query_as(
        "SELECT m.model,
                (p.input_usd_per_1m * $4::numeric + p.output_usd_per_1m * $5::numeric)
                    / 1000000 AS usd
           FROM (SELECT $3::text AS model
                 UNION
                 SELECT coalesce(ic.served_model, ic.model)
                   FROM inference_call ic
                  WHERE ic.tenant_id = $1 AND ic.run_id = $2
                    AND ic.outcome = 'ok' AND ic.usage_unit IS NULL) m
           LEFT JOIN commercial_price p ON p.model = m.model AND p.unit = 'token'
          ORDER BY m.model",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(model)
    .bind(prompt_tokens)
    .bind(answer_tokens)
    .fetch_all(conn)
    .await?)
}

/// A job binding's declared spend authority: what may spend, and up to how much.
///
/// The ceiling is the same pair [`run_budget_tx`] resolves — the binding's `meta.limits` override
/// first, then the pinned release's `anatomy.limits` — with the same guard that only a
/// non-negative JSON number is a declaration. `executor_kind` decides whether the absence matters:
/// a procedure binding that never calls a model needs no spend authority, while an
/// `internal_agent` binding cannot honestly start a run without one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingBudget {
    /// The binding's executor kind (`procedure | internal_agent | external_agent`).
    pub executor_kind: String,
    /// The declared ceiling in USD, when one is declared.
    pub limit_usd: Option<Decimal>,
}

/// Read one binding's declared ceiling. `None` when the binding does not exist in the tenant;
/// the caller's own binding resolution produces the typed not-found.
pub async fn binding_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    binding_id: Uuid,
) -> Result<Option<BindingBudget>, InferenceStoreError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        executor_kind: String,
        limit_usd: Option<Decimal>,
    }
    let row: Option<Row> = sqlx::query_as(
        "SELECT executor_kind,
                coalesce(
                    CASE WHEN jsonb_typeof(meta->'limits'->'cost_budget_usd') = 'number'
                         THEN CASE WHEN (meta->'limits'->>'cost_budget_usd')::numeric >= 0
                                   THEN (meta->'limits'->>'cost_budget_usd')::numeric END
                    END,
                    CASE WHEN jsonb_typeof(
                                  release_snapshot->'anatomy'->'limits'->'cost_budget_usd'
                              ) = 'number'
                         THEN CASE WHEN (release_snapshot->'anatomy'->'limits'
                                         ->>'cost_budget_usd')::numeric >= 0
                                   THEN (release_snapshot->'anatomy'->'limits'
                                         ->>'cost_budget_usd')::numeric END
                    END
                ) AS limit_usd
           FROM job_binding
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(binding_id)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|row| BindingBudget {
        executor_kind: row.executor_kind,
        limit_usd: row.limit_usd,
    }))
}

/// The derived price of the `inference_call` rows one action invocation wrote, or `None` when
/// none of them is priced.
///
/// This is the broker's "actual cost" for a tool call: the handler's own ledger rows, at the
/// same read-time formula every report uses (D52). A row with no `commercial_price` match is
/// unpriced — `None`, never `$0`.
///
/// `since` is an index aid, not the match: the invocation id is exact, and the ledger row is
/// written when the call completes, seconds before the broker reads it. The window keeps the
/// query on `inference_call_run_idx` instead of scanning a tenant's whole ledger per call.
pub async fn cost_of_invocation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    invocation_id: Uuid,
    since: DateTime<Utc>,
) -> Result<Option<Decimal>, InferenceStoreError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        priced: i64,
        cost: Option<Decimal>,
    }
    let row: Row = sqlx::query_as(
        "WITH priced AS (
             SELECT CASE
                        WHEN p.model IS NULL THEN NULL
                        WHEN p.unit = 'token' THEN
                            (ic.prompt_tokens::numeric * p.input_usd_per_1m
                             + ic.completion_tokens::numeric * p.output_usd_per_1m) / 1000000
                        WHEN ic.usage_units IS NOT NULL THEN ic.usage_units * p.unit_usd
                        ELSE NULL
                    END AS cost
               FROM inference_call ic
               LEFT JOIN commercial_price p
                      ON p.model = coalesce(ic.served_model, ic.model)
                     AND ((p.unit = 'token' AND ic.usage_unit IS NULL)
                          OR p.unit = ic.usage_unit)
              WHERE ic.tenant_id = $1 AND ic.run_id = $2 AND ic.created_at >= $3
                AND ic.action_invocation_id = $4
         )
         SELECT count(cost)::bigint AS priced, sum(cost) AS cost FROM priced",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(since)
    .bind(invocation_id)
    .fetch_one(conn)
    .await?;
    Ok((row.priced > 0).then(|| row.cost.unwrap_or_default()))
}
