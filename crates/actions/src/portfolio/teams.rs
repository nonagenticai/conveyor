#![forbid(unsafe_code)]
//! `teams.*` — a persistent team (#1595 P2; SPEC_V2 §8.2 D79, proposed).
//!
//! A team is a row, not a PI artefact: it is joined to a tranche (the ART) through
//! `tranche_teams.*` and survives a PI. The family has no delete; a retired team is closed.
//! Every mutation emits one `portfolio.changed` row in the same transaction; reads emit nothing.
//! Every update is `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::safe_levels::{
    NewTeamRow, TeamPatch, TeamRecord, create_team_tx, get_team_tx, list_teams_tx, update_team_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, Page, TeamCreateIn, TeamListIn, TeamOut, TeamUpdateIn, emit_portfolio_event, etag_of,
    invalid, require_precondition_with, safe_level_error, trimmed, version_i64,
};

/// One team as this family returns it.
fn team_out(record: &TeamRecord) -> TeamOut {
    TeamOut {
        id: record.id.to_string(),
        key: record.key.clone(),
        name: record.name.clone(),
        status: record.status.clone(),
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The representation a `412` carries.
fn team_json(record: &TeamRecord) -> Value {
    serde_json::to_value(team_out(record)).unwrap_or(Value::Null)
}

/// Read one team or `404`.
async fn read_team(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<TeamRecord, ActionError> {
    get_team_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| safe_level_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such team"))
}

/// Create a persistent team.
#[crate::action(
    name = "teams.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn teams_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TeamCreateIn,
) -> Result<HandlerOutput<TeamOut>, ActionError> {
    let action = ctx.action;
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let record = create_team_tx(
        &mut *tx,
        ctx.tenant,
        &NewTeamRow {
            key: key.to_owned(),
            name: name.to_owned(),
            status: trimmed(input.status),
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| safe_level_error(error, action))?;
    emit_portfolio_event(&mut *tx, &ctx, "team", "team", record.id, "created").await?;

    Ok(HandlerOutput::created(team_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Read one team.
#[crate::action(
    name = "teams.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn teams_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<TeamOut>, ActionError> {
    let record = read_team(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(team_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit a team; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "teams.update",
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
async fn teams_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TeamUpdateIn,
) -> Result<HandlerOutput<TeamOut>, ActionError> {
    let action = ctx.action;
    let before = read_team(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, team_json(&before))?;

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
    let patch = TeamPatch {
        name,
        status: trimmed(input.status),
        meta: input.meta,
    };

    let after = match update_team_tx(&mut *tx, ctx.tenant, input.id, expected, &patch).await {
        Ok(record) => record,
        Err(store::safe_levels::SafeLevelStoreError::VersionMismatch { current }) => {
            return match get_team_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| safe_level_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    team_json(&latest),
                    format!(
                        "{action}: the team is at version {}, not the version the caller \
                         supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such team")),
            };
        }
        Err(error) => return Err(safe_level_error(error, action)),
    };
    emit_portfolio_event(&mut *tx, &ctx, "team", "team", after.id, "updated").await?;

    Ok(HandlerOutput::ok(team_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// Every team of the tenant, optionally filtered by status.
#[crate::action(
    name = "teams.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn teams_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TeamListIn,
) -> Result<Page<TeamOut>, ActionError> {
    let status = trimmed(input.status);
    let records = list_teams_tx(&mut *tx, ctx.tenant, status.as_deref())
        .await
        .map_err(|error| safe_level_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(team_out).collect(),
        next_cursor: None,
    })
}
