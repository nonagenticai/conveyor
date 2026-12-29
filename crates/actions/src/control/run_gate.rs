#![forbid(unsafe_code)]
//! `run.gate` — the per-step fail-closed gate (conveyor#2359 P4).
//!
//! The agent loop asks this action once before every step. It is CLOSED by default: a tenant opts
//! in through its own settings document (`tenant.settings -> "run_gate" -> "enabled"`), the
//! existing per-tenant settings mechanism (`tenants.update_settings`). A tenant that never opts
//! in is answered `allow` and writes no verdict row.
//!
//! When a tenant does opt in, the action forwards the step to the tenant's gate destination with a
//! two-second budget. The answer is one of three verdicts, and the caller maps them:
//! `allow` continues, `pending` defers (retryable), `deny` is a `409 gate_denied`. A timeout, a
//! non-2xx answer, an undecodable body, or an enabled gate with no destination is a
//! `503 gate_unavailable` — the step fails closed, never open. Every answered verdict is recorded
//! in `run_step_gate` as the ask's evidence.
//!
//! ⛔ The gate only READS approvals: they ride the request as context so a gate can answer
//! `pending` for work already waiting on a person. This action opens, decides or voids nothing;
//! destructive authorisation stays `require_approval_tx` (crates/actions/src/broker.rs), and the
//! loop's explicit gate nodes are untouched.

use std::time::{Duration, Instant};

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

/// The settings key the tenant opts in under.
const SETTINGS_KEY: &str = "run_gate";
/// The gate's answer budget: a gate that cannot decide in two seconds fails closed.
const GATE_TIMEOUT: Duration = Duration::from_secs(2);
/// The environment fallback for the destination, after the tenant's settings.
const DESTINATION_ENV: &str = "CONVEYOR_EXTERNAL_RUN_GATE_URL";

/// The step the loop is about to take.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct RunGateIn {
    /// The run the step belongs to.
    pub run_id: Uuid,
    /// The `run_step` the executor is driving, when it has one.
    #[serde(default)]
    pub run_step_id: Option<Uuid>,
    /// The 1-based step/turn ordinal the loop is about to take.
    pub position: i32,
}

/// The gate's answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunGateOut {
    /// Whether the tenant has the gate switched on.
    pub enabled: bool,
    /// `allow | pending | deny`.
    pub verdict: String,
    /// The gate's own reason, when it gave one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `run.gate` — ask the tenant's per-step gate about one step.
#[crate::action(
    name = "run.gate",
    version = 1,
    kind = "internal",
    scopes = ["workflows:write"],
    idempotent = false,
    timeout_ms = 10000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn run_gate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunGateIn,
) -> Result<RunGateOut, ActionError> {
    if input.position < 1 {
        return Err(ActionError::invalid_input(vec![crate::spec::FieldError {
            field: "position".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "a step position is 1 or greater".to_owned(),
        }]));
    }

    // The tenant's settings are the opt-in. An absent document, an absent key and an `enabled`
    // that is not `true` are all the same default: off.
    let tenant = store::actions::tenant_get(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "run.gate: read the tenant settings");
            ActionError::internal()
        })?;
    let config = tenant
        .as_ref()
        .and_then(|row| row.settings.get(SETTINGS_KEY));
    let enabled = config
        .and_then(|config| config.get("enabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !enabled {
        return Ok(RunGateOut {
            enabled: false,
            verdict: "allow".to_owned(),
            reason: None,
        });
    }

    let destination = config
        .and_then(|config| config.get("destination"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| std::env::var(DESTINATION_ENV).ok())
        .filter(|destination| {
            destination.starts_with("https://") || destination.starts_with("http://")
        });
    let Some(destination) = destination else {
        // Enabled means required: a gate the tenant switched on but did not address fails closed.
        return Err(gate_unavailable(
            "the per-step gate is enabled for this tenant but no destination is registered \
             (tenant.settings → run_gate → destination, or CONVEYOR_EXTERNAL_RUN_GATE_URL)",
        ));
    };

    // Read-only context: the approvals already waiting on a person. Never decided here.
    let approvals = store::run_step_gate::pending_approvals_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "run.gate: read the run's pending approvals");
            ActionError::internal()
        })?;
    let body = json!({
        "run_id": input.run_id,
        "run_step_id": input.run_step_id,
        "position": input.position,
        "pending_approvals": approvals
            .iter()
            .map(|approval| json!({"id": approval.id, "gate": approval.gate}))
            .collect::<Vec<_>>(),
    });

    let started = Instant::now();
    let client = reqwest::Client::builder()
        .timeout(GATE_TIMEOUT)
        // A tenant gate destination must never follow a redirect that could leak the body.
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| {
            tracing::error!(%error, "run.gate: build the gate client");
            ActionError::internal()
        })?;
    let response = client
        .post(&destination)
        .json(&body)
        .send()
        .await
        .map_err(|error| gate_unavailable(format!("the per-step gate did not answer: {error}")))?;
    let latency_ms = i32::try_from(started.elapsed().as_millis()).ok();
    if !response.status().is_success() {
        return Err(gate_unavailable(format!(
            "the per-step gate answered {}",
            response.status()
        )));
    }
    let reply: Value = response.json().await.map_err(|error| {
        gate_unavailable(format!(
            "the per-step gate's answer did not decode: {error}"
        ))
    })?;
    let verdict = reply
        .get("verdict")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !matches!(verdict, "allow" | "pending" | "deny") {
        return Err(gate_unavailable(format!(
            "the per-step gate answered no recognised verdict ({verdict:?})"
        )));
    }
    let reason = reply
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_owned);

    // Evidence: one row per answered ask. The transaction commits with this, so a verdict the loop
    // then fails on is still recorded for the operator.
    store::run_step_gate::insert_tx(
        &mut *tx,
        ctx.tenant,
        &store::run_step_gate::NewStepGate {
            run_id: input.run_id,
            run_step_id: input.run_step_id,
            position: input.position,
            verdict,
            reason: reason.as_deref(),
            gate_ref: Some(destination.as_str()),
            latency_ms,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "run.gate: record the verdict");
        ActionError::internal()
    })?;

    Ok(RunGateOut {
        enabled: true,
        verdict: verdict.to_owned(),
        reason,
    })
}

/// The `503 gate_unavailable` a gate that could not answer produces — fail closed.
fn gate_unavailable(detail: impl Into<String>) -> ActionError {
    ActionError::new(503, "gate_unavailable", detail)
}
