#![forbid(unsafe_code)]
//! `erp.delivery_*` — milestone and deliverable acceptances tied optionally to the existing
//! `project_deliverable` register.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::erp::{ErpDeliveryPatch, ErpDeliveryRow, NewErpDelivery};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{ErpIdIn, audit_erp, expected_version, extra_or_empty, store_error};
use crate::control::etag_of;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// One delivery row as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeliveryOut {
    /// Row id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Optional programme.
    pub programme_id: Option<String>,
    /// Optional project.
    pub project_id: Option<String>,
    /// Optional existing project deliverable.
    pub project_deliverable_id: Option<String>,
    /// `pending | accepted | rejected | problem`.
    pub status: String,
    /// Accepted timestamp.
    pub accepted_at: Option<DateTime<Utc>>,
    /// Acceptance notes.
    pub notes: String,
    /// Extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

impl From<&ErpDeliveryRow> for DeliveryOut {
    fn from(row: &ErpDeliveryRow) -> Self {
        Self {
            id: row.id.to_string(),
            title: row.title.clone(),
            programme_id: row.programme_id.map(|id| id.to_string()),
            project_id: row.project_id.map(|id| id.to_string()),
            project_deliverable_id: row.project_deliverable_id.map(|id| id.to_string()),
            status: row.status.clone(),
            accepted_at: row.accepted_at,
            notes: row.notes.clone(),
            extra: row.extra.clone(),
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// `erp.delivery_list`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeliveryListIn {
    /// Optional programme filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// Optional project filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Optional status filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The list answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeliveryListOut {
    /// The tenant's deliveries.
    pub items: Vec<DeliveryOut>,
}

/// `erp.delivery_create`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeliveryCreateIn {
    /// Title.
    pub title: String,
    /// Optional programme link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// Optional project link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Optional existing project deliverable link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_deliverable_id: Option<Uuid>,
    /// Optional notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// `erp.delivery_update`'s input; absent fields keep their stored value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeliveryUpdateIn {
    /// The delivery.
    pub id: Uuid,
    /// New title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New programme link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// New project link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// New project deliverable link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_deliverable_id: Option<Uuid>,
    /// New notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// New extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// `erp.delivery_accept|reject|problem`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeliveryTransitionIn {
    /// The delivery.
    pub id: Uuid,
    /// Notes recorded with the decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// List the tenant's deliveries.
#[crate::action(
    name = "erp.delivery_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_delivery_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliveryListIn,
) -> Result<DeliveryListOut, ActionError> {
    let rows = store::erp::list_deliveries_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.project_id,
        input.status.as_deref(),
    )
    .await
    .map_err(store_error)?;
    Ok(DeliveryListOut {
        items: rows.iter().map(DeliveryOut::from).collect(),
    })
}

/// Read one delivery.
#[crate::action(
    name = "erp.delivery_get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_delivery_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<DeliveryOut, ActionError> {
    let row = store::erp::get_delivery_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such delivery"))?;
    Ok(DeliveryOut::from(&row))
}

/// Create one pending delivery acceptance.
#[crate::action(
    name = "erp.delivery_create",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_delivery_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliveryCreateIn,
) -> Result<HandlerOutput<DeliveryOut>, ActionError> {
    let row = store::erp::create_delivery_tx(
        &mut *tx,
        ctx.tenant,
        &NewErpDelivery {
            title: input.title,
            programme_id: input.programme_id,
            project_id: input.project_id,
            project_deliverable_id: input.project_deliverable_id,
            notes: input.notes,
            extra: extra_or_empty(input.extra),
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_delivery", row.id).await?;
    Ok(HandlerOutput::created(DeliveryOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Update one delivery; only a pending delivery may be modified.
#[crate::action(
    name = "erp.delivery_update",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn erp_delivery_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliveryUpdateIn,
) -> Result<HandlerOutput<DeliveryOut>, ActionError> {
    let current = store::erp::get_delivery_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such delivery"))?;
    let expected = expected_version(&ctx, input.id, current.version)?;
    let row = store::erp::update_delivery_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        expected,
        &ErpDeliveryPatch {
            title: input.title,
            programme_id: input.programme_id,
            project_id: input.project_id,
            project_deliverable_id: input.project_deliverable_id,
            notes: input.notes,
            extra: input.extra,
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_delivery", row.id).await?;
    Ok(HandlerOutput::ok(DeliveryOut::from(&row)).with_etag(etag_of(row.version)))
}

async fn delivery_transition(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: DeliveryTransitionIn,
    target: &str,
) -> Result<HandlerOutput<DeliveryOut>, ActionError> {
    let current = store::erp::get_delivery_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such delivery"))?;
    let row = store::erp::transition_delivery_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        target,
        input.notes.as_deref(),
        current.version,
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, ctx, "erp_delivery", row.id).await?;
    Ok(HandlerOutput::ok(DeliveryOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Accept a pending delivery.
#[crate::action(
    name = "erp.delivery_accept",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_delivery_accept(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliveryTransitionIn,
) -> Result<HandlerOutput<DeliveryOut>, ActionError> {
    delivery_transition(tx, &ctx, input, "accepted").await
}

/// Reject a pending delivery (terminal).
#[crate::action(
    name = "erp.delivery_reject",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_delivery_reject(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliveryTransitionIn,
) -> Result<HandlerOutput<DeliveryOut>, ActionError> {
    delivery_transition(tx, &ctx, input, "rejected").await
}

/// Mark a pending delivery a problem (terminal).
#[crate::action(
    name = "erp.delivery_problem",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_delivery_problem(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliveryTransitionIn,
) -> Result<HandlerOutput<DeliveryOut>, ActionError> {
    delivery_transition(tx, &ctx, input, "problem").await
}
