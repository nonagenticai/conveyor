#![forbid(unsafe_code)]
//! `business_capabilities.*` — the SAFe business capability (#1595 P3; SPEC_V2 §8.2 D79,
//! proposed).
//!
//! `business_capability` is deliberately not named `capability`: the latter is the AI-agent
//! aggregate (`0020_capability.sql`), and the table comments make the distinction readable from
//! the schema. Every mutation emits one `portfolio.changed` row through
//! [`emit_portfolio_event`] in the same transaction; reads emit nothing. Every update is
//! `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::safe_work_items::{
    BusinessCapabilityPatch, BusinessCapabilityRecord, NewBusinessCapabilityRow,
    create_business_capability_tx, get_business_capability_tx, list_business_capabilities_tx,
    update_business_capability_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    BusinessCapabilityCreateIn, BusinessCapabilityListIn, BusinessCapabilityOut,
    BusinessCapabilityUpdateIn, IdIn, Page, emit_portfolio_event, etag_of, invalid,
    portfolio_error, require_precondition_with, safe_work_item_error, trimmed,
    validate_active_retired, version_i64,
};

/// One business capability as this family returns it.
fn capability_out(record: &BusinessCapabilityRecord) -> BusinessCapabilityOut {
    BusinessCapabilityOut {
        id: record.id.to_string(),
        portfolio_id: record.portfolio_id.to_string(),
        parent_id: record.parent_id.map(|id| id.to_string()),
        key: record.key.clone(),
        name: record.name.clone(),
        description: record.description.clone(),
        status: record.status.clone(),
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The representation a `412` carries.
fn capability_json(record: &BusinessCapabilityRecord) -> Value {
    serde_json::to_value(capability_out(record)).unwrap_or(Value::Null)
}

/// Read one capability or `404`.
async fn read_capability(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<BusinessCapabilityRecord, ActionError> {
    get_business_capability_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| safe_work_item_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such business capability"))
}

/// Create a business capability under a portfolio.
#[crate::action(
    name = "business_capabilities.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn business_capabilities_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BusinessCapabilityCreateIn,
) -> Result<HandlerOutput<BusinessCapabilityOut>, ActionError> {
    let action = ctx.action;
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let portfolio_id = match input.portfolio_id {
        Some(id) => {
            store::portfolio::ensure_portfolio_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| portfolio_error(error, action))?;
            id
        }
        None => store::portfolio::ensure_default_portfolio_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| portfolio_error(error, action))?,
    };
    let status = trimmed(input.status);
    if let Some(status) = status.as_deref() {
        validate_active_retired(status)?;
    }
    let record = create_business_capability_tx(
        &mut *tx,
        ctx.tenant,
        &NewBusinessCapabilityRow {
            portfolio_id,
            parent_id: input.parent_id,
            key: key.to_owned(),
            name: name.to_owned(),
            description: input.description.unwrap_or_default(),
            status,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| safe_work_item_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "business_capability",
        "business_capability",
        record.id,
        "created",
    )
    .await?;

    Ok(HandlerOutput::created(capability_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Read one business capability.
#[crate::action(
    name = "business_capabilities.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn business_capabilities_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<BusinessCapabilityOut>, ActionError> {
    let record = read_capability(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(capability_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit a business capability; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "business_capabilities.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn business_capabilities_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BusinessCapabilityUpdateIn,
) -> Result<HandlerOutput<BusinessCapabilityOut>, ActionError> {
    let action = ctx.action;
    let before = read_capability(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, capability_json(&before))?;

    let name = match input.name {
        Some(name) => {
            let name = name.trim();
            if name.is_empty() {
                return Err(invalid("name", "required", "must not be empty"));
            }
            Some(name.to_owned())
        }
        None => None,
    };
    let status = trimmed(input.status);
    if let Some(status) = status.as_deref() {
        validate_active_retired(status)?;
    }
    let patch = BusinessCapabilityPatch {
        name,
        description: input.description,
        parent_id: input.parent_id,
        status,
        meta: input.meta,
    };

    let after = match update_business_capability_tx(
        &mut *tx, ctx.tenant, input.id, expected, &patch,
    )
    .await
    {
        Ok(record) => record,
        Err(store::safe_work_items::SafeWorkItemStoreError::VersionMismatch { current }) => {
            // The row moved between our read and the store's lock. Nothing was written; re-read
            // so the `412` still carries the current representation (CONTRACT §3).
            return match get_business_capability_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| safe_work_item_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    capability_json(&latest),
                    format!(
                        "{action}: the business capability is at version {}, not the version the \
                         caller supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such business capability")),
            };
        }
        Err(error) => return Err(safe_work_item_error(error, action)),
    };
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "business_capability",
        "business_capability",
        after.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(capability_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// Every business capability of the tenant, optionally narrowed to one portfolio.
#[crate::action(
    name = "business_capabilities.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn business_capabilities_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BusinessCapabilityListIn,
) -> Result<Page<BusinessCapabilityOut>, ActionError> {
    let records = list_business_capabilities_tx(&mut *tx, ctx.tenant, input.portfolio_id)
        .await
        .map_err(|error| safe_work_item_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(capability_out).collect(),
        next_cursor: None,
    })
}
