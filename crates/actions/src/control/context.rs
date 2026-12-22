#![forbid(unsafe_code)]
//! `runs.context_get` — the recorded manifest of the context a run's agent call compiled
//! (conveyor#2671; `docs/design/STUDIO-SPEC.md` § Explain context).
//!
//! The manifest is recorded by the executor at call time and never carries the compiled prompt
//! text. The read returns the calls and whether exact reconstruction from retained inputs is
//! possible, naming what is missing when it is not.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::runs::read_record;
use super::store_error;

/// `runs.context_get`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunContextGetIn {
    /// The run (alias `run_id` accepted for callers that name it that way).
    #[serde(alias = "run_id")]
    pub id: Uuid,
}

/// One compiled call's manifest.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunContextCallOut {
    /// Call row id.
    pub id: Uuid,
    /// 1-based call order within the run.
    pub call_index: i32,
    /// The run step, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_ref: Option<String>,
    /// Eligible source pins.
    pub eligible_sources: Value,
    /// Eligible memory selection policies.
    pub eligible_memory: Value,
    /// Every included, excluded or truncated entry with reason and budget.
    pub entries: Value,
    /// Governing policy versions.
    pub policy: Value,
    /// Budget accounting.
    pub budget: Value,
    /// Whether exact reconstruction from retained inputs is possible.
    pub reconstructable: bool,
    /// What is missing when reconstruction is not possible.
    pub missing: Vec<String>,
    /// When the call was recorded.
    pub created_at: DateTime<Utc>,
}

/// `runs.context_get`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunContextGetOut {
    /// The run.
    pub run_id: Uuid,
    /// Whether a manifest was recorded for the run.
    pub has_manifest: bool,
    /// Whether exact reconstruction from retained inputs is possible for every call.
    pub reconstructable: bool,
    /// The union of what is missing, when reconstruction is not possible.
    pub missing: Vec<String>,
    /// The compiled calls, in call order.
    pub calls: Vec<RunContextCallOut>,
}

/// The anchor kind a compiled context manifest is stored against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContextAnchorKind {
    /// A run (`run_context_manifest.run_id`).
    Run,
    /// A copilot conversation turn (`run_context_manifest.conversation_turn_id`).
    ConversationTurn,
    /// An eval run (`run_context_manifest.eval_run_id`).
    EvalRun,
    /// A prompt audit (`run_context_manifest.prompt_audit_id`).
    PromptAudit,
}

/// `context.manifest_get`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContextManifestGetIn {
    /// The anchor kind: `run`, `conversation_turn`, `eval_run` or `prompt_audit`.
    #[serde(alias = "kind")]
    pub anchor_kind: ContextAnchorKind,
    /// The anchor row id (alias `id` accepted for callers that name it that way).
    #[serde(alias = "id")]
    pub anchor_id: Uuid,
}

/// One compiled call's context manifest (`context.manifest_get`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContextManifestCallOut {
    /// Call row id.
    pub id: Uuid,
    /// 1-based call order within the anchor's manifest.
    pub call_index: i32,
    /// The run step, when any (run anchors only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_ref: Option<String>,
    /// Eligible source pins.
    pub eligible_sources: Value,
    /// Eligible memory selection policies.
    pub eligible_memory: Value,
    /// Every included, excluded or truncated entry with reason and budget.
    pub entries: Value,
    /// Governing policy versions.
    pub policy: Value,
    /// Budget accounting.
    pub budget: Value,
    /// Whether exact reconstruction from retained inputs is possible.
    pub reconstructable: bool,
    /// What is missing when reconstruction is not possible.
    pub missing: Vec<String>,
    /// The eval case id, when this call is an eval prompt subject.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eval_case_id: Option<Uuid>,
    /// The eval repetition, when this call is an eval prompt subject.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eval_rep: Option<i32>,
    /// The eval attempt, when this call is an eval prompt subject.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eval_attempt: Option<i32>,
    /// When the call was recorded.
    pub created_at: DateTime<Utc>,
}

/// `context.manifest_get`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContextManifestGetOut {
    /// The anchor kind read.
    pub anchor_kind: ContextAnchorKind,
    /// The anchor row id read.
    pub anchor_id: Uuid,
    /// Whether a manifest was recorded for the anchor.
    pub has_manifest: bool,
    /// Whether exact reconstruction from retained inputs is possible for every call.
    pub reconstructable: bool,
    /// The union of what is missing, when reconstruction is not possible.
    pub missing: Vec<String>,
    /// The compiled calls, in call order.
    pub calls: Vec<ContextManifestCallOut>,
}

/// Read any anchor's compiled context manifest (`run`, `conversation_turn`, `eval_run` or
/// `prompt_audit`), including per-call eval slot attribution.
///
/// The declared `runs:read` scope is the floor checked at invocation; the handler then requires
/// the anchor resource's own read scope — `runs:read` for a run, `evals:read` for an eval run,
/// `inference:read` for a prompt audit (the scope `prompt_audits.get`/`list` declare) and
/// `conversations:read` for a copilot conversation turn. A conversation turn additionally
/// follows the copilot's per-user rule: a conversation owned by another user is the same `404`
/// as an absent anchor, while a tenant-only conversation (`user_id IS NULL`) stays readable.
#[crate::action(
    name = "context.manifest_get",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn context_manifest_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContextManifestGetIn,
) -> Result<HandlerOutput<ContextManifestGetOut>, ActionError> {
    const ACTION: &str = "context.manifest_get";
    let anchor = match input.anchor_kind {
        ContextAnchorKind::Run => store::context_manifest::ContextAnchor::Run(input.anchor_id),
        ContextAnchorKind::ConversationTurn => {
            store::context_manifest::ContextAnchor::ConversationTurn(input.anchor_id)
        }
        ContextAnchorKind::EvalRun => {
            store::context_manifest::ContextAnchor::EvalRun(input.anchor_id)
        }
        ContextAnchorKind::PromptAudit => {
            store::context_manifest::ContextAnchor::PromptAudit(input.anchor_id)
        }
    };
    // Authorize by anchor kind before the existence read, so a caller lacking the anchor's scope
    // cannot probe whether an id exists.
    let required = match input.anchor_kind {
        ContextAnchorKind::Run => crate::spec::Scope::RunsRead,
        ContextAnchorKind::EvalRun => crate::spec::Scope::EvalsRead,
        ContextAnchorKind::PromptAudit => crate::spec::Scope::InferenceRead,
        ContextAnchorKind::ConversationTurn => crate::spec::Scope::ConversationsRead,
    };
    if !ctx.holds_scope(required) {
        return Err(ActionError::new(
            403,
            "action-forbidden",
            format!(
                "{ACTION} on a {} anchor requires the {} scope",
                anchor.kind(),
                required.as_str()
            ),
        ));
    }
    let exists = store::context_manifest::anchor_exists_tx(&mut *tx, ctx.tenant, anchor)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ACTION, "context.manifest_get: check the anchor");
            ActionError::internal()
        })?;
    if !exists {
        return Err(ActionError::resource_not_found(anchor.kind()));
    }
    if matches!(input.anchor_kind, ContextAnchorKind::ConversationTurn) {
        authorize_conversation_turn(&mut *tx, &ctx, input.anchor_id, ACTION).await?;
    }
    let manifest = store::context_manifest::get_for_anchor_tx(&mut *tx, ctx.tenant, anchor)
        .await
        .map_err(|error| {
            tracing::error!(
                %error,
                action = ACTION,
                "context.manifest_get: read the context manifest"
            );
            ActionError::internal()
        })?;
    let Some(manifest) = manifest else {
        return Ok(HandlerOutput::ok(ContextManifestGetOut {
            anchor_kind: input.anchor_kind,
            anchor_id: input.anchor_id,
            has_manifest: false,
            reconstructable: false,
            missing: vec!["no_context_manifest_recorded".to_owned()],
            calls: Vec::new(),
        }));
    };
    let calls: Vec<ContextManifestCallOut> = manifest
        .calls
        .into_iter()
        .map(|call| {
            let missing: Vec<String> = serde_json::from_value(call.missing).unwrap_or_default();
            ContextManifestCallOut {
                id: call.id,
                call_index: call.call_index,
                run_step_id: call.run_step_id,
                action: call.action,
                prompt_ref: call.prompt_ref,
                prompt_version: call.prompt_version,
                prompt_sha256: call.prompt_sha256,
                model_ref: call.model_ref,
                eligible_sources: call.eligible_sources,
                eligible_memory: call.eligible_memory,
                entries: call.entries,
                policy: call.policy,
                budget: call.budget,
                reconstructable: call.reconstructable,
                missing,
                eval_case_id: call.eval_case_id,
                eval_rep: call.eval_rep,
                eval_attempt: call.eval_attempt,
                created_at: call.created_at,
            }
        })
        .collect();
    let mut missing: Vec<String> = Vec::new();
    for call in &calls {
        for item in &call.missing {
            if !missing.contains(item) {
                missing.push(item.clone());
            }
        }
    }
    if calls.is_empty() {
        missing.push("no_context_calls_recorded".to_owned());
    }
    let reconstructable = !calls.is_empty() && calls.iter().all(|call| call.reconstructable);
    Ok(HandlerOutput::ok(ContextManifestGetOut {
        anchor_kind: input.anchor_kind,
        anchor_id: input.anchor_id,
        has_manifest: true,
        reconstructable,
        missing,
        calls,
    }))
}

/// Apply the copilot's per-user conversation rule to a turn anchor: another user's conversation
/// is the same `404` as an absent turn (never disclosed), and a tenant-only conversation
/// (`user_id IS NULL`) is readable by a caller holding `conversations:read`.
async fn authorize_conversation_turn(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    turn_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let turn = store::copilot::turn(&mut *conn, ctx.tenant, turn_id)
        .await
        .map_err(|error| copilot_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("conversation_turn"))?;
    let conversation = store::copilot::conversation(&mut *conn, ctx.tenant, turn.conversation_id)
        .await
        .map_err(|error| copilot_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("conversation_turn"))?;
    if let Some(owner) = conversation.user_id
        && owner != ctx.actor_id
    {
        return Err(ActionError::resource_not_found("conversation_turn"));
    }
    Ok(())
}

fn copilot_error(error: store::copilot::CopilotStoreError, action: &str) -> ActionError {
    match error {
        store::copilot::CopilotStoreError::Database(error) => store_error(error, action),
        other => {
            tracing::error!(%other, action, "context.manifest_get: read the turn's conversation");
            ActionError::internal()
        }
    }
}

/// Read a run's compiled context manifest.
#[crate::action(
    name = "runs.context_get",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_context_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunContextGetIn,
) -> Result<HandlerOutput<RunContextGetOut>, ActionError> {
    const ACTION: &str = "runs.context_get";
    let _run = read_record(tx, &ctx, input.id, ACTION).await?;
    let manifest = store::context_manifest::get_for_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "runs.context_get: read the context manifest");
            ActionError::internal()
        })?;
    let Some(manifest) = manifest else {
        return Ok(HandlerOutput::ok(RunContextGetOut {
            run_id: input.id,
            has_manifest: false,
            reconstructable: false,
            missing: vec!["no_context_manifest_recorded".to_owned()],
            calls: Vec::new(),
        }));
    };
    let calls: Vec<RunContextCallOut> = manifest
        .calls
        .into_iter()
        .map(|call| {
            let missing: Vec<String> = serde_json::from_value(call.missing).unwrap_or_default();
            RunContextCallOut {
                id: call.id,
                call_index: call.call_index,
                run_step_id: call.run_step_id,
                action: call.action,
                prompt_ref: call.prompt_ref,
                prompt_version: call.prompt_version,
                prompt_sha256: call.prompt_sha256,
                model_ref: call.model_ref,
                eligible_sources: call.eligible_sources,
                eligible_memory: call.eligible_memory,
                entries: call.entries,
                policy: call.policy,
                budget: call.budget,
                reconstructable: call.reconstructable,
                missing,
                created_at: call.created_at,
            }
        })
        .collect();
    let mut missing: Vec<String> = Vec::new();
    for call in &calls {
        for item in &call.missing {
            if !missing.contains(item) {
                missing.push(item.clone());
            }
        }
    }
    if calls.is_empty() {
        missing.push("no_context_calls_recorded".to_owned());
    }
    let reconstructable = !calls.is_empty() && calls.iter().all(|call| call.reconstructable);
    Ok(HandlerOutput::ok(RunContextGetOut {
        run_id: input.id,
        has_manifest: true,
        reconstructable,
        missing,
        calls,
    }))
}
