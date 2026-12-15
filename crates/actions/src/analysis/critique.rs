//! `analyse.compare`, `analyse.report_pdf` and `analyse.fixes_rank` — three reads over the
//! analysis results stored in the job engine (conveyor#2436).
//!
//! A **stored analysis** is a job row of the job engine whose recorded result
//! (`job.payload.result`, the document `jobs.get` reports as its output) is an analysis report:
//! `{url, findings, scorecard}`, optionally carrying a `fixes` array. The job's `kind` is the
//! analysis kind (`analyse.site`, `analyse.assess`, …): two stored results are comparable only
//! when their kinds agree.
//!
//! All three actions are reads (`effect = "read"`, `idempotent = true`): no row is written, no
//! event is emitted, and a refusal (an unknown id, an incomparable pair) leaves the store
//! untouched, so a replay returns the same result.
//!
//! - `analyse.compare` compares two stored analyses of the same kind side by side: both ids, every
//!   shared scorecard dimension with its two scores and their delta (candidate − baseline), the
//!   overall delta and the finding-set counts.
//! - `analyse.report_pdf` renders a stored report as an `application/pdf` document through the
//!   one render path (`conveyor_render::pdf_from_svgs`), one page per report section, and names
//!   the source analysis id and the PDF's sha256.
//! - `analyse.fixes_rank` ranks the fixes a stored critique records by ROI (impact ÷ cost) with a
//!   stated tie-break. A fix missing either measure, or a source for both, is reported
//!   `unmeasured` and receives no rank; an empty fix set returns an empty ranking.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use base64::Engine as _;
use conveyor_analysis::model::Finding;
use conveyor_analysis::report::{compare as compare_findings, display_category};
use conveyor_analysis::rubric::round_1dp;
use conveyor_render::{pdf_from_svgs, sha256_hex};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The action names, used in error bodies so a refusal names the action that refused.
const COMPARE: &str = "analyse.compare";
const REPORT_PDF: &str = "analyse.report_pdf";
const FIXES_RANK: &str = "analyse.fixes_rank";

/// The ordering every fixes ranking applies, returned with the ranking so it is stated rather
/// than implied.
pub const TIE_BREAK: &str =
    "roi descending, then impact descending, then cost ascending, then fix id ascending";

// ── the stored analysis: a job result that is an analysis report ─────────────────────────

/// The scorecard member of a stored report, as the report carries it.
#[derive(Clone, Debug, Default, Deserialize)]
struct StoredScorecard {
    #[serde(default)]
    overall_score: f64,
    #[serde(default)]
    grade: Option<String>,
    #[serde(default)]
    buckets: BTreeMap<String, f64>,
}

/// The stored report document: the `Report` an `analyse.*` action returns, plus the optional
/// `fixes` a stored critique records.
#[derive(Clone, Debug, Default, Deserialize)]
struct StoredReport {
    #[serde(default)]
    url: String,
    #[serde(default)]
    findings: Vec<Finding>,
    #[serde(default)]
    scorecard: StoredScorecard,
    #[serde(default)]
    fixes: Vec<Value>,
}

/// One stored analysis: the job that carries it, and its parsed report.
struct StoredAnalysis {
    id: Uuid,
    kind: String,
    report: StoredReport,
}

/// The capability result a job payload carries: a runner report nests it under `result` beside a
/// `status`; an in-process `record_result` stores it bare. A recorded action output may also be
/// wrapped in its `output` envelope, which is unwrapped here.
fn recorded_result(payload: &Value) -> Option<&Value> {
    let result = payload.get("result")?;
    let candidate = result
        .get("result")
        .filter(|inner| inner.is_object())
        .filter(|_| {
            matches!(
                result.get("status").and_then(Value::as_str),
                Some("succeeded") | Some("failed")
            )
        })
        .unwrap_or(result);
    if candidate.get("findings").is_some() || candidate.get("scorecard").is_some() {
        return Some(candidate);
    }
    candidate.get("output").filter(|inner| inner.is_object())
}

/// Read one stored analysis from the job engine inside the caller's tenant.
///
/// An id that is not a job of this tenant is the same 404 as one that never existed, and its
/// detail names the id. A job whose recorded result is not an analysis report is a typed 422
/// naming the job.
async fn load_stored_analysis(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    id: Uuid,
    action: &str,
) -> Result<StoredAnalysis, ActionError> {
    let job = store::jobs::get_tx(&mut *conn, tenant, id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %id, action, "analysis: read the stored result job");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found(&format!("analysis {id}")))?;
    let result = recorded_result(&job.payload).ok_or_else(|| {
        ActionError::new(
            422,
            "not_an_analysis_result",
            format!(
                "job {} carries no recorded result to read as an analysis",
                job.id
            ),
        )
    })?;
    let report: StoredReport = serde_json::from_value(result.clone()).map_err(|error| {
        ActionError::new(
            422,
            "not_an_analysis_result",
            format!(
                "job {} records a result that is not an analysis report: {error}",
                job.id
            ),
        )
    })?;
    Ok(StoredAnalysis {
        id: job.id,
        kind: job.kind,
        report,
    })
}

// ── analyse.compare ──────────────────────────────────────────────────────────────────────

/// `analyse.compare`'s input: the two stored analysis ids.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseCompareIn {
    /// The baseline stored analysis: the job id whose recorded result is the baseline report.
    pub before_id: Uuid,
    /// The candidate stored analysis; every delta is candidate − baseline.
    pub after_id: Uuid,
}

/// One shared scorecard dimension, its two scores and their delta.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DimensionDelta {
    /// The scorecard bucket both analyses carry.
    pub dimension: String,
    /// The baseline's score for the dimension.
    pub before_score: f64,
    /// The candidate's score for the dimension.
    pub after_score: f64,
    /// `after_score - before_score`.
    pub delta: f64,
}

/// The overall score of both analyses and its delta.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OverallDelta {
    /// The baseline's overall score.
    pub before_score: f64,
    /// The candidate's overall score.
    pub after_score: f64,
    /// `after_score - before_score`.
    pub delta: f64,
}

/// How the finding sets differ (matched by the finding's stable key, the library's own diff).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FindingsDelta {
    /// Findings only the candidate carries.
    pub new_findings: usize,
    /// Findings only the baseline carries.
    pub resolved_findings: usize,
    /// Findings both analyses carry.
    pub persistent_findings: usize,
}

/// `analyse.compare`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseCompareOut {
    /// The baseline analysis id.
    pub before_id: String,
    /// The candidate analysis id.
    pub after_id: String,
    /// The analysis kind both analyses share.
    pub kind: String,
    /// The baseline report's URL.
    pub before_url: String,
    /// The candidate report's URL.
    pub after_url: String,
    /// Every scorecard dimension both analyses carry, sorted by dimension, with both scores and
    /// their delta.
    pub dimensions: Vec<DimensionDelta>,
    /// Both overall scores and their delta.
    pub overall: OverallDelta,
    /// The finding-set counts relative to the baseline.
    pub findings: FindingsDelta,
}

/// Compare two stored analyses of the same kind side by side.
#[crate::action(
    name = "analyse.compare",
    version = 1,
    kind = "internal",
    scopes = ["jobs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_compare(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyseCompareIn,
) -> Result<HandlerOutput<AnalyseCompareOut>, ActionError> {
    let before = load_stored_analysis(&mut *tx, ctx.tenant, input.before_id, COMPARE).await?;
    let after = load_stored_analysis(&mut *tx, ctx.tenant, input.after_id, COMPARE).await?;
    if before.kind != after.kind {
        return Err(ActionError::new(
            409,
            "incomparable_analyses",
            format!(
                "analysis {} is kind {:?} and analysis {} is kind {:?}; only two analyses of the \
                 same kind can be compared",
                before.id, before.kind, after.id, after.kind
            ),
        ));
    }

    let before_buckets = &before.report.scorecard.buckets;
    let after_buckets = &after.report.scorecard.buckets;
    let dimensions: Vec<DimensionDelta> = before_buckets
        .keys()
        .filter(|dimension| after_buckets.contains_key(*dimension))
        .map(|dimension| {
            let before_score = before_buckets[dimension];
            let after_score = after_buckets[dimension];
            DimensionDelta {
                dimension: dimension.clone(),
                before_score,
                after_score,
                delta: round_1dp(after_score - before_score),
            }
        })
        .collect();

    let finding_delta = compare_findings(&before.report.findings, &after.report.findings);
    let before_score = before.report.scorecard.overall_score;
    let after_score = after.report.scorecard.overall_score;
    Ok(HandlerOutput::ok(AnalyseCompareOut {
        before_id: before.id.to_string(),
        after_id: after.id.to_string(),
        kind: before.kind.clone(),
        before_url: before.report.url.clone(),
        after_url: after.report.url.clone(),
        dimensions,
        overall: OverallDelta {
            before_score,
            after_score,
            delta: round_1dp(after_score - before_score),
        },
        findings: FindingsDelta {
            new_findings: finding_delta.new_findings.len(),
            resolved_findings: finding_delta.resolved_findings.len(),
            persistent_findings: finding_delta.persistent_findings,
        },
    }))
}

// ── analyse.report_pdf ───────────────────────────────────────────────────────────────────

/// `analyse.report_pdf`'s input: the stored analysis whose report is exported.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseReportPdfIn {
    /// The stored analysis id: the job id whose recorded result is the report to export.
    pub analysis_id: Uuid,
}

/// `analyse.report_pdf`'s output: the PDF document and its identity.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseReportPdfOut {
    /// The source analysis id the PDF was rendered from.
    pub analysis_id: String,
    /// The source analysis kind.
    pub kind: String,
    /// Always `application/pdf`.
    pub content_type: String,
    /// The page count: one page per report section.
    pub pages: usize,
    /// The PDF byte count.
    pub bytes: usize,
    /// Lowercase hex SHA-256 of the PDF bytes.
    pub sha256: String,
    /// The PDF bytes, base64-encoded.
    pub base64: String,
}

/// A4 landscape, the canvas `crates/render` already guarantees (the storyboard export's page).
const PAGE_WIDTH: f64 = 1122.52;
/// A4 landscape height at 96 dpi.
const PAGE_HEIGHT: f64 = 793.70;
/// The page margin, in canvas units.
const MARGIN: f64 = 45.0;
/// The first body-text baseline.
const BODY_TOP: f64 = 92.0;
/// The body-text line height.
const LINE_HEIGHT: f64 = 15.0;
/// How many body lines fit above the footer.
const LINES_PER_PAGE: usize = 44;

/// One report section: a title and its body lines — one PDF page.
struct ReportSection {
    title: String,
    lines: Vec<String>,
}

/// Clip one line to `cap` characters, appending `…` when it was cut.
fn clip(text: &str, cap: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= cap {
        return flat;
    }
    let mut out: String = flat.chars().take(cap.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// The report's sections in order: the summary, the scorecard, and one section per findings
/// category; a report with no findings carries one findings section saying so.
fn report_sections(analysis: &StoredAnalysis) -> Vec<ReportSection> {
    let report = &analysis.report;
    let grade = report.scorecard.grade.as_deref().unwrap_or("ungraded");
    let summary = ReportSection {
        title: "Summary".to_owned(),
        lines: vec![
            format!("Analysis: {} ({})", analysis.id, analysis.kind),
            format!("URL: {}", clip(&report.url, 110)),
            format!(
                "Overall score: {:.1}/100 ({grade})",
                report.scorecard.overall_score
            ),
            format!("Findings: {}", report.findings.len()),
        ],
    };

    let score_lines: Vec<String> = report
        .scorecard
        .buckets
        .iter()
        .map(|(bucket, score)| format!("{}: {score:.1}", display_category(bucket)))
        .collect();
    let scores = ReportSection {
        title: "Category Scores".to_owned(),
        lines: if score_lines.is_empty() {
            vec!["No category scores recorded.".to_owned()]
        } else {
            score_lines
        },
    };

    let mut by_category: BTreeMap<String, Vec<&Finding>> = BTreeMap::new();
    for finding in &report.findings {
        by_category
            .entry(finding.category.as_str().to_owned())
            .or_default()
            .push(finding);
    }
    let mut sections = vec![summary, scores];
    if by_category.is_empty() {
        sections.push(ReportSection {
            title: "Findings".to_owned(),
            lines: vec!["No findings recorded.".to_owned()],
        });
    } else {
        for (category, mut findings) in by_category {
            findings.sort_by(|left, right| {
                left.severity
                    .rank()
                    .cmp(&right.severity.rank())
                    .then_with(|| left.title.cmp(&right.title))
            });
            let mut lines = Vec::new();
            for finding in findings {
                lines.push(format!(
                    "[{}] {}",
                    finding.severity.as_str().to_uppercase(),
                    clip(&finding.title, 100)
                ));
                if !finding.description.is_empty() {
                    lines.push(format!("  {}", clip(&finding.description, 112)));
                }
                if !finding.recommendation.is_empty() {
                    lines.push(format!(
                        "  Recommendation: {}",
                        clip(&finding.recommendation, 100)
                    ));
                }
            }
            sections.push(ReportSection {
                title: format!("Findings — {}", display_category(&category)),
                lines,
            });
        }
    }
    sections
}

/// Escape the XML text entities an SVG text node must not carry bare.
fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// One SVG page: the section title, its body lines (clipped past the page) and the page footer.
fn page_svg(section: &ReportSection, number: usize, total: usize) -> String {
    let mut body = String::new();
    let mut y = BODY_TOP;
    let lines = &section.lines;
    let shown = lines.len().min(LINES_PER_PAGE);
    for line in &lines[..shown] {
        body.push_str(&text_at(MARGIN, y, 10.5, "#222222", &xml_escape(line)));
        y += LINE_HEIGHT;
    }
    if lines.len() > LINES_PER_PAGE {
        let omitted = lines.len() - LINES_PER_PAGE;
        let stamp = format!("… {omitted} more line(s) omitted — see the stored report");
        body.push_str(&text_at(MARGIN, y, 10.5, "#555555", &xml_escape(&stamp)));
    }
    page_frame(&section.title, &body, number, total)
}

fn text_at(x: f64, y: f64, size: f64, fill: &str, text: &str) -> String {
    format!(
        r##"<text x="{x:.2}" y="{y:.2}" font-family="DejaVu Sans" font-size="{size:.1}" fill="{fill}">{text}</text>"##
    )
}

fn page_frame(title: &str, body: &str, number: usize, total: usize) -> String {
    let header = text_at(MARGIN, 44.0, 16.0, "#111111", &xml_escape(&clip(title, 96)));
    let footer = text_at(
        45.0,
        PAGE_HEIGHT - 22.0,
        9.0,
        "#555555",
        &format!("page {number} of {total}"),
    );
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{PAGE_WIDTH:.2}" height="{PAGE_HEIGHT:.2}" viewBox="0 0 {PAGE_WIDTH:.2} {PAGE_HEIGHT:.2}"><rect width="{PAGE_WIDTH:.2}" height="{PAGE_HEIGHT:.2}" fill="#ffffff"/>{header}{body}{footer}</svg>"##
    )
}

/// The report's SVG pages — the layer the PDF is converted from.
fn report_pages(analysis: &StoredAnalysis) -> Vec<String> {
    let sections = report_sections(analysis);
    let total = sections.len();
    sections
        .iter()
        .enumerate()
        .map(|(index, section)| page_svg(section, index + 1, total))
        .collect()
}

/// Render a stored analysis report as a PDF, one page per report section.
#[crate::action(
    name = "analyse.report_pdf",
    version = 1,
    kind = "internal",
    scopes = ["jobs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_report_pdf(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyseReportPdfIn,
) -> Result<HandlerOutput<AnalyseReportPdfOut>, ActionError> {
    let analysis =
        load_stored_analysis(&mut *tx, ctx.tenant, input.analysis_id, REPORT_PDF).await?;
    let pages = report_pages(&analysis);
    let references: Vec<&[u8]> = pages.iter().map(|page| page.as_bytes()).collect();
    let pdf = pdf_from_svgs(&references).map_err(|error| {
        tracing::error!(%error, analysis = %analysis.id, "analyse.report_pdf: render the pages");
        ActionError::new(500, "render-failed", "the report PDF could not be rendered")
    })?;
    let sha = sha256_hex(&pdf);
    Ok(HandlerOutput::ok(AnalyseReportPdfOut {
        analysis_id: analysis.id.to_string(),
        kind: analysis.kind.clone(),
        content_type: "application/pdf".to_owned(),
        pages: pages.len(),
        bytes: pdf.len(),
        sha256: sha,
        base64: base64::engine::general_purpose::STANDARD.encode(&pdf),
    }))
}

// ── analyse.fixes_rank ───────────────────────────────────────────────────────────────────

/// `analyse.fixes_rank`'s input: the stored critique whose fixes are ranked.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseFixesRankIn {
    /// The stored critique id: the job id whose recorded result carries the `fixes` array.
    pub analysis_id: Uuid,
}

/// One ranked fix: its measures, their sources and its rank.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RankedFix {
    /// 1-based rank.
    pub rank: usize,
    /// The fix id (its `id` member, or `fix-<n>` when the stored fix names none).
    pub id: String,
    /// The fix title when it carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The impact measure.
    pub impact: f64,
    /// Where the impact measure came from.
    pub impact_source: String,
    /// The cost measure.
    pub cost: f64,
    /// Where the cost measure came from.
    pub cost_source: String,
    /// `impact / cost`, rounded to two decimal places.
    pub roi: f64,
}

/// One fix that could not be ranked because a measure (or its source) is missing.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct UnmeasuredFix {
    /// The fix id (its `id` member, or `fix-<n>` when the stored fix names none).
    pub id: String,
    /// The fix title when it carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The impact value when one was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impact: Option<f64>,
    /// The impact source when one was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impact_source: Option<String>,
    /// The cost value when one was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// The cost source when one was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_source: Option<String>,
    /// Why the fix received no rank.
    pub reason: String,
}

/// `analyse.fixes_rank`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalyseFixesRankOut {
    /// The stored critique id.
    pub analysis_id: String,
    /// The stored critique's kind.
    pub kind: String,
    /// The stated ordering: `TIE_BREAK`.
    pub tie_break: String,
    /// The measured fixes, ordered by the stated tie-break, each with its impact, cost and the
    /// source of both.
    pub ranked: Vec<RankedFix>,
    /// The fixes that could not be ranked, in their stored order.
    pub unmeasured: Vec<UnmeasuredFix>,
}

/// A measured value and the source it was read from.
#[derive(Clone, Debug)]
struct Measure {
    value: f64,
    source: String,
}

/// Read one measure from a stored fix: either a number beside `<name>_source`, or an object
/// `{value, source}`. A missing value or an empty source is no measure.
fn parse_measure(fix: &Value, name: &str) -> Option<Measure> {
    let raw = fix.get(name)?;
    if let Some(value) = raw.as_f64() {
        let source = fix
            .get(format!("{name}_source"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|source| !source.is_empty())?;
        return Some(Measure {
            value,
            source: source.to_owned(),
        });
    }
    let object = raw.as_object()?;
    let value = object.get("value")?.as_f64()?;
    let source = object
        .get("source")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|source| !source.is_empty())?;
    Some(Measure {
        value,
        source: source.to_owned(),
    })
}

/// The partial measure a stored fix carries, for an `unmeasured` row's diagnostics.
fn partial_measure(fix: &Value, name: &str) -> (Option<f64>, Option<String>) {
    let Some(raw) = fix.get(name) else {
        return (None, None);
    };
    if let Some(value) = raw.as_f64() {
        let source = fix
            .get(format!("{name}_source"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|source| !source.is_empty())
            .map(str::to_owned);
        return (Some(value), source);
    }
    let Some(object) = raw.as_object() else {
        return (None, None);
    };
    let value = object.get("value").and_then(Value::as_f64);
    let source = object
        .get("source")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|source| !source.is_empty())
        .map(str::to_owned);
    (value, source)
}

fn fix_id(fix: &Value, index: usize) -> String {
    match fix.get("id") {
        Some(Value::String(text)) if !text.trim().is_empty() => text.clone(),
        Some(Value::Number(number)) => match number.as_i64() {
            Some(number) => number.to_string(),
            None => format!("fix-{}", index + 1),
        },
        _ => format!("fix-{}", index + 1),
    }
}

fn fix_title(fix: &Value) -> Option<String> {
    fix.get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
}

fn round_2dp(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Rank the fixes a stored critique records. `Ok` is a measured fix; `Err` is an `unmeasured`
/// row and its reason.
fn assess_fix(fix: &Value, index: usize) -> Result<MeasuredFix, Box<UnmeasuredFix>> {
    let id = fix_id(fix, index);
    let title = fix_title(fix);
    let (impact_value, impact_source) = partial_measure(fix, "impact");
    let (cost_value, cost_source) = partial_measure(fix, "cost");
    let unmeasured = |reason: &str| UnmeasuredFix {
        id: id.clone(),
        title: title.clone(),
        impact: impact_value,
        impact_source: impact_source.clone(),
        cost: cost_value,
        cost_source: cost_source.clone(),
        reason: reason.to_owned(),
    };
    if impact_value.is_none() {
        return Err(Box::new(unmeasured("missing impact measure")));
    }
    let Some(impact) = parse_measure(fix, "impact") else {
        return Err(Box::new(unmeasured("missing impact source")));
    };
    if cost_value.is_none() {
        return Err(Box::new(unmeasured("missing cost measure")));
    }
    let Some(cost) = parse_measure(fix, "cost") else {
        return Err(Box::new(unmeasured("missing cost source")));
    };
    if cost.value <= 0.0 {
        return Err(Box::new(unmeasured("cost measure is not positive")));
    }
    let ratio = impact.value / cost.value;
    Ok(MeasuredFix {
        id,
        title,
        impact: impact.value,
        impact_source: impact.source,
        cost: cost.value,
        cost_source: cost.source,
        ratio,
    })
}

/// A measured fix before ranking.
struct MeasuredFix {
    id: String,
    title: Option<String>,
    impact: f64,
    impact_source: String,
    cost: f64,
    cost_source: String,
    ratio: f64,
}

/// Rank one stored critique's fixes: measured fixes ordered by ROI (impact ÷ cost) with the
/// stated tie-break, then the unmeasured fixes in their stored order.
fn rank_fixes(fixes: &[Value]) -> (Vec<RankedFix>, Vec<UnmeasuredFix>) {
    let mut measured = Vec::new();
    let mut unmeasured = Vec::new();
    for (index, fix) in fixes.iter().enumerate() {
        match assess_fix(fix, index) {
            Ok(row) => measured.push(row),
            Err(row) => unmeasured.push(*row),
        }
    }
    measured.sort_by(|left, right| {
        right
            .ratio
            .partial_cmp(&left.ratio)
            .unwrap_or(Ordering::Equal)
            .then_with(|| {
                right
                    .impact
                    .partial_cmp(&left.impact)
                    .unwrap_or(Ordering::Equal)
            })
            .then_with(|| {
                left.cost
                    .partial_cmp(&right.cost)
                    .unwrap_or(Ordering::Equal)
            })
            .then_with(|| left.id.cmp(&right.id))
    });
    let ranked = measured
        .into_iter()
        .enumerate()
        .map(|(index, row)| RankedFix {
            rank: index + 1,
            id: row.id,
            title: row.title,
            impact: row.impact,
            impact_source: row.impact_source,
            cost: row.cost,
            cost_source: row.cost_source,
            roi: round_2dp(row.ratio),
        })
        .collect();
    (ranked, unmeasured)
}

/// Rank the fixes a stored critique records by impact against cost.
#[crate::action(
    name = "analyse.fixes_rank",
    version = 1,
    kind = "internal",
    scopes = ["jobs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_fixes_rank(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyseFixesRankIn,
) -> Result<HandlerOutput<AnalyseFixesRankOut>, ActionError> {
    let analysis =
        load_stored_analysis(&mut *tx, ctx.tenant, input.analysis_id, FIXES_RANK).await?;
    let (ranked, unmeasured) = rank_fixes(&analysis.report.fixes);
    Ok(HandlerOutput::ok(AnalyseFixesRankOut {
        analysis_id: analysis.id.to_string(),
        kind: analysis.kind.clone(),
        tie_break: TIE_BREAK.to_owned(),
        ranked,
        unmeasured,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(kind: &str, report: Value) -> StoredAnalysis {
        StoredAnalysis {
            id: Uuid::nil(),
            kind: kind.to_owned(),
            report: serde_json::from_value(report).expect("a stored report"),
        }
    }

    #[test]
    fn recorded_result_reads_both_result_shapes() {
        let report = serde_json::json!({"url": "u", "findings": [], "scorecard": {}});
        assert_eq!(
            recorded_result(&serde_json::json!({"result": report.clone()})),
            Some(&report)
        );
        assert_eq!(
            recorded_result(&serde_json::json!({
                "result": {"status": "succeeded", "result": report.clone()}
            })),
            Some(&report)
        );
        assert_eq!(
            recorded_result(&serde_json::json!({"result": {"output": report.clone()}})),
            Some(&report)
        );
        assert!(recorded_result(&serde_json::json!({})).is_none());
    }

    #[test]
    fn report_sections_are_one_page_each() {
        let analysis = stored(
            "analyse.site",
            serde_json::json!({
                "url": "https://example.test/",
                "findings": [
                    {"category": "seo", "severity": "high", "title": "No title",
                     "description": "The page has no title."},
                    {"category": "accessibility", "severity": "low", "title": "Small text",
                     "description": "Text is small."}
                ],
                "scorecard": {"overall_score": 70.0, "grade": "C",
                              "buckets": {"seo": 60.0, "accessibility": 80.0}}
            }),
        );
        let pages = report_pages(&analysis);
        // Summary + Category Scores + one page per findings category.
        assert_eq!(pages.len(), 4);
        assert!(pages.iter().all(|page| page.starts_with("<svg ")));
        assert!(pages[0].contains("Summary"));
        assert!(pages[1].contains("Category Scores"));
    }

    #[test]
    fn a_report_with_no_findings_still_renders_a_findings_page() {
        let analysis = stored(
            "analyse.site",
            serde_json::json!({
                "url": "https://example.test/",
                "findings": [],
                "scorecard": {"overall_score": 100.0, "grade": "A", "buckets": {}}
            }),
        );
        let sections = report_sections(&analysis);
        assert_eq!(sections.len(), 3);
        assert_eq!(sections[2].title, "Findings");
    }

    #[test]
    fn ranking_orders_by_roi_and_states_its_tie_break() {
        let fixes = vec![
            serde_json::json!({"id": "f-low", "impact": 4.0, "impact_source": "a",
                               "cost": 2.0, "cost_source": "b"}),
            serde_json::json!({"id": "f-fast", "impact": 3.0, "impact_source": "a",
                               "cost": 1.0, "cost_source": "b"}),
            serde_json::json!({"id": "f-tie-hi", "impact": 6.0, "impact_source": "a",
                               "cost": 3.0, "cost_source": "b"}),
            serde_json::json!({"id": "f-alt", "impact": 9.0, "impact_source": "a",
                               "cost": 2.0, "cost_source": "b"}),
        ];
        let (ranked, unmeasured) = rank_fixes(&fixes);
        assert!(unmeasured.is_empty());
        let ids: Vec<&str> = ranked.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["f-alt", "f-fast", "f-tie-hi", "f-low"]);
        assert_eq!(ranked[0].rank, 1);
        assert_eq!(ranked[0].roi, 4.5);
        assert_eq!(ranked[3].roi, 2.0);
        assert!(TIE_BREAK.contains("roi descending"));
    }

    #[test]
    fn a_fix_missing_a_measure_is_unmeasured_and_unranked() {
        let fixes = vec![
            serde_json::json!({"id": "ok", "impact": 5.0, "impact_source": "sev",
                               "cost": 2.0, "cost_source": "effort"}),
            serde_json::json!({"id": "no-cost", "impact": 4.0, "impact_source": "sev"}),
            serde_json::json!({"id": "no-source", "impact": 4.0, "cost": 2.0}),
            serde_json::json!({"id": "zero-cost", "impact": 4.0, "impact_source": "sev",
                               "cost": 0.0, "cost_source": "effort"}),
        ];
        let (ranked, unmeasured) = rank_fixes(&fixes);
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].id, "ok");
        assert_eq!(unmeasured.len(), 3);
        assert_eq!(unmeasured[0].id, "no-cost");
        assert_eq!(unmeasured[0].reason, "missing cost measure");
        assert_eq!(unmeasured[1].reason, "missing impact source");
        assert_eq!(unmeasured[2].reason, "cost measure is not positive");
    }

    #[test]
    fn an_empty_fix_set_is_an_empty_ranking() {
        let (ranked, unmeasured) = rank_fixes(&[]);
        assert!(ranked.is_empty());
        assert!(unmeasured.is_empty());
    }
}
