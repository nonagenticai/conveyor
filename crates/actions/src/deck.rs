//! The deck toolkit: two actions that turn the deck model into an artefact (issues #161 P3 and
//! #1802).
//!
//! A project reaches a deck through the broker, never through a library call. `decks.render`
//! takes the [`conveyor_deck::Deck`] model and renders it to OOXML (`.pptx`), PDF, or a ZIP of
//! one PNG per slide, and returns the artefact inline as base64 with its hash so a caller can
//! verify what it received.
//!
//! `media.generate_deck` is the persisted path: it builds a [`conveyor_deck::Deck`] from a flat
//! slide list and stores the `.pptx` through the documents surface's one byte writer, returning
//! the document id. A deck that belongs on the walkthrough/publish chain is a document, not an
//! invocation body; the inline form above stays for a caller that only wants the bytes.
//!
//! # Why the artefact rides inside the JSON document
//!
//! An action's output is JSON (CONTRACT §6), and the same declaration is the OpenAPI operation
//! and the MCP tool. A `.pptx` is not JSON, so it travels as `base64` beside its `media_type`,
//! `bytes` and `sha256` — the shape `models.render` and `documents.download` already use. The
//! inline form is deliberately capped at [`MAX_INLINE_BYTES`]: past that the right route is the
//! documents surface, which owns object storage and a URL, not an invocation body.
//!
//! # The base directory
//!
//! `to_pptx_in`/`to_pdf`/`to_pngs` resolve an image slide's relative path against a base
//! directory. That is correct here — the handler runs inside the server process, which owns the
//! job's work directory — so image layouts are served, not refused. What a caller may not do is
//! aim that read at the host filesystem: `base` must be `.` or start with `./`, or be an
//! absolute directory inside the server's working directory. `/etc` and any `..` segment are
//! refused on the `base` field before the deck is touched.
//!
//! # Refusals
//!
//! Every [`conveyor_deck::DeckError`] becomes `invalid_input` on the `deck` field: the model's
//! own [`conveyor_deck::DeckError::code`] is the field code and its message (which names the
//! slide and field for a layout refusal) is the detail. Nothing is written before the model
//! validates, so a refused deck leaves no row, no job and no artefact.

use std::path::{Path, PathBuf};

use conveyor_deck::{AnimationMetadata, Deck, DeckError, DeckNotes, Theme, ThemeIssue};
use conveyor_domain::TenantId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::{NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, sha256_hex};

/// The action's name, as the broker and the registry spell it.
pub const DECKS_RENDER: &str = "decks.render";

/// The `produce.deck` action's name (§10.4's deck primitive, #2331; WP-M6 D3 gate).
pub const PRODUCE_DECK: &str = "produce.deck";

/// The persisted deck action's name, as the broker and the registry spell it.
pub const GENERATE_DECK: &str = "media.generate_deck";

/// The layout catalogue action's name (#2346).
pub const DECKS_TEMPLATES: &str = "decks.templates";

/// The single-slide preview action's name (#2346).
pub const DECKS_SLIDE_PREVIEW: &str = "decks.slide_preview";

/// The largest artefact this action will carry inline, in bytes.
///
/// Past it the caller is pointed at the documents route: an invocation body is not an object
/// store, and a 4 MiB deck encoded as base64 is a ~5.4 MiB request/response cycle nobody planned
/// for.
pub const MAX_INLINE_BYTES: usize = 256 * 1024;

/// The `.pptx` MIME type.
const PPTX_MEDIA_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.presentation";
/// A PDF document.
const PDF_MEDIA_TYPE: &str = "application/pdf";
/// A ZIP archive — the shape a `png` request returns, one entry per slide.
const ZIP_MEDIA_TYPE: &str = "application/zip";
/// The Office theme package (`.thmx`) MIME type.
const THMX_MEDIA_TYPE: &str = "application/vnd.ms-officetheme";
/// The PowerPoint template (`.potx`) MIME type.
const POTX_MEDIA_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.template";

/// The artefacts the deck model renders to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum DeckFormat {
    /// A PowerPoint OOXML package, written by `conveyor-deck` itself.
    Pptx,
    /// One PDF page per slide.
    Pdf,
    /// A ZIP of one PNG per slide.
    Png,
    /// An Office theme package (`.thmx`) carrying the theme's `theme1.xml`.
    Thmx,
    /// A PowerPoint template (`.potx`) of the deck, with the template main content type.
    Potx,
}

impl DeckFormat {
    /// The wire name, exactly as the input carried it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pptx => "pptx",
            Self::Pdf => "pdf",
            Self::Png => "png",
            Self::Thmx => "thmx",
            Self::Potx => "potx",
        }
    }

    /// The MIME type of the artefact this format produces.
    pub fn media_type(self) -> &'static str {
        match self {
            Self::Pptx => PPTX_MEDIA_TYPE,
            Self::Pdf => PDF_MEDIA_TYPE,
            Self::Png => ZIP_MEDIA_TYPE,
            Self::Thmx => THMX_MEDIA_TYPE,
            Self::Potx => POTX_MEDIA_TYPE,
        }
    }

    /// The file extension used for a stored document's title.
    fn extension(self) -> &'static str {
        match self {
            Self::Pptx => "pptx",
            Self::Pdf => "pdf",
            Self::Png => "zip",
            Self::Thmx => "thmx",
            Self::Potx => "potx",
        }
    }
}

/// Where a rendered artefact should go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum DeckDestination {
    /// Base64 in the response, capped at [`MAX_INLINE_BYTES`].
    #[default]
    Inline,
    /// Stored as a tenant document; the response carries its id, not its bytes.
    Document,
}

/// A stored design-theme document reference.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThemeDocument {
    /// The tenant document holding a `design-theme` JSON profile.
    pub document_id: Uuid,
}

/// A theme supplied to a deck action: a name, an inline profile, or a stored design-theme
/// document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum ThemeInput {
    /// `conveyor` or `default` (the plain conveyor theme); any other name is refused.
    Named(String),
    /// A stored `design-theme` document by id.
    Document(ThemeDocument),
    /// An inline [`Theme`] profile.
    Inline(Theme),
}

/// The input: one deck and the format to render it to.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeckRenderIn {
    /// The deck model, exactly as `conveyor-deck` deserializes it.
    pub deck: Deck,
    /// The artefact to produce.
    pub format: DeckFormat,
    /// The directory an image slide's relative path resolves against.
    #[serde(default = "default_base")]
    pub base: String,
    /// An optional theme: a name (`conveyor`/`default`), an inline theme profile, or a stored
    /// design-theme document. Overrides a theme carried inside `deck`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeInput>,
    /// `inline` (default) or `document`.
    #[serde(rename = "as", default)]
    pub destination: DeckDestination,
}

/// `.` — the process working directory, which is the job's work directory in the server.
fn default_base() -> String {
    ".".to_owned()
}

/// The rendered artefact: its bytes inline, with the identity a caller can verify them by.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeckRenderOut {
    /// `pptx`, `pdf`, `png`, `thmx` or `potx`, exactly as requested.
    pub format: String,
    /// The artefact's MIME type. A `png` request is a ZIP of PNGs.
    pub media_type: String,
    /// The artefact's length before base64, in bytes.
    pub bytes: u64,
    /// SHA-256 of the artefact, lowercase hex.
    pub sha256: String,
    /// The number of slides rendered — the PDF's page count and the PNG ZIP's entry count.
    pub pages: u64,
    /// The artefact itself, standard base64 (padded); empty in document mode.
    pub base64: String,
    /// The stored document's id, in `document` mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
}

/// The canonical approval target a deck render authorises: the format plus the sha256 of the
/// typed input. The target is computed from the input alone (never from a clock or a random id),
/// so `approvals.request` stores exactly the target the invocation compares against and an
/// approval for one deck input can never authorise another.
pub fn deck_approval_target(input: &DeckRenderIn) -> Result<String, String> {
    let canonical = serde_json::to_vec(input).map_err(|error| error.to_string())?;
    Ok(format!(
        "deck/{}/{}",
        input.format.as_str(),
        sha256_hex(&canonical)
    ))
}

/// `decks.render`'s approval target function (`approval_target = "target_decks_render"`).
pub fn target_decks_render(input: &DeckRenderIn) -> Result<String, String> {
    deck_approval_target(input)
}

/// `produce.deck`'s approval target function (`approval_target = "target_produce_deck"`).
pub fn target_produce_deck(input: &DeckRenderIn) -> Result<String, String> {
    deck_approval_target(input)
}

/// Render one deck to the requested artefact.
#[crate::action(
    name = "decks.render",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_decks_render"
)]
async fn decks_render(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeckRenderIn,
) -> Result<DeckRenderOut, ActionError> {
    render_deck_async(tx, &ctx, &input, DECKS_RENDER).await
}

/// `produce.deck` — §10.4's name for the deck primitive (#2331), over `decks.render`'s one
/// renderer (`crates/deck`). The model, the three formats, the base-directory rules and the
/// inline cap are `decks.render`'s; this action adds a name, never a second renderer.
#[crate::action(
    name = "produce.deck",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_produce_deck"
)]
async fn produce_deck(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeckRenderIn,
) -> Result<DeckRenderOut, ActionError> {
    render_deck_async(tx, &ctx, &input, PRODUCE_DECK).await
}

/// Enforce the tenant approval policy for a deck action before an artefact is returned or
/// stored (WP-M6 D3).
///
/// The action declares an `approval_target`, so `approval_policies.get`/`set` treat it as a
/// governed action and the tenant's `approval` row decides how it is gated:
/// * an in-force earned `auto` waiver (`store::approval_policy::waives`) admits the call without
///   an approval;
/// * otherwise the call must name an approved approval for this action and the exact
///   `deck/<format>/<sha256>` target (`require_approval_tx`), and the tenant's `required_decisions`
///   floor applies — the strict human-only default when no policy row exists.
///
/// Validation (the base rule, the deck model and theme resolution) runs before this gate, so a
/// malformed request keeps its typed 422 refusal rather than becoming an approval refusal; no
/// output is returned and no document is stored until the gate passes.
async fn enforce_deck_approval_gate(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &'static str,
    input: &DeckRenderIn,
) -> Result<(), ActionError> {
    let target = deck_approval_target(input).map_err(|detail| {
        ActionError::invalid_input(vec![FieldError {
            field: "input".to_owned(),
            code: "invalid_value".to_owned(),
            detail,
        }])
    })?;
    let waived = conveyor_store::approval_policy::waives(&mut *tx, ctx.tenant, action)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read approval policy");
            ActionError::internal()
        })?;
    if waived {
        return Ok(());
    }
    crate::control::approvals::require_approval_tx(&mut *tx, ctx, action, &target, ctx.approval_id)
        .await?;
    Ok(())
}

/// What the caller's `theme` input resolved to: nothing supplied, the plain conveyor theme
/// (overriding any deck theme), or an explicit profile.
#[allow(clippy::large_enum_variant)]
enum ThemeChoice {
    Unspecified,
    Plain,
    Theme(Theme),
}

/// The handler's whole body for an invocation: resolves a stored theme document and can store
/// the rendered artefact past the inline cap.
async fn render_deck_async(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: &DeckRenderIn,
    action: &'static str,
) -> Result<DeckRenderOut, ActionError> {
    let base = resolve_base(&input.base)?;
    let choice = resolve_theme(tx, ctx.tenant, action, input.theme.as_ref()).await?;
    let mut deck = input.deck.clone();
    match choice {
        ThemeChoice::Unspecified => {}
        ThemeChoice::Plain => deck.set_theme(None),
        ThemeChoice::Theme(theme) => deck.set_theme(Some(theme)),
    }
    let (artefact, pages) = render_artefact(&deck, input.format, &base)?;
    enforce_deck_approval_gate(&mut *tx, ctx, action, input).await?;
    match input.destination {
        DeckDestination::Inline => {
            if artefact.len() > MAX_INLINE_BYTES {
                return Err(too_large_refusal(&artefact));
            }
            Ok(inline_out(input.format, artefact, pages))
        }
        DeckDestination::Document => {
            let bytes = artefact.len() as u64;
            let sha256 = sha256_hex(&artefact);
            let title = output_title(&deck, input.format);
            let (document, _size) = create_from_bytes(
                tx,
                &ctx.call(),
                NewBytesDocument {
                    action,
                    title: &title,
                    content_type: input.format.media_type(),
                    kind: "document",
                    project_id: None,
                    card_id: None,
                    parent_document_id: None,
                    category: None,
                    unit: None,
                    meta: None,
                },
                artefact,
            )
            .await?;
            let document_id = Uuid::parse_str(&document.id).map_err(|error| {
                tracing::error!(%error, document = %document.id, "the stored deck's id is not a uuid");
                ActionError::internal()
            })?;
            Ok(DeckRenderOut {
                format: input.format.as_str().to_owned(),
                media_type: input.format.media_type().to_owned(),
                bytes,
                sha256,
                pages,
                base64: String::new(),
                document_id: Some(document_id),
            })
        }
    }
}

/// The handler's whole body for the no-database path: inline theme only, inline output.
#[cfg(test)]
fn render_deck(input: &DeckRenderIn) -> Result<DeckRenderOut, ActionError> {
    let base = resolve_base(&input.base)?;
    let mut deck = input.deck.clone();
    match &input.theme {
        None => {}
        Some(ThemeInput::Named(name)) => match name.trim() {
            "conveyor" | "default" => deck.set_theme(None),
            other => return Err(unsupported_theme(other)),
        },
        Some(ThemeInput::Inline(theme)) => {
            theme.validate().map_err(theme_refusal)?;
            deck.set_theme(Some(theme.clone()));
        }
        Some(ThemeInput::Document(reference)) => {
            return Err(invalid_field(
                "theme",
                "unsupported",
                format!(
                    "the stored design-theme document `{}` needs the invocation path",
                    reference.document_id
                ),
            ));
        }
    }
    let (artefact, pages) = render_artefact(&deck, input.format, &base)?;
    if artefact.len() > MAX_INLINE_BYTES {
        return Err(too_large_refusal(&artefact));
    }
    Ok(inline_out(input.format, artefact, pages))
}

/// Render one deck (theme already applied) into `format`, returning its bytes and page count.
fn render_artefact(
    deck: &Deck,
    format: DeckFormat,
    base: &Path,
) -> Result<(Vec<u8>, u64), ActionError> {
    let bytes = match format {
        DeckFormat::Pptx => conveyor_deck::to_pptx_in(deck, base),
        DeckFormat::Pdf => conveyor_deck::to_pdf(deck, base),
        DeckFormat::Png => png_archive(deck, base),
        DeckFormat::Thmx => conveyor_deck::to_thmx(deck.theme()),
        DeckFormat::Potx => conveyor_deck::to_potx_in(deck, base),
    }
    .map_err(deck_error)?;
    let pages = match format {
        DeckFormat::Thmx => 0,
        _ => deck.slides.len() as u64,
    };
    Ok((bytes, pages))
}

fn inline_out(format: DeckFormat, artefact: Vec<u8>, pages: u64) -> DeckRenderOut {
    use base64::Engine as _;

    DeckRenderOut {
        format: format.as_str().to_owned(),
        media_type: format.media_type().to_owned(),
        bytes: artefact.len() as u64,
        sha256: sha256_hex(&artefact),
        pages,
        base64: base64::engine::general_purpose::STANDARD.encode(&artefact),
        document_id: None,
    }
}

fn too_large_refusal(artefact: &[u8]) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: "deck".to_owned(),
        code: "too_large".to_owned(),
        detail: format!(
            "the rendered deck is {} bytes; the inline cap is {MAX_INLINE_BYTES} — post it to \
             the documents route instead",
            artefact.len()
        ),
    }])
}

/// Resolve the `theme` input: a name, an inline profile, or a stored `design-theme` document.
async fn resolve_theme(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: &str,
    input: Option<&ThemeInput>,
) -> Result<ThemeChoice, ActionError> {
    let Some(input) = input else {
        return Ok(ThemeChoice::Unspecified);
    };
    let theme = match input {
        ThemeInput::Named(name) => {
            return match name.trim() {
                "conveyor" | "default" => Ok(ThemeChoice::Plain),
                other => Err(unsupported_theme(other)),
            };
        }
        ThemeInput::Inline(theme) => theme.clone(),
        ThemeInput::Document(reference) => {
            let loaded = fetch_bytes(&mut *tx, tenant, reference.document_id, action).await?;
            if loaded.content_type != "application/json" {
                return Err(invalid_field(
                    "theme",
                    "not_a_theme",
                    format!(
                        "the document `{}` is {}, not a design-theme JSON profile",
                        reference.document_id, loaded.content_type
                    ),
                ));
            }
            conveyor_deck::theme::from_document_bytes(&loaded.bytes).map_err(|reason| {
                invalid_field(
                    "theme",
                    "not_a_theme",
                    format!(
                        "the document `{}` is not a theme profile: {reason}",
                        reference.document_id
                    ),
                )
            })?
        }
    };
    theme.validate().map_err(theme_refusal)?;
    Ok(ThemeChoice::Theme(theme))
}

fn theme_refusal(issue: ThemeIssue) -> ActionError {
    invalid_field(
        "theme",
        "invalid_theme",
        format!("theme field `{}`: {}", issue.field, issue.reason),
    )
}

fn unsupported_theme(name: &str) -> ActionError {
    invalid_field(
        "theme",
        "unsupported",
        format!(
            "{name:?} is not a theme this writer can apply; name `conveyor` or `default`, supply \
             an inline theme profile, or name a stored design-theme document"
        ),
    )
}

/// The stored document's title: the deck title plus the format's extension.
fn output_title(deck: &Deck, format: DeckFormat) -> String {
    let title = deck.title.trim();
    let stem = if title.is_empty() { "deck" } else { title };
    format!("{stem}.{}", format.extension())
}

/// Package the deck's PNGs with `conveyor-deck`'s own stored-ZIP writer.
///
/// Entry names are `slide-1.png`, `slide-2.png`, … in presentation order. Using the deck crate's
/// writer rather than a zip dependency keeps one deterministic archive implementation in the
/// workspace.
fn png_archive(deck: &Deck, base: &Path) -> Result<Vec<u8>, DeckError> {
    let pages = conveyor_deck::to_pngs(deck, base)?;
    let names: Vec<String> = (1..=pages.len())
        .map(|number| format!("slide-{number}.png"))
        .collect();
    let parts: Vec<(&str, &[u8])> = names
        .iter()
        .zip(&pages)
        .map(|(name, png)| (name.as_str(), png.as_slice()))
        .collect();
    conveyor_deck::zip_parts(&parts)
}

/// Map the deck model's typed refusal onto the action's field vocabulary.
///
/// The model's own slug becomes the field code, so `empty_bullets` in a problem document is
/// directly traceable to `DeckError::EmptyBullets`; its message already names the slide and the
/// field.
fn deck_error(error: DeckError) -> ActionError {
    let field = match &error {
        DeckError::InvalidTheme { .. } => "theme",
        _ => "deck",
    };
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: error.code().to_owned(),
        detail: error.to_string(),
    }])
}

/// The `base` refusal: a shape check plus confinement to the server's working directory.
///
/// The base exists so a project's image files can be read from the job's own work directory.
/// The rule keeps that intent while refusing the two ways a caller could aim it at the host:
///
/// - any `..` segment, checked for both separators so the refusal does not depend on the
///   platform reading it;
/// - an absolute path outside the process working directory (`/etc`), and a relative path that
///   is not `.`-anchored (`work`), because neither is a directory the server handed this job.
fn resolve_base(raw: &str) -> Result<PathBuf, ActionError> {
    let raw = raw.trim();
    let refuse = |detail: &str| {
        ActionError::invalid_input(vec![FieldError {
            field: "base".to_owned(),
            code: "invalid_value".to_owned(),
            detail: detail.to_owned(),
        }])
    };
    if raw.is_empty() {
        return Err(refuse(
            "must not be empty; use `.` for the job's work directory",
        ));
    }
    if raw.split(['/', '\\']).any(|segment| segment == "..") {
        return Err(refuse(
            "must not contain a `..` segment; image paths resolve inside the base",
        ));
    }

    let path = Path::new(raw);
    if path.is_absolute() {
        let working_directory = std::env::current_dir().map_err(|_| ActionError::internal())?;
        if !path.starts_with(&working_directory) {
            return Err(refuse(
                "an absolute base must be inside the server's working directory; use `.` or a \
                 `./…` path for the job's work directory",
            ));
        }
        return Ok(path.to_path_buf());
    }
    if raw == "." || raw.starts_with("./") || raw.starts_with(".\\") {
        return Ok(path.to_path_buf());
    }
    Err(refuse(
        "must be `.`, a `./…` path, or an absolute directory inside the server's working \
         directory",
    ))
}

// ── the layout catalogue: `decks.templates` (#2346) ─────────────────────────────────────────

/// The input: none. The catalogue is the deck model's own v1 layout set, so it takes no
/// parameters.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeckTemplatesIn {}

/// One layout's catalogue entry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeckLayoutTemplate {
    /// The `layout` tag a slide of this kind carries on the wire.
    pub layout: String,
    /// What the layout renders.
    pub description: String,
    /// The slide fields the layout requires.
    pub required: Vec<String>,
    /// The slide fields the layout accepts but does not require.
    pub optional: Vec<String>,
    /// A valid [`conveyor_deck::Slide`] of this layout, serialised back through the same enum.
    pub example: conveyor_deck::Slide,
}

/// The output: every layout the model can render, in catalogue order.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeckTemplatesOut {
    /// The layouts, ordered `title`, `bullets`, `image`, `notes`.
    pub layouts: Vec<DeckLayoutTemplate>,
    /// How many layouts the catalogue carries.
    pub count: u64,
}

/// List the deck model's v1 layouts with their fields and a valid example slide.
#[crate::action(
    name = "decks.templates",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 10000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn decks_templates(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    _input: DeckTemplatesIn,
) -> Result<DeckTemplatesOut, ActionError> {
    Ok(deck_templates())
}

/// The handler's whole body, split out so the tests can call it without a database connection.
///
/// The four entries are [`conveyor_deck::Slide`]'s variants in declaration order; each
/// `example` is a real model value, so a caller that tags a slide with the named `layout` and
/// fills `required` is guaranteed a shape the writer accepts (an `image` slide still needs its
/// file on disk when it is rendered).
pub fn deck_templates() -> DeckTemplatesOut {
    let layouts = vec![
        DeckLayoutTemplate {
            layout: "title".to_owned(),
            description: "A centred title and an optional subtitle.".to_owned(),
            required: vec!["title".to_owned()],
            optional: vec!["subtitle".to_owned()],
            example: conveyor_deck::Slide::Title {
                title: "Deck title".to_owned(),
                subtitle: Some("A subtitle".to_owned()),
            },
        },
        DeckLayoutTemplate {
            layout: "bullets".to_owned(),
            description: "An optional title above a non-empty list of bullet lines.".to_owned(),
            required: vec!["bullets".to_owned()],
            optional: vec!["title".to_owned()],
            example: conveyor_deck::Slide::Bullets {
                title: Some("Findings".to_owned()),
                bullets: vec!["First point".to_owned(), "Second point".to_owned()],
            },
        },
        DeckLayoutTemplate {
            layout: "image".to_owned(),
            description: "An optional title, one PNG or JPEG image, and an optional caption."
                .to_owned(),
            required: vec!["image".to_owned()],
            optional: vec!["title".to_owned(), "caption".to_owned()],
            example: conveyor_deck::Slide::Image {
                title: Some("Figure".to_owned()),
                image: "images/figure-1.png".to_owned(),
                caption: Some("A caption".to_owned()),
            },
        },
        DeckLayoutTemplate {
            layout: "notes".to_owned(),
            description: "A title whose speaker notes are written to the slide's notes part."
                .to_owned(),
            required: vec!["title".to_owned(), "notes".to_owned()],
            optional: Vec::new(),
            example: conveyor_deck::Slide::Notes {
                title: "Speaker notes".to_owned(),
                notes: vec!["One paragraph.".to_owned(), "Another paragraph.".to_owned()],
            },
        },
    ];
    DeckTemplatesOut {
        count: layouts.len() as u64,
        layouts,
    }
}

// ── the single-slide preview: `decks.slide_preview` (#2346) ─────────────────────────────────

/// The input: one deck, the 1-based slide to render, and the directory image paths resolve
/// against — the same `base` rule and `theme`/`as` contract as `decks.render`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeckSlidePreviewIn {
    /// The deck model, exactly as `conveyor-deck` deserializes it.
    pub deck: Deck,
    /// The slide to render, 1-based — the number `decks.render`'s `slide-<n>.png` uses.
    pub slide_index: u32,
    /// The directory an image slide's relative path resolves against.
    #[serde(default = "default_base")]
    pub base: String,
    /// An optional theme: a name (`conveyor`/`default`), an inline theme profile, or a stored
    /// design-theme document. Overrides a theme carried inside `deck`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeInput>,
    /// `inline` (default) or `document`.
    #[serde(rename = "as", default)]
    pub destination: DeckDestination,
}

/// The previewed slide: its PNG inline (or stored as a document), with the identity a caller
/// can verify it by.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DeckSlidePreviewOut {
    /// Always `png`.
    pub format: String,
    /// The artefact's MIME type — always `image/png`.
    pub media_type: String,
    /// The 1-based slide the PNG renders, echoing the request.
    pub slide_index: u32,
    /// The PNG's length before base64, in bytes.
    pub bytes: u64,
    /// SHA-256 of the PNG, lowercase hex.
    pub sha256: String,
    /// The PNG itself, standard base64 (padded); empty in document mode.
    pub base64: String,
    /// The stored document's id, in `document` mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
}

/// Render exactly one slide of a deck as a PNG.
#[crate::action(
    name = "decks.slide_preview",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn decks_slide_preview(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeckSlidePreviewIn,
) -> Result<DeckSlidePreviewOut, ActionError> {
    preview_slide_async(tx, &ctx, &input, DECKS_SLIDE_PREVIEW).await
}

/// The handler's whole body: resolves a stored theme document and can store the PNG past the
/// inline cap, exactly as `decks.render` does.
async fn preview_slide_async(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: &DeckSlidePreviewIn,
    action: &str,
) -> Result<DeckSlidePreviewOut, ActionError> {
    let base = resolve_base(&input.base)?;
    let choice = resolve_theme(tx, ctx.tenant, action, input.theme.as_ref()).await?;
    let mut deck = input.deck.clone();
    match choice {
        ThemeChoice::Unspecified => {}
        ThemeChoice::Plain => deck.set_theme(None),
        ThemeChoice::Theme(theme) => deck.set_theme(Some(theme)),
    }
    let png = render_slide_png(&deck, input.slide_index, &base)?;
    match input.destination {
        DeckDestination::Inline => {
            if png.len() > MAX_INLINE_BYTES {
                return Err(slide_too_large_refusal(png.len()));
            }
            Ok(preview_inline(input.slide_index, png))
        }
        DeckDestination::Document => {
            let bytes = png.len() as u64;
            let sha256 = sha256_hex(&png);
            let title = preview_document_title(&deck, input.slide_index);
            let (document, _size) = create_from_bytes(
                tx,
                &ctx.call(),
                NewBytesDocument {
                    action,
                    title: &title,
                    content_type: "image/png",
                    kind: "document",
                    project_id: None,
                    card_id: None,
                    parent_document_id: None,
                    category: None,
                    unit: None,
                    meta: None,
                },
                png,
            )
            .await?;
            let document_id = Uuid::parse_str(&document.id).map_err(|error| {
                tracing::error!(%error, document = %document.id, "the stored slide's id is not a uuid");
                ActionError::internal()
            })?;
            Ok(DeckSlidePreviewOut {
                format: "png".to_owned(),
                media_type: "image/png".to_owned(),
                slide_index: input.slide_index,
                bytes,
                sha256,
                base64: String::new(),
                document_id: Some(document_id),
            })
        }
    }
}

/// The handler's whole body for the no-database path: inline theme only, inline output.
///
/// The deck's PNGs are rendered in order and the requested one is returned, so the preview of
/// slide `n` is byte-identical to the `slide-n.png` entry in a `decks.render` ZIP. `slide_index`
/// is 1-based; `0` and any index past the last slide are refused on the field. A PNG past the
/// inline cap is refused by size; use `as: "document"` through the invocation path to store it.
pub fn slide_preview(input: &DeckSlidePreviewIn) -> Result<DeckSlidePreviewOut, ActionError> {
    let base = resolve_base(&input.base)?;
    let mut deck = input.deck.clone();
    match &input.theme {
        None => {}
        Some(ThemeInput::Named(name)) => match name.trim() {
            "conveyor" | "default" => deck.set_theme(None),
            other => return Err(unsupported_theme(other)),
        },
        Some(ThemeInput::Inline(theme)) => {
            theme.validate().map_err(theme_refusal)?;
            deck.set_theme(Some(theme.clone()));
        }
        Some(ThemeInput::Document(reference)) => {
            return Err(invalid_field(
                "theme",
                "unsupported",
                format!(
                    "the stored design-theme document `{}` needs the invocation path",
                    reference.document_id
                ),
            ));
        }
    }
    if input.destination == DeckDestination::Document {
        return Err(invalid_field(
            "as",
            "unsupported",
            "document output needs the invocation path",
        ));
    }
    let png = render_slide_png(&deck, input.slide_index, &base)?;
    if png.len() > MAX_INLINE_BYTES {
        return Err(slide_too_large_refusal(png.len()));
    }
    Ok(preview_inline(input.slide_index, png))
}

/// Render the requested 1-based slide to PNG, refusing an index outside the deck.
fn render_slide_png(deck: &Deck, slide_index: u32, base: &Path) -> Result<Vec<u8>, ActionError> {
    if slide_index == 0 {
        return Err(invalid_field(
            "slide_index",
            "out_of_range",
            "slides are 1-based; the first slide is 1",
        ));
    }
    let pages = conveyor_deck::to_pngs(deck, base).map_err(deck_error)?;
    let count = pages.len();
    let index = slide_index as usize;
    pages.into_iter().nth(index - 1).ok_or_else(|| {
        invalid_field(
            "slide_index",
            "out_of_range",
            format!("slide {index} is out of range; the deck has {count} slide(s)"),
        )
    })
}

fn preview_inline(slide_index: u32, png: Vec<u8>) -> DeckSlidePreviewOut {
    use base64::Engine as _;

    DeckSlidePreviewOut {
        format: "png".to_owned(),
        media_type: "image/png".to_owned(),
        slide_index,
        bytes: png.len() as u64,
        sha256: sha256_hex(&png),
        base64: base64::engine::general_purpose::STANDARD.encode(&png),
        document_id: None,
    }
}

fn slide_too_large_refusal(size: usize) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: "slide_index".to_owned(),
        code: "too_large".to_owned(),
        detail: format!(
            "the rendered slide is {size} bytes; the inline cap is {MAX_INLINE_BYTES} — render \
             with `as: \"document\"` to store it instead"
        ),
    }])
}

/// The stored preview document's title: the deck title, slide number and `.png` extension.
fn preview_document_title(deck: &Deck, slide_index: u32) -> String {
    let title = deck.title.trim();
    let stem = if title.is_empty() { "deck" } else { title };
    format!("{stem}-slide-{slide_index}.png")
}

// ── the persisted path: `media.generate_deck` (#1802) ───────────────────────────────────────

/// One slide of the persisted deck input.
///
/// The layout names one of `conveyor-deck`'s renderable layouts: `title`, `bullets` (the
/// default), `image` or `notes`. An `image` slide is sourced from a tenant document
/// (`image_document`) or inline base64 bytes (`image_base64`) — never a host path. Every layout
/// carries speaker notes: the `notes` layout inline, and the `title`, `bullets` and `image`
/// layouts through the deck's notes sidecar. An optional `subtitle` is carried by the `title`
/// layout only.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GenerateDeckSlide {
    /// `title`, `bullets` (the default), `image` or `notes`.
    pub layout: Option<String>,
    /// The slide title. Must not be empty.
    pub title: String,
    /// The optional subtitle, used by the `title` layout only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// The bullet lines; used by the `bullets` layout and empty otherwise.
    #[serde(default)]
    pub bullets: Vec<String>,
    /// The speaker notes, one paragraph per line; used by every layout (`notes` inline, the
    /// others through the deck's notes sidecar).
    pub notes: Option<String>,
    /// The caption, when the layout is `image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// The tenant document holding a PNG or JPEG screenshot, for the `image` layout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_document: Option<Uuid>,
    /// Inline standard-base64 PNG or JPEG bytes, for the `image` layout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_base64: Option<String>,
}

/// One output format `media.generate_deck` can store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum GenerateDeckFormat {
    /// The OOXML `.pptx` package.
    Pptx,
    /// One PDF page per slide.
    Pdf,
}

/// The persisted deck input: a title, the slides in order, and where the document goes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GenerateDeckIn {
    /// The deck's title, carried by the [`conveyor_deck::Deck`] model.
    pub title: String,
    /// The slides in presentation order. At least one.
    pub slides: Vec<GenerateDeckSlide>,
    /// The requested theme: a name (`conveyor`/`default`), an inline theme profile, or a stored
    /// design-theme document. An unknown name or non-theme document is refused by field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeInput>,
    /// The stored document's title. Defaults to the deck title.
    pub name: Option<String>,
    /// Per-slide entrance animations and transitions, carried into the pptx.
    #[serde(default)]
    pub animation: Option<AnimationMetadata>,
    /// The formats to store; defaults to `["pptx"]`. Accepts `pptx`, `pdf`, or both.
    #[serde(default)]
    pub formats: Option<Vec<GenerateDeckFormat>>,
}

/// The persisted deck: the created document and what it holds.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GenerateDeckOut {
    /// The primary stored document: the `.pptx` when one was requested, else the PDF.
    pub document_id: Uuid,
    /// The primary document's MIME type.
    pub content_type: String,
    /// How many slides the deck carries.
    pub slide_count: usize,
    /// The primary document's length, in bytes.
    pub size_bytes: usize,
    /// The stored `.pptx` document, when one was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pptx_document_id: Option<Uuid>,
    /// The stored `.pptx` length, when one was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pptx_size_bytes: Option<usize>,
    /// The stored PDF document, when one was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_document_id: Option<Uuid>,
    /// The stored PDF length, when one was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_size_bytes: Option<usize>,
}

/// Build a deck from the input's slide list and store it as a tenant document.
#[crate::action(
    name = "media.generate_deck",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_generate_deck(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GenerateDeckIn,
) -> Result<GenerateDeckOut, ActionError> {
    // Render first: nothing is written, and no object is stored, until the whole input
    // validates and every requested package is in memory.
    let theme_choice = resolve_theme(tx, ctx.tenant, GENERATE_DECK, input.theme.as_ref()).await?;
    let formats = requested_formats(input.formats.as_deref())?;
    let (mut deck, notes) = build_deck(tx, ctx.tenant, &input).await?;
    if let ThemeChoice::Theme(theme) = theme_choice {
        deck.set_theme(Some(theme));
    }

    let mut pptx_bytes = None;
    let mut pdf_bytes = None;
    for format in formats {
        match format {
            GenerateDeckFormat::Pptx => {
                if pptx_bytes.is_none() {
                    // Images are inline data URIs or never touch the base; `.` is the process
                    // working directory, the same base `decks.render` uses by default.
                    pptx_bytes = Some(
                        conveyor_deck::to_pptx_in_with_notes(&deck, Path::new("."), &notes)
                            .map_err(deck_refusal)?,
                    );
                }
            }
            GenerateDeckFormat::Pdf => {
                if pdf_bytes.is_none() {
                    pdf_bytes = Some(
                        conveyor_deck::to_pdf_with_notes(&deck, Path::new("."), &notes)
                            .map_err(deck_refusal)?,
                    );
                }
            }
        }
    }

    let title = document_title(&input);
    let mut pptx = None;
    if let Some(bytes) = pptx_bytes {
        let size_bytes = bytes.len();
        let document_id = store_deck_document(tx, &ctx, &title, PPTX_MEDIA_TYPE, bytes).await?;
        pptx = Some((document_id, size_bytes));
    }
    let mut pdf = None;
    if let Some(bytes) = pdf_bytes {
        let size_bytes = bytes.len();
        let document_id = store_deck_document(tx, &ctx, &title, PDF_MEDIA_TYPE, bytes).await?;
        pdf = Some((document_id, size_bytes));
    }

    // The primary document is the pptx when one was emitted, else the pdf.
    let (document_id, content_type, size_bytes) = match (pptx, pdf) {
        (Some((id, size)), _) => (id, PPTX_MEDIA_TYPE, size),
        (None, Some((id, size))) => (id, PDF_MEDIA_TYPE, size),
        (None, None) => return Err(ActionError::internal()),
    };
    Ok(GenerateDeckOut {
        document_id,
        content_type: content_type.to_owned(),
        slide_count: deck.slides.len(),
        size_bytes,
        pptx_document_id: pptx.map(|(id, _)| id),
        pptx_size_bytes: pptx.map(|(_, size)| size),
        pdf_document_id: pdf.map(|(id, _)| id),
        pdf_size_bytes: pdf.map(|(_, size)| size),
    })
}

/// Store one rendered deck artefact through the documents byte path.
async fn store_deck_document(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    title: &str,
    content_type: &str,
    bytes: Vec<u8>,
) -> Result<Uuid, ActionError> {
    let (document, _version) = create_from_bytes(
        tx,
        &ctx.call(),
        NewBytesDocument {
            action: GENERATE_DECK,
            title,
            content_type,
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: None,
        },
        bytes,
    )
    .await?;
    Uuid::parse_str(&document.id).map_err(|error| {
        tracing::error!(%error, document = %document.id, "the stored deck's id is not a uuid");
        ActionError::internal()
    })
}

/// The requested formats, defaulting to `[pptx]`; an empty or repeated list is a typed refusal.
fn requested_formats(
    formats: Option<&[GenerateDeckFormat]>,
) -> Result<Vec<GenerateDeckFormat>, ActionError> {
    let Some(formats) = formats else {
        return Ok(vec![GenerateDeckFormat::Pptx]);
    };
    if formats.is_empty() {
        return Err(invalid_field(
            "formats",
            "required",
            "must name at least one format: `pptx`, `pdf` or both",
        ));
    }
    let mut out = Vec::with_capacity(formats.len());
    for format in formats {
        if out.contains(format) {
            return Err(invalid_field(
                "formats",
                "invalid_value",
                "list each format once",
            ));
        }
        out.push(*format);
    }
    Ok(out)
}

/// Build the model deck and its sidecar speaker notes from the input slides.
async fn build_deck(
    tx: &mut PgConnection,
    tenant: TenantId,
    input: &GenerateDeckIn,
) -> Result<(Deck, DeckNotes), ActionError> {
    let mut slides = Vec::with_capacity(input.slides.len());
    let mut notes = DeckNotes::default();
    for (index, slide) in input.slides.iter().enumerate() {
        slides.push(slide_from(tx, tenant, index, slide, &mut notes).await?);
    }
    Ok((
        Deck {
            title: input.title.clone(),
            slides,
            animation: input.animation.clone().unwrap_or_default(),
        },
        notes,
    ))
}

/// One input slide → one [`conveyor_deck::Slide`].
async fn slide_from(
    tx: &mut PgConnection,
    tenant: TenantId,
    index: usize,
    slide: &GenerateDeckSlide,
    notes: &mut DeckNotes,
) -> Result<conveyor_deck::Slide, ActionError> {
    let at = format!("slides[{index}]");
    if slide.title.trim().is_empty() {
        return Err(invalid_field(
            format!("{at}.title"),
            "required",
            "must not be empty",
        ));
    }
    let layout = slide.layout.as_deref().unwrap_or("bullets").trim();
    let extra =
        |field: &str, detail: &str| invalid_field(format!("{at}.{field}"), "invalid_value", detail);
    let refuse_image_fields = |slide: &GenerateDeckSlide| -> Result<(), ActionError> {
        if slide.image_document.is_some() {
            return Err(extra(
                "image_document",
                "only the `image` layout carries an image",
            ));
        }
        if slide.image_base64.is_some() {
            return Err(extra(
                "image_base64",
                "only the `image` layout carries an image",
            ));
        }
        if slide
            .caption
            .as_deref()
            .is_some_and(|caption| !caption.trim().is_empty())
        {
            return Err(extra(
                "caption",
                "only the `image` layout carries a caption",
            ));
        }
        if slide
            .subtitle
            .as_deref()
            .is_some_and(|subtitle| !subtitle.trim().is_empty())
            && layout != "title"
        {
            return Err(extra(
                "subtitle",
                "only the `title` layout carries a subtitle",
            ));
        }
        Ok(())
    };
    match layout {
        "bullets" => {
            refuse_image_fields(slide)?;
            if let Some(text) = notes_content(slide) {
                notes.insert(index + 1, text.lines().map(str::to_owned).collect());
            }
            Ok(conveyor_deck::Slide::Bullets {
                title: Some(slide.title.clone()),
                bullets: slide.bullets.clone(),
            })
        }
        "title" => {
            if !slide.bullets.is_empty() {
                return Err(extra("bullets", "the `title` layout carries no bullets"));
            }
            refuse_image_fields(slide)?;
            let subtitle = slide
                .subtitle
                .as_deref()
                .map(str::trim)
                .filter(|subtitle| !subtitle.is_empty())
                .map(str::to_owned);
            if subtitle
                .as_deref()
                .is_some_and(|subtitle| subtitle.chars().count() > conveyor_deck::MAX_TEXT_CHARS)
            {
                return Err(extra(
                    "subtitle",
                    &format!(
                        "the subtitle must be at most {} characters",
                        conveyor_deck::MAX_TEXT_CHARS
                    ),
                ));
            }
            if let Some(text) = notes_content(slide) {
                notes.insert(index + 1, text.lines().map(str::to_owned).collect());
            }
            Ok(conveyor_deck::Slide::Title {
                title: slide.title.clone(),
                subtitle,
            })
        }
        "notes" => {
            if !slide.bullets.is_empty() {
                return Err(extra("bullets", "the `notes` layout carries no bullets"));
            }
            refuse_image_fields(slide)?;
            let notes = slide
                .notes
                .as_deref()
                .map(|text| text.lines().map(str::to_owned).collect())
                .unwrap_or_default();
            Ok(conveyor_deck::Slide::Notes {
                title: slide.title.clone(),
                notes,
            })
        }
        "image" => {
            if !slide.bullets.is_empty() {
                return Err(extra("bullets", "the `image` layout carries no bullets"));
            }
            let image = image_data_uri(tx, tenant, index, slide).await?;
            if let Some(text) = notes_content(slide) {
                let lines: Vec<String> = text.lines().map(str::to_owned).collect();
                notes.insert(index + 1, lines);
            }
            Ok(conveyor_deck::Slide::Image {
                title: Some(slide.title.clone()),
                image,
                caption: slide
                    .caption
                    .clone()
                    .filter(|caption| !caption.trim().is_empty()),
            })
        }
        other => Err(invalid_field(
            format!("{at}.layout"),
            "unknown_layout",
            format!("{other:?} is not a deck layout; use `title`, `bullets`, `notes` or `image`"),
        )),
    }
}

/// Resolve one image slide's PNG or JPEG bytes into an inline data URI.
async fn image_data_uri(
    tx: &mut PgConnection,
    tenant: TenantId,
    index: usize,
    slide: &GenerateDeckSlide,
) -> Result<String, ActionError> {
    use base64::Engine as _;

    let at = format!("slides[{index}]");
    let bytes = match (&slide.image_document, &slide.image_base64) {
        (Some(_), Some(_)) => {
            return Err(invalid_field(
                format!("{at}.image_document"),
                "invalid_value",
                "supply exactly one of `image_document` and `image_base64`",
            ));
        }
        (None, None) => {
            return Err(invalid_field(
                format!("{at}.image_document"),
                "required",
                "the `image` layout needs `image_document` or `image_base64`",
            ));
        }
        (Some(document_id), None) => {
            let loaded = fetch_bytes(&mut *tx, tenant, *document_id, GENERATE_DECK).await?;
            loaded.bytes
        }
        (None, Some(encoded)) => base64::engine::general_purpose::STANDARD
            .decode(encoded.trim())
            .map_err(|error| {
                invalid_field(
                    format!("{at}.image_base64"),
                    "invalid_base64",
                    format!("must be standard padded base64: {error}"),
                )
            })?,
    };
    let extension = if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        "png"
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        "jpeg"
    } else {
        let field = if slide.image_document.is_some() {
            "image_document"
        } else {
            "image_base64"
        };
        return Err(invalid_field(
            format!("{at}.{field}"),
            "image_unsupported",
            "the image bytes are neither PNG nor JPEG",
        ));
    };
    Ok(format!(
        "data:image/{extension};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(&bytes)
    ))
}

/// The notes, when the caller supplied any text.
fn notes_content(slide: &GenerateDeckSlide) -> Option<&str> {
    slide
        .notes
        .as_deref()
        .filter(|notes| !notes.trim().is_empty())
}

/// The stored document's title: the caller's `name`, else the deck's own title.
fn document_title(input: &GenerateDeckIn) -> String {
    let name = input.name.as_deref().map(str::trim).unwrap_or_default();
    if !name.is_empty() {
        return name.to_owned();
    }
    let title = input.title.trim();
    if title.is_empty() {
        "deck".to_owned()
    } else {
        title.to_owned()
    }
}

/// Map the model's typed refusal onto the action's field vocabulary. The model's own slug is
/// the field code, and its message already names the offending slide and field.
fn deck_refusal(error: DeckError) -> ActionError {
    let field = match &error {
        DeckError::TextTooLong { location, .. }
        | DeckError::TextControlCharacter { location, .. }
        | DeckError::MissingGlyph { location, .. }
            if location.starts_with("deck field") =>
        {
            "title"
        }
        DeckError::NotesSlideKey { .. } | DeckError::NotesDuplicate { .. } => "slides",
        DeckError::InvalidTheme { .. } => "theme",
        DeckError::AnimationSlideKey { .. }
        | DeckError::AnimationTooMany { .. }
        | DeckError::AnimationRoleNotCarried { .. }
        | DeckError::AnimationRoleAbsent { .. }
        | DeckError::AnimationOrder { .. }
        | DeckError::AnimationFirstTrigger { .. }
        | DeckError::AnimationDuration { .. }
        | DeckError::AnimationTimeline { .. }
        | DeckError::AnimationDirection { .. }
        | DeckError::TransitionDuration { .. }
        | DeckError::TransitionDirection { .. } => "animation",
        _ => "slides",
    };
    invalid_field(field, error.code(), error.to_string())
}

/// One field-level `422`.
fn invalid_field(field: impl Into<String>, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.into(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{ActionKind, Effect};
    use base64::Engine as _;
    use conveyor_deck::{AnimationMetadata, Slide};

    fn deck() -> Deck {
        Deck {
            title: "Quarterly".to_owned(),
            slides: vec![
                Slide::Title {
                    title: "Opening".to_owned(),
                    subtitle: Some("Synthetic".to_owned()),
                },
                Slide::Bullets {
                    title: Some("Findings".to_owned()),
                    bullets: vec!["one".to_owned(), "two".to_owned()],
                },
            ],
            animation: AnimationMetadata::default(),
        }
    }

    fn request(deck: Deck, format: DeckFormat) -> DeckRenderIn {
        DeckRenderIn {
            deck,
            format,
            base: ".".to_owned(),
            theme: None,
            destination: DeckDestination::Inline,
        }
    }

    /// Decode the inline artefact, checking it is exactly the bytes the report describes.
    fn artefact(out: &DeckRenderOut) -> Vec<u8> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(&out.base64)
            .expect("the artefact is base64");
        assert_eq!(bytes.len() as u64, out.bytes, "the reported length");
        assert_eq!(sha256_hex(&bytes), out.sha256, "the reported hash");
        bytes
    }

    /// Walk an archive's local headers: the stored entries, in order.
    fn entries(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
        const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
        let u16_at = |at: usize| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
        let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let mut out = Vec::new();
        let mut at = 0;
        while at + 30 <= bytes.len() && u32_at(at) == LOCAL_FILE_HEADER_SIGNATURE {
            let size = u32_at(at + 18) as usize;
            let name_len = u16_at(at + 26) as usize;
            let extra = u16_at(at + 28) as usize;
            let name_at = at + 30;
            let data_at = name_at + name_len + extra;
            let name = std::str::from_utf8(&bytes[name_at..name_at + name_len])
                .expect("entry names are UTF-8")
                .to_owned();
            let data = bytes[data_at..data_at + size].to_vec();
            out.push((name, data));
            at = data_at + size;
        }
        out
    }

    /// A PDF page count: `svg2pdf` writes one `/Type /Page` per page and one `/Type /Pages`
    /// dictionary for the tree.
    fn pdf_pages(pdf: &[u8]) -> usize {
        let text = String::from_utf8_lossy(pdf);
        text.matches("/Type /Page").count() - text.matches("/Type /Pages").count()
    }

    #[test]
    fn a_two_slide_deck_renders_to_pptx_with_its_part_tree() {
        let out = render_deck(&request(deck(), DeckFormat::Pptx)).expect("the deck writes");
        assert_eq!(out.format, "pptx");
        assert_eq!(out.media_type, PPTX_MEDIA_TYPE);
        assert_eq!(out.pages, 2);

        let package = artefact(&out);
        assert!(
            package.starts_with(&[0x50, 0x4b, 0x03, 0x04]),
            "the .pptx is a ZIP"
        );
        let names: Vec<String> = entries(&package)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        for part in [
            "[Content_Types].xml",
            "ppt/presentation.xml",
            "ppt/slides/slide1.xml",
            "ppt/slides/slide2.xml",
        ] {
            assert!(names.iter().any(|name| name == part), "missing {part}");
        }
    }

    #[test]
    fn a_two_slide_deck_renders_to_pdf_with_one_page_per_slide() {
        let out = render_deck(&request(deck(), DeckFormat::Pdf)).expect("the deck renders");
        assert_eq!(out.format, "pdf");
        assert_eq!(out.media_type, PDF_MEDIA_TYPE);
        assert_eq!(out.pages, 2);

        let pdf = artefact(&out);
        assert!(pdf.starts_with(b"%PDF-"), "the PDF header");
        assert_eq!(pdf_pages(&pdf), 2, "one page per slide");
    }

    #[test]
    fn a_two_slide_deck_renders_to_a_zip_with_one_png_per_slide() {
        let out = render_deck(&request(deck(), DeckFormat::Png)).expect("the deck renders");
        assert_eq!(out.format, "png");
        assert_eq!(out.media_type, ZIP_MEDIA_TYPE);
        assert_eq!(out.pages, 2);

        let archive = artefact(&out);
        assert!(
            archive.starts_with(&[0x50, 0x4b, 0x03, 0x04]),
            "the PNGs are a ZIP"
        );
        let entries = entries(&archive);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["slide-1.png", "slide-2.png"], "one entry per slide");
        for (name, png) in &entries {
            assert!(
                png.starts_with(&[0x89, b'P', b'N', b'G']),
                "{name} is a PNG"
            );
        }
    }

    #[test]
    fn a_refusal_names_the_slide_and_the_decks_own_code() {
        let broken = Deck {
            title: "Quarterly".to_owned(),
            slides: vec![
                Slide::Title {
                    title: "Opening".to_owned(),
                    subtitle: None,
                },
                Slide::Bullets {
                    title: None,
                    bullets: Vec::new(),
                },
            ],
            animation: AnimationMetadata::default(),
        };
        let error = render_deck(&request(broken, DeckFormat::Pptx))
            .expect_err("an empty bullet list is refused");
        assert_eq!(error.status, 422);
        let field = &error.errors[0];
        assert_eq!(field.field, "deck");
        assert_eq!(field.code, "empty_bullets", "the model's own slug");
        assert!(field.detail.contains("slide 2"), "{}", field.detail);
        assert!(field.detail.contains("bullets"), "{}", field.detail);
    }

    #[test]
    fn an_artefact_over_the_inline_cap_is_refused_by_size() {
        // One hundred slides of eight maximum-length bullets: comfortably past 256 KiB once the
        // OOXML parts are written, and every field stays inside the model's own limits.
        let large = Deck {
            title: "Large".to_owned(),
            slides: (0..100)
                .map(|_| Slide::Bullets {
                    title: Some("T".repeat(conveyor_deck::MAX_TEXT_CHARS)),
                    bullets: (0..8)
                        .map(|_| "B".repeat(conveyor_deck::MAX_TEXT_CHARS))
                        .collect(),
                })
                .collect(),
            animation: AnimationMetadata::default(),
        };
        let error = render_deck(&request(large, DeckFormat::Pptx))
            .expect_err("an artefact over the cap is refused");
        assert_eq!(error.status, 422);
        let field = &error.errors[0];
        assert_eq!(field.field, "deck");
        assert_eq!(field.code, "too_large");
        assert!(
            field.detail.starts_with("the rendered deck is "),
            "{}",
            field.detail
        );
        assert!(field.detail.contains("262144"), "{}", field.detail);
        assert!(
            field
                .detail
                .contains("post it to the documents route instead"),
            "{}",
            field.detail
        );
    }

    // @verify=M5A-DK-1.3
    #[test]
    fn a_base_that_escapes_is_refused_before_the_deck_is_read() {
        for base in ["/etc", "..", "a/../b"] {
            let mut input = request(deck(), DeckFormat::Pptx);
            input.base = base.to_owned();
            let error = render_deck(&input).expect_err("the base is refused");
            assert_eq!(error.status, 422, "{base}");
            assert_eq!(error.errors[0].field, "base", "{base}");
        }
    }

    #[test]
    fn the_action_is_registered_as_an_internal_write() {
        let spec = crate::registry::registry()
            .get(DECKS_RENDER)
            .expect("decks.render is registered");
        assert_eq!(spec.kind, ActionKind::Internal);
        assert_eq!(spec.effect, Effect::Write);
        assert!(spec.idempotent, "a replay of the same deck writes once");
        assert_eq!(spec.scope_names(), vec!["capabilities:write"]);
    }
}
