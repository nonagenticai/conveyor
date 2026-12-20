//! Timecoded annotations on run stages (#1822 U4).
//!
//! One row per annotation on a `run_step` (a run stage). Every query filters the caller's
//! tenant; a terminal annotation (`applied`, `dismissed`) never changes again. The timecode rule
//! lives in the action: this module exposes the stage an annotation binds to and the duration of
//! the run's own successful `media.probe_video` result, so the action validates against the
//! record rather than an assumed stage length.

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::version_of;

/// Why an annotation read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum AnnotationStoreError {
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The row is not open; a terminal annotation never changes.
    #[error("the annotation is {state}; only an open annotation can be {transition}")]
    NotOpen {
        /// The state the row holds now.
        state: String,
        /// What was attempted (`applied`, `dismissed`, `edited`).
        transition: &'static str,
    },
    /// Only the author may edit the body.
    #[error("only the annotation's author may edit it")]
    NotAuthor,
    /// The row moved; the caller's precondition is stale.
    #[error("the row is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One annotation row.
#[derive(Clone, Debug)]
pub struct AnnotationRecord {
    /// The row id.
    pub id: Uuid,
    /// The run the annotated stage belongs to; `None` once `run.prune` detaches the row.
    pub run_id: Option<Uuid>,
    /// The annotated run stage (`run_step`); `None` once `run.prune` detaches the row.
    pub run_step_id: Option<Uuid>,
    /// The author.
    pub author_id: Uuid,
    /// The annotation text.
    pub body: String,
    /// The moment in the video, in milliseconds.
    pub timecode_ms: Option<i64>,
    /// `open | applied | dismissed`.
    pub state: String,
    /// The resolution reference an applied annotation carries.
    pub resolution_ref: Option<String>,
    /// The reason a dismissed annotation carries.
    pub dismiss_reason: Option<String>,
    /// The If-Match version.
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
struct AnnotationRow {
    id: Uuid,
    run_id: Option<Uuid>,
    run_step_id: Option<Uuid>,
    author_id: Uuid,
    body: String,
    timecode_ms: Option<i64>,
    state: String,
    resolution_ref: Option<String>,
    dismiss_reason: Option<String>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<AnnotationRow> for AnnotationRecord {
    fn from(row: AnnotationRow) -> Self {
        Self {
            id: row.id,
            run_id: row.run_id,
            run_step_id: row.run_step_id,
            author_id: row.author_id,
            body: row.body,
            timecode_ms: row.timecode_ms,
            state: row.state,
            resolution_ref: row.resolution_ref,
            dismiss_reason: row.dismiss_reason,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const ANNOTATION_COLUMNS: &str = "id, run_id, run_step_id, author_id, body, timecode_ms, state, \
                                  resolution_ref, dismiss_reason, version, created_at, updated_at";

/// The stage an annotation binds to.
#[derive(Clone, Debug)]
pub struct RunStage {
    /// The run the stage belongs to.
    pub run_id: Uuid,
    /// The action the stage invokes.
    pub action: String,
    /// `queued | running | succeeded | failed | skipped`.
    pub status: String,
}

/// Read the run stage a `run_step` id names, in the caller's tenant.
pub async fn run_stage_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_step_id: Uuid,
) -> Result<Option<RunStage>, AnnotationStoreError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        run_id: Uuid,
        action: String,
        status: String,
    }
    let row: Option<Row> = sqlx::query_as(
        "SELECT run_id, action, status FROM run_step WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_step_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|row| RunStage {
        run_id: row.run_id,
        action: row.action,
        status: row.status,
    }))
}

/// The duration in seconds of the run's newest successful `media.probe_video` output.
///
/// The executor's probe result carries `duration_seconds` (`apps/media/src/ffmpeg/probe.rs`,
/// `summarise`); the fallbacks cover a caller that stored the raw `duration` or wrapped the
/// result under `output`. An absent or unparseable duration is `None`, never zero.
pub async fn probe_duration_seconds_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<f64>, AnnotationStoreError> {
    #[derive(sqlx::FromRow)]
    struct Row {
        output: Value,
    }
    let row: Option<Row> = sqlx::query_as(
        "SELECT output FROM run_step
          WHERE tenant_id = $1 AND run_id = $2
            AND action = 'media.probe_video' AND status = 'succeeded'
          ORDER BY position DESC, attempt DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.and_then(|row| duration_from_output(&row.output)))
}

fn duration_from_output(output: &Value) -> Option<f64> {
    let value = output
        .get("duration_seconds")
        .or_else(|| output.get("duration"))
        .or_else(|| {
            output
                .get("output")
                .and_then(|inner| inner.get("duration_seconds"))
        })?;
    let seconds = value.as_f64()?;
    (seconds.is_finite() && seconds >= 0.0).then_some(seconds)
}

/// An annotation to create.
#[derive(Clone, Debug)]
pub struct NewAnnotation {
    /// The run the stage belongs to.
    pub run_id: Uuid,
    /// The annotated stage.
    pub run_step_id: Uuid,
    /// The author.
    pub author_id: Uuid,
    /// The annotation text.
    pub body: String,
    /// The moment in the video, in milliseconds.
    pub timecode_ms: Option<i64>,
}

/// Insert an annotation inside the caller's transaction.
pub async fn create_annotation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewAnnotation,
) -> Result<AnnotationRecord, AnnotationStoreError> {
    let sql = format!(
        "INSERT INTO run_annotation
             (tenant_id, run_id, run_step_id, author_id, body, timecode_ms)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {ANNOTATION_COLUMNS}"
    );
    let row: AnnotationRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.run_id)
        .bind(input.run_step_id)
        .bind(input.author_id)
        .bind(&input.body)
        .bind(input.timecode_ms)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one annotation inside the caller's tenant; another tenant's id is `None`.
pub async fn get_annotation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<AnnotationRecord>, AnnotationStoreError> {
    let sql =
        format!("SELECT {ANNOTATION_COLUMNS} FROM run_annotation WHERE tenant_id = $1 AND id = $2");
    let row: Option<AnnotationRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Every annotation on one stage, oldest first.
pub async fn list_stage_annotations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_step_id: Uuid,
) -> Result<Vec<AnnotationRecord>, AnnotationStoreError> {
    let sql = format!(
        "SELECT {ANNOTATION_COLUMNS} FROM run_annotation
          WHERE tenant_id = $1 AND run_step_id = $2
          ORDER BY created_at, id"
    );
    let rows: Vec<AnnotationRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_step_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Every annotation on one run, oldest first.
pub async fn list_run_annotations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Vec<AnnotationRecord>, AnnotationStoreError> {
    let sql = format!(
        "SELECT {ANNOTATION_COLUMNS} FROM run_annotation
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at, id"
    );
    let rows: Vec<AnnotationRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Lock one annotation inside the caller's transaction, or `404`.
async fn lock_annotation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<AnnotationRecord, AnnotationStoreError> {
    let sql = format!(
        "SELECT {ANNOTATION_COLUMNS} FROM run_annotation
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE"
    );
    let row: Option<AnnotationRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(Into::into)
        .ok_or(AnnotationStoreError::NotFound("such annotation"))
}

/// Edit an open annotation's body; only its author may, and a terminal row never changes.
pub async fn update_annotation_body_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    author_id: Uuid,
    body: &str,
) -> Result<AnnotationRecord, AnnotationStoreError> {
    let current = lock_annotation_tx(&mut *conn, tenant, id).await?;
    if current.author_id != author_id {
        return Err(AnnotationStoreError::NotAuthor);
    }
    if current.state != "open" {
        return Err(AnnotationStoreError::NotOpen {
            state: current.state,
            transition: "edited",
        });
    }
    let sql = format!(
        "UPDATE run_annotation
            SET body = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {ANNOTATION_COLUMNS}"
    );
    let row: AnnotationRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(body)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Move an open annotation to a terminal state; a terminal row is refused by name.
pub async fn transition_annotation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    state: &'static str,
    resolution_ref: Option<&str>,
    dismiss_reason: Option<&str>,
) -> Result<AnnotationRecord, AnnotationStoreError> {
    let current = lock_annotation_tx(&mut *conn, tenant, id).await?;
    if current.state != "open" {
        return Err(AnnotationStoreError::NotOpen {
            state: current.state,
            transition: state,
        });
    }
    let sql = format!(
        "UPDATE run_annotation
            SET state = $3, resolution_ref = $4, dismiss_reason = $5,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {ANNOTATION_COLUMNS}"
    );
    let row: AnnotationRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(state)
        .bind(resolution_ref)
        .bind(dismiss_reason)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}
