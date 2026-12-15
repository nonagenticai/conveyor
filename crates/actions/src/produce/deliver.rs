//! `produce.deliver` — assemble the delivery manifest for a set of active documents (#1725 P7).
//!
//! The pure half in `conveyor-produce::deliver` fixes the entry order, the source hash and the
//! canonical body; this action resolves each document in the caller's tenant, builds the manifest
//! and stores it as an `export` document with its first revision. A missing or inactive document
//! is the caller's error (422, with the id in the detail): a manifest over a document that cannot
//! be delivered would claim more than the delivery contains.
//!
//! A listed id may also name a succeeded media job (`media.compile_video`,
//! `media.record_browser`, `media.mux_video`, ...): its stored `video/mp4` artefact is materialised
//! as an active tenant document (`media::store_video_artefact_tx`) and that document becomes the
//! manifest entry, so a rendered narrated video is delivered like any other stored document. An
//! id that names neither a document nor a job is the same `not_found` refusal.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::deliver as pure;
use conveyor_store as store;

use crate::{ActionError, FieldError, HandlerCtx};

/// The bounds on one manifest.
const MIN_DOCUMENTS: usize = 1;
const MAX_DOCUMENTS: usize = 100;
const MAX_TITLE_CHARS: usize = 500;
const MAX_NOTES_CHARS: usize = 4_000;
/// The document's name when the caller gives none.
const DEFAULT_TITLE: &str = "Delivery manifest";

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeliverIn {
    /// The documents the delivery contains, in the order they must appear in the manifest.
    pub documents: Vec<Uuid>,
    /// The manifest's title; defaults to `Delivery manifest`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Free notes carried in the manifest body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// One document in the stored manifest, as the action's schema sees it.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DeliverEntryOut {
    pub document_id: String,
    pub title: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    pub status: String,
}

impl From<pure::Entry> for DeliverEntryOut {
    fn from(entry: pure::Entry) -> Self {
        Self {
            document_id: entry.document_id,
            title: entry.title,
            kind: entry.kind,
            category: entry.category,
            content_type: entry.content_type,
            size_bytes: entry.size_bytes,
            content_hash: entry.content_hash,
            status: entry.status,
        }
    }
}

/// What the caller gets back: the stored manifest and the entries it records.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DeliverOut {
    /// The `export` document that holds the manifest body.
    pub manifest_document_id: Uuid,
    /// The manifest's source hash, bound to the entries and their content.
    pub source_hash: String,
    pub entries: Vec<DeliverEntryOut>,
}

#[crate::action(
    name = "produce.deliver",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "documents:write"],
    idempotent = false,
    timeout_ms = 30_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_deliver(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliverIn,
) -> Result<DeliverOut, ActionError> {
    if input.documents.is_empty() {
        return Err(invalid(
            "documents",
            "too_few",
            format!("a delivery carries at least {MIN_DOCUMENTS} document"),
        ));
    }
    if input.documents.len() > MAX_DOCUMENTS {
        return Err(invalid(
            "documents",
            "too_many",
            format!("a delivery carries at most {MAX_DOCUMENTS} documents"),
        ));
    }
    let mut seen = HashSet::with_capacity(input.documents.len());
    for document_id in &input.documents {
        if !seen.insert(*document_id) {
            return Err(invalid(
                "documents",
                "duplicate",
                format!("document {document_id} is listed more than once"),
            ));
        }
    }

    // An absent (or blank) title is no title; the document still needs one.
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned);
    let title_chars = title.as_ref().map_or(0, |title| title.chars().count());
    if title_chars > MAX_TITLE_CHARS {
        return Err(invalid(
            "title",
            "too_long",
            format!("a title is capped at {MAX_TITLE_CHARS} characters"),
        ));
    }
    let notes_chars = input
        .notes
        .as_deref()
        .map_or(0, |notes| notes.chars().count());
    if notes_chars > MAX_NOTES_CHARS {
        return Err(invalid(
            "notes",
            "too_long",
            format!("notes are capped at {MAX_NOTES_CHARS} characters"),
        ));
    }
    let document_title = title.clone().unwrap_or_else(|| DEFAULT_TITLE.to_owned());

    // Every document must be this tenant's and active before one entry is written: a manifest that
    // silently skips a document overstates the delivery. An id that names no document falls back
    // to a succeeded media job, whose rendered video artefact is stored as a tenant document first.
    let mut entries = Vec::with_capacity(input.documents.len());
    for document_id in &input.documents {
        let record = store::document::get_document_tx(&mut *tx, ctx.tenant, *document_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %document_id, "produce.deliver: read a document");
                ActionError::internal()
            })?;
        let record = match record {
            Some(record) => record,
            None => {
                crate::media::store_video_artefact_tx(
                    &mut *tx,
                    &ctx,
                    *document_id,
                    "produce.deliver",
                )
                .await?
            }
        };
        if record.status != "active" {
            return Err(invalid(
                "documents",
                "not_active",
                format!("document {document_id} has status {}", record.status),
            ));
        }
        entries.push(entry_for(&record));
    }

    let manifest = pure::build(title, input.notes, chrono::Utc::now().to_rfc3339(), entries);
    let body = pure::body_json(&manifest);
    let content_hash = sha256_hex(body.as_bytes());
    // A service actor (a workflow step's `KataExecutor`, actor id nil) has no `app_user` row:
    // the columns record no user rather than a foreign id that would violate the reference.
    let recorded_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    let meta = serde_json::json!({
        "schema": pure::SCHEMA,
        "source_hash": manifest.source_hash.clone(),
        "entry_count": manifest.entries.len(),
    });

    let record = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: Uuid::now_v7(),
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "export".to_owned(),
            title: document_title,
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash),
            body: Some(body),
            external_ref: None,
            meta,
            publishable: false,
            category: Some("delivery-manifest".to_owned()),
            unit: None,
            created_by: recorded_by,
            updated_by: recorded_by,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "produce.deliver: create the manifest document");
        ActionError::internal()
    })?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &record,
        "created",
        recorded_by,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "produce.deliver: append the manifest revision");
        ActionError::internal()
    })?;

    Ok(DeliverOut {
        manifest_document_id: record.id,
        source_hash: manifest.source_hash,
        entries: manifest
            .entries
            .into_iter()
            .map(DeliverEntryOut::from)
            .collect(),
    })
}

/// One manifest entry from a stored document row.
fn entry_for(record: &store::document::DocumentRecord) -> pure::Entry {
    pure::Entry {
        document_id: record.id.to_string(),
        title: record.title.clone(),
        kind: record.kind.clone(),
        category: record.category.clone(),
        content_type: record
            .meta
            .get("content_type")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
        size_bytes: record
            .meta
            .get("size_bytes")
            .and_then(serde_json::Value::as_i64),
        content_hash: record.content_hash.clone(),
        status: record.status.clone(),
    }
}

/// The lowercase hex sha256 of the manifest body.
fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
