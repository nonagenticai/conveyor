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

use crate::board::events::{RawEvent, append_raw_event};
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
            // The seat's meta-role may not widen what the action's own effect class permits; the
            // class is the registry's, not the seat's decision class string.
            let above_write = crate::registry()
                .get(&name)
                .map(|spec| spec.effect.rank() > crate::spec::Effect::Write.rank())
                .unwrap_or(false);
            let allowed = store::job_authority::effective(
                &mut *tx,
                ctx.tenant,
                role,
                &name,
                above_write,
            )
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

// ── P4b: capability autonomy ───────────────────────────────────────────────────────────────

/// `authority.autonomy` — what the autonomy ladder resolves to for one capability scope.
///
/// The order is the ladder (SPEC_V2 §4.7, D91): an explicit meta-role deny wins (`prohibited`);
/// then the effective ceiling — the strictest of the `capability_autonomy` ceiling (programme
/// row else tenant default, when a row exists), `programme.autonomy_ceiling` and
/// `project.autonomy_ceiling` (`off` when nothing is set anywhere) — wins; then, absent a grant
/// above `write`, the ladder stops at `assist`; only a meta-role grant above `write` lets the
/// ceiling's own `assist | approval | automatic` stand.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityAutonomyIn {
    /// The capability whose scope is asked about.
    pub capability_id: Uuid,
    /// The programme whose ceiling overrides the tenant default, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// The project whose `autonomy_ceiling` (and programme's) narrows the result, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
}

/// The resolved autonomy mode and why it resolved that way.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityAutonomyOut {
    /// The capability asked about.
    pub capability_id: Uuid,
    /// The programme scope, when one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// The project scope, when one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// `prohibited | off | assist | approval | automatic`.
    pub mode: String,
    /// `deny | ceiling | grant`.
    pub decided_by: String,
    /// The effective ceiling (`off` unless a stored or scope ceiling stands).
    pub ceiling: String,
}

/// The approval target for `authority.autonomy_set` (#2377, S4.2): the dial whose ceiling moves —
/// a capability (`capability/{id}/autonomy`) or a programme/project scope
/// (`programme/{id}/autonomy`, `project/{id}/autonomy`). The two paths are mutually exclusive.
fn target_autonomy_set(input: &AuthorityAutonomySetIn) -> Result<String, String> {
    if input.scope_kind.is_some() || input.scope_id.is_some() {
        if input.capability_id.is_some() {
            return Err(
                "name either capability_id or scope_kind with scope_id, not both".to_owned(),
            );
        }
        let kind = input
            .scope_kind
            .as_deref()
            .map(str::trim)
            .ok_or_else(|| "scope_kind is required with scope_id".to_owned())?;
        let scope = store::autonomy::AutonomyScope::parse(kind)
            .ok_or_else(|| "scope_kind must be programme or project".to_owned())?;
        let id = input
            .scope_id
            .ok_or_else(|| "scope_id is required with scope_kind".to_owned())?;
        return Ok(format!("{}/{id}/autonomy", scope.as_str()));
    }
    let id = input
        .capability_id
        .ok_or_else(|| "capability_id or scope_kind with scope_id is required".to_owned())?;
    Ok(format!("capability/{id}/autonomy"))
}

/// The approval target for `authority.halt_set` (#2377): the tenant's halt control.
fn target_halt_set(_input: &AuthorityHaltSetIn) -> Result<String, String> {
    Ok("tenant/halt".to_owned())
}

/// `authority.autonomy_set` — set a capability scope's ceiling, or a programme/project scope's
/// ceiling (S4.2 / D91).
///
/// Exactly one path is named: the existing `capability_id` path writes `capability_autonomy`
/// (with an optional `programme_id` override), while `scope_kind` + `scope_id` write the
/// programme's or project's own `autonomy_ceiling` column. Naming neither or both is a `422`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityAutonomySetIn {
    /// The capability whose ceiling is being set. Mutually exclusive with `scope_kind`/`scope_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
    /// The programme scope, when the ceiling is a programme override (capability path only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// The scope whose own ceiling is set: `programme | project` (mutually exclusive with
    /// `capability_id`; `scope_id` is then required).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_kind: Option<String>,
    /// The programme or project the scope-level ceiling applies to (`scope_kind` path only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
    /// `off | assist | approval | automatic`.
    pub ceiling: String,
    /// The version the caller read, for optimistic concurrency (the `capability_autonomy` row's
    /// version on the capability path, the programme/project row's version on the scope path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

/// The stored ceiling, echoed.
///
/// The capability path keeps its original shape (`capability_id`, optional `programme_id`,
/// `ceiling`, `version`); a scope write carries `scope_kind` + `scope_id` instead and omits
/// `capability_id`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityAutonomySetOut {
    /// The capability (capability path only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
    /// The programme scope, when the ceiling is a programme override (capability path only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// `programme | project` (scope path only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_kind: Option<String>,
    /// The programme or project whose ceiling was written (scope path only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
    /// The stored ceiling.
    pub ceiling: String,
    /// The row's version after the write.
    pub version: i64,
}

/// The ceilings the `capability_autonomy.ceiling` column accepts.
const AUTONOMY_CEILINGS: [&str; 4] = ["off", "assist", "approval", "automatic"];

/// Map a capability-store failure to the wire problem.
fn capability_error(error: store::capability::CapabilityStoreError, action: &str) -> ActionError {
    use store::capability::CapabilityStoreError;
    match error {
        CapabilityStoreError::UnknownCeiling(_) => invalid(
            "ceiling",
            "invalid_value",
            "must be off, assist, approval or automatic",
        ),
        CapabilityStoreError::VersionMismatch { .. } => ActionError::new(
            412,
            "precondition_failed",
            "the ceiling moved on since the caller read it".to_owned(),
        ),
        CapabilityStoreError::NotFound => ActionError::resource_not_found("such capability"),
        other => {
            tracing::error!(%other, action, "capability store failure");
            ActionError::internal()
        }
    }
}

/// Map an autonomy-store failure on a programme/project scope write to the wire problem.
fn scope_ceiling_error(
    error: store::capability::CapabilityStoreError,
    action: &str,
    scope: store::autonomy::AutonomyScope,
) -> ActionError {
    use store::capability::CapabilityStoreError;
    match error {
        CapabilityStoreError::UnknownCeiling(_) => invalid(
            "ceiling",
            "invalid_value",
            "must be off, assist, approval or automatic",
        ),
        CapabilityStoreError::VersionMismatch { .. } => ActionError::new(
            412,
            "precondition_failed",
            "the ceiling moved on since the caller read it".to_owned(),
        ),
        CapabilityStoreError::NotFound => ActionError::resource_not_found(match scope {
            store::autonomy::AutonomyScope::Programme => "such programme",
            store::autonomy::AutonomyScope::Project => "such project",
        }),
        other => {
            tracing::error!(%other, action, "autonomy scope store failure");
            ActionError::internal()
        }
    }
}

/// Resolve the autonomy ladder for one capability scope.
#[crate::action(
    name = "authority.autonomy",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authority_autonomy(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthorityAutonomyIn,
) -> Result<AuthorityAutonomyOut, ActionError> {
    let action = "authority.autonomy";
    // (a) the capability must exist, and its patterns govern which rows apply.
    let capability =
        store::capability::get_capability_tx(&mut *tx, ctx.tenant, input.capability_id)
            .await
            .map_err(|error| capability_error(error, action))?;
    if capability.is_none() {
        return Err(ActionError::resource_not_found("such capability"));
    }
    let patterns =
        store::capability::capability_patterns_tx(&mut *tx, ctx.tenant, input.capability_id)
            .await
            .map_err(|error| capability_error(error, action))?;
    let rows = store::job_authority::list(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read the tenant's job authority matrix");
            ActionError::internal()
        })?;

    // (b) an explicit deny is `prohibited` only when it is the last word for a covered action:
    // a deny alongside an allow for the same action (another meta-role's grant) is not a
    // capability-wide prohibition. Without this grouping, one role's deny would suppress the
    // whole capability for every role.
    let mut by_action: std::collections::HashMap<&str, (bool, bool)> =
        std::collections::HashMap::new();
    for row in &rows {
        if store::capability::best_pattern(&patterns, &row.action).is_some() {
            let cell = by_action
                .entry(row.action.as_str())
                .or_insert((false, false));
            if row.allowed {
                cell.0 = true;
            } else {
                cell.1 = true;
            }
        }
    }
    let denied = by_action
        .values()
        .any(|(allowed, denied)| *denied && !*allowed);
    if denied {
        return Ok(AuthorityAutonomyOut {
            capability_id: input.capability_id,
            programme_id: input.programme_id,
            project_id: input.project_id,
            mode: "prohibited".to_owned(),
            decided_by: "deny".to_owned(),
            ceiling: "off".to_owned(),
        });
    }

    // (c) the effective ceiling: the strictest of the capability ceiling (programme row else
    // tenant default, when a row exists), `programme.autonomy_ceiling` and
    // `project.autonomy_ceiling`. A scope ceiling only narrows. Unset everywhere keeps today's
    // `off` default.
    let effective = store::autonomy::effective_ceiling_tx(
        &mut *tx,
        ctx.tenant,
        Some(input.capability_id),
        input.programme_id,
        input.project_id,
    )
    .await
    .map_err(|error| capability_error(error, action))?;
    let ceiling = effective
        .map(|level| level.as_str().to_owned())
        .unwrap_or_else(|| "off".to_owned());
    if ceiling == "off" {
        return Ok(AuthorityAutonomyOut {
            capability_id: input.capability_id,
            programme_id: input.programme_id,
            project_id: input.project_id,
            mode: "off".to_owned(),
            decided_by: "ceiling".to_owned(),
            ceiling,
        });
    }

    // (d) only a grant above `write`, matching a pattern, lifts the ladder past `assist`.
    let registry = crate::registry();
    let above_write = rows.iter().any(|row| {
        row.allowed
            && store::capability::best_pattern(&patterns, &row.action).is_some()
            && registry
                .get(&row.action)
                .map(|spec| spec.effect.rank() > Effect::Write.rank())
                .unwrap_or(false)
    });
    if !above_write {
        return Ok(AuthorityAutonomyOut {
            capability_id: input.capability_id,
            programme_id: input.programme_id,
            project_id: input.project_id,
            mode: "assist".to_owned(),
            decided_by: "grant".to_owned(),
            ceiling,
        });
    }

    // (e) the stored ceiling stands.
    let mode = match ceiling.as_str() {
        "approval" => "approval",
        "automatic" => "automatic",
        _ => "assist",
    };
    // #2377 P5b: a tenant halt de-escalates an otherwise `automatic` mode to `approval`. The
    // explicit deny above still wins, and a mode below `automatic` is never raised by the halt.
    let halt = store::halt::get_halt_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read the tenant halt");
            ActionError::internal()
        })?;
    if halt.is_some() && mode == "automatic" {
        return Ok(AuthorityAutonomyOut {
            capability_id: input.capability_id,
            programme_id: input.programme_id,
            project_id: input.project_id,
            mode: "approval".to_owned(),
            decided_by: "halt".to_owned(),
            ceiling,
        });
    }
    Ok(AuthorityAutonomyOut {
        capability_id: input.capability_id,
        programme_id: input.programme_id,
        project_id: input.project_id,
        mode: mode.to_owned(),
        decided_by: "ceiling".to_owned(),
        ceiling,
    })
}

/// Set one capability scope's autonomy ceiling, or one programme/project scope's ceiling
/// (S4.2 / D91). Admin-only; the vocabulary is validated first.
#[crate::action(
    name = "authority.autonomy_set",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    approval_target = "target_autonomy_set",
    tenancy = "tenant"
)]
async fn authority_autonomy_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthorityAutonomySetIn,
) -> Result<AuthorityAutonomySetOut, ActionError> {
    let action = "authority.autonomy_set";
    if ctx.role != conveyor_auth::Role::Admin {
        return Err(ActionError::new(
            403,
            "admin_required",
            "authority.autonomy_set is admin-only".to_owned(),
        ));
    }
    let ceiling = input.ceiling.trim().to_owned();
    if !AUTONOMY_CEILINGS.contains(&ceiling.as_str()) {
        return Err(invalid(
            "ceiling",
            "invalid_value",
            "must be off, assist, approval or automatic",
        ));
    }

    // Exactly one path: a capability's ceiling or a programme/project scope's own ceiling.
    let has_scope = input.scope_kind.is_some() || input.scope_id.is_some();
    if has_scope {
        if input.capability_id.is_some() {
            return Err(invalid(
                "scope_kind",
                "invalid_value",
                "name either capability_id or scope_kind with scope_id, not both",
            ));
        }
        let kind = input.scope_kind.as_deref().map(str::trim).ok_or_else(|| {
            invalid(
                "scope_kind",
                "required",
                "scope_kind is required with scope_id",
            )
        })?;
        let id = input.scope_id.ok_or_else(|| {
            invalid(
                "scope_id",
                "required",
                "scope_id is required with scope_kind",
            )
        })?;
        let scope = store::autonomy::AutonomyScope::parse(kind).ok_or_else(|| {
            invalid(
                "scope_kind",
                "invalid_value",
                "must be programme or project",
            )
        })?;
        let record = store::autonomy::set_scope_ceiling_tx(
            &mut *tx,
            ctx.tenant,
            scope,
            id,
            &ceiling,
            input.version,
        )
        .await
        .map_err(|error| scope_ceiling_error(error, action, scope))?;
        return Ok(AuthorityAutonomySetOut {
            capability_id: None,
            programme_id: None,
            scope_kind: Some(record.scope_kind),
            scope_id: Some(record.scope_id),
            ceiling: record.ceiling,
            version: record.version,
        });
    }

    let capability_id = input.capability_id.ok_or_else(|| {
        invalid(
            "capability_id",
            "required",
            "name capability_id or scope_kind with scope_id",
        )
    })?;
    let record = store::autonomy::set_ceiling_tx(
        &mut *tx,
        ctx.tenant,
        capability_id,
        input.programme_id,
        &ceiling,
        input.version,
    )
    .await
    .map_err(|error| capability_error(error, action))?;
    Ok(AuthorityAutonomySetOut {
        capability_id: Some(record.capability_id),
        programme_id: record.programme_id,
        scope_kind: None,
        scope_id: None,
        ceiling: record.ceiling,
        version: record.version,
    })
}

// ── P5b: the tenant halt ─────────────────────────────────────────────────────────────────

/// `authority.halt_set` — halt the tenant, or release it. Admin-only.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityHaltSetIn {
    /// `true` halts the tenant; `false` releases it.
    pub halted: bool,
    /// Why; a halt needs a non-blank reason.
    pub reason: String,
}

/// The tenant's halt state after the call.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthorityHaltOut {
    /// Whether the tenant is halted after the call.
    pub halted: bool,
    /// When the tenant was first halted, while halted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halted_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Why the tenant is halted, while halted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The halt row's version, while halted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

/// Map a halt-store failure to the wire problem.
fn halt_error(error: store::halt::HaltStoreError, action: &str) -> ActionError {
    use store::halt::HaltStoreError;
    match error {
        HaltStoreError::BlankReason => invalid("reason", "required", "a halt needs a reason"),
        HaltStoreError::Database(error) => {
            tracing::error!(%error, action, "tenant halt store failure");
            ActionError::internal()
        }
    }
}

/// Halt the tenant, or release it, and append the one audit event.
#[crate::action(
    name = "authority.halt_set",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    approval_target = "target_halt_set",
    tenancy = "tenant"
)]
async fn authority_halt_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthorityHaltSetIn,
) -> Result<AuthorityHaltOut, ActionError> {
    let action = "authority.halt_set";
    if ctx.role != conveyor_auth::Role::Admin {
        return Err(ActionError::new(
            403,
            "admin_required",
            "authority.halt_set is admin-only".to_owned(),
        ));
    }
    let output = if input.halted {
        if input.reason.trim().is_empty() {
            return Err(invalid("reason", "required", "a halt needs a reason"));
        }
        let row = store::halt::set_halt_tx(&mut *tx, ctx.tenant, Some(ctx.actor_id), &input.reason)
            .await
            .map_err(|error| halt_error(error, action))?;
        AuthorityHaltOut {
            halted: true,
            halted_at: Some(row.halted_at),
            reason: Some(row.reason),
            version: Some(row.version),
        }
    } else {
        store::halt::clear_halt_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| halt_error(error, action))?;
        AuthorityHaltOut {
            halted: false,
            halted_at: None,
            reason: None,
            version: None,
        }
    };
    let payload = serde_json::json!({
        "halted": input.halted,
        "reason": input.reason,
        "actor_id": ctx.actor_id,
    });
    append_raw_event(
        &mut *tx,
        &ctx,
        &RawEvent {
            topic: format!("tenant_halt:{}", ctx.tenant.as_uuid()),
            board_id: None,
            aggregate_type: "tenant_halt",
            aggregate_id: ctx.tenant.as_uuid(),
            event_type: if input.halted {
                "authority.halted"
            } else {
                "authority.released"
            },
            payload: payload.clone(),
            data: payload,
            prev_data: serde_json::Value::Null,
        },
    )
    .await?;
    Ok(output)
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
