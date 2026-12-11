#![forbid(unsafe_code)]
//! App-review capture and scoring (conveyor#1992, W2V gap U6).
//!
//! Two rows make one review. `app_capture` binds one store document — a screenshot or a screen
//! recording — to the app it came from; `app_review` is the analysis run over that capture. This
//! module only persists those rows: the actions layer calls the existing `analyse.app` /
//! `analyse.assess` actions and hands the resulting `{url, findings, scorecard}` report back in
//! through [`complete_review_tx`].
//!
//! A review starts `running` and completes exactly once. [`complete_review_tx`] is a status CAS
//! (`WHERE status = 'running'`), so a second completion returns [`ReviewStoreError::Incomplete`]
//! instead of overwriting the first report.
//!
//! Both tables are ENABLE/FORCE ROW LEVEL SECURITY with `tenant_isolation` on
//! `app_current_tenant()` (the 0128/0054 pattern). Every function here also binds the tenant
//! explicitly — RLS is the backstop, not the only filter.
//!
//! Every function is `_tx`: the caller has opened the tenant-scoped transaction (CONTRACT §7).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde::Serialize;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The `app_capture` columns every read returns, in [`CaptureView`] order.
const CAPTURE_COLUMNS: &str = "id, app_identifier, document_id, media_type, created_at";

/// The `app_review` columns every read returns, in [`ReviewView`] order.
const REVIEW_COLUMNS: &str = "id, capture_id, status, scores, findings, created_at";

/// One `app_capture` row, as the caller sees it.
#[derive(Clone, Debug, Serialize)]
pub struct CaptureView {
    /// Row id.
    pub id: Uuid,
    /// The app the capture belongs to (bundle id, package name or display name).
    pub app_identifier: String,
    /// The store document holding the screenshot or recording.
    pub document_id: Uuid,
    /// The document's media type; `image/*` or `video/*` (the database CHECK is the backstop).
    pub media_type: String,
    /// When the capture was recorded.
    pub created_at: DateTime<Utc>,
}

/// The `app_capture` row as the database returns it.
#[derive(Debug, sqlx::FromRow)]
struct CaptureRow {
    id: Uuid,
    app_identifier: String,
    document_id: Uuid,
    media_type: String,
    created_at: DateTime<Utc>,
}

impl From<CaptureRow> for CaptureView {
    fn from(row: CaptureRow) -> Self {
        Self {
            id: row.id,
            app_identifier: row.app_identifier,
            document_id: row.document_id,
            media_type: row.media_type,
            created_at: row.created_at,
        }
    }
}

/// One `app_review` row, as the caller sees it.
#[derive(Clone, Debug, Serialize)]
pub struct ReviewView {
    /// Row id.
    pub id: Uuid,
    /// The capture this review analyses.
    pub capture_id: Uuid,
    /// `running` or `complete`.
    pub status: String,
    /// The report's scorecard document; `{}` until the review completes.
    pub scores: Value,
    /// The report's findings list; `[]` until the review completes.
    pub findings: Value,
    /// When the review started.
    pub created_at: DateTime<Utc>,
}

/// The `app_review` row as the database returns it.
#[derive(Debug, sqlx::FromRow)]
struct ReviewRow {
    id: Uuid,
    capture_id: Uuid,
    status: String,
    scores: Value,
    findings: Value,
    created_at: DateTime<Utc>,
}

impl From<ReviewRow> for ReviewView {
    fn from(row: ReviewRow) -> Self {
        Self {
            id: row.id,
            capture_id: row.capture_id,
            status: row.status,
            scores: row.scores,
            findings: row.findings,
            created_at: row.created_at,
        }
    }
}

/// What the app-review store refuses.
#[derive(Debug, thiserror::Error)]
pub enum ReviewStoreError {
    /// No such capture or review in this tenant.
    #[error("app capture or review {0} does not exist in this tenant")]
    NotFound(Uuid),
    /// The media type is neither `image/*` nor `video/*`.
    #[error("media type {0:?} is neither image/* nor video/*")]
    InvalidMediaType(String),
    /// The review is not `running`, so it cannot be completed.
    #[error("app review {id} is {status}, not running")]
    Incomplete {
        /// The row.
        id: Uuid,
        /// Its current status.
        status: String,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// Whether `media_type` is one this flow may inspect: a still image or a recording.
///
/// The same rule is a CHECK on `app_capture.media_type`; this copy exists so the caller gets a
/// typed refusal instead of a constraint violation.
fn is_allowed_media_type(media_type: &str) -> bool {
    media_type.starts_with("image/") || media_type.starts_with("video/")
}

/// Record one capture of an app screen, bound to a store document.
///
/// A blank `app_identifier` and an unknown `document_id` are refused by the database (the CHECK
/// and the caller's parent resolution respectively); a media type outside `image/*` / `video/*`
/// is refused here with [`ReviewStoreError::InvalidMediaType`] before the statement runs.
pub async fn create_capture_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    app_identifier: &str,
    document_id: Uuid,
    media_type: &str,
    actor: &str,
) -> Result<CaptureView, ReviewStoreError> {
    if !is_allowed_media_type(media_type) {
        return Err(ReviewStoreError::InvalidMediaType(media_type.to_owned()));
    }
    let sql = format!(
        "INSERT INTO app_capture (tenant_id, app_identifier, document_id, media_type, created_by) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING {CAPTURE_COLUMNS}"
    );
    let row = sqlx::query_as::<_, CaptureRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(app_identifier)
        .bind(document_id)
        .bind(media_type)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// One capture in this tenant, or `None`.
pub async fn get_capture_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<CaptureView>, ReviewStoreError> {
    let sql = format!("SELECT {CAPTURE_COLUMNS} FROM app_capture WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, CaptureRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(CaptureView::from))
}

/// Start a review of a capture. The row begins `running` with empty scores and findings.
///
/// The capture is resolved in the caller's tenant first (the [`parent`](crate::parent) rule); an
/// absent capture returns [`ReviewStoreError::NotFound`] rather than a foreign-key error.
pub async fn create_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capture_id: Uuid,
    actor: &str,
) -> Result<ReviewView, ReviewStoreError> {
    if get_capture_tx(&mut *conn, tenant, capture_id)
        .await?
        .is_none()
    {
        return Err(ReviewStoreError::NotFound(capture_id));
    }
    let sql = format!(
        "INSERT INTO app_review (tenant_id, capture_id, created_by) VALUES ($1, $2, $3) \
         RETURNING {REVIEW_COLUMNS}"
    );
    let row = sqlx::query_as::<_, ReviewRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(capture_id)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Complete a running review with the analysis report's scores and findings.
///
/// The write is a status CAS: only a `running` review completes, so a second completion cannot
/// overwrite the first report. An unknown id returns [`ReviewStoreError::NotFound`]; a review
/// already complete returns [`ReviewStoreError::Incomplete`], and the row is left untouched.
pub async fn complete_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    scores: Value,
    findings: Value,
) -> Result<ReviewView, ReviewStoreError> {
    let sql = format!(
        "UPDATE app_review SET \
             status = 'complete', scores = $3, findings = $4, \
             updated_at = now(), version = version + 1 \
         WHERE tenant_id = $1 AND id = $2 AND status = 'running' \
         RETURNING {REVIEW_COLUMNS}"
    );
    let row = sqlx::query_as::<_, ReviewRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(scores)
        .bind(findings)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row.into()),
        None => match get_review_tx(&mut *conn, tenant, id).await? {
            None => Err(ReviewStoreError::NotFound(id)),
            Some(current) => Err(ReviewStoreError::Incomplete {
                id,
                status: current.status,
            }),
        },
    }
}

/// One review in this tenant, or `None`.
pub async fn get_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ReviewView>, ReviewStoreError> {
    let sql = format!("SELECT {REVIEW_COLUMNS} FROM app_review WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ReviewRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(ReviewView::from))
}

/// A capture's most recent review, or `None` when it has never been reviewed.
pub async fn latest_review_for_capture_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capture_id: Uuid,
) -> Result<Option<ReviewView>, ReviewStoreError> {
    let sql = format!(
        "SELECT {REVIEW_COLUMNS} FROM app_review \
          WHERE tenant_id = $1 AND capture_id = $2 \
          ORDER BY created_at DESC, id DESC \
          LIMIT 1"
    );
    let row = sqlx::query_as::<_, ReviewRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(capture_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(ReviewView::from))
}
