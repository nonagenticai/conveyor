#![forbid(unsafe_code)]
//! `erp.payment_*` — payments and refunds.
//!
//! `erp.payment_create`, `erp.payment_capture` and `erp.payment_refund` move money, so they
//! declare `effect = "spend"`: each handler requires an approved approval naming the action and
//! its target (`require_approval_tx`) and a declared spend budget on the run named in `run_id`
//! (D45, `require_spend_budget`) before any row is written. A refund is bounded by the captured
//! payment it reverses and starts as a `pending` row whose `refund_of` names the original.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::erp::{ErpPaymentPatch, ErpPaymentRow, NewErpPayment};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    ErpIdIn, audit_erp, expected_version, extra_or_empty, require_spend_budget, store_error,
};
use crate::control::{approvals::require_approval_tx, etag_of};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// One payment row as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PaymentOut {
    /// Row id.
    pub id: String,
    /// `payable | receivable`.
    pub direction: String,
    /// Amount in minor units.
    pub amount_minor: i64,
    /// Three-letter currency.
    pub currency: String,
    /// `pending | captured | failed | cancelled`.
    pub status: String,
    /// The captured payment a refund reverses.
    pub refund_of: Option<String>,
    /// Paid timestamp.
    pub paid_at: Option<DateTime<Utc>>,
    /// Payment method.
    pub method: Option<String>,
    /// Payment reference.
    pub reference: Option<String>,
    /// Optional contract.
    pub contract_id: Option<String>,
    /// Optional commitment.
    pub commitment_id: Option<String>,
    /// Optional invoice.
    pub invoice_id: Option<String>,
    /// Extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

impl From<&ErpPaymentRow> for PaymentOut {
    fn from(row: &ErpPaymentRow) -> Self {
        Self {
            id: row.id.to_string(),
            direction: row.direction.clone(),
            amount_minor: row.amount_minor,
            currency: row.currency.clone(),
            status: row.status.clone(),
            refund_of: row.refund_of.map(|id| id.to_string()),
            paid_at: row.paid_at,
            method: row.method.clone(),
            reference: row.reference.clone(),
            contract_id: row.contract_id.map(|id| id.to_string()),
            commitment_id: row.commitment_id.map(|id| id.to_string()),
            invoice_id: row.invoice_id.map(|id| id.to_string()),
            extra: row.extra.clone(),
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// `erp.payment_list`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentListIn {
    /// Optional direction filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Optional status filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Optional filter on the payment a refund reverses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refund_of: Option<Uuid>,
}

/// The list answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PaymentListOut {
    /// The tenant's payments.
    pub items: Vec<PaymentOut>,
}

/// `erp.payment_create`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentCreateIn {
    /// `payable | receivable`.
    pub direction: String,
    /// Amount in minor units (positive).
    pub amount_minor: i64,
    /// Three-letter currency (default `EUR`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Optional payment method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Optional payment reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Optional contract link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    /// Optional commitment link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commitment_id: Option<Uuid>,
    /// Optional invoice link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<Uuid>,
    /// The run whose declared spend budget authorises this spend action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// Extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// `erp.payment_update`'s input; absent fields keep their stored value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentUpdateIn {
    /// The payment.
    pub id: Uuid,
    /// New method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// New reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// New extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// `erp.payment_capture`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentCaptureIn {
    /// The pending payment.
    pub id: Uuid,
    /// The run whose declared spend budget authorises this spend action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
}

/// `erp.payment_refund`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentRefundIn {
    /// The captured payment being refunded.
    pub payment_id: Uuid,
    /// The refund amount in minor units; must not exceed the captured amount.
    pub amount_minor: i64,
    /// Three-letter currency; must match the captured payment when given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Optional refund method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Optional refund reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// The run whose declared spend budget authorises this spend action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// Extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// List the tenant's payments.
#[crate::action(
    name = "erp.payment_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_payment_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PaymentListIn,
) -> Result<PaymentListOut, ActionError> {
    let rows = store::erp::list_payments_tx(
        &mut *tx,
        ctx.tenant,
        input.direction.as_deref(),
        input.status.as_deref(),
        input.refund_of,
    )
    .await
    .map_err(store_error)?;
    Ok(PaymentListOut {
        items: rows.iter().map(PaymentOut::from).collect(),
    })
}

/// Read one payment.
#[crate::action(
    name = "erp.payment_get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_payment_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<PaymentOut, ActionError> {
    let row = store::erp::get_payment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such payment"))?;
    Ok(PaymentOut::from(&row))
}

/// Create one pending payment (spend: approval + declared run budget required).
#[crate::action(
    name = "erp.payment_create",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_payment_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PaymentCreateIn,
) -> Result<HandlerOutput<PaymentOut>, ActionError> {
    require_approval_tx(&mut *tx, &ctx, ctx.action, "erp_payment", ctx.approval_id).await?;
    require_spend_budget(&mut *tx, &ctx, input.run_id).await?;
    let row = store::erp::create_payment_tx(
        &mut *tx,
        ctx.tenant,
        &NewErpPayment {
            direction: input.direction,
            amount_minor: input.amount_minor,
            currency: input.currency,
            method: input.method,
            reference: input.reference,
            contract_id: input.contract_id,
            commitment_id: input.commitment_id,
            invoice_id: input.invoice_id,
            extra: extra_or_empty(input.extra),
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_payment", row.id).await?;
    Ok(HandlerOutput::created(PaymentOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Update one pending payment's non-amount fields.
#[crate::action(
    name = "erp.payment_update",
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
async fn erp_payment_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PaymentUpdateIn,
) -> Result<HandlerOutput<PaymentOut>, ActionError> {
    let current = store::erp::get_payment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such payment"))?;
    let expected = expected_version(&ctx, input.id, current.version)?;
    let row = store::erp::update_payment_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        expected,
        &ErpPaymentPatch {
            method: input.method,
            reference: input.reference,
            extra: input.extra,
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_payment", row.id).await?;
    Ok(HandlerOutput::ok(PaymentOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Capture a pending payment (spend: approval + declared run budget required).
#[crate::action(
    name = "erp.payment_capture",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_payment_capture(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PaymentCaptureIn,
) -> Result<HandlerOutput<PaymentOut>, ActionError> {
    let current = store::erp::get_payment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such payment"))?;
    let target = format!("erp_payment/{}", input.id);
    require_approval_tx(&mut *tx, &ctx, ctx.action, &target, ctx.approval_id).await?;
    require_spend_budget(&mut *tx, &ctx, input.run_id).await?;
    let row = store::erp::capture_payment_tx(&mut *tx, ctx.tenant, input.id, current.version)
        .await
        .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_payment", row.id).await?;
    Ok(HandlerOutput::ok(PaymentOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Cancel a pending payment.
#[crate::action(
    name = "erp.payment_cancel",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_payment_cancel(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<PaymentOut>, ActionError> {
    let current = store::erp::get_payment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such payment"))?;
    let row = store::erp::cancel_payment_tx(&mut *tx, ctx.tenant, input.id, current.version)
        .await
        .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_payment", row.id).await?;
    Ok(HandlerOutput::ok(PaymentOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Refund a captured payment (spend: approval + declared run budget required). The refund is
/// bounded by the captured amount and creates a pending row whose `refund_of` is the original.
#[crate::action(
    name = "erp.payment_refund",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_payment_refund(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PaymentRefundIn,
) -> Result<HandlerOutput<PaymentOut>, ActionError> {
    // Resolve the original payment first so the approval target names it, and so a missing or
    // foreign id is a 404 before the approval gate is consulted.
    let original = store::erp::get_payment_tx(&mut *tx, ctx.tenant, input.payment_id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such payment"))?;
    let target = format!("erp_payment/{}", original.id);
    require_approval_tx(&mut *tx, &ctx, ctx.action, &target, ctx.approval_id).await?;
    require_spend_budget(&mut *tx, &ctx, input.run_id).await?;
    let row = store::erp::refund_payment_tx(
        &mut *tx,
        ctx.tenant,
        input.payment_id,
        input.amount_minor,
        input.currency.as_deref(),
        input.method.as_deref(),
        input.reference.as_deref(),
        &extra_or_empty(input.extra),
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_payment", row.id).await?;
    Ok(HandlerOutput::created(PaymentOut::from(&row)).with_etag(etag_of(row.version)))
}
