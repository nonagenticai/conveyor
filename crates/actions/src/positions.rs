//! T20 U1–U2: the position actions (SPEC_V2 §4.7;
//! `docs/plans/T20-org-charts-and-chain-of-command.md` §5–§6, §8 U1–U2; issues #1130, #1136).
//!
//! Ten actions — `positions.create|update|close|get|list|chart` (U1) and
//! `chain|escalate_for|delegate|revoke_delegation` (U2). The graph rules (the scope shape, the
//! breadth rule, the cycle refusal, the vacancy rule) and the computed escalation live in
//! `conveyor_store::positions`; this module trims the wire input, maps `scope_id` onto the typed
//! column its kind names, and maps every refusal to its code. The messages, threads and queues
//! stay U4's and are not registered here.
//!
//! `chart` returns the graph and the RACI letters over its scope in one response; the overlay is
//! read from the assignment rows `raci.*` writes, never a second store.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;
use store::positions::PositionStoreError;

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One ancestor of a seat: its distance up the command edge.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AncestorOut {
    /// The ancestor seat.
    pub position_id: Uuid,
    /// 1 = the seat's direct parent.
    pub depth: i32,
}

/// One seat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PositionOut {
    /// Row id.
    pub id: Uuid,
    /// `line | change`.
    pub chain: String,
    /// `tenant | department | portfolio | programme | project | work_package | capability`.
    pub scope_kind: String,
    /// The scope row; absent for the tenant seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
    /// The job the seat is, when it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<Uuid>,
    /// The one command edge, or absent at a chain's root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_position_id: Option<Uuid>,
    /// The holder; absent = vacant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_user_id: Option<Uuid>,
    /// The executor binding, when the seat is executed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_id: Option<Uuid>,
    /// Display title.
    pub title: String,
    /// `open | active | closed`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
    /// The seat's ancestors, nearest first (empty on the list and chart reads).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ancestors: Vec<AncestorOut>,
    /// The seat's delegations, newest first, with their windows (empty on the list and chart
    /// reads).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delegations: Vec<DelegationOut>,
}

/// One chart edge.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EdgeOut {
    /// The commanding seat.
    pub parent_id: Uuid,
    /// The commanded seat.
    pub child_id: Uuid,
}

/// One RACI letter over the chart's scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OverlayOut {
    /// The seat that carries the letter.
    pub position_id: Uuid,
    /// `R | A | C | I`.
    pub letter: String,
    /// The subject kind (the chart's scope kind).
    pub subject_kind: String,
    /// The subject row (the chart's scope row).
    pub subject_id: Uuid,
}

/// The graph at one scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChartOut {
    /// The scope the chart was read at.
    pub scope_kind: String,
    /// The scope row; absent for the tenant chart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
    /// The seats in the scope.
    pub nodes: Vec<PositionOut>,
    /// The command edges among the nodes.
    pub edges: Vec<EdgeOut>,
    /// The RACI letters the seats carry over the chart's scope, read in the same action.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overlay: Vec<OverlayOut>,
}

/// `positions.create` — one seat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PositionCreateIn {
    /// `line` (tenant → department → job) or `change` (tenant → programme → project → work
    /// package).
    pub chain: String,
    /// `tenant | department | portfolio | programme | project | work_package | capability`.
    pub scope_kind: String,
    /// The scope row the seat serves; absent only for a tenant seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
    /// The job the seat is, when it is one (§4.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<Uuid>,
    /// The command edge, when the seat is not a root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_position_id: Option<Uuid>,
    /// The holder; absent = vacant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_user_id: Option<Uuid>,
    /// The executor binding, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_id: Option<Uuid>,
    /// Display title.
    pub title: String,
    /// Free metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `positions.update` — the mutable half of one seat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PositionUpdateIn {
    /// The seat id.
    pub id: Uuid,
    /// The version the caller last saw.
    pub version: i64,
    /// New title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New status (`open | active | closed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// New metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
    /// A new holder (set only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_user_id: Option<Uuid>,
    /// A new parent edge (set only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_position_id: Option<Uuid>,
}

/// `positions.close` — close one seat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PositionCloseIn {
    /// The seat id.
    pub id: Uuid,
    /// The version the caller last saw.
    pub version: i64,
}

/// `positions.get` — one seat and its ancestors.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PositionIdIn {
    /// The seat id.
    pub id: Uuid,
}

/// `positions.list` — the seats of the tenant, filtered.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PositionListIn {
    /// `line | change`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain: Option<String>,
    /// The scope kind to filter by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_kind: Option<String>,
    /// The scope row to filter by; requires `scope_kind`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
    /// `open | active | closed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// `positions.chart` — the graph at one scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChartIn {
    /// `tenant | department | portfolio | value_stream | programme | tranche | project | team |
    /// work_package | capability`.
    #[schemars(extend("enum" = [
        "tenant",
        "department",
        "portfolio",
        "value_stream",
        "programme",
        "tranche",
        "project",
        "team",
        "work_package",
        "capability"
    ]))]
    pub scope_kind: String,
    /// The scope row; absent only for the tenant chart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<Uuid>,
}

/// `positions.escalate_for` — resolve the lowest ancestor holding one decision class.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EscalateForIn {
    /// The seat the decision starts from.
    pub position_id: Uuid,
    /// The decision class the escalation resolves.
    pub decision_class: String,
}

/// The resolved escalation.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EscalationOut {
    /// The seat the resolution started from.
    pub position_id: Uuid,
    /// The class that was resolved.
    pub decision_class: String,
    /// The lowest ancestor holding the class.
    pub ancestor_id: Uuid,
    /// 1 = the seat's direct parent.
    pub depth: i32,
}

/// `positions.delegate` — lend a seat's authority for one class, for a mandatory window.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DelegateIn {
    /// The seat whose authority moves.
    pub position_id: Uuid,
    /// The member the authority is lent to.
    pub to_user_id: Uuid,
    /// The authority class moved.
    pub authority_class: String,
    /// When the delegation starts.
    pub starts_at: DateTime<Utc>,
    /// When it lapses; must be after `starts_at`.
    pub ends_at: DateTime<Utc>,
}

/// `positions.revoke_delegation` — end one delegation early.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RevokeDelegationIn {
    /// The delegation row.
    pub id: Uuid,
}

/// One delegation as the wire sees it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DelegationOut {
    /// Row id.
    pub id: Uuid,
    /// The seat whose authority moves.
    pub position_id: Uuid,
    /// The user the seat's authority belongs to.
    pub from_user_id: Uuid,
    /// The user it is lent to.
    pub to_user_id: Uuid,
    /// The authority class moved.
    pub authority_class: String,
    /// When it starts.
    pub starts_at: DateTime<Utc>,
    /// When it lapses.
    pub ends_at: DateTime<Utc>,
    /// Set when revoked explicitly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Create one seat.
#[crate::action(
    name = "positions.create",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PositionCreateIn,
) -> Result<PositionOut, ActionError> {
    let title = input.title.trim().to_owned();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let chain = validate_chain(&input.chain)?;
    let scope = ScopeColumns::parse(&input.scope_kind, input.scope_id)?;
    let row = store::positions::position_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::positions::NewPosition {
            chain,
            scope_kind: input.scope_kind.trim().to_owned(),
            department_id: scope.department_id,
            portfolio_id: scope.portfolio_id,
            value_stream_id: scope.value_stream_id,
            programme_id: scope.programme_id,
            tranche_id: scope.tranche_id,
            project_id: scope.project_id,
            team_id: scope.team_id,
            work_package_id: scope.work_package_id,
            capability_id: scope.capability_id,
            job_id: input.job_id,
            parent_position_id: input.parent_position_id,
            holder_user_id: input.holder_user_id,
            binding_id: input.binding_id,
            title,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| position_error(error, "positions.create"))?;
    position_detail(&mut *tx, ctx.tenant, &row, "positions.create").await
}

/// Update the mutable half of a seat.
#[crate::action(
    name = "positions.update",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PositionUpdateIn,
) -> Result<PositionOut, ActionError> {
    let title = input.title.map(|title| title.trim().to_owned());
    if title.as_deref().is_some_and(str::is_empty) {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if let Some(status) = input.status.as_deref() {
        validate_status(status)?;
    }
    let patch = store::positions::PositionPatch {
        title,
        status: input.status.map(|status| status.trim().to_owned()),
        meta: input.meta,
        holder_user_id: input.holder_user_id,
        parent_position_id: input.parent_position_id,
    };
    let row =
        store::positions::position_update_tx(&mut *tx, ctx.tenant, input.id, input.version, &patch)
            .await
            .map_err(|error| position_error(error, "positions.update"))?;
    position_detail(&mut *tx, ctx.tenant, &row, "positions.update").await
}

/// Close one seat.
#[crate::action(
    name = "positions.close",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PositionCloseIn,
) -> Result<PositionOut, ActionError> {
    let row = store::positions::position_close_tx(&mut *tx, ctx.tenant, input.id, input.version)
        .await
        .map_err(|error| position_error(error, "positions.close"))?;
    position_detail(&mut *tx, ctx.tenant, &row, "positions.close").await
}

/// Read one seat and its chain of command.
#[crate::action(
    name = "positions.get",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PositionIdIn,
) -> Result<PositionOut, ActionError> {
    let row = store::positions::position_get_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| position_error(error, "positions.get"))?;
    position_detail(&mut *tx, ctx.tenant, &row, "positions.get").await
}

/// Every seat of the tenant, filtered.
#[crate::action(
    name = "positions.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PositionListIn,
) -> Result<Vec<PositionOut>, ActionError> {
    if let Some(status) = input.status.as_deref() {
        validate_status(status)?;
    }
    if let Some(chain) = input.chain.as_deref() {
        validate_chain(chain)?;
    }
    let rows = store::positions::positions_list_tx(
        &mut *tx,
        ctx.tenant,
        input.chain.as_deref(),
        input.scope_kind.as_deref(),
        input.scope_id,
        input.status.as_deref(),
    )
    .await
    .map_err(|error| position_error(error, "positions.list"))?;
    Ok(rows.iter().map(position_view).collect())
}

/// The graph at one scope.
#[crate::action(
    name = "positions.chart",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_chart(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChartIn,
) -> Result<ChartOut, ActionError> {
    let scope_kind = input.scope_kind.trim().to_owned();
    if scope_kind != "tenant" && input.scope_id.is_none() {
        return Err(invalid(
            "scope_id",
            "required",
            "a non-tenant chart names its scope row",
        ));
    }
    if scope_kind == "tenant" && input.scope_id.is_some() {
        return Err(invalid(
            "scope_id",
            "invalid_value",
            "the tenant chart names no scope row",
        ));
    }
    let chart = store::positions::position_chart_tx(
        &mut *tx,
        ctx.tenant,
        &store::positions::ChartScope {
            scope_kind: scope_kind.clone(),
            scope_id: input.scope_id,
        },
    )
    .await
    .map_err(|error| position_error(error, "positions.chart"))?;
    Ok(ChartOut {
        scope_kind,
        scope_id: input.scope_id,
        nodes: chart.nodes.iter().map(position_view).collect(),
        edges: chart
            .edges
            .iter()
            .map(|edge| EdgeOut {
                parent_id: edge.parent_id,
                child_id: edge.child_id,
            })
            .collect(),
        overlay: chart
            .overlay
            .into_iter()
            .map(|row| OverlayOut {
                position_id: row.position_id,
                letter: row.letter,
                subject_kind: row.subject_kind,
                subject_id: row.subject_id,
            })
            .collect(),
    })
}

/// The chain of one seat: the seat and its ancestors, nearest first.
#[crate::action(
    name = "positions.chain",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_chain(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PositionIdIn,
) -> Result<PositionOut, ActionError> {
    let row = store::positions::position_get_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| position_error(error, "positions.chain"))?;
    position_detail(&mut *tx, ctx.tenant, &row, "positions.chain").await
}

/// The computed escalation: the lowest ancestor holding a decision class, or a typed refusal.
#[crate::action(
    name = "positions.escalate_for",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_escalate_for(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EscalateForIn,
) -> Result<EscalationOut, ActionError> {
    let decision_class = input.decision_class.trim();
    if decision_class.is_empty() {
        return Err(invalid("decision_class", "required", "must not be empty"));
    }
    let resolved = store::positions::position_escalate_tx(
        &mut *tx,
        ctx.tenant,
        input.position_id,
        decision_class,
    )
    .await
    .map_err(|error| position_error(error, "positions.escalate_for"))?;
    let (ancestor_id, depth) = match resolved {
        Some(found) => found,
        None => {
            let root = store::positions::position_root_tx(&mut *tx, ctx.tenant, input.position_id)
                .await
                .map_err(|error| position_error(error, "positions.escalate_for"))?;
            return Err(ActionError::new(
                409,
                "no_authority_in_chain",
                format!(
                    "decision class {decision_class} has no holder in the chain of {} whose root \
                     is {root}",
                    input.position_id
                ),
            ));
        }
    };
    Ok(EscalationOut {
        position_id: input.position_id,
        decision_class: decision_class.to_owned(),
        ancestor_id,
        depth,
    })
}

/// Lend a seat's authority for one class. The window is mandatory; the `from` is the holder.
#[crate::action(
    name = "positions.delegate",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_delegate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DelegateIn,
) -> Result<DelegationOut, ActionError> {
    let seat = store::positions::position_get_tx(&mut *tx, ctx.tenant, input.position_id)
        .await
        .map_err(|error| position_error(error, "positions.delegate"))?;
    let from_user_id = seat.holder_user_id.ok_or_else(|| {
        ActionError::new(
            409,
            "position_vacant",
            "the seat has no holder to delegate from",
        )
    })?;
    if seat.status != "active" {
        return Err(ActionError::new(
            409,
            "position_not_active",
            format!(
                "seat {} is {}; only an active seat delegates",
                seat.id, seat.status
            ),
        ));
    }
    let authority_class = input.authority_class.trim();
    if authority_class.is_empty() {
        return Err(invalid("authority_class", "required", "must not be empty"));
    }
    if ctx.actor_id != from_user_id {
        return Err(ActionError::new(
            403,
            "not_seat_holder",
            format!(
                "seat {} is held by {from_user_id}; a delegation is the holder's act",
                seat.id
            ),
        ));
    }
    let row = store::positions::position_delegation_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::positions::NewDelegation {
            position_id: seat.id,
            from_user_id,
            to_user_id: input.to_user_id,
            authority_class: authority_class.to_owned(),
            starts_at: input.starts_at,
            ends_at: input.ends_at,
        },
    )
    .await
    .map_err(|error| position_error(error, "positions.delegate"))?;
    Ok(delegation_view(&row))
}

/// End one delegation early. A replay returns the same row with the original `revoked_at`.
#[crate::action(
    name = "positions.revoke_delegation",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn positions_revoke_delegation(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RevokeDelegationIn,
) -> Result<DelegationOut, ActionError> {
    let action = "positions.revoke_delegation";
    let delegation = store::positions::position_delegation_get_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| position_error(error, action))?;
    if ctx.actor_id != delegation.from_user_id {
        return Err(ActionError::new(
            403,
            "not_seat_holder",
            format!(
                "delegation {} belongs to {}; only the delegating holder may revoke it",
                delegation.id, delegation.from_user_id
            ),
        ));
    }
    let row = store::positions::position_delegation_revoke_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| position_error(error, action))?;
    Ok(delegation_view(&row))
}

// ── the wire's mapping ──────────────────────────────────────────────────────────────────

/// The typed scope columns the wire's `scope_id` maps onto.
#[derive(Clone, Copy, Debug, Default)]
struct ScopeColumns {
    department_id: Option<Uuid>,
    portfolio_id: Option<Uuid>,
    value_stream_id: Option<Uuid>,
    programme_id: Option<Uuid>,
    tranche_id: Option<Uuid>,
    project_id: Option<Uuid>,
    team_id: Option<Uuid>,
    work_package_id: Option<Uuid>,
    capability_id: Option<Uuid>,
}

impl ScopeColumns {
    /// Map one wire `scope_id` onto the column its kind names.
    fn parse(scope_kind: &str, scope_id: Option<Uuid>) -> Result<Self, ActionError> {
        let mut columns = ScopeColumns::default();
        match scope_kind.trim() {
            "tenant" => {
                if scope_id.is_some() {
                    return Err(invalid(
                        "scope_id",
                        "invalid_value",
                        "a tenant seat names no scope row",
                    ));
                }
            }
            "department" => columns.department_id = Some(required_scope(scope_id)?),
            "portfolio" => columns.portfolio_id = Some(required_scope(scope_id)?),
            "value_stream" => columns.value_stream_id = Some(required_scope(scope_id)?),
            "programme" => columns.programme_id = Some(required_scope(scope_id)?),
            "tranche" => columns.tranche_id = Some(required_scope(scope_id)?),
            "project" => columns.project_id = Some(required_scope(scope_id)?),
            "team" => columns.team_id = Some(required_scope(scope_id)?),
            "work_package" => columns.work_package_id = Some(required_scope(scope_id)?),
            "capability" => columns.capability_id = Some(required_scope(scope_id)?),
            _ => {
                return Err(invalid(
                    "scope_kind",
                    "invalid_value",
                    "must be tenant, department, portfolio, value_stream, programme, tranche, \
                     project, team, work_package or capability",
                ));
            }
        }
        Ok(columns)
    }
}

/// The scope row a non-tenant kind names.
fn required_scope(scope_id: Option<Uuid>) -> Result<Uuid, ActionError> {
    scope_id.ok_or_else(|| {
        invalid(
            "scope_id",
            "required",
            "this scope_kind names its scope row",
        )
    })
}

/// The chain vocabulary.
fn validate_chain(chain: &str) -> Result<String, ActionError> {
    match chain.trim() {
        "line" => Ok("line".to_owned()),
        "change" => Ok("change".to_owned()),
        _ => Err(invalid("chain", "invalid_value", "must be line or change")),
    }
}

/// The seat-status vocabulary.
fn validate_status(status: &str) -> Result<(), ActionError> {
    match status.trim() {
        "open" | "active" | "closed" => Ok(()),
        _ => Err(invalid(
            "status",
            "invalid_value",
            "must be open, active or closed",
        )),
    }
}

/// One delegation as the wire sees it.
fn delegation_view(row: &store::positions::DelegationRow) -> DelegationOut {
    DelegationOut {
        id: row.id,
        position_id: row.position_id,
        from_user_id: row.from_user_id,
        to_user_id: row.to_user_id,
        authority_class: row.authority_class.clone(),
        starts_at: row.starts_at,
        ends_at: row.ends_at,
        revoked_at: row.revoked_at,
        created_at: row.created_at,
    }
}

/// One row as the wire sees it, without its ancestors.
fn position_view(row: &store::positions::PositionRow) -> PositionOut {
    PositionOut {
        id: row.id,
        chain: row.chain.clone(),
        scope_kind: row.scope_kind.clone(),
        scope_id: row.scope_id(),
        job_id: row.job_id,
        parent_position_id: row.parent_position_id,
        holder_user_id: row.holder_user_id,
        binding_id: row.binding_id,
        title: row.title.clone(),
        status: row.status.clone(),
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
        ancestors: Vec::new(),
        delegations: Vec::new(),
    }
}

/// One row with its `chain_of_command` ancestors and delegations filled in.
async fn position_detail(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    row: &store::positions::PositionRow,
    action: &str,
) -> Result<PositionOut, ActionError> {
    let mut out = position_view(row);
    out.ancestors = store::positions::position_ancestors_tx(&mut *conn, row.id)
        .await
        .map_err(|error| position_error(error, action))?
        .into_iter()
        .map(|(position_id, depth)| AncestorOut { position_id, depth })
        .collect();
    out.delegations = store::positions::position_delegations_tx(&mut *conn, tenant, row.id)
        .await
        .map_err(|error| position_error(error, action))?
        .iter()
        .map(delegation_view)
        .collect();
    Ok(out)
}

/// Map every store refusal to its code.
pub(crate) fn position_error(error: PositionStoreError, action: &str) -> ActionError {
    match error {
        PositionStoreError::Database(error) => store_error(error, action),
        PositionStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        PositionStoreError::InvalidScope(detail) => invalid("scope_id", "invalid_value", detail),
        PositionStoreError::InvalidWindow => invalid(
            "ends_at",
            "invalid_value",
            "ends_at must be after starts_at",
        ),
        PositionStoreError::ScopeViolation(detail) => {
            ActionError::new(422, "position_scope_violation", detail.to_owned()).with_errors(vec![
                FieldError {
                    field: "parent_position_id".to_owned(),
                    code: "position_scope_violation".to_owned(),
                    detail: detail.to_owned(),
                },
            ])
        }
        PositionStoreError::Cycle => {
            ActionError::new(422, "position_cycle", "the parent edge would close a loop")
                .with_errors(vec![FieldError {
                    field: "parent_position_id".to_owned(),
                    code: "position_cycle".to_owned(),
                    detail: "the new parent is the seat itself or one of its descendants"
                        .to_owned(),
                }])
        }
        PositionStoreError::Vacant => {
            ActionError::new(409, "position_vacant", "the seat has no holder")
        }
        PositionStoreError::VersionMismatch => {
            ActionError::precondition("the position moved; re-read it and retry")
        }
    }
}
