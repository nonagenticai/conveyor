#![forbid(unsafe_code)]
//! `portfolios.*` — D78's first-class portfolio row.
//!
//! A tenant runs one or more portfolios; a programme and a solo project are placed in exactly one.
//! The family has no delete: an empty portfolio is closed, not removed, and a portfolio holding
//! members is refused by the FK's ON DELETE RESTRICT if a delete is ever added.
//!
//! Every mutation emits one `portfolio.changed` row through [`emit_portfolio_event`] in the same
//! transaction; reads emit nothing. Every update is `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::portfolio::{
    NewPortfolioRow, PortfolioPage, PortfolioPatch, PortfolioRecord, create_portfolio_tx,
    get_portfolio_tx, list_portfolios_tx, update_portfolio_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, Page, PortfolioCreateIn, PortfolioListIn, PortfolioOut, PortfolioUpdateIn,
    emit_portfolio_event, etag_of, invalid, portfolio_error, require_precondition_with, trimmed,
    version_i64,
};

/// One portfolio as this family returns it.
fn portfolio_out(record: &PortfolioRecord) -> PortfolioOut {
    PortfolioOut {
        id: record.id.to_string(),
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
fn portfolio_json(record: &PortfolioRecord) -> Value {
    serde_json::to_value(portfolio_out(record)).unwrap_or(Value::Null)
}

/// Read one portfolio or `404`.
async fn read_portfolio(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<PortfolioRecord, ActionError> {
    get_portfolio_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such portfolio"))
}

/// Create a first-class portfolio.
#[crate::action(
    name = "portfolios.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn portfolios_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PortfolioCreateIn,
) -> Result<HandlerOutput<PortfolioOut>, ActionError> {
    let action = ctx.action;
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let record = create_portfolio_tx(
        &mut *tx,
        ctx.tenant,
        &NewPortfolioRow {
            key: key.to_owned(),
            name: name.to_owned(),
            status: trimmed(input.status),
            owner_user_id: input.owner_user_id,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| portfolio_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "portfolio",
        "portfolio",
        record.id,
        "created",
    )
    .await?;

    Ok(HandlerOutput::created(portfolio_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Read one portfolio.
#[crate::action(
    name = "portfolios.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn portfolios_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<PortfolioOut>, ActionError> {
    let record = read_portfolio(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(portfolio_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit a portfolio; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "portfolios.update",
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
async fn portfolios_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PortfolioUpdateIn,
) -> Result<HandlerOutput<PortfolioOut>, ActionError> {
    let action = ctx.action;
    let before = read_portfolio(&mut *tx, &ctx, input.id).await?;
    // AS-01 svc-01.3: an update without its precondition is refused with 409 and the stored
    // version is unchanged. A stale or malformed If-Match remains the CONTRACT §3 412.
    if ctx.version.is_none() && ctx.if_match.is_none() {
        return Err(ActionError::new(
            409,
            "precondition_refused",
            format!("{action}: an update without a matching If-Match is refused"),
        ));
    }
    let expected = require_precondition_with(&ctx, action, portfolio_json(&before))?;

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
    let patch = PortfolioPatch {
        name,
        status: trimmed(input.status),
        owner_user_id: input.owner_user_id,
        meta: input.meta,
    };

    let after = match update_portfolio_tx(&mut *tx, ctx.tenant, input.id, expected, &patch).await {
        Ok(record) => record,
        Err(store::portfolio::PortfolioStoreError::VersionMismatch { current }) => {
            // The row moved between our read and the store's lock. Nothing was written; re-read
            // so the `412` still carries the current representation (CONTRACT §3).
            return match get_portfolio_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| portfolio_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    portfolio_json(&latest),
                    format!(
                        "{action}: the portfolio is at version {}, not the version the caller \
                         supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such portfolio")),
            };
        }
        Err(error) => return Err(portfolio_error(error, action)),
    };
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "portfolio",
        "portfolio",
        after.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(portfolio_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// One page of portfolios, newest `updated_at` first.
#[crate::action(
    name = "portfolios.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn portfolios_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PortfolioListIn,
) -> Result<Page<PortfolioOut>, ActionError> {
    let page = PortfolioPage {
        cursor: input.page.cursor,
        limit: store::actions::clamp_limit(input.page.limit),
    };
    let (rows, next_cursor) = list_portfolios_tx(&mut *tx, ctx.tenant, &page)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    Ok(Page {
        items: rows.iter().map(portfolio_out).collect(),
        next_cursor,
    })
}
