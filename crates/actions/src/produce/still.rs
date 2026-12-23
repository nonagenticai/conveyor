//! `produce.still` — a composed title card, slide or thumbnail rendered to PNG (#1725 P7).
//!
//! The still is deterministic: the pure module in `conveyor-produce::still` escapes every string
//! and writes the HTML, and this action enqueues the existing `media.render_html` executor with
//! `format: png`. An optional stored document becomes the background image; it is resolved here so
//! the job carries a declared input the runner materialises under `work_dir/inputs/`.
//!
//! Raw HTML is deliberately **not** accepted: the action composes the document, so a caller cannot
//! put arbitrary markup into the renderer.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::still as pure;
use conveyor_store as store;

use crate::media::{MediaJobOut, RenderFormat, RenderHtmlIn, enqueue_render_html};
use crate::{ActionError, FieldError, HandlerCtx};

/// The default card size.
const DEFAULT_WIDTH: u32 = 1280;
const DEFAULT_HEIGHT: u32 = 720;
/// The smallest and largest screenshot the card may ask for.
const MIN_DIMENSION: u32 = 64;
const MAX_DIMENSION: u32 = 4096;
/// The title's floor and cap.
const MAX_TITLE_CHARS: usize = 500;
/// The cap on each optional text field.
const MAX_TEXT_CHARS: usize = 4_000;
/// The output stem when the caller names none.
const DEFAULT_NAME: &str = "still";

/// The card's colour scheme, as the action's schema sees it.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ThemeIn {
    /// Dark background, light text — the default.
    #[default]
    Dark,
    /// Light background, dark text.
    Light,
}

impl From<ThemeIn> for pure::Theme {
    fn from(theme: ThemeIn) -> Self {
        match theme {
            ThemeIn::Dark => pure::Theme::Dark,
            ThemeIn::Light => pure::Theme::Light,
        }
    }
}

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StillIn {
    /// The card's headline.
    pub title: String,
    /// A supporting line under the headline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Body copy under the subtitle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// A footer line (credit, date, series name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// The palette; absent means dark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeIn>,
    /// An active image document to use as the card's background.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_document: Option<Uuid>,
    /// Screenshot width; defaults to 1280.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Screenshot height; defaults to 720.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The output file stem; defaults to `still`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[crate::action(
    name = "produce.still",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_still(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StillIn,
) -> Result<MediaJobOut, ActionError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "empty", "a still needs a title"));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid(
            "title",
            "too_long",
            format!("a title is capped at {MAX_TITLE_CHARS} characters"),
        ));
    }
    for (field, value) in [
        ("subtitle", input.subtitle.as_deref()),
        ("body", input.body.as_deref()),
        ("footer", input.footer.as_deref()),
    ] {
        if value.is_some_and(|text| text.chars().count() > MAX_TEXT_CHARS) {
            return Err(invalid(
                field,
                "too_long",
                format!("{field} is capped at {MAX_TEXT_CHARS} characters"),
            ));
        }
    }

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

    // The background is an ordinary stored document; resolve it here so a wrong id or a
    // non-image is refused as the caller's error, not as a job that starts and fails.
    let (documents, background) = match input.background_document {
        None => (None, None),
        Some(document_id) => {
            let record = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, %document_id, "produce.still: read the background document");
                    ActionError::internal()
                })?
                .ok_or_else(|| {
                    invalid(
                        "background_document",
                        "not_found",
                        "no document this tenant has, or that has no bytes",
                    )
                })?;
            if record.status != "active" || record.object_key.is_none() {
                return Err(invalid(
                    "background_document",
                    "not_active",
                    "the background document is not active or has no stored bytes",
                ));
            }
            let content_type = record
                .meta
                .get("content_type")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            let name = pure::background_name(content_type).ok_or_else(|| {
                invalid(
                    "background_document",
                    "not_an_image",
                    format!(
                        "the background must be png, jpeg, webp, gif or avif, not {content_type:?}"
                    ),
                )
            })?;
            (
                Some(BTreeMap::from([(name.to_owned(), document_id)])),
                Some(name),
            )
        }
    };

    let name = input
        .name
        .clone()
        .unwrap_or_else(|| DEFAULT_NAME.to_owned());
    let html = pure::html(&pure::Still {
        title,
        subtitle: input.subtitle.as_deref(),
        body: input.body.as_deref(),
        footer: input.footer.as_deref(),
        theme: input.theme.unwrap_or_default().into(),
        background,
        width,
        height,
    });

    let render = RenderHtmlIn {
        documents,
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

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
