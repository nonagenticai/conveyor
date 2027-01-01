#![forbid(unsafe_code)]
//! `erp.contract_*` — governed contracts linked optionally to parties, programmes, projects and
//! the existing `document` register (never a copied ERP document table).

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::erp::{ErpContractPatch, ErpContractRow, NewErpContract};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{ErpIdIn, audit_erp, expected_version, extra_or_empty, store_error};
use crate::control::etag_of;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// One contract row as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractOut {
    /// Row id.
    pub id: String,
    /// Optional party.
    pub party_id: Option<String>,
    /// Title.
    pub title: String,
    /// Terms version.
    pub terms_version: i32,
    /// `draft | active | closed | cancelled`.
    pub status: String,
    /// Optional programme.
    pub programme_id: Option<String>,
    /// Optional project.
    pub project_id: Option<String>,
    /// Optional existing document.
    pub document_id: Option<String>,
    /// Extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

impl From<&ErpContractRow> for ContractOut {
    fn from(row: &ErpContractRow) -> Self {
        Self {
            id: row.id.to_string(),
            party_id: row.party_id.map(|id| id.to_string()),
            title: row.title.clone(),
            terms_version: row.terms_version,
            status: row.status.clone(),
            programme_id: row.programme_id.map(|id| id.to_string()),
            project_id: row.project_id.map(|id| id.to_string()),
            document_id: row.document_id.map(|id| id.to_string()),
            extra: row.extra.clone(),
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// `erp.contract_list`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContractListIn {
    /// Optional programme filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// Optional project filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Optional party filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party_id: Option<Uuid>,
}

/// The list answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContractListOut {
    /// The tenant's contracts.
    pub items: Vec<ContractOut>,
}

/// `erp.contract_create`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContractCreateIn {
    /// The contracting party, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party_id: Option<Uuid>,
    /// Title.
    pub title: String,
    /// Terms version (default 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms_version: Option<i32>,
    /// Optional programme link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// Optional project link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Optional existing document link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// Extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// `erp.contract_update`'s input; absent fields keep their stored value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContractUpdateIn {
    /// The contract.
    pub id: Uuid,
    /// New party.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party_id: Option<Uuid>,
    /// New title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New terms version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms_version: Option<i32>,
    /// New programme link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// New project link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// New document link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// New extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// List the tenant's contracts.
#[crate::action(
    name = "erp.contract_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_contract_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractListIn,
) -> Result<ContractListOut, ActionError> {
    let rows = store::erp::list_contracts_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.project_id,
        input.party_id,
    )
    .await
    .map_err(store_error)?;
    Ok(ContractListOut {
        items: rows.iter().map(ContractOut::from).collect(),
    })
}

/// Read one contract.
#[crate::action(
    name = "erp.contract_get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_contract_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<ContractOut, ActionError> {
    let row = store::erp::get_contract_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such contract"))?;
    Ok(ContractOut::from(&row))
}

/// Create one contract.
#[crate::action(
    name = "erp.contract_create",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_contract_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractCreateIn,
) -> Result<HandlerOutput<ContractOut>, ActionError> {
    let row = store::erp::create_contract_tx(
        &mut *tx,
        ctx.tenant,
        &NewErpContract {
            party_id: input.party_id,
            title: input.title,
            terms_version: input.terms_version,
            programme_id: input.programme_id,
            project_id: input.project_id,
            document_id: input.document_id,
            extra: extra_or_empty(input.extra),
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_contract", row.id).await?;
    Ok(HandlerOutput::created(ContractOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Update one contract; only a draft or active contract may be modified.
#[crate::action(
    name = "erp.contract_update",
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
async fn erp_contract_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContractUpdateIn,
) -> Result<HandlerOutput<ContractOut>, ActionError> {
    let current = store::erp::get_contract_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such contract"))?;
    let expected = expected_version(&ctx, input.id, current.version)?;
    let row = store::erp::update_contract_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        expected,
        &ErpContractPatch {
            party_id: input.party_id,
            title: input.title,
            terms_version: input.terms_version,
            programme_id: input.programme_id,
            project_id: input.project_id,
            document_id: input.document_id,
            extra: input.extra,
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_contract", row.id).await?;
    Ok(HandlerOutput::ok(ContractOut::from(&row)).with_etag(etag_of(row.version)))
}

async fn contract_transition(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    target: &str,
) -> Result<HandlerOutput<ContractOut>, ActionError> {
    let current = store::erp::get_contract_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such contract"))?;
    let row = store::erp::transition_contract_tx(&mut *tx, ctx.tenant, id, target, current.version)
        .await
        .map_err(store_error)?;
    audit_erp(tx, ctx, "erp_contract", row.id).await?;
    Ok(HandlerOutput::ok(ContractOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Activate a draft contract.
#[crate::action(
    name = "erp.contract_activate",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_contract_activate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<ContractOut>, ActionError> {
    contract_transition(tx, &ctx, input.id, "active").await
}

/// Cancel a draft or active contract (terminal).
#[crate::action(
    name = "erp.contract_cancel",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_contract_cancel(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<ContractOut>, ActionError> {
    contract_transition(tx, &ctx, input.id, "cancelled").await
}

/// Close a draft or active contract (terminal).
#[crate::action(
    name = "erp.contract_close",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_contract_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<HandlerOutput<ContractOut>, ActionError> {
    contract_transition(tx, &ctx, input.id, "closed").await
}
