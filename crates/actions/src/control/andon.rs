#![forbid(unsafe_code)]
//! Andon actions: `andon.engage`, `andon.release`, `andon.state` and `andon.history`
//! (S06 §5.2, §5.5; SPEC_V2 D78; issue #1258 P2).
//!
//! The cord is scoped: an absent `scope_kind`/`scope_id` is the tenant-global cord (today's
//! enabled scope), a local scope names D78's kind and its row. A scope with no andon row is
//! the released default, never an error — the row is created on the first engage.
//!
//! The state is a per-scope singleton with no id, so engage and release are status-guarded
//! rather than `If-Match` (CONTRACT §3); a second pull in the same state is `409
//! andon-engaged` carrying the current state, and a release of a released cord cannot
//! announce a change that did not happen. Each writes its `andon.engaged` / `andon.released`
//! event on the tenant-wide topic in the same transaction, carrying the scope in its payload
//! so `andon.history` filters without a second table.
//!
//! The gauge is NOT request-driven: a background task in the serving process reads
//! `store::andon::gauge_snapshot` on a fixed interval and `/metrics` renders the last result with
//! its refresh time (`crates/api/src/metrics.rs`, S06 decision 5). It measures the tenant cord.

use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::events::{self, RawEvent};
use crate::invoke::{ActionError, HandlerCtx};

use super::views::{
    AndonEngageIn, AndonHistoryOut, AndonOut, AndonReleaseIn, AndonScopeIn, AndonTransitionOut,
};
use super::{andon_error, invalid, store_error};

/// `andon.engaged` (S06 §5.6) — the cord was pulled.
pub const ANDON_ENGAGED: &str = "andon.engaged";
/// `andon.released` (S06 §5.6) — the cord was released.
pub const ANDON_RELEASED: &str = "andon.released";

/// Pull a cord.
///
/// `runs.create` refuses `409 andon-engaged` while the tenant cord holds and the worker claims
/// nothing for the tenant except the two kinds S06 §5.5 exempts; both read the row, never a
/// cache. A local cord's enforcement is P3's.
#[crate::action(
    name = "andon.engage",
    version = 1,
    kind = "internal",
    scopes = ["andon:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn andon_engage(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AndonEngageIn,
) -> Result<AndonOut, ActionError> {
    let scope = scope_of(input.scope_kind, input.scope_id)?;
    if let Some(current) = store::andon::get_state_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(|error| store_error(error, "andon.engage"))?
        && current.engaged
    {
        return Err(engaged_conflict(&current));
    }

    let state = store::andon::engage_scoped_tx(
        &mut *tx,
        ctx.tenant,
        &scope,
        Some(ctx.actor_id),
        &input.reason,
    )
    .await
    .map_err(|error| andon_error(error, "andon.engage"))?;
    emit(
        &mut *tx,
        &ctx,
        ANDON_ENGAGED,
        serde_json::json!({
            "reason": state.reason,
            "actor_id": ctx.actor_id,
            "scope_kind": state.scope_kind,
            "scope_id": state.scope_id,
        }),
    )
    .await?;
    Ok(andon_out(&state))
}

/// Release a cord.
///
/// Releasing a cord that is not engaged is a `409` with the current state: there is no change
/// to announce, and a released event for a released cord would make `event` history lie.
#[crate::action(
    name = "andon.release",
    version = 1,
    kind = "internal",
    scopes = ["andon:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn andon_release(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AndonReleaseIn,
) -> Result<AndonOut, ActionError> {
    // The release is a person's act: an agent or a service may detect and report an incident,
    // but it may not take the cord down and resume the queue on its own.
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "person_required",
            "andon.release is a person's act; a machine may engage but not release the cord",
        ));
    }
    let scope = scope_of(input.scope_kind, input.scope_id)?;
    let Some(state) = store::andon::release_scoped_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(|error| store_error(error, "andon.release"))?
    else {
        // Not engaged — or this scope never used the cord. The current representation is the
        // absent row's default, never a fabricated version.
        let current = store::andon::get_state_tx(&mut *tx, ctx.tenant, &scope)
            .await
            .map_err(|error| store_error(error, "andon.release"))?;
        return Err(match current {
            Some(state) => conflict_with(&state, "the cord is not engaged"),
            None => not_engaged(&scope),
        });
    };
    emit(
        &mut *tx,
        &ctx,
        ANDON_RELEASED,
        serde_json::json!({
            "actor_id": ctx.actor_id,
            "scope_kind": state.scope_kind,
            "scope_id": state.scope_id,
        }),
    )
    .await?;
    Ok(andon_out(&state))
}

/// Read one cord's current state.
///
/// A cord that has never engaged has no row; the read returns the released default so a fresh
/// client hydrates without inventing a version.
#[crate::action(
    name = "andon.state",
    version = 1,
    kind = "internal",
    scopes = ["andon:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn andon_state(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AndonScopeIn,
) -> Result<AndonOut, ActionError> {
    let scope = scope_of(input.scope_kind, input.scope_id)?;
    let state = store::andon::get_state_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(|error| store_error(error, "andon.state"))?;
    Ok(match state {
        Some(state) => andon_out(&state),
        None => default_out(&scope),
    })
}

/// Read one cord's transitions, oldest first.
#[crate::action(
    name = "andon.history",
    version = 1,
    kind = "internal",
    scopes = ["andon:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn andon_history(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AndonScopeIn,
) -> Result<AndonHistoryOut, ActionError> {
    let scope = scope_of(input.scope_kind, input.scope_id)?;
    let transitions = store::andon::history_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(|error| store_error(error, "andon.history"))?;
    Ok(AndonHistoryOut {
        transitions: transitions
            .into_iter()
            .map(|transition| AndonTransitionOut {
                kind: transition.event_type,
                at: transition.occurred_at,
                actor: transition.actor_id.map(|id| id.to_string()),
                reason: transition.reason,
            })
            .collect(),
    })
}

/// The `(kind, id)` pair a request names, checked against D78's model.
///
/// An absent pair is the tenant cord. A local kind names exactly one row and the tenant kind
/// names none; anything else is a `422` on the field that is wrong, never a store CHECK
/// violation.
fn scope_of(kind: Option<String>, id: Option<Uuid>) -> Result<store::AndonScope, ActionError> {
    let Some(kind) = kind else {
        if id.is_some() {
            return Err(invalid(
                "scope_kind",
                "required",
                "a scope_id without a scope_kind does not name a cord",
            ));
        }
        return Ok(store::AndonScope::tenant());
    };
    let kind = kind.trim().to_owned();
    if !store::ANDON_SCOPE_KINDS.contains(&kind.as_str()) {
        return Err(invalid(
            "scope_kind",
            "invalid_value",
            format!(
                "must be one of {}; absent is the tenant cord",
                store::ANDON_SCOPE_KINDS.join(", ")
            ),
        ));
    }
    match (kind.as_str(), id) {
        ("tenant", None) => Ok(store::AndonScope::tenant()),
        ("tenant", Some(_)) => Err(invalid(
            "scope_id",
            "invalid_value",
            "the tenant cord is the whole tenant and names no scope row",
        )),
        (_, Some(id)) => Ok(store::AndonScope::scoped(kind, id)),
        (_, None) => Err(invalid(
            "scope_id",
            "required",
            "this scope_kind names its scope row",
        )),
    }
}

/// A `409` whose problem body carries the cord's current state (CONTRACT §3).
fn conflict_with(state: &store::AndonState, detail: impl Into<String>) -> ActionError {
    let mut error = ActionError::new(409, "conflict", detail);
    error.current = serde_json::to_value(andon_out(state)).ok();
    error
}

/// The repeat-engage refusal, verbatim: `409 andon-engaged` with the current state.
fn engaged_conflict(state: &store::AndonState) -> ActionError {
    let mut error = ActionError::new(
        409,
        "andon-engaged",
        "the cord is already engaged; release it before engaging again",
    );
    error.current = serde_json::to_value(andon_out(state)).ok();
    error
}

/// The `409` for a cord that has never engaged: the absent row is the released default.
fn not_engaged(scope: &store::AndonScope) -> ActionError {
    let mut error = ActionError::new(409, "conflict", "the cord is not engaged");
    error.current = serde_json::to_value(default_out(scope)).ok();
    error
}

/// Append the andon event on the tenant-wide topic (CONTRACT §7, S06 §5.6).
async fn emit(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    event_type: &'static str,
    payload: serde_json::Value,
) -> Result<(), ActionError> {
    events::append_raw_event(
        conn,
        ctx,
        &RawEvent {
            topic: "tenant".to_owned(),
            // A tenant-wide topic has no board; the andon row is the aggregate.
            board_id: None,
            aggregate_type: "andon_state",
            aggregate_id: ctx.tenant.as_uuid(),
            event_type,
            payload,
            data: serde_json::Value::Null,
            prev_data: serde_json::Value::Null,
        },
    )
    .await
}

/// Map the stored row onto the wire document.
fn andon_out(state: &store::AndonState) -> AndonOut {
    AndonOut {
        scope_kind: state.scope_kind.clone(),
        scope_id: state.scope_id.map(|id| id.to_string()),
        engaged: state.engaged,
        engaged_by: state.engaged_by.map(|id| id.to_string()),
        engaged_at: state.engaged_at,
        released_at: state.released_at,
        reason: state.reason.clone(),
        version: i64::try_from(state.version.get()).unwrap_or(i64::MAX),
    }
}

/// The absent row's representation: released, at version 0, for the requested scope.
fn default_out(scope: &store::AndonScope) -> AndonOut {
    AndonOut {
        scope_kind: scope.kind().to_owned(),
        scope_id: scope.id().map(|id| id.to_string()),
        engaged: false,
        engaged_by: None,
        engaged_at: None,
        released_at: None,
        reason: String::new(),
        version: 0,
    }
}
