#![forbid(unsafe_code)]
//! `analyse.design_tokens` — extract an app's CSS design tokens with provenance, map them to the
//! deck theme profile and store the deterministic `design-theme` document (#2743).
//!
//! The pure parsing, resolution and role mapping live in `conveyor_analysis::design_tokens`.
//! This module is the persistence and transport adapter: it loads stored CSS documents through
//! the existing document byte path, optionally reads an entry page and its same-origin linked
//! stylesheets through the existing webscraper fetch path, validates every input before any
//! fetch or store, and stores the resulting `{"profile": …, "provenance": …}` JSON document
//! that `decks.render`/`media.generate_deck` consume as `{"theme": {"document_id": …}}`.
//!
//! Input validation is typed by field: unknown members fail the closed schema, a non-HTTP entry
//! URL or a stored document that is neither CSS nor an HTML entry page is a `422` naming the
//! offending field, and no document is stored on a refusal.

use std::collections::BTreeMap;

use conveyor_analysis::design_tokens::{
    self as pure, CssSource, DesignThemeDocument, DesignToken, RoleValue, SourceProvenance,
    ThemeProfile, UnresolvedExpression,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use url::Url;
use uuid::Uuid;

use crate::documents::actions::{NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::integrations::research::{scrape_html, webscraper_base};
use crate::invoke::{ActionError, HandlerCtx};
use crate::{FieldError, control::invalid};

/// The action's name, used in error bodies and stored document metadata.
const ACTION: &str = "analyse.design_tokens";

// ── input ───────────────────────────────────────────────────────────────────────────────────

/// What the caller asks the design-token extraction to read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalyseDesignTokensIn {
    /// Stored stylesheet documents (`text/css`, or CSS content stored as `text/plain`) and
    /// optionally stored HTML entry pages. Empty is allowed when `entry_url` is set.
    #[serde(default)]
    pub document_ids: Vec<Uuid>,
    /// An optional entry page URL whose same-origin linked stylesheets are read through the
    /// existing webscraper fetch path. Must be an absolute `http(s)` URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_url: Option<String>,
    /// An optional display name for the produced theme profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

// ── output ──────────────────────────────────────────────────────────────────────────────────

/// The stored `design-theme` document reference.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DesignThemeDocumentOut {
    /// The stored document row id.
    pub document_id: String,
    /// The stored document title.
    pub title: String,
    /// Always `application/json`.
    pub content_type: String,
    /// The lowercase sha256 hex of the stored bytes.
    pub content_hash: String,
    /// The stored byte length.
    pub byte_size: usize,
}

/// The `analyse.design_tokens` result: tokens and profile inline, plus the stored document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseDesignTokensOut {
    /// Every resolved token with provenance.
    pub tokens: Vec<DesignToken>,
    /// Every unresolved or cyclic expression, reported rather than guessed.
    pub unresolved: Vec<UnresolvedExpression>,
    /// The mapped theme roles with their resolved light and dark values.
    pub roles: BTreeMap<String, RoleValue>,
    /// The theme profile consumed by the deck actions.
    pub profile: ThemeProfile,
    /// Required role field paths that were not found.
    pub gaps: Vec<String>,
    /// The stylesheet sources read, with content hashes.
    pub sources: Vec<SourceProvenance>,
    /// The entry URL whose linked stylesheets were read, when one was supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_url: Option<String>,
    /// The `{"profile": …, "provenance": …}` document returned inline as stored.
    pub design_theme: DesignThemeDocument,
    /// The stored `design-theme` document.
    pub document: DesignThemeDocumentOut,
}

/// Extract CSS design tokens and store the deterministic `design-theme` document.
#[crate::action(
    name = "analyse.design_tokens",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "documents:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_design_tokens(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyseDesignTokensIn,
) -> Result<AnalyseDesignTokensOut, ActionError> {
    run(&mut *tx, &ctx, input).await
}

async fn run(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    input: AnalyseDesignTokensIn,
) -> Result<AnalyseDesignTokensOut, ActionError> {
    // Validate every input before any document byte load, HTTP fetch or store.
    let entry = match input.entry_url.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(invalid(
                    "entry_url",
                    "not_a_url",
                    "entry_url must be an absolute http(s) URL",
                ));
            }
            let parsed = Url::parse(trimmed).map_err(|_| {
                invalid(
                    "entry_url",
                    "not_a_url",
                    "entry_url must be an absolute http(s) URL",
                )
            })?;
            if !matches!(parsed.scheme(), "http" | "https") {
                return Err(invalid(
                    "entry_url",
                    "not_a_url",
                    "entry_url must be an absolute http(s) URL",
                ));
            }
            Some((trimmed.to_owned(), parsed))
        }
        None => None,
    };

    if input.document_ids.is_empty() && entry.is_none() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "document_ids".to_owned(),
            code: "required".to_owned(),
            detail: "must name at least one stored document or an entry_url".to_owned(),
        }]));
    }

    // Load and classify the stored documents. A document that is neither CSS nor an HTML entry
    // page is refused by field before any webscraper fetch or document store.
    let mut sources: Vec<CssSource> = Vec::new();
    for (index, id) in input.document_ids.iter().enumerate() {
        let loaded = fetch_bytes(&mut *conn, ctx.tenant, *id, ACTION).await?;
        let content_type = loaded.content_type.to_ascii_lowercase();
        let text = String::from_utf8_lossy(&loaded.bytes).into_owned();
        match content_type.as_str() {
            "text/css" => sources.push(CssSource {
                source_kind: "document".to_owned(),
                document_id: Some(id.to_string()),
                url: None,
                content_hash: loaded.content_hash.clone(),
                content: text,
            }),
            "text/html" => {
                for block in pure::style_blocks(&text) {
                    sources.push(CssSource {
                        source_kind: "document".to_owned(),
                        document_id: Some(id.to_string()),
                        url: None,
                        content_hash: loaded.content_hash.clone(),
                        content: block,
                    });
                }
            }
            "text/plain" => {
                if pure::looks_like_html(&text) {
                    for block in pure::style_blocks(&text) {
                        sources.push(CssSource {
                            source_kind: "document".to_owned(),
                            document_id: Some(id.to_string()),
                            url: None,
                            content_hash: loaded.content_hash.clone(),
                            content: block,
                        });
                    }
                } else if pure::looks_like_css(&text) {
                    sources.push(CssSource {
                        source_kind: "document".to_owned(),
                        document_id: Some(id.to_string()),
                        url: None,
                        content_hash: loaded.content_hash.clone(),
                        content: text,
                    });
                } else {
                    return Err(not_css_or_html(index, id, &content_type));
                }
            }
            _ => return Err(not_css_or_html(index, id, &content_type)),
        }
    }

    // Read the optional entry page and its same-origin linked stylesheets through the existing
    // webscraper fetch path. Cross-origin stylesheet links are filtered out before any fetch.
    let entry_url = entry.as_ref().map(|(raw, _)| raw.clone());
    if let Some((raw_url, _parsed)) = &entry {
        let base = webscraper_base(&mut *conn, ctx.tenant)
            .await
            .ok_or_else(|| ActionError::unconfigured("webscraper"))?;
        let request = json!({"url": raw_url});
        let html = scrape_html(&base, &request, ACTION).await?;
        for stylesheet_url in pure::linked_stylesheets(&html, raw_url) {
            let request = json!({"url": stylesheet_url});
            let css = scrape_html(&base, &request, ACTION).await?;
            let content_hash = hex_sha256(css.as_bytes());
            sources.push(CssSource {
                source_kind: "url".to_owned(),
                document_id: None,
                url: Some(stylesheet_url),
                content_hash,
                content: css,
            });
        }
    }

    let analysis = pure::analyse(&sources, input.name.as_deref());
    let document = pure::design_theme_document(&analysis, entry_url.as_deref());
    let bytes = serde_json::to_vec(&document).map_err(|error| {
        ActionError::new(
            500,
            "internal",
            format!("could not serialise the design-theme document: {error}"),
        )
    })?;
    let content_hash = hex_sha256(&bytes);
    let title = match &analysis.profile.name {
        Some(name) => format!("Design theme — {name}"),
        None => "Design theme profile".to_owned(),
    };

    let mut meta = Map::new();
    meta.insert("kind".to_owned(), json!("design-theme"));
    meta.insert("design_theme".to_owned(), json!(true));
    meta.insert(
        "source_hashes".to_owned(),
        json!(
            analysis
                .sources
                .iter()
                .map(|source| source.content_hash.clone())
                .collect::<Vec<_>>()
        ),
    );
    let new_document = NewBytesDocument {
        action: ACTION,
        title: &title,
        content_type: "application/json",
        kind: "document",
        project_id: None,
        card_id: None,
        parent_document_id: None,
        category: None,
        unit: None,
        meta: Some(Value::Object(meta)),
    };
    let (stored, _version) =
        create_from_bytes(&mut *conn, &ctx.call(), new_document, bytes.clone()).await?;
    let stored_hash = stored.content_hash.unwrap_or(content_hash);

    Ok(AnalyseDesignTokensOut {
        tokens: analysis.tokens,
        unresolved: analysis.unresolved,
        roles: analysis.roles,
        profile: analysis.profile,
        gaps: analysis.gaps,
        sources: analysis.sources,
        entry_url,
        design_theme: document,
        document: DesignThemeDocumentOut {
            document_id: stored.id,
            title,
            content_type: "application/json".to_owned(),
            content_hash: stored_hash,
            byte_size: bytes.len(),
        },
    })
}

fn not_css_or_html(index: usize, id: &Uuid, content_type: &str) -> ActionError {
    invalid(
        "document_ids",
        "not_css",
        format!(
            "document_ids[{index}] ({id}) is {content_type}, not a CSS stylesheet or an HTML entry page"
        ),
    )
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
