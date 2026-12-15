//! `analyse.app` — the §10.5 destination coverage report over supplied routes and stored pages.
//!
//! The route table and the pages are the caller's evidence: the action does not probe the
//! application. It loads the named documents through the existing document path, decodes them
//! lossily and hands both inputs to the pure library. A read: no row is written, no event is
//! emitted, and a replay of the same evidence returns the same report.

use conveyor_analysis::app::{PageEvidence, RouteEvidence, analyse, coverage, scorecard};
use conveyor_analysis::model::{Category, Document, Finding, Report, Severity};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::analysis::{apply_review_lens, ensure_supported_variant, validate_competitor_urls};
use crate::documents::actions::fetch_bytes;
use crate::integrations::research::{scrape_html, webscraper_base};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The action's name, used in error bodies so a refusal names the action that refused.
const ACTION: &str = "analyse.app";

/// What the caller asks for: the application's route table and the captured pages.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseAppIn {
    /// Stored pages to read. Empty means the route table alone is measured; a document with no
    /// stored bytes is a `404`.
    #[serde(default)]
    pub document_ids: Vec<Uuid>,
    /// The route table the caller observed in the application.
    #[serde(default)]
    pub routes: Vec<RouteEvidence>,
    /// Competitor page URLs from the app brief, each captured and assessed separately.
    #[serde(default)]
    pub competitor_urls: Vec<String>,
    /// The app brief's review lens, recorded on the report and every finding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_lens: Option<String>,
    /// The capture/inspection variant. Only the API-only path is supported; the deferred external
    /// app-inspection service is refused by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inspection_variant: Option<String>,
    /// The app the capture belongs to, when the brief names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_identifier: Option<String>,
}

/// Measure the §10.5 destinations against the supplied route table and pages.
#[crate::action(
    name = "analyse.app",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_app(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyseAppIn,
) -> Result<HandlerOutput<Report>, ActionError> {
    ensure_supported_variant(input.inspection_variant.as_deref())?;
    let competitor_urls = validate_competitor_urls(&input.competitor_urls)?;
    let mut documents = Vec::with_capacity(input.document_ids.len());
    for id in input.document_ids {
        let loaded = fetch_bytes(&mut *tx, ctx.tenant, id, ACTION).await?;
        documents.push(document_from(&loaded.bytes));
    }
    let mut report = coverage(&input.routes, &documents);
    if let Some(identifier) = input
        .app_identifier
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        && report.url.is_empty()
    {
        report.url = identifier.to_owned();
    }
    if !competitor_urls.is_empty() {
        let base = webscraper_base(&mut *tx, ctx.tenant)
            .await
            .ok_or_else(|| ActionError::unconfigured("webscraper"))?;
        let mut findings = Vec::new();
        for url in &competitor_urls {
            let html = scrape_html(&base, &json!({"url": url}), ACTION).await?;
            let assessed = analyse(&PageEvidence::new(
                Document::new(url.clone(), html),
                Default::default(),
            ));
            let host = url::Url::parse(url)
                .ok()
                .and_then(|parsed| parsed.host_str().map(str::to_owned))
                .unwrap_or_else(|| url.clone());
            findings.push(Finding {
                check_id: Some("app-competitor-capture".to_owned()),
                category: Category::Ux,
                severity: Severity::Info,
                title: format!("Competitor capture {host}"),
                description: format!(
                    "Captured competitor page {url} for the app review's assessment."
                ),
                url: url.clone(),
                evidence: Some(format!("competitor: {url}")),
                source_tool: Some("app_review".to_owned()),
                scanner_count: 1,
                ..Finding::default()
            });
            findings.push(Finding {
                check_id: Some("app-competitor-assessment".to_owned()),
                category: Category::Ux,
                severity: Severity::Info,
                title: format!("Competitor assessment {host}"),
                description: format!(
                    "Assessed competitor page {url}: score {:.1} ({}).",
                    assessed.scorecard.overall_score,
                    assessed.scorecard.grade.as_str()
                ),
                url: url.clone(),
                evidence: Some(format!(
                    "competitor: {url}; score: {:.1}; findings: {}",
                    assessed.scorecard.overall_score,
                    assessed.findings.len()
                )),
                source_tool: Some("app_review".to_owned()),
                scanner_count: 1,
                ..Finding::default()
            });
        }
        report.findings.extend(findings);
        let updated = scorecard(&report.findings);
        report.scorecard = updated;
    }
    apply_review_lens(&mut report, input.review_lens.as_deref());
    Ok(HandlerOutput::ok(report))
}

/// The adapter's decode: lossy on purpose, so a stray non-UTF-8 byte does not refuse the real web.
fn document_from(bytes: &[u8]) -> Document {
    Document::new(String::new(), String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use conveyor_analysis::app::DESTINATIONS;

    #[test]
    fn a_non_utf8_page_is_analysed_not_refused() {
        let document = document_from(b"<h1>Plumber in \xff Leeds</h1>");
        assert!(document.url.is_empty());
        assert!(document.html.contains("Plumber in"));
    }

    #[test]
    fn the_same_evidence_twice_is_the_same_report() {
        let routes: Vec<RouteEvidence> = DESTINATIONS
            .iter()
            .map(|(_, path)| RouteEvidence {
                path: (*path).to_owned(),
                served: true,
            })
            .collect();
        let page = document_from(b"<a href=\"/tools\">tools</a>");
        let first = coverage(&routes, std::slice::from_ref(&page));
        let second = coverage(&routes, &[page]);
        assert_eq!(
            serde_json::to_string(&first).expect("serialisable"),
            serde_json::to_string(&second).expect("serialisable")
        );
    }

    #[test]
    fn competitor_urls_validate_or_refuse_typed() {
        assert!(
            validate_competitor_urls(&[])
                .expect("empty list")
                .is_empty()
        );
        assert_eq!(
            validate_competitor_urls(&["https://competitor.test/".to_owned()])
                .expect("valid url")
                .len(),
            1
        );
        let refused = validate_competitor_urls(&["not a url".to_owned()])
            .expect_err("a malformed competitor URL is refused");
        assert_eq!(refused.status, 422, "{refused:?}");
        assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
    }

    #[test]
    fn the_deferred_variant_is_refused_with_dr02() {
        assert!(ensure_supported_variant(None).is_ok());
        assert!(ensure_supported_variant(Some("api_only")).is_ok());
        let refused =
            ensure_supported_variant(Some("app_inspection_service")).expect_err("deferred");
        assert_eq!(refused.status, 422, "{refused:?}");
        assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
        assert_eq!(refused.errors[0].code, "app_inspection_deferred");
        assert!(refused.errors[0].detail.contains("DR-02"));
        assert!(refused.errors[0].detail.contains("API-only"));
    }
}
