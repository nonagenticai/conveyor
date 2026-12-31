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
//! `action` is the action's own name, which is the same string `approval.gate` carries for a
//! destructive gate — that equality is what lets the decide path read this policy for the gate it
//! is about to resolve without any caller naming the action again.

use std::str::FromStr;

use chrono::Utc;
use conveyor_domain::TenantId;
use conveyor_domain::Timestamp;
use conveyor_domain::development::{ApproverKind, AutoMergeConditions, auto_merge_in_force};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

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

/// A stored `allowed` row is effective only while the tenant has exactly one human member.
fn effective(policy: ApprovalPolicy, sole_holder: bool) -> ApprovalPolicy {
    if policy.self_approval == SelfApproval::Allowed && !sole_holder {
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
/// An absent, `forbidden` or unreadable policy answers `None`: the strict §5.4 rule.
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
    if policy.self_approval != SelfApproval::Allowed {
        return Ok(None);
    }
    sole_human_tx(conn).await
}

/// Take turns with every other writer of this action's policy until the transaction ends.
///
/// A row lock would not do: the row may not exist yet.
pub async fn lock_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<(), ApprovalPolicyStoreError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("approval_policy:{}:{action}", tenant.as_uuid()))
        .execute(conn)
        .await?;
    Ok(())
}

/// The policy as it is stored, or the default: what a change of it replaces.
pub async fn stored_or_default(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<ApprovalPolicy, ApprovalPolicyStoreError> {
    Ok(stored(conn, tenant, action)
        .await?
        .unwrap_or_else(|| ApprovalPolicy::default_for(action)))
}

/// Record that an approved gate was used for a policy change. `false` when it already was.
pub async fn use_change_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    change: &Value,
) -> Result<bool, ApprovalPolicyStoreError> {
    let used = sqlx::query(
        "UPDATE approval
            SET meta = meta || jsonb_build_object('used', $3::jsonb),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'approved' AND NOT meta ? 'used'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(change)
    .execute(conn)
    .await?;
    Ok(used.rows_affected() == 1)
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
    lock_tx(&mut *conn, tenant, &policy.action).await?;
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
/// destructive call is never admitted because the policy could not be read.
pub async fn waives(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<bool, ApprovalPolicyStoreError> {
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
pub async fn allows_approver_kind(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
    decider: conveyor_domain::DeciderKind,
) -> Result<bool, ApprovalPolicyStoreError> {
    let policy = match get(&mut *conn, tenant, action).await? {
        Some(policy) => policy,
        None => ApprovalPolicy::default_for(action),
    };
    let wanted = match policy.approver_kind {
        // An auto policy is decided by the engine's deterministic rule path.
        ApproverKind::Auto => ApproverKind::Rule,
        other => other,
    };
    Ok(wanted == ApproverKind::from(decider))
}
