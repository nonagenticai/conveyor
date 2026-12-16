#![forbid(unsafe_code)]
//! Data governance rows: ownership, classification and retention policy (conveyor#2782).
//!
//! `data_classification_class` and `data_retention_class` are global closed vocabularies;
//! `data_asset_ownership`, `data_classification` and `data_retention_policy` are tenant-scoped
//! with FORCE RLS and every query binds `tenant_id` explicitly as well as relying on the policy.
//! Each governance row carries the existing approval-state shape (`approval_state`,
//! `approved_by`, `approved_at`), mirrored from 0205 identity_crosswalk.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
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
