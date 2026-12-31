#![forbid(unsafe_code)]
//! S09 — documents and secrets: the two surfaces where a mistake leaks something.
//!
//! **Documents.** The row is metadata; the bytes live in MinIO (`integrations::objects`) and are addressed by
//! `object_key` with a `content_hash` the bytes must reproduce. An upload is validated *before* anything is
//! stored: 10 MiB cap, a content-type allowlist, and a magic-byte check that the declared type is the real
//! one. A download re-hashes the bytes and refuses a mismatch — a corrupted object is a `500`, never a file
//! that silently differs from the hash the row promised.
//!
//! **Secrets.** A secret is write-only. `secrets.create` and `secrets.rotate` take `value`; nothing returns it.
//! The sealed form lives in `secret.ciphertext` (see `conveyor_store::secret` for the envelope) and there is no
//! reveal action in the registry — a test asserts the manifest has none, which is stronger than a convention.
//!
//! **One event pattern.** Every mutation appends exactly one `document.*` / `secret.*` row through
//! [`emit_document_event`] in its own transaction, exactly as the portfolio surface does.
//!
//! **Reads that emit.** `documents.download` does not emit (it is a plain read of an existing fact); the
//! exports that DO emit are S08's `models.render`/`export_xmi`, recorded as CONTRACT §7's one named exception.

use serde_json::Value;
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;

pub mod actions;
// #450: `artifacts.list` — the V1 catalogue name served from this store (§11.3, §11.10, D57).
pub mod artifacts;
pub mod ingest;
pub mod repositories;
pub mod revisions;
pub mod secrets;

/// The upload cap, in bytes: 10 MiB exactly (S09 §5.2).
pub const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;

/// The cap for media/package containers that legitimately carry real footage: 256 MiB, aligned
/// with `runner/v1`'s `MAX_ARTEFACT_BYTES`. A rendered HD film artefact and the `produce.package`
/// ZIP it is delivered in need the same ceiling the media runner already writes to.
pub const MAX_VIDEO_UPLOAD_BYTES: usize = 256 * 1024 * 1024;

/// The largest file one `documents.create` call may carry, in whole MiB. The setting
/// `CONVEYOR_DOCUMENT_CREATE_MAX_MIB` holds it; unset it is [`CreateLimit::DEFAULT`].
///
/// It applies to the new file of a call. A stored document is read whatever its size, and what a
/// media job writes keeps [`MAX_VIDEO_UPLOAD_BYTES`], because neither comes through this call.
///
/// The default is calculated, not measured. A call holds its body up to three times, and the body
/// is the file as base64 (4/3 of it) with a thousandth of the file and 2 MiB for the JSON around
/// it. The memory of one tenant is 512 MiB, of which 1 MiB is for the parsed values. That leaves
/// room for `(512 - 1 - 3 * 2) / (3 * (4/3 + 1/1000))`, which is 126 MiB in whole MiB. The default
/// stays a little under it. An upload that stores a file piece by piece will not need this limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateLimit {
    mib: usize,
}

impl CreateLimit {
    /// 120 MiB.
    pub const DEFAULT: Self = Self::of_mib(120);

    /// A limit of `mib` MiB.
    pub const fn of_mib(mib: usize) -> Self {
        Self { mib }
    }

    /// Read the setting: a whole number of MiB, at least 1 and at most the cap of a video file.
    pub fn parse(value: &str) -> Result<Self, String> {
        let most = MAX_VIDEO_UPLOAD_BYTES / (1024 * 1024);
        match value.trim().parse::<usize>() {
            Ok(mib) if (1..=most).contains(&mib) => Ok(Self::of_mib(mib)),
            _ => Err(format!(
                "{value:?} is not a whole number of MiB from 1 to {most}"
            )),
        }
    }

    /// The limit in MiB.
    pub const fn mib(self) -> usize {
        self.mib
    }

    /// The most bytes of the file.
    pub const fn file_bytes(self) -> usize {
        self.mib * 1024 * 1024
    }

    /// The most bytes of the request body that carries the file: its base64 text and room for the
    /// JSON around it. The HTTP router applies this only to the `documents.create` route; every
    /// other route stays at the 16 MiB transport envelope.
    pub const fn body_bytes(self) -> usize {
        self.file_bytes() / 3 * 4 + self.file_bytes() / 1000 + 2 * 1024 * 1024
    }
}

impl Default for CreateLimit {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The content types that carry real video/package bytes and therefore use the aligned 256 MiB
/// cap instead of the ordinary 10 MiB document cap.
pub const LARGE_UPLOAD_CONTENT_TYPES: [&str; 4] = [
    "video/mp4",
    "video/webm",
    "video/quicktime",
    "application/zip",
];

/// The supported video content types for a YouTube upload and the media timeline.
pub const VIDEO_CONTENT_TYPES: [&str; 3] = ["video/mp4", "video/webm", "video/quicktime"];

/// Whether `content_type` is a supported video type for publishing.
pub fn is_video_content_type(content_type: &str) -> bool {
    let normalized = content_type.trim().to_ascii_lowercase();
    VIDEO_CONTENT_TYPES.contains(&normalized.as_str())
}

/// The upload cap for one content type: 256 MiB for the aligned video/package types, 10 MiB for
/// everything else.
pub fn upload_cap_bytes(content_type: &str) -> usize {
    let normalized = content_type.trim().to_ascii_lowercase();
    if LARGE_UPLOAD_CONTENT_TYPES.contains(&normalized.as_str()) {
        MAX_VIDEO_UPLOAD_BYTES
    } else {
        MAX_UPLOAD_BYTES
    }
}

/// Refuse a file of `len` bytes that is over the cap of its content type.
pub fn ensure_upload_fits(content_type: &str, len: usize) -> Result<(), ActionError> {
    ensure_fits(len, upload_cap_bytes(content_type))
}

/// [`ensure_upload_fits`] for a new file that one `documents.create` call carries.
pub fn ensure_created_file_fits(
    limit: CreateLimit,
    content_type: &str,
    len: usize,
) -> Result<(), ActionError> {
    ensure_fits(len, upload_cap_bytes(content_type).min(limit.file_bytes()))
}

fn ensure_fits(len: usize, cap: usize) -> Result<(), ActionError> {
    if len > cap {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!("the document is {len} bytes; the cap is {cap}"),
        ));
    }
    Ok(())
}

/// The text-output cap, in bytes: 1 MiB. An output is a design note, evidence record or
/// decision, not a file; binary content stays on the 10 MiB object path. Raised from 256 KiB
/// on 2026-11-29: the standard's SoAW composition on a fully populated record measured 603 KiB
/// (the close gate reads the published document, so the 256 KiB cap blocked every closed
/// member's factory).
pub const MAX_OUTPUT_BYTES: usize = 1024 * 1024;

/// The content types a document may declare. `application/octet-stream` is deliberately absent.
/// Every type the store will hold, each with a magic-byte check in
/// `actions::bytes_match_type` — the allowlist and the verification are one decision and must
/// change together.
///
/// The three media types are here because a media executor's INPUT is a document: a
/// `runner/v1` job reads its footage through `GET /api/jobs/{id}/inputs/{name}`, and that route
/// resolves a document row. Without them a tenant had no way to put a video in a job at all
/// (#185). A 10 MiB upload cap still applies, so this is for short clips and stills, not masters.
pub const ALLOWED_CONTENT_TYPES: [&str; 26] = [
    "application/pdf",
    "application/json",
    // #2377 U2 (D12 ruling 24): the Common Practice book EPUBs imported into conveyor documents.
    "application/epub+zip",
    // conveyor#2188: the storyboard FCPXML export. XML has no signature, so
    // `actions::bytes_match_type` checks it for UTF-8 and an opening tag, like the text types.
    "application/xml",
    // conveyor#2434: the tenant music library's sniffed containers. `music.upload` stores the
    // bytes only under the container it sniffed; the two new types complete the w2v set
    // (mp3, wav, ogg, flac) for the document allowlist.
    "audio/flac",
    "audio/mpeg",
    "audio/ogg",
    "audio/wav",
    "image/gif",
    "image/jpeg",
    "image/png",
    "image/svg+xml",
    "text/csv",
    // conveyor#1819 U1 (`media.captions`): the two caption exports. Both are UTF-8 text with no
    // signature, so `actions::bytes_match_type` checks them for UTF-8 like the other text types.
    "application/x-subrip",
    "text/vtt",
    // conveyor#1720 (B08.4): the rendered article and its figure sources. Storage only — the
    // serving boundary (sandbox/CSP) belongs to B09, and nothing in B08 serves this inline.
    "text/html",
    "text/markdown",
    "text/plain",
    "video/mp4",
    "video/webm",
    "video/quicktime",
    // #366: a workbook `sheets.export` produced in document mode. It is a ZIP container like
    // pptx/docx, so the declared type is the caller's claim and the magic bytes are the proof.
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    // #1802: the deck `media.generate_deck` stored. The same ZIP-container rule as the workbook:
    // the declared type is the claim and `PK\x03\x04` is the proof.
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    // deck exports in document mode: the Office theme package (`.thmx`) and the PowerPoint
    // template (`.potx`). Both are ZIP containers, so the same `PK\x03\x04` rule applies.
    "application/vnd.ms-officetheme",
    "application/vnd.openxmlformats-officedocument.presentationml.template",
    // #2748 (F10): the `produce.package` deterministic ZIP export. A ZIP container like the
    // OOXML types: the declared type is the claim and `PK\x03\x04` is the proof.
    "application/zip",
];

/// The event type every document mutation emits.
pub const DOCUMENT_CREATED: &str = "document.created";
/// Emitted by `documents.update` and by the `document.purge` job.
pub const DOCUMENT_UPDATED: &str = "document.updated";
/// Emitted by `documents.delete`.
pub const DOCUMENT_DELETED: &str = "document.deleted";
/// Emitted by `documents.ingest` — the upstream job id has been recorded on the row.
pub const DOCUMENT_INGESTED: &str = "document.ingested";
/// Emitted by `documents.publish` when an output enters the public window.
pub const DOCUMENT_PUBLISHED: &str = "document.published";
/// Emitted by `documents.publish` when an output leaves it.
pub const DOCUMENT_UNPUBLISHED: &str = "document.unpublished";
/// Emitted by `documents.request_publish` — an author's signal to an admin.
pub const DOCUMENT_PUBLISH_REQUESTED: &str = "document.publish_requested";
/// Emitted by `documents.return` — the admin's rework order on a requested draft.
pub const DOCUMENT_RETURNED: &str = "document.returned";
/// The job kind that removes a tombstoned document's object.
pub const DOCUMENT_PURGE_KIND: &str = "document.purge";

/// The publish gate: a text output may not become public without its category's required
/// headings. Unknown categories and bodyless (object) documents are never blocked — the standard
/// cannot say what they require. The refusal names every missing heading so the console can offer
/// the triage, and it is a transition check: an already-published row is never re-checked.
pub(crate) fn require_complete(
    category: Option<&str>,
    body: Option<&str>,
) -> Result<(), ActionError> {
    let (Some(category), Some(body)) = (category, body) else {
        return Ok(());
    };
    let missing = conveyor_domain::output_standard::missing_sections(category, body);
    if missing.is_empty() {
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "output_incomplete",
        format!(
            "the output is missing required sections: {}",
            missing.join(", ")
        ),
    )
    .with_errors(
        missing
            .into_iter()
            .map(|heading| FieldError {
                field: "body".to_owned(),
                code: "output_incomplete".to_owned(),
                detail: format!("missing required section: {heading}"),
            })
            .collect(),
    ))
}

/// The publication gate for content: a row may become public only when it has something a public
/// reader can serve — a text body (the pack renders it) or object-stored bytes with the hash the
/// byte route verifies. A row with neither would be published and invisible (the output set has
/// nothing to render) or unservable (the route refuses a key it cannot verify).
pub(crate) fn require_public_content(
    body: Option<&str>,
    object_key: Option<&str>,
    content_hash: Option<&str>,
) -> Result<(), ActionError> {
    if body.is_some() || (object_key.is_some() && content_hash.is_some()) {
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "text_body_missing",
        "a published output needs a text body, or object-stored bytes with their content hash; \
         this document has neither, so publishing it would leave it invisible — store the decision \
         text or the bytes first",
    ))
}

/// Append one document event in the caller's transaction.
pub async fn emit_document_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    event_type: &'static str,
    id: uuid::Uuid,
    payload: Value,
) -> Result<(), ActionError> {
    emit_document_event_call(conn, &ctx.call(), event_type, id, payload).await
}

/// Append one document event from the call attribution alone (an imported action has no
/// compiled spec to build a `HandlerCtx` from).
pub async fn emit_document_event_call(
    conn: &mut PgConnection,
    ctx: &crate::invoke::CallContext,
    event_type: &'static str,
    id: uuid::Uuid,
    payload: Value,
) -> Result<(), ActionError> {
    let row = conveyor_store::NewEvent {
        topic: format!("document:{id}"),
        event_type: event_type.to_owned(),
        aggregate_type: "document".to_owned(),
        aggregate_id: id,
        payload,
        correlation_id: None,
        causation_id: None,
    };
    conveyor_store::outbox::append_occurrence(&mut *conn, ctx.tenant, &row)
        .await
        .map_err(|error| {
            tracing::error!(%error, event = event_type, "append document event");
            ActionError::internal()
        })?;
    Ok(())
}

/// A document store failure as the status the caller can act on.
pub fn document_error(
    error: conveyor_store::document::DocumentStoreError,
    action: &str,
) -> ActionError {
    use conveyor_store::document::DocumentStoreError as E;
    match error {
        E::NotFound => ActionError::resource_not_found("such document"),
        E::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the document is at version {}, not the version the caller supplied",
            current.get()
        )),
        E::BadCursor => invalid(
            "cursor",
            "invalid_value",
            "not a cursor this service issued",
        ),
        E::Parent(error) => crate::control::parent_error(error, action),
        E::Database(error) => crate::control::store_error(error, action),
    }
}

/// A secret store failure. A missing KEK is a `500` with a named cause — never a plaintext write.
pub fn secret_error(error: conveyor_store::secret::SecretError, action: &str) -> ActionError {
    use conveyor_store::secret::SecretError as E;
    match error {
        E::NotFound => ActionError::resource_not_found("such secret"),
        E::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the secret is at version {}, not the version the caller supplied",
            current.get()
        )),
        E::NameTaken(name) => ActionError::new(
            409,
            "conflict",
            format!("{action}: a secret named {name:?} already exists in this tenant"),
        ),
        E::KeyUnavailable => {
            tracing::error!(action, "CONVEYOR_SECRET_KEK is absent or malformed");
            ActionError::new(
                500,
                "internal",
                "the secret key is not configured; refusing to store or return a value",
            )
        }
        E::UnknownKeyId(key) => {
            tracing::error!(action, %key, "secret key generation is not available");
            ActionError::new(
                500,
                "internal",
                "the secret key generation is not available",
            )
        }
        E::Undecryptable => ActionError::new(500, "internal", "the stored secret cannot be opened"),
        E::Database(error) => crate::control::store_error(error, action),
    }
}

/// An object-store failure. Absent configuration is a `503`: the service is not able to store bytes.
pub fn object_error(error: crate::integrations::objects::ObjectError, action: &str) -> ActionError {
    use crate::integrations::objects::ObjectError as E;
    match error {
        E::Unavailable => {
            tracing::error!(action, "object storage is not configured");
            ActionError::new(503, "unavailable", "object storage is not configured")
        }
        E::NotFound => ActionError::new(500, "internal", "the document's object is missing"),
        E::Store(detail) => {
            tracing::error!(action, %detail, "object storage failure");
            ActionError::new(500, "internal", "object storage failed")
        }
    }
}

/// A `422` naming the field, with the code the caller can act on.
pub fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
