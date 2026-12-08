//! conveyor#1820 U2 — the tenant music library and the run's one attached audio bed
//! (`docs/plans/08-W2V-GAP-REGISTER.md` U2; `docs/plans/w2v-gap/issues/U2-music-library.md` P1–P2).
//!
//! Three actions: `music.register|list|attach`. A track is a stored audio document plus the
//! tenant's **recorded human claim** of rights; the platform cannot verify a right, so the claim
//! is stored as text and attributed, never judged. `music.attach` snapshots that text onto the
//! run's single attachment row — re-attaching replaces the bed — so the later compile read
//! carries the claim that authorised this bed.
//!
//! Every leg is the local record: no external call, no spend, no egress.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, run_error, store_error};
use crate::invoke::{ActionError, HandlerCtx};

/// The longest title a track may carry.
const MAX_TITLE_CHARS: usize = 200;
/// An attestation is a signed paragraph, not a document upload.
const MAX_ATTESTATION_CHARS: usize = 4000;
/// The stored audio types a music document may be.
const AUDIO_CONTENT_TYPES: [&str; 2] = ["audio/mpeg", "audio/wav"];

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One registered track as the wire sees it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrackOut {
    /// Row id.
    pub id: Uuid,
    /// The audio document whose bytes are the track.
    pub document: Uuid,
    /// The display title.
    pub title: String,
    /// The tenant's recorded rights claim.
    pub attestation: String,
    /// The user who registered it.
    pub created_by: Uuid,
    /// The registration instant.
    pub created_at: DateTime<Utc>,
}

/// The library read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ListOut {
    /// Every track of the caller's tenant, newest first.
    pub tracks: Vec<TrackOut>,
}

/// One run's attached bed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AttachOut {
    /// The run the bed belongs to.
    pub run_id: Uuid,
    /// The attached track.
    pub track: TrackOut,
    /// The attestation snapshotted at attach time.
    pub attestation: String,
    /// The user who attached it.
    pub attached_by: Uuid,
    /// The latest attach instant; a re-attach moves it.
    pub attached_at: DateTime<Utc>,
}

/// `music.register` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegisterIn {
    /// The stored audio document to register, by id.
    pub document: Uuid,
    /// The display title; at most 200 characters.
    pub title: String,
    /// The tenant's recorded rights claim; at most 4000 characters.
    pub attestation: String,
}

/// `music.list` takes nothing: the tenant is the scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListIn {}

/// `music.attach` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AttachIn {
    /// The run to attach the bed to.
    pub run_id: Uuid,
    /// The library track to attach.
    pub track_id: Uuid,
}

fn track_out(row: &store::music::MusicTrackRow) -> TrackOut {
    TrackOut {
        id: row.id,
        document: row.document_id,
        title: row.title.clone(),
        attestation: row.attestation.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Register one rights-attested track.
#[crate::action(
    name = "music.register",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_register(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RegisterIn,
) -> Result<TrackOut, ActionError> {
    let action = "music.register";
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid(
            "title",
            "too_long",
            format!("must be at most {MAX_TITLE_CHARS} characters"),
        ));
    }
    // The attestation is the whole point of the row: an empty or blank claim is a refusal that
    // names the field, not a track with an unverifiable provenance.
    let attestation = input.attestation.trim();
    if attestation.is_empty() {
        return Err(invalid(
            "attestation",
            "required",
            "a music track needs the tenant's recorded rights attestation; the attestation is \
             empty",
        ));
    }
    if attestation.chars().count() > MAX_ATTESTATION_CHARS {
        return Err(invalid(
            "attestation",
            "too_long",
            format!("must be at most {MAX_ATTESTATION_CHARS} characters"),
        ));
    }

    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("document"))?;
    let content_type = document
        .meta
        .get("content_type")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if document.status != "active" || document.object_key.is_none() {
        return Err(invalid(
            "document",
            "not_ready",
            format!("document {} is not an active, stored document", document.id),
        ));
    }
    if !AUDIO_CONTENT_TYPES.contains(&content_type) {
        return Err(invalid(
            "document",
            "not_audio",
            format!(
                "document {} is {content_type:?}; a music track must be one of \
                 {AUDIO_CONTENT_TYPES:?}",
                document.id
            ),
        ));
    }

    let row = store::music::music_track_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::music::NewMusicTrack {
            document_id: document.id,
            title,
            attestation,
            created_by: ctx.actor_id,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(track_out(&row))
}

/// Read the tenant's library.
#[crate::action(
    name = "music.list",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: ListIn,
) -> Result<ListOut, ActionError> {
    let rows = store::music::music_track_list_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, "music.list"))?;
    Ok(ListOut {
        tracks: rows.iter().map(track_out).collect(),
    })
}

/// Attach one track to a run; a re-attach replaces the run's bed.
#[crate::action(
    name = "music.attach",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn music_attach(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AttachIn,
) -> Result<AttachOut, ActionError> {
    let action = "music.attach";
    // Both parents resolve in the caller's tenant BEFORE the write (CONTRACT §2): the FKs are
    // single-column references and bypass RLS, so a foreign id must read as absent here.
    let track = store::music::music_track_get_tx(&mut *tx, ctx.tenant, input.track_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("music track"))?;
    store::run::get_run_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;

    let attachment = store::music::music_attach_tx(
        &mut *tx,
        ctx.tenant,
        input.run_id,
        track.id,
        &track.attestation,
        ctx.actor_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(AttachOut {
        run_id: attachment.run_id,
        track: track_out(&track),
        attestation: attachment.attestation,
        attached_by: attachment.attached_by,
        attached_at: attachment.updated_at,
    })
}
