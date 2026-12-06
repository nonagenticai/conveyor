#![forbid(unsafe_code)]
//! `tranche_teams.*` — the tranche (ART) ↔ team membership (#1595 P2; SPEC_V2 §8.2 D79).
//!
//! A team is persistent; this family joins it to the tranche it works in and removes it again.
//! Adding a membership that already exists is the same membership (the action is idempotent);
//! removing one that does not exist is a `404`. Every mutation emits one `portfolio.changed` row
//! in the same transaction; the membership table has no version column.

use conveyor_store::safe_levels::{
    add_tranche_team_tx, list_tranche_teams_tx, remove_tranche_team_tx,
};
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    Page, TrancheTeamIn, TrancheTeamListIn, TrancheTeamMemberOut, TrancheTeamOut,
    emit_portfolio_event, safe_level_error,
};

/// One membership as `add | remove` returns it.
fn tranche_team_out(record: &conveyor_store::safe_levels::TrancheTeamRecord) -> TrancheTeamOut {
    TrancheTeamOut {
        id: record.id.to_string(),
        tranche_id: record.tranche_id.to_string(),
        team_id: record.team_id.to_string(),
        created_at: record.created_at,
    }
}

/// One member team as `list` returns it.
fn tranche_team_member_out(
    record: &conveyor_store::safe_levels::TrancheTeamMemberRecord,
) -> TrancheTeamMemberOut {
    TrancheTeamMemberOut {
        id: record.id.to_string(),
        tranche_id: record.tranche_id.to_string(),
        team_id: record.team_id.to_string(),
        team_key: record.team_key.clone(),
        team_name: record.team_name.clone(),
        created_at: record.created_at,
    }
}

/// Join a team to a tranche; a second join returns the same membership.
#[crate::action(
    name = "tranche_teams.add",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranche_teams_add(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheTeamIn,
) -> Result<HandlerOutput<TrancheTeamOut>, ActionError> {
    let record = add_tranche_team_tx(&mut *tx, ctx.tenant, input.tranche_id, input.team_id)
        .await
        .map_err(|error| safe_level_error(error, ctx.action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "tranche_team",
        "tranche_team",
        record.id,
        "created",
    )
    .await?;
    Ok(HandlerOutput::created(tranche_team_out(&record)))
}

/// Remove a team from a tranche; the removed membership is the response.
#[crate::action(
    name = "tranche_teams.remove",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranche_teams_remove(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheTeamIn,
) -> Result<HandlerOutput<TrancheTeamOut>, ActionError> {
    let record = remove_tranche_team_tx(&mut *tx, ctx.tenant, input.tranche_id, input.team_id)
        .await
        .map_err(|error| safe_level_error(error, ctx.action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "tranche_team",
        "tranche_team",
        record.id,
        "deleted",
    )
    .await?;
    Ok(HandlerOutput::ok(tranche_team_out(&record)))
}

/// Every team joined to one tranche, ordered by team key.
#[crate::action(
    name = "tranche_teams.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranche_teams_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheTeamListIn,
) -> Result<Page<TrancheTeamMemberOut>, ActionError> {
    let records = list_tranche_teams_tx(&mut *tx, ctx.tenant, input.tranche_id)
        .await
        .map_err(|error| safe_level_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(tranche_team_member_out).collect(),
        next_cursor: None,
    })
}
