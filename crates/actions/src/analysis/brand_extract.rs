#![forbid(unsafe_code)]
//! `analyse.brand_extract` — brand facts extracted from a URL with provenance.
//!
//! The page is read through the tenant's webscraper destination (the same transport
//! `analyse.site` and `analyse.assess` use). The action stores two tenant documents through the
//! one upload path: the fetched source page (`text/html`) and the brand-facts record
//! (`application/json`) carrying the deterministic extraction, the observed facts and the
//! provenance. An unreachable or non-HTML URL is a typed refusal that writes nothing.

use chrono::{DateTime, Utc};
use conveyor_analysis::brand::{
    BrandExtraction, BrandFacts, extract, facts_from_html, page_facts_from_html,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::integrations::research::{scrape_page, webscraper_base};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The action's name, used in error bodies so a refusal names the action that refused.
const ACTION: &str = "analyse.brand_extract";

/// The shared fetch failure classes: both brand actions surface the same typed error for one
/// failing page read.
pub(crate) const URL_INVALID: &str = "page-url-invalid";
pub(crate) const URL_UNREACHABLE: &str = "page-unreachable";
pub(crate) const URL_NOT_HTML: &str = "page-not-html";

/// What the caller asks for: the page URL to extract the brand from.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BrandExtractIn {
    /// The http(s) URL of the page to read.
    pub url: String,
}

/// Where the facts were read from.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Provenance {
    /// The URL the caller asked for.
    pub requested_url: String,
    /// The URL the response finally came from (after redirects).
    pub final_url: String,
    /// When the page was fetched.
    pub fetched_at: DateTime<Utc>,
    /// The sha256 of the stored source bytes, lowercase hex.
    pub content_sha256: String,
    /// The stored source document holding the fetched HTML.
    pub source_document_id: String,
}

/// The brand facts extracted from a URL, with provenance.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandExtractOut {
    /// The extracted brand name.
    pub name: String,
    /// The domain the page is served from.
    pub domain: String,
    /// The logo URL the page names.
    pub logo_url: String,
    /// The primary colour (the declared theme colour or the first observed colour).
    pub primary_color: String,
    /// The secondary colour (a darkened primary).
    pub secondary_color: String,
    /// The brand facts observed on the page: palette, typography and declared voice.
    pub facts: BrandFacts,
    /// Where the facts were read from.
    pub provenance: Provenance,
    /// The stored brand-facts document (`application/json`).
    pub document_id: String,
}

/// What one successful extraction stored.
pub(crate) struct StoredBrand {
    pub extraction: BrandExtraction,
    pub facts: BrandFacts,
    pub provenance: Provenance,
    pub brand_document_id: String,
    pub html: String,
}

/// Read one page from `url` through the tenant's webscraper destination.
async fn fetch_page(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    url: &str,
    action: &str,
) -> Result<(String, String, DateTime<Utc>), ActionError> {
    let trimmed = url.trim();
    let parsed = url::Url::parse(trimmed).ok().filter(|parsed| {
        matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some()
    });
    if parsed.is_none() {
        return Err(ActionError::new(
            422,
            URL_INVALID,
            format!("{action}: {trimmed:?} is not an http(s) URL"),
        ));
    }
    let base = webscraper_base(&mut *conn, ctx.tenant)
        .await
        .ok_or_else(|| {
            ActionError::new(
                503,
                "action-service-unconfigured",
                format!("{action}: no webscraper destination is configured for {trimmed}"),
            )
        })?;
    let request = json!({"url": trimmed});
    let page = scrape_page(&base, &request, action)
        .await
        .map_err(|error| {
            ActionError::new(
                502,
                URL_UNREACHABLE,
                format!(
                    "{action}: the page at {trimmed} could not be fetched ({}, {})",
                    error.code, error.detail
                ),
            )
        })?;
    if !is_html(&page.html) {
        return Err(ActionError::new(
            422,
            URL_NOT_HTML,
            format!("{action}: the response from {trimmed} is not HTML"),
        ));
    }
    let final_url = if page.final_url.trim().is_empty() {
        trimmed.to_owned()
    } else {
        page.final_url
    };
    Ok((page.html, final_url, Utc::now()))
}

/// Whether a response body carries HTML markup rather than empty or plain text.
fn is_html(body: &str) -> bool {
    let trimmed = body.trim();
    !trimmed.is_empty() && trimmed.contains('<') && trimmed.contains('>')
}

/// Fetch the page at `url`, extract the brand facts and store both the source page and the
/// brand-facts record. Shared by `analyse.brand_extract` and `analyse.icp` so both consume the
/// same page read, provenance and fetch refusal.
pub(crate) async fn extract_and_store(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    url: &str,
) -> Result<StoredBrand, ActionError> {
    let (html, final_url, fetched_at) = fetch_page(&mut *tx, ctx, url, action).await?;
    let content_sha256 = crate::spec::sha256_hex(html.as_bytes());
    let requested_url = url.trim().to_owned();
    let call = ctx.call();
    let source_title = format!("Source page — {requested_url}");
    let (source, _version) = create_from_bytes(
        &mut *tx,
        &call,
        NewBytesDocument {
            action,
            title: &source_title,
            content_type: "text/html",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(json!({
                "requested_url": &requested_url,
                "final_url": &final_url,
                "fetched_at": fetched_at,
                "content_sha256": &content_sha256,
                "source": action,
            })),
        },
        html.as_bytes().to_vec(),
    )
    .await?;

    let (page_facts, site_facts) = page_facts_from_html(&html, &final_url);
    let extraction = extract(&[page_facts], Some(&site_facts));
    let facts = facts_from_html(&html);
    let provenance = Provenance {
        requested_url,
        final_url,
        fetched_at,
        content_sha256,
        source_document_id: source.id.clone(),
    };
    let body = json!({
        "name": &extraction.name,
        "domain": &extraction.domain,
        "logo_url": &extraction.logo_url,
        "primary_color": &extraction.primary_color,
        "secondary_color": &extraction.secondary_color,
        "facts": &facts,
        "provenance": &provenance,
    });
    let bytes = serde_json::to_vec_pretty(&body).map_err(|error| {
        tracing::error!(%error, "analyse.brand_extract: the brand facts do not serialise");
        ActionError::internal()
    })?;
    let brand_title = format!("Brand facts — {}", provenance.requested_url);
    let (brand, _version) = create_from_bytes(
        &mut *tx,
        &call,
        NewBytesDocument {
            action,
            title: &brand_title,
            content_type: "application/json",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(json!({
                "requested_url": &provenance.requested_url,
                "final_url": &provenance.final_url,
                "fetched_at": provenance.fetched_at,
                "content_sha256": &provenance.content_sha256,
                "source_document_id": &provenance.source_document_id,
                "kind": "brand-facts",
            })),
        },
        bytes,
    )
    .await?;
    Ok(StoredBrand {
        extraction,
        facts,
        provenance,
        brand_document_id: brand.id,
        html,
    })
}

/// Extract the brand facts from a URL, storing the source page and the brand-facts record.
#[crate::action(
    name = "analyse.brand_extract",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_brand_extract(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BrandExtractIn,
) -> Result<HandlerOutput<BrandExtractOut>, ActionError> {
    let stored = extract_and_store(&mut *tx, &ctx, ACTION, &input.url).await?;
    Ok(HandlerOutput::ok(BrandExtractOut {
        name: stored.extraction.name,
        domain: stored.extraction.domain,
        logo_url: stored.extraction.logo_url,
        primary_color: stored.extraction.primary_color,
        secondary_color: stored.extraction.secondary_color,
        facts: stored.facts,
        provenance: stored.provenance,
        document_id: stored.brand_document_id,
    }))
}
