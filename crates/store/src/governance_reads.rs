#![forbid(unsafe_code)]
//! M6 G1–G3 derived governance reads over existing conveyor tables (no new table).
//!
//! - **G1 agent RACI** — an agent is reachable through the seat that holds it
//!   (`position.holder_user_id`) or through the executor binding on a seat
//!   (`position.binding_id -> job_binding.capability_agent_id`), and the letters come from the
//!   existing `raci_assignment` rows. No `agent` subject kind and no agent-RACI table exist.
//! - **G2 capability matrix** — the tenant-editable matrix layers already stored in
//!   `job_authority`, `position_authority`, `capability_agent` and `capability_autonomy` (with
//!   the programme ceiling on `programme`), joined to the capability row. This is a read-time
//!   projection, never a second matrix store.
//! - **G3 policy history** — the append-only `audit_event` invocation rows for policy write
//!   actions, the ladder's `decision.changed` outbox events, and the current version columns of
//!   the policy rows that carry one (including `approval_policy.version` from migration 0215;
//!   `job_authority` is the one policy family without a version column and is reported as such).
//!
//! Every query binds `tenant_id` explicitly on top of FORCE RLS.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

// ── G1: agent RACI ───────────────────────────────────────────────────────────────────────

/// One principal that can hold a seat or be pinned by a binding.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct AgentUserSubject {
    /// The `app_user` id.
    pub id: Uuid,
    /// `human | agent | service`.
    pub kind: String,
    /// Display name.
    pub display_name: String,
    /// `app_user.status`.
    pub status: String,
}

/// One configured executor (`capability_agent`) and its capability.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CapabilityAgentSubject {
    /// The `capability_agent` id.
    pub id: Uuid,
    /// The capability it executes.
    pub capability_id: Uuid,
    /// The tenant-unique key.
    pub key: String,
    /// `draft | active | retired`.
    pub status: String,
    /// Capability code.
    pub capability_code: String,
    /// Capability label.
    pub capability_label: String,
}

/// One seat that names an agent, with the scope it serves.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct AgentSeatRow {
    /// The position row.
    pub position_id: Uuid,
    /// Display title.
    pub title: String,
    /// `line | change`.
    pub chain: String,
    /// Scope kind.
    pub scope_kind: String,
    /// Scope row, when the scope is not the tenant.
    pub scope_id: Option<Uuid>,
    /// `open | active | closed`.
    pub status: String,
    /// Holder principal, when held.
    pub holder_user_id: Option<Uuid>,
    /// Executor binding, when bound.
    pub binding_id: Option<Uuid>,
}

/// One RACI letter a seat carries on one subject.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct RaciAssignmentRow {
    /// Assignment row id.
    pub id: Uuid,
    /// Subject kind.
    pub subject_kind: String,
    /// Subject row.
    pub subject_id: Uuid,
    /// `R | A | C | I`.
    pub letter: String,
    /// The seat that carries it.
    pub position_id: Uuid,
    /// Optimistic-concurrency version.
    pub version: i64,
}

/// Read one principal reachable in the caller's tenant (membership or a held seat).
pub async fn get_agent_user_for_tenant_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<Option<AgentUserSubject>, sqlx::Error> {
    sqlx::query_as::<_, AgentUserSubject>(
        "SELECT u.id, u.kind, u.display_name, u.status
           FROM app_user u
          WHERE u.id = $2
            AND (EXISTS (SELECT 1 FROM membership m
                          WHERE m.tenant_id = $1 AND m.user_id = u.id)
                 OR EXISTS (SELECT 1 FROM position p
                             WHERE p.tenant_id = $1 AND p.holder_user_id = u.id))",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Read one capability agent in the caller's tenant.
pub async fn get_capability_agent_subject_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_agent_id: Uuid,
) -> Result<Option<CapabilityAgentSubject>, sqlx::Error> {
    sqlx::query_as::<_, CapabilityAgentSubject>(
        "SELECT ca.id, ca.capability_id, ca.key, ca.status,
                c.code AS capability_code, c.label AS capability_label
           FROM capability_agent ca
           JOIN capability c
             ON c.tenant_id = ca.tenant_id AND c.id = ca.capability_id
          WHERE ca.tenant_id = $1 AND ca.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(capability_agent_id)
    .fetch_optional(&mut *conn)
    .await
}

/// The seats whose holder is this principal.
pub async fn seats_held_by_user_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<Vec<AgentSeatRow>, sqlx::Error> {
    sqlx::query_as::<_, AgentSeatRow>(
        "SELECT p.id AS position_id, p.title, p.chain, p.scope_kind,
                CASE p.scope_kind
                  WHEN 'department' THEN p.department_id
                  WHEN 'portfolio' THEN p.portfolio_id
                  WHEN 'value_stream' THEN p.value_stream_id
                  WHEN 'programme' THEN p.programme_id
                  WHEN 'tranche' THEN p.tranche_id
                  WHEN 'project' THEN p.project_id
                  WHEN 'team' THEN p.team_id
                  WHEN 'work_package' THEN p.work_package_id
                  WHEN 'capability' THEN p.capability_id
                  ELSE NULL END AS scope_id,
                p.status, p.holder_user_id, p.binding_id
           FROM position p
          WHERE p.tenant_id = $1 AND p.holder_user_id = $2
          ORDER BY p.title, p.id",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await
}

/// The seats whose job binding pins this capability agent.
pub async fn seats_bound_to_capability_agent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_agent_id: Uuid,
) -> Result<Vec<AgentSeatRow>, sqlx::Error> {
    sqlx::query_as::<_, AgentSeatRow>(
        "SELECT p.id AS position_id, p.title, p.chain, p.scope_kind,
                CASE p.scope_kind
                  WHEN 'department' THEN p.department_id
                  WHEN 'portfolio' THEN p.portfolio_id
                  WHEN 'value_stream' THEN p.value_stream_id
                  WHEN 'programme' THEN p.programme_id
                  WHEN 'tranche' THEN p.tranche_id
                  WHEN 'project' THEN p.project_id
                  WHEN 'team' THEN p.team_id
                  WHEN 'work_package' THEN p.work_package_id
                  WHEN 'capability' THEN p.capability_id
                  ELSE NULL END AS scope_id,
                p.status, p.holder_user_id, p.binding_id
           FROM position p
           JOIN job_binding jb
             ON jb.tenant_id = p.tenant_id AND jb.id = p.binding_id
          WHERE p.tenant_id = $1 AND jb.capability_agent_id = $2
          ORDER BY p.title, p.id",
    )
    .bind(tenant.as_uuid())
    .bind(capability_agent_id)
    .fetch_all(&mut *conn)
    .await
}

/// The RACI letters the given seats carry, in subject then letter order.
pub async fn raci_assignments_for_positions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_ids: &[Uuid],
) -> Result<Vec<RaciAssignmentRow>, sqlx::Error> {
    if position_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as::<_, RaciAssignmentRow>(
        "SELECT id, subject_kind, subject_id, letter, position_id, version
           FROM raci_assignment
          WHERE tenant_id = $1 AND position_id = ANY($2::uuid[])
          ORDER BY subject_kind, subject_id, letter, position_id",
    )
    .bind(tenant.as_uuid())
    .bind(position_ids)
    .fetch_all(&mut *conn)
    .await
}

// ── G2: capability matrix ────────────────────────────────────────────────────────────────

/// One `capability_autonomy` row with the programme ceiling it may sit under.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CapabilityAutonomyRow {
    /// The capability.
    pub capability_id: Uuid,
    /// The programme scope, `None` for the tenant-wide default.
    pub programme_id: Option<Uuid>,
    /// Programme display name, when scoped.
    pub programme_name: Option<String>,
    /// The programme's own scope ceiling, when set.
    pub programme_ceiling: Option<String>,
    /// `off | assist | approval | automatic`.
    pub ceiling: String,
    /// Optimistic version.
    pub version: i64,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One seat attributed to a capability (by scope or by its binding's capability).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CapabilitySeatRow {
    /// The seat.
    pub position_id: Uuid,
    /// The capability it is attributed to.
    pub capability_id: Uuid,
    /// Display title.
    pub title: String,
    /// `open | active | closed`.
    pub status: String,
    /// `line | change`.
    pub chain: String,
    /// Holder, when held.
    pub holder_user_id: Option<Uuid>,
    /// Binding, when bound.
    pub binding_id: Option<Uuid>,
    /// `scope | binding | scope_and_binding`.
    pub attributed_via: String,
}

/// One seat authority row on a capability-attributed seat.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CapabilitySeatAuthorityRow {
    /// The seat.
    pub position_id: Uuid,
    /// The action the row is about.
    pub action: String,
    /// Decision class within the action.
    pub decision_class: String,
    /// `true` grants; `false` withholds.
    pub allowed: bool,
    /// Effect ceiling, when set.
    pub max_effect: Option<String>,
    /// Last writer.
    pub updated_by: Uuid,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// Every capability autonomy row of the tenant, optionally for one capability.
pub async fn list_capability_autonomy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Option<Uuid>,
) -> Result<Vec<CapabilityAutonomyRow>, sqlx::Error> {
    sqlx::query_as::<_, CapabilityAutonomyRow>(
        "SELECT ca.capability_id, ca.programme_id, pr.name AS programme_name,
                pr.autonomy_ceiling AS programme_ceiling, ca.ceiling, ca.version,
                ca.updated_at
           FROM capability_autonomy ca
           LEFT JOIN programme pr
             ON pr.tenant_id = ca.tenant_id AND pr.id = ca.programme_id
          WHERE ca.tenant_id = $1
            AND ($2::uuid IS NULL OR ca.capability_id = $2)
          ORDER BY ca.capability_id, ca.programme_id NULLS FIRST",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .fetch_all(&mut *conn)
    .await
}

/// Seats attributed to capabilities by scope or by their binding's capability.
pub async fn list_capability_seats_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Option<Uuid>,
) -> Result<Vec<CapabilitySeatRow>, sqlx::Error> {
    sqlx::query_as::<_, CapabilitySeatRow>(
        "SELECT p.id AS position_id,
                COALESCE(p.capability_id, jb.capability_id) AS capability_id,
                p.title, p.status, p.chain, p.holder_user_id, p.binding_id,
                CASE WHEN p.capability_id IS NOT NULL AND jb.capability_id IS NOT NULL
                     THEN 'scope_and_binding'
                     WHEN p.capability_id IS NOT NULL THEN 'scope'
                     ELSE 'binding' END AS attributed_via
           FROM position p
           LEFT JOIN job_binding jb
             ON jb.tenant_id = p.tenant_id AND jb.id = p.binding_id
          WHERE p.tenant_id = $1
            AND COALESCE(p.capability_id, jb.capability_id) IS NOT NULL
            AND ($2::uuid IS NULL
                 OR COALESCE(p.capability_id, jb.capability_id) = $2)
          ORDER BY p.title, p.id",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .fetch_all(&mut *conn)
    .await
}

/// Seat authority rows of the tenant's capability-attributed seats.
pub async fn list_capability_seat_authority_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Option<Uuid>,
) -> Result<Vec<CapabilitySeatAuthorityRow>, sqlx::Error> {
    sqlx::query_as::<_, CapabilitySeatAuthorityRow>(
        "SELECT pa.position_id, pa.action, pa.decision_class, pa.allowed,
                pa.max_effect, pa.updated_by, pa.updated_at
           FROM position_authority pa
           JOIN position p
             ON p.tenant_id = pa.tenant_id AND p.id = pa.position_id
           LEFT JOIN job_binding jb
             ON jb.tenant_id = p.tenant_id AND jb.id = p.binding_id
          WHERE pa.tenant_id = $1
            AND COALESCE(p.capability_id, jb.capability_id) IS NOT NULL
            AND ($2::uuid IS NULL
                 OR COALESCE(p.capability_id, jb.capability_id) = $2)
          ORDER BY pa.position_id, pa.action, pa.decision_class",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .fetch_all(&mut *conn)
    .await
}

// ── G3: policy history ───────────────────────────────────────────────────────────────────

/// The policy-mutating actions whose audit rows form the derived change history.
pub const POLICY_WRITE_ACTIONS: [&str; 18] = [
    "approval_policies.set",
    "decision_policies.create",
    "decision_policies.update",
    "refinements.publish",
    "decision_options.create",
    "decision_options.update",
    "decision_options.publish",
    "decision_options.refine",
    "laya_configs.create",
    "authority.grant",
    "authority.revoke",
    "authority.autonomy_set",
    "authority.halt_set",
    "job_authorities.set",
    "capability_agents.create",
    "capability_agents.update",
    "raci.assign",
    "raci.revoke",
];

/// One audit row for a policy write action.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PolicyAuditRow {
    /// Audit row id.
    pub id: Uuid,
    /// Acting principal.
    pub actor_id: Option<Uuid>,
    /// Actor kind.
    pub actor_kind: String,
    /// Action name.
    pub action: String,
    /// `ok | refused | error`.
    pub status: String,
    /// Resource table name.
    pub resource_type: Option<String>,
    /// Resource row id.
    pub resource_id: Option<Uuid>,
    /// Scrubbed detail object.
    pub details: Value,
    /// When it was written.
    pub created_at: DateTime<Utc>,
}

/// One `decision.changed` outbox event.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PolicyEventRow {
    /// Event sequence.
    pub seq: i64,
    /// Event id.
    pub id: Uuid,
    /// Owning aggregate table name.
    pub aggregate_type: String,
    /// Aggregate row id.
    pub aggregate_id: Uuid,
    /// Event payload.
    pub payload: Value,
    /// When the event was written.
    pub created_at: DateTime<Utc>,
}

/// One current decision policy row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct DecisionPolicyVersionRow {
    /// Row id.
    pub id: Uuid,
    /// Case kind.
    pub kind: String,
    /// Gate, when gate-specific.
    pub gate: Option<String>,
    /// Acceptance threshold.
    pub threshold: Option<f64>,
    /// `closed | open`.
    pub fail_policy: String,
    /// `handover | block | annotate`.
    pub action: String,
    /// Policy version.
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// One current decision policy refinement row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PolicyRefinementVersionRow {
    /// Row id.
    pub id: Uuid,
    /// The refined policy.
    pub policy_id: Uuid,
    /// Refinement version.
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// One current decision option set row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct OptionSetVersionRow {
    /// Row id.
    pub id: Uuid,
    /// Case kind.
    pub kind: String,
    /// Gate, when gate-specific.
    pub gate: Option<String>,
    /// `library | tenant`.
    pub origin: String,
    /// `draft | published`.
    pub status: String,
    /// Set version.
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// One current approval policy row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ApprovalPolicyStateRow {
    /// Action or gate name.
    pub action: String,
    /// `required | waived`.
    pub approval: String,
    /// `forbidden | allowed`.
    pub self_approval: String,
    /// Last writer.
    pub updated_by: Option<Uuid>,
    /// Row version (migration 0215 added `approval_policy.version`).
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// One current meta-role authority override (no version column exists).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct JobAuthorityStateRow {
    /// Meta-role.
    pub meta_role: String,
    /// Action.
    pub action: String,
    /// Tenant decision.
    pub allowed: bool,
    /// Last writer principal string.
    pub updated_by: Option<String>,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// One current capability autonomy row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CapabilityAutonomyVersionRow {
    /// Row id.
    pub id: Uuid,
    /// Capability.
    pub capability_id: Uuid,
    /// Programme scope, when not tenant-wide.
    pub programme_id: Option<Uuid>,
    /// Ceiling.
    pub ceiling: String,
    /// Version.
    pub version: i64,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

/// Audit rows for policy write actions, newest first.
pub async fn list_policy_audit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: Option<&str>,
    limit: i64,
) -> Result<Vec<PolicyAuditRow>, sqlx::Error> {
    let actions: Vec<String> = POLICY_WRITE_ACTIONS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    sqlx::query_as::<_, PolicyAuditRow>(
        "SELECT id, actor_id, actor_kind, action, status, resource_type, resource_id,
                details, created_at
           FROM audit_event
          WHERE tenant_id = $1
            AND action = ANY($2::text[])
            AND ($3::text IS NULL OR action = $3)
          ORDER BY created_at DESC, id DESC
          LIMIT $4",
    )
    .bind(tenant.as_uuid())
    .bind(&actions)
    .bind(action)
    .bind(limit)
    .fetch_all(&mut *conn)
    .await
}

/// Ladder `decision.changed` events, newest first.
pub async fn list_policy_events_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    limit: i64,
) -> Result<Vec<PolicyEventRow>, sqlx::Error> {
    sqlx::query_as::<_, PolicyEventRow>(
        "SELECT seq, id, aggregate_type, aggregate_id, payload, created_at
           FROM event
          WHERE tenant_id = $1 AND type = 'decision.changed'
          ORDER BY seq DESC
          LIMIT $2",
    )
    .bind(tenant.as_uuid())
    .bind(limit)
    .fetch_all(&mut *conn)
    .await
}

/// Current decision policy rows of the tenant.
pub async fn list_decision_policy_versions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<DecisionPolicyVersionRow>, sqlx::Error> {
    sqlx::query_as::<_, DecisionPolicyVersionRow>(
        "SELECT id, kind, gate, threshold::float8 AS threshold, fail_policy, action, version,
                updated_at
           FROM decision_policy
          WHERE tenant_id = $1
          ORDER BY kind, gate NULLS FIRST, created_at DESC",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// Current decision policy refinement rows of the tenant.
pub async fn list_refinement_versions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<PolicyRefinementVersionRow>, sqlx::Error> {
    sqlx::query_as::<_, PolicyRefinementVersionRow>(
        "SELECT id, policy_id, version, updated_at
           FROM decision_policy_refinement
          WHERE tenant_id = $1
          ORDER BY updated_at DESC, id DESC",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// Current decision option set rows of the tenant.
pub async fn list_option_set_versions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<OptionSetVersionRow>, sqlx::Error> {
    sqlx::query_as::<_, OptionSetVersionRow>(
        "SELECT id, kind, gate, origin, status, version, updated_at
           FROM decision_option_set
          WHERE tenant_id = $1
          ORDER BY kind, gate NULLS FIRST, origin",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// Current approval policy rows of the tenant.
pub async fn list_approval_policy_states_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ApprovalPolicyStateRow>, sqlx::Error> {
    sqlx::query_as::<_, ApprovalPolicyStateRow>(
        "SELECT action, approval, self_approval, updated_by, version, updated_at
           FROM approval_policy
          WHERE tenant_id = $1
          ORDER BY action",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// Current meta-role authority overrides of the tenant.
pub async fn list_job_authority_states_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<JobAuthorityStateRow>, sqlx::Error> {
    sqlx::query_as::<_, JobAuthorityStateRow>(
        "SELECT meta_role, action, allowed, updated_by, updated_at
           FROM job_authority
          WHERE tenant_id = $1
          ORDER BY meta_role, action",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// Current capability autonomy rows of the tenant.
pub async fn list_capability_autonomy_versions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<CapabilityAutonomyVersionRow>, sqlx::Error> {
    sqlx::query_as::<_, CapabilityAutonomyVersionRow>(
        "SELECT id, capability_id, programme_id, ceiling, version, updated_at
           FROM capability_autonomy
          WHERE tenant_id = $1
          ORDER BY capability_id, programme_id NULLS FIRST",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}
