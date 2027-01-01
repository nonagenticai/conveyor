#![forbid(unsafe_code)]
//! `erp.commitment_*` — purchase orders and commitments against a contract.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::erp::{ErpCommitmentPatch, ErpCommitmentRow, NewErpCommitment};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{ErpIdIn, audit_erp, expected_version, extra_or_empty, lines_or_empty, store_error};
use crate::control::etag_of;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// One commitment row as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CommitmentOut {
    /// Row id.
    pub id: String,
    /// Parent contract.
    pub contract_id: String,
    /// Title.
    pub title: String,
    /// Optional programme.
    pub programme_id: Option<String>,
    /// Optional project.
    pub project_id: Option<String>,
    /// Optional WBS node.
    pub wbs_node_id: Option<String>,
    /// Structured lines.
    pub lines: Value,
    /// Total in minor units.
    pub total_amount_minor: i64,
    /// Three-letter currency.
    pub currency: String,
    /// `open | cancelled | paid | closed`.
    pub status: String,
    /// Extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

impl From<&ErpCommitmentRow> for CommitmentOut {
    fn from(row: &ErpCommitmentRow) -> Self {
        Self {
            id: row.id.to_string(),
            contract_id: row.contract_id.to_string(),
            title: row.title.clone(),
            programme_id: row.programme_id.map(|id| id.to_string()),
            project_id: row.project_id.map(|id| id.to_string()),
            wbs_node_id: row.wbs_node_id.map(|id| id.to_string()),
            lines: row.lines.clone(),
            total_amount_minor: row.total_amount_minor,
            currency: row.currency.clone(),
            status: row.status.clone(),
            extra: row.extra.clone(),
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// `erp.commitment_list`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CommitmentListIn {
    /// Optional contract filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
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
pub struct CommitmentListOut {
    /// The tenant's commitments.
    pub items: Vec<CommitmentOut>,
}

/// `erp.commitment_create`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CommitmentCreateIn {
    /// The parent contract.
    pub contract_id: Uuid,
    /// Title.
    pub title: String,
    /// Optional programme link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// Optional project link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Optional WBS node link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wbs_node_id: Option<Uuid>,
    /// Structured lines (default `[]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Value>,
    /// Total in minor units.
    pub total_amount_minor: i64,
    /// Three-letter currency (default `EUR`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// `erp.commitment_update`'s input; absent fields keep their stored value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CommitmentUpdateIn {
    /// The commitment.
    pub id: Uuid,
    /// New contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    /// New title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New programme link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// New project link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// New WBS node link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wbs_node_id: Option<Uuid>,
    /// New lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Value>,
    /// New total.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_amount_minor: Option<i64>,
    /// New currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// New extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// List the tenant's commitments.
#[crate::action(
    name = "erp.commitment_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_commitment_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CommitmentListIn,
) -> Result<CommitmentListOut, ActionError> {
    let rows = store::erp::list_commitments_tx(
        &mut *tx,
        ctx.tenant,
        input.contract_id,
        input.programme_id,
        input.project_id,
        input.status.as_deref(),
    )
    .await
    .map_err(store_error)?;
    Ok(CommitmentListOut {
        items: rows.iter().map(CommitmentOut::from).collect(),
    })
}

/// Read one commitment.
#[crate::action(
    name = "erp.commitment_get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_commitment_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<CommitmentOut, ActionError> {
    let row = store::erp::get_commitment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such commitment"))?;
    Ok(CommitmentOut::from(&row))
}

/// Create one commitment.
#[crate::action(
    name = "erp.commitment_create",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_commitment_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CommitmentCreateIn,
) -> Result<HandlerOutput<CommitmentOut>, ActionError> {
    let row = store::erp::create_commitment_tx(
        &mut *tx,
        ctx.tenant,
        &NewErpCommitment {
            contract_id: input.contract_id,
            title: input.title,
            programme_id: input.programme_id,
            project_id: input.project_id,
            wbs_node_id: input.wbs_node_id,
            lines: lines_or_empty(input.lines),
            total_amount_minor: input.total_amount_minor,
            currency: input.currency,
            extra: extra_or_empty(input.extra),
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_commitment", row.id).await?;
    Ok(HandlerOutput::created(CommitmentOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Update one commitment; only an open commitment may be modified.
#[crate::action(
    name = "erp.commitment_update",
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
async fn erp_commitment_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CommitmentUpdateIn,
) -> Result<HandlerOutput<CommitmentOut>, ActionError> {
    let current = store::erp::get_commitment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such commitment"))?;
    let expected = expected_version(&ctx, input.id, current.version)?;
    let row = store::erp::update_commitment_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        expected,
        &ErpCommitmentPatch {
            contract_id: input.contract_id,
            title: input.title,
            programme_id: input.programme_id,
            project_id: input.project_id,
            wbs_node_id: input.wbs_node_id,
            lines: input.lines,
            total_amount_minor: input.total_amount_minor,
            currency: input.currency,
            extra: input.extra,
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_commitment", row.id).await?;
    Ok(HandlerOutput::ok(CommitmentOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Cancel an open commitment (terminal).
#[crate::action(
    name = "erp.commitment_cancel",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_commitment_cancel(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<CommitmentOut>, ActionError> {
    let current = store::erp::get_commitment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such commitment"))?;
    let row = store::erp::cancel_commitment_tx(&mut *tx, ctx.tenant, input.id, current.version)
        .await
        .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_commitment", row.id).await?;
    Ok(HandlerOutput::ok(CommitmentOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Settle an open commitment to `paid` (terminal).
#[crate::action(
    name = "erp.commitment_settle",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_commitment_settle(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<CommitmentOut>, ActionError> {
    let current = store::erp::get_commitment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such commitment"))?;
    let row = store::erp::settle_commitment_tx(&mut *tx, ctx.tenant, input.id, current.version)
        .await
        .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_commitment", row.id).await?;
    Ok(HandlerOutput::ok(CommitmentOut::from(&row)).with_etag(etag_of(row.version)))
}
