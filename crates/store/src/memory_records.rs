#![forbid(unsafe_code)]
//! The memory-records read model and its additive lifecycle (conveyor#2671;
//! `docs/design/STUDIO-SPEC.md` § Memory).
//!
//! Records come from both `work_package_memory` (hot work-package rows) and `lesson`
//! (organisational memory). The read exposes the taxonomy, status, origin, validity and
//! supersession; a correction adds a successor (the original stays) and an exclusion is an
//! append-only row with a required reason (the original stays and is kept out of recall).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

/// The filter a `memory.records_list` call may apply.
#[derive(Clone, Debug, Default)]
pub struct MemoryRecordFilter {
    /// Restrict to one card's work-package records.
    pub card_id: Option<Uuid>,
    /// `work_package_memory | lesson`.
    pub record_kind: Option<String>,
    /// `observation | claim | verdict | decision | blocker | summary | lesson_candidate`.
    pub taxonomy: Option<String>,
    /// The derived status filter.
    pub status: Option<String>,
    /// Whether excluded records are returned (with their exclusion detail).
    pub include_excluded: bool,
}

/// The latest exclusion recorded for a record.
#[derive(Clone, Debug, FromRow)]
pub struct ExclusionRow {
    /// Row id.
    pub id: Uuid,
    /// `work_package_memory | lesson`.
    pub record_kind: String,
    /// The excluded record.
    pub record_id: Uuid,
    /// The required reason.
    pub reason: String,
    /// The principal that excluded it, when known.
    pub excluded_by: Option<Uuid>,
    /// When the exclusion was recorded.
    pub excluded_at: DateTime<Utc>,
}

/// One memory record as the read model returns it.
#[derive(Clone, Debug)]
pub struct MemoryRecordRow {
    /// Row id.
    pub id: Uuid,
    /// `work_package_memory | lesson`.
    pub record_kind: String,
    /// The work package, for a memory row.
    pub card_id: Option<Uuid>,
    /// The project, for a memory row.
    pub project_id: Option<Uuid>,
    /// The run that learned it, when any.
    pub run_id: Option<Uuid>,
    /// The capability under which it was learned, when any.
    pub capability_id: Option<Uuid>,
    /// The raw memory kind (`fact | attempt | decision | blocker | digest`), when a memory row.
    pub kind: Option<String>,
    /// The raw source (`agent | human | system | retro | propose | execution`).
    pub source: Option<String>,
    /// The text (memory body or lesson statement).
    pub body: String,
    /// The taxonomy (`observation | claim | verdict | decision | blocker | summary |
    /// lesson_candidate`).
    pub taxonomy: String,
    /// The lifecycle status.
    pub status: String,
    /// Structured provenance.
    pub origin: Value,
    /// Validity start.
    pub valid_from: DateTime<Utc>,
    /// Validity end, when limited.
    pub valid_until: Option<DateTime<Utc>>,
    /// The row this one supersedes, when any.
    pub supersedes_id: Option<Uuid>,
    /// Why the successor superseded the original, when recorded.
    pub supersedes_reason: Option<String>,
    /// The latest row that supersedes this one, when any.
    pub superseded_by: Option<Uuid>,
    /// The latest exclusion, when excluded.
    pub exclusion: Option<ExclusionRow>,
    /// The lesson evidence array, when a lesson.
    pub evidence: Option<Value>,
    /// The raw stored metadata.
    pub meta: Value,
    /// The lesson version, when a lesson.
    pub version: Option<i64>,
    /// When recorded.
    pub created_at: DateTime<Utc>,
    /// When last changed (lesson updates; memory rows use `created_at`).
    pub updated_at: DateTime<Utc>,
}

/// Why a record read or lifecycle write failed.
#[derive(Debug, thiserror::Error)]
pub enum MemoryRecordError {
    /// No such record in this tenant.
    #[error("no memory record {0} in this tenant")]
    NotFound(Uuid),
    /// The action targeted a lesson with a work-package-memory operation.
    #[error("record {0} is a lesson; lessons use the lesson lifecycle")]
    NotAWorkPackageRecord(Uuid),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(FromRow)]
struct RecordSqlRow {
    record_kind: String,
    id: Uuid,
    card_id: Option<Uuid>,
    project_id: Option<Uuid>,
    run_id: Option<Uuid>,
    capability_id: Option<Uuid>,
    kind: Option<String>,
    source: Option<String>,
    body: String,
    meta: Value,
    supersedes_id: Option<Uuid>,
    supersedes_reason: Option<String>,
    valid_from: DateTime<Utc>,
    valid_until: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    evidence: Option<Value>,
    version: Option<i64>,
    taxonomy: String,
    status: String,
    exclusion_id: Option<Uuid>,
    exclusion_reason: Option<String>,
    excluded_at: Option<DateTime<Utc>>,
    excluded_by: Option<Uuid>,
    superseded_by: Option<Uuid>,
}

impl RecordSqlRow {
    fn into_record(self) -> MemoryRecordRow {
        let exclusion = match (self.exclusion_id, self.exclusion_reason, self.excluded_at) {
            (Some(id), Some(reason), Some(excluded_at)) => Some(ExclusionRow {
                id,
                record_kind: self.record_kind.clone(),
                record_id: self.id,
                reason,
                excluded_by: self.excluded_by,
                excluded_at,
            }),
            _ => None,
        };
        let origin_kind = match self.record_kind.as_str() {
            "lesson" => "lesson",
            _ => "work_package_memory",
        };
        let mut origin = serde_json::Map::new();
        origin.insert("kind".to_owned(), Value::String(origin_kind.to_owned()));
        if let Some(card_id) = self.card_id {
            origin.insert("card_id".to_owned(), Value::String(card_id.to_string()));
        }
        if let Some(project_id) = self.project_id {
            origin.insert(
                "project_id".to_owned(),
                Value::String(project_id.to_string()),
            );
        }
        if let Some(run_id) = self.run_id {
            origin.insert("run_id".to_owned(), Value::String(run_id.to_string()));
        }
        if let Some(capability_id) = self.capability_id {
            origin.insert(
                "capability_id".to_owned(),
                Value::String(capability_id.to_string()),
            );
        }
        if let Some(source) = &self.source {
            origin.insert("source".to_owned(), Value::String(source.clone()));
        }
        MemoryRecordRow {
            id: self.id,
            record_kind: self.record_kind,
            card_id: self.card_id,
            project_id: self.project_id,
            run_id: self.run_id,
            capability_id: self.capability_id,
            kind: self.kind,
            source: self.source,
            body: self.body,
            taxonomy: self.taxonomy,
            status: self.status,
            origin: Value::Object(origin),
            valid_from: self.valid_from,
            valid_until: self.valid_until,
            supersedes_id: self.supersedes_id,
            supersedes_reason: self.supersedes_reason,
            superseded_by: self.superseded_by,
            exclusion,
            evidence: self.evidence,
            meta: self.meta,
            version: self.version,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

const RECORDS_CTE: &str = "WITH records AS (
    SELECT
        'work_package_memory'::text AS record_kind,
        m.id,
        m.card_id,
        m.project_id,
        m.run_id,
        m.capability_id,
        m.kind AS kind,
        m.source AS source,
        m.body AS body,
        m.meta AS meta,
        m.supersedes_id,
        m.supersedes_reason,
        COALESCE(m.valid_from, m.created_at) AS valid_from,
        m.valid_until,
        m.created_at,
        m.created_at AS updated_at,
        NULL::jsonb AS evidence,
        NULL::bigint AS version,
        CASE m.kind
            WHEN 'attempt' THEN 'observation'
            WHEN 'fact' THEN 'claim'
            WHEN 'decision' THEN 'decision'
            WHEN 'blocker' THEN 'blocker'
            WHEN 'digest' THEN 'summary'
            ELSE 'claim'
        END AS taxonomy,
        ex.id AS exclusion_id,
        ex.reason AS exclusion_reason,
        ex.excluded_at,
        ex.excluded_by,
        (SELECT s.id
           FROM work_package_memory s
          WHERE s.tenant_id = m.tenant_id AND s.supersedes_id = m.id
          ORDER BY s.created_at DESC, s.id DESC
          LIMIT 1) AS superseded_by,
        CASE
            WHEN ex.id IS NOT NULL THEN 'excluded'
            WHEN EXISTS (
                SELECT 1 FROM work_package_memory s
                 WHERE s.tenant_id = m.tenant_id AND s.supersedes_id = m.id
            ) THEN 'superseded'
            ELSE 'active'
        END AS status
      FROM work_package_memory m
      LEFT JOIN LATERAL (
          SELECT e.id, e.reason, e.excluded_at, e.excluded_by
            FROM memory_record_exclusion e
           WHERE e.tenant_id = m.tenant_id
             AND e.record_kind = 'work_package_memory'
             AND e.record_id = m.id
           ORDER BY e.excluded_at DESC, e.id DESC
           LIMIT 1
      ) ex ON true
     WHERE m.tenant_id = $1
    UNION ALL
    SELECT
        'lesson'::text AS record_kind,
        l.id,
        NULL::uuid AS card_id,
        NULL::uuid AS project_id,
        NULL::uuid AS run_id,
        NULL::uuid AS capability_id,
        NULL::text AS kind,
        l.source AS source,
        l.statement AS body,
        l.meta AS meta,
        NULL::uuid AS supersedes_id,
        NULL::text AS supersedes_reason,
        l.created_at AS valid_from,
        NULL::timestamptz AS valid_until,
        l.created_at,
        l.updated_at,
        l.evidence,
        l.version,
        'lesson_candidate'::text AS taxonomy,
        ex.id AS exclusion_id,
        ex.reason AS exclusion_reason,
        ex.excluded_at,
        ex.excluded_by,
        NULL::uuid AS superseded_by,
        l.state AS status
      FROM lesson l
      LEFT JOIN LATERAL (
          SELECT e.id, e.reason, e.excluded_at, e.excluded_by
            FROM memory_record_exclusion e
           WHERE e.tenant_id = l.tenant_id
             AND e.record_kind = 'lesson'
             AND e.record_id = l.id
           ORDER BY e.excluded_at DESC, e.id DESC
           LIMIT 1
      ) ex ON true
     WHERE l.tenant_id = $1
)";

const RECORD_SELECT: &str = "SELECT record_kind, id, card_id, project_id, run_id, capability_id, \
    kind, source, body, meta, supersedes_id, supersedes_reason, valid_from, valid_until, \
    created_at, updated_at, evidence, version, taxonomy, status, exclusion_id, \
    exclusion_reason, excluded_at, excluded_by, superseded_by FROM records";

/// One page of records, newest first.
pub async fn list_records_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &MemoryRecordFilter,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<MemoryRecordRow>, sqlx::Error> {
    let sql = format!(
        "{RECORDS_CTE}
         {RECORD_SELECT}
          WHERE ($2::uuid IS NULL OR card_id = $2)
            AND ($3::text IS NULL OR record_kind = $3)
            AND ($4::text IS NULL OR taxonomy = $4)
            AND ($5::text IS NULL OR status = $5)
            AND ($6::boolean OR exclusion_id IS NULL)
            AND ($7::timestamptz IS NULL OR (created_at, id) < ($7, $8))
          ORDER BY created_at DESC, id DESC
          LIMIT $9"
    );
    let rows: Vec<RecordSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(filter.card_id)
        .bind(filter.record_kind.as_deref())
        .bind(filter.taxonomy.as_deref())
        .bind(filter.status.as_deref())
        .bind(filter.include_excluded)
        .bind(cursor.map(|c| c.0))
        .bind(cursor.map(|c| c.1))
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(RecordSqlRow::into_record).collect())
}

/// One record by id, from either memory table.
pub async fn get_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<MemoryRecordRow>, sqlx::Error> {
    let sql = format!("{RECORDS_CTE} {RECORD_SELECT} WHERE id = $2");
    let row: Option<RecordSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(RecordSqlRow::into_record))
}

/// Every direct successor of a work-package memory row, newest first.
pub async fn successors_of_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Vec<MemoryRecordRow>, sqlx::Error> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM work_package_memory
          WHERE tenant_id = $1 AND supersedes_id = $2
          ORDER BY created_at DESC, id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let mut out = Vec::with_capacity(ids.len());
    for child_id in ids {
        if let Some(record) = get_record_tx(&mut *conn, tenant, child_id).await? {
            out.push(record);
        }
    }
    Ok(out)
}

/// Record an exclusion with its required reason; the original row is left untouched.
pub async fn exclude_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record_id: Uuid,
    reason: &str,
    excluded_by: Option<Uuid>,
) -> Result<ExclusionRow, MemoryRecordError> {
    let memory: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM work_package_memory WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(record_id)
            .fetch_optional(&mut *conn)
            .await?;
    let record_kind = if memory.is_some() {
        "work_package_memory"
    } else {
        let lesson: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM lesson WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(record_id)
                .fetch_optional(&mut *conn)
                .await?;
        if lesson.is_none() {
            return Err(MemoryRecordError::NotFound(record_id));
        }
        "lesson"
    };
    let row: ExclusionRow = sqlx::query_as(
        "INSERT INTO memory_record_exclusion
             (tenant_id, record_kind, record_id, reason, excluded_by)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, record_kind, record_id, reason, excluded_by, excluded_at",
    )
    .bind(tenant.as_uuid())
    .bind(record_kind)
    .bind(record_id)
    .bind(reason.trim())
    .bind(excluded_by)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row)
}

/// The work-package memory row a successor is being added to, when it is one.
pub async fn work_package_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<MemoryRecordRow, MemoryRecordError> {
    let record = get_record_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(MemoryRecordError::NotFound(id))?;
    if record.record_kind != "work_package_memory" {
        return Err(MemoryRecordError::NotAWorkPackageRecord(id));
    }
    Ok(record)
}
