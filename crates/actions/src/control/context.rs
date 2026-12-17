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
