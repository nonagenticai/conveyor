//! `analyse.report` — each claim in a report checked against the page it cites, and the report
//! synthesized from supplied evidence: merged gather/score/vision reports, typed snippets, the
//! extracted frames and OCR text an audit video names, and a renderable HTML/Markdown body.
//!
//! The claim table is the caller's; the page is loaded through the existing document path and
//! decoded lossily. A read: no row is written, no event is emitted, and a fully referenced claim
//! table produces a clean report. Every evidence input is optional: absent inputs leave the
//! output exactly the `{url, findings, scorecard}` report of before.

use conveyor_analysis::model::{Document, Finding, Report, Scorecard};
use conveyor_analysis::report::{
    ClaimRef, FrameRef, OcrEntry, ReportEvidence, analyse as analyse_claims,
    merge as merge_reports, render_html_with, render_markdown_with,
};
use conveyor_analysis::snippet::{Snippet, derive as derive_snippets};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::fetch_bytes;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};

/// The action's name, used in error bodies so a refusal names the action that refused.
const ACTION: &str = "analyse.report";

/// What the caller asks for: the page and the claims it makes, plus the optional evidence the
/// report merges or names.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseReportIn {
    /// The stored page the claims cite. A document with no stored bytes is a `404`.
    pub document_id: Uuid,
    /// One row per claim; a reference that does not occur in the page is a failure.
    #[serde(default)]
    pub claims: Vec<ClaimRef>,
    /// Whole reports to merge — the gather, score or vision outputs. Each element is a `Report`
    /// object or an array of them (a template can pass a step's array output whole). Their
    /// findings join this report and the scorecard is recomputed over the combined set, one
    /// bucket per present category.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reports: Vec<Value>,
    /// Additional findings to include, e.g. the rows of an assessment.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub findings: Vec<Finding>,
    /// Frames extracted from an audited video: each element is a frame name string or a
    /// `{ "name": "frame-1.png", "offset_s": 0.0 }` object (arrays are flattened).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frames: Vec<Value>,
    /// OCR text read from an audited video: each element is a text string or an
    /// `{ "frame"/"input": "frame.png", "at_s": 0.0, "text": "..." }` object (arrays are
    /// flattened).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ocr: Vec<Value>,
    /// Derive the typed snippet pack from the report, each snippet citing its assessment row.
    #[serde(default)]
    pub snippets: bool,
    /// Render the report as standalone HTML suitable for `media.render_html`.
    #[serde(default)]
    pub html: bool,
}

/// The report and its optional evidence views.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseReportOut {
    /// The URL the report is about.
    pub url: String,
    /// The report's findings.
    pub findings: Vec<Finding>,
    /// The report's scorecard: one bucket per present category.
    pub scorecard: Scorecard,
    /// The typed snippet pack, when `snippets` was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snippets: Option<Vec<Snippet>>,
    /// The report rendered as standalone HTML, when `html` was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// The report rendered as Markdown, when the report names merged or extra evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markdown: Option<String>,
    /// The extracted frames the report names, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frames: Option<Vec<FrameRef>>,
    /// The OCR text the report names, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ocr: Option<Vec<OcrEntry>>,
}

/// Check every claim against the page's visible text and synthesize the merged report.
#[crate::action(
    name = "analyse.report",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_report(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyseReportIn,
) -> Result<HandlerOutput<AnalyseReportOut>, ActionError> {
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, input.document_id, ACTION).await?;
    let reports = parse_reports(&input.reports)?;
    let frames = parse_frames(&input.frames)?;
    let ocr = parse_ocr(&input.ocr)?;
    let base = analyse_claims(&document_from(&loaded.bytes), &input.claims);
    let merged = if reports.is_empty() && input.findings.is_empty() {
        base
    } else {
        merge_reports(base, &reports, &input.findings)
    };
    let snippets = input.snippets.then(|| derive_snippets(&merged));
    let frames_out = (!frames.is_empty()).then_some(frames);
    let ocr_out = (!ocr.is_empty()).then_some(ocr);
    let extras_requested = !input.reports.is_empty()
        || !input.findings.is_empty()
        || frames_out.is_some()
        || ocr_out.is_some()
        || input.snippets
        || input.html;
    let summary = report_summary(&merged);
    let markdown = extras_requested.then(|| {
        let evidence = ReportEvidence {
            frames: frames_out.as_deref().unwrap_or(&[]),
            ocr: ocr_out.as_deref().unwrap_or(&[]),
            snippets: snippets.as_deref().unwrap_or(&[]),
        };
        render_markdown_with(&merged.url, &merged.findings, &summary, &evidence)
    });
    let html = input.html.then(|| {
        let evidence = ReportEvidence {
            frames: frames_out.as_deref().unwrap_or(&[]),
            ocr: ocr_out.as_deref().unwrap_or(&[]),
            snippets: snippets.as_deref().unwrap_or(&[]),
        };
        render_html_with(&merged.url, &merged.findings, &summary, &evidence)
    });
    let Report {
        url,
        findings,
        scorecard,
        ..
    } = merged;
    Ok(HandlerOutput::ok(AnalyseReportOut {
        url,
        findings,
        scorecard,
        snippets,
        html,
        markdown,
        frames: frames_out,
        ocr: ocr_out,
    }))
}

/// A deterministic one-line summary for the rendered body.
fn report_summary(report: &Report) -> String {
    if report.findings.is_empty() {
        return "No findings.".to_owned();
    }
    let mut categories: Vec<&str> = report
        .findings
        .iter()
        .map(|finding| finding.category.as_str())
        .collect();
    categories.sort_unstable();
    categories.dedup();
    format!(
        "{} findings across {} categories.",
        report.findings.len(),
        categories.len()
    )
}

/// Parse the supplied report values: each is a `Report` object or an array of them.
fn parse_reports(values: &[Value]) -> Result<Vec<Report>, ActionError> {
    let mut reports = Vec::new();
    for value in values {
        match value {
            Value::Array(items) => reports.extend(parse_reports(items)?),
            Value::Object(_) => {
                let report: Report = serde_json::from_value(value.clone()).map_err(|error| {
                    invalid_field(
                        "reports",
                        format!("each report must be a Report object: {error}"),
                    )
                })?;
                reports.push(report);
            }
            _ => {
                return Err(invalid_field(
                    "reports",
                    "each element must be a Report object or an array of them".to_owned(),
                ));
            }
        }
    }
    Ok(reports)
}

/// Parse the supplied frame values: strings or `{name, offset_s?}` objects, arrays flattened.
fn parse_frames(values: &[Value]) -> Result<Vec<FrameRef>, ActionError> {
    let mut frames = Vec::new();
    for value in values {
        match value {
            Value::Array(items) => frames.extend(parse_frames(items)?),
            Value::String(name) => frames.push(FrameRef {
                name: name.clone(),
                offset_s: None,
            }),
            Value::Object(_) => {
                let frame: FrameRef = serde_json::from_value(value.clone()).map_err(|error| {
                    invalid_field("frames", format!("each frame must name the frame: {error}"))
                })?;
                frames.push(frame);
            }
            _ => {
                return Err(invalid_field(
                    "frames",
                    "each frame must be a name or an object".to_owned(),
                ));
            }
        }
    }
    Ok(frames)
}

/// Parse the supplied OCR values: strings or `{frame|input?, at_s?, text}` objects, arrays
/// flattened.
fn parse_ocr(values: &[Value]) -> Result<Vec<OcrEntry>, ActionError> {
    let mut entries = Vec::new();
    for value in values {
        match value {
            Value::Array(items) => entries.extend(parse_ocr(items)?),
            Value::String(text) => entries.push(OcrEntry {
                frame: None,
                at_s: None,
                text: text.clone(),
            }),
            Value::Object(_) => {
                let entry: OcrEntry = serde_json::from_value(value.clone()).map_err(|error| {
                    invalid_field("ocr", format!("each OCR entry needs text: {error}"))
                })?;
                entries.push(entry);
            }
            _ => {
                return Err(invalid_field(
                    "ocr",
                    "each OCR entry must be text or an object".to_owned(),
                ));
            }
        }
    }
    Ok(entries)
}

fn invalid_field(field: &str, detail: String) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: "invalid_value".to_owned(),
        detail,
    }])
}

/// The adapter's decode: lossy on purpose, so a stray non-UTF-8 byte does not refuse the real web.
fn document_from(bytes: &[u8]) -> Document {
    Document::new(String::new(), String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_non_utf8_page_is_analysed_not_refused() {
        let document = document_from(b"<p>Plumber in \xff Leeds</p>");
        assert!(document.url.is_empty());
    }

    #[test]
    fn the_same_evidence_twice_is_the_same_report() {
        let page = document_from(b"<p>The plumber covers Leeds.</p>");
        let claims = [ClaimRef {
            claim: "the page names Leeds".to_owned(),
            reference: "plumber covers Leeds".to_owned(),
        }];
        let first = analyse_claims(&page, &claims);
        let second = analyse_claims(&page, &claims);
        assert_eq!(
            serde_json::to_string(&first).expect("serialisable"),
            serde_json::to_string(&second).expect("serialisable")
        );
        assert!(first.findings.is_empty(), "{:?}", first.findings);
    }

    #[test]
    fn nested_report_arrays_are_flattened_in_order() {
        let report = json!({
            "url": "",
            "findings": [],
            "scorecard": {"overall_score": 100.0, "grade": "A+", "buckets": {}}
        });
        let values = json!([report.clone(), [report.clone(), report]]);
        let parsed = parse_reports(values.as_array().expect("array")).expect("parses");
        assert_eq!(parsed.len(), 3);
    }

    #[test]
    fn frames_and_ocr_accept_strings_objects_and_arrays() {
        let frames = parse_frames(
            json!(["frame-1.png", [{"name": "frame-2.png", "offset_s": 1.5}]])
                .as_array()
                .expect("array"),
        )
        .expect("frames parse");
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[1].offset_s, Some(1.5));

        let ocr = parse_ocr(
            json!(["Read me", [{"input": "frame-1.png", "text": "Leeds"}]])
                .as_array()
                .expect("array"),
        )
        .expect("ocr parses");
        assert_eq!(ocr.len(), 2);
        assert_eq!(ocr[1].frame.as_deref(), Some("frame-1.png"));
    }

    #[test]
    fn an_invalid_report_element_is_a_typed_refusal() {
        let error = parse_reports(&[json!("not a report")]).expect_err("refused");
        assert_eq!(error.status, 422);
        assert_eq!(error.errors[0].field, "reports");
    }
}
