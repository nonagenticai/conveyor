#![forbid(unsafe_code)]
//! `tenant_services.slot_sync_list` and `tenant_services.slot_sync_replay` — operator recovery
//! for the provider-slot sync outbox (conveyor#3772).
//!
//! A failed `slot_sync_outbox` row is terminal for the drainer: `next_pending_tx` selects only
//! `status = 'pending'`, so a transient strata outage leaves the row failed until an operator
//! explicitly replays it. Both actions carry the same authority as `service_endpoint.set`
//! (`kind = "internal"`, scope `tenants:write`: Admin and KataExecutor hold it; Member and
//! Viewer are refused).
//!
//! `tenant_services.slot_sync_list` returns a tenant-scoped, bounded, keyset-paginated page with
//! an optional `status` and `service` filter and per-status counts over the full filtered set.
//! `tenant_services.slot_sync_replay` moves one failed row back to `pending` (folding it into an
//! existing pending row for the same service instead of racing the unique pending index), marks
//! `replayed_at` / `replayed_by`, appends to the attempt/replay history through the store, and
//! writes one `slot_sync_outbox.replayed` event carrying the row id, service, attempts and the
//! sanitised `last_error` — never a secret.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::slot_sync;
use crate::invoke::{ActionError, HandlerCtx};
use crate::service_endpoint::field_error;

/// `tenant_services.slot_sync_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SlotSyncListIn {
    /// Optional status filter (`pending | succeeded | failed | folded`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Optional slot-synced service filter (`embedding`, `reranker`, `llm_medium`, `ocr`, `vlm`,
    /// `asr`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// Opaque cursor from the previous page; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size (default and maximum 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One outbox row as the list and replay actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SlotSyncOutboxView {
    /// Row id.
    pub id: Uuid,
    /// The slot-synced service key.
    pub service: String,
    /// `pending | succeeded | failed | folded`.
    pub status: String,
    /// How many pushes have been attempted.
    pub attempts: i32,
    /// The last push failure (sanitised, never a secret).
    pub last_error: Option<String>,
    /// The reason a skipped push completed without calling strata.
    pub skip_reason: Option<String>,
    /// When the row was enqueued.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
    /// When the row was last explicitly replayed.
    pub replayed_at: Option<DateTime<Utc>>,
    /// The actor who last replayed the row.
    pub replayed_by: Option<Uuid>,
    /// For a folded source row: the pending row it folded into.
    pub folded_into: Option<Uuid>,
}

impl From<store::slot_sync::SlotSyncOutboxRow> for SlotSyncOutboxView {
    fn from(row: store::slot_sync::SlotSyncOutboxRow) -> Self {
        Self {
            id: row.id,
            service: row.service,
            status: row.status,
            attempts: row.attempts,
            last_error: row
                .last_error
                .as_deref()
                .map(slot_sync::sanitize_error_text),
            skip_reason: row.skip_reason,
            created_at: row.created_at,
            updated_at: row.updated_at,
            replayed_at: row.replayed_at,
            replayed_by: row.replayed_by,
            folded_into: row.folded_into,
        }
    }
}

/// Per-status counts over the full service-filtered tenant set, ignoring the page bound.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SlotSyncCountsOut {
    /// Rows waiting for the drainer.
    pub pending: i64,
    /// Rows that completed successfully.
    pub succeeded: i64,
    /// Rows whose last push failed.
    pub failed: i64,
    /// Failed rows folded into an existing pending row.
    pub folded: i64,
    /// The sum of every status.
    pub total: i64,
}

/// `tenant_services.slot_sync_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SlotSyncListOut {
    /// The matching rows on this page, newest first.
    pub rows: Vec<SlotSyncOutboxView>,
    /// Per-status counts over the full service-filtered set.
    pub counts: SlotSyncCountsOut,
    /// The cursor to pass for the next page, when `truncated`.
    pub next_cursor: Option<String>,
    /// Whether more matching rows exist beyond this page.
    pub truncated: bool,
    /// The effective page size (never above the 200-row bound).
    pub limit: i64,
}

/// `tenant_services.slot_sync_replay` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SlotSyncReplayIn {
    /// The outbox row id to replay (mutually optional with `service`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    /// The service whose single failed row to replay (refused when ambiguous).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
}

/// `tenant_services.slot_sync_replay` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SlotSyncReplayOut {
    /// The resulting row: pending after a replay; the unchanged pending row for an idempotent
    /// call; or the folded source row on a fold.
    pub row: SlotSyncOutboxView,
    /// The failed source row id.
    pub source_id: Uuid,
    /// The pending target row id on a fold.
    pub target_id: Option<Uuid>,
    /// True when this call folded the failed row into an existing pending row.
    pub folded: bool,
    /// True when the selector resolved to an already-pending row and nothing changed.
    pub already_pending: bool,
    /// True when the row transitioned (`failed -> pending` or a fold).
    pub replayed: bool,
    /// The replay epoch recorded for a transition.
    pub replay_epoch: Option<i32>,
}

fn slot_service(raw: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    if slot_sync::mapping(trimmed).is_some() {
        Ok(trimmed.to_owned())
    } else {
        Err(field_error(
            "unknown_service",
            "service",
            format!(
                "{raw:?} is not a slot-synced service; the services are [{}]",
                slot_sync::SOURCE_SERVICES.join(", ")
            ),
        ))
    }
}

/// List the tenant's slot-sync outbox rows (bounded, keyset paginated, per-status counts).
#[crate::action(
    name = "tenant_services.slot_sync_list",
    version = 1,
    kind = "internal",
    scopes = ["tenants:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn slot_sync_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SlotSyncListIn,
) -> Result<SlotSyncListOut, ActionError> {
    let status = match input
        .status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        None => None,
        Some(value) if matches!(value, "pending" | "succeeded" | "failed" | "folded") => {
            Some(value.to_owned())
        }
        Some(other) => {
            return Err(field_error(
                "invalid_status",
                "status",
                format!("{other:?} is not one of pending, succeeded, failed, folded"),
            ));
        }
    };
    let service = match input
        .service
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        None => None,
        Some(raw) => Some(slot_service(raw)?),
    };
    let cursor = match input
        .cursor
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            field_error(
                "invalid_cursor",
                "cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let limit = input
        .limit
        .map_or(store::slot_sync::SLOT_SYNC_LIST_LIMIT, |requested| {
            i64::from(requested).clamp(1, store::slot_sync::SLOT_SYNC_LIST_LIMIT)
        });
    let page = store::slot_sync::list_rows_tx(
        &mut *tx,
        ctx.tenant,
        status.as_deref(),
        service.as_deref(),
        cursor,
        limit,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ctx.action, "list the slot sync outbox");
        ActionError::internal()
    })?;
    Ok(SlotSyncListOut {
        rows: page
            .rows
            .into_iter()
            .map(SlotSyncOutboxView::from)
            .collect(),
        counts: SlotSyncCountsOut {
            pending: page.counts.pending,
            succeeded: page.counts.succeeded,
            failed: page.counts.failed,
            folded: page.counts.folded,
            total: page.counts.total,
        },
        next_cursor: page
            .next_cursor
            .map(|(at, id)| store::actions::encode_time_cursor(at, id)),
        truncated: page.truncated,
        limit,
    })
}

/// Explicitly replay a failed slot-sync outbox row back to pending.
#[crate::action(
    name = "tenant_services.slot_sync_replay",
    version = 1,
    kind = "internal",
    scopes = ["tenants:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn slot_sync_replay(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SlotSyncReplayIn,
) -> Result<SlotSyncReplayOut, ActionError> {
    let service = match input
        .service
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        None => None,
        Some(raw) => Some(slot_service(raw)?),
    };
    if input.id.is_none() && service.is_none() {
        return Err(field_error(
            "missing_required_field",
            "id",
            "one of id or service is required",
        ));
    }
    let result = store::slot_sync::replay_failed_tx(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        input.id,
        service.as_deref(),
    )
    .await
    .map_err(|error| match error {
        store::slot_sync::ReplayError::NotFound => ActionError::new(
            404,
            "slot_sync_row_not_found",
            "no slot_sync_outbox row in this tenant matches the request",
        ),
        store::slot_sync::ReplayError::NotReplayable { status } => ActionError::new(
            409,
            "not_replayable",
            format!("the slot_sync_outbox row is {status}; only a failed row can be replayed"),
        ),
        store::slot_sync::ReplayError::Ambiguous { service, count } => ActionError::new(
            409,
            "ambiguous_failed_rows",
            format!("service {service:?} has {count} failed rows; pass the row id"),
        ),
        store::slot_sync::ReplayError::Database(error) => {
            tracing::error!(%error, action = ctx.action, "replay the slot sync outbox row");
            ActionError::internal()
        }
    })?;
    if result.replay_epoch.is_some() {
        // One audit event per transition: the source id, service, attempts and the sanitised
        // last_error (never a secret), plus the fold target when the replay folded.
        let sanitized_error = result
            .last_error
            .as_deref()
            .map(slot_sync::sanitize_error_text);
        let service = result.row.service.clone();
        let payload = json!({
            "row_id": result.source_id,
            "service": service,
            "attempts": result.attempts,
            "last_error": sanitized_error,
            "replayed_by": ctx.actor_id,
            "folded": result.folded,
            "folded_into": result.target_id,
            "target_id": result.target_id,
            "replay_epoch": result.replay_epoch,
        });
        let event = store::NewEvent {
            topic: format!("slot_sync_outbox:{}", ctx.tenant),
            event_type: "slot_sync_outbox.replayed".to_owned(),
            aggregate_type: "slot_sync_outbox".to_owned(),
            aggregate_id: result.source_id,
            payload,
            correlation_id: None,
            causation_id: None,
        };
        store::outbox::append_occurrence(&mut *tx, ctx.tenant, &event)
            .await
            .map_err(|error| {
                tracing::error!(%error, action = ctx.action, "append slot sync replay event");
                ActionError::internal()
            })?;
    }
    let replayed = result.replay_epoch.is_some();
    Ok(SlotSyncReplayOut {
        row: SlotSyncOutboxView::from(result.row),
        source_id: result.source_id,
        target_id: result.target_id,
        folded: result.folded,
        already_pending: result.already_pending,
        replayed,
        replay_epoch: result.replay_epoch,
    })
}
