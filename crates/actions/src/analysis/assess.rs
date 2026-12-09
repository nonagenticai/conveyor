//! `analyse.assess` — rubric dispatch over a stored document (#1725 P8/S11).
//!
//! One action, five rubrics: the caller names a stored document and the rubric to run, and the
//! handler decodes the bytes once and hands them to the matching [`conveyor_analysis`] entry
//! point. Like `analyse.site`, this is a read: no row is created, no event is emitted, and the
//! only clock read is the instant the site rubric treats as "now" (the content-staleness check).
//!
//! The rubric inputs a caller may supply — brand facts, claims — travel in the request rather
//! than in the document: they are assertions about the page, not part of its bytes.

use chrono::Utc;
use conveyor_analysis::app::PageEvidence;
use conveyor_analysis::brand::BrandFacts;
use conveyor_analysis::model::{Document, Report};
use conveyor_analysis::report::ClaimRef;
use conveyor_analysis::site::AnalyseOptions;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::fetch_bytes;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The action's name, used in error bodies so a refusal names the action that refused.
const ACTION: &str = "analyse.assess";

/// Which of the analysis crate's rubrics to run over the stored document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Rubric {
    /// The deterministic SEO scan (`conveyor_analysis::site`).
    Site,
    /// The content-quality scan (`conveyor_analysis::content`).
    Content,
    /// The brand-facts comparison (`conveyor_analysis::brand`).
    Brand,
    /// The app critique (`conveyor_analysis::app`).
    App,
    /// The claim/reference check (`conveyor_analysis::report`).
    Report,
}

/// What the caller asks for: one document, the rubric, and that rubric's extra inputs.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssessIn {
    /// The document whose bytes are the page to analyse. It must be an active document with
    /// stored bytes — a report or a tombstone has none, and both are a `404`.
    pub document_id: Uuid,
    /// The URL the page was captured from, as the caller knows it.
    ///
    /// Empty is allowed and means "unknown": the checks that read URL structure then stand down
    /// rather than invent findings from an empty string.
    #[serde(default)]
    pub url: String,
    /// The rubric to run.
    pub rubric: Rubric,
    /// The brand facts to check against, for [`Rubric::Brand`]. Absent means "nothing declared",
    /// so every brand dimension stands down instead of being reported as missing.
    #[serde(default)]
    pub brand: Option<BrandFacts>,
    /// The claims to check against the page, for [`Rubric::Report`].
    #[serde(default)]
    pub claims: Vec<ClaimRef>,
}

/// Analyse a stored page with the named rubric.
///
/// A read, not a write: no row is created, no event is emitted, and the report is a pure function
/// of the document's bytes, the rubric inputs and the instant the analysis ran. The site rubric
/// is the only one that consults the clock, and it does so through `AnalyseOptions`.
#[crate::action(
    name = "analyse.assess",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_assess(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AssessIn,
) -> Result<HandlerOutput<Report>, ActionError> {
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, input.document_id, ACTION).await?;
    Ok(HandlerOutput::ok(assess_bytes(&loaded.bytes, &input)))
}

/// The adapter's whole job, as a function: bytes in, report out, rubric chosen by the caller.
///
/// Decoding is lossy on purpose, exactly as `analyse.site` does it: a page with one stray
/// non-UTF-8 byte is a page to analyse, not a `500`.
///
/// The app rubric is given empty HTTP evidence — no response headers, status, redirect chain or
/// transport facts. The checks that read origin facts (the security-header, caching/compression
/// and redirect checks) therefore stand down; only the document-derived checks run, so their
/// absence is "not measured", never a pass.
fn assess_bytes(bytes: &[u8], input: &AssessIn) -> Report {
    let html = String::from_utf8_lossy(bytes);
    let document = Document::new(input.url.clone(), html.into_owned());
    match input.rubric {
        Rubric::Site => {
            conveyor_analysis::site::analyse(&document, &AnalyseOptions::at(Utc::now()))
        }
        Rubric::Content => conveyor_analysis::content::analyse(&document),
        Rubric::Brand => {
            let facts = input.brand.clone().unwrap_or_default();
            conveyor_analysis::brand::analyse(&document, &facts)
        }
        Rubric::App => {
            conveyor_analysis::app::analyse(&PageEvidence::new(document, Default::default()))
        }
        Rubric::Report => conveyor_analysis::report::analyse(&document, &input.claims),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(rubric: Rubric) -> AssessIn {
        AssessIn {
            document_id: Uuid::nil(),
            url: "https://example.test/".to_owned(),
            rubric,
            brand: None,
            claims: Vec::new(),
        }
    }

    #[test]
    fn the_site_rubric_runs_the_site_scan() {
        let report = assess_bytes(
            b"<title>Emergency plumber in Leeds today</title><h1>Emergency plumber in Leeds</h1>",
            &input(Rubric::Site),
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
    fn the_content_rubric_runs_the_content_scan() {
        let report = assess_bytes(
            b"<html><head><title>A guide to emergency plumbing in Leeds</title></head>\
              <body><h1>A guide to emergency plumbing</h1>\
              <p>An emergency plumber in Leeds answers burst pipes day and night, with clear \
              pricing and a first-visit fix where the fault allows.</p></body></html>",
            &input(Rubric::Content),
        );
        assert_eq!(report.url, "https://example.test/");
        assert!(report.scorecard.overall_score.is_finite());
    }

    #[test]
    fn the_report_rubric_checks_each_claim_against_the_page() {
        let mut supported_input = input(Rubric::Report);
        supported_input.claims = vec![ClaimRef {
            claim: "The plumber works in Leeds".to_owned(),
            reference: "Emergency plumber in Leeds".to_owned(),
        }];
        let supported = assess_bytes(b"<h1>Emergency plumber in Leeds</h1>", &supported_input);
        assert!(
            !supported
                .findings
                .iter()
                .any(|f| f.check_id() == "report-claim-unverified")
        );

        let mut unsupported_input = input(Rubric::Report);
        unsupported_input.claims = vec![ClaimRef {
            claim: "The plumber works in Leeds".to_owned(),
            reference: "a sentence the page never says".to_owned(),
        }];
        let unsupported = assess_bytes(b"<h1>Emergency plumber in Leeds</h1>", &unsupported_input);
        assert!(
            unsupported
                .findings
                .iter()
                .any(|f| f.check_id() == "report-claim-unverified")
        );
    }

    #[test]
    fn the_input_schema_is_closed() {
        let schema = serde_json::to_value(schemars::schema_for!(AssessIn))
            .expect("the input schema serialises");
        assert_eq!(
            schema.get("additionalProperties"),
            Some(&serde_json::Value::Bool(false)),
            "deny_unknown_fields must close the schema"
        );
        let required = schema["required"]
            .as_array()
            .expect("the schema names its required fields");
        assert!(required.contains(&serde_json::Value::String("document_id".to_owned())));
        assert!(required.contains(&serde_json::Value::String("rubric".to_owned())));
    }
}
