//! The tenant music library and the run's one attached bed (conveyor#1820 U2).
//!
//! A track is a stored audio document plus the tenant's recorded rights attestation; an
//! attachment is that track bound to a run, carrying the attestation **snapshot** taken at
//! attach time. `UNIQUE (run_id)` is the bed invariant, so a re-attach is an upsert on the same
//! row, never a second attachment. Rights verification does not happen here: the attestation is
//! a human claim the platform records (W2V gap register R2).
//!
//! Every statement binds the caller's tenant explicitly — the FK alone bypasses RLS, so a
//! cross-tenant id must read as absent before any write is attempted.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// One registered track, as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MusicTrackRow {
    /// Row id.
    pub id: Uuid,
    /// The owning tenant.
    pub tenant_id: Uuid,
    /// The audio document whose bytes are the track.
    pub document_id: Uuid,
    /// The display title.
    pub title: String,
    /// The tenant's recorded rights claim.
    pub attestation: String,
    /// The user who registered it.
    pub created_by: Uuid,
    /// The registration instant.
    pub created_at: DateTime<Utc>,
}

/// A track to register. The document is resolved in the caller's tenant by the action; this
/// struct only carries what the storage layer writes.
#[derive(Clone, Debug)]
pub struct NewMusicTrack<'a> {
    /// The audio document, already validated in-tenant and by content type.
    pub document_id: Uuid,
    /// The display title; non-blank (the action validates first).
    pub title: &'a str,
    /// The recorded rights claim; non-blank.
    pub attestation: &'a str,
    /// The registering user.
    pub created_by: Uuid,
}

/// One run's attached bed, as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MusicAttachmentRow {
    /// Row id.
    pub id: Uuid,
    /// The owning tenant.
    pub tenant_id: Uuid,
    /// The run the bed belongs to.
    pub run_id: Uuid,
    /// The attached track.
    pub track_id: Uuid,
    /// The track's attestation, snapshotted at attach time.
    pub attestation: String,
    /// The user who attached it.
    pub attached_by: Uuid,
    /// The first attach instant.
    pub created_at: DateTime<Utc>,
    /// The latest attach instant — a re-attach replaces the bed and moves this.
    pub updated_at: DateTime<Utc>,
}

const TRACK_COLUMNS: &str =
    "id, tenant_id, document_id, title, attestation, created_by, created_at";
const ATTACHMENT_COLUMNS: &str =
    "id, tenant_id, run_id, track_id, attestation, attached_by, created_at, updated_at";

/// Register one track in the caller's tenant.
pub async fn music_track_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewMusicTrack<'_>,
) -> Result<MusicTrackRow, sqlx::Error> {
    let sql = format!(
        "INSERT INTO music_track (tenant_id, document_id, title, attestation, created_by)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {TRACK_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.document_id)
        .bind(input.title)
        .bind(input.attestation)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Every track of the tenant, newest first.
pub async fn music_track_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<MusicTrackRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {TRACK_COLUMNS} FROM music_track
          WHERE tenant_id = $1
          ORDER BY created_at DESC, id DESC"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await
}

/// One track, or `None` when it is not this tenant's.
pub async fn music_track_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<MusicTrackRow>, sqlx::Error> {
    let sql = format!("SELECT {TRACK_COLUMNS} FROM music_track WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Attach a track to a run, replacing any bed the run already carries.
///
/// `UNIQUE (run_id)` makes this one row per run; the upsert moves the track, the attestation
/// snapshot and the attacher together, so the row is never a half-replaced bed. `tenant_id`
/// stays put: the run belongs to one tenant for life.
pub async fn music_attach_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    track_id: Uuid,
    attestation: &str,
    attached_by: Uuid,
) -> Result<MusicAttachmentRow, sqlx::Error> {
    let sql = format!(
        "INSERT INTO music_attachment (tenant_id, run_id, track_id, attestation, attached_by)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (run_id) DO UPDATE
            SET track_id = EXCLUDED.track_id,
                attestation = EXCLUDED.attestation,
                attached_by = EXCLUDED.attached_by,
                updated_at = now()
         RETURNING {ATTACHMENT_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(track_id)
        .bind(attestation)
        .bind(attached_by)
        .fetch_one(&mut *conn)
        .await
}

/// The run's attached bed and the track it names, or `None` when the run carries no music.
///
/// One join, both rows: the compile read needs the attachment's snapshot and the track's
/// document in one statement, and a second read could see a re-attach in between.
pub async fn music_attachment_for_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<(MusicAttachmentRow, MusicTrackRow)>, sqlx::Error> {
    // The aliases exist only to keep the two rows' same-named columns apart in one statement.
    let sql = "SELECT a.id AS a_id, a.tenant_id AS a_tenant_id, a.run_id AS a_run_id, \
                      a.track_id AS a_track_id, a.attestation AS a_attestation, \
                      a.attached_by AS a_attached_by, a.created_at AS a_created_at, \
                      a.updated_at AS a_updated_at, \
                      t.id AS t_id, t.tenant_id AS t_tenant_id, \
                      t.document_id AS t_document_id, t.title AS t_title, \
                      t.attestation AS t_attestation, t.created_by AS t_created_by, \
                      t.created_at AS t_created_at
                 FROM music_attachment a
                 JOIN music_track t ON t.tenant_id = a.tenant_id AND t.id = a.track_id
                WHERE a.tenant_id = $1 AND a.run_id = $2";
    let row: Option<AttachmentWithTrackRow> = sqlx::query_as(sql)
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(|row| {
        (
            MusicAttachmentRow {
                id: row.a_id,
                tenant_id: row.a_tenant_id,
                run_id: row.a_run_id,
                track_id: row.a_track_id,
                attestation: row.a_attestation,
                attached_by: row.a_attached_by,
                created_at: row.a_created_at,
                updated_at: row.a_updated_at,
            },
            MusicTrackRow {
                id: row.t_id,
                tenant_id: row.t_tenant_id,
                document_id: row.t_document_id,
                title: row.t_title,
                attestation: row.t_attestation,
                created_by: row.t_created_by,
                created_at: row.t_created_at,
            },
        )
    }))
}

#[derive(Debug, sqlx::FromRow)]
struct AttachmentWithTrackRow {
    a_id: Uuid,
    a_tenant_id: Uuid,
    a_run_id: Uuid,
    a_track_id: Uuid,
    a_attestation: String,
    a_attached_by: Uuid,
    a_created_at: DateTime<Utc>,
    a_updated_at: DateTime<Utc>,
    t_id: Uuid,
    t_tenant_id: Uuid,
    t_document_id: Uuid,
    t_title: String,
    t_attestation: String,
    t_created_by: Uuid,
    t_created_at: DateTime<Utc>,
}
