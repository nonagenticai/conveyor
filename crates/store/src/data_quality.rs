#![forbid(unsafe_code)]
//! Data quality rules, versioned thresholds, read-time measures and data incidents
//! (conveyor#2782, C2 H1-D2; DA-R10).
//!
//! Every measure is computed at read time from the target table's rows — there is no stored
//! metric or measure table (SPEC_V2 D37). The rows this module writes are configuration and
//! records: `data_quality_rule`, `data_quality_threshold` (versioned like `metric_threshold`)
//! and `data_incident`. All three are tenant-scoped with FORCE RLS; every query pins
//! `tenant_id` explicitly as well as letting the policy enforce it.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The data quality store's failures.
#[derive(Debug, thiserror::Error)]
pub enum DataQualityStoreError {
    /// A concurrent writer took the next threshold version.
    #[error("the data quality rule or threshold changed concurrently; re-read and retry")]
    Conflict,
    /// A rule names a table, column or kind the store cannot measure safely.
    #[error("{0}")]
    InvalidTarget(String),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One `data_quality_rule` row with its latest threshold version joined.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct QualityRuleRecord {
    pub id: Uuid,
    pub key: String,
    pub kind: String,
    pub target_table: String,
    pub target_column: Option<String>,
    pub owner: String,
    pub description: String,
    pub systemic: bool,
    pub active: bool,
    pub threshold_version: Option<i64>,
    pub comparison: Option<String>,
    pub threshold_value: Option<f64>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One `data_quality_threshold` version.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ThresholdRecord {
    pub id: Uuid,
    pub rule_id: Uuid,
    pub version: i64,
    pub comparison: String,
    pub threshold_value: f64,
    pub note: String,
    pub created_at: DateTime<Utc>,
}

/// One `data_incident` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct IncidentRecord {
    pub id: Uuid,
    pub rule_id: Option<Uuid>,
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub owner: String,
    pub severity: String,
    pub systemic: bool,
    pub status: String,
    pub evidence: Value,
    pub project_register_item_id: Option<Uuid>,
    pub kata_id: Option<Uuid>,
    pub resolution: String,
    pub closed_by: Option<Uuid>,
    pub closed_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The fields `data.quality_rule_set` upserts.
pub struct NewRule<'a> {
    pub key: &'a str,
    pub kind: &'a str,
    pub target_table: &'a str,
    pub target_column: Option<&'a str>,
    pub owner: &'a str,
    pub description: &'a str,
    pub systemic: bool,
    pub active: bool,
    pub created_by: Option<Uuid>,
}

/// The fields `data.incident_open` inserts.
pub struct NewIncident<'a> {
    pub rule_id: Option<Uuid>,
    pub kind: &'a str,
    pub title: &'a str,
    pub detail: &'a str,
    pub owner: &'a str,
    pub severity: &'a str,
    pub systemic: bool,
    pub evidence: &'a Value,
    pub project_register_item_id: Option<Uuid>,
    pub kata_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
}

const RULE_COLUMNS: &str = "r.id, r.key, r.kind, r.target_table, r.target_column, r.owner, \
                            r.description, r.systemic, r.active, t.version AS threshold_version, \
                            t.comparison, t.threshold_value, r.created_by, r.created_at, \
                            r.updated_at";

const RULE_FROM: &str = "FROM data_quality_rule r \
                         LEFT JOIN LATERAL ( \
                             SELECT th.version, th.comparison, th.threshold_value \
                               FROM data_quality_threshold th \
                              WHERE th.tenant_id = r.tenant_id AND th.rule_id = r.id \
                              ORDER BY th.version DESC \
                              LIMIT 1 \
                         ) t ON true";

const INCIDENT_COLUMNS: &str = "id, rule_id, kind, title, detail, owner, severity, systemic, \
                                status, evidence, project_register_item_id, kata_id, resolution, \
                                closed_by, closed_at, created_by, created_at, updated_at";

/// Every rule for the tenant, optionally narrowed by kind, target table and active flag.
pub async fn list_rules_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: Option<&str>,
    target_table: Option<&str>,
    active: Option<bool>,
) -> Result<Vec<QualityRuleRecord>, DataQualityStoreError> {
    let sql = format!(
        "SELECT {RULE_COLUMNS} {RULE_FROM} \
          WHERE r.tenant_id = $1 \
            AND ($2::text IS NULL OR r.kind = $2) \
            AND ($3::text IS NULL OR r.target_table = $3) \
            AND ($4::boolean IS NULL OR r.active = $4) \
          ORDER BY r.created_at DESC, r.id ASC"
    );
    let rows = sqlx::query_as::<_, QualityRuleRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kind)
        .bind(target_table)
        .bind(active)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// One rule by id in the tenant.
pub async fn get_rule_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rule_id: Uuid,
) -> Result<Option<QualityRuleRecord>, DataQualityStoreError> {
    let sql = format!("SELECT {RULE_COLUMNS} {RULE_FROM} WHERE r.tenant_id = $1 AND r.id = $2");
    let row = sqlx::query_as::<_, QualityRuleRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(rule_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One rule by tenant key.
pub async fn get_rule_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<QualityRuleRecord>, DataQualityStoreError> {
    let sql = format!("SELECT {RULE_COLUMNS} {RULE_FROM} WHERE r.tenant_id = $1 AND r.key = $2");
    let row = sqlx::query_as::<_, QualityRuleRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One rule by tenant key, its row locked first so the threshold version read here is still the
/// latest when the caller appends the next one.
pub async fn lock_rule_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<QualityRuleRecord>, DataQualityStoreError> {
    sqlx::query("SELECT id FROM data_quality_rule WHERE tenant_id = $1 AND key = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(key)
        .execute(&mut *conn)
        .await?;
    get_rule_by_key_tx(conn, tenant, key).await
}

/// Insert or update the rule keyed by `(tenant, key)` and return it with its latest threshold.
pub async fn upsert_rule_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rule: NewRule<'_>,
) -> Result<QualityRuleRecord, DataQualityStoreError> {
    let sql = "INSERT INTO data_quality_rule \
                   (tenant_id, key, kind, target_table, target_column, owner, description, \
                    systemic, active, created_by) \
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
               ON CONFLICT (tenant_id, key) DO UPDATE \
                  SET kind = EXCLUDED.kind, \
                      target_table = EXCLUDED.target_table, \
                      target_column = EXCLUDED.target_column, \
                      owner = EXCLUDED.owner, \
                      description = EXCLUDED.description, \
                      systemic = EXCLUDED.systemic, \
                      active = EXCLUDED.active, \
                      updated_at = now() \
               RETURNING id";
    let rule_id: Uuid = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(rule.key)
        .bind(rule.kind)
        .bind(rule.target_table)
        .bind(rule.target_column)
        .bind(rule.owner)
        .bind(rule.description)
        .bind(rule.systemic)
        .bind(rule.active)
        .bind(rule.created_by)
        .fetch_one(&mut *conn)
        .await?;
    get_rule_tx(&mut *conn, tenant, rule_id)
        .await?
        .ok_or(DataQualityStoreError::InvalidTarget(format!(
            "rule {rule_id} disappeared after upsert"
        )))
}

/// Append the next threshold version of a rule (the `metric_threshold` pattern: an edit is a
/// new row, never an update). `evidence_incident_id` is the breach that justified a looser one.
#[allow(clippy::too_many_arguments)]
pub async fn insert_threshold_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rule_id: Uuid,
    comparison: &str,
    threshold_value: f64,
    note: &str,
    evidence_incident_id: Option<Uuid>,
    actor: Option<Uuid>,
) -> Result<ThresholdRecord, DataQualityStoreError> {
    let sql = "INSERT INTO data_quality_threshold \
                   (tenant_id, rule_id, version, comparison, threshold_value, note, created_by, \
                    evidence_incident_id) \
               SELECT $1, $2, coalesce(max(version), 0) + 1, $3, $4, $5, $6, $7 \
                 FROM data_quality_threshold \
                WHERE tenant_id = $1 AND rule_id = $2 \
               RETURNING id, rule_id, version, comparison, threshold_value, note, created_at";
    sqlx::query_as::<_, ThresholdRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(rule_id)
        .bind(comparison)
        .bind(threshold_value)
        .bind(note)
        .bind(actor)
        .bind(evidence_incident_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| match error {
            sqlx::Error::Database(ref db) if db.is_unique_violation() => {
                DataQualityStoreError::Conflict
            }
            other => DataQualityStoreError::Database(other),
        })
}

fn is_identifier(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 63
        && bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
}

fn quote_identifier(value: &str) -> String {
    format!("\"{value}\"")
}

/// Compute a rule's measure from the target table's rows in SQL, at read time. Nothing is
/// stored: every call aggregates the current rows. Returns the measured value.
pub async fn measure_rule_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rule: &QualityRuleRecord,
) -> Result<f64, DataQualityStoreError> {
    if !is_identifier(&rule.target_table) {
        return Err(DataQualityStoreError::InvalidTarget(format!(
            "rule {} names an invalid target table {:?}",
            rule.key, rule.target_table
        )));
    }
    if let Some(column) = rule.target_column.as_deref()
        && !is_identifier(column)
    {
        return Err(DataQualityStoreError::InvalidTarget(format!(
            "rule {} names an invalid target column {:?}",
            rule.key, column
        )));
    }

    let table_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS ( \
             SELECT 1 FROM information_schema.tables \
              WHERE table_schema = current_schema() AND table_name = $1)",
    )
    .bind(&rule.target_table)
    .fetch_one(&mut *conn)
    .await?;
    if !table_exists {
        return Err(DataQualityStoreError::InvalidTarget(format!(
            "rule {} targets table {:?}, which is not in the record schema",
            rule.key, rule.target_table
        )));
    }

    let tenant_scoped: bool = sqlx::query_scalar(
        "SELECT EXISTS ( \
             SELECT 1 FROM information_schema.columns \
              WHERE table_schema = current_schema() \
                AND table_name = $1 AND column_name = 'tenant_id')",
    )
    .bind(&rule.target_table)
    .fetch_one(&mut *conn)
    .await?;

    let table = quote_identifier(&rule.target_table);
    let (aggregate, needed_column) = match rule.kind.as_str() {
        "not_null" => {
            let column = rule.target_column.as_deref().ok_or_else(|| {
                DataQualityStoreError::InvalidTarget(format!(
                    "rule {} is not_null but names no column",
                    rule.key
                ))
            })?;
            (
                format!(
                    "SELECT count(*) FILTER (WHERE {} IS NULL)::double precision",
                    quote_identifier(column)
                ),
                Some(column),
            )
        }
        "unique" => {
            let column = rule.target_column.as_deref().ok_or_else(|| {
                DataQualityStoreError::InvalidTarget(format!(
                    "rule {} is unique but names no column",
                    rule.key
                ))
            })?;
            let quoted = quote_identifier(column);
            (
                format!("SELECT (count({quoted}) - count(DISTINCT {quoted}))::double precision"),
                Some(column),
            )
        }
        "row_count" => ("SELECT count(*)::double precision".to_owned(), None),
        other => {
            return Err(DataQualityStoreError::InvalidTarget(format!(
                "rule {} has unknown kind {other:?}",
                rule.key
            )));
        }
    };

    if let Some(column) = needed_column {
        let column_exists: bool = sqlx::query_scalar(
            "SELECT EXISTS ( \
                 SELECT 1 FROM information_schema.columns \
                  WHERE table_schema = current_schema() \
                    AND table_name = $1 AND column_name = $2)",
        )
        .bind(&rule.target_table)
        .bind(column)
        .fetch_one(&mut *conn)
        .await?;
        if !column_exists {
            return Err(DataQualityStoreError::InvalidTarget(format!(
                "rule {} targets column {}.{}, which is not in the record schema",
                rule.key, rule.target_table, column
            )));
        }
    }

    let filter = if tenant_scoped {
        " WHERE tenant_id = $1"
    } else {
        ""
    };
    let sql = format!("{aggregate} FROM {table}{filter}");
    let mut query = sqlx::query_scalar::<_, f64>(AssertSqlSafe(sql));
    if tenant_scoped {
        query = query.bind(tenant.as_uuid());
    }
    let value = query.fetch_one(&mut *conn).await?;
    Ok(value)
}

fn incident_sql() -> String {
    format!("SELECT {INCIDENT_COLUMNS} FROM data_incident")
}

/// Record one incident.
pub async fn insert_incident_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    incident: NewIncident<'_>,
) -> Result<IncidentRecord, DataQualityStoreError> {
    let sql = format!(
        "INSERT INTO data_incident \
             (tenant_id, rule_id, kind, title, detail, owner, severity, systemic, evidence, \
              project_register_item_id, kata_id, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
         RETURNING {INCIDENT_COLUMNS}"
    );
    let row = sqlx::query_as::<_, IncidentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(incident.rule_id)
        .bind(incident.kind)
        .bind(incident.title)
        .bind(incident.detail)
        .bind(incident.owner)
        .bind(incident.severity)
        .bind(incident.systemic)
        .bind(incident.evidence)
        .bind(incident.project_register_item_id)
        .bind(incident.kata_id)
        .bind(incident.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// The open incident for a rule, when a breach was already recorded.
pub async fn find_open_incident_for_rule_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rule_id: Uuid,
) -> Result<Option<IncidentRecord>, DataQualityStoreError> {
    let sql = format!(
        "{} WHERE tenant_id = $1 AND rule_id = $2 AND status = 'open' \
         ORDER BY created_at DESC, id DESC LIMIT 1",
        incident_sql()
    );
    let row = sqlx::query_as::<_, IncidentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(rule_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// One incident by id in the tenant.
pub async fn get_incident_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    incident_id: Uuid,
) -> Result<Option<IncidentRecord>, DataQualityStoreError> {
    let sql = format!("{} WHERE tenant_id = $1 AND id = $2", incident_sql());
    let row = sqlx::query_as::<_, IncidentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(incident_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// List incidents, optionally narrowed by status, systemic flag and rule.
pub async fn list_incidents_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    systemic: Option<bool>,
    rule_id: Option<Uuid>,
) -> Result<Vec<IncidentRecord>, DataQualityStoreError> {
    let sql = format!(
        "{} WHERE tenant_id = $1 \
            AND ($2::text IS NULL OR status = $2) \
            AND ($3::boolean IS NULL OR systemic = $3) \
            AND ($4::uuid IS NULL OR rule_id = $4) \
          ORDER BY created_at DESC, id DESC",
        incident_sql()
    );
    let rows = sqlx::query_as::<_, IncidentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(systemic)
        .bind(rule_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Close an open incident with its resolution and optional improvement/programme links.
///
/// `improvement_baseline_id` is recorded in the incident's evidence object (the
/// `improvement_baseline_id` key validated by migration 0252's trigger as a same-tenant
/// `improvement_baseline` row); an existing link is preserved.
#[allow(clippy::too_many_arguments)]
pub async fn close_incident_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    incident_id: Uuid,
    resolution: &str,
    closed_by: Uuid,
    kata_id: Option<Uuid>,
    project_register_item_id: Option<Uuid>,
    improvement_baseline_id: Option<Uuid>,
) -> Result<Option<IncidentRecord>, DataQualityStoreError> {
    let sql = format!(
        "UPDATE data_incident \
            SET status = 'closed', \
                resolution = $3, \
                closed_by = $4, \
                closed_at = now(), \
                kata_id = COALESCE($5::uuid, kata_id), \
                project_register_item_id = COALESCE($6::uuid, project_register_item_id), \
                evidence = CASE WHEN $7::text IS NULL THEN evidence \
                                ELSE jsonb_set(evidence, '{{improvement_baseline_id}}', \
                                               to_jsonb($7::text), true) END, \
                updated_at = now() \
          WHERE tenant_id = $1 AND id = $2 \
          RETURNING {INCIDENT_COLUMNS}"
    );
    let baseline_text = improvement_baseline_id.map(|id| id.to_string());
    let row = sqlx::query_as::<_, IncidentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(incident_id)
        .bind(resolution)
        .bind(closed_by)
        .bind(kata_id)
        .bind(project_register_item_id)
        .bind(baseline_text)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Whether a kata exists in the tenant (the link a systemic incident must name).
pub async fn kata_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
) -> Result<bool, DataQualityStoreError> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM kata WHERE tenant_id = $1 AND id = $2)")
            .bind(tenant.as_uuid())
            .bind(kata_id)
            .fetch_one(&mut *conn)
            .await?;
    Ok(exists)
}

/// Whether an improvement baseline exists in the tenant (the C1 improvement-loop link a
/// systemic data incident may name, H3-D2).
pub async fn improvement_baseline_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    baseline_id: Uuid,
) -> Result<bool, DataQualityStoreError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM improvement_baseline WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(baseline_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(exists)
}

/// Whether a project register item exists in the tenant.
pub async fn project_register_item_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    item_id: Uuid,
) -> Result<bool, DataQualityStoreError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project_register_item WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(item_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(exists)
}
