#![forbid(unsafe_code)]
//! M6 G1–G3 derived governance reads (local source; preflight pending; live-pending).
//!
//! Three read-only actions, each a projection over existing conveyor rows — no new table, no
//! Twenty or growth runtime:
//!
//! * `governance.agent_raci` — **G1**. An agent is named by its principal (`app_user` with kind
//!   `agent`/`service`) or by its configured executor (`capability_agent`). The seats that hold
//!   or bind it are read (`position.holder_user_id`, `position.binding_id -> job_binding`), then
//!   the `raci_assignment` letters those seats carry. No `agent` subject kind is added.
//! * `governance.capability_matrix` — **G2**. The tenant-editable matrix is derived from
//!   `job_authority` (meta-role × action), `position_authority` (seat × action × class),
//!   `capability_agent` (agent × allowed actions) and `capability_autonomy` (capability ×
//!   programme ceiling), joined to the capability rows.
//! * `governance.policy_history` — **G3**. Change history derives from `audit_event` rows of
//!   the policy write actions, the ladder's `decision.changed` outbox events, and the version
//!   columns the existing policy rows carry (`approval_policy.version` exists since migration
//!   0215; `job_authority` has no version column and is reported as unversioned).
//!
//! **G4 re-measure note.** Effective autonomy is already carried by `authority.autonomy`,
//! `authority.autonomy_set`, `authority.halt_set` and the autonomy ceiling store
//! (`crates/store/src/autonomy.rs`); this module adds no duplicate read and G4 stays
//! dispositioned rather than built unless a measured residual gap appears.
//!
//! Every input is closed (`deny_unknown_fields`), every query binds the caller's tenant, and an
//! empty result is explicit (`empty` + `notes`) rather than an invented figure.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};

fn count(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

// ── G1: agent RACI ───────────────────────────────────────────────────────────────────────

/// `governance.agent_raci` input: exactly one of the agent principal or the capability agent.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GovernanceAgentRaciIn {
    /// The `app_user` principal (kind `agent` or `service`) holding seats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_user_id: Option<Uuid>,
    /// The `capability_agent` executor pinned by bindings on seats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
}

/// The agent the read resolved.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AgentRaciAgentOut {
    /// `user | capability_agent`.
    pub kind: String,
    /// The principal or capability agent id.
    pub id: String,
    /// Display label (display name or agent key).
    pub label: String,
    /// `app_user.status` for a principal; `draft | active | retired` for a capability agent.
    pub status: String,
    /// `app_user.kind` for a principal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub principal_kind: Option<String>,
    /// The capability of a configured executor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<String>,
    /// The capability code of a configured executor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_code: Option<String>,
}

/// One seat that reaches the agent.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AgentRaciSeatOut {
    /// The seat.
    pub position_id: String,
    /// Display title.
    pub title: String,
    /// `line | change`.
    pub chain: String,
    /// Scope kind.
    pub scope_kind: String,
    /// Scope row, when not tenant-scoped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<String>,
    /// `open | active | closed`.
    pub status: String,
    /// Holder principal, when held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_user_id: Option<String>,
    /// Executor binding, when bound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_id: Option<String>,
    /// `holder | binding`.
    pub via: String,
}

/// One RACI letter a reaching seat carries.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AgentRaciAssignmentOut {
    /// Assignment row id.
    pub id: String,
    /// Subject kind.
    pub subject_kind: String,
    /// Subject row.
    pub subject_id: String,
    /// `R | A | C | I`.
    pub letter: String,
    /// The seat the agent reaches.
    pub position_id: String,
    /// The seat's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_title: Option<String>,
    /// Optimistic-concurrency version.
    pub version: i64,
}

/// The derived agent-RACI read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GovernanceAgentRaciOut {
    /// The agent read.
    pub agent: AgentRaciAgentOut,
    /// The seats that hold or bind the agent.
    pub seats: Vec<AgentRaciSeatOut>,
    /// The RACI letters those seats carry.
    pub assignments: Vec<AgentRaciAssignmentOut>,
    /// Number of reaching seats.
    pub seat_count: i64,
    /// Number of derived assignments.
    pub assignment_count: i64,
    /// True when no seat names this agent and no letter is derived.
    pub empty: bool,
    /// Honest explanation of the derivation or of the empty result.
    pub notes: Vec<String>,
}

/// `governance.agent_raci` — derived RACI for one agent through its seats and bindings.
#[crate::action(
    name = "governance.agent_raci",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn governance_agent_raci(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GovernanceAgentRaciIn,
) -> Result<GovernanceAgentRaciOut, ActionError> {
    let action = "governance.agent_raci";
    let (agent, seats) = match (input.agent_user_id, input.capability_agent_id) {
        (Some(user_id), None) => {
            let subject = store::governance_reads::get_agent_user_for_tenant_tx(
                &mut *tx, ctx.tenant, user_id,
            )
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("agent"))?;
            if subject.kind != "agent" && subject.kind != "service" {
                return Err(invalid(
                    "agent_user_id",
                    "invalid_value",
                    "must name an app_user whose kind is agent or service",
                ));
            }
            let seats =
                store::governance_reads::seats_held_by_user_tx(&mut *tx, ctx.tenant, subject.id)
                    .await
                    .map_err(|error| store_error(error, action))?;
            (
                AgentRaciAgentOut {
                    kind: "user".to_owned(),
                    id: subject.id.to_string(),
                    label: subject.display_name.clone(),
                    status: subject.status.clone(),
                    principal_kind: Some(subject.kind.clone()),
                    capability_id: None,
                    capability_code: None,
                },
                seats,
            )
        }
        (None, Some(agent_id)) => {
            let subject = store::governance_reads::get_capability_agent_subject_tx(
                &mut *tx, ctx.tenant, agent_id,
            )
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("capability agent"))?;
            let seats = store::governance_reads::seats_bound_to_capability_agent_tx(
                &mut *tx, ctx.tenant, subject.id,
            )
            .await
            .map_err(|error| store_error(error, action))?;
            (
                AgentRaciAgentOut {
                    kind: "capability_agent".to_owned(),
                    id: subject.id.to_string(),
                    label: subject.key.clone(),
                    status: subject.status.clone(),
                    principal_kind: None,
                    capability_id: Some(subject.capability_id.to_string()),
                    capability_code: Some(subject.capability_code.clone()),
                },
                seats,
            )
        }
        _ => {
            return Err(invalid(
                "agent_user_id",
                "invalid_value",
                "name exactly one of agent_user_id or capability_agent_id",
            ));
        }
    };

    let via = if agent.kind == "user" {
        "holder"
    } else {
        "binding"
    };
    let seat_out: Vec<AgentRaciSeatOut> = seats
        .iter()
        .map(|seat| AgentRaciSeatOut {
            position_id: seat.position_id.to_string(),
            title: seat.title.clone(),
            chain: seat.chain.clone(),
            scope_kind: seat.scope_kind.clone(),
            scope_id: seat.scope_id.map(|id| id.to_string()),
            status: seat.status.clone(),
            holder_user_id: seat.holder_user_id.map(|id| id.to_string()),
            binding_id: seat.binding_id.map(|id| id.to_string()),
            via: via.to_owned(),
        })
        .collect();
    let titles: HashMap<Uuid, String> = seats
        .iter()
        .map(|seat| (seat.position_id, seat.title.clone()))
        .collect();
    let position_ids: Vec<Uuid> = seats.iter().map(|seat| seat.position_id).collect();
    let rows = store::governance_reads::raci_assignments_for_positions_tx(
        &mut *tx,
        ctx.tenant,
        &position_ids,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let assignments: Vec<AgentRaciAssignmentOut> = rows
        .iter()
        .map(|row| AgentRaciAssignmentOut {
            id: row.id.to_string(),
            subject_kind: row.subject_kind.clone(),
            subject_id: row.subject_id.to_string(),
            letter: row.letter.clone(),
            position_id: row.position_id.to_string(),
            position_title: titles.get(&row.position_id).cloned(),
            version: row.version,
        })
        .collect();
    let empty = seat_out.is_empty() && assignments.is_empty();
    let notes = if empty {
        vec![
            "no seat holds or binds this agent in this tenant; no RACI assignment is derived"
                .to_owned(),
        ]
    } else {
        vec![
            "derived from position holder/binding and raci_assignment; no agent subject kind or \
             agent-RACI table was added"
                .to_owned(),
        ]
    };
    Ok(GovernanceAgentRaciOut {
        agent,
        seat_count: count(seat_out.len()),
        assignment_count: count(assignments.len()),
        seats: seat_out,
        assignments,
        empty,
        notes,
    })
}

// ── G2: capability matrix ────────────────────────────────────────────────────────────────

/// `governance.capability_matrix` input: optionally one capability.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GovernanceCapabilityMatrixIn {
    /// Restrict to one capability of the tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
}

/// One stored meta-role authority override.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityMatrixJobAuthorityOut {
    /// Meta-role (`pm | coach | kata | delivery | ops`).
    pub meta_role: String,
    /// Action the cell governs.
    pub action: String,
    /// `true` granted; `false` revoked.
    pub allowed: bool,
    /// Last writer principal string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<String>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One capability autonomy ceiling row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityMatrixAutonomyOut {
    /// Programme scope; absent for the tenant-wide default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<String>,
    /// Programme display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_name: Option<String>,
    /// The programme's own scope ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_ceiling: Option<String>,
    /// `off | assist | approval | automatic`.
    pub ceiling: String,
    /// Optimistic version.
    pub version: i64,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One configured executor of a capability.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityMatrixAgentOut {
    /// The capability agent id.
    pub id: String,
    /// Tenant-unique key.
    pub key: String,
    /// `draft | active | retired`.
    pub status: String,
    /// Actions the executor may invoke.
    pub allowed_actions: Vec<String>,
    /// Iteration ceiling.
    pub max_iterations: i32,
    /// Wall-clock ceiling in seconds.
    pub timeout_secs: i32,
    /// Optimistic version.
    pub version: i64,
}

/// One seat authority row on a capability-attributed seat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityMatrixSeatAuthorityOut {
    /// Action the row is about.
    pub action: String,
    /// Decision class within the action.
    pub decision_class: String,
    /// `true` grants; `false` withholds.
    pub allowed: bool,
    /// Effect ceiling, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_effect: Option<String>,
    /// Last writer.
    pub updated_by: String,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One seat attributed to a capability.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityMatrixSeatOut {
    /// The seat.
    pub position_id: String,
    /// Display title.
    pub title: String,
    /// `open | active | closed`.
    pub status: String,
    /// `line | change`.
    pub chain: String,
    /// Holder principal, when held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_user_id: Option<String>,
    /// Executor binding, when bound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_id: Option<String>,
    /// `scope | binding | scope_and_binding`.
    pub attributed_via: String,
    /// Seat authority rows on this seat.
    pub authority: Vec<CapabilityMatrixSeatAuthorityOut>,
}

/// One capability's derived matrix row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityMatrixCapabilityOut {
    /// The capability id.
    pub capability_id: String,
    /// Tenant-unique capability code.
    pub code: String,
    /// Display label.
    pub label: String,
    /// `draft | active | retired`.
    pub status: String,
    /// Action patterns the capability covers.
    pub action_patterns: Vec<String>,
    /// Autonomy ceilings (tenant default and programme overrides).
    pub autonomy: Vec<CapabilityMatrixAutonomyOut>,
    /// Configured executors of the capability.
    pub agents: Vec<CapabilityMatrixAgentOut>,
    /// Seats attributed to the capability with their authority rows.
    pub seats: Vec<CapabilityMatrixSeatOut>,
}

/// The derived capability-matrix read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GovernanceCapabilityMatrixOut {
    /// Always `read_time`: the matrix is projected from current rows and never stored.
    pub mode: String,
    /// The four existing layers the matrix is derived from.
    pub layers: Vec<String>,
    /// The tenant's stored meta-role authority overrides.
    pub job_authorities: Vec<CapabilityMatrixJobAuthorityOut>,
    /// One row per capability (or the filtered capability).
    pub capabilities: Vec<CapabilityMatrixCapabilityOut>,
    /// Number of capabilities returned.
    pub capability_count: i64,
    /// Number of configured executors across the returned capabilities.
    pub agent_count: i64,
    /// Number of capability-attributed seats.
    pub seat_count: i64,
    /// Number of seat authority rows on those seats.
    pub seat_authority_count: i64,
    /// Number of autonomy ceiling rows.
    pub autonomy_count: i64,
    /// True when the tenant has no capability rows to project.
    pub empty: bool,
    /// Honest explanation of the derivation, the filter or the empty result.
    pub notes: Vec<String>,
}

/// `governance.capability_matrix` — derived tenant capability matrix over existing layers.
#[crate::action(
    name = "governance.capability_matrix",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn governance_capability_matrix(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GovernanceCapabilityMatrixIn,
) -> Result<GovernanceCapabilityMatrixOut, ActionError> {
    let action = "governance.capability_matrix";
    let capabilities = match input.capability_id {
        Some(id) => {
            let record = store::capability::get_capability_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| crate::capability::store_error(error, action, "capability"))?
                .ok_or_else(|| ActionError::resource_not_found("capability"))?;
            vec![record]
        }
        None => store::capability::list_capabilities_tx(&mut *tx, ctx.tenant, None, None, 1000)
            .await
            .map_err(|error| crate::capability::store_error(error, action, "capability"))?,
    };
    let agents = store::capability::list_agents_tx(&mut *tx, ctx.tenant, input.capability_id, 1000)
        .await
        .map_err(|error| crate::capability::store_error(error, action, "capability agent"))?;
    let job_authorities = store::job_authority::list(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| match error {
            store::job_authority::JobAuthorityError::Database(error) => store_error(error, action),
            other => {
                tracing::error!(%other, action, "read the job authority overrides");
                ActionError::internal()
            }
        })?;
    let autonomy = store::governance_reads::list_capability_autonomy_tx(
        &mut *tx,
        ctx.tenant,
        input.capability_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let seats = store::governance_reads::list_capability_seats_tx(
        &mut *tx,
        ctx.tenant,
        input.capability_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let seat_authority = store::governance_reads::list_capability_seat_authority_tx(
        &mut *tx,
        ctx.tenant,
        input.capability_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;

    let mut authority_by_seat: HashMap<Uuid, Vec<CapabilityMatrixSeatAuthorityOut>> =
        HashMap::new();
    for row in &seat_authority {
        authority_by_seat.entry(row.position_id).or_default().push(
            CapabilityMatrixSeatAuthorityOut {
                action: row.action.clone(),
                decision_class: row.decision_class.clone(),
                allowed: row.allowed,
                max_effect: row.max_effect.clone(),
                updated_by: row.updated_by.to_string(),
                updated_at: row.updated_at,
            },
        );
    }
    let mut seats_by_capability: HashMap<Uuid, Vec<CapabilityMatrixSeatOut>> = HashMap::new();
    for seat in &seats {
        seats_by_capability
            .entry(seat.capability_id)
            .or_default()
            .push(CapabilityMatrixSeatOut {
                position_id: seat.position_id.to_string(),
                title: seat.title.clone(),
                status: seat.status.clone(),
                chain: seat.chain.clone(),
                holder_user_id: seat.holder_user_id.map(|id| id.to_string()),
                binding_id: seat.binding_id.map(|id| id.to_string()),
                attributed_via: seat.attributed_via.clone(),
                authority: authority_by_seat
                    .get(&seat.position_id)
                    .cloned()
                    .unwrap_or_default(),
            });
    }

    let mut capability_rows = Vec::with_capacity(capabilities.len());
    let mut agent_count = 0usize;
    let mut seat_count = 0usize;
    let mut seat_authority_count = 0usize;
    let mut autonomy_count = 0usize;
    for capability in &capabilities {
        let capability_agents: Vec<CapabilityMatrixAgentOut> = agents
            .iter()
            .filter(|agent| agent.capability_id == capability.id)
            .map(|agent| CapabilityMatrixAgentOut {
                id: agent.id.to_string(),
                key: agent.key.clone(),
                status: agent.status.clone(),
                allowed_actions: agent.allowed_actions.clone(),
                max_iterations: agent.max_iterations,
                timeout_secs: agent.timeout_secs,
                version: agent.version,
            })
            .collect();
        let capability_autonomy: Vec<CapabilityMatrixAutonomyOut> = autonomy
            .iter()
            .filter(|row| row.capability_id == capability.id)
            .map(|row| CapabilityMatrixAutonomyOut {
                programme_id: row.programme_id.map(|id| id.to_string()),
                programme_name: row.programme_name.clone(),
                programme_ceiling: row.programme_ceiling.clone(),
                ceiling: row.ceiling.clone(),
                version: row.version,
                updated_at: row.updated_at,
            })
            .collect();
        let capability_seats = seats_by_capability
            .get(&capability.id)
            .cloned()
            .unwrap_or_default();
        agent_count += capability_agents.len();
        autonomy_count += capability_autonomy.len();
        seat_count += capability_seats.len();
        seat_authority_count += capability_seats
            .iter()
            .map(|seat| seat.authority.len())
            .sum::<usize>();
        capability_rows.push(CapabilityMatrixCapabilityOut {
            capability_id: capability.id.to_string(),
            code: capability.code.clone(),
            label: capability.label.clone(),
            status: capability.status.clone(),
            action_patterns: capability.action_patterns.clone(),
            autonomy: capability_autonomy,
            agents: capability_agents,
            seats: capability_seats,
        });
    }

    let job_authority_out: Vec<CapabilityMatrixJobAuthorityOut> = job_authorities
        .iter()
        .map(|row| CapabilityMatrixJobAuthorityOut {
            meta_role: row.meta_role.clone(),
            action: row.action.clone(),
            allowed: row.allowed,
            updated_by: row.updated_by.clone(),
            updated_at: row.updated_at,
        })
        .collect();
    let empty = capability_rows.is_empty();
    let mut notes = Vec::new();
    if empty {
        notes.push(
            "no capability rows exist in this tenant; the capability matrix is empty".to_owned(),
        );
    } else {
        notes.push(
            "derived read-time from existing job_authority, position_authority, capability_agent \
             and capability_autonomy rows; no capability-matrix table was added"
                .to_owned(),
        );
        if job_authority_out.is_empty() {
            notes.push(
                "no job_authority overrides are stored; the compiled defaults apply".to_owned(),
            );
        }
        if agent_count == 0 {
            notes.push(
                "no capability agents are configured for the returned capabilities".to_owned(),
            );
        }
        if seat_count == 0 {
            notes.push("no seats are attributed to the returned capabilities".to_owned());
        }
        if autonomy_count == 0 {
            notes.push("no capability_autonomy ceilings are set".to_owned());
        }
    }

    Ok(GovernanceCapabilityMatrixOut {
        mode: "read_time".to_owned(),
        layers: vec![
            "job_authority".to_owned(),
            "position_authority".to_owned(),
            "capability_agent".to_owned(),
            "capability_autonomy".to_owned(),
        ],
        job_authorities: job_authority_out,
        capability_count: count(capability_rows.len()),
        capabilities: capability_rows,
        agent_count: count(agent_count),
        seat_count: count(seat_count),
        seat_authority_count: count(seat_authority_count),
        autonomy_count: count(autonomy_count),
        empty,
        notes,
    })
}

// ── G3: policy history ───────────────────────────────────────────────────────────────────

/// `governance.policy_history` input: optional exact action filter and bounded page.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GovernancePolicyHistoryIn {
    /// Exact policy write action to filter audit entries by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Maximum merged history entries (1..=200); default 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// One merged policy-history entry (audit invocation or ladder event).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PolicyHistoryEntryOut {
    /// `audit | event`.
    pub source: String,
    /// Row id.
    pub id: String,
    /// Action name (`audit_event.action` or `decision.changed`).
    pub action: String,
    /// Audit outcome (`ok | refused | error`), absent for an event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Acting principal id, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_id: Option<String>,
    /// Acting principal kind, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_kind: Option<String>,
    /// Resource type or event aggregate type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_type: Option<String>,
    /// Resource or aggregate id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// Audit details or event payload.
    pub details: Value,
    /// When the row was written.
    pub created_at: DateTime<Utc>,
}

/// One current decision policy version row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DecisionPolicyVersionOut {
    /// Row id.
    pub id: String,
    /// Case kind.
    pub kind: String,
    /// Gate, when gate-specific.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<String>,
    /// Acceptance threshold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f64>,
    /// `closed | open`.
    pub fail_policy: String,
    /// `handover | block | annotate`.
    pub action: String,
    /// Version.
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// One current refinement version row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RefinementVersionOut {
    /// Row id.
    pub id: String,
    /// The refined policy.
    pub policy_id: String,
    /// Version.
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// One current decision option set version row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OptionSetVersionOut {
    /// Row id.
    pub id: String,
    /// Case kind.
    pub kind: String,
    /// Gate, when gate-specific.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<String>,
    /// `library | tenant`.
    pub origin: String,
    /// `draft | published`.
    pub status: String,
    /// Version.
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// One current approval policy row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalPolicyStateOut {
    /// Action or gate name.
    pub action: String,
    /// `required | waived`.
    pub approval: String,
    /// `forbidden | allowed`.
    pub self_approval: String,
    /// Last writer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<String>,
    /// Row version (`approval_policy.version`, migration 0215).
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
    /// `true`: the table carries a version column (migration 0215).
    pub versioned: bool,
}

/// One current meta-role authority override (no version column exists).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobAuthorityStateOut {
    /// Meta-role.
    pub meta_role: String,
    /// Action.
    pub action: String,
    /// Tenant decision.
    pub allowed: bool,
    /// Last writer principal string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<String>,
    /// Last write.
    pub updated_at: DateTime<Utc>,
    /// Always `false`: the table has no version column.
    pub versioned: bool,
}

/// One current capability autonomy version row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityAutonomyVersionOut {
    /// Row id.
    pub id: String,
    /// Capability.
    pub capability_id: String,
    /// Programme scope, when not tenant-wide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<String>,
    /// Ceiling.
    pub ceiling: String,
    /// Version.
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// Which policy row families carry a version column today.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PolicyVersionSupportOut {
    /// `decision_policy.version` exists.
    pub decision_policy: bool,
    /// `decision_policy_refinement.version` exists.
    pub refinement: bool,
    /// `decision_option_set.version` exists.
    pub option_set: bool,
    /// `capability_autonomy.version` exists.
    pub capability_autonomy: bool,
    /// `approval_policy.version` exists (migration 0215).
    pub approval_policy: bool,
    /// `job_authority` has no version column; history is audit-derived only.
    pub job_authority: bool,
}

/// Counts returned with the policy-history read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PolicyHistoryCountsOut {
    /// Merged history entries returned.
    pub entries: i64,
    /// Audit-sourced entries returned.
    pub audit_entries: i64,
    /// Event-sourced entries returned.
    pub event_entries: i64,
    /// Decision policy rows.
    pub decision_policies: i64,
    /// Refinement rows.
    pub refinements: i64,
    /// Option set rows.
    pub option_sets: i64,
    /// Approval policy rows.
    pub approval_policies: i64,
    /// Job authority override rows.
    pub job_authorities: i64,
    /// Capability autonomy rows.
    pub capability_autonomy: i64,
}

/// The derived policy-history read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GovernancePolicyHistoryOut {
    /// Always `derived`: history comes from the audit/event record, never a stored history table.
    pub mode: String,
    /// Merged change entries, newest first.
    pub entries: Vec<PolicyHistoryEntryOut>,
    /// Current decision policy rows with their version.
    pub decision_policies: Vec<DecisionPolicyVersionOut>,
    /// Current refinement rows with their version.
    pub refinements: Vec<RefinementVersionOut>,
    /// Current option set rows with their version.
    pub option_sets: Vec<OptionSetVersionOut>,
    /// Current approval policy rows with their version.
    pub approval_policies: Vec<ApprovalPolicyStateOut>,
    /// Current meta-role authority overrides (unversioned).
    pub job_authorities: Vec<JobAuthorityStateOut>,
    /// Current capability autonomy rows with their version.
    pub capability_autonomy: Vec<CapabilityAutonomyVersionOut>,
    /// Which row families carry a version column.
    pub version_support: PolicyVersionSupportOut,
    /// Returned counts.
    pub counts: PolicyHistoryCountsOut,
    /// True when no history entry and no policy row exists in the tenant.
    pub empty: bool,
    /// Honest explanation of the derivation or of the empty result.
    pub notes: Vec<String>,
}

/// `governance.policy_history` — derived policy change history and current policy versions.
#[crate::action(
    name = "governance.policy_history",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn governance_policy_history(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GovernancePolicyHistoryIn,
) -> Result<GovernancePolicyHistoryOut, ActionError> {
    let action = "governance.policy_history";
    let filter = match input.action.as_deref().map(str::trim) {
        None => None,
        Some("") => {
            return Err(invalid(
                "action",
                "invalid_value",
                "must not be blank when supplied",
            ));
        }
        Some(name) => {
            if !store::governance_reads::POLICY_WRITE_ACTIONS.contains(&name) {
                return Err(invalid(
                    "action",
                    "invalid_value",
                    format!(
                        "must be one of {}",
                        store::governance_reads::POLICY_WRITE_ACTIONS.join(", ")
                    ),
                ));
            }
            Some(name.to_owned())
        }
    };
    let limit = match input.limit {
        None => 100,
        Some(value) if (1..=200).contains(&value) => value,
        Some(_) => {
            return Err(invalid(
                "limit",
                "invalid_value",
                "must be between 1 and 200",
            ));
        }
    };

    let audit_rows = store::governance_reads::list_policy_audit_tx(
        &mut *tx,
        ctx.tenant,
        filter.as_deref(),
        limit,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let event_rows = if filter.is_none() {
        store::governance_reads::list_policy_events_tx(&mut *tx, ctx.tenant, limit)
            .await
            .map_err(|error| store_error(error, action))?
    } else {
        Vec::new()
    };
    let decision_policies =
        store::governance_reads::list_decision_policy_versions_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| store_error(error, action))?;
    let refinements = store::governance_reads::list_refinement_versions_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, action))?;
    let option_sets = store::governance_reads::list_option_set_versions_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, action))?;
    let approval_policies =
        store::governance_reads::list_approval_policy_states_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| store_error(error, action))?;
    let job_authorities =
        store::governance_reads::list_job_authority_states_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| store_error(error, action))?;
    let capability_autonomy =
        store::governance_reads::list_capability_autonomy_versions_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| store_error(error, action))?;

    let mut entries: Vec<PolicyHistoryEntryOut> = Vec::new();
    let mut audit_entries = 0i64;
    for row in &audit_rows {
        entries.push(PolicyHistoryEntryOut {
            source: "audit".to_owned(),
            id: row.id.to_string(),
            action: row.action.clone(),
            status: Some(row.status.clone()),
            actor_id: row.actor_id.map(|id| id.to_string()),
            actor_kind: Some(row.actor_kind.clone()),
            resource_type: row.resource_type.clone(),
            resource_id: row.resource_id.map(|id| id.to_string()),
            details: row.details.clone(),
            created_at: row.created_at,
        });
        audit_entries += 1;
    }
    let mut event_entries = 0i64;
    for row in &event_rows {
        entries.push(PolicyHistoryEntryOut {
            source: "event".to_owned(),
            id: row.id.to_string(),
            action: "decision.changed".to_owned(),
            status: None,
            actor_id: None,
            actor_kind: None,
            resource_type: Some(row.aggregate_type.clone()),
            resource_id: Some(row.aggregate_id.to_string()),
            details: row.payload.clone(),
            created_at: row.created_at,
        });
        event_entries += 1;
    }
    entries.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.source.cmp(&left.source))
            .then_with(|| right.id.cmp(&left.id))
    });
    let keep = usize::try_from(limit).unwrap_or(usize::MAX);
    entries.truncate(keep);
    audit_entries = count(
        entries
            .iter()
            .filter(|entry| entry.source == "audit")
            .count(),
    );
    event_entries = count(
        entries
            .iter()
            .filter(|entry| entry.source == "event")
            .count(),
    );

    let decision_out: Vec<DecisionPolicyVersionOut> = decision_policies
        .iter()
        .map(|row| DecisionPolicyVersionOut {
            id: row.id.to_string(),
            kind: row.kind.clone(),
            gate: row.gate.clone(),
            threshold: row.threshold,
            fail_policy: row.fail_policy.clone(),
            action: row.action.clone(),
            version: row.version,
            updated_at: row.updated_at,
        })
        .collect();
    let refinement_out: Vec<RefinementVersionOut> = refinements
        .iter()
        .map(|row| RefinementVersionOut {
            id: row.id.to_string(),
            policy_id: row.policy_id.to_string(),
            version: row.version,
            updated_at: row.updated_at,
        })
        .collect();
    let option_set_out: Vec<OptionSetVersionOut> = option_sets
        .iter()
        .map(|row| OptionSetVersionOut {
            id: row.id.to_string(),
            kind: row.kind.clone(),
            gate: row.gate.clone(),
            origin: row.origin.clone(),
            status: row.status.clone(),
            version: row.version,
            updated_at: row.updated_at,
        })
        .collect();
    let approval_out: Vec<ApprovalPolicyStateOut> = approval_policies
        .iter()
        .map(|row| ApprovalPolicyStateOut {
            action: row.action.clone(),
            approval: row.approval.clone(),
            self_approval: row.self_approval.clone(),
            updated_by: row.updated_by.map(|id| id.to_string()),
            version: row.version,
            updated_at: row.updated_at,
            versioned: true,
        })
        .collect();
    let job_authority_out: Vec<JobAuthorityStateOut> = job_authorities
        .iter()
        .map(|row| JobAuthorityStateOut {
            meta_role: row.meta_role.clone(),
            action: row.action.clone(),
            allowed: row.allowed,
            updated_by: row.updated_by.clone(),
            updated_at: row.updated_at,
            versioned: false,
        })
        .collect();
    let autonomy_out: Vec<CapabilityAutonomyVersionOut> = capability_autonomy
        .iter()
        .map(|row| CapabilityAutonomyVersionOut {
            id: row.id.to_string(),
            capability_id: row.capability_id.to_string(),
            programme_id: row.programme_id.map(|id| id.to_string()),
            ceiling: row.ceiling.clone(),
            version: row.version,
            updated_at: row.updated_at,
        })
        .collect();

    let entry_count = count(entries.len());
    let empty = entries.is_empty()
        && decision_out.is_empty()
        && refinement_out.is_empty()
        && option_set_out.is_empty()
        && approval_out.is_empty()
        && job_authority_out.is_empty()
        && autonomy_out.is_empty();
    let mut notes = Vec::new();
    if empty {
        notes
            .push("no policy change history or policy rows are recorded in this tenant".to_owned());
    } else {
        notes.push(
            "derived from audit_event rows for policy write actions and decision.changed events \
             plus the existing policy version columns; no history or version table was added"
                .to_owned(),
        );
        notes.push(
            "job_authority has no version column; its change history is audit-derived only \
             (approval_policy.version exists since migration 0215)"
                .to_owned(),
        );
    }

    let decision_count = count(decision_out.len());
    let refinement_count = count(refinement_out.len());
    let option_set_count = count(option_set_out.len());
    let approval_policy_count = count(approval_out.len());
    let job_authority_count = count(job_authority_out.len());
    let autonomy_count = count(autonomy_out.len());
    Ok(GovernancePolicyHistoryOut {
        mode: "derived".to_owned(),
        entries,
        decision_policies: decision_out,
        refinements: refinement_out,
        option_sets: option_set_out,
        approval_policies: approval_out,
        job_authorities: job_authority_out,
        capability_autonomy: autonomy_out,
        version_support: PolicyVersionSupportOut {
            decision_policy: true,
            refinement: true,
            option_set: true,
            capability_autonomy: true,
            approval_policy: true,
            job_authority: false,
        },
        counts: PolicyHistoryCountsOut {
            entries: entry_count,
            audit_entries,
            event_entries,
            decision_policies: decision_count,
            refinements: refinement_count,
            option_sets: option_set_count,
            approval_policies: approval_policy_count,
            job_authorities: job_authority_count,
            capability_autonomy: autonomy_count,
        },
        empty,
        notes,
    })
}
