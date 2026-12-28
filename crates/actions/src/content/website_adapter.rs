#![forbid(unsafe_code)]
//! CONTENT WP4 (conveyor#2944) — the versioned repo-native website adapter
//! `homepage_manifest_v1` and `content.page_render`.
//!
//! The adapter turns a `site.page_spec/2` with `channel: website` into the renderer repository's
//! source contract: manifest front-matter, a `<main>` body rendered from closed typed blocks only,
//! an asset file plan with `repo_path`, `sha256` and `bytes`, an optional bounded index-entry
//! patch and a deterministic `page_plan_sha`. It emits files only: it never edits renderer build
//! scripts, hosting or cluster configuration and never synthesises build output. W1's
//! `site.publish_page` HTTP seam stays for legacy `site.page_spec/1` page specs; a
//! `site.page_spec/2` content spec is delivered through this adapter and the git delivery lane
//! (`content.page_render` → `content.page_commit` → `content.page_open_pr`), and
//! `site.publish_page` refuses a `/2` document naming that path.
//!
//! The contract is pinned to the homepage renderer fixture commit; a changed renderer contract is
//! reported as a harness request (`409 harness_request`) and never triggers a renderer edit from
//! this project.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_store as store;
use conveyor_store::document::NewDocument;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::site::page_spec::{
    BlockItem, BlockRow, ContentBlock, ContentLink, ContentSpec, PAGE_SPEC_SCHEMA_V2,
};

use super::common;

/// The adapter name this module implements.
pub const ADAPTER_NAME: &str = "homepage_manifest_v1";
/// The fixture renderer repository.
pub const RENDERER_FIXTURE_REPOSITORY: &str = "nonagenticai/nonagentic_homepage";
/// The pinned renderer fixture commit (the homepage manifest contract precedent).
pub const RENDERER_FIXTURE_COMMIT: &str = "92765fbd124eb23c296052b7fad7348a75ceb0f4";
/// The renderer build script the adapter must never edit.
pub const RENDERER_BUILD_SCRIPT: &str = "scripts/build.py";
/// The renderer assemble path the fixture pins.
pub const RENDERER_SOURCE_FILE: &str = "scripts/assemble.py";
/// The document metadata key carrying a rendered content page plan.
pub const PAGE_PLAN_KEY: &str = "page_plan";
/// The page-plan document schema marker.
pub const PAGE_PLAN_SCHEMA: &str = "content.page_plan/1";
/// The renderer-contract fixture schema marker.
pub const RENDERER_CONTRACT_SCHEMA: &str = "content.renderer_contract/1";
/// The manifest front-matter opening marker.
pub const FRONT_MATTER_MARKER: &str = "<!--build";
/// The repository root a rendered page source must live under.
pub const PAGE_PATH_ROOT: &str = "content/";
/// The repository root assets and the asset root must live under.
pub const ASSET_PATH_ROOT: &str = "assets/";

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

// ── the renderer contract ─────────────────────────────────────────────────────────────────

/// The pinned renderer contract fixture (`homepage_manifest_v1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RendererContract {
    /// The fixture schema marker.
    pub schema: String,
    /// The adapter key.
    pub adapter: String,
    /// The renderer repository.
    pub repository: String,
    /// The pinned full renderer commit.
    pub commit: String,
    /// The renderer source file pinned at the commit.
    pub source_file: String,
    /// The renderer build script this project never edits.
    pub build_script: String,
    /// The manifest front-matter opening marker.
    pub front_matter_marker: String,
    /// The required manifest front-matter keys.
    pub required_front_matter_keys: Vec<String>,
    /// The closed body root element.
    pub body_root: String,
    /// The closed block kinds the renderer accepts.
    pub allowed_block_kinds: Vec<String>,
    /// The forbidden constructs in the rendered contract.
    pub forbidden_constructs: Vec<String>,
    /// The maximum bounded index entries.
    pub max_index_entries: usize,
}

/// The pinned default renderer contract.
pub fn default_renderer_contract() -> RendererContract {
    RendererContract {
        schema: RENDERER_CONTRACT_SCHEMA.to_owned(),
        adapter: ADAPTER_NAME.to_owned(),
        repository: RENDERER_FIXTURE_REPOSITORY.to_owned(),
        commit: RENDERER_FIXTURE_COMMIT.to_owned(),
        source_file: RENDERER_SOURCE_FILE.to_owned(),
        build_script: RENDERER_BUILD_SCRIPT.to_owned(),
        front_matter_marker: FRONT_MATTER_MARKER.to_owned(),
        required_front_matter_keys: vec![
            "adapter".to_owned(),
            "locale".to_owned(),
            "page_plan_sha".to_owned(),
            "route".to_owned(),
            "title".to_owned(),
        ],
        body_root: "main".to_owned(),
        allowed_block_kinds: vec![
            "hero".to_owned(),
            "prose".to_owned(),
            "cards".to_owned(),
            "table".to_owned(),
            "figure".to_owned(),
            "callout".to_owned(),
            "faq".to_owned(),
            "links".to_owned(),
            "chips".to_owned(),
        ],
        forbidden_constructs: vec![
            "<script".to_owned(),
            "<iframe".to_owned(),
            "<object".to_owned(),
            "<embed".to_owned(),
            "javascript:".to_owned(),
            "class=\"mermaid\"".to_owned(),
            "onerror=".to_owned(),
            "onload=".to_owned(),
            "onclick=".to_owned(),
        ],
        max_index_entries: 64,
    }
}

/// Report a changed renderer contract as a harness request: this project never edits the
/// renderer. The refusal names what changed and the pinned fixture commit.
pub fn check_renderer_contract(supplied: &RendererContract) -> Result<(), ActionError> {
    let expected = default_renderer_contract();
    if supplied == &expected {
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "harness_request",
        format!(
            "the renderer contract differs from the pinned fixture {}@{}; a renderer change is a \
             harness request and this project never edits the renderer",
            expected.repository, expected.commit
        ),
    ))
}

// ── the page plan ──────────────────────────────────────────────────────────────────────────

/// One file in a rendered content page plan. `content` is the standard-base64 bytes committed by
/// `content.page_commit`; the public output lists only `repo_path`, `sha256` and `bytes`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PagePlanFile {
    /// Repository-relative path.
    pub repo_path: String,
    /// Lowercase-hex sha256 of the file bytes.
    pub sha256: String,
    /// Byte length of the file.
    pub bytes: u64,
    /// The media type.
    pub media_type: String,
    /// The file bytes, standard base64.
    pub content: String,
}

/// The public file-plan entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FilePlanEntry {
    /// Repository-relative path.
    pub repo_path: String,
    /// Lowercase-hex sha256 of the file bytes.
    pub sha256: String,
    /// Byte length of the file.
    pub bytes: u64,
    /// The media type.
    pub media_type: String,
}

/// The optional bounded index-entry patch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct IndexEntryPatch {
    /// The index-entry repository path.
    pub repo_path: String,
    /// The one entry the adapter may add or update.
    pub entry: Value,
    /// Whether the patch is bounded by the contract.
    pub bounded: bool,
    /// The maximum entries the renderer contract allows.
    pub max_entries: usize,
}

/// The stored `content.page_plan/1` plan inside `document.meta.page_plan`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PagePlan {
    /// The schema marker.
    pub schema: String,
    /// The adapter key.
    pub adapter: String,
    /// The deterministic plan digest.
    pub page_plan_sha: String,
    /// The deterministic delivery branch for this page.
    pub branch: String,
    /// The source spec document id.
    pub spec_document_id: String,
    /// The canonical sha256 of the content spec.
    pub spec_content_hash: String,
    /// The page route.
    pub route: String,
    /// The page locale.
    pub locale: String,
    /// The target source page path.
    pub page_path: String,
    /// The asset root in the target repository.
    pub asset_root: String,
    /// The optional index-entry path.
    pub index_entry: Option<String>,
    /// The pinned renderer contract commit.
    pub renderer_contract_commit: String,
    /// The manifest front-matter (`<!--build ... -->`).
    pub manifest_front_matter: String,
    /// The `<main>` body rendered from closed typed blocks.
    pub main_body: String,
    /// The closed-block HTML inside `<main>` (the exact input to the plan digest).
    pub blocks_html: String,
    /// The page title.
    pub title: String,
    /// The file plan including the file bytes.
    pub files: Vec<PagePlanFile>,
    /// The optional bounded index-entry patch.
    pub index_entry_patch: Option<IndexEntryPatch>,
}

/// `content.page_render` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageRenderIn {
    /// The active `site.page_spec/2` document (channel `website`).
    pub document_id: Uuid,
    /// Optional adapter override; must be `homepage_manifest_v1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    /// Optional renderer contract fixture to check against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renderer_contract: Option<RendererContract>,
}

/// `content.page_render` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageRenderOut {
    /// The stored `content.page_plan/1` document id.
    pub document_id: String,
    /// The document version.
    pub version: i64,
    /// The plan schema marker.
    pub schema: String,
    /// The adapter key.
    pub adapter: String,
    /// The deterministic plan digest.
    pub page_plan_sha: String,
    /// The deterministic delivery branch.
    pub branch: String,
    /// The page route.
    pub route: String,
    /// The page locale.
    pub locale: String,
    /// The target source page path.
    pub page_path: String,
    /// The page title.
    pub title: String,
    /// The manifest front-matter.
    pub manifest_front_matter: String,
    /// The `<main>` body rendered from closed typed blocks.
    pub main_body: String,
    /// The file plan entries (`repo_path`, `sha256`, `bytes`).
    pub files: Vec<FilePlanEntry>,
    /// The optional bounded index-entry patch.
    pub index_entry_patch: Option<IndexEntryPatch>,
    /// The pinned renderer contract commit the output was checked against.
    pub renderer_contract_commit: String,
    /// Whether this call created the plan document (`false` for a deterministic repeat).
    pub created: bool,
}

// ── pure rendering ────────────────────────────────────────────────────────────────────────

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn sanitize_segment(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_') {
            out.push(ch);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_owned();
    if out.is_empty() {
        common::hex(raw.as_bytes())[..12].to_owned()
    } else {
        out
    }
}

fn extension_for(media_type: &str) -> &'static str {
    match media_type.to_ascii_lowercase().as_str() {
        "image/svg+xml" => "svg",
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "text/markdown" => "md",
        "text/plain" => "txt",
        "application/json" => "json",
        _ => "bin",
    }
}

pub(crate) fn is_protected_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.starts_with("scripts/")
        || lower.starts_with(".github/")
        || lower.starts_with(".gitlab/")
        || lower.starts_with("k8s/")
        || lower.starts_with("kubernetes/")
        || lower.starts_with("deploy/")
        || lower.starts_with("hosting/")
        || lower.starts_with("cluster/")
        || lower.starts_with("infra/")
        || lower.starts_with("dist/")
        || lower.starts_with("build/")
        || lower.contains("/.github/")
        || lower.split('/').any(|segment| {
            matches!(
                segment,
                "scripts"
                    | ".github"
                    | ".gitlab"
                    | "k8s"
                    | "kubernetes"
                    | "deploy"
                    | "hosting"
                    | "cluster"
                    | "infra"
                    | "dist"
                    | "build"
                    | "dockerfile"
                    | "makefile"
                    | "compose.yaml"
                    | "docker-compose.yml"
                    | "package.json"
                    | "package-lock.json"
                    | "pnpm-lock.yaml"
                    | "yarn.lock"
                    | "cargo.toml"
                    | "cargo.lock"
                    | "go.mod"
                    | "go.sum"
                    | "pyproject.toml"
            )
        })
}

/// Validate a repository-relative path: no absolute path, no backslash or control character, no
/// empty, `.` or `..` segment, no hidden (dot-prefixed) segment, and never a protected renderer
/// build, hosting, workflow or cluster path.
pub(crate) fn validate_repo_relative_path(field: &str, path: &str) -> Result<(), ActionError> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.chars().any(char::is_control)
        || path
            .split('/')
            .any(|segment| segment.is_empty() || segment == ".." || segment == ".")
    {
        return Err(invalid(
            field,
            "invalid_path",
            "a repository path must be relative without empty, parent or backslash segments",
        ));
    }
    if is_protected_path(path) || path.starts_with(RENDERER_BUILD_SCRIPT) {
        return Err(invalid(
            field,
            "protected_path",
            format!(
                "path {path:?} is a renderer build, hosting or cluster path; the adapter emits \
                 page and asset files only"
            ),
        ));
    }
    if path.split('/').any(|segment| segment.starts_with('.')) {
        return Err(invalid(
            field,
            "invalid_path",
            format!(
                "path {path:?} carries a hidden dot-prefixed segment; the adapter never emits \
                 dotfiles or system configuration"
            ),
        ));
    }
    Ok(())
}

/// Validate a repository-relative path contained under one of the adapter-owned roots
/// (`content/`, `assets/`). Any other repository path (for example `src/main.rs`,
/// `package.json`, `.env` or `Cargo.toml`) is refused.
pub(crate) fn validate_allowed_repo_path(
    field: &str,
    path: &str,
    allowed_roots: &[&str],
) -> Result<(), ActionError> {
    validate_repo_relative_path(field, path)?;
    let contained = allowed_roots.iter().any(|root| {
        path.strip_prefix(*root)
            .is_some_and(|rest| !rest.is_empty())
    });
    if !contained {
        return Err(invalid(
            field,
            "path_not_allowed",
            format!(
                "path {path:?} is outside the adapter-owned repository roots ({}); the adapter \
                 emits page and asset files only",
                allowed_roots.join(", ")
            ),
        ));
    }
    Ok(())
}

fn block_title(block: &ContentBlock) -> Option<&str> {
    block
        .title
        .as_deref()
        .or(block.heading.as_deref())
        .or(block.label.as_deref())
        .or(block.text.as_deref())
        .or(block.body.as_deref())
}

fn render_items(items: &[BlockItem]) -> String {
    let mut out = String::new();
    for item in items {
        let title = item
            .title
            .as_deref()
            .or(item.heading.as_deref())
            .or(item.label.as_deref())
            .or(item.question.as_deref());
        let body = item
            .body
            .as_deref()
            .or(item.text.as_deref())
            .or(item.description.as_deref())
            .or(item.summary.as_deref())
            .or(item.answer.as_deref())
            .or(item.value.as_deref());
        out.push_str("<li>");
        if let Some(title) = title {
            out.push_str(&format!("<strong>{}</strong>", escape_html(title)));
        }
        if let Some(body) = body {
            out.push_str(&format!("<p>{}</p>", escape_html(body)));
        }
        if let Some(url) = item
            .url
            .as_deref()
            .or(item.href.as_deref())
            .or(item.link.as_deref())
        {
            let href = escape_html(url);
            out.push_str(&format!("<a href=\"{href}\">{href}</a>"));
        }
        out.push_str("</li>");
    }
    out
}

fn render_links(links: &[ContentLink]) -> String {
    let mut out = String::new();
    for link in links {
        let href = link
            .url
            .as_deref()
            .or(link.href.as_deref())
            .or(link.target.as_deref())
            .unwrap_or("#");
        let label = link
            .label
            .as_deref()
            .or(link.text.as_deref())
            .or(link.title.as_deref())
            .unwrap_or(href);
        out.push_str(&format!(
            "<li><a href=\"{}\">{}</a></li>",
            escape_html(href),
            escape_html(label)
        ));
    }
    out
}

fn render_block(
    block: &ContentBlock,
    asset_paths: &BTreeMap<String, String>,
) -> Result<String, ActionError> {
    let id = escape_html(&block.id);
    let kind = block.kind.as_str();
    let mut out = String::new();
    out.push_str(&format!(
        "<section data-block-id=\"{id}\" data-kind=\"{}\">",
        escape_html(kind)
    ));
    match kind {
        "hero" => {
            if let Some(eyebrow) = block.eyebrow.as_deref() {
                out.push_str(&format!(
                    "<p data-role=\"eyebrow\">{}</p>",
                    escape_html(eyebrow)
                ));
            }
            if let Some(title) = block_title(block) {
                out.push_str(&format!("<h1>{}</h1>", escape_html(title)));
            }
            if let Some(subtitle) = block.subtitle.as_deref() {
                out.push_str(&format!("<p>{}</p>", escape_html(subtitle)));
            }
            if let Some(body) = block.body.as_deref() {
                out.push_str(&format!("<p>{}</p>", escape_html(body)));
            }
        }
        "prose" => {
            if let Some(heading) = block.heading.as_deref() {
                out.push_str(&format!("<h2>{}</h2>", escape_html(heading)));
            }
            if let Some(body) = block.body.as_deref().or(block.text.as_deref()) {
                out.push_str(&format!("<p>{}</p>", escape_html(body)));
            }
            if let Some(description) = block.description.as_deref() {
                out.push_str(&format!("<p>{}</p>", escape_html(description)));
            }
        }
        "cards" => {
            if let Some(heading) = block.heading.as_deref().or(block.title.as_deref()) {
                out.push_str(&format!("<h2>{}</h2>", escape_html(heading)));
            }
            out.push_str(&format!("<ul>{}</ul>", render_items(&block.items)));
        }
        "table" => {
            if !block.columns.is_empty() {
                out.push_str("<thead><tr>");
                for column in &block.columns {
                    out.push_str(&format!("<th>{}</th>", escape_html(column)));
                }
                out.push_str("</tr></thead>");
            } else if !block.headers.is_empty() {
                out.push_str("<thead><tr>");
                for header in &block.headers {
                    out.push_str(&format!("<th>{}</th>", escape_html(header)));
                }
                out.push_str("</tr></thead>");
            }
            out.push_str("<tbody>");
            for row in &block.rows {
                out.push_str("<tr>");
                match row {
                    BlockRow::Cells(cells) => {
                        for cell in cells {
                            out.push_str(&format!("<td>{}</td>", escape_html(cell)));
                        }
                    }
                    BlockRow::Labelled(values) => {
                        for (key, value) in values {
                            out.push_str(&format!(
                                "<td data-key=\"{}\">{}</td>",
                                escape_html(key),
                                escape_html(value)
                            ));
                        }
                    }
                }
                out.push_str("</tr>");
            }
            out.push_str("</tbody>");
        }
        "figure" => {
            let asset_id = block
                .asset_id
                .as_deref()
                .or(block.asset.as_deref())
                .or_else(|| block.assets.first().map(String::as_str));
            let repo_path = asset_id.and_then(|id| asset_paths.get(id)).ok_or_else(|| {
                invalid(
                    &format!("blocks.{}.asset_id", block.id),
                    "unknown_asset",
                    "a figure block must cite a supplied asset document",
                )
            })?;
            let alt = block.alt.as_deref().unwrap_or("");
            let src = format!("/{}", repo_path.trim_start_matches('/'));
            out.push_str(&format!(
                "<figure><img src=\"{}\" alt=\"{}\">",
                escape_html(&src),
                escape_html(alt)
            ));
            if let Some(caption) = block.caption.as_deref() {
                out.push_str(&format!(
                    "<figcaption>{}</figcaption>",
                    escape_html(caption)
                ));
            }
            out.push_str("</figure>");
        }
        "callout" => {
            let tone = block.tone.as_deref().unwrap_or("info");
            out.push_str(&format!("<aside data-tone=\"{}\">", escape_html(tone)));
            if let Some(heading) = block.heading.as_deref().or(block.title.as_deref()) {
                out.push_str(&format!("<strong>{}</strong>", escape_html(heading)));
            }
            if let Some(body) = block.body.as_deref().or(block.text.as_deref()) {
                out.push_str(&format!("<p>{}</p>", escape_html(body)));
            }
            out.push_str("</aside>");
        }
        "faq" => {
            if let Some(heading) = block.heading.as_deref().or(block.title.as_deref()) {
                out.push_str(&format!("<h2>{}</h2>", escape_html(heading)));
            }
            out.push_str("<dl>");
            for item in &block.items {
                let question = item
                    .question
                    .as_deref()
                    .or(item.title.as_deref())
                    .or(item.label.as_deref())
                    .unwrap_or("");
                let answer = item
                    .answer
                    .as_deref()
                    .or(item.body.as_deref())
                    .or(item.text.as_deref())
                    .unwrap_or("");
                out.push_str(&format!(
                    "<dt>{}</dt><dd>{}</dd>",
                    escape_html(question),
                    escape_html(answer)
                ));
            }
            out.push_str("</dl>");
        }
        "links" => {
            if block.links.is_empty() {
                out.push_str(&format!("<ul>{}</ul>", render_items(&block.items)));
            } else {
                out.push_str(&format!("<ul>{}</ul>", render_links(&block.links)));
            }
        }
        "chips" => {
            out.push_str("<ul data-role=\"chips\">");
            for chip in &block.chips {
                out.push_str(&format!("<li>{}</li>", escape_html(chip)));
            }
            out.push_str("</ul>");
        }
        other => {
            return Err(invalid(
                "meta.page_spec.blocks",
                "unknown_block_kind",
                format!("block kind {other:?} is not a closed typed block kind"),
            ));
        }
    }
    out.push_str("</section>");
    Ok(out)
}

fn render_blocks(
    blocks: &[ContentBlock],
    asset_paths: &BTreeMap<String, String>,
    allowed: &[String],
) -> Result<String, ActionError> {
    let mut ids = BTreeSet::new();
    let mut out = String::new();
    for block in blocks {
        if block.id.trim().is_empty() {
            return Err(invalid(
                "meta.page_spec.blocks",
                "required",
                "a block needs an id",
            ));
        }
        if !ids.insert(block.id.clone()) {
            return Err(invalid(
                "meta.page_spec.blocks",
                "duplicate",
                format!("block id {:?} appears twice", block.id),
            ));
        }
        if !allowed.iter().any(|kind| kind == &block.kind) {
            return Err(invalid(
                "meta.page_spec.blocks",
                "unknown_block_kind",
                format!(
                    "block kind {:?} is not allowed by the renderer contract",
                    block.kind
                ),
            ));
        }
        out.push_str(&render_block(block, asset_paths)?);
        out.push('\n');
    }
    Ok(out)
}

fn page_title(spec: &ContentSpec, route: &str) -> String {
    for block in &spec.blocks {
        if (block.kind == "hero" || block.kind == "prose")
            && let Some(title) = block.title.as_deref().or(block.heading.as_deref())
        {
            let trimmed = title.trim();
            if !trimmed.is_empty() {
                return trimmed.to_owned();
            }
        }
    }
    if route == "/" {
        spec.domain.clone()
    } else {
        route.to_owned()
    }
}

fn branch_for(page_path: &str, route: &str) -> String {
    let slug = sanitize_segment(if page_path.is_empty() {
        route
    } else {
        page_path
    });
    let trimmed: String = slug.chars().take(48).collect();
    format!("content/{}", trimmed.trim_matches('-'))
}

fn canonical_plan_sha(plan: &PagePlan) -> String {
    let mut metadata: Vec<Value> = plan
        .files
        .iter()
        .filter(|file| {
            file.repo_path != plan.page_path
                && plan.index_entry.as_deref() != Some(file.repo_path.as_str())
        })
        .map(|file| {
            json!({
                "repo_path": file.repo_path,
                "sha256": file.sha256,
                "bytes": file.bytes,
                "media_type": file.media_type,
            })
        })
        .collect();
    metadata.sort_by(|left, right| {
        left["repo_path"]
            .as_str()
            .unwrap_or("")
            .cmp(right["repo_path"].as_str().unwrap_or(""))
    });
    let canonical = json!({
        "schema": PAGE_PLAN_SCHEMA,
        "adapter": ADAPTER_NAME,
        "spec_content_hash": plan.spec_content_hash,
        "route": plan.route,
        "locale": plan.locale,
        "page_path": plan.page_path,
        "asset_root": plan.asset_root,
        "index_entry": plan.index_entry,
        "title": plan.title,
        "blocks": plan.blocks_html,
        "files": metadata,
        "renderer_contract_commit": plan.renderer_contract_commit,
    });
    common::content_hash(&canonical)
}

/// Verify a stored page plan's integrity: the digest must match the plan content, the manifest
/// and main body must match the deterministic rendering, and every file's bytes must match its
/// recorded sha256/bytes. Refuses a tampered or inconsistent plan.
pub(crate) fn verify_page_plan_integrity(plan: &PagePlan) -> Result<(), ActionError> {
    use base64::Engine as _;
    let fail = |detail: &str| {
        invalid(
            "plan_document_id",
            "plan_integrity_failed",
            format!("the stored page plan failed its integrity check: {detail}"),
        )
    };
    if plan.schema != PAGE_PLAN_SCHEMA || plan.adapter != ADAPTER_NAME {
        return Err(fail("schema or adapter mismatch"));
    }
    if !common::is_sha256(&plan.page_plan_sha) {
        return Err(fail("page_plan_sha is not a sha256"));
    }
    if !plan.branch.starts_with("content/") || plan.branch.len() <= "content/".len() {
        return Err(fail("branch is not a content delivery branch"));
    }
    if validate_allowed_repo_path(
        "meta.page_spec.target.page_path",
        &plan.page_path,
        &[PAGE_PATH_ROOT],
    )
    .is_err()
    {
        return Err(fail(
            "the planned page_path is outside the adapter-owned content/ root",
        ));
    }
    if !plan.asset_root.ends_with('/')
        || validate_allowed_repo_path(
            "meta.page_spec.target.asset_root",
            plan.asset_root.trim_end_matches('/'),
            &[ASSET_PATH_ROOT],
        )
        .is_err()
    {
        return Err(fail(
            "the planned asset_root is outside the adapter-owned assets/ root",
        ));
    }
    if let Some(index_entry) = plan.index_entry.as_deref()
        && validate_allowed_repo_path(
            "meta.page_spec.target.index_entry",
            index_entry,
            &[PAGE_PATH_ROOT],
        )
        .is_err()
    {
        return Err(fail(
            "the planned index_entry is outside the adapter-owned content/ root",
        ));
    }
    if canonical_plan_sha(plan) != plan.page_plan_sha {
        return Err(fail(
            "page_plan_sha does not match the recomputed canonical plan digest",
        ));
    }
    let mut manifest_fields: BTreeMap<String, Value> = BTreeMap::new();
    manifest_fields.insert("adapter".to_owned(), json!(ADAPTER_NAME));
    manifest_fields.insert("locale".to_owned(), json!(plan.locale));
    manifest_fields.insert("page_plan_sha".to_owned(), json!(plan.page_plan_sha));
    manifest_fields.insert("route".to_owned(), json!(plan.route));
    manifest_fields.insert("title".to_owned(), json!(plan.title));
    let manifest_json =
        serde_json::to_string(&manifest_fields).map_err(|_| ActionError::internal())?;
    let expected_front = format!("{FRONT_MATTER_MARKER} {manifest_json} -->");
    if plan.manifest_front_matter != expected_front {
        return Err(fail("manifest front-matter does not match the plan fields"));
    }
    let expected_main = format!(
        "<main data-page-plan-sha=\"{}\" data-route=\"{}\" data-locale=\"{}\">\n{}\n</main>",
        escape_html(&plan.page_plan_sha),
        escape_html(&plan.route),
        escape_html(&plan.locale),
        plan.blocks_html
    );
    if plan.main_body != expected_main {
        return Err(fail(
            "main body does not match the closed blocks and plan sha",
        ));
    }
    let expected_page = format!("{}\n\n{}\n", plan.manifest_front_matter, plan.main_body);
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut page_checked = false;
    for file in &plan.files {
        if validate_allowed_repo_path(
            "plan.files",
            &file.repo_path,
            &[PAGE_PATH_ROOT, ASSET_PATH_ROOT],
        )
        .is_err()
        {
            return Err(fail(
                "a planned file path is outside the adapter-owned content/ and assets/ roots",
            ));
        }
        let owned_by_plan = file.repo_path == plan.page_path
            || plan.index_entry.as_deref() == Some(file.repo_path.as_str())
            || file.repo_path.starts_with(&plan.asset_root);
        if !owned_by_plan {
            return Err(fail(
                "a planned file path is outside the page path, asset root and index entry",
            ));
        }
        if !seen.insert(file.repo_path.clone()) {
            return Err(fail("a planned file path appears twice"));
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(file.content.as_bytes())
            .map_err(|_| fail("a planned file content is not base64"))?;
        if bytes.len() as u64 != file.bytes || crate::spec::sha256_hex(&bytes) != file.sha256 {
            return Err(fail(
                "a planned file's bytes do not match its sha256/byte count",
            ));
        }
        if file.repo_path == plan.page_path {
            if bytes != expected_page.as_bytes() {
                return Err(fail(
                    "the page file does not match the rendered manifest and body",
                ));
            }
            page_checked = true;
        }
    }
    if !page_checked {
        return Err(fail("the plan has no page file at page_path"));
    }
    match (&plan.index_entry, &plan.index_entry_patch) {
        (None, None) => {}
        (Some(path), Some(patch)) => {
            if patch.repo_path.as_str() != path.as_str() || patch.max_entries == 0 {
                return Err(fail("the index-entry patch does not match index_entry"));
            }
            if !plan
                .files
                .iter()
                .any(|file| file.repo_path.as_str() == path.as_str())
            {
                return Err(fail("the index-entry path is absent from the file plan"));
            }
            let entry_ok = |key: &str, expected: &str| {
                patch.entry.get(key).and_then(Value::as_str) == Some(expected)
            };
            if !entry_ok("route", &plan.route)
                || !entry_ok("locale", &plan.locale)
                || !entry_ok("path", &plan.page_path)
                || !entry_ok("title", &plan.title)
                || !entry_ok("page_plan_sha", &plan.page_plan_sha)
            {
                return Err(fail("the index-entry patch does not match the plan fields"));
            }
        }
        _ => return Err(fail("index_entry and index_entry_patch disagree")),
    }
    Ok(())
}

// ── content.page_render ──────────────────────────────────────────────────────────────────

/// Render one `site.page_spec/2` (channel `website`) through the `homepage_manifest_v1` adapter.
#[crate::action(
    name = "content.page_render",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_page_render(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageRenderIn,
) -> Result<PageRenderOut, ActionError> {
    let action = "content.page_render";
    let document = common::load_active_document_tx(
        &mut *tx,
        ctx.tenant,
        input.document_id,
        "document_id",
        action,
    )
    .await?;
    let raw_spec = document.meta.get("page_spec").cloned().ok_or_else(|| {
        invalid(
            "document_id",
            "not_a_page_spec",
            "the document carries no meta.page_spec",
        )
    })?;
    let spec: ContentSpec = serde_json::from_value(raw_spec).map_err(|error| {
        invalid(
            "document_id",
            "not_a_page_spec",
            format!("the stored page spec is not readable: {error}"),
        )
    })?;
    if spec.schema != PAGE_SPEC_SCHEMA_V2 {
        return Err(invalid(
            "document_id",
            "not_a_page_spec",
            format!("expected a {PAGE_SPEC_SCHEMA_V2} content spec"),
        ));
    }
    if spec.channel != "website" {
        return Err(invalid(
            "document_id",
            "channel_mismatch",
            format!(
                "the homepage_manifest_v1 adapter renders channel `website`, not {:?}",
                spec.channel
            ),
        ));
    }
    let adapter = input
        .adapter
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(spec.target.adapter.as_str())
        .to_owned();
    if adapter != ADAPTER_NAME {
        return Err(invalid(
            "adapter",
            "unsupported_adapter",
            format!("the adapter must be {ADAPTER_NAME:?}, not {adapter:?}"),
        ));
    }
    let contract = input
        .renderer_contract
        .clone()
        .unwrap_or_else(default_renderer_contract);
    check_renderer_contract(&contract)?;

    // Every referenced brief/evidence/figure document must still be active in this tenant.
    if let Some(brief_id) = spec.brief.document_id {
        common::load_active_document_tx(
            &mut *tx,
            ctx.tenant,
            brief_id,
            "meta.page_spec.brief.document_id",
            action,
        )
        .await?;
    }
    if let Some(ledger_id) = spec
        .evidence
        .as_ref()
        .and_then(|evidence| evidence.ledger_document_id)
    {
        common::load_active_document_tx(
            &mut *tx,
            ctx.tenant,
            ledger_id,
            "meta.page_spec.evidence.ledger_document_id",
            action,
        )
        .await?;
    }
    if let Some(figure_id) = spec.figure_plan_document_id {
        common::load_active_document_tx(
            &mut *tx,
            ctx.tenant,
            figure_id,
            "meta.page_spec.figure_plan_document_id",
            action,
        )
        .await?;
    }

    let route = spec
        .target
        .route
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            invalid(
                "meta.page_spec.target.route",
                "required",
                "a website target needs a route",
            )
        })?
        .to_owned();
    if !route.starts_with('/') {
        return Err(invalid(
            "meta.page_spec.target.route",
            "invalid_route",
            "a website route starts with '/'",
        ));
    }
    let page_path = spec
        .target
        .page_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            invalid(
                "meta.page_spec.target.page_path",
                "required",
                "a website target needs a page_path",
            )
        })?
        .to_owned();
    validate_allowed_repo_path(
        "meta.page_spec.target.page_path",
        &page_path,
        &[PAGE_PATH_ROOT],
    )?;
    let mut asset_root = spec
        .target
        .asset_root
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("assets/pages/")
        .to_owned();
    if !asset_root.ends_with('/') {
        asset_root.push('/');
    }
    validate_allowed_repo_path(
        "meta.page_spec.target.asset_root",
        asset_root.trim_end_matches('/'),
        &[ASSET_PATH_ROOT],
    )?;
    let index_entry = spec
        .target
        .index_entry
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if let Some(path) = index_entry.as_deref() {
        validate_allowed_repo_path("meta.page_spec.target.index_entry", path, &[PAGE_PATH_ROOT])?;
    }

    // Asset files: active supplied documents only; an external asset URL is refused.
    let mut asset_paths: BTreeMap<String, String> = BTreeMap::new();
    let mut files: Vec<PagePlanFile> = Vec::new();
    let mut seen_paths: BTreeSet<String> = BTreeSet::new();
    for (index, asset) in spec.assets.iter().enumerate() {
        let asset_id = asset.id.trim();
        if asset_id.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].id"),
                "required",
                "an asset needs an id",
            ));
        }
        let Some(document_id) = asset.document_id else {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].url"),
                "external_asset",
                "the website adapter emits supplied asset documents only; external assets are refused",
            ));
        };
        let (record, bytes) = common::document_bytes_tx(&mut *tx, ctx.tenant, document_id, action)
            .await
            .map_err(|error| {
                if error.code == "action-invalid-input" {
                    invalid(
                        &format!("meta.page_spec.assets[{index}].document_id"),
                        "reference_not_active",
                        format!("asset document {document_id} is not active in this tenant"),
                    )
                } else {
                    error
                }
            })?;
        let media_type = asset
            .media_type
            .clone()
            .or_else(|| {
                record
                    .meta
                    .get("content_type")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "application/octet-stream".to_owned());
        let filename = format!(
            "{}.{}",
            sanitize_segment(asset_id),
            extension_for(&media_type)
        );
        let repo_path = format!("{asset_root}{filename}");
        validate_allowed_repo_path(
            &format!("meta.page_spec.assets[{index}]"),
            &repo_path,
            &[ASSET_PATH_ROOT],
        )?;
        if !repo_path.starts_with(&asset_root) {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}]"),
                "path_not_allowed",
                format!("asset path {repo_path:?} is outside the target asset root {asset_root:?}"),
            ));
        }
        if !seen_paths.insert(repo_path.clone()) {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].id"),
                "duplicate",
                format!("asset path {repo_path:?} collides with another asset"),
            ));
        }
        let sha256 = crate::spec::sha256_hex(&bytes);
        let bytes_len = bytes.len() as u64;
        use base64::Engine as _;
        let content = base64::engine::general_purpose::STANDARD.encode(&bytes);
        asset_paths.insert(asset_id.to_owned(), repo_path.clone());
        files.push(PagePlanFile {
            repo_path,
            sha256,
            bytes: bytes_len,
            media_type,
            content,
        });
    }

    let title = page_title(&spec, &route);
    let blocks_html = render_blocks(&spec.blocks, &asset_paths, &contract.allowed_block_kinds)?;
    let spec_value = serde_json::to_value(&spec).map_err(|_| ActionError::internal())?;
    let spec_content_hash = common::content_hash(&spec_value);
    let branch = branch_for(&page_path, &route);
    let metadata: Vec<Value> = {
        let mut list: Vec<Value> = files
            .iter()
            .map(|file| {
                json!({
                    "repo_path": file.repo_path,
                    "sha256": file.sha256,
                    "bytes": file.bytes,
                    "media_type": file.media_type,
                })
            })
            .collect();
        list.sort_by(|left, right| {
            left["repo_path"]
                .as_str()
                .unwrap_or("")
                .cmp(right["repo_path"].as_str().unwrap_or(""))
        });
        list
    };
    let canonical = json!({
        "schema": PAGE_PLAN_SCHEMA,
        "adapter": ADAPTER_NAME,
        "spec_content_hash": spec_content_hash,
        "route": route,
        "locale": spec.locale,
        "page_path": page_path,
        "asset_root": asset_root,
        "index_entry": index_entry,
        "title": title,
        "blocks": blocks_html,
        "files": metadata,
        "renderer_contract_commit": contract.commit,
    });
    let page_plan_sha = common::content_hash(&canonical);
    let mut manifest_fields: BTreeMap<String, Value> = BTreeMap::new();
    manifest_fields.insert("adapter".to_owned(), json!(ADAPTER_NAME));
    manifest_fields.insert("locale".to_owned(), json!(spec.locale));
    manifest_fields.insert("page_plan_sha".to_owned(), json!(page_plan_sha));
    manifest_fields.insert("route".to_owned(), json!(route));
    manifest_fields.insert("title".to_owned(), json!(title));
    let manifest_json =
        serde_json::to_string(&manifest_fields).map_err(|_| ActionError::internal())?;
    let manifest_front_matter = format!("{} {} -->", contract.front_matter_marker, manifest_json);
    for key in &contract.required_front_matter_keys {
        if !manifest_fields.contains_key(key) {
            return Err(ActionError::internal());
        }
    }
    let main_body = format!(
        "<main data-page-plan-sha=\"{}\" data-route=\"{}\" data-locale=\"{}\">\n{}\n</main>",
        escape_html(&page_plan_sha),
        escape_html(&route),
        escape_html(&spec.locale),
        blocks_html
    );
    let page_content = format!("{manifest_front_matter}\n\n{main_body}\n");
    let page_bytes = page_content.into_bytes();
    let page_sha = crate::spec::sha256_hex(&page_bytes);
    let page_len = page_bytes.len() as u64;
    if !seen_paths.insert(page_path.clone()) {
        return Err(invalid(
            "meta.page_spec.target.page_path",
            "duplicate",
            format!("page path {page_path:?} collides with an asset file"),
        ));
    }
    use base64::Engine as _;
    files.push(PagePlanFile {
        repo_path: page_path.clone(),
        sha256: page_sha,
        bytes: page_len,
        media_type: "text/markdown".to_owned(),
        content: base64::engine::general_purpose::STANDARD.encode(&page_bytes),
    });

    let mut index_entry_patch = None;
    if let Some(index_path) = index_entry.clone() {
        let entry = json!({
            "route": route,
            "locale": spec.locale,
            "path": page_path,
            "title": title,
            "page_plan_sha": page_plan_sha,
        });
        if contract.max_index_entries == 0 {
            return Err(invalid(
                "meta.page_spec.target.index_entry",
                "index_entry_unbounded",
                "the renderer contract allows no index entries",
            ));
        }
        // The plan carries the single-entry provisional file; `content.page_commit` merges the
        // entry into the existing index at the base ref and enforces `max_index_entries` there.
        let entries = json!([entry.clone()]);
        let content = serde_json::to_vec_pretty(&entries).map_err(|_| ActionError::internal())?;
        if !seen_paths.insert(index_path.clone()) {
            return Err(invalid(
                "meta.page_spec.target.index_entry",
                "duplicate",
                format!("index entry path {index_path:?} collides with another file"),
            ));
        }
        files.push(PagePlanFile {
            repo_path: index_path.clone(),
            sha256: crate::spec::sha256_hex(&content),
            bytes: content.len() as u64,
            media_type: "application/json".to_owned(),
            content: base64::engine::general_purpose::STANDARD.encode(&content),
        });
        index_entry_patch = Some(IndexEntryPatch {
            repo_path: index_path,
            entry,
            bounded: true,
            max_entries: contract.max_index_entries,
        });
    }
    files.sort_by(|left, right| left.repo_path.cmp(&right.repo_path));

    let plan = PagePlan {
        schema: PAGE_PLAN_SCHEMA.to_owned(),
        adapter: ADAPTER_NAME.to_owned(),
        page_plan_sha: page_plan_sha.clone(),
        branch,
        spec_document_id: document.id.to_string(),
        spec_content_hash,
        route,
        locale: spec.locale.clone(),
        page_path,
        asset_root,
        index_entry,
        renderer_contract_commit: contract.commit.clone(),
        manifest_front_matter,
        main_body,
        blocks_html: blocks_html.clone(),
        title,
        files,
        index_entry_patch: index_entry_patch.clone(),
    };
    let file_entries: Vec<FilePlanEntry> = plan
        .files
        .iter()
        .map(|file| FilePlanEntry {
            repo_path: file.repo_path.clone(),
            sha256: file.sha256.clone(),
            bytes: file.bytes,
            media_type: file.media_type.clone(),
        })
        .collect();
    let plan_document_id = Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!(
            "conveyor:content.page_render:{}:{page_plan_sha}",
            ctx.tenant
        )
        .as_bytes(),
    );
    if let Some(existing) = store::document::get_document_tx(&mut *tx, ctx.tenant, plan_document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        && existing.status == "active"
    {
        return Ok(PageRenderOut {
            document_id: existing.id.to_string(),
            version: common::version_i64(existing.version),
            schema: PAGE_PLAN_SCHEMA.to_owned(),
            adapter: ADAPTER_NAME.to_owned(),
            page_plan_sha,
            branch: plan.branch,
            route: plan.route,
            locale: plan.locale,
            page_path: plan.page_path,
            title: plan.title,
            manifest_front_matter: plan.manifest_front_matter,
            main_body: plan.main_body,
            files: file_entries,
            index_entry_patch,
            renderer_contract_commit: contract.commit,
            created: false,
        });
    }
    let body = format!(
        "# Content page plan\n\nRoute: {}\nLocale: {}\nPlan SHA: `{}`\nAdapter: {}\n",
        plan.route, plan.locale, page_plan_sha, ADAPTER_NAME
    );
    let body_sha = crate::spec::sha256_hex(body.as_bytes());
    let actor = common::recorded_actor(ctx.actor_id);
    let mut meta = serde_json::Map::new();
    meta.insert("content_type".to_owned(), json!("text/markdown"));
    meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta.insert("sha256".to_owned(), json!(body_sha));
    meta.insert("schema".to_owned(), json!(PAGE_PLAN_SCHEMA));
    meta.insert("adapter".to_owned(), json!(ADAPTER_NAME));
    meta.insert("page_plan_sha".to_owned(), json!(page_plan_sha));
    meta.insert(
        PAGE_PLAN_KEY.to_owned(),
        serde_json::to_value(&plan).map_err(|_| ActionError::internal())?,
    );
    let meta = Value::Object(meta);
    let new_document = NewDocument {
        id: plan_document_id,
        project_id: None,
        card_id: None,
        parent_document_id: None,
        kind: "document".to_owned(),
        title: format!("Content page plan {}", plan.route),
        status: "active".to_owned(),
        object_key: None,
        content_hash: Some(body_sha),
        body: Some(body),
        external_ref: None,
        meta,
        publishable: false,
        category: Some("content_page_plan".to_owned()),
        unit: None,
        created_by: actor,
        updated_by: actor,
    };
    let created = store::document::create_document_tx(&mut *tx, ctx.tenant, &new_document)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?;
    common::write_revision_tx(&mut *tx, ctx.tenant, &created, "created", actor).await?;
    common::emit_created_tx(&mut *tx, &ctx, &created, PAGE_PLAN_SCHEMA).await?;
    Ok(PageRenderOut {
        document_id: created.id.to_string(),
        version: common::version_i64(created.version),
        schema: PAGE_PLAN_SCHEMA.to_owned(),
        adapter: ADAPTER_NAME.to_owned(),
        page_plan_sha,
        branch: plan.branch,
        route: plan.route,
        locale: plan.locale,
        page_path: plan.page_path,
        title: plan.title,
        manifest_front_matter: plan.manifest_front_matter,
        main_body: plan.main_body,
        files: file_entries,
        index_entry_patch,
        renderer_contract_commit: contract.commit,
        created: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_contract_is_pinned_to_the_fixture_commit() {
        let contract = default_renderer_contract();
        assert_eq!(contract.commit.len(), 40);
        assert_eq!(contract.adapter, "homepage_manifest_v1");
        assert_eq!(contract.repository, "nonagenticai/nonagentic_homepage");
        assert!(check_renderer_contract(&contract).is_ok());
    }

    #[test]
    fn a_changed_renderer_contract_is_a_harness_request() {
        let mut changed = default_renderer_contract();
        changed.max_index_entries = 128;
        let error = check_renderer_contract(&changed).expect_err("changed contract refused");
        assert_eq!(error.status, 409);
        assert_eq!(error.code, "harness_request");
    }
}
