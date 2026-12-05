#![forbid(unsafe_code)]
//! `epics.*` — the SAFe epic and its portfolio-kanban state (#1595 P3; SPEC_V2 §8.2 D79,
//! proposed).
//!
//! An epic is portfolio-level. Its kanban transition is its own guarded action (P5), so this
//! family edits content only: there is one way to move an epic, and it is reviewed. Every
//! mutation emits one `portfolio.changed` row through [`emit_portfolio_event`] in the same
//! transaction; reads emit nothing. Every update is `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::safe_work_items::{
    EpicPatch, EpicRecord, NewEpicRow, create_epic_tx, get_epic_tx, list_epics_tx, update_epic_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    EpicCreateIn, EpicListIn, EpicOut, EpicUpdateIn, IdIn, Page, emit_portfolio_event, etag_of,
    invalid, portfolio_error, require_precondition_with, safe_work_item_error, version_i64,
};

/// The states the portfolio kanban admits.
pub const EPIC_STATES: [&str; 6] = [
    "funnel",
    "reviewing",
    "analyzing",
    "portfolio_backlog",
    "implementing",
    "done",
];

/// Refuse an unknown kanban state before the database CHECK turns it into a 500.
pub fn validate_epic_state(state: &str) -> Result<(), ActionError> {
    if EPIC_STATES.contains(&state) {
        Ok(())
    } else {
        Err(invalid(
            "state",
            "unknown_value",
            "state must be funnel, reviewing, analyzing, portfolio_backlog, implementing or done",
        ))
    }
}

/// One epic as this family returns it.
fn epic_out(record: &EpicRecord) -> EpicOut {
    EpicOut {
        id: record.id.to_string(),
        portfolio_id: record.portfolio_id.to_string(),
        key: record.key.clone(),
        name: record.name.clone(),
        description: record.description.clone(),
        state: record.state.clone(),
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The representation a `412` carries.
fn epic_json(record: &EpicRecord) -> Value {
    serde_json::to_value(epic_out(record)).unwrap_or(Value::Null)
}

/// Read one epic or `404`.
async fn read_epic(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<EpicRecord, ActionError> {
    get_epic_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| safe_work_item_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such epic"))
}

/// Create an epic under a portfolio.
#[crate::action(
    name = "epics.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn epics_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EpicCreateIn,
) -> Result<HandlerOutput<EpicOut>, ActionError> {
    let action = ctx.action;
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if let Some(state) = input.state.as_deref() {
        validate_epic_state(state)?;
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
    let record = create_epic_tx(
        &mut *tx,
        ctx.tenant,
        &NewEpicRow {
            portfolio_id,
            key: key.to_owned(),
            name: name.to_owned(),
            description: input.description.unwrap_or_default(),
            state: input.state,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| safe_work_item_error(error, action))?;
    emit_portfolio_event(&mut *tx, &ctx, "epic", "epic", record.id, "created").await?;

    Ok(HandlerOutput::created(epic_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Read one epic.
#[crate::action(
    name = "epics.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn epics_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<EpicOut>, ActionError> {
    let record = read_epic(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(epic_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit an epic's content; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "epics.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn epics_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EpicUpdateIn,
) -> Result<HandlerOutput<EpicOut>, ActionError> {
    let action = ctx.action;
    let before = read_epic(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, epic_json(&before))?;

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
    let patch = EpicPatch {
        name,
        description: input.description,
        meta: input.meta,
    };

    let after = match update_epic_tx(&mut *tx, ctx.tenant, input.id, expected, &patch).await {
        Ok(record) => record,
        Err(store::safe_work_items::SafeWorkItemStoreError::VersionMismatch { current }) => {
            return match get_epic_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| safe_work_item_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    epic_json(&latest),
                    format!(
                        "{action}: the epic is at version {}, not the version the caller supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such epic")),
            };
        }
        Err(error) => return Err(safe_work_item_error(error, action)),
    };
    emit_portfolio_event(&mut *tx, &ctx, "epic", "epic", after.id, "updated").await?;

    Ok(HandlerOutput::ok(epic_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// Every epic of the tenant, optionally narrowed to one portfolio and one state.
#[crate::action(
    name = "epics.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn epics_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EpicListIn,
) -> Result<Page<EpicOut>, ActionError> {
    if let Some(state) = input.state.as_deref() {
        validate_epic_state(state)?;
    }
    let records = list_epics_tx(
        &mut *tx,
        ctx.tenant,
        input.portfolio_id,
        input.state.as_deref(),
    )
    .await
    .map_err(|error| safe_work_item_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(epic_out).collect(),
        next_cursor: None,
    })
}
