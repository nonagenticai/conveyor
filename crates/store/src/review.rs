#![forbid(unsafe_code)]
//! The needs-review queue (conveyor#1821, W2V gap U3).
//!
//! A reviewer puts a run into a tenant-scoped queue with [`request_tx`], reads it with
//! [`list_open_tx`], and clears an item with [`dismiss_tx`] recording the actor, instant and
//! reason. A run is queued only by an explicit request — there is no run status to read — and a
//! repeated request on the same run keeps exactly one open item (the partial unique index in
//! `0156_review_item.sql` is the database's copy of the rule, so a direct INSERT cannot open a
//! second item either).
//!
//! The 24-hour reminder is two steps: [`due_reminders_tx`] returns the open items whose
//! `reminded_at` is still null and whose `created_at` is older than 24 hours, the caller emits one
//! reminder per item, then [`mark_reminded_tx`] stamps `reminded_at`. The stamp is guarded by
//! `reminded_at IS NULL`, so a second pass never re-reminds.
//!
//! ⚠️ **The reminder pass is tenant-scoped at the caller.** `review_item` is FORCE RLS and there
//! is no `BYPASSRLS` role (S2-D3), so an unscoped read returns zero rows — exactly the failure
//! `prune`/`andon::gauge_snapshot` warn about. The worker enumerates `tenants::active_ids` and
//! runs [`due_reminders_tx`]/[`mark_reminded_tx`] inside a [`begin_scoped`](crate::begin_scoped)
//! transaction per tenant; RLS then confines the global query to that tenant.
//!
//! Every function is `_tx`: the caller has opened the tenant-scoped transaction (CONTRACT §7).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde::Serialize;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The columns every read returns, in the order [`ReviewItem`] declares them.
const COLUMNS: &str = "id, tenant_id, run_id, requested_by, state, dismiss_reason, dismissed_by, \
                       dismissed_at, reminded_at, created_at, updated_at";

/// How long an item may sit open before the reminder pass picks it up.
pub const REMINDER_AFTER_HOURS: i64 = 24;

/// One `review_item` row.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct ReviewItem {
    /// Row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The run awaiting review.
    pub run_id: Uuid,
    /// The principal who requested the review.
    pub requested_by: String,
    /// `open` or `dismissed`.
    pub state: String,
    /// Why the item was dismissed, once it is dismissed.
    pub dismiss_reason: Option<String>,
    /// The principal who dismissed it, once it is dismissed.
    pub dismissed_by: Option<String>,
    /// When it was dismissed.
    pub dismissed_at: Option<DateTime<Utc>>,
    /// When the one reminder was emitted; `None` until the pass runs.
    pub reminded_at: Option<DateTime<Utc>>,
    /// When the run was queued.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// One reviewable artefact across the four classes the cross-project queue spans
/// (`review.artifacts`, conveyor#2122 P2): a document awaiting a publish decision, a
/// `delivery-manifest` export, a run with an open review item, or an open run-stage annotation.
///
/// The `document_id`, `run_id`, `item_id` and `stage_id` are the ids the opener needs; exactly the
/// ones the class carries are `Some`. For an `annotation`, `body`, `author_id` and `timecode_ms`
/// carry the annotation's content, author and optional timecode; they are `None` for every other
/// class.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct ReviewArtifact {
    /// `document | delivery-manifest | run-review | annotation`.
    pub kind: String,
    /// The owning project, when the artefact is project-scoped.
    pub project_id: Option<Uuid>,
    /// The project's display name, joined for the reviewer.
    pub project_name: Option<String>,
    /// The artefact's display title (a document's title, or the run's card name).
    pub title: String,
    /// When the artefact entered its reviewable state; the queue's sort and age anchor.
    pub created_at: DateTime<Utc>,
    /// The document to open, for the two document classes.
    pub document_id: Option<Uuid>,
    /// The run to open, for the run classes.
    pub run_id: Option<Uuid>,
    /// The `review_item` or `run_annotation` row the decision acts on.
    pub item_id: Option<Uuid>,
    /// The annotated `run_step`, when the class is an annotation.
    pub stage_id: Option<Uuid>,
    /// The annotation's body; `Some` only when the class is `annotation`.
    pub body: Option<String>,
    /// The annotation's author; `Some` only when the class is `annotation`.
    pub author_id: Option<Uuid>,
    /// The annotation's timecode in milliseconds; `Some` only when the class is `annotation` and
    /// the annotation carries one.
    pub timecode_ms: Option<i64>,
}

/// What the review store refuses.
#[derive(Debug, thiserror::Error)]
pub enum ReviewStoreError {
    /// No such review item in this tenant.
    #[error("review item {0} does not exist in this tenant")]
    NotFound(Uuid),
    /// The item exists but is not open, so it cannot be dismissed.
    #[error("review item {id} is {state}, not open")]
    NotOpen {
        /// The row.
        id: Uuid,
        /// Its current state.
        state: String,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// Queue a run for review, idempotently.
///
/// If an open item already exists for this run it is returned unchanged; otherwise a new open
/// item is inserted. The partial unique index `(tenant_id, run_id) WHERE state = 'open'` makes the
/// single statement race-safe: concurrent requests collapse onto one open row rather than failing.
pub async fn request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    requested_by: &str,
) -> Result<ReviewItem, ReviewStoreError> {
    let sql = format!(
        "INSERT INTO review_item (tenant_id, run_id, requested_by) \
         VALUES ($1, $2, $3) \
         ON CONFLICT (tenant_id, run_id) WHERE state = 'open' \
         DO UPDATE SET requested_by = review_item.requested_by \
         RETURNING {COLUMNS}"
    );
    let item = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(requested_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(item)
}

/// This tenant's open review items, oldest first.
pub async fn list_open_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ReviewItem>, ReviewStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM review_item \
          WHERE tenant_id = $1 AND state = 'open' \
          ORDER BY created_at ASC, id ASC"
    );
    let rows = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// One reviewable artefact per class, across every project of the tenant, oldest first.
///
/// The four classes are a `UNION ALL`; a document that is both a delivery manifest and carries a
/// publish request is counted once, as `delivery-manifest` (the `CASE` prefers the manifest kind).
/// `project_id` and `kind` are optional filters; the tenant is never optional and is applied to
/// every branch. RLS confines the read to the caller's tenant even without the explicit clause.
pub async fn list_artifacts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    kind: Option<&str>,
) -> Result<Vec<ReviewArtifact>, ReviewStoreError> {
    let sql = "\
        WITH artefacts AS ( \
            SELECT CASE \
                       WHEN d.kind = 'export' AND d.category = 'delivery-manifest' \
                           THEN 'delivery-manifest'::text \
                       ELSE 'document'::text \
                   END AS kind, \
                   d.project_id, \
                   d.title, \
                   COALESCE(d.publish_requested_at, d.created_at) AS created_at, \
                   d.id AS document_id, \
                   NULL::uuid AS run_id, \
                   NULL::uuid AS item_id, \
                   NULL::uuid AS stage_id, \
                   NULL::text AS body, \
                   NULL::uuid AS author_id, \
                   NULL::bigint AS timecode_ms \
              FROM document d \
             WHERE d.tenant_id = $1 \
               AND ( (d.kind = 'export' AND d.category = 'delivery-manifest') \
                     OR (d.publish_requested_at IS NOT NULL AND d.status = 'active') ) \
            UNION ALL \
            SELECT 'run-review'::text, \
                   r.project_id, \
                   COALESCE(c.name, 'Run ' || left(r.id::text, 8)), \
                   ri.created_at, \
                   NULL::uuid, \
                   r.id, \
                   ri.id, \
                   NULL::uuid, \
                   NULL::text, \
                   NULL::uuid, \
                   NULL::bigint \
              FROM review_item ri \
              JOIN run r ON r.id = ri.run_id AND r.tenant_id = ri.tenant_id \
              LEFT JOIN card c ON c.id = r.card_id AND c.tenant_id = r.tenant_id \
             WHERE ri.tenant_id = $1 \
               AND ri.state = 'open' \
            UNION ALL \
            SELECT 'annotation'::text, \
                   r.project_id, \
                   COALESCE(c.name, 'Run ' || left(r.id::text, 8), \
                            'Detached annotation'), \
                   ra.created_at, \
                   NULL::uuid, \
                   r.id, \
                   ra.id, \
                   ra.run_step_id, \
                   ra.body, \
                   ra.author_id, \
                   ra.timecode_ms \
              FROM run_annotation ra \
              LEFT JOIN run r ON r.id = ra.run_id AND r.tenant_id = ra.tenant_id \
              LEFT JOIN card c ON c.id = r.card_id AND c.tenant_id = r.tenant_id \
             WHERE ra.tenant_id = $1 \
               AND ra.state = 'open' \
        ) \
        SELECT a.kind, a.project_id, p.name AS project_name, a.title, a.created_at, \
               a.document_id, a.run_id, a.item_id, a.stage_id, a.body, a.author_id, \
               a.timecode_ms \
          FROM artefacts a \
          LEFT JOIN project p ON p.id = a.project_id AND p.tenant_id = $1 \
         WHERE ($2::uuid IS NULL OR a.project_id = $2) \
           AND ($3::text IS NULL OR a.kind = $3) \
         ORDER BY a.created_at ASC, a.kind ASC, a.item_id ASC NULLS LAST, \
                  a.document_id ASC NULLS LAST";
    let rows = sqlx::query_as::<_, ReviewArtifact>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(kind)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// One review item in this tenant, or `None`.
pub async fn get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ReviewItem>, ReviewStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM review_item WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Dismiss an open item, recording the actor, the reason and the instant.
///
/// Only an `open` item can be dismissed. An unknown id returns [`ReviewStoreError::NotFound`]; an
/// item already dismissed (or otherwise not open) returns [`ReviewStoreError::NotOpen`], and the
/// row is left untouched.
pub async fn dismiss_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    actor: &str,
    reason: &str,
) -> Result<ReviewItem, ReviewStoreError> {
    let sql = format!(
        "UPDATE review_item SET \
             state = 'dismissed', dismiss_reason = $4, dismissed_by = $3, \
             dismissed_at = now(), updated_at = now() \
         WHERE tenant_id = $1 AND id = $2 AND state = 'open' \
         RETURNING {COLUMNS}"
    );
    let row = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(actor)
        .bind(reason)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => match get_tx(&mut *conn, tenant, id).await? {
            None => Err(ReviewStoreError::NotFound(id)),
            Some(current) => Err(ReviewStoreError::NotOpen {
                id,
                state: current.state,
            }),
        },
    }
}

/// The open items that are due a reminder: none reminded yet, all older than
/// [`REMINDER_AFTER_HOURS`] relative to `now`.
///
/// The query carries no `tenant_id`: the caller runs it inside a tenant-scoped transaction and RLS
/// confines it to that tenant. See the module docs for why an unscoped call returns nothing.
pub async fn due_reminders_tx(
    conn: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<Vec<ReviewItem>, ReviewStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM review_item \
          WHERE state = 'open' AND reminded_at IS NULL \
            AND created_at < $1 - make_interval(hours => {REMINDER_AFTER_HOURS}) \
          ORDER BY created_at ASC, id ASC"
    );
    let rows = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(now)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Stamp an item as reminded. Guarded by `reminded_at IS NULL` so a second pass writes nothing.
///
/// No `tenant_id`: like [`due_reminders_tx`], the caller runs it inside the tenant's scoped
/// transaction and RLS confines the write.
pub async fn mark_reminded_tx(
    conn: &mut PgConnection,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), ReviewStoreError> {
    sqlx::query(
        "UPDATE review_item SET reminded_at = $2, updated_at = now() \
          WHERE id = $1 AND state = 'open' AND reminded_at IS NULL",
    )
    .bind(id)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
