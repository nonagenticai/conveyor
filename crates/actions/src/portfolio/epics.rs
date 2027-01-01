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
    EpicPatch, EpicRecord, NewEpicRow, create_epic_tx, get_epic_tx, list_epics_tx,
    transition_epic_tx, update_epic_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    EpicCreateIn, EpicListIn, EpicOut, EpicTransitionIn, EpicUpdateIn, IdIn, Page,
    emit_portfolio_event, etag_of, invalid, portfolio_error, require_precondition_with,
    safe_work_item_error, version_i64,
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

/// The one edge table of the portfolio kanban: an epic moves forward one state at a time.
const EPIC_TRANSITIONS: [(&str, &str); 5] = [
    ("funnel", "reviewing"),
    ("reviewing", "analyzing"),
    ("analyzing", "portfolio_backlog"),
    ("portfolio_backlog", "implementing"),
    ("implementing", "done"),
];

/// The planning horizons an epic may declare.
pub const EPIC_HORIZONS: [&str; 3] = ["now", "next", "later"];

/// The funding states an epic may declare.
pub const EPIC_FUNDING_STATES: [&str; 3] = ["unfunded", "funded", "closed"];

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

/// Refuse an unknown planning horizon before the database CHECK turns it into a 500.
pub fn validate_epic_horizon(horizon: &str) -> Result<(), ActionError> {
    if EPIC_HORIZONS.contains(&horizon) {
        Ok(())
    } else {
        Err(invalid(
            "horizon",
            "unknown_value",
            "horizon must be now, next or later",
        ))
    }
}

/// Refuse an unknown funding state before the database CHECK turns it into a 500.
pub fn validate_funding_state(state: &str) -> Result<(), ActionError> {
    if EPIC_FUNDING_STATES.contains(&state) {
        Ok(())
    } else {
        Err(invalid(
            "funding_state",
            "unknown_value",
            "funding_state must be unfunded, funded or closed",
        ))
    }
}

/// Refuse an edge the portfolio kanban does not admit.
pub fn validate_epic_transition(from: &str, to: &str) -> Result<(), ActionError> {
    if EPIC_TRANSITIONS.contains(&(from, to)) {
        Ok(())
    } else {
        Err(invalid(
            "state",
            "illegal_transition",
            format!(
                "an epic moves funnel -> reviewing -> analyzing -> portfolio_backlog -> \
                 implementing -> done; {from} -> {to} is not an edge"
            ),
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
        value_stream_id: record.value_stream_id.map(|id| id.to_string()),
        horizon: record.horizon.clone(),
        business_case: record.business_case.clone(),
        funding_state: record.funding_state.clone(),
        funded_cents: record.funded_cents,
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
    if let Some(horizon) = input.horizon.as_deref() {
        validate_epic_horizon(horizon)?;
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
            value_stream_id: input.value_stream_id,
            horizon: input.horizon,
            business_case: input.business_case,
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
    tenancy = "tenant",
    precondition = "version"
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
    if let Some(horizon) = input.horizon.as_deref() {
        validate_epic_horizon(horizon)?;
    }
    if let Some(state) = input.funding_state.as_deref() {
        validate_funding_state(state)?;
    }
    if let Some(amount) = input.funded_cents
        && amount < 0
    {
        return Err(invalid("funded_cents", "invalid_value", "must be >= 0"));
    }
    let patch = EpicPatch {
        name,
        description: input.description,
        value_stream_id: input.value_stream_id,
        horizon: input.horizon,
        business_case: input.business_case,
        funding_state: input.funding_state,
        funded_cents: input.funded_cents,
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

/// Move an epic one step along the portfolio kanban; `If-Match` is required and a stale version
/// writes nothing. The edge table is the SAFe portfolio kanban: an epic moves forward one state
/// at a time, and any skip or backward move is a `422`.
#[crate::action(
    name = "epics.transition",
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
async fn epics_transition(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EpicTransitionIn,
) -> Result<HandlerOutput<EpicOut>, ActionError> {
    let action = ctx.action;
    let before = read_epic(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, epic_json(&before))?;
    validate_epic_state(&input.state)?;
    validate_epic_transition(&before.state, &input.state)?;

    let after = match transition_epic_tx(&mut *tx, ctx.tenant, input.id, expected, &input.state)
        .await
    {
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
