#![forbid(unsafe_code)]
//! `value_stream_budgets.*` — the SAFe portfolio's funding guardrail (#1595 P5; SPEC_V2 §8.2
//! D79, proposed).
//!
//! One budget row per value stream, in whole cents. The row is the guardrail `epics.update`
//! reads under `FOR UPDATE` when an epic is funded: a funding that would push the stream's
//! funded total over the budget is refused, never clamped. Every mutation emits one
//! `portfolio.changed` row through [`emit_portfolio_event`] in the same transaction; reads emit
//! nothing. Every update is `If-Match`-guarded.

use conveyor_store::portfolio_governance::{
    NewValueStreamBudgetRow, ValueStreamBudgetPatch, ValueStreamBudgetRecord,
    create_value_stream_budget_tx, get_value_stream_budget_tx, list_value_stream_budgets_tx,
    update_value_stream_budget_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, Page, ValueStreamBudgetCreateIn, ValueStreamBudgetListIn, ValueStreamBudgetOut,
    ValueStreamBudgetUpdateIn, emit_portfolio_event, etag_of, invalid, portfolio_governance_error,
    require_precondition_with, version_i64,
};

/// One value-stream budget as this family returns it.
fn value_stream_budget_out(record: &ValueStreamBudgetRecord) -> ValueStreamBudgetOut {
    ValueStreamBudgetOut {
        id: record.id.to_string(),
        value_stream_id: record.value_stream_id.to_string(),
        label: record.label.clone(),
        amount_cents: record.amount_cents,
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The representation a `412` carries.
fn value_stream_budget_json(record: &ValueStreamBudgetRecord) -> Value {
    serde_json::to_value(value_stream_budget_out(record)).unwrap_or(Value::Null)
}

/// Read one value-stream budget or `404`.
async fn read_value_stream_budget(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<ValueStreamBudgetRecord, ActionError> {
    get_value_stream_budget_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| portfolio_governance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such value-stream budget"))
}

/// Create the budget that guards one value stream.
#[crate::action(
    name = "value_stream_budgets.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn value_stream_budgets_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ValueStreamBudgetCreateIn,
) -> Result<HandlerOutput<ValueStreamBudgetOut>, ActionError> {
    let action = ctx.action;
    if input.amount_cents < 0 {
        return Err(invalid("amount_cents", "invalid_value", "must be >= 0"));
    }
    let record = create_value_stream_budget_tx(
        &mut *tx,
        ctx.tenant,
        &NewValueStreamBudgetRow {
            value_stream_id: input.value_stream_id,
            label: input.label.unwrap_or_default(),
            amount_cents: input.amount_cents,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| portfolio_governance_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "value_stream_budget",
        "value_stream_budget",
        record.id,
        "created",
    )
    .await?;

    Ok(HandlerOutput::created(value_stream_budget_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Read one value-stream budget.
#[crate::action(
    name = "value_stream_budgets.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn value_stream_budgets_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<ValueStreamBudgetOut>, ActionError> {
    let record = read_value_stream_budget(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(value_stream_budget_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Edit a value-stream budget; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "value_stream_budgets.update",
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
async fn value_stream_budgets_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ValueStreamBudgetUpdateIn,
) -> Result<HandlerOutput<ValueStreamBudgetOut>, ActionError> {
    let action = ctx.action;
    let before = read_value_stream_budget(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, value_stream_budget_json(&before))?;
    if let Some(amount) = input.amount_cents
        && amount < 0
    {
        return Err(invalid("amount_cents", "invalid_value", "must be >= 0"));
    }
    let patch = ValueStreamBudgetPatch {
        label: input.label,
        amount_cents: input.amount_cents,
        meta: input.meta,
    };

    let after = match update_value_stream_budget_tx(
        &mut *tx, ctx.tenant, input.id, expected, &patch,
    )
    .await
    {
        Ok(record) => record,
        Err(
            conveyor_store::portfolio_governance::PortfolioGovernanceStoreError::VersionMismatch {
                current,
            },
        ) => {
            return match get_value_stream_budget_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| portfolio_governance_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    value_stream_budget_json(&latest),
                    format!(
                        "{action}: the value-stream budget is at version {}, not the version the \
                         caller supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such value-stream budget")),
            };
        }
        Err(error) => return Err(portfolio_governance_error(error, action)),
    };
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "value_stream_budget",
        "value_stream_budget",
        after.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(value_stream_budget_out(&after))
        .with_etag(etag_of(version_i64(after.version))))
}

/// Every value-stream budget of the tenant, optionally narrowed to one value stream.
#[crate::action(
    name = "value_stream_budgets.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn value_stream_budgets_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ValueStreamBudgetListIn,
) -> Result<Page<ValueStreamBudgetOut>, ActionError> {
    let records = list_value_stream_budgets_tx(&mut *tx, ctx.tenant, input.value_stream_id)
        .await
        .map_err(|error| portfolio_governance_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(value_stream_budget_out).collect(),
        next_cursor: None,
    })
}
