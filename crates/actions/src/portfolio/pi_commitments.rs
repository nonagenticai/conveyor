#![forbid(unsafe_code)]
//! `pi_objectives.*`, `pi_risks.*`, `pi_confidence_votes.*` — SAFe's PI commitment half
//! (#1595 P4; SPEC_V2 §8.2 D79, proposed).
//!
//! A PI objective is a per-team commitment with planned and actual business value; a PI risk
//! carries its ROAM disposition; a confidence vote is one per team per PI. Every row hangs off
//! a `programme_cadence` of kind `pi`, and every team it names must be a member of the PI's
//! tranche (the ART). The store pre-checks both and returns a field-named `422`; the
//! migration's trigger is the raw-writer backstop.
//!
//! Every mutation emits one `portfolio.changed` row through [`emit_portfolio_event`] in the
//! same transaction; reads emit nothing. Every update is `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::safe_cadence::{
    NewPiConfidenceVote, NewPiObjectiveRow, NewPiRiskRow, PiConfidenceVoteRecord, PiObjectivePatch,
    PiObjectiveRecord, PiRiskPatch, PiRiskRecord, cast_pi_confidence_vote_tx,
    create_pi_objective_tx, create_pi_risk_tx, get_pi_objective_tx, get_pi_risk_tx,
    list_pi_confidence_votes_tx, list_pi_objectives_tx, list_pi_risks_tx, update_pi_objective_tx,
    update_pi_risk_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, Page, PiConfidenceVoteCastIn, PiConfidenceVoteListIn, PiConfidenceVoteOut,
    PiObjectiveCreateIn, PiObjectiveListIn, PiObjectiveOut, PiObjectiveUpdateIn, PiRiskCreateIn,
    PiRiskListIn, PiRiskOut, PiRiskUpdateIn, emit_portfolio_event, etag_of, invalid,
    require_precondition_with, safe_cadence_error, version_i64,
};

/// The objective statuses the table admits.
pub const PI_OBJECTIVE_STATUSES: [&str; 5] =
    ["planned", "committed", "stretch", "done", "cancelled"];

/// The ROAM dispositions the table admits.
pub const PI_ROAM: [&str; 4] = ["resolved", "owned", "accepted", "mitigated"];

fn validate_objective_status(status: &str) -> Result<(), ActionError> {
    if PI_OBJECTIVE_STATUSES.contains(&status) {
        Ok(())
    } else {
        Err(invalid(
            "status",
            "unknown_value",
            "status must be planned, committed, stretch, done or cancelled",
        ))
    }
}

fn validate_roam(roam: &str) -> Result<(), ActionError> {
    if PI_ROAM.contains(&roam) {
        Ok(())
    } else {
        Err(invalid(
            "roam",
            "unknown_value",
            "roam must be resolved, owned, accepted or mitigated",
        ))
    }
}

fn validate_vote(vote: i16) -> Result<(), ActionError> {
    if (1..=5).contains(&vote) {
        Ok(())
    } else {
        Err(invalid(
            "vote",
            "invalid_value",
            "a vote is 1, 2, 3, 4 or 5",
        ))
    }
}

fn objective_out(record: &PiObjectiveRecord) -> PiObjectiveOut {
    PiObjectiveOut {
        id: record.id.to_string(),
        cadence_id: record.cadence_id.to_string(),
        team_id: record.team_id.to_string(),
        key: record.key.clone(),
        name: record.name.clone(),
        planned_value: record.planned_value,
        actual_value: record.actual_value,
        status: record.status.clone(),
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn objective_json(record: &PiObjectiveRecord) -> Value {
    serde_json::to_value(objective_out(record)).unwrap_or(Value::Null)
}

fn risk_out(record: &PiRiskRecord) -> PiRiskOut {
    PiRiskOut {
        id: record.id.to_string(),
        cadence_id: record.cadence_id.to_string(),
        team_id: record.team_id.map(|id| id.to_string()),
        key: record.key.clone(),
        description: record.description.clone(),
        roam: record.roam.clone(),
        owner_user_id: record.owner_user_id.map(|id| id.to_string()),
        mitigation: record.mitigation.clone(),
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn risk_json(record: &PiRiskRecord) -> Value {
    serde_json::to_value(risk_out(record)).unwrap_or(Value::Null)
}

fn vote_out(record: &PiConfidenceVoteRecord) -> PiConfidenceVoteOut {
    PiConfidenceVoteOut {
        id: record.id.to_string(),
        cadence_id: record.cadence_id.to_string(),
        team_id: record.team_id.to_string(),
        vote: record.vote,
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

async fn read_objective(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<PiObjectiveRecord, ActionError> {
    get_pi_objective_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| safe_cadence_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such PI objective"))
}

async fn read_risk(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<PiRiskRecord, ActionError> {
    get_pi_risk_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| safe_cadence_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such PI risk"))
}

/// Record one team's objective inside a PI.
#[crate::action(
    name = "pi_objectives.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pi_objectives_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PiObjectiveCreateIn,
) -> Result<HandlerOutput<PiObjectiveOut>, ActionError> {
    let action = ctx.action;
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if let Some(status) = input.status.as_deref() {
        validate_objective_status(status)?;
    }
    let record = create_pi_objective_tx(
        &mut *tx,
        ctx.tenant,
        &NewPiObjectiveRow {
            cadence_id: input.cadence_id,
            team_id: input.team_id,
            key: key.to_owned(),
            name: name.to_owned(),
            planned_value: input.planned_value,
            actual_value: input.actual_value,
            status: input.status,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| safe_cadence_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "pi_objective",
        "pi_objective",
        record.id,
        "created",
    )
    .await?;

    Ok(HandlerOutput::created(objective_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Read one PI objective.
#[crate::action(
    name = "pi_objectives.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pi_objectives_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<PiObjectiveOut>, ActionError> {
    let record = read_objective(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(objective_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit an objective's content; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "pi_objectives.update",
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
async fn pi_objectives_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PiObjectiveUpdateIn,
) -> Result<HandlerOutput<PiObjectiveOut>, ActionError> {
    let action = ctx.action;
    let before = read_objective(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, objective_json(&before))?;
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
    if let Some(status) = input.status.as_deref() {
        validate_objective_status(status)?;
    }
    let patch = PiObjectivePatch {
        name,
        planned_value: input.planned_value,
        actual_value: input.actual_value,
        status: input.status,
        meta: input.meta,
    };
    let after = match update_pi_objective_tx(&mut *tx, ctx.tenant, input.id, expected, &patch).await
    {
        Ok(record) => record,
        Err(store::safe_cadence::SafeCadenceStoreError::VersionMismatch { current }) => {
            return match get_pi_objective_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| safe_cadence_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    objective_json(&latest),
                    format!(
                        "{action}: the objective is at version {}, not the version the caller \
                         supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such PI objective")),
            };
        }
        Err(error) => return Err(safe_cadence_error(error, action)),
    };
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "pi_objective",
        "pi_objective",
        after.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(objective_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// Every objective of one PI, optionally narrowed to one team.
#[crate::action(
    name = "pi_objectives.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pi_objectives_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PiObjectiveListIn,
) -> Result<Page<PiObjectiveOut>, ActionError> {
    let records = list_pi_objectives_tx(&mut *tx, ctx.tenant, input.cadence_id, input.team_id)
        .await
        .map_err(|error| safe_cadence_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(objective_out).collect(),
        next_cursor: None,
    })
}

/// Record one ROAM risk inside a PI.
#[crate::action(
    name = "pi_risks.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pi_risks_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PiRiskCreateIn,
) -> Result<HandlerOutput<PiRiskOut>, ActionError> {
    let action = ctx.action;
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let description = input.description.trim();
    if description.is_empty() {
        return Err(invalid("description", "required", "must not be empty"));
    }
    validate_roam(&input.roam)?;
    let record = create_pi_risk_tx(
        &mut *tx,
        ctx.tenant,
        &NewPiRiskRow {
            cadence_id: input.cadence_id,
            team_id: input.team_id,
            key: key.to_owned(),
            description: description.to_owned(),
            roam: input.roam,
            owner_user_id: input.owner_user_id,
            mitigation: input.mitigation.unwrap_or_default(),
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| safe_cadence_error(error, action))?;
    emit_portfolio_event(&mut *tx, &ctx, "pi_risk", "pi_risk", record.id, "created").await?;

    Ok(HandlerOutput::created(risk_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Read one PI risk.
#[crate::action(
    name = "pi_risks.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pi_risks_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<PiRiskOut>, ActionError> {
    let record = read_risk(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(risk_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit a risk's content and disposition; `If-Match` is required.
#[crate::action(
    name = "pi_risks.update",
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
async fn pi_risks_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PiRiskUpdateIn,
) -> Result<HandlerOutput<PiRiskOut>, ActionError> {
    let action = ctx.action;
    let before = read_risk(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, risk_json(&before))?;
    if let Some(roam) = input.roam.as_deref() {
        validate_roam(roam)?;
    }
    let description = match input.description {
        Some(description) => {
            let description = description.trim();
            if description.is_empty() {
                return Err(invalid("description", "required", "must not be empty"));
            }
            Some(description.to_owned())
        }
        None => None,
    };
    let patch = PiRiskPatch {
        team_id: input.team_id,
        description,
        roam: input.roam,
        owner_user_id: input.owner_user_id,
        mitigation: input.mitigation,
        meta: input.meta,
    };
    let after = match update_pi_risk_tx(&mut *tx, ctx.tenant, input.id, expected, &patch).await {
        Ok(record) => record,
        Err(store::safe_cadence::SafeCadenceStoreError::VersionMismatch { current }) => {
            return match get_pi_risk_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| safe_cadence_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    risk_json(&latest),
                    format!(
                        "{action}: the risk is at version {}, not the version the caller \
                         supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such PI risk")),
            };
        }
        Err(error) => return Err(safe_cadence_error(error, action)),
    };
    emit_portfolio_event(&mut *tx, &ctx, "pi_risk", "pi_risk", after.id, "updated").await?;

    Ok(HandlerOutput::ok(risk_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// Every risk of one PI, optionally narrowed to one team.
#[crate::action(
    name = "pi_risks.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pi_risks_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PiRiskListIn,
) -> Result<Page<PiRiskOut>, ActionError> {
    let records = list_pi_risks_tx(&mut *tx, ctx.tenant, input.cadence_id, input.team_id)
        .await
        .map_err(|error| safe_cadence_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(risk_out).collect(),
        next_cursor: None,
    })
}

/// Cast (or re-cast) one team's confidence vote for one PI.
#[crate::action(
    name = "pi_confidence_votes.cast",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pi_confidence_votes_cast(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PiConfidenceVoteCastIn,
) -> Result<HandlerOutput<PiConfidenceVoteOut>, ActionError> {
    validate_vote(input.vote)?;
    let record = cast_pi_confidence_vote_tx(
        &mut *tx,
        ctx.tenant,
        &NewPiConfidenceVote {
            cadence_id: input.cadence_id,
            team_id: input.team_id,
            vote: input.vote,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| safe_cadence_error(error, ctx.action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "pi_confidence_vote",
        "pi_confidence_vote",
        record.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(vote_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Every vote of one PI, optionally narrowed to one team.
#[crate::action(
    name = "pi_confidence_votes.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pi_confidence_votes_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PiConfidenceVoteListIn,
) -> Result<Page<PiConfidenceVoteOut>, ActionError> {
    let records =
        list_pi_confidence_votes_tx(&mut *tx, ctx.tenant, input.cadence_id, input.team_id)
            .await
            .map_err(|error| safe_cadence_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(vote_out).collect(),
        next_cursor: None,
    })
}
