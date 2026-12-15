//! `analyse.site` — the deterministic SEO report for one stored document, optionally expanded
//! over a sitemap and named competitors through the webscraper service.
//!
//! With no new input set, the action is exactly the original read: it analyses the stored
//! document's bytes and fetches nothing. Setting `sitemap_crawl` (or naming a sitemap or
//! competitor) asks the webscraper for the target URL; with `sitemap_crawl` on, the sitemap is
//! expanded and every listed page inside the allowed hosts, the target and each named competitor
//! are fetched and assessed. The allowed host set is the target host, the sitemap host and each
//! competitor host only — every URL is checked against it before any fetch.

use std::collections::{BTreeSet, HashSet};

use chrono::Utc;
use conveyor_analysis::model::{Document, Finding, Report, Severity};
use conveyor_analysis::site::sitemap::{AllowedHosts, host_of, sitemap_pages};
use conveyor_analysis::site::{AnalyseOptions, analyse};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::fetch_bytes;
use crate::integrations::research::{scrape_html, webscraper_base};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The action's name, used in error bodies so a refusal names the action that refused.
const ACTION: &str = "analyse.site";

/// What the caller asks for: one document, and the URL its bytes were captured from.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseSiteIn {
    /// The document whose bytes are the page to analyse. It must be an active document with
    /// stored bytes — a report or a tombstone has none, and both are a `404`.
    pub document_id: Uuid,
    /// The URL the page was captured from, as the caller knows it.
    ///
    /// Empty is allowed and means "unknown": the checks that need a URL (internal links with
    /// `rel="nofollow"`, a canonical protocol mismatch, URL structure) then stand down rather
    /// than invent findings from an empty string.
    #[serde(default)]
    pub url: String,
    /// A sitemap XML URL. Expanded only when `sitemap_crawl` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sitemap: Option<String>,
    /// Expand the sitemap, the target URL and every named competitor through the webscraper.
    ///
    /// `false` (the default) keeps the original stored-document read when no other new input is
    /// set; when a sitemap or competitor is named but the crawl is off, only the target URL is
    /// fetched and no sitemap page or competitor is requested.
    #[serde(default)]
    pub sitemap_crawl: bool,
    /// Competitor page URLs, each assessed and named separately in the findings. Honoured only
    /// in crawl mode.
    #[serde(default)]
    pub competitor_urls: Vec<String>,
    /// The stated intent the analysis is produced for; recorded on the report and on every
    /// finding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
}

impl AnalyseSiteIn {
    /// Whether the caller asked for any live fetch at all. Absent new inputs keep the original
    /// stored-document-only behaviour.
    fn live_fetch_requested(&self) -> bool {
        self.sitemap_crawl || self.sitemap.is_some() || !self.competitor_urls.is_empty()
    }

    fn intent(&self) -> Option<&str> {
        self.intent
            .as_deref()
            .filter(|value| !value.trim().is_empty())
    }
}

/// Analyse a stored page.
///
/// A read, not a write: no row is created, no event is emitted, and the report is a pure function
/// of the document's bytes, the URL and the instant the analysis ran (the content-staleness check
/// measures age). Two calls on the same day return the same report.
#[crate::action(
    name = "analyse.site",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 120000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_site(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyseSiteIn,
) -> Result<HandlerOutput<Report>, ActionError> {
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, input.document_id, ACTION).await?;
    let report = if input.live_fetch_requested() {
        analyse_live(&mut *tx, &ctx, &input).await?
    } else {
        analyse_stored(&loaded.bytes, &input)
    };
    Ok(HandlerOutput::ok(report))
}

/// The original adapter: stored bytes in, report out, with the intent applied when given.
fn analyse_stored(bytes: &[u8], input: &AnalyseSiteIn) -> Report {
    let mut report = analyse_bytes(bytes, &input.url);
    let intent = input.intent();
    report.intent = intent.map(str::to_owned);
    for finding in &mut report.findings {
        if finding.url.is_empty() && !input.url.is_empty() {
            finding.url = input.url.clone();
        }
        if let Some(intent) = intent {
            finding.record_intent(intent);
        }
    }
    report
}

/// The adapter's whole job, as a function: bytes in, report out.
///
/// Decoding is lossy on purpose. A page with one stray non-UTF-8 byte is a page to analyse, not a
/// `500`: the alternative is an operation that refuses the real web, whose encodings are not
/// always what their headers claim.
fn analyse_bytes(bytes: &[u8], url: &str) -> Report {
    let html = String::from_utf8_lossy(bytes);
    analyse(
        &Document::new(url.to_owned(), html.into_owned()),
        &AnalyseOptions::at(Utc::now()),
    )
}

/// The live half: fetch the target (and, in crawl mode, the sitemap's in-scope pages and the
/// competitors) through the webscraper and merge their SEO findings into one report.
async fn analyse_live(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    input: &AnalyseSiteIn,
) -> Result<Report, ActionError> {
    let base = webscraper_base(&mut *conn, ctx.tenant)
        .await
        .ok_or_else(|| ActionError::unconfigured("webscraper"))?;
    let options = AnalyseOptions::at(Utc::now());
    let target = input.url.trim();
    let intent = input.intent();

    let mut allowed = AllowedHosts::default();
    if !target.is_empty() {
        let _ = allowed.insert_url(target);
    }
    let mut competitors: BTreeSet<String> = BTreeSet::new();
    let mut sitemap: Option<String> = None;

    if input.sitemap_crawl {
        if let Some(candidate) = input
            .sitemap
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            if allowed.insert_url(candidate).is_none() {
                return Err(crate::control::invalid(
                    "sitemap",
                    "not_a_url",
                    "the sitemap must be an http(s) URL",
                ));
            }
            sitemap = Some(candidate.to_owned());
        }
        for candidate in &input.competitor_urls {
            let candidate = candidate.trim();
            if candidate.is_empty() {
                continue;
            }
            if allowed.insert_url(candidate).is_none() {
                return Err(crate::control::invalid(
                    "competitor_urls",
                    "not_a_url",
                    format!("competitor URL {candidate:?} is not an http(s) URL"),
                ));
            }
            competitors.insert(candidate.to_owned());
        }
    }

    // The ordered list of pages to fetch. The allow-list is checked before every fetch.
    let mut pages: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let push_page = |url: &str, pages: &mut Vec<String>, seen: &mut HashSet<String>| {
        if seen.insert(url.to_owned()) {
            pages.push(url.to_owned());
        }
    };

    if input.sitemap_crawl {
        if let Some(sitemap_url) = sitemap.as_deref() {
            if !allowed.allows(sitemap_url) {
                return Err(crate::control::invalid(
                    "sitemap",
                    "out_of_scope",
                    "the sitemap host is not in the crawl's allowed hosts",
                ));
            }
            let request = json!({"url": sitemap_url});
            let html = scrape_html(&base, &request, ACTION).await?;
            for page in sitemap_pages(&html, &allowed) {
                push_page(&page, &mut pages, &mut seen);
            }
        }
        if !target.is_empty() && allowed.allows(target) {
            push_page(target, &mut pages, &mut seen);
        }
        for competitor in &competitors {
            if allowed.allows(competitor) {
                push_page(competitor, &mut pages, &mut seen);
            }
        }
    } else if !target.is_empty() {
        // Crawl off: only the target URL may be fetched — never a sitemap page or competitor.
        push_page(target, &mut pages, &mut seen);
    }

    let mut findings: Vec<Finding> = Vec::new();
    for page in pages {
        let request = json!({"url": page});
        let html = scrape_html(&base, &request, ACTION).await?;
        let page_report = analyse(&Document::new(page.clone(), html), &options);
        for mut finding in page_report.findings {
            if finding.url.is_empty() {
                finding.url = page.clone();
            }
            if let Some(intent) = intent {
                finding.record_intent(intent);
            }
            findings.push(finding);
        }
        if competitors.contains(&page) {
            let host = host_of(&page).unwrap_or_else(|| page.clone());
            let mut summary = Finding::seo(
                "seo-competitor-page",
                Severity::Info,
                format!("Competitor {host}"),
                format!(
                    "Competitor page {page} was assessed: score {:.1} ({}).",
                    page_report.scorecard.overall_score,
                    page_report.scorecard.grade.as_str()
                ),
            )
            .with_url(page.clone())
            .with_evidence(format!("competitor={host} url={page}"));
            if let Some(intent) = intent {
                summary.record_intent(intent);
            }
            findings.push(summary);
        }
    }

    let scorecard = conveyor_analysis::site::seo::scorecard(&findings);
    let mut report = Report::new(input.url.clone(), findings, scorecard);
    report.intent = intent.map(str::to_owned);
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> AnalyseSiteIn {
        AnalyseSiteIn {
            document_id: Uuid::nil(),
            url: "https://example.test/".to_owned(),
            sitemap: None,
            sitemap_crawl: false,
            competitor_urls: Vec::new(),
            intent: None,
        }
    }

    #[test]
    fn the_adapter_hands_the_bytes_and_url_to_the_library() {
        let report = analyse_bytes(
            b"<title>Emergency plumber in Leeds today</title><h1>Emergency plumber in Leeds</h1>",
            "https://example.test/",
        );
        assert_eq!(report.url, "https://example.test/");
        assert!(
            !report
                .findings
                .iter()
                .any(|f| f.check_id() == "seo-missing-h1")
        );
        assert!(report.scorecard.overall_score > 0.0);
    }

    #[test]
    fn a_non_utf8_page_is_analysed_not_refused() {
        let report = analyse_bytes(
            b"<title>Plumber in \xff Leeds today</title><h1>Plumber in Leeds</h1>",
            "",
        );
        assert!(report.url.is_empty());
    }

    #[test]
    fn the_intent_reaches_the_report_and_every_finding() {
        let mut input = input();
        input.intent = Some("emergency plumber leads".to_owned());
        let report = analyse_stored(b"<html><body><p>No title here.</p></body></html>", &input);
        assert_eq!(report.intent.as_deref(), Some("emergency plumber leads"));
        assert!(!report.findings.is_empty());
        for finding in &report.findings {
            assert!(
                finding
                    .evidence
                    .as_deref()
                    .is_some_and(|evidence| evidence.contains("emergency plumber leads")),
                "{finding:?}"
            );
        }
    }

    #[test]
    fn absent_new_inputs_request_no_live_fetch() {
        let mut input = input();
        assert!(!input.live_fetch_requested());
        input.intent = Some("leads".to_owned());
        assert!(!input.live_fetch_requested());
        input.competitor_urls = vec!["https://competitor.test/".to_owned()];
        assert!(input.live_fetch_requested());
    }

    #[test]
    fn absent_new_inputs_keep_the_original_serialized_shape() {
        let report = analyse_stored(b"<h1>Plumber in Leeds</h1>", &input());
        let value = serde_json::to_value(&report).expect("report serialises");
        assert!(value.get("intent").is_none(), "{value}");
        assert!(value.get("degraded").is_none(), "{value}");
        assert!(value.get("degraded_reason").is_none(), "{value}");
    }
}
