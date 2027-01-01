#![forbid(unsafe_code)]
//! `value_streams.*` — the SAFe value stream (#1595 P2; SPEC_V2 §8.2 D79, proposed).
//!
//! A value stream groups programmes under a portfolio. The family has no delete: a value stream
//! holding programmes is real structure, and an unused one is closed. Every mutation emits one
//! `portfolio.changed` row through [`emit_portfolio_event`] in the same transaction; reads emit
//! nothing. Every update is `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::safe_levels::{
    NewValueStreamRow, ValueStreamPatch, ValueStreamRecord, create_value_stream_tx,
    get_value_stream_tx, list_value_streams_tx, update_value_stream_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, Page, ValueStreamCreateIn, ValueStreamListIn, ValueStreamOut, ValueStreamUpdateIn,
    emit_portfolio_event, etag_of, invalid, portfolio_error, require_precondition_with,
    safe_level_error, trimmed, version_i64,
};

/// One value stream as this family returns it.
fn value_stream_out(record: &ValueStreamRecord) -> ValueStreamOut {
    ValueStreamOut {
        id: record.id.to_string(),
        portfolio_id: record.portfolio_id.to_string(),
        key: record.key.clone(),
        name: record.name.clone(),
        status: record.status.clone(),
        owner_user_id: record.owner_user_id.map(|id| id.to_string()),
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The representation a `412` carries.
fn value_stream_json(record: &ValueStreamRecord) -> Value {
    serde_json::to_value(value_stream_out(record)).unwrap_or(Value::Null)
}

/// Read one value stream or `404`.
async fn read_value_stream(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<ValueStreamRecord, ActionError> {
    get_value_stream_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| safe_level_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such value stream"))
}

/// Create a value stream under a portfolio.
#[crate::action(
    name = "value_streams.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn value_streams_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ValueStreamCreateIn,
) -> Result<HandlerOutput<ValueStreamOut>, ActionError> {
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
    let record = create_value_stream_tx(
        &mut *tx,
        ctx.tenant,
        &NewValueStreamRow {
            portfolio_id,
            key: key.to_owned(),
            name: name.to_owned(),
            status: trimmed(input.status),
            owner_user_id: input.owner_user_id,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| safe_level_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "value_stream",
        "value_stream",
        record.id,
        "created",
    )
    .await?;

    Ok(HandlerOutput::created(value_stream_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Read one value stream.
#[crate::action(
    name = "value_streams.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn value_streams_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<ValueStreamOut>, ActionError> {
    let record = read_value_stream(&mut *tx, &ctx, input.id).await?;
    Ok(
        HandlerOutput::ok(value_stream_out(&record))
            .with_etag(etag_of(version_i64(record.version))),
    )
}

/// Edit a value stream; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "value_streams.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn value_streams_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ValueStreamUpdateIn,
) -> Result<HandlerOutput<ValueStreamOut>, ActionError> {
    let action = ctx.action;
    let before = read_value_stream(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, value_stream_json(&before))?;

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
    let patch = ValueStreamPatch {
        name,
        status: trimmed(input.status),
        owner_user_id: input.owner_user_id,
        meta: input.meta,
    };

    let after = match update_value_stream_tx(&mut *tx, ctx.tenant, input.id, expected, &patch).await
    {
        Ok(record) => record,
        Err(store::safe_levels::SafeLevelStoreError::VersionMismatch { current }) => {
            // The row moved between our read and the store's lock. Nothing was written; re-read
            // so the `412` still carries the current representation (CONTRACT §3).
            return match get_value_stream_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| safe_level_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    value_stream_json(&latest),
                    format!(
                        "{action}: the value stream is at version {}, not the version the caller \
                         supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such value stream")),
            };
        }
        Err(error) => return Err(safe_level_error(error, action)),
    };
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "value_stream",
        "value_stream",
        after.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(value_stream_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// Every value stream of the tenant, optionally narrowed to one portfolio.
#[crate::action(
    name = "value_streams.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn value_streams_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ValueStreamListIn,
) -> Result<Page<ValueStreamOut>, ActionError> {
    let records = list_value_streams_tx(&mut *tx, ctx.tenant, input.portfolio_id)
        .await
        .map_err(|error| safe_level_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(value_stream_out).collect(),
        next_cursor: None,
    })
}
