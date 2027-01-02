#![forbid(unsafe_code)]
//! The governance & compliance domain store (#2983): obligations, controls and their mapping,
//! assessments with control tests, findings with CAPA actions, time-boxed exceptions, plus the
//! policy-review metadata read model over the existing policy tables.
//!
//! Every function is `_tx`: the caller has already opened a tenant-scoped transaction and binds
//! the tenant explicitly (CONTRACT §2). Every write is either create or an `If-Match`
//! version-guarded update (`UPDATE … WHERE id = $ AND version = $`), and a missing row is a
//! `NotFound` while a stale version is a `Stale`.

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// Why a compliance store operation failed.
#[derive(Debug, thiserror::Error)]
pub enum ComplianceStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The row moved underneath the caller.
    #[error("the {0} moved; the caller's version is stale")]
    Stale(&'static str),
    /// A rule refused the write.
    #[error(transparent)]
    Illegal(#[from] ComplianceRule),
    /// A scoping or configuration conflict.
    #[error("the {what} conflicts: {why}")]
    Conflict {
        /// The row kind.
        what: &'static str,
        /// Why.
        why: String,
    },
}

/// The compliance domain's refusal vocabulary.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ComplianceRule {
    /// An obligation is missing a required field.
    #[error("the obligation needs {missing}")]
    ObligationIncomplete {
        /// The missing field.
        missing: &'static str,
    },
    /// A control is missing a required field.
    #[error("the control needs {missing}")]
    ControlIncomplete {
        /// The missing field.
        missing: &'static str,
    },
    /// An assessment is missing a required field.
    #[error("the assessment needs {missing}")]
    AssessmentIncomplete {
        /// The missing field.
        missing: &'static str,
    },
    /// The assessment period ends before it starts.
    #[error("the assessment period ends before it starts")]
    AssessmentPeriodInvalid,
    /// The assessment is not in progress.
    #[error("the assessment is not in progress")]
    AssessmentNotInProgress,
    /// A completed assessment needs at least one control test.
    #[error("a completed assessment needs at least one control test")]
    AssessmentHasNoTests,
    /// A control test is missing a required field.
    #[error("the control test needs {missing}")]
    TestIncomplete {
        /// The missing field.
        missing: &'static str,
    },
    /// A failed control test needs evidence.
    #[error("a failed control test needs evidence")]
    TestEvidenceRequired,
    /// A finding is missing a required field.
    #[error("the finding needs {missing}")]
    FindingIncomplete {
        /// The missing field.
        missing: &'static str,
    },
    /// A finding is already closed.
    #[error("the finding is already closed")]
    FindingAlreadyClosed,
    /// Closure is only through `verify_close`.
    #[error("a finding closes only through compliance.findings_verify_close")]
    FindingCloseRequiresVerify,
    /// A distinct verifier must close the finding.
    #[error("a distinct verifier must close the finding")]
    VerifierIsOwner,
    /// A finding needs closure evidence.
    #[error("a finding closes only with evidence")]
    ClosureEvidenceRequired,
    /// A finding needs a linked CAPA work package.
    #[error("a finding closes only with a linked CAPA work package")]
    CapaWorkPackageRequired,
    /// A CAPA action is missing a required field.
    #[error("the CAPA action needs {missing}")]
    CapaIncomplete {
        /// The missing field.
        missing: &'static str,
    },
    /// Verifying a CAPA action requires evidence.
    #[error("a CAPA action is verified only with evidence of the remediation")]
    CapaVerificationEvidenceRequired,
    /// The verifier must be distinct from the CAPA owner and the finding owner.
    #[error("the CAPA verifier must be distinct from the CAPA owner and the finding owner")]
    CapaVerifierNotDistinct,
    /// An exception is missing a required field.
    #[error("the exception needs {missing}")]
    ExceptionIncomplete {
        /// The missing field.
        missing: &'static str,
    },
    /// An exception expiry must be in the future.
    #[error("the exception expiry must be in the future")]
    ExpiryNotFuture,
    /// An exception is already closed.
    #[error("the exception is already closed")]
    ExceptionAlreadyClosed,
    /// An exception close needs evidence.
    #[error("the exception needs closure evidence")]
    ExceptionClosureEvidenceRequired,
    /// A distinct actor must close the exception.
    #[error("a distinct actor must close the exception")]
    ExceptionClosureSeparation,
}

/// A JSON evidence value is present when it carries something: a non-empty string, array or
/// object, a true flag, or any number. `null`, `false`, `""`, `[]` and `{}` are absent.
pub fn evidence_present(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        Value::Number(_) => true,
    }
}

async fn require_member(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
    what: &'static str,
) -> Result<(), ComplianceStoreError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM membership WHERE tenant_id = $1 AND user_id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .fetch_one(&mut *conn)
    .await?;
    if exists {
        Ok(())
    } else {
        Err(ComplianceStoreError::NotFound(what))
    }
}

async fn require_tenant_row(
    conn: &mut PgConnection,
    tenant: TenantId,
    table: &'static str,
    id: Uuid,
    what: &'static str,
) -> Result<(), ComplianceStoreError> {
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
    let exists: bool = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if exists {
        Ok(())
    } else {
        Err(ComplianceStoreError::NotFound(what))
    }
}

async fn stale_or_missing<T>(
    conn: &mut PgConnection,
    tenant: TenantId,
    table: &'static str,
    what: &'static str,
    id: Uuid,
) -> Result<T, ComplianceStoreError> {
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
    let exists: bool = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if exists {
        Err(ComplianceStoreError::Stale(what))
    } else {
        Err(ComplianceStoreError::NotFound(what))
    }
}

// ── compliance_obligation ────────────────────────────────────────────────────────────────

/// One compliance obligation as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ObligationRecord {
    /// Row id.
    pub id: Uuid,
    /// The framework.
    pub framework: String,
    /// The clause.
    pub clause: String,
    /// The citation.
    pub source_ref: String,
    /// The title.
    pub title: String,
    /// The obligation statement.
    pub statement: String,
    /// The accountable owner.
    pub owner_user_id: Uuid,
    /// Optional programme scope.
    pub programme_id: Option<Uuid>,
    /// Optional project scope.
    pub project_id: Option<Uuid>,
    /// The next review date.
    pub review_at: NaiveDate,
    /// active | review_due | retired.
    pub status: String,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

const OBLIGATION_COLUMNS: &str = "id, framework, clause, source_ref, title, statement, \
    owner_user_id, programme_id, project_id, review_at, status, version, created_at, updated_at";

/// An obligation to create.
#[derive(Clone, Debug)]
pub struct NewObligation {
    /// The framework.
    pub framework: Option<String>,
    /// The clause.
    pub clause: Option<String>,
    /// The citation.
    pub source_ref: String,
    /// The title.
    pub title: Option<String>,
    /// The statement.
    pub statement: String,
    /// The owner.
    pub owner_user_id: Option<Uuid>,
    /// Optional programme scope.
    pub programme_id: Option<Uuid>,
    /// Optional project scope.
    pub project_id: Option<Uuid>,
    /// The review date.
    pub review_at: Option<NaiveDate>,
    /// The status.
    pub status: Option<String>,
}

/// The fields an obligation update may change.
#[derive(Clone, Debug, Default)]
pub struct ObligationPatch {
    /// framework.
    pub framework: Option<String>,
    /// clause.
    pub clause: Option<String>,
    /// source_ref.
    pub source_ref: Option<String>,
    /// title.
    pub title: Option<String>,
    /// statement.
    pub statement: Option<String>,
    /// owner_user_id.
    pub owner_user_id: Option<Uuid>,
    /// programme_id.
    pub programme_id: Option<Uuid>,
    /// project_id.
    pub project_id: Option<Uuid>,
    /// review_at.
    pub review_at: Option<NaiveDate>,
    /// status.
    pub status: Option<String>,
}

fn trimmed(value: &Option<String>) -> &str {
    value.as_deref().map(str::trim).unwrap_or("")
}

/// Create a compliance obligation.
pub async fn create_obligation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewObligation,
) -> Result<ObligationRecord, ComplianceStoreError> {
    let framework = trimmed(&new.framework);
    if framework.is_empty() {
        return Err(ComplianceRule::ObligationIncomplete {
            missing: "framework",
        }
        .into());
    }
    let clause = trimmed(&new.clause);
    if clause.is_empty() {
        return Err(ComplianceRule::ObligationIncomplete { missing: "clause" }.into());
    }
    let title = trimmed(&new.title);
    if title.is_empty() {
        return Err(ComplianceRule::ObligationIncomplete { missing: "title" }.into());
    }
    let owner = new
        .owner_user_id
        .ok_or(ComplianceRule::ObligationIncomplete {
            missing: "owner_user_id",
        })?;
    let review_at = new.review_at.ok_or(ComplianceRule::ObligationIncomplete {
        missing: "review_at",
    })?;
    require_member(conn, tenant, owner, "owner").await?;
    if let Some(programme_id) = new.programme_id {
        require_tenant_row(conn, tenant, "programme", programme_id, "programme").await?;
    }
    if let Some(project_id) = new.project_id {
        require_tenant_row(conn, tenant, "project", project_id, "project").await?;
    }
    let status = new.status.as_deref().unwrap_or("active");
    let sql = format!(
        "INSERT INTO compliance_obligation
            (tenant_id, framework, clause, source_ref, title, statement, owner_user_id,
             programme_id, project_id, review_at, status)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING {OBLIGATION_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(framework)
        .bind(clause)
        .bind(&new.source_ref)
        .bind(title)
        .bind(&new.statement)
        .bind(owner)
        .bind(new.programme_id)
        .bind(new.project_id)
        .bind(review_at)
        .bind(status)
        .fetch_one(&mut *conn)
        .await
        .map_err(ComplianceStoreError::Database)
}

/// Read one obligation.
pub async fn get_obligation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ObligationRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {OBLIGATION_COLUMNS} FROM compliance_obligation
          WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List obligations, optionally filtered.
pub async fn list_obligations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    framework: Option<&str>,
    status: Option<&str>,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<ObligationRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {OBLIGATION_COLUMNS} FROM compliance_obligation
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR framework = $2)
            AND ($3::text IS NULL OR status = $3)
            AND ($4::uuid IS NULL OR project_id = $4)
            AND ($5::uuid IS NULL OR programme_id = $5)
          ORDER BY review_at ASC, framework, clause, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(framework)
        .bind(status)
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Update an obligation under `If-Match`.
pub async fn update_obligation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    patch: &ObligationPatch,
) -> Result<ObligationRecord, ComplianceStoreError> {
    if let Some(owner) = patch.owner_user_id {
        require_member(conn, tenant, owner, "owner").await?;
    }
    if let Some(programme_id) = patch.programme_id {
        require_tenant_row(conn, tenant, "programme", programme_id, "programme").await?;
    }
    if let Some(project_id) = patch.project_id {
        require_tenant_row(conn, tenant, "project", project_id, "project").await?;
    }
    let sql = format!(
        "UPDATE compliance_obligation SET
            framework = COALESCE($4, framework),
            clause = COALESCE($5, clause),
            source_ref = COALESCE($6, source_ref),
            title = COALESCE($7, title),
            statement = COALESCE($8, statement),
            owner_user_id = COALESCE($9, owner_user_id),
            programme_id = COALESCE($10, programme_id),
            project_id = COALESCE($11, project_id),
            review_at = COALESCE($12, review_at),
            status = COALESCE($13, status),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {OBLIGATION_COLUMNS}"
    );
    let row: Option<ObligationRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(patch.framework.as_deref())
        .bind(patch.clause.as_deref())
        .bind(patch.source_ref.as_deref())
        .bind(patch.title.as_deref())
        .bind(patch.statement.as_deref())
        .bind(patch.owner_user_id)
        .bind(patch.programme_id)
        .bind(patch.project_id)
        .bind(patch.review_at)
        .bind(patch.status.as_deref())
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(record) => Ok(record),
        None => {
            stale_or_missing(
                conn,
                tenant,
                "compliance_obligation",
                "compliance obligation",
                id,
            )
            .await
        }
    }
}

// ── compliance_control + compliance_control_obligation ───────────────────────────────────

/// One compliance control as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ControlRecord {
    /// Row id.
    pub id: Uuid,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Owner.
    pub owner_user_id: Uuid,
    /// Test frequency.
    pub test_frequency: String,
    /// Implementation notes.
    pub implementation_notes: String,
    /// Implementation evidence.
    pub evidence: Value,
    /// draft | active | retired.
    pub status: String,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

const CONTROL_COLUMNS: &str = "id, title, description, owner_user_id, test_frequency, \
    implementation_notes, evidence, status, version, created_at, updated_at";

/// A control to create.
#[derive(Clone, Debug)]
pub struct NewControl {
    /// Title.
    pub title: Option<String>,
    /// Description.
    pub description: String,
    /// Owner.
    pub owner_user_id: Option<Uuid>,
    /// Test frequency.
    pub test_frequency: Option<String>,
    /// Implementation notes.
    pub implementation_notes: String,
    /// Implementation evidence.
    pub evidence: Value,
    /// Status.
    pub status: Option<String>,
}

/// The fields a control update may change.
#[derive(Clone, Debug, Default)]
pub struct ControlPatch {
    /// title.
    pub title: Option<String>,
    /// description.
    pub description: Option<String>,
    /// owner_user_id.
    pub owner_user_id: Option<Uuid>,
    /// test_frequency.
    pub test_frequency: Option<String>,
    /// implementation_notes.
    pub implementation_notes: Option<String>,
    /// evidence.
    pub evidence: Option<Value>,
    /// status.
    pub status: Option<String>,
}

/// One control ↔ obligation mapping.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ControlObligationLinkRecord {
    /// Row id.
    pub id: Uuid,
    /// The control.
    pub control_id: Uuid,
    /// The obligation.
    pub obligation_id: Uuid,
    /// The version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

const LINK_COLUMNS: &str = "id, control_id, obligation_id, version, created_at, updated_at";

/// Create a control.
pub async fn create_control_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewControl,
) -> Result<ControlRecord, ComplianceStoreError> {
    let title = trimmed(&new.title);
    if title.is_empty() {
        return Err(ComplianceRule::ControlIncomplete { missing: "title" }.into());
    }
    let owner = new.owner_user_id.ok_or(ComplianceRule::ControlIncomplete {
        missing: "owner_user_id",
    })?;
    let frequency = trimmed(&new.test_frequency);
    if frequency.is_empty() {
        return Err(ComplianceRule::ControlIncomplete {
            missing: "test_frequency",
        }
        .into());
    }
    require_member(conn, tenant, owner, "owner").await?;
    let status = new.status.as_deref().unwrap_or("active");
    let sql = format!(
        "INSERT INTO compliance_control
            (tenant_id, title, description, owner_user_id, test_frequency,
             implementation_notes, evidence, status)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {CONTROL_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(title)
        .bind(&new.description)
        .bind(owner)
        .bind(frequency)
        .bind(&new.implementation_notes)
        .bind(&new.evidence)
        .bind(status)
        .fetch_one(&mut *conn)
        .await
        .map_err(ComplianceStoreError::Database)
}

/// Read one control.
pub async fn get_control_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ControlRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {CONTROL_COLUMNS} FROM compliance_control WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List controls, optionally filtered by status.
pub async fn list_controls_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
) -> Result<Vec<ControlRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {CONTROL_COLUMNS} FROM compliance_control
          WHERE tenant_id = $1 AND ($2::text IS NULL OR status = $2)
          ORDER BY title, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .fetch_all(&mut *conn)
        .await?)
}

/// Update a control under `If-Match`.
pub async fn update_control_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    patch: &ControlPatch,
) -> Result<ControlRecord, ComplianceStoreError> {
    if let Some(owner) = patch.owner_user_id {
        require_member(conn, tenant, owner, "owner").await?;
    }
    let sql = format!(
        "UPDATE compliance_control SET
            title = COALESCE($4, title),
            description = COALESCE($5, description),
            owner_user_id = COALESCE($6, owner_user_id),
            test_frequency = COALESCE($7, test_frequency),
            implementation_notes = COALESCE($8, implementation_notes),
            evidence = COALESCE($9, evidence),
            status = COALESCE($10, status),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {CONTROL_COLUMNS}"
    );
    let row: Option<ControlRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(patch.title.as_deref())
        .bind(patch.description.as_deref())
        .bind(patch.owner_user_id)
        .bind(patch.test_frequency.as_deref())
        .bind(patch.implementation_notes.as_deref())
        .bind(&patch.evidence)
        .bind(patch.status.as_deref())
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(record) => Ok(record),
        None => {
            stale_or_missing(conn, tenant, "compliance_control", "compliance control", id).await
        }
    }
}

/// Link a control to an obligation. Idempotent: a duplicate pair returns the existing row.
pub async fn link_control_obligation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    control_id: Uuid,
    obligation_id: Uuid,
) -> Result<ControlObligationLinkRecord, ComplianceStoreError> {
    require_tenant_row(
        conn,
        tenant,
        "compliance_control",
        control_id,
        "compliance control",
    )
    .await?;
    require_tenant_row(
        conn,
        tenant,
        "compliance_obligation",
        obligation_id,
        "compliance obligation",
    )
    .await?;
    let sql = format!(
        "INSERT INTO compliance_control_obligation (tenant_id, control_id, obligation_id)
         VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, control_id, obligation_id) DO UPDATE SET updated_at = now()
         RETURNING {LINK_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(control_id)
        .bind(obligation_id)
        .fetch_one(&mut *conn)
        .await?)
}

/// List control ↔ obligation links, optionally filtered by either side.
pub async fn list_control_obligation_links_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    control_id: Option<Uuid>,
    obligation_id: Option<Uuid>,
) -> Result<Vec<ControlObligationLinkRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {LINK_COLUMNS} FROM compliance_control_obligation
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR control_id = $2)
            AND ($3::uuid IS NULL OR obligation_id = $3)
          ORDER BY created_at ASC, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(control_id)
        .bind(obligation_id)
        .fetch_all(&mut *conn)
        .await?)
}

// ── compliance_assessment + compliance_control_test ─────────────────────────────────────

/// One assessment as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct AssessmentRecord {
    /// Row id.
    pub id: Uuid,
    /// Optional programme scope.
    pub programme_id: Option<Uuid>,
    /// Optional project scope.
    pub project_id: Option<Uuid>,
    /// Period start.
    pub period_start: NaiveDate,
    /// Period end.
    pub period_end: NaiveDate,
    /// Criteria.
    pub criteria: String,
    /// in_progress | complete | closed.
    pub status: String,
    /// The assessor.
    pub assessor_user_id: Uuid,
    /// When started.
    pub started_at: DateTime<Utc>,
    /// When completed.
    pub completed_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

const ASSESSMENT_COLUMNS: &str = "id, programme_id, project_id, period_start, period_end, \
    criteria, status, assessor_user_id, started_at, completed_at, version, created_at, updated_at";

/// An assessment to start.
#[derive(Clone, Debug)]
pub struct NewAssessment {
    /// Optional programme scope.
    pub programme_id: Option<Uuid>,
    /// Optional project scope.
    pub project_id: Option<Uuid>,
    /// Period start.
    pub period_start: Option<NaiveDate>,
    /// Period end.
    pub period_end: Option<NaiveDate>,
    /// Criteria.
    pub criteria: Option<String>,
    /// The assessor.
    pub assessor_user_id: Uuid,
}

/// One control test as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ControlTestRecord {
    /// Row id.
    pub id: Uuid,
    /// The assessment.
    pub assessment_id: Uuid,
    /// The control.
    pub control_id: Uuid,
    /// pass | fail | partial | not_tested | not_applicable | unmeasured.
    pub result: String,
    /// Evidence reference.
    pub evidence_ref: String,
    /// Evidence notes.
    pub evidence_notes: String,
    /// Who tested.
    pub tested_by: Uuid,
    /// When tested.
    pub tested_at: DateTime<Utc>,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

const TEST_COLUMNS: &str = "id, assessment_id, control_id, result, evidence_ref, evidence_notes, \
    tested_by, tested_at, version, created_at, updated_at";

/// A control test to record.
#[derive(Clone, Debug)]
pub struct NewControlTest {
    /// The assessment.
    pub assessment_id: Uuid,
    /// The control.
    pub control_id: Uuid,
    /// The result.
    pub result: Option<String>,
    /// Evidence reference.
    pub evidence_ref: String,
    /// Evidence notes.
    pub evidence_notes: String,
    /// Who tested.
    pub tested_by: Uuid,
}

/// Start an assessment.
pub async fn start_assessment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewAssessment,
) -> Result<AssessmentRecord, ComplianceStoreError> {
    if new.programme_id.is_none() && new.project_id.is_none() {
        return Err(ComplianceRule::AssessmentIncomplete { missing: "scope" }.into());
    }
    let period_start = new
        .period_start
        .ok_or(ComplianceRule::AssessmentIncomplete {
            missing: "period_start",
        })?;
    let period_end = new.period_end.ok_or(ComplianceRule::AssessmentIncomplete {
        missing: "period_end",
    })?;
    if period_end < period_start {
        return Err(ComplianceRule::AssessmentPeriodInvalid.into());
    }
    let criteria = trimmed(&new.criteria);
    if criteria.is_empty() {
        return Err(ComplianceRule::AssessmentIncomplete {
            missing: "criteria",
        }
        .into());
    }
    if let Some(programme_id) = new.programme_id {
        require_tenant_row(conn, tenant, "programme", programme_id, "programme").await?;
    }
    if let Some(project_id) = new.project_id {
        require_tenant_row(conn, tenant, "project", project_id, "project").await?;
    }
    require_member(conn, tenant, new.assessor_user_id, "assessor").await?;
    let sql = format!(
        "INSERT INTO compliance_assessment
            (tenant_id, programme_id, project_id, period_start, period_end, criteria,
             assessor_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {ASSESSMENT_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.programme_id)
        .bind(new.project_id)
        .bind(period_start)
        .bind(period_end)
        .bind(criteria)
        .bind(new.assessor_user_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(ComplianceStoreError::Database)
}

/// Read one assessment.
pub async fn get_assessment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<AssessmentRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {ASSESSMENT_COLUMNS} FROM compliance_assessment WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List assessments, optionally filtered.
pub async fn list_assessments_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<AssessmentRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {ASSESSMENT_COLUMNS} FROM compliance_assessment
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::uuid IS NULL OR project_id = $3)
            AND ($4::uuid IS NULL OR programme_id = $4)
          ORDER BY period_start DESC, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Record (or re-record) one control's test result inside an in-progress assessment.
pub async fn record_control_test_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewControlTest,
) -> Result<ControlTestRecord, ComplianceStoreError> {
    let result = new.result.as_deref().map(str::trim).unwrap_or("");
    if result.is_empty() {
        return Err(ComplianceRule::TestIncomplete { missing: "result" }.into());
    }
    if result == "fail"
        && new.evidence_ref.trim().is_empty()
        && new.evidence_notes.trim().is_empty()
    {
        return Err(ComplianceRule::TestEvidenceRequired.into());
    }
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM compliance_assessment WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(new.assessment_id)
    .fetch_optional(&mut *conn)
    .await?;
    let status = status.ok_or(ComplianceStoreError::NotFound("compliance assessment"))?;
    if status != "in_progress" {
        return Err(ComplianceRule::AssessmentNotInProgress.into());
    }
    require_tenant_row(
        conn,
        tenant,
        "compliance_control",
        new.control_id,
        "compliance control",
    )
    .await?;
    require_member(conn, tenant, new.tested_by, "tester").await?;
    let sql = format!(
        "INSERT INTO compliance_control_test
            (tenant_id, assessment_id, control_id, result, evidence_ref, evidence_notes,
             tested_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (tenant_id, assessment_id, control_id) DO UPDATE SET
            result = EXCLUDED.result,
            evidence_ref = EXCLUDED.evidence_ref,
            evidence_notes = EXCLUDED.evidence_notes,
            tested_by = EXCLUDED.tested_by,
            tested_at = now(),
            version = compliance_control_test.version + 1,
            updated_at = now()
         RETURNING {TEST_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.assessment_id)
        .bind(new.control_id)
        .bind(result)
        .bind(&new.evidence_ref)
        .bind(&new.evidence_notes)
        .bind(new.tested_by)
        .fetch_one(&mut *conn)
        .await?)
}

/// List the tests recorded for one assessment.
pub async fn list_control_tests_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assessment_id: Uuid,
) -> Result<Vec<ControlTestRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {TEST_COLUMNS} FROM compliance_control_test
          WHERE tenant_id = $1 AND assessment_id = $2
          ORDER BY control_id, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(assessment_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Complete an assessment: requires at least one recorded test and an `in_progress` row.
pub async fn complete_assessment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
) -> Result<AssessmentRecord, ComplianceStoreError> {
    let current = get_assessment_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance assessment"))?;
    if current.version != expected {
        return Err(ComplianceStoreError::Stale("compliance assessment"));
    }
    if current.status != "in_progress" {
        return Err(ComplianceRule::AssessmentNotInProgress.into());
    }
    let tests: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM compliance_control_test
          WHERE tenant_id = $1 AND assessment_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if tests == 0 {
        return Err(ComplianceRule::AssessmentHasNoTests.into());
    }
    let sql = format!(
        "UPDATE compliance_assessment
            SET status = 'complete', completed_at = now(), version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {ASSESSMENT_COLUMNS}"
    );
    let row: Option<AssessmentRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(record) => Ok(record),
        None => {
            stale_or_missing(
                conn,
                tenant,
                "compliance_assessment",
                "compliance assessment",
                id,
            )
            .await
        }
    }
}

// ── compliance_finding ───────────────────────────────────────────────────────────────────

/// One finding as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct FindingRecord {
    /// Row id.
    pub id: Uuid,
    /// The assessment that raised it, if any.
    pub assessment_id: Option<Uuid>,
    /// The control, if any.
    pub control_id: Option<Uuid>,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// low | medium | high | critical.
    pub severity: String,
    /// open | in_remediation | closed.
    pub status: String,
    /// The finding owner.
    pub owner_user_id: Uuid,
    /// Due date.
    pub due_on: NaiveDate,
    /// Root cause.
    pub root_cause: String,
    /// Closure evidence.
    pub closure_evidence: Option<Value>,
    /// Who closed it.
    pub closed_by: Option<Uuid>,
    /// When it closed.
    pub closed_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

const FINDING_COLUMNS: &str = "id, assessment_id, control_id, title, description, severity, \
    status, owner_user_id, due_on, root_cause, closure_evidence, closed_by, closed_at, version, \
    created_at, updated_at";

/// A finding to create.
#[derive(Clone, Debug)]
pub struct NewFinding {
    /// The assessment, if any.
    pub assessment_id: Option<Uuid>,
    /// The control, if any.
    pub control_id: Option<Uuid>,
    /// Title.
    pub title: Option<String>,
    /// Description.
    pub description: String,
    /// Severity.
    pub severity: Option<String>,
    /// Owner.
    pub owner_user_id: Option<Uuid>,
    /// Due date.
    pub due_on: Option<NaiveDate>,
    /// Root cause.
    pub root_cause: Option<String>,
}

/// The fields a finding update may change.
#[derive(Clone, Debug, Default)]
pub struct FindingPatch {
    /// title.
    pub title: Option<String>,
    /// description.
    pub description: Option<String>,
    /// severity.
    pub severity: Option<String>,
    /// status (open | in_remediation only; closed goes through verify_close).
    pub status: Option<String>,
    /// owner_user_id.
    pub owner_user_id: Option<Uuid>,
    /// due_on.
    pub due_on: Option<NaiveDate>,
    /// root_cause.
    pub root_cause: Option<String>,
}

/// Raise a finding.
pub async fn create_finding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewFinding,
) -> Result<FindingRecord, ComplianceStoreError> {
    let title = trimmed(&new.title);
    if title.is_empty() {
        return Err(ComplianceRule::FindingIncomplete { missing: "title" }.into());
    }
    let severity = new.severity.as_deref().map(str::trim).unwrap_or("");
    if severity.is_empty() {
        return Err(ComplianceRule::FindingIncomplete {
            missing: "severity",
        }
        .into());
    }
    let owner = new.owner_user_id.ok_or(ComplianceRule::FindingIncomplete {
        missing: "owner_user_id",
    })?;
    let due_on = new
        .due_on
        .ok_or(ComplianceRule::FindingIncomplete { missing: "due_on" })?;
    let root_cause = trimmed(&new.root_cause);
    if root_cause.is_empty() {
        return Err(ComplianceRule::FindingIncomplete {
            missing: "root_cause",
        }
        .into());
    }
    require_member(conn, tenant, owner, "owner").await?;
    if let Some(assessment_id) = new.assessment_id {
        require_tenant_row(
            conn,
            tenant,
            "compliance_assessment",
            assessment_id,
            "compliance assessment",
        )
        .await?;
    }
    if let Some(control_id) = new.control_id {
        require_tenant_row(
            conn,
            tenant,
            "compliance_control",
            control_id,
            "compliance control",
        )
        .await?;
    }
    let sql = format!(
        "INSERT INTO compliance_finding
            (tenant_id, assessment_id, control_id, title, description, severity, owner_user_id,
             due_on, root_cause)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {FINDING_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.assessment_id)
        .bind(new.control_id)
        .bind(title)
        .bind(&new.description)
        .bind(severity)
        .bind(owner)
        .bind(due_on)
        .bind(root_cause)
        .fetch_one(&mut *conn)
        .await
        .map_err(ComplianceStoreError::Database)
}

/// Read one finding.
pub async fn get_finding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<FindingRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {FINDING_COLUMNS} FROM compliance_finding WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List findings, optionally filtered.
pub async fn list_findings_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    severity: Option<&str>,
    assessment_id: Option<Uuid>,
) -> Result<Vec<FindingRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {FINDING_COLUMNS} FROM compliance_finding
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::text IS NULL OR severity = $3)
            AND ($4::uuid IS NULL OR assessment_id = $4)
          ORDER BY due_on ASC, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(severity)
        .bind(assessment_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Update a finding under `If-Match`; closure is never through this path.
pub async fn update_finding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    patch: &FindingPatch,
) -> Result<FindingRecord, ComplianceStoreError> {
    if patch.status.as_deref() == Some("closed") {
        return Err(ComplianceRule::FindingCloseRequiresVerify.into());
    }
    let current = get_finding_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance finding"))?;
    if current.status == "closed" {
        return Err(ComplianceRule::FindingAlreadyClosed.into());
    }
    if current.version != expected {
        return Err(ComplianceStoreError::Stale("compliance finding"));
    }
    if let Some(owner) = patch.owner_user_id {
        require_member(conn, tenant, owner, "owner").await?;
    }
    let sql = format!(
        "UPDATE compliance_finding SET
            title = COALESCE($4, title),
            description = COALESCE($5, description),
            severity = COALESCE($6, severity),
            status = COALESCE($7, status),
            owner_user_id = COALESCE($8, owner_user_id),
            due_on = COALESCE($9, due_on),
            root_cause = COALESCE($10, root_cause),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {FINDING_COLUMNS}"
    );
    let row: Option<FindingRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(patch.title.as_deref())
        .bind(patch.description.as_deref())
        .bind(patch.severity.as_deref())
        .bind(patch.status.as_deref())
        .bind(patch.owner_user_id)
        .bind(patch.due_on)
        .bind(patch.root_cause.as_deref())
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(record) => Ok(record),
        None => {
            stale_or_missing(conn, tenant, "compliance_finding", "compliance finding", id).await
        }
    }
}

/// Verify and close a finding: evidence, a distinct verifier, and a linked CAPA work package.
pub async fn verify_close_finding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    evidence: &Value,
    closed_by: Uuid,
) -> Result<FindingRecord, ComplianceStoreError> {
    let current = get_finding_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance finding"))?;
    if current.status == "closed" {
        return Err(ComplianceRule::FindingAlreadyClosed.into());
    }
    if current.version != expected {
        return Err(ComplianceStoreError::Stale("compliance finding"));
    }
    if closed_by == current.owner_user_id {
        return Err(ComplianceRule::VerifierIsOwner.into());
    }
    if !evidence_present(evidence) {
        return Err(ComplianceRule::ClosureEvidenceRequired.into());
    }
    let has_capa: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM compliance_capa_action
             WHERE tenant_id = $1 AND finding_id = $2
               AND (work_package_id IS NOT NULL OR card_id IS NOT NULL)
        )",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if !has_capa {
        return Err(ComplianceRule::CapaWorkPackageRequired.into());
    }
    let sql = format!(
        "UPDATE compliance_finding
            SET status = 'closed', closure_evidence = $4, closed_by = $5, closed_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {FINDING_COLUMNS}"
    );
    let row: Option<FindingRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(evidence)
        .bind(closed_by)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(record) => Ok(record),
        None => {
            stale_or_missing(conn, tenant, "compliance_finding", "compliance finding", id).await
        }
    }
}

// ── compliance_capa_action ───────────────────────────────────────────────────────────────

/// One CAPA action as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CapaActionRecord {
    /// Row id.
    pub id: Uuid,
    /// The finding.
    pub finding_id: Uuid,
    /// Description.
    pub description: String,
    /// Owner.
    pub owner_user_id: Uuid,
    /// Due date.
    pub due_on: NaiveDate,
    /// open | in_progress | done | verified.
    pub status: String,
    /// Linked WBS work package.
    pub work_package_id: Option<Uuid>,
    /// Linked card.
    pub card_id: Option<Uuid>,
    /// Evidence.
    pub evidence: Option<Value>,
    /// Who verified.
    pub verified_by: Option<Uuid>,
    /// When verified.
    pub verified_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

const CAPA_COLUMNS: &str = "id, finding_id, description, owner_user_id, due_on, status, \
    work_package_id, card_id, evidence, verified_by, verified_at, version, created_at, updated_at";

/// A CAPA action to create.
#[derive(Clone, Debug)]
pub struct NewCapaAction {
    /// The finding.
    pub finding_id: Option<Uuid>,
    /// Description.
    pub description: Option<String>,
    /// Owner.
    pub owner_user_id: Option<Uuid>,
    /// Due date.
    pub due_on: Option<NaiveDate>,
    /// Linked WBS work package.
    pub work_package_id: Option<Uuid>,
    /// Linked card.
    pub card_id: Option<Uuid>,
    /// Evidence.
    pub evidence: Option<Value>,
}

/// The fields a CAPA update may change.
#[derive(Clone, Debug, Default)]
pub struct CapaPatch {
    /// description.
    pub description: Option<String>,
    /// owner_user_id.
    pub owner_user_id: Option<Uuid>,
    /// due_on.
    pub due_on: Option<NaiveDate>,
    /// status.
    pub status: Option<String>,
    /// work_package_id.
    pub work_package_id: Option<Uuid>,
    /// card_id.
    pub card_id: Option<Uuid>,
    /// evidence.
    pub evidence: Option<Value>,
}

/// Create a CAPA action linked to a finding and optionally a card/WBS work package.
pub async fn create_capa_action_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewCapaAction,
) -> Result<CapaActionRecord, ComplianceStoreError> {
    let finding_id = new.finding_id.ok_or(ComplianceRule::CapaIncomplete {
        missing: "finding_id",
    })?;
    let description = trimmed(&new.description);
    if description.is_empty() {
        return Err(ComplianceRule::CapaIncomplete {
            missing: "description",
        }
        .into());
    }
    let owner = new.owner_user_id.ok_or(ComplianceRule::CapaIncomplete {
        missing: "owner_user_id",
    })?;
    let due_on = new
        .due_on
        .ok_or(ComplianceRule::CapaIncomplete { missing: "due_on" })?;
    require_tenant_row(
        conn,
        tenant,
        "compliance_finding",
        finding_id,
        "compliance finding",
    )
    .await?;
    require_member(conn, tenant, owner, "owner").await?;
    if let Some(work_package_id) = new.work_package_id {
        require_tenant_row(conn, tenant, "wbs_node", work_package_id, "work package").await?;
    }
    if let Some(card_id) = new.card_id {
        require_tenant_row(conn, tenant, "card", card_id, "card").await?;
    }
    let sql = format!(
        "INSERT INTO compliance_capa_action
            (tenant_id, finding_id, description, owner_user_id, due_on, work_package_id, card_id,
             evidence)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {CAPA_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(finding_id)
        .bind(description)
        .bind(owner)
        .bind(due_on)
        .bind(new.work_package_id)
        .bind(new.card_id)
        .bind(&new.evidence)
        .fetch_one(&mut *conn)
        .await
        .map_err(ComplianceStoreError::Database)
}

/// Read one CAPA action.
pub async fn get_capa_action_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<CapaActionRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {CAPA_COLUMNS} FROM compliance_capa_action WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List CAPA actions, optionally filtered.
pub async fn list_capa_actions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    finding_id: Option<Uuid>,
    status: Option<&str>,
) -> Result<Vec<CapaActionRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {CAPA_COLUMNS} FROM compliance_capa_action
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR finding_id = $2)
            AND ($3::text IS NULL OR status = $3)
          ORDER BY due_on ASC, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(finding_id)
        .bind(status)
        .fetch_all(&mut *conn)
        .await?)
}

/// Update a CAPA action under `If-Match`; marking it `verified` records the verifier and time.
pub async fn update_capa_action_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    actor_id: Uuid,
    patch: &CapaPatch,
) -> Result<CapaActionRecord, ComplianceStoreError> {
    if let Some(owner) = patch.owner_user_id {
        require_member(conn, tenant, owner, "owner").await?;
    }
    if let Some(work_package_id) = patch.work_package_id {
        require_tenant_row(conn, tenant, "wbs_node", work_package_id, "work package").await?;
    }
    if let Some(card_id) = patch.card_id {
        require_tenant_row(conn, tenant, "card", card_id, "card").await?;
    }
    let verifying = patch.status.as_deref() == Some("verified");
    if verifying {
        let current = get_capa_action_tx(&mut *conn, tenant, id)
            .await?
            .ok_or(ComplianceStoreError::NotFound("CAPA action"))?;
        if current.version != expected {
            return Err(ComplianceStoreError::Stale("CAPA action"));
        }
        let evidence = patch
            .evidence
            .as_ref()
            .or(current.evidence.as_ref())
            .unwrap_or(&Value::Null);
        if !evidence_present(evidence) {
            return Err(ComplianceRule::CapaVerificationEvidenceRequired.into());
        }
        let capa_owner = patch.owner_user_id.unwrap_or(current.owner_user_id);
        let finding = get_finding_tx(&mut *conn, tenant, current.finding_id)
            .await?
            .ok_or(ComplianceStoreError::NotFound("compliance finding"))?;
        if actor_id == capa_owner || actor_id == finding.owner_user_id {
            return Err(ComplianceRule::CapaVerifierNotDistinct.into());
        }
    }
    let verifier = verifying.then_some(actor_id);
    let sql = format!(
        "UPDATE compliance_capa_action SET
            description = COALESCE($4, description),
            owner_user_id = COALESCE($5, owner_user_id),
            due_on = COALESCE($6, due_on),
            status = COALESCE($7, status),
            work_package_id = COALESCE($8, work_package_id),
            card_id = COALESCE($9, card_id),
            evidence = COALESCE($10, evidence),
            verified_by = COALESCE($11, verified_by),
            verified_at = CASE WHEN $11::uuid IS NOT NULL THEN now() ELSE verified_at END,
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {CAPA_COLUMNS}"
    );
    let row: Option<CapaActionRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(patch.description.as_deref())
        .bind(patch.owner_user_id)
        .bind(patch.due_on)
        .bind(patch.status.as_deref())
        .bind(patch.work_package_id)
        .bind(patch.card_id)
        .bind(&patch.evidence)
        .bind(verifier)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(record) => Ok(record),
        None => stale_or_missing(conn, tenant, "compliance_capa_action", "CAPA action", id).await,
    }
}

// ── compliance_exception ─────────────────────────────────────────────────────────────────

/// One exception with its computed status (`open | active | expiring | expired | closed`).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ExceptionRecord {
    /// Row id.
    pub id: Uuid,
    /// The project scope, if any.
    pub project_id: Option<Uuid>,
    /// The control, if any.
    pub control_id: Option<Uuid>,
    /// The obligation, if any.
    pub obligation_id: Option<Uuid>,
    /// The accepting owner.
    pub accepting_owner_user_id: Uuid,
    /// Who requested.
    pub requested_by: Uuid,
    /// Reason.
    pub reason: String,
    /// Compensating control.
    pub compensating_control: String,
    /// Risk level.
    pub risk_level: String,
    /// Expiry date.
    pub expires_on: NaiveDate,
    /// Computed status.
    pub status: String,
    /// The approval row.
    pub approval_id: Option<Uuid>,
    /// The approval's status.
    pub approval_status: Option<String>,
    /// Closure evidence.
    pub closure_evidence: Option<Value>,
    /// Who closed.
    pub closed_by: Option<Uuid>,
    /// When closed.
    pub closed_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

const EXCEPTION_SELECT: &str = "e.id, e.project_id, e.control_id, e.obligation_id, \
    e.accepting_owner_user_id, e.requested_by, e.reason, e.compensating_control, e.risk_level, \
    e.expires_on, e.approval_id, \
    CASE \
      WHEN e.status = 'closed' THEN 'closed' \
      WHEN a.status IN ('rejected', 'voided') THEN 'rejected' \
      WHEN a.status IS DISTINCT FROM 'approved' THEN 'open' \
      WHEN e.risk_level IN ('high', 'critical') \
       AND a.gate NOT IN ('architecture_board', 'design_board', 'board') THEN 'open' \
      WHEN e.expires_on < CURRENT_DATE THEN 'expired' \
      WHEN e.expires_on <= CURRENT_DATE + 30 THEN 'expiring' \
      ELSE 'active' \
    END AS status, \
    a.status AS approval_status, e.closure_evidence, e.closed_by, e.closed_at, e.version, \
    e.created_at, e.updated_at";

/// An exception to request.
#[derive(Clone, Debug)]
pub struct NewException {
    /// The project scope, if any.
    pub project_id: Option<Uuid>,
    /// The control, if any.
    pub control_id: Option<Uuid>,
    /// The obligation, if any.
    pub obligation_id: Option<Uuid>,
    /// The accepting owner.
    pub accepting_owner_user_id: Option<Uuid>,
    /// Reason.
    pub reason: Option<String>,
    /// Compensating control.
    pub compensating_control: Option<String>,
    /// Risk level.
    pub risk_level: Option<String>,
    /// Expiry date.
    pub expires_on: Option<NaiveDate>,
}

async fn get_exception_raw(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ExceptionRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {EXCEPTION_SELECT}
           FROM compliance_exception e
           LEFT JOIN approval a ON a.tenant_id = e.tenant_id AND a.id = e.approval_id
          WHERE e.tenant_id = $1 AND e.id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Read one exception with its computed status.
pub async fn get_exception_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ExceptionRecord>, ComplianceStoreError> {
    get_exception_raw(&mut *conn, tenant, id).await
}

/// List exceptions, optionally filtered by computed status, control or obligation.
pub async fn list_exceptions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    control_id: Option<Uuid>,
    obligation_id: Option<Uuid>,
) -> Result<Vec<ExceptionRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT * FROM (
            SELECT {EXCEPTION_SELECT}
              FROM compliance_exception e
              LEFT JOIN approval a ON a.tenant_id = e.tenant_id AND a.id = e.approval_id
             WHERE e.tenant_id = $1
               AND ($3::uuid IS NULL OR e.control_id = $3)
               AND ($4::uuid IS NULL OR e.obligation_id = $4)
         ) t
         WHERE ($2::text IS NULL OR t.status = $2)
         ORDER BY t.expires_on ASC, t.id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(control_id)
        .bind(obligation_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Resolve the project scope an exception carries: an explicit project, else the linked
/// obligation's project, else the one project its control maps to. A named project is validated
/// to belong to the tenant.
pub async fn resolve_exception_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    control_id: Option<Uuid>,
    obligation_id: Option<Uuid>,
) -> Result<Option<Uuid>, ComplianceStoreError> {
    let mut project_id = project_id;
    if let Some(project_id) = project_id {
        require_tenant_row(conn, tenant, "project", project_id, "project").await?;
    }
    if project_id.is_none()
        && let Some(obligation_id) = obligation_id
    {
        let row: Option<Option<Uuid>> = sqlx::query_scalar(
            "SELECT project_id FROM compliance_obligation WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(obligation_id)
        .fetch_optional(&mut *conn)
        .await?;
        project_id = row.flatten();
    }
    if project_id.is_none()
        && let Some(control_id) = control_id
    {
        let projects: Vec<Uuid> = sqlx::query_scalar(
            "SELECT DISTINCT o.project_id FROM compliance_control_obligation l \
               JOIN compliance_obligation o \
                 ON o.tenant_id = l.tenant_id AND o.id = l.obligation_id \
              WHERE l.tenant_id = $1 AND l.control_id = $2 AND o.project_id IS NOT NULL",
        )
        .bind(tenant.as_uuid())
        .bind(control_id)
        .fetch_all(&mut *conn)
        .await?;
        if let [only] = projects.as_slice() {
            project_id = Some(*only);
        }
    }
    Ok(project_id)
}

/// True when two projects of the tenant belong to the same non-null programme.
pub async fn projects_share_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    left: Uuid,
    right: Uuid,
) -> Result<bool, ComplianceStoreError> {
    let shared: bool = sqlx::query_scalar(
        "SELECT EXISTS ( \
            SELECT 1 \
              FROM project l \
              JOIN project r ON r.tenant_id = l.tenant_id \
             WHERE l.tenant_id = $1 AND l.id = $2 AND r.id = $3 \
               AND l.programme_id IS NOT NULL AND l.programme_id = r.programme_id \
         )",
    )
    .bind(tenant.as_uuid())
    .bind(left)
    .bind(right)
    .fetch_one(&mut *conn)
    .await?;
    Ok(shared)
}

/// The project ids belonging to one programme, for dashboard scope filtering.
pub async fn list_programme_project_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<Uuid>, ComplianceStoreError> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM project WHERE tenant_id = $1 AND programme_id = $2 ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await?)
}

/// Insert an exception row in the `open` state; the caller opens its approval row in the same
/// transaction.
pub async fn create_exception_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    requester: Uuid,
    new: &NewException,
) -> Result<ExceptionRecord, ComplianceStoreError> {
    let accepting_owner =
        new.accepting_owner_user_id
            .ok_or(ComplianceRule::ExceptionIncomplete {
                missing: "accepting_owner_user_id",
            })?;
    let reason = trimmed(&new.reason);
    if reason.is_empty() {
        return Err(ComplianceRule::ExceptionIncomplete { missing: "reason" }.into());
    }
    let compensating = trimmed(&new.compensating_control);
    if compensating.is_empty() {
        return Err(ComplianceRule::ExceptionIncomplete {
            missing: "compensating_control",
        }
        .into());
    }
    let risk_level = new.risk_level.as_deref().map(str::trim).unwrap_or("");
    if risk_level.is_empty() {
        return Err(ComplianceRule::ExceptionIncomplete {
            missing: "risk_level",
        }
        .into());
    }
    let expires_on = new.expires_on.ok_or(ComplianceRule::ExceptionIncomplete {
        missing: "expires_on",
    })?;
    if expires_on <= Utc::now().date_naive() {
        return Err(ComplianceRule::ExpiryNotFuture.into());
    }
    require_member(conn, tenant, accepting_owner, "accepting owner").await?;
    require_member(conn, tenant, requester, "requester").await?;
    if let Some(control_id) = new.control_id {
        require_tenant_row(
            conn,
            tenant,
            "compliance_control",
            control_id,
            "compliance control",
        )
        .await?;
    }
    if let Some(obligation_id) = new.obligation_id {
        require_tenant_row(
            conn,
            tenant,
            "compliance_obligation",
            obligation_id,
            "compliance obligation",
        )
        .await?;
    }
    // The exception's project scope drives its approval row's `project_id`, so a project-scoped
    // dashboard never mixes its pending gate into another project's view. An explicit project
    // wins; otherwise the linked obligation's project, or the one project its control maps to.
    let project_id = resolve_exception_project_tx(
        &mut *conn,
        tenant,
        new.project_id,
        new.control_id,
        new.obligation_id,
    )
    .await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO compliance_exception
            (tenant_id, project_id, control_id, obligation_id, accepting_owner_user_id,
             requested_by, reason, compensating_control, risk_level, expires_on, status)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'open')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(new.control_id)
    .bind(new.obligation_id)
    .bind(accepting_owner)
    .bind(requester)
    .bind(reason)
    .bind(compensating)
    .bind(risk_level)
    .bind(expires_on)
    .fetch_one(&mut *conn)
    .await?;
    get_exception_raw(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance exception"))
}

/// Attach the approval row opened for the exception.
pub async fn set_exception_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    approval_id: Uuid,
) -> Result<ExceptionRecord, ComplianceStoreError> {
    sqlx::query(
        "UPDATE compliance_exception
            SET approval_id = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(approval_id)
    .execute(&mut *conn)
    .await?;
    get_exception_raw(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance exception"))
}

/// Renew an exception with a new future expiry and its fresh approval row. The exception stays
/// pending (`open`) until that approval is decided; a renewal never reuses the old approval.
pub async fn renew_exception_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    expires_on: NaiveDate,
    approval_id: Uuid,
) -> Result<ExceptionRecord, ComplianceStoreError> {
    let current = get_exception_raw(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance exception"))?;
    if matches!(current.status.as_str(), "closed" | "rejected") {
        return Err(ComplianceRule::ExceptionAlreadyClosed.into());
    }
    if current.version != expected {
        return Err(ComplianceStoreError::Stale("compliance exception"));
    }
    if expires_on <= Utc::now().date_naive() {
        return Err(ComplianceRule::ExpiryNotFuture.into());
    }
    let updated = sqlx::query(
        "UPDATE compliance_exception
            SET expires_on = $4,
                approval_id = $5,
                status = 'open',
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(expected)
    .bind(expires_on)
    .bind(approval_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if updated == 0 {
        return stale_or_missing(
            conn,
            tenant,
            "compliance_exception",
            "compliance exception",
            id,
        )
        .await;
    }
    get_exception_raw(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance exception"))
}

/// Close an exception with evidence by a distinct actor.
pub async fn close_exception_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    actor_id: Uuid,
    evidence: &Value,
) -> Result<ExceptionRecord, ComplianceStoreError> {
    let current = get_exception_raw(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance exception"))?;
    if matches!(current.status.as_str(), "closed" | "rejected") {
        return Err(ComplianceRule::ExceptionAlreadyClosed.into());
    }
    if current.version != expected {
        return Err(ComplianceStoreError::Stale("compliance exception"));
    }
    if actor_id == current.accepting_owner_user_id || actor_id == current.requested_by {
        return Err(ComplianceRule::ExceptionClosureSeparation.into());
    }
    if !evidence_present(evidence) {
        return Err(ComplianceRule::ExceptionClosureEvidenceRequired.into());
    }
    let updated = sqlx::query(
        "UPDATE compliance_exception
            SET status = 'closed', closure_evidence = $4, closed_by = $5, closed_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(expected)
    .bind(evidence)
    .bind(actor_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if updated == 0 {
        return stale_or_missing(
            conn,
            tenant,
            "compliance_exception",
            "compliance exception",
            id,
        )
        .await;
    }
    get_exception_raw(&mut *conn, tenant, id)
        .await?
        .ok_or(ComplianceStoreError::NotFound("compliance exception"))
}

// ── governance policy review metadata over the existing policy tables ─────────────────────

/// One policy row as `governance.policies_list` returns it.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PolicyRecord {
    /// approval_policy | decision_policy | meeting_type.
    pub kind: String,
    /// The policy's stable key within its kind.
    pub key: String,
    /// The display name.
    pub name: String,
    /// Its current status (approval_policy: approval; decision_policy: action; meeting_type:
    /// status).
    pub status: String,
    /// The If-Match version.
    pub version: i64,
    /// Review metadata (`review_at`, `owner`, `note`).
    pub meta: Value,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
}

/// List the tenant's policy rows from the existing policy tables, latest meeting_type per key.
pub async fn list_policies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: Option<&str>,
) -> Result<Vec<PolicyRecord>, ComplianceStoreError> {
    let mut rows: Vec<PolicyRecord> = Vec::new();
    if kind.is_none_or(|kind| kind == "approval_policy") {
        let sql = "SELECT 'approval_policy'::text AS kind, action AS key, action AS name, \
                          approval AS status, version, meta, updated_at \
                     FROM approval_policy WHERE tenant_id = $1";
        rows.extend(
            sqlx::query_as::<_, PolicyRecord>(sql)
                .bind(tenant.as_uuid())
                .fetch_all(&mut *conn)
                .await?,
        );
    }
    if kind.is_none_or(|kind| kind == "decision_policy") {
        let sql = "SELECT 'decision_policy'::text AS kind, id::text AS key, \
                          CASE WHEN gate IS NULL OR btrim(gate) = '' \
                               THEN kind ELSE kind || ' (' || gate || ')' END AS name, \
                          action AS status, version, meta, updated_at \
                     FROM decision_policy WHERE tenant_id = $1";
        rows.extend(
            sqlx::query_as::<_, PolicyRecord>(sql)
                .bind(tenant.as_uuid())
                .fetch_all(&mut *conn)
                .await?,
        );
    }
    if kind.is_none_or(|kind| kind == "meeting_type") {
        let sql = "SELECT DISTINCT ON (key) 'meeting_type'::text AS kind, key, name, status, version, \
                          meta, updated_at \
                     FROM meeting_type WHERE tenant_id = $1 \
                    ORDER BY key, version DESC";
        rows.extend(
            sqlx::query_as::<_, PolicyRecord>(sql)
                .bind(tenant.as_uuid())
                .fetch_all(&mut *conn)
                .await?,
        );
    }
    rows.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.key.cmp(&right.key))
    });
    Ok(rows)
}

/// Set a policy row's review metadata under `If-Match`, advancing its version.
#[allow(clippy::too_many_arguments)]
pub async fn set_policy_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    key: &str,
    review_at: NaiveDate,
    owner: Option<&str>,
    note: Option<&str>,
    expected: i64,
) -> Result<PolicyRecord, ComplianceStoreError> {
    let mut meta = serde_json::Map::new();
    meta.insert("review_at".to_owned(), Value::String(review_at.to_string()));
    if let Some(owner) = owner.map(str::trim).filter(|value| !value.is_empty()) {
        meta.insert("owner".to_owned(), Value::String(owner.to_owned()));
    }
    if let Some(note) = note.map(str::trim).filter(|value| !value.is_empty()) {
        meta.insert("note".to_owned(), Value::String(note.to_owned()));
    }
    let patch = Value::Object(meta);
    match kind {
        "approval_policy" => {
            // `updated_at` is when the policy itself was set, which a decision under it records.
            let sql = "UPDATE approval_policy \
                          SET meta = meta || $4::jsonb, version = version + 1 \
                        WHERE tenant_id = $1 AND action = $2 AND version = $3 \
                        RETURNING 'approval_policy'::text AS kind, action AS key, action AS name, \
                                  approval AS status, version, meta, updated_at";
            let row: Option<PolicyRecord> = sqlx::query_as::<_, PolicyRecord>(sql)
                .bind(tenant.as_uuid())
                .bind(key)
                .bind(expected)
                .bind(&patch)
                .fetch_optional(&mut *conn)
                .await?;
            match row {
                Some(record) => Ok(record),
                None => {
                    let exists: Option<i64> = sqlx::query_scalar(
                        "SELECT version FROM approval_policy WHERE tenant_id = $1 AND action = $2",
                    )
                    .bind(tenant.as_uuid())
                    .bind(key)
                    .fetch_optional(&mut *conn)
                    .await?;
                    if exists.is_some() {
                        Err(ComplianceStoreError::Stale("approval policy"))
                    } else {
                        Err(ComplianceStoreError::NotFound("approval policy"))
                    }
                }
            }
        }
        "decision_policy" => {
            let id = Uuid::parse_str(key).map_err(|_| ComplianceStoreError::Conflict {
                what: "decision policy",
                why: "the key must be the policy row id".to_owned(),
            })?;
            let sql = "UPDATE decision_policy \
                          SET meta = meta || $4::jsonb, version = version + 1, \
                              updated_at = now() \
                        WHERE tenant_id = $1 AND id = $2 AND version = $3 \
                        RETURNING 'decision_policy'::text AS kind, id::text AS key, \
                                  CASE WHEN gate IS NULL OR btrim(gate) = '' \
                                       THEN kind ELSE kind || ' (' || gate || ')' END AS name, \
                                  action AS status, version, meta, updated_at";
            let row: Option<PolicyRecord> = sqlx::query_as::<_, PolicyRecord>(sql)
                .bind(tenant.as_uuid())
                .bind(id)
                .bind(expected)
                .bind(&patch)
                .fetch_optional(&mut *conn)
                .await?;
            match row {
                Some(record) => Ok(record),
                None => {
                    let exists: Option<i64> = sqlx::query_scalar(
                        "SELECT version FROM decision_policy WHERE tenant_id = $1 AND id = $2",
                    )
                    .bind(tenant.as_uuid())
                    .bind(id)
                    .fetch_optional(&mut *conn)
                    .await?;
                    if exists.is_some() {
                        Err(ComplianceStoreError::Stale("decision policy"))
                    } else {
                        Err(ComplianceStoreError::NotFound("decision policy"))
                    }
                }
            }
        }
        "meeting_type" => {
            let sql = "WITH target AS ( \
                          SELECT id FROM meeting_type \
                           WHERE tenant_id = $1 AND key = $2 \
                           ORDER BY version DESC LIMIT 1 \
                        ) \
                        UPDATE meeting_type m \
                           SET meta = m.meta || $4::jsonb, version = m.version + 1, \
                               updated_at = now() \
                          FROM target t \
                         WHERE m.tenant_id = $1 AND m.id = t.id AND m.version = $3 \
                        RETURNING 'meeting_type'::text AS kind, m.key AS key, m.name AS name, \
                                  m.status AS status, m.version AS version, m.meta AS meta, \
                                  m.updated_at AS updated_at";
            let row: Option<PolicyRecord> = sqlx::query_as::<_, PolicyRecord>(sql)
                .bind(tenant.as_uuid())
                .bind(key)
                .bind(expected)
                .bind(&patch)
                .fetch_optional(&mut *conn)
                .await?;
            match row {
                Some(record) => Ok(record),
                None => {
                    let exists: Option<i64> = sqlx::query_scalar(
                        "SELECT version FROM meeting_type \
                          WHERE tenant_id = $1 AND key = $2 \
                          ORDER BY version DESC LIMIT 1",
                    )
                    .bind(tenant.as_uuid())
                    .bind(key)
                    .fetch_optional(&mut *conn)
                    .await?;
                    if exists.is_some() {
                        Err(ComplianceStoreError::Stale("meeting type"))
                    } else {
                        Err(ComplianceStoreError::NotFound("meeting type"))
                    }
                }
            }
        }
        other => Err(ComplianceStoreError::Conflict {
            what: "policy",
            why: format!(
                "the kind must be approval_policy, decision_policy or meeting_type, not {other:?}"
            ),
        }),
    }
}

// ── dashboard and snapshot reads (#2983 slice B2) ────────────────────────────────────────

/// List obligations for a dashboard scope: one project, a programme with its projects
/// (rolled up), or the whole tenant when both ids are absent.
pub async fn list_obligations_for_scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<ObligationRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {OBLIGATION_COLUMNS} FROM compliance_obligation
          WHERE tenant_id = $1
            AND (
                ($2::uuid IS NULL AND $3::uuid IS NULL)
                OR ($2::uuid IS NOT NULL AND project_id = $2)
                OR ($2::uuid IS NULL AND $3::uuid IS NOT NULL AND (
                    programme_id = $3
                    OR project_id IN (
                        SELECT id FROM project
                         WHERE tenant_id = $1 AND programme_id = $3
                    )
                ))
            )
          ORDER BY review_at ASC, framework, clause, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// List assessments for a dashboard scope: one project, a programme with its projects, or the
/// whole tenant.
pub async fn list_assessments_for_scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<AssessmentRecord>, ComplianceStoreError> {
    let sql = format!(
        "SELECT {ASSESSMENT_COLUMNS} FROM compliance_assessment
          WHERE tenant_id = $1
            AND (
                ($2::uuid IS NULL AND $3::uuid IS NULL)
                OR ($2::uuid IS NOT NULL AND project_id = $2)
                OR ($2::uuid IS NULL AND $3::uuid IS NOT NULL AND (
                    programme_id = $3
                    OR project_id IN (
                        SELECT id FROM project
                         WHERE tenant_id = $1 AND programme_id = $3
                    )
                ))
            )
          ORDER BY period_start DESC, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// List the control tests recorded in the named assessments.
pub async fn list_control_tests_for_assessments_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assessment_ids: &[Uuid],
) -> Result<Vec<ControlTestRecord>, ComplianceStoreError> {
    if assessment_ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {TEST_COLUMNS} FROM compliance_control_test
          WHERE tenant_id = $1 AND assessment_id = ANY($2::uuid[])
          ORDER BY assessment_id, control_id, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(assessment_ids.to_vec())
        .fetch_all(&mut *conn)
        .await?)
}

/// One architecture waiver in scope, with its computed status.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct WaiverScopeRecord {
    /// Row id.
    pub id: Uuid,
    /// The compliance review.
    pub review_id: Uuid,
    /// The review's project.
    pub project_id: Uuid,
    /// The accepting owner.
    pub owner_user_id: Uuid,
    /// Why.
    pub reason: String,
    /// The reassessment date.
    pub reassessment_at: DateTime<Utc>,
    /// active | expiring | expired | closed, computed at read.
    pub status: String,
    /// The If-Match version.
    pub version: i64,
}

/// Every waiver of a project, of a programme's projects, or of the tenant, computed at read.
pub async fn list_waivers_for_scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<WaiverScopeRecord>, ComplianceStoreError> {
    let sql = "SELECT w.id, w.review_id, r.project_id, w.owner_user_id, w.reason, \
                      w.reassessment_at, \
                      CASE \
                        WHEN w.status = 'closed' THEN 'closed' \
                        WHEN w.reassessment_at <= now() THEN 'expired' \
                        WHEN w.reassessment_at <= now() + interval '30 days' THEN 'expiring' \
                        ELSE 'active' \
                      END AS status, \
                      w.version \
                 FROM architecture_waiver w \
                 JOIN architecture_compliance_review r \
                   ON r.tenant_id = w.tenant_id AND r.id = w.review_id \
                 JOIN project p \
                   ON p.tenant_id = r.tenant_id AND p.id = r.project_id \
                WHERE w.tenant_id = $1 \
                  AND ($2::uuid IS NULL OR r.project_id = $2) \
                  AND ($3::uuid IS NULL OR p.programme_id = $3) \
                ORDER BY w.reassessment_at ASC, w.id";
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// One board-gated approval row with its recorded decisions.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BoardDecisionRecord {
    /// Approval id.
    pub id: Uuid,
    /// The board gate (`architecture_board | design_board | board`).
    pub gate: String,
    /// The approval kind.
    pub kind: String,
    /// pending | approved | rejected | expired | voided.
    pub status: String,
    /// How many approvals the gate requires.
    pub required_decisions: i32,
    /// Who requested the decision.
    pub requested_by: Option<Uuid>,
    /// When the gate expires.
    pub expires_at: Option<DateTime<Utc>>,
    /// The gate metadata (subject kind/id, description).
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
    /// JSON array of recorded decisions (`approval_decision`).
    pub decisions: Value,
}

/// The recent board decisions recorded as `approval` rows gated on a governance board, scoped to
/// one project or a programme's projects when given (tenant-wide when both are absent).
pub async fn list_board_decisions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    limit: i64,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<BoardDecisionRecord>, ComplianceStoreError> {
    let sql = "SELECT a.id, a.gate, a.kind, a.status, a.required_decisions, a.requested_by, \
                      a.expires_at, a.meta, a.version, a.created_at, a.updated_at, \
                      COALESCE(( \
                          SELECT jsonb_agg(jsonb_build_object( \
                              'id', d.id, \
                              'approver_id', d.approver_id, \
                              'approver_name', u.display_name, \
                              'decision', d.decision, \
                              'note', d.note, \
                              'decided_by_kind', d.decided_by_kind, \
                              'created_at', d.created_at) \
                            ORDER BY d.created_at, d.id) \
                            FROM approval_decision d \
                            LEFT JOIN app_user u ON u.id = d.approver_id \
                           WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id), \
                         '[]'::jsonb) AS decisions \
                 FROM approval a \
                WHERE a.tenant_id = $1 \
                  AND a.gate IN ('architecture_board', 'design_board', 'board') \
                  AND ($3::uuid IS NULL OR a.project_id = $3) \
                  AND ($4::uuid IS NULL OR a.project_id IN ( \
                      SELECT p.id FROM project p \
                       WHERE p.tenant_id = $1 AND p.programme_id = $4)) \
                ORDER BY a.created_at DESC, a.id DESC \
                LIMIT $2";
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(limit.max(1))
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// One gate's approval count in one status.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ApprovalGateCountRecord {
    /// The gate name.
    pub gate: String,
    /// pending | approved | rejected | expired | voided.
    pub status: String,
    /// Rows in this gate and status.
    pub count: i64,
}

/// Approval counts by gate and status, scoped strictly to a tenant, project or programme. A
/// scoped view excludes approvals outside the scope, including project-less rows.
pub async fn approval_counts_by_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<ApprovalGateCountRecord>, ComplianceStoreError> {
    let sql = "SELECT a.gate, a.status, count(*)::bigint AS count \
                 FROM approval a \
                WHERE a.tenant_id = $1 \
                  AND ($2::uuid IS NULL OR a.project_id = $2) \
                  AND ($3::uuid IS NULL OR a.project_id IN ( \
                      SELECT p.id FROM project p \
                       WHERE p.tenant_id = $1 AND p.programme_id = $3)) \
                GROUP BY a.gate, a.status \
                ORDER BY a.gate, a.status";
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// One pending approval row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PendingApprovalRecord {
    /// Approval id.
    pub id: Uuid,
    /// The gate.
    pub gate: String,
    /// The approval kind.
    pub kind: String,
    /// The approval status (always `pending` in this read).
    pub status: String,
    /// The project it belongs to, if any.
    pub project_id: Option<Uuid>,
    /// Who requested it.
    pub requested_by: Option<Uuid>,
    /// When it expires.
    pub expires_at: Option<DateTime<Utc>>,
    /// The gate metadata.
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
}

/// Every pending approval in scope, oldest first.
pub async fn list_pending_approvals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<PendingApprovalRecord>, ComplianceStoreError> {
    let sql = "SELECT a.id, a.gate, a.kind, a.status, a.project_id, a.requested_by, \
                      a.expires_at, a.meta, a.version, a.created_at \
                 FROM approval a \
                WHERE a.tenant_id = $1 AND a.status = 'pending' \
                  AND ($2::uuid IS NULL OR a.project_id = $2) \
                  AND ($3::uuid IS NULL OR a.project_id IN ( \
                      SELECT p.id FROM project p \
                       WHERE p.tenant_id = $1 AND p.programme_id = $3)) \
                ORDER BY a.created_at ASC, a.id ASC";
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// One risk row carrying a review date, for the governance commitments calendar.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CommitmentRiskRecord {
    /// Row id.
    pub id: Uuid,
    /// The risk code.
    pub code: String,
    /// The title.
    pub title: String,
    /// The review date.
    pub review_at: Option<NaiveDate>,
    /// The status.
    pub status: String,
    /// Its project, if any.
    pub project_id: Option<Uuid>,
    /// Its programme, if any.
    pub programme_id: Option<Uuid>,
}

/// Risk rows with a review date in scope (project, programme roll-up, or tenant-wide).
pub async fn list_commitment_risks_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<CommitmentRiskRecord>, ComplianceStoreError> {
    let sql = "SELECT id, code, title, review_at, status, project_id, programme_id \
                 FROM project_register_item \
                WHERE tenant_id = $1 AND kind = 'risk' AND review_at IS NOT NULL \
                  AND ($2::uuid IS NULL OR project_id = $2) \
                  AND ($3::uuid IS NULL OR ( \
                      programme_id = $3 \
                      OR project_id IN ( \
                          SELECT id FROM project \
                           WHERE tenant_id = $1 AND programme_id = $3))) \
                ORDER BY review_at ASC, id";
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// One programme tranche with its review date.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct TrancheCommitmentRecord {
    /// Tranche id.
    pub id: Uuid,
    /// The programme.
    pub programme_id: Uuid,
    /// The tranche number.
    pub number: i32,
    /// Its state.
    pub state: String,
    /// The review date.
    pub review_at: Option<DateTime<Utc>>,
}

/// Tranche review dates in scope.
pub async fn list_tranche_commitments_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<TrancheCommitmentRecord>, ComplianceStoreError> {
    let sql = "SELECT t.id, t.programme_id, t.number, t.state, t.review_at \
                 FROM programme_tranche t \
                WHERE t.tenant_id = $1 AND t.review_at IS NOT NULL \
                  AND ($2::uuid IS NULL OR t.programme_id = ( \
                      SELECT p.programme_id FROM project p \
                       WHERE p.tenant_id = $1 AND p.id = $2)) \
                  AND ($3::uuid IS NULL OR t.programme_id = $3) \
                ORDER BY t.review_at ASC, t.id";
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// One scheduled or live meeting with an opening time, for the commitments calendar.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MeetingCommitmentRecord {
    /// Meeting id.
    pub id: Uuid,
    /// The card title (the meeting's subject).
    pub title: String,
    /// The meeting type's key.
    pub meeting_type_key: String,
    /// When it opens.
    pub opens_at: Option<DateTime<Utc>>,
    /// Its status.
    pub status: String,
}

/// Scheduled or live meetings with an opening time in scope.
pub async fn list_scheduled_meetings_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<MeetingCommitmentRecord>, ComplianceStoreError> {
    let sql = "SELECT m.id, c.name AS title, t.key AS meeting_type_key, m.opens_at, m.status \
                 FROM meeting m \
                 JOIN meeting_type t \
                   ON t.id = m.meeting_type_id AND t.tenant_id = m.tenant_id \
                 JOIN card c \
                   ON c.id = m.card_id AND c.tenant_id = m.tenant_id \
                 LEFT JOIN board b \
                   ON b.id = c.board_id AND b.tenant_id = m.tenant_id \
                 LEFT JOIN project p \
                   ON p.id = b.project_id AND p.tenant_id = m.tenant_id \
                 LEFT JOIN programme_cadence pc \
                   ON pc.id = m.cadence_slot AND pc.tenant_id = m.tenant_id \
                WHERE m.tenant_id = $1 \
                  AND m.status IN ('scheduled', 'live') \
                  AND m.opens_at IS NOT NULL \
                  AND ($2::uuid IS NULL OR p.id = $2) \
                  AND ($3::uuid IS NULL OR p.programme_id = $3 OR pc.programme_id = $3) \
                ORDER BY m.opens_at ASC, m.id ASC";
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}
