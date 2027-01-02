#![forbid(unsafe_code)]
//! How a tenant wants its destructive actions gated (conveyor#282, SPEC_V2 §10.4 / §11.4 / §5.4).
//!
//! Two questions per (tenant, action), and nothing else:
//!
//! * `approval` — `required` (the default, and §11.4's rule) or `waived` (an opt-out that must be
//!   **earned**: §9.3 / D34 make a waiver an in-force `auto` policy with typed conditions and an
//!   expiry, never a bare row);
//! * `self_approval` — `forbidden` (the default, and §5.4's rule) or `allowed`, which a tenant
//!   with exactly one active human member may record for a governed gate (owner decision
//!   2026-12-01, SPEC_V2 §15.1 D77). The effective value is `allowed` only while that condition
//!   holds; a second principal makes the stored row read `forbidden` and the decision writer
//!   refuses again.
//!
//! ⛔ **An absent row is the safe default, never "no policy".** Every reader in this module
//! answers with `required` / `forbidden` when the row is missing, so a tenant that has decided
//! nothing gets the strict behaviour it never opted out of. Only `set` writes a row.
//!
//! The same row carries the tenant's **autonomy setting** (conveyor#4717): `approver_kind =
//! 'agent'` with `conditions = {"agent_role": "…"}`, written by a person, gives this kind of gate to
//! an agent role. [`agent_setting_for`] is its one reader; anything it cannot read as exactly that
//! leaves the decision with a person. [`always_person`] names the gates no row, waiver or
//! delegation takes from a person, and [`agent_role_refusal`] the ones an agent role cannot get.
//!
//! A row with an end date applies until that date; from then on every reader here answers as if
//! the tenant had chosen nothing.
//!
//! `action` is the action's own name, which is the same string `approval.gate` carries for a
//! destructive gate — that equality is what lets the decide path read this policy for the gate it
//! is about to resolve without any caller naming the action again.

use std::str::FromStr;

use chrono::{SecondsFormat, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::Timestamp;
use conveyor_domain::development::{ApproverKind, AutoMergeConditions, auto_merge_in_force};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::development_gate::{DEPLOY_GATE, MERGE_GATE, REVIEW_GATE};

/// Why a policy read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ApprovalPolicyStoreError {
    /// A stored value is outside the vocabulary the migration's CHECK constraints allow. The
    /// constraint makes this unreachable in practice; it exists so a corrupted row surfaces as a
    /// typed error rather than being silently coerced to a default.
    #[error("{what} is {value:?}, which is not a {what} this build knows")]
    Vocabulary {
        /// The column's meaning.
        what: &'static str,
        /// The stored value.
        value: String,
    },
    /// The policy tried to store `self_approval = allowed` for a tenant that is not a sole-holder
    /// tenant; SPEC_V2 §5.4 admits the waiver only where exactly one active human member exists
    /// (D77, owner decision 2026-12-01).
    #[error(
        "SPEC_V2 §5.4 / D77: self-approval `allowed` requires a tenant with exactly one active human member"
    )]
    SelfApprovalAllowed,
    /// A row would give the gate to an agent without being the tenant's autonomy setting: it names
    /// no known role, no person set it, or the gate stays with a person whatever the tenant chose.
    #[error("an agent role cannot be given this gate: {why}")]
    AgentRoleRefused {
        /// What is missing.
        why: &'static str,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// Whether a destructive action needs an approval at all.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApprovalRequirement {
    /// An approved approval naming the exact target is required. The default.
    Required,
    /// An earned, in-force `auto` policy has opted this action out. Only [`waives`] may answer
    /// this way; a bare `waived` row is not a waiver.
    Waived,
}

impl ApprovalRequirement {
    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Waived => "waived",
        }
    }
}

impl std::str::FromStr for ApprovalRequirement {
    type Err = ApprovalPolicyStoreError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "required" => Ok(Self::Required),
            "waived" => Ok(Self::Waived),
            other => Err(ApprovalPolicyStoreError::Vocabulary {
                what: "approval_policy.approval",
                value: other.to_owned(),
            }),
        }
    }
}

/// Whether the person who requested a gate may decide it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelfApproval {
    /// §5.4: the requester cannot decide the gate that judges their own work. The default.
    Forbidden,
    /// A tenant with exactly one active human member has recorded the sole-holder waiver for this
    /// gate (D77, owner decision 2026-12-01). Inert the moment a second human joins.
    Allowed,
}

impl SelfApproval {
    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Forbidden => "forbidden",
            Self::Allowed => "allowed",
        }
    }
}

impl std::str::FromStr for SelfApproval {
    type Err = ApprovalPolicyStoreError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "forbidden" => Ok(Self::Forbidden),
            "allowed" => Ok(Self::Allowed),
            other => Err(ApprovalPolicyStoreError::Vocabulary {
                what: "approval_policy.self_approval",
                value: other.to_owned(),
            }),
        }
    }
}

/// The name of the autonomy setting's one condition, and of the role on a decision's `via`.
pub const AGENT_ROLE: &str = "agent_role";

/// The name, on a decision's `via`, of the setting the decision relied on
/// ([`AgentSetting::recorded`]).
pub const AGENT_SETTING: &str = "agent_setting";

/// The role an agent judges a gate as, when the tenant gave that kind of gate to an agent role.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgentRole {
    /// The quality role.
    Quality,
    /// The release role.
    Release,
    /// The governance role.
    Governance,
    /// The operations role.
    Operations,
}

impl AgentRole {
    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Quality => "quality",
            Self::Release => "release",
            Self::Governance => "governance",
            Self::Operations => "operations",
        }
    }

    /// The role a JSON value names; `None` for anything else.
    pub fn parse(value: Option<&Value>) -> Option<Self> {
        match value.and_then(Value::as_str) {
            Some("quality") => Some(Self::Quality),
            Some("release") => Some(Self::Release),
            Some("governance") => Some(Self::Governance),
            Some("operations") => Some(Self::Operations),
            _ => None,
        }
    }

    /// The role of a policy row's conditions, which hold that one term and nothing else. A term
    /// this build does not know could narrow the setting, so it is not read as one.
    pub fn from_conditions(conditions: &Value) -> Option<Self> {
        let terms = conditions.as_object()?;
        if terms.len() != 1 {
            return None;
        }
        Self::parse(terms.get(AGENT_ROLE))
    }
}

/// The tenant's autonomy setting for one kind of gate, as it stood when it was read.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentSetting {
    /// The role an agent judges the gate as.
    pub role: AgentRole,
    /// The person who made the setting.
    pub set_by: Uuid,
    /// When it was made.
    pub set_at: Timestamp,
    /// From when on it no longer applies; `None` for a setting without an end date.
    pub expires_at: Option<Timestamp>,
}

impl AgentSetting {
    /// The setting as a decision on `gate` keeps it, because a later change overwrites the row.
    ///
    /// `expires` says in words whether there is an end date (`never` or `on_date`), so that a
    /// setting without one differs from a record that does not tell. `set_by_person` is always
    /// `yes`: a setting that no person made is not read at all.
    pub fn recorded(&self, gate: &str) -> Value {
        let time = |at: Timestamp| at.to_rfc3339_opts(SecondsFormat::Micros, true);
        let mut recorded = json!({
            "gate": gate,
            "role": self.role.as_str(),
            "set_by": self.set_by.to_string(),
            "set_by_person": "yes",
            "set_at": time(self.set_at),
            "expires": "never",
        });
        if let Some(ends) = self.expires_at {
            recorded["expires"] = json!("on_date");
            recorded["expires_at"] = json!(time(ends));
        }
        recorded
    }
}

/// Whether a gate is decided by a person whatever the tenant's policy or a delegation says.
///
/// The list is code, not configuration: real-money payments, erasing for good (every deletion, a
/// value that is cleared or written over, and personal data), the autonomy setting and the other
/// approval policies, a repository's gate set, what makes work visible outside, the strategy
/// statements and the research acts a person accepts. A first publication cannot be told from a
/// later one on the gate, so the gates that make work visible outside stay with a person
/// altogether. Neither a waiver ([`waives`]) nor a delegation takes the place of the decision.
pub fn always_person(gate: &str) -> bool {
    gate.starts_with("erp.payment_")
        || gate.ends_with(".delete")
        || gate.ends_with("_delete")
        || matches!(
            gate,
            "architecture.assessments_remove"
                | "custom_fields.clear_value"
                | "members.remove"
                | "prompt_recipes.discard"
                | "secrets.rotate"
                | "approval_policies.set"
                | "dev.gate_set_set"
                | "site.publish_page"
                | "content.page_open_pr"
                | "content.page_merge"
                | "content.newsletter_send"
                | "development_projects.deploy_gate"
                | "strategy.claim.approve"
                | "strategy.brand_identity.approve"
                | "research.protocol.lock"
                | "research.observation.accept"
                | "research.observation.supersede"
                | "research.claim.accept"
                | "research.claim.supersede"
                | "research.screening.complete"
                | "research.output.publish"
                | "research.output.signoff"
                | "research.extraction.accept"
                | "research.appraisal.judge"
                | crate::coach::ASK_OWNER_GATE
        )
}

/// The gates a person can give to an agent role: all of them, and no other.
///
/// The record of each can name the maker of what it judges (`approval::recorded_maker_tx`), so the
/// engine can keep the maker from deciding. `approval_policies.set` and the engine both read this
/// list through [`agent_role_refusal`]. A question, a gate of a project's own and every kind added
/// later stay with a person until they are named here.
pub const AGENT_ROLE_GATES: [&str; 15] = [
    "charter",
    "baseline",
    "closure",
    "compliance_exception",
    "projects.close",
    "pm.close",
    "tranches.review",
    "procedures.publish",
    "processes.publish",
    "tools.publish",
    "cards.archive",
    "evals.retire",
    "coach.ask",
    REVIEW_GATE,
    MERGE_GATE,
];

/// Why this kind of gate cannot be given to an agent role, or `None` when it can.
///
/// Every gate outside [`AGENT_ROLE_GATES`] is refused. The reason is the gate's own for the
/// [`always_person`] gates, the gates where the record cannot show that the checks passed on the
/// commit that is decided on, and the gates whose reader counts a person's decision only, where the
/// setting would have no effect.
pub fn agent_role_refusal(gate: &str) -> Option<&'static str> {
    match gate {
        DEPLOY_GATE => {
            return Some(
                "this gate stays with a person: no record says from which commit the image to \
                 deploy was built, so the checks of that commit cannot be shown to have passed",
            );
        }
        "card_done" => {
            return Some(
                "this gate counts a person's decision only: its evidence names no commit, so the \
                 checks of that commit cannot be shown to have passed",
            );
        }
        "kata.adopt" => return Some("this gate counts a person's decision only"),
        _ if always_person(gate) => return Some("this gate stays with a person"),
        _ => {}
    }
    (!AGENT_ROLE_GATES.contains(&gate))
        .then_some("no record names the maker of what this gate judges, so a person decides it")
}

/// Whether a setting applies at `now`: always without an end date, and otherwise until it.
fn applies(expires_at: Option<Timestamp>, now: Timestamp) -> bool {
    expires_at.is_none() || auto_merge_in_force(expires_at, now)
}

/// One tenant's decision about one action.
///
/// The first two fields are #282's destructive-action policy. The second three are T6's
/// auto-merge extension on the same row (§6.4): an approver kind (`human` by default, so
/// auto-merge is off until a tenant records it), the typed conditions that earn it and its
/// expiry. A row with `approver_kind = 'human'` keeps `conditions = {}` and `expires_at = NULL`.
#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalPolicy {
    /// The action the policy governs.
    pub action: String,
    /// Whether the action is gated.
    pub approval: ApprovalRequirement,
    /// Whether its requester may decide its gate.
    pub self_approval: SelfApproval,
    /// Who decides the gate: a person (the default) or the tenant's earned policy.
    pub approver_kind: ApproverKind,
    /// The typed conditions an auto policy carries (§6.4).
    pub conditions: Value,
    /// When an auto policy stops applying. An expired policy falls back to a human.
    pub expires_at: Option<Timestamp>,
    /// How many decisions the gate needs (`1` by default; `≥2` is dual control). T15's
    /// publication gate reads it; a count above one cannot be satisfied by the requester alone.
    pub required_decisions: u16,
}

impl ApprovalPolicy {
    /// The pair a tenant gets when it has decided nothing.
    pub fn default_for(action: &str) -> Self {
        Self {
            action: action.to_owned(),
            approval: ApprovalRequirement::Required,
            self_approval: SelfApproval::Forbidden,
            approver_kind: ApproverKind::Human,
            conditions: Value::Object(serde_json::Map::new()),
            expires_at: None,
            required_decisions: 1,
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct PolicyRow {
    action: String,
    approval: String,
    self_approval: String,
    approver_kind: String,
    conditions: Value,
    expires_at: Option<Timestamp>,
    required_decisions: i32,
}

impl PolicyRow {
    fn into_policy(self) -> Result<ApprovalPolicy, ApprovalPolicyStoreError> {
        Ok(ApprovalPolicy {
            approval: ApprovalRequirement::from_str(&self.approval)?,
            self_approval: SelfApproval::from_str(&self.self_approval)?,
            action: self.action,
            approver_kind: ApproverKind::from_str(&self.approver_kind).map_err(|_| {
                ApprovalPolicyStoreError::Vocabulary {
                    what: "approval_policy.approver_kind",
                    value: self.approver_kind,
                }
            })?,
            conditions: self.conditions,
            expires_at: self.expires_at,
            required_decisions: u16::try_from(self.required_decisions).unwrap_or(1),
        })
    }
}

const COLUMNS: &str =
    "action, approval, self_approval, approver_kind, conditions, expires_at, required_decisions";

/// The one stored row for an action, before the effective-value rule.
async fn stored(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<Option<ApprovalPolicy>, ApprovalPolicyStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM approval_policy WHERE tenant_id = $1 AND action = $2");
    let row: Option<PolicyRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(action)
        .fetch_optional(conn)
        .await?;
    row.map(PolicyRow::into_policy).transpose()
}

/// The only active human member's id, when the tenant has exactly one.
///
/// Membership carries the tenant's RLS; `app_user` supplies the principal kind. Zero or several
/// humans answer `None`: the waiver exists only for the one-person tenant (D77).
async fn sole_human_tx(conn: &mut PgConnection) -> Result<Option<Uuid>, ApprovalPolicyStoreError> {
    let users: Vec<Uuid> = sqlx::query_scalar(
        "SELECT m.user_id FROM membership m
           JOIN app_user u ON u.id = m.user_id
          WHERE u.kind = 'human' AND u.status = 'active'",
    )
    .fetch_all(&mut *conn)
    .await?;
    Ok(match users.as_slice() {
        [only] => Some(*only),
        _ => None,
    })
}

/// A stored `allowed` row is effective only while the tenant has exactly one human member, and
/// until its end date.
fn effective(policy: ApprovalPolicy, sole_holder: bool) -> ApprovalPolicy {
    let holds = sole_holder && applies(policy.expires_at, Utc::now());
    if policy.self_approval == SelfApproval::Allowed && !holds {
        ApprovalPolicy {
            self_approval: SelfApproval::Forbidden,
            ..policy
        }
    } else {
        policy
    }
}

/// The tenant's effective policy for one action, or `None` when it has set none.
///
/// The caller applies the safe default (`ApprovalPolicy::default_for`) — a read never invents a
/// row, and an absent policy must not read as a waiver. A stored `allowed` row reads `forbidden`
/// in a tenant that is not a sole-holder tenant (D77).
pub async fn get(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<Option<ApprovalPolicy>, ApprovalPolicyStoreError> {
    let Some(policy) = stored(conn, tenant, action).await? else {
        return Ok(None);
    };
    let sole = sole_human_tx(conn).await?.is_some();
    Ok(Some(effective(policy, sole)))
}

/// Every effective policy the tenant has set, by action name.
pub async fn list(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ApprovalPolicy>, ApprovalPolicyStoreError> {
    let sole = sole_human_tx(conn).await?.is_some();
    let sql = format!("SELECT {COLUMNS} FROM approval_policy WHERE tenant_id = $1 ORDER BY action");
    let rows: Vec<PolicyRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(conn)
        .await?;
    rows.into_iter()
        .map(|row| row.into_policy().map(|policy| effective(policy, sole)))
        .collect()
}

/// The sole human's id when the stored policy for `action` allows self-approval and the tenant has
/// exactly one active human member. **The decision writer's read (D77).**
///
/// An absent, `forbidden`, ended or unreadable policy answers `None`: the strict §5.4 rule.
pub async fn sole_holder_approver(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<Option<Uuid>, ApprovalPolicyStoreError> {
    let policy = match stored(conn, tenant, action).await {
        Ok(Some(policy)) => policy,
        Ok(None) => return Ok(None),
        // A row this build cannot parse authorises nothing: the strict rule, never a 500 on
        // the decision path.
        Err(ApprovalPolicyStoreError::Vocabulary { .. }) => return Ok(None),
        Err(error) => return Err(error),
    };
    if policy.self_approval != SelfApproval::Allowed || !applies(policy.expires_at, Utc::now()) {
        return Ok(None);
    }
    sole_human_tx(conn).await
}

/// The agent role the tenant gave this kind of gate to. **The one reader of the autonomy setting.**
///
/// `None` leaves the decision with a person: no row, a row for another approver kind, a missing,
/// unreadable or unknown role, a row that no person set, a row past its end date, and every gate
/// [`agent_role_refusal`] names.
///
/// The row is read under a shared lock that lasts as long as the caller's transaction, so a
/// setting is not changed or withdrawn between this read and the commit of what relies on it. The
/// one that changes it waits; it holds no lock that a reader waits for while it does. A read-only
/// transaction writes nothing that could rely on the setting and takes no lock.
pub async fn agent_setting_for(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
) -> Result<Option<AgentSetting>, sqlx::Error> {
    if agent_role_refusal(gate).is_some() {
        return Ok(None);
    }
    let read_only: bool =
        sqlx::query_scalar("SELECT current_setting('transaction_read_only')::boolean")
            .fetch_one(&mut *conn)
            .await?;
    let lock = if read_only { "" } else { "FOR SHARE" };
    let sql = format!(
        "SELECT conditions, updated_by, updated_at, expires_at FROM approval_policy
          WHERE tenant_id = $1 AND action = $2 AND approver_kind = 'agent' {lock}"
    );
    let row: Option<(Value, Option<Uuid>, Timestamp, Option<Timestamp>)> =
        sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(gate)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((conditions, Some(set_by), set_at, expires_at)) = row else {
        return Ok(None);
    };
    if !applies(expires_at, Utc::now()) {
        return Ok(None);
    }
    let Some(role) = AgentRole::from_conditions(&conditions) else {
        return Ok(None);
    };
    let by_a_person = crate::approval::account_is_person_tx(&mut *conn, set_by).await?;
    Ok(by_a_person.then_some(AgentSetting {
        role,
        set_by,
        set_at,
        expires_at,
    }))
}

/// The role of [`agent_setting_for`].
pub async fn agent_role_for(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
) -> Result<Option<AgentRole>, sqlx::Error> {
    let setting = agent_setting_for(conn, tenant, gate).await?;
    Ok(setting.map(|setting| setting.role))
}

/// Refuse a row that names an agent and is not the autonomy setting [`agent_setting_for`] reads, so
/// no writer stores one that looks like a decision and is none.
async fn refuse_unreadable_agent_role(
    conn: &mut PgConnection,
    policy: &ApprovalPolicy,
    updated_by: Option<Uuid>,
) -> Result<(), ApprovalPolicyStoreError> {
    if policy.approver_kind != ApproverKind::Agent {
        return Ok(());
    }
    let by_a_person = match updated_by {
        Some(set_by) => crate::approval::account_is_person_tx(conn, set_by).await?,
        None => false,
    };
    let why = if let Some(why) = agent_role_refusal(&policy.action) {
        why
    } else if AgentRole::from_conditions(&policy.conditions).is_none() {
        "conditions must be exactly one known agent_role"
    } else if !by_a_person {
        "only a person gives a gate to an agent role"
    } else {
        return Ok(());
    };
    Err(ApprovalPolicyStoreError::AgentRoleRefused { why })
}

/// Insert or replace the tenant's policy for one action.
pub async fn set(
    conn: &mut PgConnection,
    tenant: TenantId,
    policy: &ApprovalPolicy,
    updated_by: Option<Uuid>,
) -> Result<ApprovalPolicy, ApprovalPolicyStoreError> {
    // D77: the waiver exists only for the one-person tenant. A second principal refuses it here,
    // and `effective`/`sole_holder_approver` make any row stored while alone inert afterwards.
    if policy.self_approval == SelfApproval::Allowed && sole_human_tx(conn).await?.is_none() {
        return Err(ApprovalPolicyStoreError::SelfApprovalAllowed);
    }
    refuse_unreadable_agent_role(&mut *conn, policy, updated_by).await?;
    sqlx::query(
        "INSERT INTO approval_policy (tenant_id, action, approval, self_approval, approver_kind,
                                      conditions, expires_at, required_decisions, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (tenant_id, action) DO UPDATE
            SET approval = excluded.approval,
                self_approval = excluded.self_approval,
                approver_kind = excluded.approver_kind,
                conditions = excluded.conditions,
                expires_at = excluded.expires_at,
                required_decisions = excluded.required_decisions,
                updated_by = excluded.updated_by,
                updated_at = now()",
    )
    .bind(tenant.as_uuid())
    .bind(&policy.action)
    .bind(policy.approval.as_str())
    .bind(policy.self_approval.as_str())
    .bind(policy.approver_kind.as_str())
    .bind(&policy.conditions)
    .bind(policy.expires_at)
    .bind(i32::from(policy.required_decisions))
    .bind(updated_by)
    .execute(conn)
    .await?;
    Ok(policy.clone())
}

/// Whether this action runs without an approval. **The gate's read.**
///
/// A waiver is earned, never unconditional (§9.3 / D34): the row must say `waived` **and** name
/// the `auto` approver kind **and** be in force at `now` **and** carry a parseable
/// [`AutoMergeConditions`] document. A missing row, a bare `waived` row with a human approver, an
/// expired row or an unparseable condition set answers `false`: the strict behaviour. A
/// destructive call is never admitted because the policy could not be read, and an
/// [`always_person`] action is never admitted by a policy at all.
pub async fn waives(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<bool, ApprovalPolicyStoreError> {
    if always_person(action) {
        return Ok(false);
    }
    match get(conn, tenant, action).await {
        Ok(Some(policy)) => Ok(policy.approval == ApprovalRequirement::Waived
            && policy.approver_kind == ApproverKind::Auto
            && auto_merge_in_force(policy.expires_at, Utc::now())
            && AutoMergeConditions::parse(&policy.conditions).is_ok()),
        Ok(None) => Ok(false),
        Err(ApprovalPolicyStoreError::Vocabulary { .. }) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Whether the requester of a gate on `action` may decide it themselves. **The decide path's read.**
///
/// A missing row answers `false`: §5.4 is the default, not a permission. `allowed` answers `true`
/// only in a sole-holder tenant (D77).
pub async fn allows_self_approval(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<bool, ApprovalPolicyStoreError> {
    Ok(sole_holder_approver(conn, tenant, action).await?.is_some())
}

/// Whether the tenant's policy lets this decider kind decide the action's gate.
///
/// The lane's rule (SPEC_V2 §5.4): a policy's `approver_kind` names who may decide; an absent
/// policy is the strict `human` default. The union's vocabulary adds `auto` (T6's earned
/// auto-merge policy), whose decisions are the deterministic policy engine's, so a `rule`
/// decider satisfies it. The writer still refuses a requester deciding their own gate.
///
/// An agent is admitted only by the autonomy setting ([`agent_role_for`]), and an
/// [`always_person`] gate admits a person alone. From a policy's end date on a person decides; an
/// `auto` policy without one is not in force, as [`waives`] reads it.
pub async fn allows_approver_kind(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
    decider: conveyor_domain::DeciderKind,
) -> Result<bool, ApprovalPolicyStoreError> {
    if decider == conveyor_domain::DeciderKind::Agent {
        return Ok(agent_role_for(conn, tenant, action).await?.is_some());
    }
    if always_person(action) {
        return Ok(decider == conveyor_domain::DeciderKind::Human);
    }
    let policy = match get(&mut *conn, tenant, action).await? {
        Some(policy) => policy,
        None => ApprovalPolicy::default_for(action),
    };
    let now = Utc::now();
    let wanted = match policy.approver_kind {
        // An auto policy is decided by the engine's deterministic rule path.
        ApproverKind::Auto if auto_merge_in_force(policy.expires_at, now) => ApproverKind::Rule,
        ApproverKind::Auto => ApproverKind::Human,
        other if applies(policy.expires_at, now) => other,
        _ => ApproverKind::Human,
    };
    Ok(wanted == ApproverKind::from(decider))
}
