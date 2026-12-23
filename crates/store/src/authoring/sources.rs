#![forbid(unsafe_code)]
//! Uploaded authoring sources: `authoring_artifact` (migration 0239, issue #3353 P1).
//!
//! One row per uploaded file: the intake it belongs to, the `document` row holding the bytes,
//! the filename/MIME/size, the ingest state (`queued|ingesting|ingested|failed`), the
//! strata_ingest job id when `documents.ingest` accepted the file, and the extracted
//! passages / topic keys the classifier reads. Every query filters `tenant_id = $1` beside the
//! FORCE RLS policy.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, FromRow, PgConnection};
use uuid::Uuid;

use super::{AuthoringStoreError, IntakeRecord};

const COLUMNS: &str = "id, intake_id, document_id, filename, mime, bytes, state, ingest_job_id, \
    topic_keys, passages, error, version, created_by, created_at, updated_at";

/// One uploaded authoring source as stored.
#[derive(Clone, Debug, FromRow)]
pub struct ArtifactRecord {
    /// The row id.
    pub id: Uuid,
    /// The intake this source belongs to.
    pub intake_id: Uuid,
    /// The `document` row holding the uploaded bytes.
    pub document_id: Uuid,
    /// The uploaded file name.
    pub filename: String,
    /// The declared MIME type.
    pub mime: String,
    /// The byte length.
    pub bytes: i64,
    /// `queued`, `ingesting`, `ingested` or `failed`.
    pub state: String,
    /// The strata_ingest job id when `documents.ingest` accepted the file.
    pub ingest_job_id: Option<Uuid>,
    /// Deterministic topic keys extracted from the passages.
    pub topic_keys: Value,
    /// Extracted passages (JSON array of strings), untrusted tenant text.
    pub passages: Value,
    /// The ingest refusal text when `state = 'failed'`.
    pub error: Option<String>,
    /// The change counter.
    pub version: i64,
    /// Who uploaded it.
    pub created_by: Option<Uuid>,
    /// Insert time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// Record one uploaded artifact in `queued` state.
#[allow(clippy::too_many_arguments)] // one argument per column of the row it writes
pub async fn artifact_insert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Option<Uuid>,
    intake_id: Uuid,
    document_id: Uuid,
    filename: &str,
    mime: &str,
    bytes: i64,
    topic_keys: &Value,
    passages: &Value,
) -> Result<ArtifactRecord, AuthoringStoreError> {
    let sql = format!(
        "INSERT INTO authoring_artifact
             (tenant_id, intake_id, document_id, filename, mime, bytes, state, topic_keys,
              passages, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, 'queued', $7, $8, $9)
         RETURNING {COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .bind(document_id)
        .bind(filename)
        .bind(mime)
        .bind(bytes)
        .bind(topic_keys)
        .bind(passages)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?)
}

/// One artifact by id in the caller's tenant.
pub async fn artifact_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ArtifactRecord>, AuthoringStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM authoring_artifact WHERE tenant_id = $1 AND id = $2");
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Every artifact of an intake, oldest first. A pure read: it never changes state.
pub async fn artifact_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    intake_id: Uuid,
) -> Result<Vec<ArtifactRecord>, AuthoringStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM authoring_artifact
          WHERE tenant_id = $1 AND intake_id = $2
          ORDER BY created_at ASC, id ASC"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Mark an artifact `ingested` with the stratum job id `documents.ingest` returned.
pub async fn artifact_mark_ingested_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    job_id: Uuid,
) -> Result<ArtifactRecord, AuthoringStoreError> {
    let sql = format!(
        "UPDATE authoring_artifact
            SET state = 'ingested', ingest_job_id = $3, error = NULL,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(job_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AuthoringStoreError::NotFound("authoring artifact"))
}

/// Mark an artifact `failed` with the refusal text; the row is kept, never deleted.
pub async fn artifact_mark_failed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    error: &str,
) -> Result<ArtifactRecord, AuthoringStoreError> {
    let detail = if error.trim().is_empty() {
        "ingest failed"
    } else {
        error
    };
    let sql = format!(
        "UPDATE authoring_artifact
            SET state = 'failed', error = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(detail)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AuthoringStoreError::NotFound("authoring artifact"))
}

/// The intake row a source upload targets, when it exists in this tenant.
pub async fn intake_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    intake_id: Uuid,
) -> Result<Option<IntakeRecord>, AuthoringStoreError> {
    super::intake_get_tx(conn, tenant, intake_id).await
}

/// Every passage text of an intake's uploaded artifacts, in artifact then passage order.
///
/// The passages are tenant-supplied untrusted text; callers fence them before a model sees
/// them and validate evidence against them verbatim.
pub async fn artifact_passages_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    intake_id: Uuid,
) -> Result<Vec<String>, AuthoringStoreError> {
    let rows = artifact_list_tx(conn, tenant, intake_id).await?;
    let mut passages = Vec::new();
    for row in rows {
        if let Some(items) = row.passages.as_array() {
            for item in items {
                match item {
                    Value::String(text) => passages.push(text.clone()),
                    Value::Object(map) => {
                        if let Some(text) = map.get("text").and_then(Value::as_str) {
                            passages.push(text.to_owned());
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(passages)
}

/// The passages/topic keys documents carry for a fast read in tests.
pub fn empty_json_array() -> Value {
    json!([])
}
