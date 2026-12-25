#![forbid(unsafe_code)]
//! Data governance rows: ownership, classification and retention policy (conveyor#2782).
//!
//! `data_classification_class` and `data_retention_class` are global closed vocabularies;
//! `data_asset_ownership`, `data_classification` and `data_retention_policy` are tenant-scoped
//! with FORCE RLS and every query binds `tenant_id` explicitly as well as relying on the policy.
//! Each governance row carries the existing approval-state shape (`approval_state`,
//! `approved_by`, `approved_at`), mirrored from 0205 identity_crosswalk.

use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::TenantId;
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// One `data_asset_ownership` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct OwnershipRecord {
    /// Row id.
    pub id: Uuid,
    /// `domain | context | table | column`.
    pub scope_kind: String,
    /// Scoped name (a domain, context, table or table.column).
    pub scope_name: String,
    /// Accountable owner.
    pub owner: String,
    /// Responsible steward.
    pub steward: String,
    /// `pending | approved | rejected`.
    pub approval_state: String,
    /// Who approved the row, when approved.
    pub approved_by: Option<String>,
    /// When the row was approved, when approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// One `data_classification` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ClassificationRecord {
    /// Row id.
    pub id: Uuid,
    /// Catalogued table name.
    pub table_name: String,
    /// Catalogued column name; empty string means table-level.
    pub column_name: String,
    /// Closed-vocabulary classification code.
    pub classification: String,
    /// Whether the assigned table/column carries personal data.
    pub personal_data: bool,
    /// `pending | approved | rejected`.
    pub approval_state: String,
    /// Who approved the row, when approved.
    pub approved_by: Option<String>,
    /// When the row was approved, when approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// One `data_retention_policy` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct RetentionPolicyRecord {
    /// Row id.
    pub id: Uuid,
    /// Stable policy name.
    pub policy: String,
    /// `table | object | knowledge_class`.
    pub subject_kind: String,
    /// Name of the governed subject.
    pub subject_name: String,
    /// Closed-vocabulary retention class.
    pub retention_class: String,
    /// Implementing deletion or prune path.
    pub enforcing_path: String,
    /// Test or artefact evidencing the enforcing path.
    pub evidence: String,
    /// `pending | approved | rejected`.
    pub approval_state: String,
    /// Who approved the row, when approved.
    pub approved_by: Option<String>,
    /// When the row was approved, when approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// One catalogued table as the coverage read model sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverageSubject {
    /// Catalogued table name.
    pub table: String,
    /// Catalogued bounded context.
    pub context: String,
    /// Catalogue-authored owner, empty when missing.
    pub owner: String,
    /// Catalogue-authored classification, empty when missing.
    pub classification: String,
    /// Catalogue-authored retention class, empty when missing.
    pub retention_class: String,
}

/// A catalogued table missing one or more governance fields.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingGovernance {
    /// The table missing governance.
    pub table: String,
    /// The missing fields (`owner`, `classification`, `retention_class`).
    pub missing: Vec<String>,
}

/// The governance coverage read model over the catalogued tables.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageSummary {
    /// Every catalogued table.
    pub total: usize,
    /// Tables carrying an owner, a classification and a retention class.
    pub governed: usize,
    /// Tables carrying an owner.
    pub owned: usize,
    /// Tables carrying a classification.
    pub classified: usize,
    /// Tables carrying a retention class.
    pub retained: usize,
    /// Every table missing at least one of the three, with the missing fields.
    pub missing: Vec<MissingGovernance>,
}

/// Compute the governance coverage read model from the catalogued tables and the approved
/// governance rows. Approved table-scoped ownership/classification/retention rows override the
/// catalogue's authored fields; approved context ownership rows are the context-level default.
pub fn compute_coverage(
    subjects: &[CoverageSubject],
    ownership: &[OwnershipRecord],
    classifications: &[ClassificationRecord],
    retention: &[RetentionPolicyRecord],
) -> CoverageSummary {
    let approved = |state: &str| state == "approved";
    let mut table_owner: HashMap<&str, &str> = HashMap::new();
    let mut context_owner: HashMap<&str, &str> = HashMap::new();
    for row in ownership.iter().filter(|row| approved(&row.approval_state)) {
        match row.scope_kind.as_str() {
            "table" => {
                table_owner.insert(row.scope_name.as_str(), row.owner.as_str());
            }
            "context" => {
                context_owner.insert(row.scope_name.as_str(), row.owner.as_str());
            }
            _ => {}
        }
    }
    let mut table_classification: HashMap<&str, &str> = HashMap::new();
    for row in classifications
        .iter()
        .filter(|row| approved(&row.approval_state) && row.column_name.is_empty())
    {
        table_classification.insert(row.table_name.as_str(), row.classification.as_str());
    }
    let mut table_retention: HashMap<&str, &str> = HashMap::new();
    for row in retention.iter().filter(|row| approved(&row.approval_state)) {
        if row.subject_kind == "table" && row.subject_name != "*" {
            table_retention.insert(row.subject_name.as_str(), row.retention_class.as_str());
        }
    }

    let mut summary = CoverageSummary {
        total: subjects.len(),
        governed: 0,
        owned: 0,
        classified: 0,
        retained: 0,
        missing: Vec::new(),
    };
    for subject in subjects {
        let owner = table_owner
            .get(subject.table.as_str())
            .copied()
            .or_else(|| context_owner.get(subject.context.as_str()).copied())
            .unwrap_or(subject.owner.as_str());
        let classification = table_classification
            .get(subject.table.as_str())
            .copied()
            .unwrap_or(subject.classification.as_str());
        let retention = table_retention
            .get(subject.table.as_str())
            .copied()
            .unwrap_or(subject.retention_class.as_str());
        let mut missing = Vec::new();
        if owner.trim().is_empty() {
            missing.push("owner".to_owned());
        } else {
            summary.owned += 1;
        }
        if classification.trim().is_empty() {
            missing.push("classification".to_owned());
        } else {
            summary.classified += 1;
        }
        if retention.trim().is_empty() {
            missing.push("retention_class".to_owned());
        } else {
            summary.retained += 1;
        }
        if missing.is_empty() {
            summary.governed += 1;
        } else {
            summary.missing.push(MissingGovernance {
                table: subject.table.clone(),
                missing,
            });
        }
    }
    summary
}

/// Every ownership row of the tenant, narrowed by the optional scope filters.
pub async fn list_ownership_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope_kind: Option<&str>,
    scope_name: Option<&str>,
) -> Result<Vec<OwnershipRecord>, sqlx::Error> {
    let sql = "SELECT id, scope_kind, scope_name, owner, steward, approval_state, approved_by, \
                      approved_at, created_at, updated_at \
                 FROM data_asset_ownership \
                WHERE tenant_id = $1 \
                  AND ($2::text IS NULL OR scope_kind = $2) \
                  AND ($3::text IS NULL OR scope_name = $3) \
                ORDER BY scope_kind ASC, scope_name ASC";
    sqlx::query_as::<_, OwnershipRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(scope_kind)
        .bind(scope_name)
        .fetch_all(&mut *conn)
        .await
}

/// Insert or replace the ownership row for one (tenant, scope_kind, scope_name).
#[allow(clippy::too_many_arguments)]
pub async fn upsert_ownership_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope_kind: &str,
    scope_name: &str,
    owner: &str,
    steward: &str,
    approval_state: &str,
    approved_by: Option<&str>,
    approved_at: Option<DateTime<Utc>>,
) -> Result<OwnershipRecord, sqlx::Error> {
    let sql = "INSERT INTO data_asset_ownership \
                   (tenant_id, scope_kind, scope_name, owner, steward, approval_state, \
                    approved_by, approved_at) \
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
               ON CONFLICT (tenant_id, scope_kind, scope_name) DO UPDATE SET \
                   owner = EXCLUDED.owner, \
                   steward = EXCLUDED.steward, \
                   approval_state = EXCLUDED.approval_state, \
                   approved_by = EXCLUDED.approved_by, \
                   approved_at = EXCLUDED.approved_at, \
                   updated_at = now() \
               RETURNING id, scope_kind, scope_name, owner, steward, approval_state, \
                         approved_by, approved_at, created_at, updated_at";
    sqlx::query_as::<_, OwnershipRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(scope_kind)
        .bind(scope_name)
        .bind(owner)
        .bind(steward)
        .bind(approval_state)
        .bind(approved_by)
        .bind(approved_at)
        .fetch_one(&mut *conn)
        .await
}

/// Every classification assignment of the tenant, narrowed by the optional filters.
pub async fn list_classifications_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    table_name: Option<&str>,
    classification: Option<&str>,
    personal_data: Option<bool>,
) -> Result<Vec<ClassificationRecord>, sqlx::Error> {
    let sql = "SELECT id, table_name, column_name, classification, personal_data, \
                      approval_state, approved_by, approved_at, created_at, updated_at \
                 FROM data_classification \
                WHERE tenant_id = $1 \
                  AND ($2::text IS NULL OR table_name = $2) \
                  AND ($3::text IS NULL OR classification = $3) \
                  AND ($4::bool IS NULL OR personal_data = $4) \
                ORDER BY table_name ASC, column_name ASC, classification ASC";
    sqlx::query_as::<_, ClassificationRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(table_name)
        .bind(classification)
        .bind(personal_data)
        .fetch_all(&mut *conn)
        .await
}

/// Insert or replace the classification assignment for one (tenant, table, column).
#[allow(clippy::too_many_arguments)]
pub async fn upsert_classification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    table_name: &str,
    column_name: &str,
    classification: &str,
    personal_data: bool,
    approval_state: &str,
    approved_by: Option<&str>,
    approved_at: Option<DateTime<Utc>>,
) -> Result<ClassificationRecord, sqlx::Error> {
    let sql = "INSERT INTO data_classification \
                   (tenant_id, table_name, column_name, classification, personal_data, \
                    approval_state, approved_by, approved_at) \
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
               ON CONFLICT (tenant_id, table_name, column_name) DO UPDATE SET \
                   classification = EXCLUDED.classification, \
                   personal_data = EXCLUDED.personal_data, \
                   approval_state = EXCLUDED.approval_state, \
                   approved_by = EXCLUDED.approved_by, \
                   approved_at = EXCLUDED.approved_at, \
                   updated_at = now() \
               RETURNING id, table_name, column_name, classification, personal_data, \
                         approval_state, approved_by, approved_at, created_at, updated_at";
    sqlx::query_as::<_, ClassificationRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(table_name)
        .bind(column_name)
        .bind(classification)
        .bind(personal_data)
        .bind(approval_state)
        .bind(approved_by)
        .bind(approved_at)
        .fetch_one(&mut *conn)
        .await
}

/// Every retention policy of the tenant, narrowed by the optional filters.
pub async fn list_retention_policies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: Option<&str>,
    subject_name: Option<&str>,
    retention_class: Option<&str>,
) -> Result<Vec<RetentionPolicyRecord>, sqlx::Error> {
    let sql = "SELECT id, policy, subject_kind, subject_name, retention_class, \
                      enforcing_path, evidence, approval_state, approved_by, approved_at, \
                      created_at, updated_at \
                 FROM data_retention_policy \
                WHERE tenant_id = $1 \
                  AND ($2::text IS NULL OR subject_kind = $2) \
                  AND ($3::text IS NULL OR subject_name = $3) \
                  AND ($4::text IS NULL OR retention_class = $4) \
                ORDER BY policy ASC";
    sqlx::query_as::<_, RetentionPolicyRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(subject_kind)
        .bind(subject_name)
        .bind(retention_class)
        .fetch_all(&mut *conn)
        .await
}

/// Insert or replace the retention policy named `policy` in this tenant.
#[allow(clippy::too_many_arguments)]
pub async fn upsert_retention_policy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    policy: &str,
    subject_kind: &str,
    subject_name: &str,
    retention_class: &str,
    enforcing_path: &str,
    evidence: &str,
    approval_state: &str,
    approved_by: Option<&str>,
    approved_at: Option<DateTime<Utc>>,
) -> Result<RetentionPolicyRecord, sqlx::Error> {
    let sql = "INSERT INTO data_retention_policy \
                   (tenant_id, policy, subject_kind, subject_name, retention_class, \
                    enforcing_path, evidence, approval_state, approved_by, approved_at) \
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
               ON CONFLICT (tenant_id, policy) DO UPDATE SET \
                   subject_kind = EXCLUDED.subject_kind, \
                   subject_name = EXCLUDED.subject_name, \
                   retention_class = EXCLUDED.retention_class, \
                   enforcing_path = EXCLUDED.enforcing_path, \
                   evidence = EXCLUDED.evidence, \
                   approval_state = EXCLUDED.approval_state, \
                   approved_by = EXCLUDED.approved_by, \
                   approved_at = EXCLUDED.approved_at, \
                   updated_at = now() \
               RETURNING id, policy, subject_kind, subject_name, retention_class, \
                         enforcing_path, evidence, approval_state, approved_by, approved_at, \
                         created_at, updated_at";
    sqlx::query_as::<_, RetentionPolicyRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(policy)
        .bind(subject_kind)
        .bind(subject_name)
        .bind(retention_class)
        .bind(enforcing_path)
        .bind(evidence)
        .bind(approval_state)
        .bind(approved_by)
        .bind(approved_at)
        .fetch_one(&mut *conn)
        .await
}

/// Whether a classification code exists in the closed vocabulary.
pub async fn classification_class_exists_tx(
    conn: &mut PgConnection,
    code: &str,
) -> Result<bool, sqlx::Error> {
    let found: Option<String> =
        sqlx::query_scalar("SELECT code FROM data_classification_class WHERE code = $1")
            .bind(code)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(found.is_some())
}

/// Whether a retention class code exists in the closed vocabulary.
pub async fn retention_class_exists_tx(
    conn: &mut PgConnection,
    code: &str,
) -> Result<bool, sqlx::Error> {
    let found: Option<String> =
        sqlx::query_scalar("SELECT code FROM data_retention_class WHERE code = $1")
            .bind(code)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(found.is_some())
}

// ── H3-D2: assurance-calendar review references for retention/access evidence ──────────────
//
// A retention or access review reference is an existing `compliance_obligation` row with
// framework `data-governance` and a deterministic clause (`retention:<policy>` or
// `classification:<table>[.<column>]`). Its `review_at` date is the assurance-calendar entry
// the compliance dashboard's commitments calendar already reads (0215; compliance.dashboard).
// No second calendar table is added.

/// The framework an assurance-calendar review reference for data governance carries.
pub const DATA_GOVERNANCE_REVIEW_FRAMEWORK: &str = "data-governance";

/// One recorded data-governance assurance-calendar review reference.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct DataReviewRecord {
    /// Deterministic clause (`retention:<policy>` / `classification:<table>[.<column>]`).
    pub clause: String,
    /// Obligation title.
    pub title: String,
    /// Obligation statement.
    pub statement: String,
    /// The next review date on the assurance calendar.
    pub review_at: NaiveDate,
    /// The accountable review owner.
    pub owner_user_id: Uuid,
    /// active | review_due | retired.
    pub status: String,
    /// The optimistic-lock version.
    pub version: i64,
}

/// Whether a user is a member of the tenant (the review owner's membership check).
pub async fn member_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM membership WHERE tenant_id = $1 AND user_id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(exists)
}

/// Record or re-date the assurance-calendar review reference for one data-governance clause.
/// The row is the existing `compliance_obligation` row for framework `data-governance`; a
/// repeated call re-dates the same clause and bumps its version.
pub async fn upsert_data_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    clause: &str,
    title: &str,
    statement: &str,
    owner_user_id: Uuid,
    review_at: NaiveDate,
) -> Result<DataReviewRecord, sqlx::Error> {
    let sql = "INSERT INTO compliance_obligation \
                   (tenant_id, framework, clause, source_ref, title, statement, \
                    owner_user_id, review_at, status) \
               VALUES ($1, $2, $3, 'data-governance', $4, $5, $6, $7, 'active') \
               ON CONFLICT (tenant_id, framework, clause) DO UPDATE SET \
                   source_ref = EXCLUDED.source_ref, \
                   title = EXCLUDED.title, \
                   statement = EXCLUDED.statement, \
                   owner_user_id = EXCLUDED.owner_user_id, \
                   review_at = EXCLUDED.review_at, \
                   status = 'active', \
                   version = compliance_obligation.version + 1, \
                   updated_at = now() \
               RETURNING clause, title, statement, review_at, owner_user_id, status, version";
    sqlx::query_as::<_, DataReviewRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(DATA_GOVERNANCE_REVIEW_FRAMEWORK)
        .bind(clause)
        .bind(title)
        .bind(statement)
        .bind(owner_user_id)
        .bind(review_at)
        .fetch_one(&mut *conn)
        .await
}

/// Every data-governance assurance-calendar review reference of the tenant.
pub async fn list_data_reviews_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<DataReviewRecord>, sqlx::Error> {
    let sql = "SELECT clause, title, statement, review_at, owner_user_id, status, version \
                 FROM compliance_obligation \
                WHERE tenant_id = $1 AND framework = $2 \
                ORDER BY clause ASC";
    sqlx::query_as::<_, DataReviewRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(DATA_GOVERNANCE_REVIEW_FRAMEWORK)
        .fetch_all(&mut *conn)
        .await
}

// ── H3-D1: read-time evidence for the data maturity read model ─────────────────────────────
//
// Every field is a count read from the tenant's current rows (plus the global master-data
// register and matrix references) at the moment `metrics.data_maturity` is invoked. No level
// and no aggregate is stored: no table or column carries a data maturity score (D37).

/// The row-derived evidence the data maturity read model evaluates at read time.
#[derive(Clone, Debug, Default, sqlx::FromRow)]
pub struct DataMaturityEvidence {
    /// Ownership rows (all states).
    pub ownership_rows: i64,
    /// Approved ownership rows.
    pub ownership_approved: i64,
    /// Classification assignment rows (all states).
    pub classification_rows: i64,
    /// Approved classification assignment rows.
    pub classification_approved: i64,
    /// Retention policy rows (all states).
    pub retention_rows: i64,
    /// Approved retention policy rows.
    pub retention_approved: i64,
    /// Data quality rules (all states).
    pub quality_rules: i64,
    /// Active data quality rules.
    pub quality_rules_active: i64,
    /// Data quality rules flagged systemic.
    pub quality_rules_systemic: i64,
    /// Rules carrying at least one threshold version.
    pub quality_rules_with_threshold: i64,
    /// Data quality threshold rows (versions).
    pub quality_thresholds: i64,
    /// Data incident rows.
    pub data_incidents: i64,
    /// Open data incident rows.
    pub data_incidents_open: i64,
    /// Systemic data incident rows.
    pub systemic_incidents: i64,
    /// Systemic incidents linked to a C1 improvement baseline.
    pub systemic_incidents_linked_baseline: i64,
    /// Systemic incidents linked to a kata.
    pub systemic_incidents_linked_kata: i64,
    /// Closed systemic data incident rows.
    pub systemic_incidents_closed: i64,
    /// Master entity register rows (global reference metadata).
    pub master_entities: i64,
    /// Source-of-truth matrix rows (global reference metadata).
    pub source_of_truth_rows: i64,
    /// Identity crosswalk rows (all states).
    pub crosswalk_rows: i64,
    /// Approved identity crosswalk rows.
    pub crosswalk_approved: i64,
    /// C1 improvement baseline rows.
    pub improvement_baselines: i64,
    /// Distinct (subject_kind, subject_ref) subjects with a baseline.
    pub improvement_baseline_subjects: i64,
    /// Trace-link rows (recorded lineage edges).
    pub trace_link_rows: i64,
    /// Recorded retention review references on the assurance calendar.
    pub retention_review_refs: i64,
    /// Recorded access (classification) review references on the assurance calendar.
    pub access_review_refs: i64,
}

/// Read every count the data maturity read model evaluates, from the tenant's current rows.
pub async fn data_maturity_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<DataMaturityEvidence, sqlx::Error> {
    let sql = "SELECT \
        (SELECT count(*) FROM data_asset_ownership WHERE tenant_id = $1) AS ownership_rows, \
        (SELECT count(*) FROM data_asset_ownership WHERE tenant_id = $1 \
            AND approval_state = 'approved') AS ownership_approved, \
        (SELECT count(*) FROM data_classification WHERE tenant_id = $1) AS classification_rows, \
        (SELECT count(*) FROM data_classification WHERE tenant_id = $1 \
            AND approval_state = 'approved') AS classification_approved, \
        (SELECT count(*) FROM data_retention_policy WHERE tenant_id = $1) AS retention_rows, \
        (SELECT count(*) FROM data_retention_policy WHERE tenant_id = $1 \
            AND approval_state = 'approved') AS retention_approved, \
        (SELECT count(*) FROM data_quality_rule WHERE tenant_id = $1) AS quality_rules, \
        (SELECT count(*) FROM data_quality_rule WHERE tenant_id = $1 \
            AND active) AS quality_rules_active, \
        (SELECT count(*) FROM data_quality_rule WHERE tenant_id = $1 \
            AND systemic) AS quality_rules_systemic, \
        (SELECT count(DISTINCT rule_id) FROM data_quality_threshold \
            WHERE tenant_id = $1) AS quality_rules_with_threshold, \
        (SELECT count(*) FROM data_quality_threshold WHERE tenant_id = $1) AS quality_thresholds, \
        (SELECT count(*) FROM data_incident WHERE tenant_id = $1) AS data_incidents, \
        (SELECT count(*) FROM data_incident WHERE tenant_id = $1 \
            AND status = 'open') AS data_incidents_open, \
        (SELECT count(*) FROM data_incident WHERE tenant_id = $1 \
            AND systemic) AS systemic_incidents, \
        (SELECT count(*) FROM data_incident WHERE tenant_id = $1 AND systemic \
            AND nullif(btrim(coalesce(evidence->>'improvement_baseline_id', '')), '') IS NOT NULL \
        ) AS systemic_incidents_linked_baseline, \
        (SELECT count(*) FROM data_incident WHERE tenant_id = $1 AND systemic \
            AND kata_id IS NOT NULL) AS systemic_incidents_linked_kata, \
        (SELECT count(*) FROM data_incident WHERE tenant_id = $1 AND systemic \
            AND status = 'closed') AS systemic_incidents_closed, \
        (SELECT count(*) FROM master_entity) AS master_entities, \
        (SELECT count(*) FROM source_of_truth_matrix) AS source_of_truth_rows, \
        (SELECT count(*) FROM identity_crosswalk WHERE tenant_id = $1) AS crosswalk_rows, \
        (SELECT count(*) FROM identity_crosswalk WHERE tenant_id = $1 \
            AND approval_state = 'approved') AS crosswalk_approved, \
        (SELECT count(*) FROM improvement_baseline WHERE tenant_id = $1) \
            AS improvement_baselines, \
        (SELECT count(*) FROM (SELECT DISTINCT subject_kind, subject_ref \
            FROM improvement_baseline WHERE tenant_id = $1) subjects) \
            AS improvement_baseline_subjects, \
        (SELECT count(*) FROM trace_link WHERE tenant_id = $1) AS trace_link_rows, \
        (SELECT count(*) FROM compliance_obligation WHERE tenant_id = $1 \
            AND framework = 'data-governance' AND clause LIKE 'retention:%') \
            AS retention_review_refs, \
        (SELECT count(*) FROM compliance_obligation WHERE tenant_id = $1 \
            AND framework = 'data-governance' AND clause LIKE 'classification:%') \
            AS access_review_refs";
    sqlx::query_as::<_, DataMaturityEvidence>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_one(&mut *conn)
        .await
}
