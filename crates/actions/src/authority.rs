//! T20 U2: the seat-authority actions (SPEC_V2 §4.7;
//! `docs/plans/T20-org-charts-and-chain-of-command.md` §5–§6; issue #1136).
//!
//! Four actions — `authority.grant|revoke|list|resolve` — read and set a position's
//! `position_authority` rows. The withhold rule lives here: a grant may lower what the seat job's
//! meta-role allows (SPEC_V2 §6.7) and may never add to it, so an `allowed: true` row above the
//! meta-role is refused `409 authority_escalation_denied`. The resolver itself is
//! `conveyor_store::positions::position_decision_grant_tx`; this module is the wire's half.
//!
//! The decision-class vocabulary is open (§4.7): the **invoke gate** asks for the action's
//! declared effect (`read | write | spend | destructive`), while `positions.escalate_for` takes a
//! caller-named domain class (`approve`). A grant written at a domain class governs that class's
//! escalations; it does not fire the invoke gate.

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::invalid;
use crate::invoke::{ActionError, HandlerCtx};
use crate::positions::position_error;
use crate::spec::Effect;

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One authority row as the wire sees it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityOut {
    /// The seat.
    pub position_id: Uuid,
    /// The action the row is about.
    pub action: String,
    /// The decision class within the action.
    pub decision_class: String,
    /// `true` grants; `false` withholds.
    pub allowed: bool,
    /// The largest effect a grant carries, when one is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_effect: Option<String>,
    /// Who last changed the row.
    pub updated_by: Uuid,
    /// When the row last changed.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// `authority.grant` — set or replace one seat's authority row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityGrantIn {
    /// The seat.
    pub position_id: Uuid,
    /// The action the row is about.
    pub action: String,
    /// The decision class within the action.
    pub decision_class: String,
    /// `true` grants; `false` withholds.
    pub allowed: bool,
    /// The largest effect the grant carries; a ceiling above the meta-role is not additive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_effect: Option<String>,
}

/// `authority.revoke` — remove one row, returning the seat to its meta-role default.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityRevokeIn {
    /// The seat.
    pub position_id: Uuid,
    /// The action the row is about.
    pub action: String,
    /// The decision class within the action.
    pub decision_class: String,
}

/// The revoke's echo.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityRevokeOut {
    /// The seat.
    pub position_id: Uuid,
    /// The action whose row was removed.
    pub action: String,
    /// The decision class whose row was removed.
    pub decision_class: String,
    /// Always `true`: the delete is idempotent and reports the post-state.
    pub revoked: bool,
}

/// `authority.list` — the tenant's rows, filtered.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityListIn {
    /// The seat to filter by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_id: Option<Uuid>,
    /// The action to filter by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The decision class to filter by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_class: Option<String>,
}

/// `authority.resolve` — what one seat resolves for one action and class.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityResolveIn {
    /// The seat.
    pub position_id: Uuid,
    /// The action.
    pub action: String,
    /// The decision class.
    pub decision_class: String,
}

/// The resolved decision.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityResolutionOut {
    /// The seat.
    pub position_id: Uuid,
    /// The action.
    pub action: String,
    /// The decision class.
    pub decision_class: String,
    /// `granted | withheld | none`.
    pub decision: String,
    /// `position | delegation`, when a grant resolves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    /// The grant's effect ceiling, when it carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_effect: Option<String>,
}

// ── the rules ───────────────────────────────────────────────────────────────────────────

/// An action name: `<resource>.<verb>`, lower snake case on both sides (§4.7's CHECK).
fn validate_action_name(action: &str) -> Result<String, ActionError> {
    let mut parts = action.trim().split('.');
    let (Some(resource), Some(verb), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(invalid(
            "action",
            "invalid_value",
            "an action name is <resource>.<verb>",
        ));
    };
    let shaped = |part: &str| {
        let mut chars = part.chars();
        chars.next().is_some_and(|first| first.is_ascii_lowercase())
            && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
    };
    if !shaped(resource) || !shaped(verb) {
        return Err(invalid(
            "action",
            "invalid_value",
            "an action name is <resource>.<verb> in lower snake case",
        ));
    }
    Ok(action.trim().to_owned())
}

/// The decision class must be non-empty; the vocabulary is open (§4.7).
fn validate_decision_class(decision_class: &str) -> Result<String, ActionError> {
    let class = decision_class.trim();
    if class.is_empty() {
        return Err(invalid("decision_class", "required", "must not be empty"));
    }
    Ok(class.to_owned())
}

/// The ceiling, when named, must be an effect the engine knows.
fn validate_ceiling(max_effect: Option<&str>) -> Result<Option<String>, ActionError> {
    match max_effect {
        None => Ok(None),
        Some(text) => Effect::parse(text.trim())
            .map(|effect| Some(effect.as_str().to_owned()))
            .ok_or_else(|| {
                invalid(
                    "max_effect",
                    "invalid_value",
                    "must be read, write, spend or destructive",
                )
            }),
    }
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Set or replace one seat's authority row. A grant may lower the meta-role, never raise it.
#[crate::action(
    name = "authority.grant",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authority_grant(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthorityGrantIn,
) -> Result<AuthorityOut, ActionError> {
    let action = "authority.grant";
    let name = validate_action_name(&input.action)?;
    let class = validate_decision_class(&input.decision_class)?;
    let max_effect = validate_ceiling(input.max_effect.as_deref())?;
    if input.allowed {
        let family =
            store::positions::position_job_family_tx(&mut *tx, ctx.tenant, input.position_id)
                .await
                .map_err(|error| position_error(error, action))?;
        if let Some(role) = family.as_deref() {
            let allowed = store::job_authority::effective(&mut *tx, ctx.tenant, role, &name)
                .await
                .map_err(|error| {
                    tracing::error!(%error, seat = %input.position_id, "read the seat's meta-role");
                    ActionError::internal()
                })?;
            if !allowed {
                return Err(ActionError::new(
                    409,
                    "authority_escalation_denied",
                    format!(
                        "SPEC_V2 §4.7: the seat's job meta-role {role:?} is not granted {name}; a \
                         position grant may withhold, never add"
                    ),
                ));
            }
        }
    }
    let row = store::positions::position_authority_set_tx(
        &mut *tx,
        ctx.tenant,
        &store::positions::NewAuthority {
            position_id: input.position_id,
            action: name,
            decision_class: class,
            allowed: input.allowed,
            max_effect,
        },
        ctx.actor_id,
    )
    .await
    .map_err(|error| position_error(error, action))?;
    Ok(authority_view(&row))
}

/// Remove one authority row; the seat falls back to the meta-role default.
#[crate::action(
    name = "authority.revoke",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authority_revoke(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthorityRevokeIn,
) -> Result<AuthorityRevokeOut, ActionError> {
    let action = "authority.revoke";
    let name = validate_action_name(&input.action)?;
    let class = validate_decision_class(&input.decision_class)?;
    store::positions::position_authority_revoke_tx(
        &mut *tx,
        ctx.tenant,
        input.position_id,
        &name,
        &class,
    )
    .await
    .map_err(|error| position_error(error, action))?;
    Ok(AuthorityRevokeOut {
        position_id: input.position_id,
        action: name,
        decision_class: class,
        revoked: true,
    })
}

/// The tenant's authority rows, filtered by seat, action and class.
#[crate::action(
    name = "authority.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authority_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthorityListIn,
) -> Result<Vec<AuthorityOut>, ActionError> {
    let rows = store::positions::position_authority_list_tx(
        &mut *tx,
        ctx.tenant,
        input.position_id,
        input.action.as_deref(),
        input.decision_class.as_deref(),
    )
    .await
    .map_err(|error| position_error(error, "authority.list"))?;
    Ok(rows.iter().map(authority_view).collect())
}

/// What one seat resolves for one action and class, without changing anything.
#[crate::action(
    name = "authority.resolve",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authority_resolve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthorityResolveIn,
) -> Result<AuthorityResolutionOut, ActionError> {
    let action = "authority.resolve";
    let name = validate_action_name(&input.action)?;
    let class = validate_decision_class(&input.decision_class)?;
    let grant = store::positions::position_decision_grant_tx(
        &mut *tx,
        ctx.tenant,
        input.position_id,
        &name,
        &class,
    )
    .await
    .map_err(|error| position_error(error, action))?;
    let (decision, via) = match grant.decision {
        store::positions::PositionDecision::Granted { via } => ("granted", Some(via.to_owned())),
        store::positions::PositionDecision::Withheld => ("withheld", None),
        store::positions::PositionDecision::NoGrant => ("none", None),
    };
    Ok(AuthorityResolutionOut {
        position_id: input.position_id,
        action: name,
        decision_class: class,
        decision: decision.to_owned(),
        via,
        max_effect: grant.max_effect,
    })
}

/// One authority row as the wire sees it.
fn authority_view(row: &store::positions::AuthorityRow) -> AuthorityOut {
    AuthorityOut {
        position_id: row.position_id,
        action: row.action.clone(),
        decision_class: row.decision_class.clone(),
        allowed: row.allowed,
        max_effect: row.max_effect.clone(),
        updated_by: row.updated_by,
        updated_at: row.updated_at,
    }
}
