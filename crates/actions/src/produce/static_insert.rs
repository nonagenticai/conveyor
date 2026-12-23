//! `media.capture_static_insert` and `media.render_static_insert` — the static-insert contract
//! (#2740, P1 and P2).
//!
//! `media.capture_static_insert` cleans a captured email or HTML response (inline `html` or a
//! stored `text/html` document) through the pure `conveyor_produce::static_insert` sanitizer and
//! stores the sanitized `text/html` document with its provenance record and stripped counts in the
//! document metadata. An empty or oversized capture is refused field-scoped before anything is
//! stored.
//!
//! `media.render_static_insert` verifies a stored document is an active `text/html` document and
//! enqueues exactly one `media.render_html` job in PNG format carrying the sanitized HTML, the
//! requested viewport and output name. A non-HTML or unknown document is refused field-scoped
//! before any job row is written.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::static_insert as pure;
use conveyor_store as store;

use crate::documents::actions::{DocumentOut, NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::media::{MediaJobOut, RenderFormat, RenderHtmlIn, enqueue_render_html};
use crate::{ActionError, FieldError, HandlerCtx};

/// The capture action's name.
pub const CAPTURE_ACTION: &str = "media.capture_static_insert";
/// The still-render action's name.
pub const RENDER_ACTION: &str = "media.render_static_insert";

/// The default viewport for a static-insert still.
const DEFAULT_WIDTH: u32 = 1000;
const DEFAULT_HEIGHT: u32 = 800;
/// The smallest and largest screenshot a static-insert still may ask for.
const MIN_DIMENSION: u32 = 64;
const MAX_DIMENSION: u32 = 4096;
/// The output stem when the caller names none.
const DEFAULT_NAME: &str = "static-insert";

/// `media.capture_static_insert` input.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptureStaticInsertIn {
    /// The captured HTML inline. Pass exactly one of `html` and `document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// A stored `text/html` document id. Pass exactly one of `html` and `document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Uuid>,
    /// The source message id (provenance).
    pub source_message_id: String,
    /// The capture time, UTC (provenance).
    pub captured_at: String,
    /// The run address the capture belongs to (provenance).
    pub run_address: String,
    /// The deployed revision SHA the capture came from (provenance).
    pub deployed_sha: String,
    /// The stored document's display title; defaults to one derived from the message id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The app origin whose absolute image URLs are same-origin brand imagery (e.g. `https://host`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

/// `media.capture_static_insert` output.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CaptureStaticInsertOut {
    /// The stored sanitized `text/html` document.
    pub document: DocumentOut,
    /// The number of `<script>` blocks removed.
    pub stripped_scripts: u32,
    /// The number of remote `<img>` pixels removed.
    pub stripped_pixels: u32,
    /// The number of `/b/{token}` and `/b/m/{ref}` links redacted.
    pub redacted_links: u32,
    /// The stored sanitized byte length.
    pub byte_size: usize,
}

/// `media.render_static_insert` input.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderStaticInsertIn {
    /// The sanitized static-insert document id (an active `text/html` document).
    pub document: Uuid,
    /// The PNG viewport width; defaults to 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// The PNG viewport height; defaults to 800.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The output file stem; defaults to `static-insert`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Capture, sanitize and store one static-insert document with its provenance record.
#[crate::action(
    name = "media.capture_static_insert",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_capture_static_insert(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CaptureStaticInsertIn,
) -> Result<CaptureStaticInsertOut, ActionError> {
    let source_message_id = input.source_message_id.trim();
    let captured_at = input.captured_at.trim();
    let run_address = input.run_address.trim();
    let deployed_sha = input.deployed_sha.trim();
    for (field, value) in [
        ("source_message_id", source_message_id),
        ("captured_at", captured_at),
        ("run_address", run_address),
        ("deployed_sha", deployed_sha),
    ] {
        if value.is_empty() {
            return Err(invalid(field, "empty", format!("{field} is required")));
        }
    }

    let (raw_html, html_field) = match (&input.html, input.document) {
        (Some(html), None) => (html.clone(), "html"),
        (None, Some(document)) => {
            let record = store::document::get_document_tx(&mut *tx, ctx.tenant, document)
                .await
                .map_err(|error| {
                    tracing::error!(%error, %document, "capture_static_insert: read the source document");
                    ActionError::internal()
                })?
                .ok_or_else(|| {
                    invalid(
                        "document",
                        "not_found",
                        "no document this tenant has, or that has no bytes",
                    )
                })?;
            if record.status != "active" || record.object_key.is_none() {
                return Err(invalid(
                    "document",
                    "not_active",
                    "the source document is not active or has no stored bytes",
                ));
            }
            let content_type = content_type_of(&record.meta);
            if !is_html(content_type) {
                return Err(invalid(
                    "document",
                    "not_html",
                    format!("the source must be a text/html document, not {content_type:?}"),
                ));
            }
            let loaded = fetch_bytes(&mut *tx, ctx.tenant, document, CAPTURE_ACTION).await?;
            let text = String::from_utf8(loaded.bytes).map_err(|_| {
                invalid(
                    "document",
                    "not_utf8",
                    "the stored HTML document is not valid UTF-8",
                )
            })?;
            (text, "document")
        }
        (Some(_), Some(_)) => {
            return Err(invalid(
                "html",
                "conflict",
                "pass exactly one of html or document, not both",
            ));
        }
        (None, None) => {
            return Err(invalid(
                "html",
                "required",
                "pass exactly one of html or document",
            ));
        }
    };

    let sanitized =
        pure::sanitize(&raw_html, input.origin.as_deref()).map_err(|error| match error {
            pure::SanitizeError::Empty => {
                invalid(html_field, "empty", "the captured HTML is empty")
            }
            pure::SanitizeError::TooLarge { bytes, cap } => invalid(
                html_field,
                "too_large",
                format!("the captured HTML is {bytes} bytes; the cap is {cap} bytes"),
            ),
        })?;

    let provenance = pure::Provenance {
        source_message_id: source_message_id.to_owned(),
        captured_at: captured_at.to_owned(),
        run_address: run_address.to_owned(),
        deployed_sha: deployed_sha.to_owned(),
    };
    let mut meta = Map::new();
    provenance.insert_into(&mut meta);
    sanitized.insert_counts(&mut meta);
    meta.insert("sanitized".to_owned(), json!(true));

    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Static insert: {}", provenance.source_message_id));
    let (document, _version) = create_from_bytes(
        tx,
        &ctx.call(),
        NewBytesDocument {
            action: CAPTURE_ACTION,
            title: &title,
            content_type: "text/html",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(Value::Object(meta)),
        },
        sanitized.html.clone().into_bytes(),
    )
    .await?;

    Ok(CaptureStaticInsertOut {
        document,
        stripped_scripts: sanitized.stripped_scripts,
        stripped_pixels: sanitized.stripped_pixels,
        redacted_links: sanitized.redacted_links,
        byte_size: sanitized.byte_size,
    })
}

/// Enqueue a PNG render of a stored sanitized static-insert document.
#[crate::action(
    name = "media.render_static_insert",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_render_static_insert(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderStaticInsertIn,
) -> Result<MediaJobOut, ActionError> {
    let width = input.width.unwrap_or(DEFAULT_WIDTH);
    let height = input.height.unwrap_or(DEFAULT_HEIGHT);
    for (field, value) in [("width", width), ("height", height)] {
        if !(MIN_DIMENSION..=MAX_DIMENSION).contains(&value) {
            return Err(invalid(
                field,
                "out_of_range",
                format!("{field} must be between {MIN_DIMENSION} and {MAX_DIMENSION}"),
            ));
        }
    }

    let record = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document)
        .await
        .map_err(|error| {
            tracing::error!(%error, document = %input.document, "render_static_insert: read the document");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            invalid(
                "document",
                "not_found",
                "no document this tenant has, or that has no bytes",
            )
        })?;
    if record.status != "active" || record.object_key.is_none() {
        return Err(invalid(
            "document",
            "not_active",
            "the static insert document is not active or has no stored bytes",
        ));
    }
    let content_type = content_type_of(&record.meta);
    if !is_html(content_type) {
        return Err(invalid(
            "document",
            "not_html",
            format!("the static insert must be a text/html document, not {content_type:?}"),
        ));
    }
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, input.document, RENDER_ACTION).await?;
    let html = String::from_utf8(loaded.bytes).map_err(|_| {
        invalid(
            "document",
            "not_utf8",
            "the stored HTML document is not valid UTF-8",
        )
    })?;
    if html.trim().is_empty() {
        return Err(invalid(
            "document",
            "empty",
            "the stored static insert has no HTML",
        ));
    }

    let name = input
        .name
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| DEFAULT_NAME.to_owned());
    let render = RenderHtmlIn {
        documents: None,
        format: Some(RenderFormat::Png),
        width: Some(width),
        height: Some(height),
        wait_ms: None,
        name: Some(name),
        html: Some(html),
        input: None,
        ..Default::default()
    };
    enqueue_render_html(tx, &ctx, render).await
}

/// The declared content type from a document row's metadata.
fn content_type_of(meta: &Value) -> &str {
    meta.get("content_type")
        .and_then(Value::as_str)
        .unwrap_or_default()
}

/// Whether a declared content type is `text/html` (parameters ignored).
fn is_html(content_type: &str) -> bool {
    content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .eq_ignore_ascii_case("text/html")
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
