#![forbid(unsafe_code)]
//! Presence: the tenant's live-run read and its stream pointer (D78, conveyor#1259 P2).
//!
//! Presence is a **computed read**, never a stored heartbeat
//! (`docs/design/GEMBA-WALK-PRESENCE.md` §1): the sources are the `run` row and the driving
//! `run.execute` job's lease, so a crashed writer cannot leave a ghost and there is no second
//! truth to renew. `presence.list` returns one item per live run with its seat (`agent`),
//! status, lease and `working` — true only for a `running` run behind an unexpired lease, so a
//! queued or waiting run reads as *waiting*, not *idle*.
//!
//! The stream is one tenant-wide topic, `presence:<tenant>` (§2). Every run transition appends
//! a pointer `{run_id, status, working}` in the same transaction as the run's own
//! `run:<id>` event; [`publish_from_event_tx`] is called once, immediately after that event,
//! by every emitter. The pointer is deliberately thin: a client that missed transitions
//! re-reads `presence.list` and continues from the stream.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

use super::views::EmptyIn;

/// The tenant-wide presence topic: `presence:<tenant>` (design §2).
pub(crate) fn presence_topic(tenant: TenantId) -> String {
    format!("presence:{}", tenant.as_uuid())
}

/// `presence.list` takes no input: the caller's tenant is the scope.
pub type PresenceListIn = EmptyIn;

/// One live run in the tenant's presence projection.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PresenceItemOut {
    /// The live run.
    pub run_id: String,
    /// The card it executes, when it is card-scoped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<String>,
    /// The organisation binding the run pins, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<String>,
    /// The binding's job/agent display name — the seat the run occupies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// The executor kind pinned when the run was created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executor_kind: Option<String>,
    /// When execution started; `None` for a queued run.
    pub started_at: Option<DateTime<Utc>>,
    /// `queued | running | waiting_approval`.
    pub status: String,
    /// The lease that makes the run live: its latest `run.execute` job's `lease_until`.
    pub lease_until: Option<DateTime<Utc>>,
    /// `status = running` and the lease is unexpired.
    pub working: bool,
    /// A live run whose `started_at` is older than `long_running_after_s`.
    pub long_running: bool,
}

/// `presence.list` — the tenant's live runs and the threshold the HUD badges against.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PresenceListOut {
    /// The tenant's long-running threshold in seconds (default 600). Read from the tenant
    /// config, never hard-coded in a client.
    pub long_running_after_s: i64,
    /// One item per live run.
    pub items: Vec<PresenceItemOut>,
}

/// Read the tenant's presence: one item per `queued`/`running`/`waiting_approval` run.
///
/// `working` is the lease-backed answer from [`store::run::presence_tx`]; the threshold comes
/// from `tenant.settings -> 'presence' -> 'long_running_after_s'` (default 600 s), and
/// `long_running` is computed here so no client re-implements the rule.
#[crate::action(
    name = "presence.list",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn presence_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: PresenceListIn,
) -> Result<PresenceListOut, ActionError> {
    let long_running_after_s = store::run::presence_long_running_secs_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "presence.list: read the tenant's long-running threshold");
            ActionError::internal()
        })?;
    let rows = store::run::presence_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "presence.list: read the tenant's live runs");
            ActionError::internal()
        })?;

    let now = Utc::now();
    Ok(PresenceListOut {
        long_running_after_s,
        items: rows
            .into_iter()
            .map(|row| PresenceItemOut {
                run_id: row.run_id.to_string(),
                card_id: row.card_id.map(|id| id.to_string()),
                job_binding_id: row.job_binding_id.map(|id| id.to_string()),
                agent: row.agent,
                executor_kind: row.executor_kind,
                started_at: row.started_at,
                status: row.status,
                lease_until: row.lease_until,
                working: row.working,
                long_running: row
                    .started_at
                    .is_some_and(|started| (now - started).num_seconds() > long_running_after_s),
            })
            .collect(),
    })
}

/// The status a run transition event reports, when presence follows it.
///
/// The event is the transition's own name (`run.created` is the queued row), so the pointer
/// never re-reads a status that could have moved again; only `working` is read live.
fn status_of_run_event(event_type: &str) -> Option<&'static str> {
    match event_type {
        "run.created" => Some("queued"),
        "run.started" => Some("running"),
        // conveyor#1453 P1: a gated step parks its run at `waiting_approval`; the gate-open
        // transition emits this pointer even though the step itself stays queued.
        "run.waiting_approval" => Some("waiting_approval"),
        "run.succeeded" => Some("succeeded"),
        "run.failed" => Some("failed"),
        "run.cancelled" => Some("cancelled"),
        _ => None,
    }
}

/// Append the `presence.changed` pointer for a run transition, in the caller's transaction.
///
/// Called once immediately after the run's own `run:<id>` event, by every emitter
/// (`control::runs`, the process-step loop and the approval-rejection path). A non-transition
/// event (`run_step.changed`) is a no-op. The row lands on `presence:<tenant>` and carries the
/// pointer the design fixes — `{run_id, status, working}` — never the whole projection:
/// `working` is read in this same transaction through the lease rule `presence.list` uses, so
/// the stream and the read cannot disagree.
pub(crate) async fn publish_from_event_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    event_type: &str,
) -> Result<(), ActionError> {
    let Some(status) = status_of_run_event(event_type) else {
        return Ok(());
    };
    let working = store::run::run_working_tx(&mut *conn, tenant, run_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, run = %run_id, "presence: read the driving lease");
            ActionError::internal()
        })?;
    store::outbox::append_occurrence(
        &mut *conn,
        tenant,
        &store::NewEvent {
            topic: presence_topic(tenant),
            event_type: "presence.changed".to_owned(),
            aggregate_type: "run".to_owned(),
            aggregate_id: run_id,
            payload: serde_json::json!({
                "run_id": run_id,
                "status": status,
                "working": working,
            }),
            correlation_id: None,
            causation_id: None,
        },
    )
    .await
    .map(|_| ())
    .map_err(|error| {
        tracing::error!(%error, run = %run_id, "presence: append the stream pointer");
        ActionError::internal()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_run_transitions_publish_a_pointer() {
        for event_type in [
            "run.created",
            "run.started",
            "run.waiting_approval",
            "run.succeeded",
            "run.failed",
            "run.cancelled",
        ] {
            assert!(
                status_of_run_event(event_type).is_some(),
                "{event_type} must move presence"
            );
        }
        assert_eq!(status_of_run_event("run_step.changed"), None);
        assert_eq!(status_of_run_event("approval.requested"), None);
    }

    #[test]
    fn the_topic_is_the_tenant_uuid() {
        let tenant = TenantId::from_uuid(Uuid::now_v7()).expect("non-nil tenant");
        assert_eq!(
            presence_topic(tenant),
            format!("presence:{}", tenant.as_uuid())
        );
    }
}
