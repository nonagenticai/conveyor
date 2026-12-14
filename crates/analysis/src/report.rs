//! `analyse.report` — the deterministic report synthesis over a finding set.
//!
//! The source's report generator had one AI-written paragraph (the summary) and everything else
//! mechanical: the category scores, the weighted overall, the grade, and the Markdown document.
//! The summary is the caller's (a conveyor action supplies the LLM's text); this module owns the
//! mechanical part so two renderers cannot disagree about the same job's score.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::model::{Category, Document, Finding, Grade, Report, Scorecard, Severity};
use crate::rubric::{Rubric, grade, round_1dp};
use crate::snippet::Snippet;

/// The mechanical summary of a finding set.
#[derive(Clone, Debug)]
pub struct Summary {
    /// One score per category that produced a finding, in the source's weighted-overall shape.
    pub scores: BTreeMap<String, f64>,
    /// The weighted overall over the categories present; `100.0` for a clean complete scan.
    pub overall_score: f64,
    pub grade: Grade,
}

fn category_weight(category: Category) -> f64 {
    match category {
        Category::Accessibility => 0.25,
        Category::Security => 0.25,
        Category::Performance => 0.20,
        Category::Seo => 0.15,
        Category::Ux => 0.15,
        Category::Cro => 0.15,
        _ => 0.10,
    }
}

/// Score every category that produced a finding and take the source's weighted mean.
pub fn summarise(findings: &[Finding]) -> Summary {
    let rubric = Rubric::default();
    let mut scores = BTreeMap::new();
    let mut weighted_sum = 0.0;
    let mut total_weight = 0.0;
    let mut present: Vec<Category> = findings.iter().map(|finding| finding.category).collect();
    present.sort();
    present.dedup();
    for category in present {
        let score = rubric.category_score(findings, category);
        let weight = category_weight(category);
        scores.insert(category.as_str().to_owned(), score);
        weighted_sum += score * weight;
        total_weight += weight;
    }
    let overall_score = if total_weight == 0.0 {
        100.0
    } else {
        round_1dp(weighted_sum / total_weight)
    };
    Summary {
        scores,
        overall_score,
        grade: grade(overall_score),
    }
}

/// The source's display name for a category (`code_quality` → `Code Quality`, `seo` → `SEO`).
pub fn display_category(category: &str) -> String {
    match category {
        "seo" => "SEO".to_owned(),
        "cro" => "CRO".to_owned(),
        "ux" => "UX".to_owned(),
        "code_quality" => "Code Quality".to_owned(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

/// One frame extracted from an audited video, as a report names it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FrameRef {
    /// The frame's file name (e.g. `frame-1.png`).
    pub name: String,
    /// The timestamp the frame was sampled at, in seconds, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_s: Option<f64>,
}

/// One OCR reading from an audited video or frame.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OcrEntry {
    /// The frame or image the text was read from, when known (`input` is accepted as its alias,
    /// the key the media executor's result carries).
    #[serde(default, alias = "input", skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
    /// The timestamp of the reading, in seconds, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_s: Option<f64>,
    /// The recognised text.
    pub text: String,
}

/// The evidence sections a report names beside its findings and scorecard.
#[derive(Clone, Debug)]
pub struct ReportEvidence<'a> {
    /// Extracted frames named in the report.
    pub frames: &'a [FrameRef],
    /// OCR text named in the report.
    pub ocr: &'a [OcrEntry],
    /// Typed snippets named in the report.
    pub snippets: &'a [Snippet],
}

impl<'a> Default for ReportEvidence<'a> {
    fn default() -> Self {
        Self {
            frames: &[],
            ocr: &[],
            snippets: &[],
        }
    }
}

/// Merge a base report with extra findings and other reports' findings.
///
/// Findings are kept in order: the base report's, then `extra`, then each supplied report's.
/// The scorecard is recomputed over the combined finding set by [`summarise`], so every present
/// category has exactly one bucket. A base with an empty URL inherits the first non-empty URL
/// of a supplied report.
pub fn merge(base: Report, reports: &[Report], extra: &[Finding]) -> Report {
    let Report {
        url: base_url,
        findings: mut findings,
        scorecard: _,
    } = base;
    findings.extend(extra.iter().cloned());
    for report in reports {
        findings.extend(report.findings.iter().cloned());
    }
    let summary = summarise(&findings);
    let scorecard = Scorecard {
        overall_score: summary.overall_score,
        grade: summary.grade,
        buckets: summary.scores,
    };
    let url = if !base_url.is_empty() {
        base_url
    } else {
        reports
            .iter()
            .map(|report| report.url.as_str())
            .find(|url| !url.is_empty())
            .unwrap_or_default()
            .to_owned()
    };
    Report {
        url,
        findings,
        scorecard,
    }
}

/// Render the deterministic part of the source's `generate_markdown_report`.
///
/// `summary` is the caller's prose; everything around it is this crate's own arithmetic and the
/// source's fixed Markdown structure, so the same finding set renders the same document.
pub fn render_markdown(url: &str, findings: &[Finding], summary: &str) -> String {
    render_markdown_with(url, findings, summary, &ReportEvidence::default())
}

/// [`render_markdown`] plus the extra evidence sections a report names: frames, OCR text and
/// typed snippets. With empty evidence the output is byte-identical to [`render_markdown`].
pub fn render_markdown_with(
    url: &str,
    findings: &[Finding],
    summary: &str,
    evidence: &ReportEvidence<'_>,
) -> String {
    let scores = summarise(findings);
    let mut lines = vec![
        format!("# Website Critique Report: {url}"),
        String::new(),
        "## Summary".to_owned(),
        String::new(),
        summary.to_owned(),
        String::new(),
    ];
    if !scores.scores.is_empty() {
        lines.extend([
            "## Category Scores".to_owned(),
            String::new(),
            "| Category | Score |".to_owned(),
            "|----------|-------|".to_owned(),
        ]);
        for (category, score) in &scores.scores {
            lines.push(format!(
                "| {} | {} {score} |",
                display_category(category),
                grade(*score).as_str()
            ));
        }
        lines.extend([
            String::new(),
            format!("**Overall Score: {:.1}/100**", scores.overall_score),
            String::new(),
        ]);
    }
    if !findings.is_empty() {
        lines.extend(["## Findings".to_owned(), String::new()]);
        let mut by_category: BTreeMap<String, Vec<&Finding>> = BTreeMap::new();
        for finding in findings {
            by_category
                .entry(finding.category.as_str().to_owned())
                .or_default()
                .push(finding);
        }
        for (category, mut category_findings) in by_category {
            lines.push(format!(
                "### {} ({} findings)",
                display_category(&category),
                category_findings.len()
            ));
            lines.push(String::new());
            category_findings.sort_by_key(|finding| severity_order(finding.severity));
            for finding in category_findings {
                lines.extend([
                    format!(
                        "#### [{}] {}",
                        finding.severity.as_str().to_uppercase(),
                        finding.title
                    ),
                    String::new(),
                    finding.description.clone(),
                ]);
                if !finding.recommendation.is_empty() {
                    lines.extend([
                        String::new(),
                        format!("**Recommendation:** {}", finding.recommendation),
                    ]);
                }
                if !finding.url.is_empty() {
                    lines.extend([String::new(), format!("*URL: {}*", finding.url)]);
                }
                lines.push(String::new());
            }
        }
    }
    push_evidence_markdown(&mut lines, evidence);
    lines.extend([
        ("---").to_owned(),
        "*Generated by Critique Service*".to_owned(),
    ]);
    lines.join("\n")
}

fn push_evidence_markdown(lines: &mut Vec<String>, evidence: &ReportEvidence<'_>) {
    if !evidence.frames.is_empty() {
        lines.extend(["## Extracted frames".to_owned(), String::new()]);
        for frame in evidence.frames {
            match frame.offset_s {
                Some(offset) => lines.push(format!("- `{}` at {offset:.2}s", frame.name)),
                None => lines.push(format!("- `{}`", frame.name)),
            }
        }
        lines.push(String::new());
    }
    if !evidence.ocr.is_empty() {
        lines.extend(["## OCR text".to_owned(), String::new()]);
        for entry in evidence.ocr {
            let mut prefix = String::new();
            if let Some(frame) = &entry.frame {
                prefix.push_str(frame);
                prefix.push_str(": ");
            }
            if let Some(at) = entry.at_s {
                prefix.push_str(&format!("{at:.2}s: "));
            }
            lines.push(format!("- {prefix}{}", entry.text));
        }
        lines.push(String::new());
    }
    if !evidence.snippets.is_empty() {
        lines.extend(["## Snippets".to_owned(), String::new()]);
        for snippet in evidence.snippets {
            lines.push(format!(
                "- [{}] {} (source: {})",
                snippet.kind.as_str(),
                snippet.text,
                snippet.source_row
            ));
        }
        lines.push(String::new());
    }
}

/// Render the report as a standalone HTML document suitable for `media.render_html`.
pub fn render_html(url: &str, findings: &[Finding], summary: &str) -> String {
    render_html_with(url, findings, summary, &ReportEvidence::default())
}

/// [`render_html`] plus the extra evidence sections a report names: frames, OCR text and typed
/// snippets. Every value is escaped.
pub fn render_html_with(
    url: &str,
    findings: &[Finding],
    summary: &str,
    evidence: &ReportEvidence<'_>,
) -> String {
    let scores = summarise(findings);
    let title = format!("Website Critique Report: {url}");
    let mut html = String::new();
    html.push_str("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">");
    html.push_str(&format!("<title>{}</title>", escape_html(&title)));
    html.push_str(
        "<style>body{font-family:system-ui,sans-serif;margin:2rem;color:#1f2933}\
         table{border-collapse:collapse}th,td{border:1px solid #cbd5e1;padding:0.35rem 0.6rem;\
         text-align:left}h1{font-size:1.6rem}h2{font-size:1.25rem;margin-top:1.5rem}</style>",
    );
    html.push_str("</head><body>");
    html.push_str(&format!("<h1>{}</h1>", escape_html(&title)));
    html.push_str(&format!("<h2>Summary</h2><p>{}</p>", escape_html(summary)));
    if !scores.scores.is_empty() {
        html.push_str(
            "<h2>Category Scores</h2><table><thead><tr><th>Category</th><th>Score</th></tr>\
             </thead><tbody>",
        );
        for (category, score) in &scores.scores {
            html.push_str(&format!(
                "<tr><td>{}</td><td>{} {score}</td></tr>",
                escape_html(&display_category(category)),
                escape_html(grade(*score).as_str())
            ));
        }
        html.push_str("</tbody></table>");
        html.push_str(&format!(
            "<p><strong>Overall Score: {:.1}/100</strong></p>",
            scores.overall_score
        ));
    }
    if !evidence.frames.is_empty() {
        html.push_str("<h2>Extracted frames</h2><ul>");
        for frame in evidence.frames {
            let text = match frame.offset_s {
                Some(offset) => format!("{} at {offset:.2}s", frame.name),
                None => frame.name.clone(),
            };
            html.push_str(&format!("<li>{}</li>", escape_html(&text)));
        }
        html.push_str("</ul>");
    }
    if !evidence.ocr.is_empty() {
        html.push_str("<h2>OCR text</h2><ul>");
        for entry in evidence.ocr {
            let mut text = String::new();
            if let Some(frame) = &entry.frame {
                text.push_str(frame);
                text.push_str(": ");
            }
            if let Some(at) = entry.at_s {
                text.push_str(&format!("{at:.2}s: "));
            }
            text.push_str(&entry.text);
            html.push_str(&format!("<li>{}</li>", escape_html(&text)));
        }
        html.push_str("</ul>");
    }
    if !evidence.snippets.is_empty() {
        html.push_str("<h2>Snippets</h2><ul>");
        for snippet in evidence.snippets {
            let text = format!(
                "[{}] {} (source: {})",
                snippet.kind.as_str(),
                snippet.text,
                snippet.source_row
            );
            html.push_str(&format!("<li>{}</li>", escape_html(&text)));
        }
        html.push_str("</ul>");
    }
    if !findings.is_empty() {
        html.push_str("<h2>Findings</h2>");
        let mut by_category: BTreeMap<String, Vec<&Finding>> = BTreeMap::new();
        for finding in findings {
            by_category
                .entry(finding.category.as_str().to_owned())
                .or_default()
                .push(finding);
        }
        for (category, mut category_findings) in by_category {
            category_findings.sort_by_key(|finding| severity_order(finding.severity));
            html.push_str(&format!(
                "<h3>{} ({} findings)</h3>",
                escape_html(&display_category(&category)),
                category_findings.len()
            ));
            for finding in category_findings {
                html.push_str(&format!(
                    "<h4>[{}] {}</h4><p>{}</p>",
                    escape_html(&finding.severity.as_str().to_uppercase()),
                    escape_html(&finding.title),
                    escape_html(&finding.description)
                ));
                if !finding.recommendation.is_empty() {
                    html.push_str(&format!(
                        "<p><strong>Recommendation:</strong> {}</p>",
                        escape_html(&finding.recommendation)
                    ));
                }
                if !finding.url.is_empty() {
                    html.push_str(&format!(
                        "<p><em>URL: {}</em></p>",
                        escape_html(&finding.url)
                    ));
                }
            }
        }
    }
    html.push_str("<hr><p><em>Generated by Critique Service</em></p></body></html>");
    html
}

fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn severity_order(severity: Severity) -> u8 {
    severity.rank()
}

/// The deterministic diff between two finding sets (the source's `compare_critiques`): score
/// deltas are `after - before`, and findings are matched by their stable key.
#[derive(Clone, Debug)]
pub struct FindingDelta {
    pub score_deltas: BTreeMap<String, f64>,
    pub overall_delta: f64,
    /// Keys present only in the after set, sorted.
    pub new_findings: Vec<String>,
    /// Keys present only in the before set, sorted.
    pub resolved_findings: Vec<String>,
    pub persistent_findings: usize,
}

/// Compare two finding sets. A category absent on one side counts as `100.0` there.
pub fn compare(before: &[Finding], after: &[Finding]) -> FindingDelta {
    let before_summary = summarise(before);
    let after_summary = summarise(after);
    let before_keys = keys(before);
    let after_keys = keys(after);
    let new_findings: Vec<String> = after_keys.difference(&before_keys).cloned().collect();
    let resolved_findings: Vec<String> = before_keys.difference(&after_keys).cloned().collect();
    let persistent_findings = before_keys.intersection(&after_keys).count();
    let categories: std::collections::BTreeSet<String> = before_summary
        .scores
        .keys()
        .chain(after_summary.scores.keys())
        .cloned()
        .collect();
    let mut score_deltas = BTreeMap::new();
    for category in categories {
        let before_score = before_summary
            .scores
            .get(&category)
            .copied()
            .unwrap_or(100.0);
        let after_score = after_summary
            .scores
            .get(&category)
            .copied()
            .unwrap_or(100.0);
        score_deltas.insert(category, round_1dp(after_score - before_score));
    }
    FindingDelta {
        overall_delta: round_1dp(after_summary.overall_score - before_summary.overall_score),
        score_deltas,
        new_findings,
        resolved_findings,
        persistent_findings,
    }
}

fn keys(findings: &[Finding]) -> std::collections::BTreeSet<String> {
    findings
        .iter()
        .map(|finding| {
            let check_id = finding.check_id();
            if check_id.is_empty() {
                format!(
                    "{}|{}|{}",
                    finding.category.as_str(),
                    finding.title,
                    finding.url
                )
            } else {
                check_id.to_owned()
            }
        })
        .collect()
}

/// One claim and the reference that must support it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClaimRef {
    /// The statement the report makes.
    pub claim: String,
    /// The quotation or URL that must occur in the page for the claim to be supported.
    pub reference: String,
}

/// Check every claim against the page's visible text.
///
/// The reference is matched after whitespace normalisation and lowercasing, so a quotation may
/// span line breaks in the markup. One finding per unsupported or empty claim; a fully referenced
/// claim table produces a clean report and scores 100. No dedupe: each claim is a distinct item,
/// and the rubric's dedupe keys on `check_id`, which would leave only the first failure.
pub fn analyse(document: &Document, claims: &[ClaimRef]) -> Report {
    let text = visible_text(&document.html);
    let mut findings = Vec::new();

    for (index, claim) in claims.iter().enumerate() {
        let claim_text = claim.claim.trim();
        let reference = normalise(&claim.reference);
        if claim_text.is_empty() || reference.is_empty() {
            findings.push(claim_finding(
                "report-claim-empty",
                Severity::High,
                format!("claim {} is empty", index + 1),
                "A claim row needs both a claim and a reference.",
                format!("claim {index}"),
            ));
            continue;
        }
        if !text.contains(&reference) {
            findings.push(claim_finding(
                "report-claim-unverified",
                Severity::High,
                format!("the claim {claim_text:?} is not supported"),
                "The reference does not occur in the page's visible text.",
                format!("claim {index}: {}", claim.reference),
            ));
        }
    }

    let summary = summarise(&findings);
    let scorecard = Scorecard {
        overall_score: summary.overall_score,
        grade: summary.grade,
        buckets: summary.scores,
    };
    Report {
        url: document.url.clone(),
        findings,
        scorecard,
    }
}

fn claim_finding(
    check_id: &str,
    severity: Severity,
    title: impl Into<String>,
    description: impl Into<String>,
    evidence: impl Into<String>,
) -> Finding {
    Finding {
        check_id: Some(check_id.to_owned()),
        category: Category::Content,
        severity,
        title: title.into(),
        description: description.into(),
        evidence: Some(evidence.into()),
        source_tool: Some("report_claims".to_owned()),
        scanner_count: 1,
        ..Finding::default()
    }
}

fn visible_text(html: &str) -> String {
    let document = scraper::Html::parse_document(html);
    normalise(&document.root_element().text().collect::<Vec<_>>().join(" "))
}

fn normalise(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(category: Category, severity: Severity, title: &str) -> Finding {
        Finding {
            category,
            severity,
            title: title.to_owned(),
            description: "d".to_owned(),
            ..Finding::default()
        }
    }

    #[test]
    fn a_clean_scan_summarises_to_one_hundred() {
        let summary = summarise(&[]);
        assert_eq!(summary.overall_score, 100.0);
        assert_eq!(summary.grade, Grade::APlus);
        assert!(summary.scores.is_empty());
    }

    #[test]
    fn the_overall_is_the_weighted_mean_over_present_categories() {
        let findings = [
            finding(Category::Accessibility, Severity::Critical, "a"),
            finding(Category::Seo, Severity::Info, "b"),
        ];
        let summary = summarise(&findings);
        let rubric = Rubric::default();
        let a11y = rubric.category_score(&findings, Category::Accessibility);
        let seo = rubric.category_score(&findings, Category::Seo);
        assert_eq!(
            summary.overall_score,
            round_1dp((a11y * 0.25 + seo * 0.15) / 0.40)
        );
    }

    #[test]
    fn the_markdown_groups_findings_by_category_and_sorts_by_severity() {
        let findings = [
            finding(Category::Performance, Severity::Low, "slow"),
            finding(Category::Performance, Severity::Critical, "blocking"),
        ];
        let markdown = render_markdown("https://example.test", &findings, "Note.");
        let blocking = markdown
            .find("blocking")
            .expect("the critical finding renders");
        let slow = markdown.find("slow").expect("the low finding renders");
        assert!(blocking < slow, "critical sorts before low");
        assert!(markdown.contains("### Performance (2 findings)"));
        assert!(markdown.contains("## Category Scores"));
    }

    #[test]
    fn an_empty_report_has_no_findings_section() {
        let markdown = render_markdown("https://example.test", &[], "Clean.");
        assert!(!markdown.contains("## Findings"));
        assert!(markdown.contains("## Summary"));
    }

    #[test]
    fn comparing_identical_sets_yields_no_change() {
        let findings = [finding(Category::Accessibility, Severity::High, "a")];
        let delta = compare(&findings, &findings);
        assert_eq!(delta.overall_delta, 0.0);
        assert_eq!(delta.persistent_findings, 1);
        assert!(delta.new_findings.is_empty());
        assert!(delta.resolved_findings.is_empty());
    }

    #[test]
    fn a_new_finding_is_named_and_lowers_the_overall() {
        let before = [finding(Category::Accessibility, Severity::High, "a")];
        let mut added = finding(Category::Accessibility, Severity::Critical, "b");
        added.check_id = Some("a11y-added".to_owned());
        let after = [before[0].clone(), added];
        let delta = compare(&before, &after);
        assert_eq!(delta.new_findings, vec!["a11y-added".to_owned()]);
        assert!(delta.resolved_findings.is_empty());
        assert!(
            delta.overall_delta < 0.0,
            "one more severe finding cannot raise the score"
        );
    }
}
