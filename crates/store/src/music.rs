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
    /// The tenant-prefixed catalogue id (`tenant_<slug>`), or a generated one for a legacy row.
    pub sound_id: Option<String>,
    /// The library category: `music | ambient | accent | transition`.
    pub category: String,
    /// The tenant's free description (at most 500 characters).
    pub description: String,
    /// The sniffed container's content type (`audio/mpeg`, `audio/wav`, `audio/ogg`, `audio/flac`).
    pub content_type: String,
    /// The sniffed container key (`mp3`, `wav`, `ogg`, `flac`).
    pub format: String,
    /// The measured duration in seconds (0 when a legacy row never measured one).
    pub duration_s: f64,
    /// The stored byte length.
    pub byte_len: i64,
    /// The caller who made the recorded rights claim.
    pub rights_attested_by: Option<Uuid>,
    /// The latest change instant.
    pub updated_at: DateTime<Utc>,
    /// The instant the track was retired (soft delete); `None` while it is live.
    pub retired_at: Option<DateTime<Utc>>,
}

/// A track to register. The document is resolved in the caller's tenant by the action; this
/// struct only carries what the storage layer writes.
#[derive(Clone, Debug)]
pub struct NewMusicTrack<'a> {
    /// The row id chosen by the action (uuidv7).
    pub id: Uuid,
    /// The audio document, already validated in-tenant and by content type.
    pub document_id: Uuid,
    /// The display title; non-blank (the action validates first).
    pub title: &'a str,
    /// The recorded rights claim; non-blank.
    pub attestation: &'a str,
    /// The registering user.
    pub created_by: Uuid,
    /// The tenant-prefixed catalogue id.
    pub sound_id: &'a str,
    /// The library category.
    pub category: &'a str,
    /// The tenant's description.
    pub description: &'a str,
    /// The content type of the stored document.
    pub content_type: &'a str,
    /// The sniffed container key.
    pub format: &'a str,
    /// The measured duration in seconds.
    pub duration_s: f64,
    /// The stored byte length.
    pub byte_len: i64,
    /// The caller who made the recorded rights claim.
    pub rights_attested_by: Uuid,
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

const TRACK_COLUMNS: &str = "id, tenant_id, document_id, title, attestation, created_by, created_at, \
     sound_id, category, description, content_type, format, duration_s, byte_len, \
     rights_attested_by, updated_at, retired_at";
const ATTACHMENT_COLUMNS: &str =
    "id, tenant_id, run_id, track_id, attestation, attached_by, created_at, updated_at";

/// Register one track in the caller's tenant.
pub async fn music_track_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewMusicTrack<'_>,
) -> Result<MusicTrackRow, sqlx::Error> {
    let sql = format!(
        "INSERT INTO music_track (id, tenant_id, document_id, title, attestation, created_by,
                                  sound_id, category, description, content_type, format, duration_s,
                                  byte_len, rights_attested_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
         RETURNING {TRACK_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(input.id)
        .bind(tenant.as_uuid())
        .bind(input.document_id)
        .bind(input.title)
        .bind(input.attestation)
        .bind(input.created_by)
        .bind(input.sound_id)
        .bind(input.category)
        .bind(input.description)
        .bind(input.content_type)
        .bind(input.format)
        .bind(input.duration_s)
        .bind(input.byte_len)
        .bind(input.rights_attested_by)
        .fetch_one(&mut *conn)
        .await
}

/// Every live track of the tenant, newest first. A retired track is never offered again.
pub async fn music_track_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<MusicTrackRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {TRACK_COLUMNS} FROM music_track
          WHERE tenant_id = $1 AND retired_at IS NULL
          ORDER BY created_at DESC, id DESC"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await
}

/// One live track, or `None` when it is not this tenant's or has been retired.
pub async fn music_track_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<MusicTrackRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {TRACK_COLUMNS} FROM music_track
          WHERE tenant_id = $1 AND id = $2 AND retired_at IS NULL"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Whether any row of the tenant (live or retired) already carries this catalogue id.
///
/// A retired id is never reused while a run may still resolve it (w2v: the retired row stays in
/// the manifest until no run is active). The tenant is the scope.
pub async fn music_track_sound_id_taken_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    sound_id: &str,
) -> Result<bool, sqlx::Error> {
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM music_track WHERE tenant_id = $1 AND sound_id = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(sound_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(taken)
}

/// Update a live track's description, category and rights claim under a fresh attestation.
pub async fn music_track_update_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    category: &str,
    description: &str,
    attestation: &str,
    rights_attested_by: Uuid,
) -> Result<Option<MusicTrackRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE music_track
            SET category = $3,
                description = $4,
                attestation = $5,
                rights_attested_by = $6,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND retired_at IS NULL
         RETURNING {TRACK_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(category)
        .bind(description)
        .bind(attestation)
        .bind(rights_attested_by)
        .fetch_optional(&mut *conn)
        .await
}

/// Retire a live track (soft delete): the library stops offering it at once, while an existing
/// attachment's join still resolves the row and its snapshotted claim.
pub async fn music_track_retire_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<MusicTrackRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE music_track
            SET retired_at = now(), updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND retired_at IS NULL
         RETURNING {TRACK_COLUMNS}"
    );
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
                      t.created_at AS t_created_at, t.sound_id AS t_sound_id, \
                      t.category AS t_category, t.description AS t_description, \
                      t.content_type AS t_content_type, t.format AS t_format, \
                      t.duration_s AS t_duration_s, t.byte_len AS t_byte_len, \
                      t.rights_attested_by AS t_rights_attested_by, \
                      t.updated_at AS t_updated_at, t.retired_at AS t_retired_at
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
                sound_id: row.t_sound_id,
                category: row.t_category,
                description: row.t_description,
                content_type: row.t_content_type,
                format: row.t_format,
                duration_s: row.t_duration_s,
                byte_len: row.t_byte_len,
                rights_attested_by: row.t_rights_attested_by,
                updated_at: row.t_updated_at,
                retired_at: row.t_retired_at,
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
    t_sound_id: Option<String>,
    t_category: String,
    t_description: String,
    t_content_type: String,
    t_format: String,
    t_duration_s: f64,
    t_byte_len: i64,
    t_rights_attested_by: Option<Uuid>,
    t_updated_at: DateTime<Utc>,
    t_retired_at: Option<DateTime<Utc>>,
}
