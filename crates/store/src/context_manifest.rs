#![forbid(unsafe_code)]
//! The compiled context manifest (`conveyor#2671`; `docs/design/STUDIO-SPEC.md` § Explain
//! context; SPEC_V2 §7.7).
//!
//! One parent row per anchor — a run, a copilot conversation turn, an eval run or a prompt audit
//! — and one child row per compiled call. The manifest records the prompt hash, eligible
//! source/memory pins, governing policy versions and every included, excluded or truncated entry
//! with its reason and budget. It never carries the compiled prompt text.
//!
//! Every function is `_tx` and filters `tenant_id = $1` explicitly even though RLS is
//! FORCE-enabled: the predicate is the first line of defence, the policy the second.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

/// The row a manifest is anchored to. The database CHECK requires exactly one anchor kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContextAnchor {
    /// A run (`run_context_manifest.run_id`).
    Run(Uuid),
    /// A copilot conversation turn (`run_context_manifest.conversation_turn_id`).
    ConversationTurn(Uuid),
    /// An eval run (`run_context_manifest.eval_run_id`).
    EvalRun(Uuid),
    /// A prompt audit (`run_context_manifest.prompt_audit_id`).
    PromptAudit(Uuid),
}

impl ContextAnchor {
    /// The wire and storage spelling of the anchor kind.
    pub fn kind(self) -> &'static str {
        match self {
            Self::Run(_) => "run",
            Self::ConversationTurn(_) => "conversation_turn",
            Self::EvalRun(_) => "eval_run",
            Self::PromptAudit(_) => "prompt_audit",
        }
    }

    /// The anchor row id.
    pub fn id(self) -> Uuid {
        match self {
            Self::Run(id)
            | Self::ConversationTurn(id)
            | Self::EvalRun(id)
            | Self::PromptAudit(id) => id,
        }
    }

    /// Parse a wire/storage anchor kind and id; an unknown kind is `None`.
    pub fn from_parts(kind: &str, id: Uuid) -> Option<Self> {
        match kind {
            "run" => Some(Self::Run(id)),
            "conversation_turn" => Some(Self::ConversationTurn(id)),
            "eval_run" => Some(Self::EvalRun(id)),
            "prompt_audit" => Some(Self::PromptAudit(id)),
            _ => None,
        }
    }
}

/// Why a manifest write or read failed.
#[derive(Debug, thiserror::Error)]
pub enum ContextManifestError {
    /// The run does not exist in this tenant.
    #[error("run {0} does not exist in this tenant")]
    RunNotFound(Uuid),
    /// The anchor row does not exist in this tenant.
    #[error("{kind} {id} does not exist in this tenant")]
    AnchorNotFound {
        /// The anchor kind (`conversation_turn`, `eval_run`, `prompt_audit`).
        kind: &'static str,
        /// The anchor id.
        id: Uuid,
    },
    /// The step does not belong to this run in this tenant.
    #[error("run_step {step} does not belong to run {run} in this tenant")]
    StepNotFound {
        /// The run.
        run: Uuid,
        /// The step.
        step: Uuid,
    },
    /// A `run_step_id` was supplied on a non-run anchor.
    #[error("a run_step may only be recorded on a run anchor")]
    RunStepRequiresRun,
    /// Eval slot attribution was supplied on a non-eval anchor.
    #[error("eval slot attribution requires an eval_run anchor")]
    EvalSlotRequiresEvalRun,
    /// Only some of the three eval slot fields were supplied.
    #[error("eval_case_id, eval_rep and eval_attempt must be set together or all NULL")]
    EvalSlotIncomplete,
    /// The eval slot was already recorded for this manifest with a different prompt identity.
    ///
    /// The slot `(case, rep, attempt)` is one compiled call per manifest: re-delivering the same
    /// prompt identity is idempotent, but a different recipe pin or compiled prompt at the same
    /// slot is a conflict, not a second row.
    #[error(
        "eval slot case {eval_case_id} rep {eval_rep} attempt {eval_attempt} in manifest \
         {manifest_id} is already recorded for {existing_prompt_ref} \
         ({existing_prompt_sha256}), not {incoming_prompt_ref} ({incoming_prompt_sha256})"
    )]
    EvalSlotConflict {
        /// The eval run's manifest.
        manifest_id: Uuid,
        /// The eval case.
        eval_case_id: Uuid,
        /// The repetition.
        eval_rep: i32,
        /// The attempt.
        eval_attempt: i32,
        /// The recipe pin already recorded.
        existing_prompt_ref: String,
        /// The recipe version already recorded.
        existing_prompt_version: String,
        /// The compiled prompt hash already recorded.
        existing_prompt_sha256: String,
        /// The recipe pin of the refused call.
        incoming_prompt_ref: String,
        /// The recipe version of the refused call.
        incoming_prompt_version: String,
        /// The compiled prompt hash of the refused call.
        incoming_prompt_sha256: String,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The stored identity of one already-recorded eval slot call.
#[derive(FromRow)]
struct RecordedEvalSlot {
    id: Uuid,
    prompt_ref: String,
    prompt_version: String,
    prompt_sha256: String,
}

/// Resolve a re-delivered eval slot against the call already recorded for it.
///
/// The same prompt identity (`prompt_ref`, `prompt_version`, `prompt_sha256`) is idempotent
/// success returning the existing call row id; any difference is a typed conflict.
#[allow(clippy::result_large_err)]
fn resolve_recorded_eval_slot(
    existing: RecordedEvalSlot,
    manifest_id: Uuid,
    eval_case_id: Uuid,
    eval_rep: i32,
    eval_attempt: i32,
    call: &NewContextCall<'_>,
) -> Result<Uuid, ContextManifestError> {
    if existing.prompt_ref == call.prompt_ref
        && existing.prompt_version == call.prompt_version
        && existing.prompt_sha256 == call.prompt_sha256
    {
        return Ok(existing.id);
    }
    Err(ContextManifestError::EvalSlotConflict {
        manifest_id,
        eval_case_id,
        eval_rep,
        eval_attempt,
        existing_prompt_ref: existing.prompt_ref,
        existing_prompt_version: existing.prompt_version,
        existing_prompt_sha256: existing.prompt_sha256,
        incoming_prompt_ref: call.prompt_ref.to_owned(),
        incoming_prompt_version: call.prompt_version.to_owned(),
        incoming_prompt_sha256: call.prompt_sha256.to_owned(),
    })
}

/// Read the call recorded for one eval slot in a manifest, if any.
async fn find_recorded_eval_slot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    manifest_id: Uuid,
    eval_case_id: Uuid,
    eval_rep: i32,
    eval_attempt: i32,
) -> Result<Option<RecordedEvalSlot>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, prompt_ref, prompt_version, prompt_sha256
           FROM run_context_call
          WHERE tenant_id = $1 AND manifest_id = $2
            AND eval_case_id = $3 AND eval_rep = $4 AND eval_attempt = $5",
    )
    .bind(tenant.as_uuid())
    .bind(manifest_id)
    .bind(eval_case_id)
    .bind(eval_rep)
    .bind(eval_attempt)
    .fetch_optional(&mut *conn)
    .await
}

/// The fields one compiled call records.
pub struct NewContextCall<'a> {
    /// The `run_step` the call belongs to, when it has one (run anchors only).
    pub run_step_id: Option<Uuid>,
    /// The action whose compiler produced this call (`agent.run`, `copilot.turn`, …).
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
    /// The eval case the compiled prompt belongs to (eval-run anchors only).
    pub eval_case_id: Option<Uuid>,
    /// The eval repetition (all-or-none with `eval_case_id`/`eval_attempt`).
    pub eval_rep: Option<i32>,
    /// The eval attempt (all-or-none with `eval_case_id`/`eval_rep`).
    pub eval_attempt: Option<i32>,
}

/// One call row as stored.
#[derive(Clone, Debug, FromRow)]
pub struct ContextCallRow {
    /// Row id.
    pub id: Uuid,
    /// 1-based call order within the anchor's manifest.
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
    /// The eval case id, when this call is an eval prompt subject.
    pub eval_case_id: Option<Uuid>,
    /// The eval repetition, when this call is an eval prompt subject.
    pub eval_rep: Option<i32>,
    /// The eval attempt, when this call is an eval prompt subject.
    pub eval_attempt: Option<i32>,
    /// When the call was recorded.
    pub created_at: DateTime<Utc>,
}

/// An anchor's manifest and its calls, ordered by call index.
#[derive(Clone, Debug)]
pub struct ContextManifestRecord {
    /// The anchor row.
    pub anchor: ContextAnchor,
    /// When the first call created the manifest.
    pub created_at: DateTime<Utc>,
    /// When the manifest last changed.
    pub updated_at: DateTime<Utc>,
    /// The compiled calls, in order.
    pub calls: Vec<ContextCallRow>,
}

impl ContextManifestRecord {
    /// The anchor kind (`run`, `conversation_turn`, `eval_run`, `prompt_audit`).
    pub fn anchor_kind(&self) -> &'static str {
        self.anchor.kind()
    }

    /// The anchor row id.
    pub fn anchor_id(&self) -> Uuid {
        self.anchor.id()
    }
}

/// Whether the anchor row exists in this tenant (the read action's 404 check).
pub async fn anchor_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    anchor: ContextAnchor,
) -> Result<bool, sqlx::Error> {
    let sql = match anchor {
        ContextAnchor::Run(_) => "SELECT 1 FROM run WHERE tenant_id = $1 AND id = $2",
        ContextAnchor::ConversationTurn(_) => {
            "SELECT 1 FROM conversation_turn WHERE tenant_id = $1 AND id = $2"
        }
        ContextAnchor::EvalRun(_) => "SELECT 1 FROM eval_run WHERE tenant_id = $1 AND id = $2",
        ContextAnchor::PromptAudit(_) => {
            "SELECT 1 FROM prompt_audit WHERE tenant_id = $1 AND id = $2"
        }
    };
    let found: Option<i32> = sqlx::query_scalar(sql)
        .bind(tenant.as_uuid())
        .bind(anchor.id())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(found.is_some())
}

/// Record one compiled call against an anchor, creating the anchor's parent manifest when
/// needed.
///
/// The anchor row is validated inside the tenant first (the composite foreign key is the
/// structural floor; this turns a missing or foreign anchor into a typed refusal). The call
/// index is serialized per anchor with a transaction-scoped advisory lock, and an eval prompt
/// subject's call also carries its `(case, rep, attempt)` slot.
///
/// Returns the id of the recorded call row. An eval slot is idempotent for re-delivery: the
/// same `(manifest, case, rep, attempt)` with the same prompt identity (`prompt_ref`,
/// `prompt_version`, `prompt_sha256`) returns the existing call row id without inserting a
/// second call. The same slot with a different prompt identity is
/// [`ContextManifestError::EvalSlotConflict`].
#[allow(clippy::result_large_err)]
pub async fn record_anchor_call_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    anchor: ContextAnchor,
    call: &NewContextCall<'_>,
) -> Result<Uuid, ContextManifestError> {
    if !anchor_exists_tx(&mut *conn, tenant, anchor).await? {
        return Err(match anchor {
            ContextAnchor::Run(run_id) => ContextManifestError::RunNotFound(run_id),
            other => ContextManifestError::AnchorNotFound {
                kind: other.kind(),
                id: other.id(),
            },
        });
    }

    let run_id = match anchor {
        ContextAnchor::Run(run_id) => Some(run_id),
        ContextAnchor::ConversationTurn(_)
        | ContextAnchor::EvalRun(_)
        | ContextAnchor::PromptAudit(_) => None,
    };
    if let Some(step_id) = call.run_step_id {
        let Some(run_id) = run_id else {
            return Err(ContextManifestError::RunStepRequiresRun);
        };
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

    let eval_slot_set =
        call.eval_case_id.is_some() || call.eval_rep.is_some() || call.eval_attempt.is_some();
    if eval_slot_set
        && (call.eval_case_id.is_none() || call.eval_rep.is_none() || call.eval_attempt.is_none())
    {
        return Err(ContextManifestError::EvalSlotIncomplete);
    }
    if eval_slot_set && !matches!(anchor, ContextAnchor::EvalRun(_)) {
        return Err(ContextManifestError::EvalSlotRequiresEvalRun);
    }

    // Serialize the next `call_index` per anchor: two concurrent compiled calls in one anchor
    // both read `MAX(call_index) + 1` before either inserts and collide on
    // `run_context_call_index_unique` (23505 -> 500). The transaction-scoped advisory lock
    // releases at commit or rollback and never leaks; it is keyed by tenant and anchor so
    // anchors in different tenants cannot block each other. The run anchor keeps the pre-0236
    // second key (`run_id.to_string()`) so an old and a new writer serialize together during a
    // rolling deploy; non-run anchors include their kind so a UUID shared across kinds cannot
    // collide.
    let lock_subject = match anchor {
        ContextAnchor::Run(run_id) => run_id.to_string(),
        other => format!("{}:{}", other.kind(), other.id()),
    };
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind(format!("run_context_manifest:{}", tenant.as_uuid()))
        .bind(lock_subject)
        .execute(&mut *conn)
        .await?;

    // Upsert the parent manifest through the anchor's unique index. The partial-index inference
    // clause on the non-run anchors must repeat the index predicate (`WHERE ... IS NOT NULL`);
    // the run anchor keeps the prior release's non-partial `(tenant_id, run_id)` conflict target.
    let upsert = match anchor {
        ContextAnchor::Run(_) => {
            "INSERT INTO run_context_manifest (tenant_id, run_id)
             VALUES ($1, $2)
             ON CONFLICT (tenant_id, run_id)
             DO UPDATE SET updated_at = now()
             RETURNING id"
        }
        ContextAnchor::ConversationTurn(_) => {
            "INSERT INTO run_context_manifest (tenant_id, conversation_turn_id)
             VALUES ($1, $2)
             ON CONFLICT (tenant_id, conversation_turn_id)
                 WHERE conversation_turn_id IS NOT NULL
             DO UPDATE SET updated_at = now()
             RETURNING id"
        }
        ContextAnchor::EvalRun(_) => {
            "INSERT INTO run_context_manifest (tenant_id, eval_run_id)
             VALUES ($1, $2)
             ON CONFLICT (tenant_id, eval_run_id)
                 WHERE eval_run_id IS NOT NULL
             DO UPDATE SET updated_at = now()
             RETURNING id"
        }
        ContextAnchor::PromptAudit(_) => {
            "INSERT INTO run_context_manifest (tenant_id, prompt_audit_id)
             VALUES ($1, $2)
             ON CONFLICT (tenant_id, prompt_audit_id)
                 WHERE prompt_audit_id IS NOT NULL
             DO UPDATE SET updated_at = now()
             RETURNING id"
        }
    };
    let manifest_id: Uuid = sqlx::query_scalar(upsert)
        .bind(tenant.as_uuid())
        .bind(anchor.id())
        .fetch_one(&mut *conn)
        .await?;

    let eval_slot = match (call.eval_case_id, call.eval_rep, call.eval_attempt) {
        (Some(case_id), Some(rep), Some(attempt)) => Some((case_id, rep, attempt)),
        _ => None,
    };
    let call_index: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(call_index), 0) + 1
           FROM run_context_call WHERE tenant_id = $1 AND manifest_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(manifest_id)
    .fetch_one(&mut *conn)
    .await?;
    let missing = serde_json::to_value(&call.missing).unwrap_or_else(|_| json!([]));
    // An eval slot is one call per `(manifest, case, rep, attempt)`; `DO NOTHING` turns a
    // re-delivered (or, without the advisory lock, concurrently recorded) slot into zero rows,
    // which the re-read below resolves to the existing call or a typed conflict.
    let insert_sql = if eval_slot.is_some() {
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, run_step_id, action, prompt_ref,
              prompt_version, prompt_sha256, model_ref, eligible_sources, eligible_memory,
              entries, policy, budget, reconstructable, missing,
              eval_case_id, eval_rep, eval_attempt)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                 $17, $18, $19)
         ON CONFLICT (tenant_id, manifest_id, eval_case_id, eval_rep, eval_attempt)
             WHERE eval_case_id IS NOT NULL
         DO NOTHING
         RETURNING id"
    } else {
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, run_step_id, action, prompt_ref,
              prompt_version, prompt_sha256, model_ref, eligible_sources, eligible_memory,
              entries, policy, budget, reconstructable, missing,
              eval_case_id, eval_rep, eval_attempt)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                 $17, $18, $19)
         RETURNING id"
    };
    let inserted: Option<Uuid> = sqlx::query_scalar(insert_sql)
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
        .bind(call.eval_case_id)
        .bind(call.eval_rep)
        .bind(call.eval_attempt)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(id) = inserted {
        return Ok(id);
    }
    let Some((eval_case_id, eval_rep, eval_attempt)) = eval_slot else {
        return Err(sqlx::Error::RowNotFound.into());
    };
    let existing = find_recorded_eval_slot_tx(
        &mut *conn,
        tenant,
        manifest_id,
        eval_case_id,
        eval_rep,
        eval_attempt,
    )
    .await?
    .ok_or(sqlx::Error::RowNotFound)?;
    resolve_recorded_eval_slot(
        existing,
        manifest_id,
        eval_case_id,
        eval_rep,
        eval_attempt,
        call,
    )
}

/// Record one compiled call against a run, creating the run's parent manifest when needed.
#[allow(clippy::result_large_err)]
pub async fn record_call_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    call: &NewContextCall<'_>,
) -> Result<Uuid, ContextManifestError> {
    record_anchor_call_tx(conn, tenant, ContextAnchor::Run(run_id), call).await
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
    /// Mean first-turn `prompt_tokens` across the matched call units.
    pub first_turn_prompt_tokens: Option<i64>,
    /// Total model turns recorded for the matched call units.
    pub turn_count: i64,
    /// `cache_read_input_tokens / prompt_tokens` over the first model calls.
    pub cache_ratio: Option<f64>,
}

/// The `prompt_budgets.report` read: group the recorded compiled calls by
/// `(prompt_ref, prompt_version, prompt_sha256)` and join each **distinct** call unit to the
/// **first** successful `inference_call` of that unit (ordered by `created_at`), plus the turn
/// count of that unit's successful calls.
///
/// The call unit is anchor-aware: a run step `(run, run_step)`, a conversation turn, or an eval
/// run (collapsed per eval run and prompt hash, so several cases in one eval run never multiply
/// its token metrics), each joined on its own `inference_call` edge (`run_id`/`run_step_id`,
/// `conversation_turn_id`, `eval_run_id`). A retried step records two manifest calls for one
/// unit and prompt hash; the metrics are joined once per distinct call unit, while `calls` still
/// counts every manifest call row and `budget` is the latest manifest budget for the identity.
/// A prompt audit's manifest contributes its `calls` and `budget` only: the audit's own
/// `inference_call` carries `call_role = 'audit'` and is excluded from token metrics, and the
/// audit anchor has no per-call ledger edge. Audit calls (`call_role = 'audit'`) and non-ok
/// calls (`outcome <> 'ok'`) are excluded: the report measures successful subject turns only,
/// while failed spend is handled separately by the cost model.
pub async fn budget_report_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    prompt_ref: Option<&str>,
) -> Result<Vec<PromptBudgetReportRow>, sqlx::Error> {
    let rows: Vec<PromptBudgetReportRow> = sqlx::query_as(
        "WITH manifest_calls AS (
             SELECT c.id, c.prompt_ref, c.prompt_version, c.prompt_sha256, c.budget,
                    c.created_at, c.run_step_id,
                    CASE
                        WHEN m.run_id IS NOT NULL THEN 'run'
                        WHEN m.conversation_turn_id IS NOT NULL THEN 'conversation_turn'
                        WHEN m.eval_run_id IS NOT NULL THEN 'eval_run'
                        WHEN m.prompt_audit_id IS NOT NULL THEN 'prompt_audit'
                    END AS anchor_kind,
                    COALESCE(m.run_id, m.conversation_turn_id, m.eval_run_id,
                             m.prompt_audit_id) AS anchor_id
               FROM run_context_call c
               JOIN run_context_manifest m
                 ON m.id = c.manifest_id AND m.tenant_id = c.tenant_id
              WHERE c.tenant_id = $1
                AND ($2::text IS NULL OR c.prompt_ref = $2)
         ),
         distinct_calls AS (
             SELECT DISTINCT ON (anchor_kind, anchor_id, run_step_id, prompt_sha256,
                                  prompt_ref, prompt_version)
                    anchor_kind, anchor_id, run_step_id, prompt_sha256, prompt_ref, prompt_version
               FROM manifest_calls
              ORDER BY anchor_kind, anchor_id, run_step_id, prompt_sha256, prompt_ref,
                       prompt_version, created_at ASC, id ASC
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
             (SELECT DISTINCT ON (i.run_id, i.run_step_id, i.prompt_sha256)
                     'run'::text AS anchor_kind, i.run_id AS anchor_id, i.run_step_id,
                     i.prompt_sha256, i.prompt_tokens, i.cache_read_input_tokens
                FROM inference_call i
               WHERE i.tenant_id = $1
                 AND i.prompt_sha256 IS NOT NULL
                 AND i.call_role IS DISTINCT FROM 'audit'
                 AND i.outcome = 'ok'
                 AND i.run_id IS NOT NULL
               ORDER BY i.run_id, i.run_step_id, i.prompt_sha256, i.created_at ASC, i.id ASC)
             UNION ALL
             (SELECT DISTINCT ON (i.conversation_turn_id, i.prompt_sha256)
                     'conversation_turn'::text, i.conversation_turn_id, NULL::uuid,
                     i.prompt_sha256, i.prompt_tokens, i.cache_read_input_tokens
                FROM inference_call i
               WHERE i.tenant_id = $1
                 AND i.prompt_sha256 IS NOT NULL
                 AND i.call_role IS DISTINCT FROM 'audit'
                 AND i.outcome = 'ok'
                 AND i.conversation_turn_id IS NOT NULL
               ORDER BY i.conversation_turn_id, i.prompt_sha256, i.created_at ASC, i.id ASC)
             UNION ALL
             (SELECT DISTINCT ON (i.eval_run_id, i.prompt_sha256)
                     'eval_run'::text, i.eval_run_id, NULL::uuid,
                     i.prompt_sha256, i.prompt_tokens, i.cache_read_input_tokens
                FROM inference_call i
               WHERE i.tenant_id = $1
                 AND i.prompt_sha256 IS NOT NULL
                 AND i.call_role IS DISTINCT FROM 'audit'
                 AND i.outcome = 'ok'
                 AND i.eval_run_id IS NOT NULL
               ORDER BY i.eval_run_id, i.prompt_sha256, i.created_at ASC, i.id ASC)
         ),
         step_turns AS (
             (SELECT i.run_id AS anchor_id, 'run'::text AS anchor_kind, i.run_step_id,
                     i.prompt_sha256, count(*)::bigint AS turn_count
                FROM inference_call i
               WHERE i.tenant_id = $1
                 AND i.prompt_sha256 IS NOT NULL
                 AND i.call_role IS DISTINCT FROM 'audit'
                 AND i.outcome = 'ok'
                 AND i.run_id IS NOT NULL
               GROUP BY i.run_id, i.run_step_id, i.prompt_sha256)
             UNION ALL
             (SELECT i.conversation_turn_id, 'conversation_turn'::text, NULL::uuid,
                     i.prompt_sha256, count(*)::bigint
                FROM inference_call i
               WHERE i.tenant_id = $1
                 AND i.prompt_sha256 IS NOT NULL
                 AND i.call_role IS DISTINCT FROM 'audit'
                 AND i.outcome = 'ok'
                 AND i.conversation_turn_id IS NOT NULL
               GROUP BY i.conversation_turn_id, i.prompt_sha256)
             UNION ALL
             (SELECT i.eval_run_id, 'eval_run'::text, NULL::uuid,
                     i.prompt_sha256, count(*)::bigint
                FROM inference_call i
               WHERE i.tenant_id = $1
                 AND i.prompt_sha256 IS NOT NULL
                 AND i.call_role IS DISTINCT FROM 'audit'
                 AND i.outcome = 'ok'
                 AND i.eval_run_id IS NOT NULL
               GROUP BY i.eval_run_id, i.prompt_sha256)
         ),
         joined AS (
             SELECT dc.prompt_ref, dc.prompt_version, dc.prompt_sha256,
                    fc.prompt_tokens, fc.cache_read_input_tokens,
                    coalesce(st.turn_count, 0)::bigint AS turn_count
               FROM distinct_calls dc
               LEFT JOIN first_calls fc
                 ON fc.anchor_kind = dc.anchor_kind
                AND fc.anchor_id = dc.anchor_id
                AND fc.run_step_id IS NOT DISTINCT FROM dc.run_step_id
                AND fc.prompt_sha256 = dc.prompt_sha256
               LEFT JOIN step_turns st
                 ON st.anchor_kind = dc.anchor_kind
                AND st.anchor_id = dc.anchor_id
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

/// Read one anchor's manifest and calls; `None` when the anchor has no recorded manifest.
pub async fn get_for_anchor_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    anchor: ContextAnchor,
) -> Result<Option<ContextManifestRecord>, sqlx::Error> {
    let parent_sql = match anchor {
        ContextAnchor::Run(_) => {
            "SELECT id, created_at, updated_at
               FROM run_context_manifest
              WHERE tenant_id = $1 AND run_id = $2"
        }
        ContextAnchor::ConversationTurn(_) => {
            "SELECT id, created_at, updated_at
               FROM run_context_manifest
              WHERE tenant_id = $1 AND conversation_turn_id = $2"
        }
        ContextAnchor::EvalRun(_) => {
            "SELECT id, created_at, updated_at
               FROM run_context_manifest
              WHERE tenant_id = $1 AND eval_run_id = $2"
        }
        ContextAnchor::PromptAudit(_) => {
            "SELECT id, created_at, updated_at
               FROM run_context_manifest
              WHERE tenant_id = $1 AND prompt_audit_id = $2"
        }
    };
    let parent: Option<(Uuid, DateTime<Utc>, DateTime<Utc>)> = sqlx::query_as(parent_sql)
        .bind(tenant.as_uuid())
        .bind(anchor.id())
        .fetch_optional(&mut *conn)
        .await?;
    let Some((manifest_id, created_at, updated_at)) = parent else {
        return Ok(None);
    };
    let calls: Vec<ContextCallRow> = sqlx::query_as(
        "SELECT id, call_index, run_step_id, action, prompt_ref, prompt_version,
                prompt_sha256, model_ref, eligible_sources, eligible_memory, entries,
                policy, budget, reconstructable, missing, eval_case_id, eval_rep,
                eval_attempt, created_at
           FROM run_context_call
          WHERE tenant_id = $1 AND manifest_id = $2
          ORDER BY call_index, id",
    )
    .bind(tenant.as_uuid())
    .bind(manifest_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Some(ContextManifestRecord {
        anchor,
        created_at,
        updated_at,
        calls,
    }))
}

/// Read one run's manifest and calls; `None` when the run has no recorded manifest.
pub async fn get_for_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<ContextManifestRecord>, sqlx::Error> {
    get_for_anchor_tx(conn, tenant, ContextAnchor::Run(run_id)).await
}
