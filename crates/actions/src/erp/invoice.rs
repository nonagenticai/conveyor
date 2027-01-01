#![forbid(unsafe_code)]
//! `erp.invoice_*` — payable and receivable invoices against contracts and commitments.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::erp::{ErpInvoicePatch, ErpInvoiceRow, NewErpInvoice};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{ErpIdIn, audit_erp, expected_version, extra_or_empty, store_error};
use crate::control::etag_of;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// One invoice row as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceOut {
    /// Row id.
    pub id: String,
    /// Optional contract.
    pub contract_id: Option<String>,
    /// Optional commitment.
    pub commitment_id: Option<String>,
    /// `payable | receivable`.
    pub direction: String,
    /// Amount in minor units.
    pub amount_minor: i64,
    /// Three-letter currency.
    pub currency: String,
    /// `draft | issued | paid | void`.
    pub status: String,
    /// Issued timestamp.
    pub issued_at: Option<DateTime<Utc>>,
    /// Due timestamp.
    pub due_at: Option<DateTime<Utc>>,
    /// Paid timestamp.
    pub paid_at: Option<DateTime<Utc>>,
    /// Extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
    /// The accepted sales contract acceptance this invoice was generated from, when bridged.
    pub sales_contract_acceptance_id: Option<String>,
}

impl From<&ErpInvoiceRow> for InvoiceOut {
    fn from(row: &ErpInvoiceRow) -> Self {
        Self {
            id: row.id.to_string(),
            contract_id: row.contract_id.map(|id| id.to_string()),
            commitment_id: row.commitment_id.map(|id| id.to_string()),
            direction: row.direction.clone(),
            amount_minor: row.amount_minor,
            currency: row.currency.clone(),
            status: row.status.clone(),
            issued_at: row.issued_at,
            due_at: row.due_at,
            paid_at: row.paid_at,
            extra: row.extra.clone(),
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
            sales_contract_acceptance_id: row.sales_contract_acceptance_id.map(|id| id.to_string()),
        }
    }
}

/// `erp.invoice_list`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InvoiceListIn {
    /// Optional contract filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    /// Optional commitment filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commitment_id: Option<Uuid>,
    /// Optional direction filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Optional status filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The list answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceListOut {
    /// The tenant's invoices.
    pub items: Vec<InvoiceOut>,
}

/// `erp.invoice_create`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InvoiceCreateIn {
    /// Optional contract link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    /// Optional commitment link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commitment_id: Option<Uuid>,
    /// `payable | receivable`.
    pub direction: String,
    /// Amount in minor units (positive).
    pub amount_minor: i64,
    /// Three-letter currency (default `EUR`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Issued timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<DateTime<Utc>>,
    /// Due timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_at: Option<DateTime<Utc>>,
    /// Extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// `erp.invoice_from_acceptance`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InvoiceFromAcceptanceIn {
    /// The accepted `sales_contract_acceptance` event to bill.
    pub acceptance_id: Uuid,
    /// Due timestamp.
    pub due_at: DateTime<Utc>,
    /// Issued timestamp (defaults to now when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<DateTime<Utc>>,
    /// Existing active ERP contract to invoice against; when absent a draft ERP contract is
    /// created from the sales contract in the same transaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erp_contract_id: Option<Uuid>,
}

/// `erp.invoice_from_acceptance`'s output: the created invoice plus the ERP contract it is
/// against.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceFromAcceptanceOut {
    /// The created invoice (same shape as the other `erp.invoice_*` outputs).
    #[serde(flatten)]
    pub invoice: InvoiceOut,
    /// The ERP contract the invoice is against.
    pub erp_contract_id: String,
    /// Whether this call created the ERP contract (`false` when `erp_contract_id` was supplied).
    pub erp_contract_created: bool,
}

/// `erp.invoice_update`'s input; absent fields keep their stored value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InvoiceUpdateIn {
    /// The invoice.
    pub id: Uuid,
    /// New contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<Uuid>,
    /// New commitment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commitment_id: Option<Uuid>,
    /// New direction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// New amount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_minor: Option<i64>,
    /// New currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// New issued timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<DateTime<Utc>>,
    /// New due timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_at: Option<DateTime<Utc>>,
    /// New extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// List the tenant's invoices.
#[crate::action(
    name = "erp.invoice_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_invoice_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: InvoiceListIn,
) -> Result<InvoiceListOut, ActionError> {
    let rows = store::erp::list_invoices_tx(
        &mut *tx,
        ctx.tenant,
        input.contract_id,
        input.commitment_id,
        input.direction.as_deref(),
        input.status.as_deref(),
    )
    .await
    .map_err(store_error)?;
    Ok(InvoiceListOut {
        items: rows.iter().map(InvoiceOut::from).collect(),
    })
}

/// Read one invoice.
#[crate::action(
    name = "erp.invoice_get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_invoice_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<InvoiceOut, ActionError> {
    let row = store::erp::get_invoice_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such invoice"))?;
    Ok(InvoiceOut::from(&row))
}

/// Create one draft invoice.
#[crate::action(
    name = "erp.invoice_create",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_invoice_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: InvoiceCreateIn,
) -> Result<HandlerOutput<InvoiceOut>, ActionError> {
    let row = store::erp::create_invoice_tx(
        &mut *tx,
        ctx.tenant,
        &NewErpInvoice {
            contract_id: input.contract_id,
            commitment_id: input.commitment_id,
            direction: input.direction,
            amount_minor: input.amount_minor,
            currency: input.currency,
            issued_at: input.issued_at,
            due_at: input.due_at,
            extra: extra_or_empty(input.extra),
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_invoice", row.id).await?;
    Ok(HandlerOutput::created(InvoiceOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Update one invoice; only a draft or issued invoice may be modified.
#[crate::action(
    name = "erp.invoice_update",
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
async fn erp_invoice_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: InvoiceUpdateIn,
) -> Result<HandlerOutput<InvoiceOut>, ActionError> {
    let current = store::erp::get_invoice_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such invoice"))?;
    let expected = expected_version(&ctx, input.id, current.version)?;
    let row = store::erp::update_invoice_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        expected,
        &ErpInvoicePatch {
            contract_id: input.contract_id,
            commitment_id: input.commitment_id,
            direction: input.direction,
            amount_minor: input.amount_minor,
            currency: input.currency,
            issued_at: input.issued_at,
            due_at: input.due_at,
            extra: input.extra,
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_invoice", row.id).await?;
    Ok(HandlerOutput::ok(InvoiceOut::from(&row)).with_etag(etag_of(row.version)))
}

async fn invoice_transition(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    target: &str,
) -> Result<HandlerOutput<InvoiceOut>, ActionError> {
    let current = store::erp::get_invoice_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such invoice"))?;
    let row = store::erp::transition_invoice_tx(&mut *tx, ctx.tenant, id, target, current.version)
        .await
        .map_err(store_error)?;
    audit_erp(tx, ctx, "erp_invoice", row.id).await?;
    Ok(HandlerOutput::ok(InvoiceOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Issue a draft invoice.
#[crate::action(
    name = "erp.invoice_issue",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_invoice_issue(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<InvoiceOut>, ActionError> {
    invoice_transition(tx, &ctx, input.id, "issued").await
}

/// Mark an issued invoice paid.
#[crate::action(
    name = "erp.invoice_pay",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_invoice_pay(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<InvoiceOut>, ActionError> {
    invoice_transition(tx, &ctx, input.id, "paid").await
}

/// Void a draft or issued invoice (terminal).
#[crate::action(
    name = "erp.invoice_void",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_invoice_void(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<InvoiceOut>, ActionError> {
    invoice_transition(tx, &ctx, input.id, "void").await
}

fn acceptance_invoice_error(error: store::erp::AcceptanceInvoiceError) -> ActionError {
    use store::erp::AcceptanceInvoiceError as E;
    match error {
        E::Erp(error) => store_error(error),
        E::AcceptanceNotFound => ActionError::resource_not_found("such contract acceptance"),
        E::SalesContractNotFound => ActionError::resource_not_found("such sales contract"),
        E::SalesContractAmountZero(contract_id) => ActionError::new(
            422,
            "sales_contract_amount_zero",
            format!(
                "sales contract {contract_id} has amount_cents <= 0; an ERP invoice requires \
                 amount_minor > 0"
            ),
        ),
        E::InvoiceExists {
            invoice_id,
            acceptance_id,
        } => {
            let mut error = ActionError::new(
                409,
                "invoice_exists",
                format!("invoice {invoice_id} already exists for acceptance {acceptance_id}"),
            );
            error.current = Some(json!({
                "id": invoice_id.to_string(),
                "sales_contract_acceptance_id": acceptance_id.to_string(),
            }));
            error
        }
        E::ErpContractNotFound(contract_id) => ActionError::new(
            404,
            "not_found",
            format!("no ERP contract {contract_id} in this tenant"),
        ),
        E::ErpContractNotActive(contract_id) => ActionError::new(
            409,
            "erp_contract_not_active",
            format!(
                "ERP contract {contract_id} is not active; only an active ERP contract can be \
                 invoiced"
            ),
        ),
    }
}

/// Create a draft receivable ERP invoice from an accepted sales contract.
///
/// Policy: `amount_minor` is `sales_contract.amount_cents` (zero refused `422
/// sales_contract_amount_zero`), `currency` is `sales_contract.currency`, `direction` is
/// `receivable`. When `erp_contract_id` is absent a draft `erp_contract` is created from the
/// sales contract title in the same transaction; when present it must be `active` (`409
/// erp_contract_not_active`) and in the caller's tenant (`404`). One invoice per acceptance
/// (whatever its status, including void): a second bridge is refused `409 invoice_exists`
/// carrying the existing invoice id. The invoice
/// `extra` records `sales_contract_id`, `sales_contract_acceptance_id`,
/// `acceptance_content_hash`, `document_id`, `document_version` and `terms_snapshot_sha256`.
#[crate::action(
    name = "erp.invoice_from_acceptance",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_invoice_from_acceptance(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: InvoiceFromAcceptanceIn,
) -> Result<HandlerOutput<InvoiceFromAcceptanceOut>, ActionError> {
    let result = store::erp::create_invoice_from_acceptance_tx(
        &mut *tx,
        ctx.tenant,
        &store::erp::NewInvoiceFromAcceptance {
            acceptance_id: input.acceptance_id,
            issued_at: input.issued_at,
            due_at: input.due_at,
            erp_contract_id: input.erp_contract_id,
        },
    )
    .await
    .map_err(acceptance_invoice_error)?;
    if result.erp_contract_created {
        audit_erp(tx, &ctx, "erp_contract", result.erp_contract_id).await?;
    }
    audit_erp(tx, &ctx, "erp_invoice", result.invoice.id).await?;
    let output = InvoiceFromAcceptanceOut {
        erp_contract_id: result.erp_contract_id.to_string(),
        erp_contract_created: result.erp_contract_created,
        invoice: InvoiceOut::from(&result.invoice),
    };
    Ok(HandlerOutput::created(output).with_etag(etag_of(result.invoice.version)))
}
