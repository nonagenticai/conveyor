#![forbid(unsafe_code)]
//! The memory-records read model and its additive lifecycle (conveyor#2671;
//! `docs/design/STUDIO-SPEC.md` § Memory).
//!
//! Records come from both `work_package_memory` (hot work-package rows) and `lesson`
//! (organisational memory). The read exposes the taxonomy, status, origin, validity and
//! supersession; a correction adds a successor (the original stays), an exclusion is an
//! append-only row with a required reason (the original stays and is kept out of recall), and a
//! validity update (`memory.record_expire`) may set `valid_until`/`valid_from` while never
//! rewriting the body or the supersession chain.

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
    /// The action targeted a derived digest row with a validity mutation.
    #[error("record {0} is a derived digest; digest rows are rebuilt, not expired")]
    DerivedDigest(Uuid),
    /// The resulting validity window would be empty or inverted (`valid_from >= valid_until`).
    #[error("record {0}: valid_from must be before valid_until")]
    InvalidValidityWindow(Uuid),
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

/// The two shared CTEs and the opening of the combined `records` CTE: the latest exclusion per
/// `(record_kind, record_id)` (`memory_record_exclusion_record_idx` supplies that order) and
/// the latest successor per `superseded_id` (`work_package_memory_supersedes_idx`).
const RECORDS_CTE_PREFIX: &str = "WITH
record_exclusions AS (
    SELECT DISTINCT ON (e.record_kind, e.record_id)
           e.record_kind, e.record_id, e.id, e.reason, e.excluded_at, e.excluded_by
      FROM memory_record_exclusion e
     WHERE e.tenant_id = $1
     ORDER BY e.record_kind, e.record_id, e.excluded_at DESC, e.id DESC
),
latest_successors AS (
    SELECT DISTINCT ON (s.supersedes_id)
           s.supersedes_id,
           s.id AS successor_id,
           -- The empty-state retirement marker is hidden from the read model. It still
           -- supersedes the retired digest (so the digest is not reported active), but its id
           -- must never be exposed as `superseded_by` (record_get on it returns None).
           (s.kind = 'digest' AND COALESCE(s.meta->>'empty', '') = 'true') AS successor_hidden
      FROM work_package_memory s
     WHERE s.tenant_id = $1
       AND s.supersedes_id IS NOT NULL
     ORDER BY s.supersedes_id, s.created_at DESC, s.id DESC
),
records AS (";

const MEMORY_TAXONOMY_SQL: &str = "CASE m.kind
            WHEN 'attempt' THEN 'observation'
            WHEN 'fact' THEN 'claim'
            WHEN 'decision' THEN 'decision'
            WHEN 'blocker' THEN 'blocker'
            WHEN 'digest' THEN 'summary'
            ELSE 'claim'
        END";

/// A lesson names its taxonomy in `meta.taxonomy` when it matches one of the seven known
/// taxonomies; anything else (including no key, or a non-object `meta`) stays
/// `lesson_candidate`. This keeps `verdict` and the other taxonomies reachable from lessons.
const LESSON_TAXONOMY_SQL: &str = "CASE
            WHEN l.meta->>'taxonomy' IN ('observation', 'claim', 'verdict',
                                         'decision', 'blocker', 'summary', 'lesson_candidate')
                THEN l.meta->>'taxonomy'
            ELSE 'lesson_candidate'
        END";

const MEMORY_STATUS_SQL: &str = "CASE
            WHEN ex.id IS NOT NULL THEN 'excluded'
            WHEN succ.successor_id IS NOT NULL THEN 'superseded'
            WHEN m.valid_until IS NOT NULL AND m.valid_until <= $2 THEN 'expired'
            WHEN m.valid_from IS NOT NULL AND m.valid_from > $2 THEN 'not_yet_valid'
            ELSE 'active'
        END";

/// An excluded lesson reports `excluded`, never its lifecycle state, so a status filter for
/// `excluded` matches it.
const LESSON_STATUS_SQL: &str = "CASE WHEN ex.id IS NOT NULL THEN 'excluded' ELSE l.state END";

const MEMORY_ARM_TEMPLATE: &str = "SELECT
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
        __TAXONOMY__ AS taxonomy,
        ex.id AS exclusion_id,
        ex.reason AS exclusion_reason,
        ex.excluded_at,
        ex.excluded_by,
        CASE WHEN succ.successor_hidden THEN NULL::uuid ELSE succ.successor_id END
            AS superseded_by,
        __STATUS__ AS status
      FROM work_package_memory m
      LEFT JOIN record_exclusions ex
        ON ex.record_kind = 'work_package_memory' AND ex.record_id = m.id
      LEFT JOIN latest_successors succ
        ON succ.supersedes_id = m.id
     WHERE m.tenant_id = $1
       -- The empty-state retirement marker is a derived digest control row (`meta.empty`),
       -- never an ordinary record. It stays in the table as history but is not surfaced.
       AND NOT (m.kind = 'digest' AND COALESCE(m.meta->>'empty', '') = 'true')
       __FILTER__";

const LESSON_ARM_TEMPLATE: &str = "SELECT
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
        __TAXONOMY__ AS taxonomy,
        ex.id AS exclusion_id,
        ex.reason AS exclusion_reason,
        ex.excluded_at,
        ex.excluded_by,
        NULL::uuid AS superseded_by,
        __STATUS__ AS status
      FROM lesson l
      LEFT JOIN record_exclusions ex
        ON ex.record_kind = 'lesson' AND ex.record_id = l.id
     WHERE l.tenant_id = $1
       __FILTER__";

fn memory_arm(filter: &str) -> String {
    MEMORY_ARM_TEMPLATE
        .replace("__TAXONOMY__", MEMORY_TAXONOMY_SQL)
        .replace("__STATUS__", MEMORY_STATUS_SQL)
        .replace("__FILTER__", filter)
}

fn lesson_arm(filter: &str) -> String {
    LESSON_ARM_TEMPLATE
        .replace("__TAXONOMY__", LESSON_TAXONOMY_SQL)
        .replace("__STATUS__", LESSON_STATUS_SQL)
        .replace("__FILTER__", filter)
}

/// The exact `memory.records_list` statement. Exposed for the EXPLAIN parity test so the plan
/// assertion runs the production SQL rather than a copy of it.
///
/// Every filter is applied inside its own UNION arm before the per-arm `ORDER BY ... LIMIT $10`;
/// the per-arm top-N is a subset of the full order so the outer `ORDER BY ... LIMIT $10` returns
/// the same page. The unfiltered arms walk their `(tenant_id, created_at DESC, id DESC)` indexes,
/// so the outer merge takes its order without sorting the union. Measured limitation on
/// PostgreSQL 19: the filtered work-package arm (card predicate set) with a selecting keyset
/// cursor — or at ~20k rows with the rows on the filtered card — is planned as
/// `work_package_memory_pkey` plus an executing `Sort (created_at DESC, id DESC)`; an extra
/// `(tenant_id, card_id, created_at DESC, id DESC)` index was tried and did not change that
/// plan. Tenant/card/kind/cursor predicates are pushed into both arms.
#[doc(hidden)]
pub fn list_records_sql() -> String {
    let memory = memory_arm(
        "AND ($3::uuid IS NULL OR m.card_id = $3)
       AND ($4::text IS NULL OR $4 = 'work_package_memory')
       AND ($7::boolean OR ex.id IS NULL)
       AND ($8::timestamptz IS NULL OR (m.created_at, m.id) < ($8, $9))",
    );
    let lesson = lesson_arm(
        "AND $3::uuid IS NULL
       AND ($4::text IS NULL OR $4 = 'lesson')
       AND ($7::boolean OR ex.id IS NULL)
       AND ($8::timestamptz IS NULL OR (l.created_at, l.id) < ($8, $9))",
    );
    format!(
        "{RECORDS_CTE_PREFIX}
    (SELECT * FROM (
{memory}
    ) m_records
    WHERE ($5::text IS NULL OR taxonomy = $5)
      AND ($6::text IS NULL OR status = $6)
    ORDER BY created_at DESC, id DESC
    LIMIT $10)
    UNION ALL
    (SELECT * FROM (
{lesson}
    ) l_records
    WHERE ($5::text IS NULL OR taxonomy = $5)
      AND ($6::text IS NULL OR status = $6)
    ORDER BY created_at DESC, id DESC
    LIMIT $10)
)
{RECORD_SELECT}
 ORDER BY created_at DESC, id DESC
 LIMIT $10"
    )
}

/// The exact `memory.record_get` statement (see [`list_records_sql`]).
#[doc(hidden)]
pub fn get_record_sql() -> String {
    let memory = memory_arm("AND m.id = $3");
    let lesson = lesson_arm("AND l.id = $3");
    format!(
        "{RECORDS_CTE_PREFIX}
    {memory}
    UNION ALL
    {lesson}
)
{RECORD_SELECT}"
    )
}

/// The exact direct-successors statement (see [`list_records_sql`]).
#[doc(hidden)]
pub fn successors_sql() -> String {
    let memory = memory_arm("AND m.supersedes_id = $3");
    let lesson = lesson_arm("AND false");
    format!(
        "{RECORDS_CTE_PREFIX}
    {memory}
    UNION ALL
    {lesson}
)
{RECORD_SELECT}
 ORDER BY created_at DESC, id DESC"
    )
}

const RECORD_SELECT: &str = "SELECT record_kind, id, card_id, project_id, run_id, capability_id, \
    kind, source, body, meta, supersedes_id, supersedes_reason, valid_from, valid_until, \
    created_at, updated_at, evidence, version, taxonomy, status, exclusion_id, \
    exclusion_reason, excluded_at, excluded_by, superseded_by FROM records";

/// One page of records, newest first, with status derived as of the caller's clock.
pub async fn list_records_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &MemoryRecordFilter,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<MemoryRecordRow>, sqlx::Error> {
    list_records_as_of_tx(conn, tenant, filter, cursor, limit, Utc::now()).await
}

/// One page of records as of an explicit timestamp (status: active, superseded, excluded,
/// expired, not_yet_valid).
pub async fn list_records_as_of_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &MemoryRecordFilter,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
    as_of: DateTime<Utc>,
) -> Result<Vec<MemoryRecordRow>, sqlx::Error> {
    let sql = list_records_sql();
    let rows: Vec<RecordSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(as_of)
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

/// One record by id, from either memory table, with status derived as of the caller's clock.
pub async fn get_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<MemoryRecordRow>, sqlx::Error> {
    get_record_as_of_tx(conn, tenant, id, Utc::now()).await
}

/// One record by id as of an explicit timestamp.
pub async fn get_record_as_of_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    as_of: DateTime<Utc>,
) -> Result<Option<MemoryRecordRow>, sqlx::Error> {
    let sql = get_record_sql();
    let row: Option<RecordSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(as_of)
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
    let sql = successors_sql();
    let rows: Vec<RecordSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(Utc::now())
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(RecordSqlRow::into_record).collect())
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

/// Update a work-package memory row's validity window (`valid_until`, and `valid_from` when
/// supplied). Updating validity is allowed under the append-only body/supersession rules: the
/// body, kind, source and supersession chain are never rewritten. The required reason is kept in
/// `meta.expiry_reason` and returned in the caller's audit event.
///
/// A derived digest row is refused ([`MemoryRecordError::DerivedDigest`]): digest rows are
/// rebuilt or retired, not given a validity window. An explicit `valid_from` at or after
/// `valid_until` is always refused as [`MemoryRecordError::InvalidValidityWindow`], even on a
/// fresh row. When `valid_from` is omitted on a row whose stored `valid_until` is unset and
/// whose stored start is not before the new `valid_until` (a fresh row's first retroactive
/// expiry), the stored start is clamped to `valid_until` — an empty `[T, T)` window (reported
/// `expired` once `T` is not in the future; a future start reads `not_yet_valid` until then) —
/// rather than storing an inverted window. A row that already has a stored `valid_until` is
/// guarded: an effective start at or after `valid_until` is refused as
/// [`MemoryRecordError::InvalidValidityWindow`].
pub async fn expire_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record_id: Uuid,
    valid_until: DateTime<Utc>,
    valid_from: Option<DateTime<Utc>>,
    reason: &str,
) -> Result<MemoryRecordRow, MemoryRecordError> {
    // Lock the current row and read its kind and stored window so the effective `valid_from`
    // (the input's when supplied, otherwise the stored one the UPDATE would keep) can be checked
    // against the new `valid_until`. Without this, a second expiry that omits `valid_from` after
    // an earlier future `valid_from` stored an inverted window (`valid_from >= valid_until`). An
    // explicit `valid_from >= valid_until` is always refused, on a fresh row too. When
    // `valid_from` is omitted and the row already has a stored `valid_until`, an effective start
    // at or after `valid_until` is refused; a fresh row's first retroactive expiry (`valid_until`
    // in the past, the `expired` path existing callers rely on) is clamped to the empty window
    // instead.
    let current: Option<(String, DateTime<Utc>, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT kind, COALESCE(valid_from, created_at), valid_until
           FROM work_package_memory
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(record_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((kind, stored_valid_from, stored_valid_until)) = current else {
        let lesson: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM lesson WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(record_id)
                .fetch_optional(&mut *conn)
                .await?;
        if lesson.is_some() {
            return Err(MemoryRecordError::NotAWorkPackageRecord(record_id));
        }
        return Err(MemoryRecordError::NotFound(record_id));
    };
    if kind == "digest" {
        return Err(MemoryRecordError::DerivedDigest(record_id));
    }
    if let Some(from) = valid_from {
        if from >= valid_until {
            return Err(MemoryRecordError::InvalidValidityWindow(record_id));
        }
    } else if stored_valid_until.is_some() && stored_valid_from >= valid_until {
        return Err(MemoryRecordError::InvalidValidityWindow(record_id));
    }
    let bound_valid_from = match valid_from {
        Some(from) => Some(from),
        None if stored_valid_until.is_none() && stored_valid_from >= valid_until => {
            Some(valid_until)
        }
        None => None,
    };
    sqlx::query(
        "UPDATE work_package_memory
            SET valid_until = $3,
                valid_from = COALESCE($4::timestamptz, valid_from),
                meta = CASE WHEN jsonb_typeof(meta) = 'object'
                            THEN meta || jsonb_build_object('expiry_reason', $5::text)
                            ELSE jsonb_build_object('expiry_reason', $5::text)
                       END
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(record_id)
    .bind(valid_until)
    .bind(bound_valid_from)
    .bind(reason.trim())
    .execute(&mut *conn)
    .await?;
    let record = get_record_as_of_tx(&mut *conn, tenant, record_id, Utc::now())
        .await?
        .ok_or(MemoryRecordError::NotFound(record_id))?;
    Ok(record)
}
