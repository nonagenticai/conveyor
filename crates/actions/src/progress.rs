#![forbid(unsafe_code)]
//! conveyor#2359 P9 — a long tool call reports bounded progress.
//!
//! A destination that streams `data: {"progress": …}` frames beside its completion chunks has no
//! place to put them: the assembled completion is the only answer. This module keeps a bounded,
//! best-effort, **in-process** sink keyed `(tenant, request_id)`, registered by the broker before
//! it awaits the call's timeout. The metered stream records each progress frame into the sink, and
//! when the call ends the sink is drained into at most [`MAX_PROGRESS_EVENTS`] ordered
//! `tool.progress` events on the run's own topic through the existing outbox — the same state of
//! record every other event uses.
//!
//! **What is deliberately unchanged.** The 202/resume body, the completion assembly and event
//! atomicity are untouched: progress is a side channel, so a missing frame never changes a call's
//! answer or its ledger row.
//!
//! **Multi-replica loss is accepted.** The map lives in the process that dispatched the call. A
//! resumed call (or the same call re-dispatched on another replica) starts a fresh sink, and a
//! replica that dies with frames still buffered loses them. That is the price of a side channel;
//! the authoritative state (the tool_call row, the run) is unaffected.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

/// The most progress events one call may leave on its run topic.
pub const MAX_PROGRESS_EVENTS: usize = 20;

/// The event type a bounded progress frame emits.
pub const TOOL_PROGRESS: &str = "tool.progress";

/// The key that ties one call's frames to the sink the broker registered.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProgressKey {
    tenant: TenantId,
    request_id: String,
}

fn sinks() -> &'static Mutex<HashMap<ProgressKey, Vec<Value>>> {
    static SINKS: OnceLock<Mutex<HashMap<ProgressKey, Vec<Value>>>> = OnceLock::new();
    SINKS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register a sink for this call, before the broker awaits its timeout.
///
/// A call without a request id cannot be keyed, so it reports no progress — the side channel is
/// best-effort by design.
pub fn register(tenant: TenantId, request_id: Option<&str>) -> Option<ProgressKey> {
    let key = ProgressKey {
        tenant,
        request_id: request_id?.to_owned(),
    };
    if let Ok(mut map) = sinks().lock() {
        map.entry(key.clone()).or_default();
    }
    Some(key)
}

/// The key for a call the broker registered, when there is one.
///
/// The metered stream calls this on the dispatching side: a direct `inference.chat` call (no
/// broker) has no sink and therefore records nothing.
pub fn lookup(tenant: TenantId, request_id: Option<&str>) -> Option<ProgressKey> {
    let key = ProgressKey {
        tenant,
        request_id: request_id?.to_owned(),
    };
    if let Ok(map) = sinks().lock()
        && map.contains_key(&key)
    {
        return Some(key);
    }
    None
}

/// Record one progress frame, keeping the sink bounded and ordered.
pub fn record(key: &ProgressKey, progress: Value) {
    if let Ok(mut map) = sinks().lock()
        && let Some(events) = map.get_mut(key)
        && events.len() < MAX_PROGRESS_EVENTS
    {
        events.push(progress);
    }
}

/// Drop a call's sink; a late frame from the detached stream is then a no-op.
pub fn release(key: Option<&ProgressKey>) {
    if let (Some(key), Ok(mut map)) = (key, sinks().lock()) {
        map.remove(key);
    }
}

/// Drain the sink into at most [`MAX_PROGRESS_EVENTS`] ordered events on the run's topic.
///
/// Best effort: a failed write is logged and never changes the call's outcome. The drain takes
/// the buffered frames (so a second writer cannot duplicate them) and appends them in arrival
/// order in one tenant-scoped transaction.
pub async fn write_progress_events(
    pool: &PgPool,
    key: Option<&ProgressKey>,
    run_id: Uuid,
    tool: &str,
) {
    let Some(key) = key else {
        return;
    };
    let events = match sinks().lock() {
        Ok(mut map) => map.get_mut(key).map(std::mem::take).unwrap_or_default(),
        Err(_) => return,
    };
    if events.is_empty() {
        return;
    }
    let mut tx = match store::begin_scoped(pool, key.tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::error!(%error, run = %run_id, "progress: scope the event write");
            return;
        }
    };
    for (sequence, progress) in events.into_iter().enumerate() {
        let event = store::NewEvent {
            topic: format!("run:{run_id}"),
            event_type: TOOL_PROGRESS.to_owned(),
            aggregate_type: "run".to_owned(),
            aggregate_id: run_id,
            payload: serde_json::json!({
                "tool": tool,
                "sequence": sequence,
                "progress": progress,
            }),
            correlation_id: None,
            causation_id: None,
        };
        if let Err(error) = store::outbox::append_occurrence(&mut tx, key.tenant, &event).await {
            tracing::error!(%error, run = %run_id, "progress: append the event");
            return;
        }
    }
    if let Err(error) = tx.commit().await {
        tracing::error!(%error, run = %run_id, "progress: commit the events");
    }
}

/// `tools.progress`'s input: the run whose progress to read.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ToolProgressIn {
    /// The run the call belonged to.
    pub run_id: Uuid,
}

/// One bounded progress event.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ProgressEventOut {
    /// The outbox sequence number (the total order of the run's events).
    pub seq: i64,
    /// The frame's payload: `{tool, sequence, progress}`.
    pub payload: Value,
    /// When the event was written.
    pub created_at: DateTime<Utc>,
}

/// The progress a run's long calls reported.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ToolProgressOut {
    /// The run the events belong to.
    pub run_id: Uuid,
    /// At most [`MAX_PROGRESS_EVENTS`] events, oldest first.
    pub events: Vec<ProgressEventOut>,
}

/// `tools.progress` — read the bounded progress a run's long tool calls reported (§11.3, P9).
///
/// The events live on the run's own topic, so the same rows are visible through `events.list`
/// and the MCP task's `_meta.events`; this read is the typed, run-scoped projection of them.
#[crate::action(
    name = "tools.progress",
    version = 1,
    kind = "internal",
    scopes = ["tools:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_progress(
    tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ToolProgressIn,
) -> Result<ToolProgressOut, ActionError> {
    let topic = format!("run:{}", input.run_id);
    let rows = store::actions::events_list(
        &mut *tx,
        Some(std::slice::from_ref(&topic)),
        None,
        i64::try_from(MAX_PROGRESS_EVENTS).unwrap_or(20),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "tools.progress: read the run's events");
        ActionError::internal()
    })?;
    // The topic holds every run event; this read is only the progress side channel. Reading the
    // newest first (the store's order) is reversed so the caller gets oldest-first, the arrival
    // order the frames were recorded in.
    let mut events: Vec<ProgressEventOut> = rows
        .into_iter()
        .filter(|row| row.event_type == TOOL_PROGRESS)
        .map(|row| ProgressEventOut {
            seq: row.seq,
            payload: row.payload,
            created_at: row.created_at,
        })
        .collect();
    events.reverse();
    Ok(ToolProgressOut {
        run_id: input.run_id,
        events,
    })
}
