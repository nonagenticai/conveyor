#![forbid(unsafe_code)]
//! The prompt audit's store: the audit row, its findings, the decision gate and the cadence
//! helpers (S16).
//!
//! Findings are inert without a person: [`decide_finding_tx`] only moves `open → accepted |
//! rejected`; a process finding's `accepted → applied` belongs to an ordinary
//! `processes.update`, while a recipe finding's `accepted → applied` is [`apply_finding_tx`],
//! the store behind `prompt_findings.apply` that creates the next recipe draft through the
//! catalogue. The audit itself never writes the surface it audits (CONTRACT §18).
//!
//! The after-N-executions trigger reads the ledger, never a counter column: [`calls_since_last_audit_tx`]
//! counts `inference_call` rows since the tenant's newest audit and excludes the audit's own call
//! (`call_role = 'audit'`), so an audit cannot re-trigger itself.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::prompt_audit::{
    ApplyError, AuditSettings, AuditStatus, FindingAction, FindingApplication, FindingDraft,
    FindingError, FindingIdentity, FindingStatus, apply_finding,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::prompt::{
    NewPrompt, NewPromptSection, PromptStoreError, create_prompt_tx, get_prompt_tx,
};

/// The built-in audit prompt's versioned reference.
pub const PROMPT_REF_V1: &str = "prompt_audit@1";

/// Why a prompt-audit operation failed.
#[derive(Debug, thiserror::Error)]
pub enum PromptAuditStoreError {
    /// No such row in this tenant.
    #[error("the prompt audit row does not exist in this tenant")]
    NotFound,
    /// A transition the domain's state machine does not allow.
    #[error("{0}")]
    Illegal(String),
    /// A finding's status does not allow the requested transition (a different decision, or an
    /// application of a finding that is not accepted).
    #[error(
        "the finding cannot transition from status {0}: only an open finding can be decided and \
         only an accepted finding can be applied"
    )]
    AlreadyDecided(String),
    /// A finding draft the DDL would refuse.
    #[error(transparent)]
    Invalid(#[from] FindingError),
    /// The finding cannot be applied mechanically (non-recipe finding, unsupported action, or no
    /// replacement text).
    #[error("{0}")]
    NotApplicable(String),
    /// The recipe section the finding was recorded against has moved or changed.
    #[error("{0}")]
    Stale(String),
    /// The prompt catalogue refused the read of the base version or the draft write.
    #[error(transparent)]
    Prompt(#[from] PromptStoreError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One `prompt_audit` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PromptAuditRow {
    /// The row id.
    pub id: Uuid,
    /// The requested scope document.
    pub scope: Value,
    /// The model the audit calls.
    pub target_model: String,
    /// The prompt family (`prompt_audit@1`).
    pub prompt_ref: String,
    /// `queued | running | succeeded | failed`.
    pub status: String,
    /// Findings persisted by a successful run.
    pub finding_count: i32,
    /// Why a failed run failed.
    pub error: Option<String>,
    /// The human who started a manual audit; `NULL` for an event-created one.
    pub requested_by: Option<Uuid>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One `prompt_audit_finding` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct FindingRow {
    /// The row id.
    pub id: Uuid,
    /// The owning audit.
    pub audit_id: Uuid,
    /// Where the finding applies.
    pub location: String,
    /// The text it is about.
    pub evidence: String,
    /// The anti-pattern code.
    pub pattern: String,
    /// Why it is obsolete.
    pub why_obsolete: String,
    /// `high | medium | low`.
    pub confidence: String,
    /// `remove | rewrite | move | replace_with_api_feature | add | flag`.
    pub action: String,
    /// The proposed replacement.
    pub replacement: Option<String>,
    /// The recipe key, for a `recipe:` finding.
    pub prompt_key: Option<String>,
    /// The recipe version, for a `recipe:` finding.
    pub prompt_version: Option<i32>,
    /// The section position, for a `recipe:` finding.
    pub section_position: Option<i32>,
    /// SHA-256 of the section template, for a `recipe:` finding.
    pub section_sha256: Option<String>,
    /// `open | accepted | rejected | applied`.
    pub status: String,
    /// The person who decided.
    pub decided_by: Option<Uuid>,
    /// When they decided.
    pub decided_at: Option<DateTime<Utc>>,
    /// The person who applied the finding to a recipe (`applied` only).
    pub applied_by: Option<Uuid>,
    /// When they applied it.
    pub applied_at: Option<DateTime<Utc>>,
    /// The draft prompt version the application created.
    pub applied_prompt_id: Option<Uuid>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// A new audit row.
#[derive(Clone, Debug)]
pub struct NewPromptAudit {
    /// The requested scope.
    pub scope: Value,
    /// The model the run calls.
    pub target_model: String,
    /// The prompt family; always [`PROMPT_REF_V1`] today.
    pub prompt_ref: String,
    /// The human who started it, or `None` for the cadence trigger.
    pub requested_by: Option<Uuid>,
}

const AUDIT_COLUMNS: &str = "id, scope, target_model, prompt_ref, status, finding_count, error,
    requested_by, created_at, updated_at";
const FINDING_COLUMNS: &str = "id, audit_id, location, evidence, pattern, why_obsolete, confidence,
    action, replacement, prompt_key, prompt_version, section_position, section_sha256, status,
    decided_by, decided_at, applied_by, applied_at, applied_prompt_id, created_at, updated_at";

/// Insert an audit in the caller's transaction.
pub async fn insert_audit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    audit: &NewPromptAudit,
) -> Result<Uuid, PromptAuditStoreError> {
    let sql = format!(
        "INSERT INTO prompt_audit (tenant_id, scope, target_model, prompt_ref, requested_by)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {AUDIT_COLUMNS}"
    );
    let row: PromptAuditRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&audit.scope)
        .bind(&audit.target_model)
        .bind(&audit.prompt_ref)
        .bind(audit.requested_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.id)
}

/// Insert an event-created audit, unless one is already live for the tenant.
///
/// The partial unique index `prompt_audit_auto_live_idx` is the race guard: two captured calls
/// that both cross the threshold conflict on `(tenant_id)` and only one row is inserted. The
/// caller enqueues the job **only** when this returns `Some`.
pub async fn insert_auto_audit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    audit: &NewPromptAudit,
) -> Result<Option<Uuid>, PromptAuditStoreError> {
    let sql = format!(
        "INSERT INTO prompt_audit (tenant_id, scope, target_model, prompt_ref, requested_by)
         VALUES ($1, $2, $3, $4, NULL)
         ON CONFLICT (tenant_id) WHERE status IN ('queued', 'running') AND requested_by IS NULL
         DO NOTHING
         RETURNING {AUDIT_COLUMNS}"
    );
    let row: Option<PromptAuditRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&audit.scope)
        .bind(&audit.target_model)
        .bind(&audit.prompt_ref)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(|row| row.id))
}

/// Read one audit in the caller's tenant.
pub async fn get_audit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<PromptAuditRow>, PromptAuditStoreError> {
    let sql = format!("SELECT {AUDIT_COLUMNS} FROM prompt_audit WHERE tenant_id = $1 AND id = $2");
    let row: Option<PromptAuditRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// List the tenant's audits, newest first.
pub async fn list_audits_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    before: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<PromptAuditRow>, PromptAuditStoreError> {
    let sql = format!(
        "SELECT {AUDIT_COLUMNS}
           FROM prompt_audit
          WHERE tenant_id = $1
            AND ($2::timestamptz IS NULL OR (created_at, id) < ($2, $3))
          ORDER BY created_at DESC, id DESC
          LIMIT $4"
    );
    let rows: Vec<PromptAuditRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(before.map(|(at, _)| at))
        .bind(before.map(|(_, id)| id))
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Rewrite an audit's stored scope.
///
/// The run records a typed `not_applicable` reason here when a declared surface has no text to
/// audit (S16 CCR-7); the count limit on the column still applies.
pub async fn set_audit_scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    scope: &serde_json::Value,
) -> Result<(), PromptAuditStoreError> {
    let updated = sqlx::query(
        "UPDATE prompt_audit
            SET scope = $3,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(scope)
    .execute(conn)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(PromptAuditStoreError::NotFound);
    }
    Ok(())
}

/// Running prompt audits whose owning `prompt_audit.run` job is gone and whose row has not
/// moved since `cutoff` — orphans left by a dead or missing worker.
///
/// A `pending` or `running` job is alive (even one whose lease expired and awaits reclaim), so
/// its audit is excluded; a freshly transitioned row (`updated_at > cutoff`) is excluded too,
/// so the sweep cannot race a job that has just moved the audit to `running`.
pub async fn orphaned_running_audits_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cutoff: DateTime<Utc>,
    limit: i64,
) -> Result<Vec<PromptAuditRow>, PromptAuditStoreError> {
    let sql = format!(
        "SELECT {AUDIT_COLUMNS} FROM prompt_audit
          WHERE tenant_id = $1
            AND status = 'running'
            AND updated_at <= $2
            AND NOT EXISTS (
                SELECT 1 FROM job
                 WHERE job.tenant_id = prompt_audit.tenant_id
                   AND job.kind = 'prompt_audit.run'
                   AND job.status IN ('pending', 'running')
                   AND job.payload->>'audit_id' = prompt_audit.id::text
            )
          ORDER BY created_at, id
          LIMIT $3"
    );
    let rows: Vec<PromptAuditRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cutoff)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Advance an audit through the state machine. A same-status replay is a no-op, not an error.
pub async fn transition_audit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    to: AuditStatus,
    finding_count: Option<i32>,
    error: Option<&str>,
) -> Result<PromptAuditRow, PromptAuditStoreError> {
    let sql = format!(
        "SELECT {AUDIT_COLUMNS} FROM prompt_audit WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<PromptAuditRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current = row.ok_or(PromptAuditStoreError::NotFound)?;
    let from = AuditStatus::parse(&current.status).ok_or_else(|| {
        PromptAuditStoreError::Illegal(format!("unknown audit status {}", current.status))
    })?;
    if from == to {
        return Ok(current);
    }
    if !from.may_transition_to(to) {
        return Err(PromptAuditStoreError::Illegal(format!(
            "an audit cannot move from {} to {}",
            from.as_str(),
            to.as_str()
        )));
    }
    let sql = format!(
        "UPDATE prompt_audit
            SET status = $3,
                finding_count = coalesce($4, finding_count),
                error = coalesce($5, error),
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {AUDIT_COLUMNS}"
    );
    let row: PromptAuditRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(to.as_str())
        .bind(finding_count)
        .bind(error)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Persist one finding under an audit resolved in the caller's tenant.
pub async fn insert_finding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    audit_id: Uuid,
    draft: &FindingDraft,
) -> Result<Uuid, PromptAuditStoreError> {
    insert_finding_with_identity_tx(conn, tenant, audit_id, draft, None).await
}

/// Persist one finding with the server-computed recipe identity, when the finding came from a
/// `recipe:` surface item. The identity is validated before the insert; a partial or malformed
/// identity is a refusal, not a 500.
pub async fn insert_finding_with_identity_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    audit_id: Uuid,
    draft: &FindingDraft,
    identity: Option<&FindingIdentity>,
) -> Result<Uuid, PromptAuditStoreError> {
    draft.validate()?;
    if let Some(identity) = identity {
        identity.validate()?;
    }
    // The FK alone would accept another tenant's audit: its RI check runs as the table owner and
    // bypasses RLS. Resolve the parent in-tenant first (data-arch §2.17, trap 7).
    let (exists,): (bool,) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM prompt_audit WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_one(&mut *conn)
    .await?;
    if !exists {
        return Err(PromptAuditStoreError::NotFound);
    }
    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO prompt_audit_finding (
             tenant_id, audit_id, location, evidence, pattern, why_obsolete,
             confidence, action, replacement,
             prompt_key, prompt_version, section_position, section_sha256
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .bind(&draft.location)
    .bind(&draft.evidence)
    .bind(draft.pattern.as_str())
    .bind(&draft.why_obsolete)
    .bind(draft.confidence.as_str())
    .bind(draft.action.as_str())
    .bind(&draft.replacement)
    .bind(identity.map(|identity| identity.prompt_key.as_str()))
    .bind(identity.map(|identity| identity.prompt_version))
    .bind(identity.map(|identity| identity.section_position))
    .bind(identity.map(|identity| identity.section_sha256.as_str()))
    .fetch_one(&mut *conn)
    .await?;
    Ok(id)
}

/// The finding list filters.
#[derive(Clone, Debug, Default)]
pub struct ListFindings {
    /// Restrict to one audit.
    pub audit_id: Option<Uuid>,
    /// Restrict to one status.
    pub status: Option<String>,
    /// Restrict to one confidence.
    pub confidence: Option<String>,
    /// The keyset cursor.
    pub before: Option<(DateTime<Utc>, Uuid)>,
    /// Page size.
    pub limit: i64,
}

/// List the tenant's findings, newest first.
pub async fn list_findings_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &ListFindings,
) -> Result<Vec<FindingRow>, PromptAuditStoreError> {
    let sql = format!(
        "SELECT {FINDING_COLUMNS}
           FROM prompt_audit_finding
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR audit_id = $2)
            AND ($3::text IS NULL OR status = $3)
            AND ($4::text IS NULL OR confidence = $4)
            AND ($5::timestamptz IS NULL OR (created_at, id) < ($5, $6))
          ORDER BY created_at DESC, id DESC
          LIMIT $7"
    );
    let rows: Vec<FindingRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(filter.audit_id)
        .bind(filter.status.as_deref())
        .bind(filter.confidence.as_deref())
        .bind(filter.before.map(|(at, _)| at))
        .bind(filter.before.map(|(_, id)| id))
        .bind(filter.limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Decide one finding. A same-decision replay is a no-op; a different one is refused.
pub async fn decide_finding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    finding_id: Uuid,
    decision: FindingStatus,
    decided_by: Uuid,
) -> Result<FindingRow, PromptAuditStoreError> {
    let sql = format!(
        "SELECT {FINDING_COLUMNS} FROM prompt_audit_finding
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<FindingRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(finding_id)
        .fetch_optional(&mut *conn)
        .await?;
    let current = row.ok_or(PromptAuditStoreError::NotFound)?;
    let from = FindingStatus::parse(&current.status).ok_or_else(|| {
        PromptAuditStoreError::Illegal(format!("unknown finding status {}", current.status))
    })?;
    if from == decision {
        return Ok(current);
    }
    if !from.may_transition_to(decision) {
        return Err(PromptAuditStoreError::AlreadyDecided(current.status));
    }
    let sql = format!(
        "UPDATE prompt_audit_finding
            SET status = $3, decided_by = $4, decided_at = now(), updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {FINDING_COLUMNS}"
    );
    let row: FindingRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(finding_id)
        .bind(decision.as_str())
        .bind(decided_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// The result of applying an accepted recipe finding: the updated finding and the draft version
/// the application created.
#[derive(Clone, Debug)]
pub struct AppliedFinding {
    /// The updated finding row (`status = 'applied'`).
    pub finding: FindingRow,
    /// The new draft prompt row id (also recorded in `finding.applied_prompt_id`).
    pub prompt_id: Uuid,
    /// The recipe key.
    pub prompt_key: String,
    /// The new draft version (`prompt.version`).
    pub prompt_version: i32,
}

/// Apply one accepted recipe finding to the recipe's **latest** version, creating the next
/// version as a `draft` and updating the finding `accepted → applied` in the caller's
/// transaction.
///
/// The finding row is locked first; the key's per-recipe advisory lock (the same pair
/// `create_prompt_tx` takes) then serializes the latest-version read and the draft write with
/// every other catalogue write for the key. A draft already existing is refused with
/// [`PromptStoreError::DraftExists`] before the staleness check, so the caller is told to
/// activate or discard the draft rather than receiving a confusing stale error.
///
/// No auto-activation: the new version is a draft and still goes through the activation gate.
pub async fn apply_finding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    finding_id: Uuid,
    applied_by: Uuid,
    allow_stale: bool,
) -> Result<AppliedFinding, PromptAuditStoreError> {
    let sql = format!(
        "SELECT {FINDING_COLUMNS} FROM prompt_audit_finding
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<FindingRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(finding_id)
        .fetch_optional(&mut *conn)
        .await?;
    let current = row.ok_or(PromptAuditStoreError::NotFound)?;
    let from = FindingStatus::parse(&current.status).ok_or_else(|| {
        PromptAuditStoreError::Illegal(format!("unknown finding status {}", current.status))
    })?;
    if !from.may_transition_to(FindingStatus::Applied) {
        return Err(PromptAuditStoreError::AlreadyDecided(current.status));
    }
    let Some(prompt_key) = current.prompt_key.clone() else {
        return Err(PromptAuditStoreError::NotApplicable(
            "the finding has no recipe identity".to_owned(),
        ));
    };
    let (Some(prompt_version), Some(section_position), Some(section_sha256)) = (
        current.prompt_version,
        current.section_position,
        current.section_sha256.clone(),
    ) else {
        return Err(PromptAuditStoreError::NotApplicable(
            "the finding has no recipe identity".to_owned(),
        ));
    };
    let action = FindingAction::parse(&current.action).ok_or_else(|| {
        PromptAuditStoreError::Illegal(format!("unknown finding action {}", current.action))
    })?;
    if !matches!(
        action,
        FindingAction::Rewrite | FindingAction::Add | FindingAction::Remove
    ) {
        return Err(PromptAuditStoreError::NotApplicable(format!(
            "a {} finding has no mechanical section change",
            action.as_str()
        )));
    }

    // Same advisory lock key as `store::prompt::create_prompt_tx` (private there): the latest
    // version read and the draft write must share one serial order per key.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext('prompt:' || $2))")
        .bind(tenant.as_uuid().to_string())
        .bind(&prompt_key)
        .execute(&mut *conn)
        .await?;
    let draft: Option<i32> = sqlx::query_scalar(
        "SELECT version FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND status = 'draft'",
    )
    .bind(tenant.as_uuid())
    .bind(&prompt_key)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(version) = draft {
        return Err(PromptAuditStoreError::Prompt(
            PromptStoreError::DraftExists {
                key: prompt_key,
                version,
            },
        ));
    }
    let latest: Option<i32> =
        sqlx::query_scalar("SELECT max(version) FROM prompt WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&prompt_key)
            .fetch_one(&mut *conn)
            .await?;
    let latest = latest.ok_or(PromptAuditStoreError::Prompt(PromptStoreError::NotFound))?;
    let base = get_prompt_tx(&mut *conn, tenant, &prompt_key, latest)
        .await?
        .ok_or(PromptAuditStoreError::Prompt(PromptStoreError::NotFound))?;
    let sections = apply_finding(
        &base.definition,
        &FindingApplication {
            action,
            replacement: current.replacement.clone(),
            section_position,
            section_sha256,
            prompt_version,
        },
        allow_stale,
    )
    .map_err(|error| match error {
        ApplyError::NotApplicable(detail) => PromptAuditStoreError::NotApplicable(detail),
        ApplyError::Stale(detail) => PromptAuditStoreError::Stale(detail),
    })?;
    let created = create_prompt_tx(
        &mut *conn,
        tenant,
        &NewPrompt {
            key: base.definition.key.clone(),
            title: base.definition.title.clone(),
            budget_chars: base.definition.budget_chars,
            sections: sections
                .into_iter()
                .map(|section| NewPromptSection {
                    position: section.position,
                    source: section.source,
                    required: section.required,
                    template: section.template,
                    selector: section.selector,
                    budget_chars: section.budget_chars,
                })
                .collect(),
            prepare: base.prepare.to_json(),
        },
    )
    .await?;
    let sql = format!(
        "UPDATE prompt_audit_finding
            SET status = 'applied',
                applied_by = $3,
                applied_at = now(),
                applied_prompt_id = $4,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {FINDING_COLUMNS}"
    );
    let finding: FindingRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(finding_id)
        .bind(applied_by)
        .bind(created.id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(AppliedFinding {
        finding,
        prompt_id: created.id,
        prompt_key: created.definition.key,
        prompt_version: created.definition.version,
    })
}

/// The tenant's cadence policy, read from `tenant.settings`.
pub async fn audit_settings_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<AuditSettings, PromptAuditStoreError> {
    let row: Option<(Value,)> = sqlx::query_as("SELECT settings FROM tenant WHERE id = $1")
        .bind(tenant.as_uuid())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .map(|(settings,)| AuditSettings::from_settings(&settings))
        .unwrap_or_default())
}

/// How many captured calls have happened since the tenant's newest audit.
///
/// The ledger is the counter (no column can drift), and every audit-role call
/// (`call_role = 'audit'`) is excluded so an audit cannot re-trigger the cadence it is
/// servicing. That covers the prompt audit's own call (`prompt_audit@1`) and an eval audit's
/// tier-3 reviewer (`apps/server/src/eval_audit.rs`): both are audit calls, not prompt
/// executions. The predicate deliberately matches migration 0219's partial index
/// `inference_call_audit_count_idx`.
pub async fn calls_since_last_audit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<i64, PromptAuditStoreError> {
    let (count,): (i64,) = sqlx::query_as(
        "SELECT count(*)::bigint
           FROM inference_call
          WHERE tenant_id = $1
            AND created_at > coalesce(
                (SELECT max(created_at) FROM prompt_audit WHERE tenant_id = $1),
                '-infinity'::timestamptz)
            AND call_role IS DISTINCT FROM 'audit'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await?;
    Ok(count)
}
