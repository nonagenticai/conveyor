#![forbid(unsafe_code)]
//! `strategic_themes.*` — the SAFe portfolio's strategic themes (#1595 P5; SPEC_V2 §8.2 D79,
//! proposed).
//!
//! A strategic theme organises a portfolio's investment. The family has no delete: a theme a
//! budget or an epic refers to is real structure, and an unused one is retired. Every mutation
//! emits one `portfolio.changed` row through [`emit_portfolio_event`] in the same transaction;
//! reads emit nothing. Every update is `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::portfolio_governance::{
    NewStrategicThemeRow, StrategicThemePatch, StrategicThemeRecord, create_strategic_theme_tx,
    get_strategic_theme_tx, list_strategic_themes_tx, update_strategic_theme_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, Page, StrategicThemeCreateIn, StrategicThemeListIn, StrategicThemeOut,
    StrategicThemeUpdateIn, emit_portfolio_event, etag_of, invalid, portfolio_error,
    portfolio_governance_error, require_precondition_with, trimmed, version_i64,
};

/// One strategic theme as this family returns it.
fn strategic_theme_out(record: &StrategicThemeRecord) -> StrategicThemeOut {
    StrategicThemeOut {
        id: record.id.to_string(),
        portfolio_id: record.portfolio_id.to_string(),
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
fn strategic_theme_json(record: &StrategicThemeRecord) -> Value {
    serde_json::to_value(strategic_theme_out(record)).unwrap_or(Value::Null)
}

/// Read one strategic theme or `404`.
async fn read_strategic_theme(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<StrategicThemeRecord, ActionError> {
    get_strategic_theme_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| portfolio_governance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such strategic theme"))
}

/// Create a strategic theme under a portfolio.
#[crate::action(
    name = "strategic_themes.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategic_themes_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StrategicThemeCreateIn,
) -> Result<HandlerOutput<StrategicThemeOut>, ActionError> {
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
    let record = create_strategic_theme_tx(
        &mut *tx,
        ctx.tenant,
        &NewStrategicThemeRow {
            portfolio_id,
            key: key.to_owned(),
            name: name.to_owned(),
            description: input.description.unwrap_or_default(),
            status: trimmed(input.status),
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| portfolio_governance_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "strategic_theme",
        "strategic_theme",
        record.id,
        "created",
    )
    .await?;

    Ok(HandlerOutput::created(strategic_theme_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Read one strategic theme.
#[crate::action(
    name = "strategic_themes.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategic_themes_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<StrategicThemeOut>, ActionError> {
    let record = read_strategic_theme(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(strategic_theme_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Edit a strategic theme; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "strategic_themes.update",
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
async fn strategic_themes_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StrategicThemeUpdateIn,
) -> Result<HandlerOutput<StrategicThemeOut>, ActionError> {
    let action = ctx.action;
    let before = read_strategic_theme(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, strategic_theme_json(&before))?;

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
    let patch = StrategicThemePatch {
        name,
        description: input.description,
        status: trimmed(input.status),
        meta: input.meta,
    };

    let after = match update_strategic_theme_tx(&mut *tx, ctx.tenant, input.id, expected, &patch)
        .await
    {
        Ok(record) => record,
        Err(
            conveyor_store::portfolio_governance::PortfolioGovernanceStoreError::VersionMismatch {
                current,
            },
        ) => {
            return match get_strategic_theme_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| portfolio_governance_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    strategic_theme_json(&latest),
                    format!(
                        "{action}: the strategic theme is at version {}, not the version the \
                         caller supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such strategic theme")),
            };
        }
        Err(error) => return Err(portfolio_governance_error(error, action)),
    };
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "strategic_theme",
        "strategic_theme",
        after.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(strategic_theme_out(&after))
        .with_etag(etag_of(version_i64(after.version))))
}

/// Every strategic theme of the tenant, optionally narrowed to one portfolio.
#[crate::action(
    name = "strategic_themes.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategic_themes_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StrategicThemeListIn,
) -> Result<Page<StrategicThemeOut>, ActionError> {
    let records = list_strategic_themes_tx(&mut *tx, ctx.tenant, input.portfolio_id)
        .await
        .map_err(|error| portfolio_governance_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(strategic_theme_out).collect(),
        next_cursor: None,
    })
}
