//! W1 web presence — the page spec, the site inventory and the one publish seam.
//!
//! The conveyor authors, reviews and versions a page spec and publishes it as a content hand-off
//! into the shared website harness. It owns neither the harness nor any product runtime (D82):
//! [`site_inventory_list`] reads the configured tenant/domain mapping, and [`site_publish`]
//! sends one versioned content bundle to the configured harness only after the approval
//! primitive has recorded a review by a principal other than the page spec's author.
//!
//! The page spec itself is a versioned conveyor document (D1): `documents.compose` and
//! `documents.update` parse and validate `meta.page_spec` through
//! [`prepare_page_spec_tx`], which sets the tenant and review status server-side. The model is
//! deliberately document-first — no table is claimed here (P10) — and authoring reuses the
//! existing documents family and the assets the produce/analyse/media families already write.
//!
//! `site.publish_page` is the legacy `/1` seam: a `site.page_spec/2` content spec is refused
//! with [`CONTENT_SPEC_DELIVERY_LANE`] and delivered through `content.page_render`,
//! `content.page_commit` and `content.page_open_pr` instead.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, FailureEvent, HandlerCtx};
use crate::spec::FieldError;
use crate::views::EmptyIn;

/// The tenant-settings key carrying the site inventory, the tenant/domain mapping and the
/// harness URL.
pub const SETTINGS_KEY: &str = "site_inventory";
/// The document metadata key carrying a page spec.
pub const PAGE_SPEC_KEY: &str = "page_spec";
/// The page-spec schema marker (legacy `/1`, kept readable and updatable).
pub const PAGE_SPEC_SCHEMA: &str = "site.page_spec/1";
/// The channel-neutral content-spec schema marker (CONTENT WP1, conveyor#2941).
pub const PAGE_SPEC_SCHEMA_V2: &str = "site.page_spec/2";
/// Alias for [`PAGE_SPEC_SCHEMA_V2`].
pub const CONTENT_SPEC_SCHEMA: &str = PAGE_SPEC_SCHEMA_V2;
/// The channels a `site.page_spec/2` content spec may target.
pub const CONTENT_CHANNELS: [&str; 4] = ["website", "newsletter", "video_input", "multimedia"];
/// The i18n policies a `site.page_spec/2` content spec may declare.
pub const CONTENT_I18N_POLICIES: [&str; 2] = ["en_only", "catalogs"];
/// The closed block kinds a `site.page_spec/2` content spec may use.
pub const CONTENT_BLOCK_KINDS: [&str; 9] = [
    "hero", "prose", "cards", "table", "figure", "callout", "faq", "links", "chips",
];
/// The link kinds a `site.page_spec/2` content spec accepts.
const CONTENT_LINK_KINDS: [&str; 8] = [
    "internal",
    "external",
    "repo",
    "repos",
    "repository",
    "repositories",
    "public_repo",
    "public_link",
];
/// The content-bundle schema marker sent to the harness.
pub const BUNDLE_SCHEMA: &str = "site.page_bundle/1";
/// The v2 content-delivery actions a `site.page_spec/2` content spec is delivered through.
pub const CONTENT_DELIVERY_ACTIONS: [&str; 3] = [
    "content.page_render",
    "content.page_commit",
    "content.page_open_pr",
];
/// The typed refusal code when `site.publish_page` is handed a `site.page_spec/2` document.
pub const CONTENT_SPEC_DELIVERY_LANE: &str = "content_spec_delivery_lane";
/// The approval gate a page spec's review is recorded under.
pub const PUBLISH_GATE: &str = "site.publish_page";
/// The environment fallback naming the shared harness endpoint.
pub const HARNESS_ENV: &str = "CONVEYOR_SITE_HARNESS_URL";
/// The product applications the estate serves (`docs/SPEC_V2.md` §0.4).
pub const PRODUCT_APPLICATIONS: [&str; 4] = ["conveyor", "merqi", "raisemytickets", "w2v"];
/// Emitted when a page spec document is drafted.
pub const PAGE_SPEC_DRAFTED: &str = "web_page_spec.drafted";
/// Emitted when a drafted page spec is changed.
pub const PAGE_SPEC_UPDATED: &str = "web_page_spec.updated";
/// Emitted when a reviewed page spec is accepted by the harness.
pub const PAGE_SPEC_PUBLISHED: &str = "web_page_spec.published";
/// Emitted after a harness failure has rolled back the publish transaction.
pub const PAGE_SPEC_PUBLISH_FAILED: &str = "web_page_spec.publish_failed";

/// The harness call budget.
const HARNESS_TIMEOUT: Duration = Duration::from_secs(10);

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

// ── the page-spec model ───────────────────────────────────────────────────────────────────

/// One ordered section of a page spec.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageSection {
    /// Stable section identifier inside the page.
    pub id: String,
    /// The section heading.
    pub heading: String,
    /// The section copy.
    pub copy: String,
    /// Asset ids from the page spec's `assets` list this section cites.
    #[serde(default)]
    pub assets: Vec<String>,
}

/// One supplied asset a page spec cites: a stored document or an external URL.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageAsset {
    /// The asset id sections cite.
    pub id: String,
    /// The conveyor document holding the asset, when it is stored here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// An external asset URL, when the asset is not stored here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
}

/// The brief a page spec is authored from.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageBrief {
    /// The brief document, when the tenant recorded it as a conveyor document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The brief summary.
    pub summary: String,
}

/// The caller-supplied draft half of a page spec (`meta.page_spec` on `documents.compose` or
/// `documents.update`). The tenant and review status are server-owned and not part of the draft.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageSpecDraft {
    /// The page's mapped domain.
    pub domain: String,
    /// The page locale (for example `en` or `en-GB`).
    pub locale: String,
    /// The brief this draft came from.
    pub brief: PageBrief,
    /// The ordered sections.
    pub sections: Vec<PageSection>,
    /// The supplied assets the sections cite.
    #[serde(default)]
    pub assets: Vec<PageAsset>,
}

/// The stored legacy page spec inside `document.meta.page_spec` (`site.page_spec/1`).
///
/// `site.page_spec/2` content specs are stored under the same key but are delivered through the
/// content lane (`content.page_render` → `content.page_commit` → `content.page_open_pr`); the
/// legacy `site.publish_page` seam accepts `/1` only.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageSpec {
    /// The schema marker (`site.page_spec/1`).
    pub schema: String,
    /// The owning tenant slug, written server-side from the caller's tenant.
    pub tenant: String,
    /// The mapped domain.
    pub domain: String,
    /// The locale.
    pub locale: String,
    /// The brief the draft cites.
    pub brief: PageBrief,
    /// The ordered sections.
    pub sections: Vec<PageSection>,
    /// The supplied assets.
    #[serde(default)]
    pub assets: Vec<PageAsset>,
    /// The review lifecycle state at draft time; the authoritative review is the approval row.
    pub review_status: String,
}

// ── the channel-neutral content spec (`site.page_spec/2`) ───────────────────────────────

/// The brief a `site.page_spec/2` content spec is authored from.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentBriefRef {
    /// The brief document, when the tenant recorded it as a `content.content_brief/1`
    /// document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The brief summary.
    #[serde(default)]
    pub summary: String,
}

/// The evidence ledger a `site.page_spec/2` content spec cites.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRef {
    /// The active evidence-ledger document.
    #[serde(
        default,
        alias = "document_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub ledger_document_id: Option<Uuid>,
}

/// The target binding of a `site.page_spec/2` content spec or a content brief.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentTarget {
    /// The target repository, as a string or UUID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository_id: Option<String>,
    /// The channel adapter key.
    #[serde(default)]
    pub adapter: String,
    /// The base branch or ref.
    #[serde(default)]
    pub base: String,
    /// The page path in the target repository, for website targets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_path: Option<String>,
    /// The issue identity, for newsletter and issue-shaped targets.
    #[serde(
        default,
        alias = "issue_identity",
        alias = "issue_number",
        alias = "issue",
        skip_serializing_if = "Option::is_none"
    )]
    pub issue_id: Option<String>,
    /// The site route, when the channel has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    /// The asset root in the target repository.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_root: Option<String>,
    /// The bounded index entry the adapter may patch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index_entry: Option<String>,
}

/// One asset a `site.page_spec/2` content spec cites.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentAsset {
    /// The asset id blocks cite.
    #[serde(default)]
    pub id: String,
    /// The active conveyor document holding the asset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// An external asset URL, when the asset is not stored here.
    #[serde(default, alias = "href", skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// Alternative text, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
}

/// One typed link a `site.page_spec/2` content spec carries.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentLink {
    /// Optional link id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// `internal`, `external` or a repository link kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The link label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The link text, when named that way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// An alternate link title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The link URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The link href, when the item uses that name.
    #[serde(default, alias = "path", skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    /// The link target, when the item uses that name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// The repository binding for a repository link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository_id: Option<String>,
}

/// One item inside a `cards`, `faq`, `links` or other repeating typed block.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockItem {
    /// Optional item id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Item title.
    #[serde(default, alias = "headline", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Item heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// Item body copy.
    #[serde(default, alias = "copy", skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Item text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Item label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Item description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Item summary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Item icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Item value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// FAQ question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// FAQ answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    /// Asset id the item cites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    /// Asset id alias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    /// Asset ids the item cites.
    #[serde(default, alias = "asset_ids", skip_serializing_if = "Vec::is_empty")]
    pub assets: Vec<String>,
    /// Item URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Item href.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    /// Item link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

/// One row of a `table` block.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BlockRow {
    /// A row of string cells.
    Cells(Vec<String>),
    /// A labelled row.
    Labelled(BTreeMap<String, String>),
}

/// One closed typed block of a `site.page_spec/2` content spec.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentBlock {
    /// The stable block id.
    #[serde(default)]
    pub id: String,
    /// The closed block kind.
    #[serde(default)]
    pub kind: String,
    /// A title (for example a hero or card title).
    #[serde(default, alias = "headline", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// A heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// A subtitle or supporting line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// An eyebrow label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eyebrow: Option<String>,
    /// A short label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// An icon name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Body copy.
    #[serde(default, alias = "copy", skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// A description, when named that way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Plain text copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Callout tone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    /// Optional heading level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    /// Optional block variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// Asset id the block cites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    /// Asset id alias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    /// Asset ids the block cites.
    #[serde(default, alias = "asset_ids", skip_serializing_if = "Vec::is_empty")]
    pub assets: Vec<String>,
    /// Block URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Block href.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    /// Block source URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    /// Block link URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Figure width, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Figure height, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Figure alt text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// Figure caption.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Repeating items (`cards`, `faq`, `links`, …).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<BlockItem>,
    /// Table rows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<BlockRow>,
    /// Table columns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<String>,
    /// Table headers, when named that way.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<String>,
    /// Typed links carried by a `links` block.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<ContentLink>,
    /// Chips carried by a `chips` block.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chips: Vec<String>,
}

/// The stored `site.page_spec/2` content spec inside `document.meta.page_spec`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContentSpec {
    /// The schema marker (`site.page_spec/2`).
    pub schema: String,
    /// The owning tenant slug, written server-side from the caller's tenant.
    pub tenant: String,
    /// The mapped domain.
    pub domain: String,
    /// The channel-neutral content channel.
    pub channel: String,
    /// The locale.
    pub locale: String,
    /// The i18n policy.
    pub i18n: String,
    /// The brief the draft cites.
    pub brief: ContentBriefRef,
    /// The evidence-ledger reference, when cited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<EvidenceRef>,
    /// The active figure-plan document, when cited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure_plan_document_id: Option<Uuid>,
    /// The target binding.
    pub target: ContentTarget,
    /// The ordered closed typed blocks.
    pub blocks: Vec<ContentBlock>,
    /// The supplied assets.
    #[serde(default)]
    pub assets: Vec<ContentAsset>,
    /// The typed links.
    #[serde(default)]
    pub links: Vec<ContentLink>,
    /// The review lifecycle state at draft time; the authoritative review is the approval row.
    pub review_status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContentSpecInput {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    tenant: Option<String>,
    #[serde(default)]
    review_status: Option<String>,
    #[serde(default)]
    domain: String,
    #[serde(default)]
    channel: String,
    #[serde(default)]
    locale: String,
    #[serde(default)]
    i18n: String,
    #[serde(default)]
    brief: Option<ContentBriefRef>,
    #[serde(default)]
    evidence: Option<EvidenceRef>,
    #[serde(default)]
    figure_plan_document_id: Option<Uuid>,
    #[serde(default)]
    target: Option<ContentTarget>,
    #[serde(default)]
    blocks: Vec<ContentBlock>,
    #[serde(default)]
    assets: Vec<ContentAsset>,
    #[serde(default)]
    links: Vec<ContentLink>,
}

/// A validated page spec, either legacy `/1` or channel-neutral `/2`.
pub(crate) enum PreparedPageSpec {
    V1(Box<PageSpec>),
    V2(Box<ContentSpec>),
}

impl PreparedPageSpec {
    fn event_fields(&self) -> (&str, &str, usize, usize, &str) {
        match self {
            PreparedPageSpec::V1(spec) => (
                spec.domain.as_str(),
                spec.locale.as_str(),
                spec.sections.len(),
                spec.assets.len(),
                spec.review_status.as_str(),
            ),
            PreparedPageSpec::V2(spec) => (
                spec.domain.as_str(),
                spec.locale.as_str(),
                spec.blocks.len(),
                spec.assets.len(),
                spec.review_status.as_str(),
            ),
        }
    }
}

pub(crate) fn required_field(field: &str, detail: impl Into<String>) -> FieldError {
    FieldError {
        field: field.to_owned(),
        code: "required".to_owned(),
        detail: detail.into(),
    }
}

pub(crate) fn content_channel_error(field: &str, raw: &str) -> Option<FieldError> {
    let value = raw.trim();
    if value.is_empty() {
        return Some(required_field(field, "a channel is required"));
    }
    if !CONTENT_CHANNELS.contains(&value) {
        return Some(FieldError {
            field: field.to_owned(),
            code: "invalid_value".to_owned(),
            detail: format!("channel must be one of {}", CONTENT_CHANNELS.join(", ")),
        });
    }
    None
}

pub(crate) fn i18n_error(field: &str, raw: &str) -> Option<FieldError> {
    let value = raw.trim();
    if value.is_empty() {
        return Some(required_field(field, "an i18n policy is required"));
    }
    if !CONTENT_I18N_POLICIES.contains(&value) {
        return Some(FieldError {
            field: field.to_owned(),
            code: "invalid_value".to_owned(),
            detail: format!("i18n must be one of {}", CONTENT_I18N_POLICIES.join(", ")),
        });
    }
    None
}

/// Whether a URL is safe for a content link or asset: http(s) or a site-relative path
/// starting with `/`. Schemes such as `javascript:`, `data:` and `vbscript:` are refused.
pub(crate) fn is_safe_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control() || c == '\\') {
        return false;
    }
    if let Some(rest) = trimmed.strip_prefix('/') {
        return !rest.starts_with('/');
    }
    let lower = trimmed.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    rest.is_some_and(|rest| {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        !host.is_empty()
    })
}

fn normalize_optional_text(value: &mut Option<String>) {
    let Some(text) = value.take() else {
        return;
    };
    let trimmed = text.trim().to_owned();
    if !trimmed.is_empty() {
        *value = Some(trimmed);
    }
}

pub(crate) fn validate_content_target(
    target: &mut ContentTarget,
    field: &str,
    errors: &mut Vec<FieldError>,
) {
    target.adapter = target.adapter.trim().to_owned();
    target.base = target.base.trim().to_owned();
    if target.adapter.is_empty() {
        errors.push(required_field(
            &format!("{field}.adapter"),
            "a target needs an adapter",
        ));
    }
    if target.base.is_empty() {
        errors.push(required_field(
            &format!("{field}.base"),
            "a target needs a base",
        ));
    }
    normalize_optional_text(&mut target.repository_id);
    normalize_optional_text(&mut target.page_path);
    normalize_optional_text(&mut target.issue_id);
    normalize_optional_text(&mut target.route);
    normalize_optional_text(&mut target.asset_root);
    normalize_optional_text(&mut target.index_entry);
}

fn normalise_key(key: &str) -> String {
    key.chars()
        .filter(|c| *c != '_' && *c != '-')
        .flat_map(char::to_lowercase)
        .collect()
}

fn is_forbidden_html_key(key: &str) -> bool {
    matches!(
        normalise_key(key).as_str(),
        "html"
            | "rawhtml"
            | "innerhtml"
            | "outerhtml"
            | "dangerouslysetinnerhtml"
            | "script"
            | "scripts"
            | "scriptsrc"
            | "srcdoc"
            | "iframe"
            | "object"
            | "embed"
            | "onclick"
            | "onload"
            | "onerror"
            | "onmouseover"
            | "onfocus"
            | "onsubmit"
            | "onchange"
            | "oninput"
            | "onkeydown"
            | "onkeyup"
    )
}

fn contains_raw_html(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    if lower.contains("<script") || lower.contains("</script") || lower.contains("<iframe") {
        return true;
    }
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'<' {
            let mut next = index + 1;
            if next < bytes.len() && (bytes[next] == b'/' || bytes[next] == b'!') {
                next += 1;
            }
            if next < bytes.len() && bytes[next].is_ascii_alphabetic() {
                let limit = (index + 400).min(bytes.len());
                let mut cursor = next;
                while cursor < limit {
                    if bytes[cursor] == b'>' {
                        return true;
                    }
                    if bytes[cursor] == b'\n' {
                        break;
                    }
                    cursor += 1;
                }
            }
        }
        index += 1;
    }
    false
}

fn scan_raw_html(value: &Value, path: &str, errors: &mut Vec<FieldError>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let child_path = format!("{path}.{key}");
                if is_forbidden_html_key(key) {
                    errors.push(FieldError {
                        field: child_path,
                        code: "raw_html".to_owned(),
                        detail: format!(
                            "field {key:?} is not allowed: content specs carry no raw HTML or script fields"
                        ),
                    });
                    continue;
                }
                scan_raw_html(child, &child_path, errors);
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                scan_raw_html(child, &format!("{path}[{index}]"), errors);
            }
        }
        Value::String(text) if contains_raw_html(text) => {
            errors.push(FieldError {
                field: path.to_owned(),
                code: "raw_html".to_owned(),
                detail: "raw HTML or script text is not allowed; use the closed typed block fields"
                    .to_owned(),
            });
        }
        _ => {}
    }
}

const SPEC_V2_KEYS: &[&str] = &[
    "schema",
    "tenant",
    "review_status",
    "domain",
    "channel",
    "locale",
    "i18n",
    "brief",
    "evidence",
    "figure_plan_document_id",
    "target",
    "blocks",
    "assets",
    "links",
];
const BRIEF_REF_KEYS: &[&str] = &["document_id", "summary"];
const EVIDENCE_KEYS: &[&str] = &["ledger_document_id", "document_id"];
const TARGET_KEYS: &[&str] = &[
    "repository_id",
    "adapter",
    "base",
    "page_path",
    "issue_id",
    "issue_identity",
    "issue_number",
    "issue",
    "route",
    "asset_root",
    "index_entry",
];
const ASSET_KEYS: &[&str] = &["id", "document_id", "url", "href", "media_type", "alt"];
const LINK_KEYS: &[&str] = &[
    "id",
    "kind",
    "label",
    "text",
    "title",
    "url",
    "href",
    "path",
    "target",
    "repository_id",
];
const BLOCK_KEYS: &[&str] = &[
    "id",
    "kind",
    "title",
    "headline",
    "heading",
    "subtitle",
    "eyebrow",
    "label",
    "icon",
    "body",
    "copy",
    "description",
    "text",
    "tone",
    "level",
    "variant",
    "asset_id",
    "asset",
    "assets",
    "asset_ids",
    "url",
    "href",
    "src",
    "link",
    "width",
    "height",
    "alt",
    "caption",
    "items",
    "rows",
    "columns",
    "headers",
    "links",
    "chips",
];
const ITEM_KEYS: &[&str] = &[
    "id",
    "title",
    "headline",
    "heading",
    "body",
    "copy",
    "text",
    "label",
    "description",
    "summary",
    "icon",
    "value",
    "question",
    "answer",
    "asset_id",
    "asset",
    "assets",
    "asset_ids",
    "url",
    "href",
    "link",
];

fn check_known_keys(value: &Value, path: &str, allowed: &[&str], errors: &mut Vec<FieldError>) {
    let Some(object) = value.as_object() else {
        return;
    };
    for key in object.keys() {
        if is_forbidden_html_key(key) {
            continue;
        }
        if !allowed.contains(&key.as_str()) {
            errors.push(FieldError {
                field: format!("{path}.{key}"),
                code: "unknown_field".to_owned(),
                detail: format!("field {key:?} is not a known field"),
            });
        }
    }
}

fn check_v2_known_paths(raw: &Value, errors: &mut Vec<FieldError>) {
    check_known_keys(raw, "meta.page_spec", SPEC_V2_KEYS, errors);
    let Some(object) = raw.as_object() else {
        return;
    };
    if let Some(brief) = object.get("brief") {
        check_known_keys(brief, "meta.page_spec.brief", BRIEF_REF_KEYS, errors);
    }
    if let Some(evidence) = object.get("evidence") {
        check_known_keys(evidence, "meta.page_spec.evidence", EVIDENCE_KEYS, errors);
    }
    if let Some(target) = object.get("target") {
        check_known_keys(target, "meta.page_spec.target", TARGET_KEYS, errors);
    }
    if let Some(Value::Array(assets)) = object.get("assets") {
        for (index, asset) in assets.iter().enumerate() {
            check_known_keys(
                asset,
                &format!("meta.page_spec.assets[{index}]"),
                ASSET_KEYS,
                errors,
            );
        }
    }
    if let Some(Value::Array(links)) = object.get("links") {
        for (index, link) in links.iter().enumerate() {
            check_known_keys(
                link,
                &format!("meta.page_spec.links[{index}]"),
                LINK_KEYS,
                errors,
            );
        }
    }
    if let Some(Value::Array(blocks)) = object.get("blocks") {
        for (index, block) in blocks.iter().enumerate() {
            let path = format!("meta.page_spec.blocks[{index}]");
            check_known_keys(block, &path, BLOCK_KEYS, errors);
            if let Some(block_object) = block.as_object()
                && let Some(Value::Array(items)) = block_object.get("items")
            {
                for (item_index, item) in items.iter().enumerate() {
                    check_known_keys(
                        item,
                        &format!("{path}.items[{item_index}]"),
                        ITEM_KEYS,
                        errors,
                    );
                }
            }
            if let Some(block_object) = block.as_object()
                && let Some(Value::Array(block_links)) = block_object.get("links")
            {
                for (link_index, link) in block_links.iter().enumerate() {
                    check_known_keys(
                        link,
                        &format!("{path}.links[{link_index}]"),
                        LINK_KEYS,
                        errors,
                    );
                }
            }
        }
    }
}

fn validate_optional_url(value: &mut Option<String>, field: &str, errors: &mut Vec<FieldError>) {
    normalize_optional_text(value);
    if let Some(url) = value.as_deref()
        && !is_safe_url(url)
    {
        errors.push(FieldError {
            field: field.to_owned(),
            code: "invalid_value".to_owned(),
            detail: "a url must be http(s) or a site-relative path starting with `/`".to_owned(),
        });
    }
}

fn validate_asset_ref(
    value: &mut Option<String>,
    field: &str,
    asset_ids: &BTreeSet<String>,
    errors: &mut Vec<FieldError>,
) {
    normalize_optional_text(value);
    if let Some(reference) = value.as_deref()
        && !asset_ids.contains(reference)
    {
        errors.push(FieldError {
            field: field.to_owned(),
            code: "unknown_asset".to_owned(),
            detail: format!("asset {reference:?} is not declared in meta.page_spec.assets"),
        });
    }
}

fn validate_asset_refs(
    values: &mut [String],
    field: &str,
    asset_ids: &BTreeSet<String>,
    errors: &mut Vec<FieldError>,
) {
    for (index, value) in values.iter_mut().enumerate() {
        let trimmed = value.trim().to_owned();
        *value = trimmed.clone();
        if trimmed.is_empty() {
            errors.push(required_field(
                &format!("{field}[{index}]"),
                "an asset reference needs an id",
            ));
        } else if !asset_ids.contains(&trimmed) {
            errors.push(FieldError {
                field: format!("{field}[{index}]"),
                code: "unknown_asset".to_owned(),
                detail: format!("asset {trimmed:?} is not declared in meta.page_spec.assets"),
            });
        }
    }
}

fn validate_links(links: &mut [ContentLink], prefix: &str, errors: &mut Vec<FieldError>) {
    for (index, link) in links.iter_mut().enumerate() {
        let field = format!("{prefix}[{index}]");
        normalize_optional_text(&mut link.id);
        normalize_optional_text(&mut link.kind);
        normalize_optional_text(&mut link.label);
        normalize_optional_text(&mut link.text);
        normalize_optional_text(&mut link.title);
        normalize_optional_text(&mut link.url);
        normalize_optional_text(&mut link.href);
        normalize_optional_text(&mut link.target);
        normalize_optional_text(&mut link.repository_id);
        if link.url.is_none() && link.href.is_none() && link.target.is_none() {
            errors.push(required_field(
                &format!("{field}.url"),
                "a link needs a url, href or target",
            ));
        }
        if let Some(url) = link.url.as_deref()
            && !is_safe_url(url)
        {
            errors.push(FieldError {
                field: format!("{field}.url"),
                code: "invalid_value".to_owned(),
                detail: "a link url must be http(s) or a site-relative path starting with `/`"
                    .to_owned(),
            });
        }
        if let Some(href) = link.href.as_deref()
            && !is_safe_url(href)
        {
            errors.push(FieldError {
                field: format!("{field}.href"),
                code: "invalid_value".to_owned(),
                detail: "a link href must be http(s) or a site-relative path starting with `/`"
                    .to_owned(),
            });
        }
        if let Some(target) = link.target.as_deref()
            && !is_safe_url(target)
        {
            errors.push(FieldError {
                field: format!("{field}.target"),
                code: "invalid_value".to_owned(),
                detail: "a link target must be http(s) or a site-relative path starting with `/`"
                    .to_owned(),
            });
        }
        if let Some(kind) = link.kind.as_deref()
            && !CONTENT_LINK_KINDS.contains(&kind)
        {
            errors.push(FieldError {
                field: format!("{field}.kind"),
                code: "invalid_value".to_owned(),
                detail: format!("link kind must be one of {}", CONTENT_LINK_KINDS.join(", ")),
            });
        }
    }
}

fn trim_block_fields(block: &mut ContentBlock) {
    normalize_optional_text(&mut block.title);
    normalize_optional_text(&mut block.heading);
    normalize_optional_text(&mut block.subtitle);
    normalize_optional_text(&mut block.eyebrow);
    normalize_optional_text(&mut block.label);
    normalize_optional_text(&mut block.icon);
    normalize_optional_text(&mut block.body);
    normalize_optional_text(&mut block.description);
    normalize_optional_text(&mut block.text);
    normalize_optional_text(&mut block.tone);
    normalize_optional_text(&mut block.variant);
    normalize_optional_text(&mut block.asset_id);
    normalize_optional_text(&mut block.asset);
    normalize_optional_text(&mut block.url);
    normalize_optional_text(&mut block.href);
    normalize_optional_text(&mut block.src);
    normalize_optional_text(&mut block.link);
    normalize_optional_text(&mut block.alt);
    normalize_optional_text(&mut block.caption);
    for column in &mut block.columns {
        *column = column.trim().to_owned();
    }
    for header in &mut block.headers {
        *header = header.trim().to_owned();
    }
    for chip in &mut block.chips {
        *chip = chip.trim().to_owned();
    }
    for row in &mut block.rows {
        match row {
            BlockRow::Cells(cells) => {
                for cell in cells {
                    *cell = cell.trim().to_owned();
                }
            }
            BlockRow::Labelled(values) => {
                for value in values.values_mut() {
                    *value = value.trim().to_owned();
                }
            }
        }
    }
}

fn validate_content_assets(
    assets: &mut [ContentAsset],
    errors: &mut Vec<FieldError>,
) -> (BTreeSet<String>, Vec<(String, Uuid)>) {
    let mut asset_ids = BTreeSet::new();
    let mut documents = Vec::new();
    for (index, asset) in assets.iter_mut().enumerate() {
        let field = format!("meta.page_spec.assets[{index}]");
        asset.id = asset.id.trim().to_owned();
        normalize_optional_text(&mut asset.url);
        normalize_optional_text(&mut asset.media_type);
        normalize_optional_text(&mut asset.alt);
        if asset.id.is_empty() {
            errors.push(required_field(
                &format!("{field}.id"),
                "an asset needs an id",
            ));
        } else if !asset_ids.insert(asset.id.clone()) {
            errors.push(FieldError {
                field: format!("{field}.id"),
                code: "duplicate".to_owned(),
                detail: format!("asset id {:?} appears twice", asset.id),
            });
        }
        if asset.document_id.is_none() && asset.url.is_none() {
            errors.push(required_field(
                &field,
                "an asset names a document_id or a url",
            ));
        }
        if let Some(url) = asset.url.as_deref()
            && !is_safe_url(url)
        {
            errors.push(FieldError {
                field: format!("{field}.url"),
                code: "invalid_value".to_owned(),
                detail: "an asset url must be http(s) or a site-relative path starting with `/`"
                    .to_owned(),
            });
        }
        if let Some(document_id) = asset.document_id {
            documents.push((format!("{field}.document_id"), document_id));
        }
    }
    (asset_ids, documents)
}

fn validate_content_blocks(
    blocks: &mut [ContentBlock],
    asset_ids: &BTreeSet<String>,
    errors: &mut Vec<FieldError>,
) {
    let mut block_ids = BTreeSet::new();
    for (index, block) in blocks.iter_mut().enumerate() {
        let field = format!("meta.page_spec.blocks[{index}]");
        block.id = block.id.trim().to_owned();
        block.kind = block.kind.trim().to_owned();
        if block.id.is_empty() {
            errors.push(required_field(
                &format!("{field}.id"),
                "a block needs an id",
            ));
        } else if !block_ids.insert(block.id.clone()) {
            errors.push(FieldError {
                field: format!("{field}.id"),
                code: "duplicate".to_owned(),
                detail: format!("block id {:?} appears twice", block.id),
            });
        }
        if block.kind.is_empty() {
            errors.push(required_field(
                &format!("{field}.kind"),
                "a block needs a kind",
            ));
        } else if !CONTENT_BLOCK_KINDS.contains(&block.kind.as_str()) {
            errors.push(FieldError {
                field: format!("{field}.kind"),
                code: "invalid_value".to_owned(),
                detail: format!(
                    "unknown block kind {:?}; expected one of {}",
                    block.kind,
                    CONTENT_BLOCK_KINDS.join(", ")
                ),
            });
        }
        trim_block_fields(block);
        validate_optional_url(&mut block.url, &format!("{field}.url"), errors);
        validate_optional_url(&mut block.href, &format!("{field}.href"), errors);
        validate_optional_url(&mut block.src, &format!("{field}.src"), errors);
        validate_optional_url(&mut block.link, &format!("{field}.link"), errors);
        validate_asset_ref(
            &mut block.asset_id,
            &format!("{field}.asset_id"),
            asset_ids,
            errors,
        );
        validate_asset_ref(
            &mut block.asset,
            &format!("{field}.asset"),
            asset_ids,
            errors,
        );
        validate_asset_refs(
            &mut block.assets,
            &format!("{field}.assets"),
            asset_ids,
            errors,
        );
        for (item_index, item) in block.items.iter_mut().enumerate() {
            let item_field = format!("{field}.items[{item_index}]");
            normalize_optional_text(&mut item.id);
            normalize_optional_text(&mut item.title);
            normalize_optional_text(&mut item.heading);
            normalize_optional_text(&mut item.body);
            normalize_optional_text(&mut item.text);
            normalize_optional_text(&mut item.label);
            normalize_optional_text(&mut item.description);
            normalize_optional_text(&mut item.summary);
            normalize_optional_text(&mut item.icon);
            normalize_optional_text(&mut item.value);
            normalize_optional_text(&mut item.question);
            normalize_optional_text(&mut item.answer);
            normalize_optional_text(&mut item.asset_id);
            normalize_optional_text(&mut item.asset);
            validate_optional_url(&mut item.url, &format!("{item_field}.url"), errors);
            validate_optional_url(&mut item.href, &format!("{item_field}.href"), errors);
            validate_optional_url(&mut item.link, &format!("{item_field}.link"), errors);
            validate_asset_ref(
                &mut item.asset_id,
                &format!("{item_field}.asset_id"),
                asset_ids,
                errors,
            );
            validate_asset_ref(
                &mut item.asset,
                &format!("{item_field}.asset"),
                asset_ids,
                errors,
            );
            validate_asset_refs(
                &mut item.assets,
                &format!("{item_field}.assets"),
                asset_ids,
                errors,
            );
        }
        validate_links(&mut block.links, &format!("{field}.links"), errors);
    }
}

pub(crate) async fn tenant_slug_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<String, ActionError> {
    store::tenants::slug_by_id_tx(&mut *conn, tenant.as_uuid())
        .await
        .map_err(|error| {
            tracing::error!(%error, "site: read the tenant slug");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)
}

fn normalise_domain(raw: &str) -> String {
    raw.trim().trim_end_matches('.').to_ascii_lowercase()
}

fn clean_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

async fn ensure_active_document(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    field: &str,
) -> Result<(), ActionError> {
    let document = store::document::get_document_tx(&mut *conn, tenant, id)
        .await
        .map_err(|error| crate::documents::document_error(error, "site"))?;
    match document {
        Some(document) if document.status == "active" => Ok(()),
        _ => Err(invalid(
            field,
            "not_found",
            format!("document {id} is not an active document in this tenant"),
        )),
    }
}

async fn prepare_content_spec_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    raw: Value,
) -> Result<ContentSpec, ActionError> {
    if !raw.is_object() {
        return Err(invalid(
            "meta.page_spec",
            "invalid_type",
            "a content spec must be a JSON object",
        ));
    }
    let mut scan_errors = Vec::new();
    scan_raw_html(&raw, "meta.page_spec", &mut scan_errors);
    check_v2_known_paths(&raw, &mut scan_errors);
    if !scan_errors.is_empty() {
        return Err(ActionError::invalid_input(scan_errors));
    }
    let input: ContentSpecInput = serde_json::from_value(raw).map_err(|error| {
        invalid(
            "meta.page_spec",
            "invalid_page_spec",
            format!("the content spec does not match the required shape: {error}"),
        )
    })?;
    let ContentSpecInput {
        schema,
        tenant: _echoed_tenant,
        review_status: _echoed_review_status,
        domain,
        channel,
        locale,
        i18n,
        brief,
        evidence,
        figure_plan_document_id,
        target,
        blocks,
        assets,
        links,
    } = input;
    let mut errors: Vec<FieldError> = Vec::new();
    if let Some(schema) = schema.as_deref()
        && !schema.trim().is_empty()
        && schema.trim() != PAGE_SPEC_SCHEMA_V2
    {
        errors.push(FieldError {
            field: "meta.page_spec.schema".to_owned(),
            code: "invalid_value".to_owned(),
            detail: format!(
                "a channel-neutral content spec carries schema {PAGE_SPEC_SCHEMA_V2:?}"
            ),
        });
    }
    let domain = normalise_domain(&domain);
    if domain.is_empty() {
        errors.push(required_field(
            "meta.page_spec.domain",
            "a content spec needs a domain",
        ));
    }
    if let Some(error) = content_channel_error("meta.page_spec.channel", &channel) {
        errors.push(error);
    }
    let channel = channel.trim().to_owned();
    let locale = locale.trim().to_owned();
    if locale.is_empty() {
        errors.push(required_field(
            "meta.page_spec.locale",
            "a content spec needs a locale",
        ));
    }
    if let Some(error) = i18n_error("meta.page_spec.i18n", &i18n) {
        errors.push(error);
    }
    let i18n = i18n.trim().to_owned();

    let mut document_refs: Vec<(String, Uuid)> = Vec::new();

    let brief = match brief {
        Some(mut brief) => {
            brief.summary = brief.summary.trim().to_owned();
            if brief.summary.is_empty() && brief.document_id.is_none() {
                errors.push(required_field(
                    "meta.page_spec.brief",
                    "the brief needs a summary or a brief document id",
                ));
            }
            if let Some(document_id) = brief.document_id {
                document_refs.push(("meta.page_spec.brief.document_id".to_owned(), document_id));
            }
            Some(brief)
        }
        None => {
            errors.push(required_field(
                "meta.page_spec.brief",
                "a content spec needs a brief",
            ));
            None
        }
    };

    if let Some(evidence) = evidence.as_ref()
        && let Some(document_id) = evidence.ledger_document_id
    {
        document_refs.push((
            "meta.page_spec.evidence.ledger_document_id".to_owned(),
            document_id,
        ));
    }
    if let Some(document_id) = figure_plan_document_id {
        document_refs.push((
            "meta.page_spec.figure_plan_document_id".to_owned(),
            document_id,
        ));
    }

    let target = match target {
        Some(mut target) => {
            validate_content_target(&mut target, "meta.page_spec.target", &mut errors);
            Some(target)
        }
        None => {
            errors.push(required_field(
                "meta.page_spec.target",
                "a content spec needs a target",
            ));
            None
        }
    };

    let mut assets = assets;
    let (asset_ids, asset_documents) = validate_content_assets(&mut assets, &mut errors);
    document_refs.extend(asset_documents);

    let mut blocks = blocks;
    if blocks.is_empty() {
        errors.push(required_field(
            "meta.page_spec.blocks",
            "a content spec needs at least one block",
        ));
    } else {
        validate_content_blocks(&mut blocks, &asset_ids, &mut errors);
    }
    let mut links = links;
    validate_links(&mut links, "meta.page_spec.links", &mut errors);

    if !errors.is_empty() {
        return Err(ActionError::invalid_input(errors));
    }
    for (field, document_id) in document_refs {
        ensure_active_document(conn, tenant, document_id, &field).await?;
    }
    let tenant_slug = tenant_slug_tx(conn, tenant).await?;
    Ok(ContentSpec {
        schema: PAGE_SPEC_SCHEMA_V2.to_owned(),
        tenant: tenant_slug,
        domain,
        channel,
        locale,
        i18n,
        brief: brief.unwrap_or_default(),
        evidence,
        figure_plan_document_id,
        target: target.unwrap_or_default(),
        blocks,
        assets,
        links,
        review_status: "draft".to_owned(),
    })
}

/// Validate and canonicalise `meta.page_spec` for a page-spec document.
///
/// Called by `documents.compose` and `documents.update` when a document carries a page spec. The
/// tenant and the draft review status are written server-side, so a caller can neither bind a
/// spec to another tenant nor claim a review that did not happen. Cited brief and asset
/// documents must be active documents in the same tenant.
pub(crate) async fn prepare_page_spec_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    meta: &mut Value,
) -> Result<Option<PreparedPageSpec>, ActionError> {
    let Some(raw) = meta.get(PAGE_SPEC_KEY).cloned() else {
        return Ok(None);
    };
    let marker = raw.get("schema").and_then(Value::as_str);
    let is_v2 = match marker {
        Some(value) if value == PAGE_SPEC_SCHEMA_V2 => true,
        Some(value) if value == PAGE_SPEC_SCHEMA => false,
        Some(value) => {
            return Err(invalid(
                "meta.page_spec.schema",
                "invalid_value",
                format!("unknown page spec schema {value:?}"),
            ));
        }
        None => raw.get("channel").is_some() || raw.get("blocks").is_some(),
    };
    if is_v2 {
        let spec = prepare_content_spec_tx(conn, tenant, raw).await?;
        meta[PAGE_SPEC_KEY] = serde_json::to_value(&spec).map_err(|_| ActionError::internal())?;
        return Ok(Some(PreparedPageSpec::V2(Box::new(spec))));
    }
    // A caller may send the draft half, or a stored server-shaped spec echoed back by a
    // get-modify-write or kept in the merged meta of an unrelated `documents.update`. Accept
    // both strict shapes; server-owned fields are always re-derived below.
    let mut draft_raw = raw.clone();
    let strip_server_fields = marker.is_some()
        || draft_raw.get("tenant").is_some()
        || draft_raw.get("review_status").is_some();
    if let Some(object) = draft_raw.as_object_mut()
        && strip_server_fields
    {
        object.remove("schema");
        object.remove("tenant");
        object.remove("review_status");
    }
    let mut draft: PageSpecDraft = match serde_json::from_value::<PageSpecDraft>(draft_raw) {
        Ok(draft) => draft,
        Err(draft_error) => match serde_json::from_value::<PageSpec>(raw) {
            Ok(stored) if stored.schema == PAGE_SPEC_SCHEMA => PageSpecDraft {
                domain: stored.domain,
                locale: stored.locale,
                brief: stored.brief,
                sections: stored.sections,
                assets: stored.assets,
            },
            _ => {
                return Err(invalid(
                    "meta.page_spec",
                    "invalid_page_spec",
                    format!("the page spec does not match the required shape: {draft_error}"),
                ));
            }
        },
    };
    let domain = normalise_domain(&draft.domain);
    if domain.is_empty() {
        return Err(invalid(
            "meta.page_spec.domain",
            "required",
            "a page spec needs a domain",
        ));
    }
    let locale = draft.locale.trim().to_owned();
    if locale.is_empty() {
        return Err(invalid(
            "meta.page_spec.locale",
            "required",
            "a page spec needs a locale",
        ));
    }
    let brief_summary = draft.brief.summary.trim().to_owned();
    let brief_document_id = draft.brief.document_id;
    if brief_summary.is_empty() && brief_document_id.is_none() {
        return Err(invalid(
            "meta.page_spec.brief",
            "required",
            "the brief needs a summary or a brief document id",
        ));
    }
    if let Some(document_id) = brief_document_id {
        ensure_active_document(
            conn,
            tenant,
            document_id,
            "meta.page_spec.brief.document_id",
        )
        .await?;
    }
    if draft.sections.is_empty() {
        return Err(invalid(
            "meta.page_spec.sections",
            "required",
            "a page spec needs at least one section",
        ));
    }

    let mut asset_ids = BTreeSet::new();
    let mut assets = Vec::with_capacity(draft.assets.len());
    for (index, asset) in draft.assets.drain(..).enumerate() {
        let id = asset.id.trim().to_owned();
        if id.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].id"),
                "required",
                "an asset needs an id",
            ));
        }
        if !asset_ids.insert(id.clone()) {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].id"),
                "duplicate",
                format!("asset id {id:?} appears twice"),
            ));
        }
        let document_id = asset.document_id;
        let url = clean_optional(asset.url.as_deref());
        if document_id.is_none() && url.is_none() {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}]"),
                "required",
                "an asset names a document_id or a url",
            ));
        }
        if let Some(document_id) = document_id {
            ensure_active_document(
                conn,
                tenant,
                document_id,
                &format!("meta.page_spec.assets[{index}].document_id"),
            )
            .await?;
        }
        if let Some(url) = url.as_deref()
            && !(url.starts_with("http://") || url.starts_with("https://"))
        {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].url"),
                "invalid_value",
                "an asset url must be http(s)",
            ));
        }
        let media_type = clean_optional(asset.media_type.as_deref());
        assets.push(PageAsset {
            id,
            document_id,
            url,
            media_type,
        });
    }

    let mut section_ids = BTreeSet::new();
    let mut sections = Vec::with_capacity(draft.sections.len());
    for (index, section) in draft.sections.drain(..).enumerate() {
        let id = section.id.trim().to_owned();
        let heading = section.heading.trim().to_owned();
        let copy = section.copy.trim().to_owned();
        if id.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.sections[{index}].id"),
                "required",
                "a section needs an id",
            ));
        }
        if heading.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.sections[{index}].heading"),
                "required",
                "a section needs a heading",
            ));
        }
        if copy.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.sections[{index}].copy"),
                "required",
                "a section needs copy",
            ));
        }
        if !section_ids.insert(id.clone()) {
            return Err(invalid(
                &format!("meta.page_spec.sections[{index}].id"),
                "duplicate",
                format!("section id {id:?} appears twice"),
            ));
        }
        let mut cited = Vec::with_capacity(section.assets.len());
        for (reference_index, reference) in section.assets.iter().enumerate() {
            let reference = reference.trim().to_owned();
            if !asset_ids.contains(&reference) {
                return Err(invalid(
                    &format!("meta.page_spec.sections[{index}].assets[{reference_index}]"),
                    "unknown_asset",
                    format!("section {id:?} cites unknown asset {reference:?}"),
                ));
            }
            cited.push(reference);
        }
        sections.push(PageSection {
            id,
            heading,
            copy,
            assets: cited,
        });
    }

    let slug = store::tenants::slug_by_id_tx(&mut *conn, tenant.as_uuid())
        .await
        .map_err(|error| {
            tracing::error!(%error, "site: read the tenant slug");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let spec = PageSpec {
        schema: PAGE_SPEC_SCHEMA.to_owned(),
        tenant: slug,
        domain,
        locale,
        brief: PageBrief {
            document_id: brief_document_id,
            summary: brief_summary,
        },
        sections,
        assets,
        review_status: "draft".to_owned(),
    };
    meta[PAGE_SPEC_KEY] = serde_json::to_value(&spec).map_err(|_| ActionError::internal())?;
    Ok(Some(PreparedPageSpec::V1(Box::new(spec))))
}

/// Append one `web_page_spec.*` event for a page-spec document.
pub(crate) async fn emit_page_spec_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    event_type: &'static str,
    document_id: Uuid,
    version: u64,
    spec: &PreparedPageSpec,
) -> Result<(), ActionError> {
    let (domain, locale, section_count, asset_count, review_status) = spec.event_fields();
    let event = store::NewEvent {
        topic: format!("web_page_spec:{document_id}"),
        event_type: event_type.to_owned(),
        aggregate_type: "web_page_spec".to_owned(),
        aggregate_id: document_id,
        payload: json!({
            "document_id": document_id.to_string(),
            "version": version,
            "domain": domain,
            "locale": locale,
            "section_count": section_count,
            "asset_count": asset_count,
            "review_status": review_status,
        }),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *conn, ctx.tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, event = event_type, "site: append page-spec event");
            ActionError::internal()
        })?;
    Ok(())
}

// ── tenant configuration: the site inventory and the harness URL ─────────────────────────

#[derive(Clone, Debug, Deserialize)]
struct SiteConfigEntry {
    application: String,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    content_source: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct SiteSettings {
    #[serde(default)]
    sites: Vec<SiteConfigEntry>,
    #[serde(default)]
    harness_url: Option<String>,
}

fn parse_settings(settings: &Value) -> Result<SiteSettings, ActionError> {
    let Some(raw) = settings.get(SETTINGS_KEY) else {
        return Ok(SiteSettings::default());
    };
    if raw.is_null() {
        return Ok(SiteSettings::default());
    }
    let parsed: SiteSettings = serde_json::from_value(raw.clone()).map_err(|error| {
        invalid(
            "settings.site_inventory",
            "invalid_site_config",
            format!("the site inventory configuration is not readable: {error}"),
        )
    })?;
    for (index, entry) in parsed.sites.iter().enumerate() {
        if entry.application.trim().is_empty() {
            return Err(invalid(
                &format!("settings.site_inventory.sites[{index}].application"),
                "required",
                "each configured site names an application",
            ));
        }
    }
    Ok(parsed)
}

fn configured_by_application(
    settings: &SiteSettings,
) -> Result<BTreeMap<String, &SiteConfigEntry>, ActionError> {
    let mut by_application = BTreeMap::new();
    for (index, entry) in settings.sites.iter().enumerate() {
        let application = entry.application.trim().to_owned();
        if by_application.insert(application.clone(), entry).is_some() {
            return Err(invalid(
                &format!("settings.site_inventory.sites[{index}].application"),
                "duplicate",
                format!("application {application:?} is configured twice"),
            ));
        }
    }
    Ok(by_application)
}

fn inventory_from_settings(
    settings: &SiteSettings,
) -> Result<Vec<SiteInventoryEntry>, ActionError> {
    let by_application = configured_by_application(settings)?;
    let mut domain_counts: BTreeMap<String, usize> = BTreeMap::new();
    for entry in &settings.sites {
        if let Some(domain) = entry
            .domain
            .as_deref()
            .map(normalise_domain)
            .filter(|domain| !domain.is_empty())
        {
            *domain_counts.entry(domain).or_default() += 1;
        }
    }
    let mut applications: Vec<String> = PRODUCT_APPLICATIONS
        .iter()
        .map(|application| (*application).to_owned())
        .collect();
    for entry in &settings.sites {
        let application = entry.application.trim().to_owned();
        if !applications.contains(&application) {
            applications.push(application);
        }
    }
    let mut sites = Vec::with_capacity(applications.len());
    for application in applications {
        let entry = by_application.get(&application).copied();
        let domain = entry
            .and_then(|entry| entry.domain.as_deref())
            .map(normalise_domain)
            .filter(|domain| !domain.is_empty());
        let owner = entry
            .and_then(|entry| clean_optional(entry.owner.as_deref()))
            .unwrap_or_else(|| "tenant".to_owned());
        let content_source = entry
            .and_then(|entry| clean_optional(entry.content_source.as_deref()))
            .unwrap_or_else(|| "none".to_owned());
        let (mapped, status, reason) = match domain.as_deref() {
            None => (false, "unmapped", Some("no_domain")),
            Some(domain) if domain_counts.get(domain).copied().unwrap_or(0) == 1 => {
                (true, "mapped", None)
            }
            Some(_) => (
                false,
                "conflict",
                Some("domain_maps_to_multiple_applications"),
            ),
        };
        sites.push(SiteInventoryEntry {
            application,
            domain,
            owner,
            content_source,
            mapped,
            status: status.to_owned(),
            reason: reason.map(str::to_owned),
        });
    }
    Ok(sites)
}

// ── `site.inventory_list` ──────────────────────────────────────────────────────────────────

/// One site in the inventory read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SiteInventoryEntry {
    /// The product application key.
    pub application: String,
    /// The configured domain, when one is mapped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// The application's owner.
    pub owner: String,
    /// The current content source.
    pub content_source: String,
    /// Whether a domain maps to exactly this application.
    pub mapped: bool,
    /// `mapped`, `unmapped` or `conflict`.
    pub status: String,
    /// Why a site is not mapped, when it is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The inventory read's answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SiteInventoryOut {
    /// Every product application and its mapping, ordered application-first.
    pub sites: Vec<SiteInventoryEntry>,
}

/// Read the tenant's site inventory from its configuration.
///
/// A read over `tenant.settings.site_inventory`: every product application the estate serves is
/// named, with its domain when configured, its owner and current content source; an application
/// with no domain (or a domain mapping to more than one application, D5) is reported unmapped.
#[crate::action(
    name = "site.inventory_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_inventory_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<SiteInventoryOut, ActionError> {
    let tenant = store::actions::tenant_get(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "site.inventory_list: read tenant settings");
            ActionError::internal()
        })?;
    let settings = match tenant {
        Some(row) => parse_settings(&row.settings)?,
        None => SiteSettings::default(),
    };
    let sites = inventory_from_settings(&settings)?;
    Ok(SiteInventoryOut { sites })
}

// ── `site.publish_page` ─────────────────────────────────────────────────────────────────────────

/// `site.publish_page`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SitePublishIn {
    /// The page-spec document to publish.
    pub document_id: Uuid,
}

/// The recorded publish.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SitePublishOut {
    /// The published page-spec document.
    pub document_id: String,
    /// The document version whose content was published.
    pub document_version: u64,
    /// The sha256 of the content bundle sent to the harness.
    pub bundle_sha256: String,
    /// The mapped domain.
    pub domain: String,
    /// The product application the domain maps to.
    pub application: String,
    /// The page locale.
    pub locale: String,
    /// The approving review gate that authorised the publish.
    pub approval_id: String,
    /// The harness's HTTP status.
    pub harness_status: u16,
    /// The harness's receipt body, decoded when JSON.
    pub harness_receipt: Value,
    /// The `web_page_spec.published` event row that records the publish.
    pub event_id: String,
}

fn harness_failure(
    document_id: Uuid,
    document_version: u64,
    bundle_sha256: &str,
    domain: &str,
    application: &str,
    reason: String,
) -> ActionError {
    let detail = reason.clone();
    ActionError::new(
        409,
        "harness_unavailable",
        format!("site.publish_page: {reason}"),
    )
    .with_failure_event(FailureEvent {
        topic: format!("web_page_spec:{document_id}"),
        event_type: PAGE_SPEC_PUBLISH_FAILED.to_owned(),
        aggregate_type: "web_page_spec".to_owned(),
        aggregate_id: document_id,
        payload: json!({
            "document_id": document_id.to_string(),
            "document_version": document_version,
            "bundle_sha256": bundle_sha256,
            "domain": domain,
            "application": application,
            "reason": detail,
        }),
    })
}

/// Publish a reviewed legacy page spec into the shared website harness through the one seam.
///
/// The gate is the approval primitive: an approved `site.publish_page` gate for
/// `page_spec/<document_id>` opened after the document's latest version, decided by a principal
/// other than the page spec's author. The conveyor sends one versioned content bundle and emits
/// `web_page_spec.published` naming its version and digest; a harness failure is refused
/// `harness_unavailable` and recorded as `web_page_spec.publish_failed` after the transaction
/// rolls back. The document is never made public here: the harness serves the site, not the
/// conveyor (D3, D82).
///
/// This seam accepts legacy `site.page_spec/1` page specs only. A `site.page_spec/2` content
/// spec is refused with [`CONTENT_SPEC_DELIVERY_LANE`] naming the content delivery lane
/// (`content.page_render` → `content.page_commit` → `content.page_open_pr`), which is where
/// `/2` documents are delivered.
#[crate::action(
    name = "site.publish_page",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SitePublishIn,
) -> Result<SitePublishOut, ActionError> {
    let action = "site.publish_page";
    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such page spec"))?;
    if document.status != "active" {
        return Err(ActionError::new(
            409,
            "page_spec_not_active",
            format!(
                "site.publish_page: page spec {} has status {:?}, not active",
                document.id, document.status
            ),
        ));
    }
    let raw_spec = document.meta.get(PAGE_SPEC_KEY).cloned().ok_or_else(|| {
        invalid(
            "document_id",
            "not_a_page_spec",
            "the document carries no meta.page_spec; compose it as a page spec first",
        )
    })?;
    // A `site.page_spec/2` content spec is delivered through the content lane, never through
    // this legacy seam: refuse it before the v1 serde parse so the caller gets an actionable
    // pointer instead of a schema mismatch. An unmarked content spec (channel/blocks, no
    // schema) is the same shape the `/2` hook normalises, so treat it the same way.
    let stored_schema = raw_spec.get("schema").and_then(Value::as_str);
    let is_content_spec = stored_schema == Some(PAGE_SPEC_SCHEMA_V2)
        || (stored_schema.is_none()
            && (raw_spec.get("channel").is_some() || raw_spec.get("blocks").is_some()));
    if is_content_spec {
        let channel = raw_spec
            .get("channel")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        return Err(invalid(
            "document_id",
            CONTENT_SPEC_DELIVERY_LANE,
            format!(
                "site.publish_page publishes legacy {PAGE_SPEC_SCHEMA} page specs only; this document \
                 is a {PAGE_SPEC_SCHEMA_V2} content spec (channel {channel:?}). Deliver it through the \
                 content lane: render it with `content.page_render`, commit it with \
                 `content.page_commit`, and open one pull request with `content.page_open_pr`"
            ),
        ));
    }
    let spec: PageSpec = serde_json::from_value(raw_spec).map_err(|error| {
        invalid(
            "document_id",
            "not_a_page_spec",
            format!("the stored page spec is not readable: {error}"),
        )
    })?;
    if spec.schema != PAGE_SPEC_SCHEMA {
        return Err(invalid(
            "document_id",
            "not_a_page_spec",
            format!(
                "the stored page spec schema is {:?}, expected {PAGE_SPEC_SCHEMA}; {PAGE_SPEC_SCHEMA_V2} \
                 content specs are delivered through content.page_render and content.page_open_pr",
                spec.schema
            ),
        ));
    }
    let tenant = store::actions::tenant_get(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "site.publish_page: read tenant settings");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let settings = parse_settings(&tenant.settings)?;
    if spec.tenant != tenant.slug {
        return Err(invalid(
            "document_id",
            "tenant_mismatch",
            "the page spec belongs to another tenant",
        ));
    }
    let domain = normalise_domain(&spec.domain);
    let matching: Vec<&SiteConfigEntry> = settings
        .sites
        .iter()
        .filter(|entry| {
            !domain.is_empty()
                && normalise_domain(entry.domain.as_deref().unwrap_or_default()) == domain
        })
        .collect();
    if matching.len() != 1 {
        return Err(ActionError::new(
            409,
            "domain_not_mapped",
            format!(
                "site.publish_page: domain {domain:?} maps to {} product application(s), not exactly \
                 one; configure the tenant site_inventory mapping",
                matching.len()
            ),
        ));
    }
    let application = matching[0].application.trim().to_owned();
    let target = format!("page_spec/{}", document.id);
    let approved = store::approval::approved_target_state_tx(
        &mut *tx,
        ctx.tenant,
        PUBLISH_GATE,
        &target,
        document.updated_at,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "site.publish_page: read the review gate");
        ActionError::internal()
    })?;
    let Some(approved) = approved else {
        return Err(ActionError::new(
            409,
            "page_spec_not_reviewed",
            format!(
                "site.publish_page: page spec {} has no current approved `site.publish_page` review for \
                 `{target}`; request and decide one after the latest version",
                document.id
            ),
        ));
    };
    let self_approved = approved.approving_approvers.iter().any(|approver| {
        Some(*approver) == document.created_by
            || Some(*approver) == document.updated_by
            || approved.requested_by == Some(*approver)
    });
    if self_approved {
        return Err(ActionError::new(
            409,
            "page_spec_self_approved",
            format!(
                "site.publish_page: page spec {} was approved by its author or requester; a distinct \
                 reviewer must decide the review",
                document.id
            ),
        ));
    }
    let document_version = document.version.get();
    let bundle = json!({
        "schema": BUNDLE_SCHEMA,
        "document_id": document.id.to_string(),
        "document_version": document_version,
        "content_hash": document.content_hash.clone(),
        "tenant": spec.tenant.clone(),
        "domain": domain.clone(),
        "application": application.clone(),
        "locale": spec.locale.clone(),
        "brief": spec.brief.clone(),
        "sections": spec.sections.clone(),
        "assets": spec.assets.clone(),
    });
    let bundle_sha256 = conveyor_domain::compare::content_hash(&bundle);
    let harness_url = settings
        .harness_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            std::env::var(HARNESS_ENV)
                .ok()
                .map(|url| url.trim().to_owned())
                .filter(|url| !url.is_empty())
        })
        .filter(|url| url.starts_with("http://") || url.starts_with("https://"));
    let Some(harness_url) = harness_url else {
        return Err(harness_failure(
            document.id,
            document_version,
            &bundle_sha256,
            &domain,
            &application,
            format!(
                "no harness URL is configured for tenant {} (tenant.settings.site_inventory.\
                 harness_url or {HARNESS_ENV})",
                tenant.slug
            ),
        ));
    };
    let client = reqwest::Client::builder()
        .timeout(HARNESS_TIMEOUT)
        .build()
        .map_err(|error| {
            tracing::error!(%error, action, "site.publish_page: build the harness client");
            ActionError::internal()
        })?;
    let response = match client.post(&harness_url).json(&bundle).send().await {
        Ok(response) => response,
        Err(error) => {
            return Err(harness_failure(
                document.id,
                document_version,
                &bundle_sha256,
                &domain,
                &application,
                format!("the shared harness did not answer: {error}"),
            ));
        }
    };
    let harness_status = response.status().as_u16();
    let body = response.bytes().await.unwrap_or_default();
    if !(200..300).contains(&harness_status) {
        let excerpt: String = String::from_utf8_lossy(&body).chars().take(300).collect();
        return Err(harness_failure(
            document.id,
            document_version,
            &bundle_sha256,
            &domain,
            &application,
            format!("the shared harness answered {harness_status}: {excerpt}"),
        ));
    }
    let harness_receipt = if body.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body).unwrap_or_else(|_| {
            Value::String(String::from_utf8_lossy(&body).chars().take(500).collect())
        })
    };
    let event = store::NewEvent {
        topic: format!("web_page_spec:{}", document.id),
        event_type: PAGE_SPEC_PUBLISHED.to_owned(),
        aggregate_type: "web_page_spec".to_owned(),
        aggregate_id: document.id,
        payload: json!({
            "document_id": document.id.to_string(),
            "document_version": document_version,
            "bundle_sha256": bundle_sha256.clone(),
            "domain": domain.clone(),
            "application": application.clone(),
            "locale": spec.locale.clone(),
            "approval_id": approved.id.to_string(),
            "harness_status": harness_status,
            "harness_receipt": harness_receipt.clone(),
        }),
        correlation_id: None,
        causation_id: None,
    };
    let event_row = store::outbox::append_occurrence(&mut *tx, ctx.tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "site.publish_page: append published event");
            ActionError::internal()
        })?;
    Ok(SitePublishOut {
        document_id: document.id.to_string(),
        document_version,
        bundle_sha256,
        domain,
        application,
        locale: spec.locale,
        approval_id: approved.id.to_string(),
        harness_status,
        harness_receipt,
        event_id: event_row.id.to_string(),
    })
}
