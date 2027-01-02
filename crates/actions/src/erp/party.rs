#![forbid(unsafe_code)]
//! `erp.party_*` — the party (supplier, customer, partner) register.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::erp::{ErpPartyPatch, ErpPartyRow, NewErpParty};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{ErpIdIn, audit_erp, expected_version, extra_or_empty, store_error};
use crate::control::etag_of;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// One party row as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PartyOut {
    /// Row id.
    pub id: String,
    /// `supplier | customer | partner`.
    pub kind: String,
    /// Display name.
    pub name: String,
    /// Contact person.
    pub contact_name: Option<String>,
    /// Contact email.
    pub contact_email: Option<String>,
    /// Optional master entity key.
    pub master_entity_id: Option<String>,
    /// Extension document.
    pub extra: Value,
    /// Row version.
    pub version: i64,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
}

impl From<&ErpPartyRow> for PartyOut {
    fn from(row: &ErpPartyRow) -> Self {
        Self {
            id: row.id.to_string(),
            kind: row.kind.clone(),
            name: row.name.clone(),
            contact_name: row.contact_name.clone(),
            contact_email: row.contact_email.clone(),
            master_entity_id: row.master_entity_id.clone(),
            extra: row.extra.clone(),
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// `erp.party_list`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PartyListIn {
    /// Optional kind filter (`supplier | customer | partner`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// The list answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PartyListOut {
    /// The tenant's parties.
    pub items: Vec<PartyOut>,
}

/// `erp.party_create`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PartyCreateIn {
    /// `supplier | customer | partner`.
    pub kind: String,
    /// Display name.
    pub name: String,
    /// Contact person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    /// Contact email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_email: Option<String>,
    /// Optional link into the global master entity register.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_entity_id: Option<String>,
    /// Extension document (a JSON object).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// `erp.party_update`'s input; absent fields keep their stored value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PartyUpdateIn {
    /// The party.
    pub id: Uuid,
    /// New kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// New name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New contact person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    /// New contact email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_email: Option<String>,
    /// New master entity key (an empty string clears it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_entity_id: Option<String>,
    /// New extension document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// List the tenant's parties.
#[crate::action(
    name = "erp.party_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_party_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PartyListIn,
) -> Result<PartyListOut, ActionError> {
    let rows = store::erp::list_parties_tx(&mut *tx, ctx.tenant, input.kind.as_deref())
        .await
        .map_err(store_error)?;
    Ok(PartyListOut {
        items: rows.iter().map(PartyOut::from).collect(),
    })
}

/// Read one party.
#[crate::action(
    name = "erp.party_get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_party_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErpIdIn,
) -> Result<PartyOut, ActionError> {
    let row = store::erp::get_party_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such party"))?;
    Ok(PartyOut::from(&row))
}

/// Create one party.
#[crate::action(
    name = "erp.party_create",
    version = 1,
    kind = "internal",
    scopes = ["erp:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn erp_party_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PartyCreateIn,
) -> Result<HandlerOutput<PartyOut>, ActionError> {
    let row = store::erp::create_party_tx(
        &mut *tx,
        ctx.tenant,
        &NewErpParty {
            kind: input.kind,
            name: input.name,
            contact_name: input.contact_name,
            contact_email: input.contact_email,
            master_entity_id: input.master_entity_id,
            extra: extra_or_empty(input.extra),
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_party", row.id).await?;
    Ok(HandlerOutput::created(PartyOut::from(&row)).with_etag(etag_of(row.version)))
}

/// Update one party (version-guarded).
#[crate::action(
    name = "erp.party_update",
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
async fn erp_party_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PartyUpdateIn,
) -> Result<HandlerOutput<PartyOut>, ActionError> {
    let current = store::erp::get_party_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(store_error)?
        .ok_or_else(|| ActionError::resource_not_found("such party"))?;
    let expected = expected_version(&ctx, input.id, current.version)?;
    let row = store::erp::update_party_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        expected,
        &ErpPartyPatch {
            kind: input.kind,
            name: input.name,
            contact_name: input.contact_name,
            contact_email: input.contact_email,
            master_entity_id: input.master_entity_id,
            extra: input.extra,
        },
    )
    .await
    .map_err(store_error)?;
    audit_erp(tx, &ctx, "erp_party", row.id).await?;
    Ok(HandlerOutput::ok(PartyOut::from(&row)).with_etag(etag_of(row.version)))
}
