#![forbid(unsafe_code)]
//! The run's compiled context manifest (conveyor#2671; `docs/design/STUDIO-SPEC.md`
//! § Explain context).
//!
//! One parent row per run and one child row per compiled call. The manifest records the prompt
//! hash, eligible source/memory pins, governing policy versions and every included, excluded or
//! truncated entry with its reason and budget. It never carries the compiled prompt text.
//!
//! Every function is `_tx` and filters `tenant_id = $1` explicitly even though RLS is
//! FORCE-enabled: the predicate is the first line of defence, the policy the second.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

/// Why a manifest write or read failed.
#[derive(Debug, thiserror::Error)]
pub enum ContextManifestError {
    /// The run does not exist in this tenant.
    #[error("run {0} does not exist in this tenant")]
    RunNotFound(Uuid),
    /// The step does not belong to this run in this tenant.
    #[error("run_step {step} does not belong to run {run} in this tenant")]
    StepNotFound {
        /// The run.
        run: Uuid,
        /// The step.
        step: Uuid,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The fields one compiled call records.
pub struct NewContextCall<'a> {
    /// The `run_step` the call belongs to, when it has one.
    pub run_step_id: Option<Uuid>,
    /// The action whose compiler produced this call (`agent.run`).
    pub action: &'a str,
    /// The prompt recipe pin (`<key>@<version>`).
    pub prompt_ref: &'a str,
    /// The recipe version the compiler resolved.
    pub prompt_version: &'a str,
    /// SHA-256 of the compiled prompt text.
    pub prompt_sha256: &'a str,
    /// The model ref the call was made against, when known.
    pub model_ref: Option<&'a str>,
    /// The eligible source pins.
    pub eligible_sources: Value,
    /// The eligible memory policy/selection.
    pub eligible_memory: Value,
    /// Each included, excluded or truncated entry with reason and budget.
    pub entries: Value,
    /// The governing policy versions.
    pub policy: Value,
    /// The budget accounting.
    pub budget: Value,
    /// Whether exact reconstruction from retained inputs is possible.
    pub reconstructable: bool,
    /// What is missing when reconstruction is not possible.
    pub missing: Vec<String>,
}

/// One call row as stored.
#[derive(Clone, Debug, FromRow)]
pub struct ContextCallRow {
    /// Row id.
    pub id: Uuid,
    /// 1-based call order within the run's manifest.
    pub call_index: i32,
    /// The run step, when any.
    pub run_step_id: Option<Uuid>,
    /// The action that compiled the call.
    pub action: String,
    /// `<key>@<version>`.
    pub prompt_ref: String,
    /// The resolved recipe version.
    pub prompt_version: String,
    /// SHA-256 of the compiled prompt text.
    pub prompt_sha256: String,
    /// The model ref, when known.
    pub model_ref: Option<String>,
    /// Eligible source pins.
    pub eligible_sources: Value,
    /// Eligible memory policy/selection.
    pub eligible_memory: Value,
    /// Included, excluded and truncated entries.
    pub entries: Value,
    /// Governing policy versions.
    pub policy: Value,
    /// Budget accounting.
    pub budget: Value,
    /// Whether reconstruction from retained inputs is possible.
    pub reconstructable: bool,
    /// What is missing for reconstruction.
    pub missing: Value,
    /// When the call was recorded.
    pub created_at: DateTime<Utc>,
}

/// A run's manifest and its calls, ordered by call index.
#[derive(Clone, Debug)]
pub struct ContextManifestRecord {
    /// The run.
    pub run_id: Uuid,
    /// When the first call created the manifest.
    pub created_at: DateTime<Utc>,
    /// When the manifest last changed.
    pub updated_at: DateTime<Utc>,
    /// The compiled calls, in order.
    pub calls: Vec<ContextCallRow>,
}

/// Record one compiled call, creating the run's parent manifest when needed.
pub async fn record_call_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    call: &NewContextCall<'_>,
) -> Result<Uuid, ContextManifestError> {
    let run_exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run_id)
            .fetch_optional(&mut *conn)
            .await?;
    if run_exists.is_none() {
        return Err(ContextManifestError::RunNotFound(run_id));
    }
    if let Some(step_id) = call.run_step_id {
        let step_exists: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND id = $3",
        )
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(step_id)
        .fetch_optional(&mut *conn)
        .await?;
        if step_exists.is_none() {
            return Err(ContextManifestError::StepNotFound {
                run: run_id,
                step: step_id,
            });
        }
    }

    // Serialize the next `call_index` per run: two concurrent compiled calls in one run both
    // read `MAX(call_index) + 1` before either inserts and collide on
    // `run_context_call_index_unique` (23505 -> 500). The transaction-scoped advisory lock
    // releases at commit or rollback and never leaks; it is keyed by tenant and run so runs in
    // different tenants cannot block each other.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind(format!("run_context_manifest:{}", tenant.as_uuid()))
        .bind(run_id.to_string())
        .execute(&mut *conn)
        .await?;
    let manifest_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, run_id)
         VALUES ($1, $2)
         ON CONFLICT (tenant_id, run_id)
         DO UPDATE SET updated_at = now()
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *conn)
    .await?;
    let call_index: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(call_index), 0) + 1
           FROM run_context_call WHERE tenant_id = $1 AND manifest_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(manifest_id)
    .fetch_one(&mut *conn)
    .await?;
    let missing = serde_json::to_value(&call.missing).unwrap_or_else(|_| json!([]));
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, run_step_id, action, prompt_ref,
              prompt_version, prompt_sha256, model_ref, eligible_sources, eligible_memory,
              entries, policy, budget, reconstructable, missing)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(manifest_id)
    .bind(call_index)
    .bind(call.run_step_id)
    .bind(call.action)
    .bind(call.prompt_ref)
    .bind(call.prompt_version)
    .bind(call.prompt_sha256)
    .bind(call.model_ref)
    .bind(&call.eligible_sources)
    .bind(&call.eligible_memory)
    .bind(&call.entries)
    .bind(&call.policy)
    .bind(&call.budget)
    .bind(call.reconstructable)
    .bind(missing)
    .fetch_one(&mut *conn)
    .await?;
    Ok(id)
}

/// One compiled-prompt identity's aggregated budget and cache record (`prompt_budgets.report`).
#[derive(Clone, Debug, FromRow)]
pub struct PromptBudgetReportRow {
    /// The compiled prompt pin (`<key>@<version>`).
    pub prompt_ref: String,
    /// The resolved recipe version.
    pub prompt_version: String,
    /// SHA-256 of the compiled prompt text.
    pub prompt_sha256: String,
    /// The most recent manifest `budget` document for this identity.
    pub budget: Value,
    /// Number of manifest call rows grouped into this identity.
    pub calls: i64,
    /// The recipe's compiled-prompt character ceiling, when the manifest recorded one.
    pub budget_ceiling_chars: Option<i64>,
    /// Rendered characters of the compiled prompt, when the manifest recorded them.
    pub rendered_chars: Option<i64>,
    /// Mean first-turn `prompt_tokens` across the matched run steps.
    pub first_turn_prompt_tokens: Option<i64>,
    /// Total model turns recorded for the matched run steps.
    pub turn_count: i64,
    /// `cache_read_input_tokens / prompt_tokens` over the first model calls.
    pub cache_ratio: Option<f64>,
}

/// The `prompt_budgets.report` read: group the recorded compiled calls by
/// `(prompt_ref, prompt_version, prompt_sha256)` and join each **distinct**
/// `(run_id, run_step_id, prompt_sha256)` manifest call to the **first** successful
/// `inference_call` of that step (ordered by `created_at`), plus the turn count of that step's
/// successful calls. A retried step records two manifest calls for one `(run_id, run_step_id,
/// prompt_sha256)`; the step metrics are joined once per distinct call so they are never
/// multiplied, while `calls` still counts every manifest call row and `budget` is the latest
/// manifest budget for the identity. Audit calls (`call_role = 'audit'`) and non-ok calls
/// (`outcome <> 'ok'`) are excluded: the report measures successful turns only, while failed
/// spend is handled separately by the cost model.
pub async fn budget_report_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    prompt_ref: Option<&str>,
) -> Result<Vec<PromptBudgetReportRow>, sqlx::Error> {
    let rows: Vec<PromptBudgetReportRow> = sqlx::query_as(
        "WITH manifest_calls AS (
             SELECT c.id, c.prompt_ref, c.prompt_version, c.prompt_sha256, c.budget,
                    c.created_at, m.run_id, c.run_step_id
               FROM run_context_call c
               JOIN run_context_manifest m
                 ON m.id = c.manifest_id AND m.tenant_id = c.tenant_id
              WHERE c.tenant_id = $1
                AND ($2::text IS NULL OR c.prompt_ref = $2)
         ),
         distinct_calls AS (
             SELECT DISTINCT ON (run_id, run_step_id, prompt_sha256, prompt_ref, prompt_version)
                    run_id, run_step_id, prompt_sha256, prompt_ref, prompt_version
               FROM manifest_calls
              ORDER BY run_id, run_step_id, prompt_sha256, prompt_ref, prompt_version,
                       created_at ASC, id ASC
         ),
         identity_stats AS (
             SELECT prompt_ref, prompt_version, prompt_sha256,
                    (array_agg(budget ORDER BY created_at DESC, id DESC))[1] AS budget,
                    count(*)::bigint AS calls,
                    (array_agg((budget->>'prompt_budget_chars')::bigint
                               ORDER BY created_at DESC, id DESC))[1] AS budget_ceiling_chars,
                    (array_agg((budget->>'rendered_chars')::bigint
                               ORDER BY created_at DESC, id DESC))[1] AS rendered_chars
               FROM manifest_calls
              GROUP BY prompt_ref, prompt_version, prompt_sha256
         ),
         first_calls AS (
             SELECT DISTINCT ON (i.run_id, i.run_step_id, i.prompt_sha256)
                    i.run_id, i.run_step_id, i.prompt_sha256,
                    i.prompt_tokens, i.cache_read_input_tokens
               FROM inference_call i
              WHERE i.tenant_id = $1
                AND i.prompt_sha256 IS NOT NULL
                AND i.call_role IS DISTINCT FROM 'audit'
                AND i.outcome = 'ok'
              ORDER BY i.run_id, i.run_step_id, i.prompt_sha256, i.created_at ASC, i.id ASC
         ),
         step_turns AS (
             SELECT i.run_id, i.run_step_id, i.prompt_sha256,
                    count(*)::bigint AS turn_count
               FROM inference_call i
              WHERE i.tenant_id = $1
                AND i.prompt_sha256 IS NOT NULL
                AND i.call_role IS DISTINCT FROM 'audit'
                AND i.outcome = 'ok'
              GROUP BY i.run_id, i.run_step_id, i.prompt_sha256
         ),
         joined AS (
             SELECT dc.prompt_ref, dc.prompt_version, dc.prompt_sha256,
                    fc.prompt_tokens, fc.cache_read_input_tokens,
                    coalesce(st.turn_count, 0)::bigint AS turn_count
               FROM distinct_calls dc
               LEFT JOIN first_calls fc
                 ON fc.run_id = dc.run_id
                AND fc.run_step_id IS NOT DISTINCT FROM dc.run_step_id
                AND fc.prompt_sha256 = dc.prompt_sha256
               LEFT JOIN step_turns st
                 ON st.run_id = dc.run_id
                AND st.run_step_id IS NOT DISTINCT FROM dc.run_step_id
                AND st.prompt_sha256 = dc.prompt_sha256
         ),
         metrics AS (
             SELECT prompt_ref,
                    prompt_version,
                    prompt_sha256,
                    round(avg(prompt_tokens))::bigint AS first_turn_prompt_tokens,
                    coalesce(sum(turn_count), 0)::bigint AS turn_count,
                    (sum(cache_read_input_tokens)::float8
                     / nullif(sum(prompt_tokens), 0)::float8) AS cache_ratio
               FROM joined
              GROUP BY prompt_ref, prompt_version, prompt_sha256
         )
         SELECT s.prompt_ref,
                s.prompt_version,
                s.prompt_sha256,
                s.budget,
                s.calls,
                s.budget_ceiling_chars,
                s.rendered_chars,
                m.first_turn_prompt_tokens,
                coalesce(m.turn_count, 0)::bigint AS turn_count,
                m.cache_ratio
           FROM identity_stats s
           LEFT JOIN metrics m
             ON m.prompt_ref = s.prompt_ref
            AND m.prompt_version = s.prompt_version
            AND m.prompt_sha256 = s.prompt_sha256
          ORDER BY s.prompt_ref, s.prompt_version, s.prompt_sha256",
    )
    .bind(tenant.as_uuid())
    .bind(prompt_ref)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// Read one run's manifest and calls; `None` when the run has no recorded manifest.
pub async fn get_for_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<ContextManifestRecord>, sqlx::Error> {
    let parent: Option<(Uuid, DateTime<Utc>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, created_at, updated_at
           FROM run_context_manifest
          WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((manifest_id, created_at, updated_at)) = parent else {
        return Ok(None);
    };
    let calls: Vec<ContextCallRow> = sqlx::query_as(
        "SELECT id, call_index, run_step_id, action, prompt_ref, prompt_version,
                prompt_sha256, model_ref, eligible_sources, eligible_memory, entries,
                policy, budget, reconstructable, missing, created_at
           FROM run_context_call
          WHERE tenant_id = $1 AND manifest_id = $2
          ORDER BY call_index, id",
    )
    .bind(tenant.as_uuid())
    .bind(manifest_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Some(ContextManifestRecord {
        run_id,
        created_at,
        updated_at,
        calls,
    }))
}
