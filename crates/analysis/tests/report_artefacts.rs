//! The report artefacts: merge over supplied reports, typed snippets, HTML rendering and the
//! frames/OCR evidence a report names.

use std::collections::BTreeMap;

use conveyor_analysis::model::{Category, Finding, Grade, Report, Scorecard, Severity};
use conveyor_analysis::report::{
    FrameRef, OcrEntry, ReportEvidence, merge, render_html_with, render_markdown_with,
};
use conveyor_analysis::rubric::Rubric;
use conveyor_analysis::snippet::{SnippetKind, derive};

fn finding(
    category: Category,
    severity: Severity,
    check_id: Option<&str>,
    title: &str,
    recommendation: &str,
) -> Finding {
    Finding {
        check_id: check_id.map(str::to_owned),
        category,
        severity,
        title: title.to_owned(),
        description: format!("{title} description"),
        recommendation: recommendation.to_owned(),
        ..Finding::default()
    }
}

fn report(url: &str, findings: Vec<Finding>, buckets: &[(&str, f64)]) -> Report {
    Report {
        url: url.to_owned(),
        findings,
        scorecard: Scorecard {
            overall_score: 75.0,
            grade: Grade::C,
            buckets: buckets
                .iter()
                .map(|(bucket, score)| ((*bucket).to_owned(), *score))
                .collect(),
        },
        intent: None,
        degraded: false,
        degraded_reason: None,
    }
}

#[test]
fn merging_gives_one_bucket_per_present_category() {
    let base = report(
        "",
        vec![finding(
            Category::Content,
            Severity::High,
            Some("report-claim-unverified"),
            "the claim is unsupported",
            "",
        )],
        &[("content", 90.0)],
    );
    let brand = report(
        "",
        vec![
            finding(
                Category::Brand,
                Severity::Medium,
                Some("brand-palette-missing"),
                "the declared colour is missing",
                "Use the brand colour.",
            ),
            finding(
                Category::Brand,
                Severity::Info,
                Some("brand-palette-undeclared"),
                "an undeclared colour appears",
                "",
            ),
        ],
        &[("brand", 85.0)],
    );
    let content = report(
        "",
        vec![finding(
            Category::Cro,
            Severity::High,
            Some("cro-hero-no-cta"),
            "the hero has no call to action",
            "Add one primary CTA.",
        )],
        &[("cro", 80.0)],
    );

    let merged = merge(base, &[brand, content], &[]);

    let keys: Vec<&str> = merged
        .scorecard
        .buckets
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["brand", "content", "cro"]);
    let rubric = Rubric::default();
    let expected = BTreeMap::from([
        (
            "brand".to_owned(),
            rubric.category_score(&merged.findings, Category::Brand),
        ),
        (
            "content".to_owned(),
            rubric.category_score(&merged.findings, Category::Content),
        ),
        (
            "cro".to_owned(),
            rubric.category_score(&merged.findings, Category::Cro),
        ),
    ]);
    assert_eq!(merged.scorecard.buckets, expected);
    assert_eq!(merged.findings.len(), 4);
}

#[test]
fn merging_inherits_the_first_non_empty_report_url_and_keeps_finding_order() {
    let base = report("", vec![], &[]);
    let first = report(
        "",
        vec![finding(
            Category::Seo,
            Severity::Low,
            Some("seo-a"),
            "a",
            "",
        )],
        &[],
    );
    let second = report(
        "https://example.test/video",
        vec![finding(
            Category::Video,
            Severity::Medium,
            Some("vid-quality-low-resolution"),
            "low resolution",
            "",
        )],
        &[("quality", 70.0)],
    );
    let extra = [finding(
        Category::Accessibility,
        Severity::High,
        Some("a11y-img-missing-alt"),
        "alt missing",
        "",
    )];

    let merged = merge(base, &[first, second], &extra);
    assert_eq!(merged.url, "https://example.test/video");
    let ids: Vec<&str> = merged.findings.iter().map(Finding::check_id).collect();
    assert_eq!(
        ids,
        [
            "a11y-img-missing-alt",
            "seo-a",
            "vid-quality-low-resolution"
        ]
    );
    let keys: Vec<&str> = merged
        .scorecard
        .buckets
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["accessibility", "seo", "video"]);
}

#[test]
fn snippets_are_typed_and_cite_every_assessment_row() {
    let report = report(
        "https://example.test/",
        vec![
            finding(
                Category::Content,
                Severity::High,
                Some("content-heading-missing"),
                "the page has no h1",
                "Add a single H1.",
            ),
            Finding {
                category: Category::Seo,
                severity: Severity::Low,
                title: "untagged".to_owned(),
                description: "No check id.".to_owned(),
                ..Finding::default()
            },
        ],
        &[("content", 78.5), ("seo", 100.0)],
    );

    let snippets = derive(&report);
    assert_eq!(snippets.len(), 5, "{snippets:?}");
    assert_eq!(snippets[0].kind, SnippetKind::Finding);
    assert_eq!(snippets[0].source_row, "content-heading-missing");
    assert_eq!(snippets[0].severity, Some(Severity::High));
    assert_eq!(snippets[1].kind, SnippetKind::Recommendation);
    assert_eq!(snippets[1].source_row, "content-heading-missing");
    assert_eq!(snippets[2].source_row, "seo#1");
    assert_eq!(snippets[3].kind, SnippetKind::ScorecardBucket);
    assert_eq!(snippets[3].source_row, "scorecard.content");
    assert_eq!(snippets[3].score, Some(78.5));
    assert_eq!(snippets[4].source_row, "scorecard.seo");
}

#[test]
fn html_renders_the_scorecard_and_escapes_report_text() {
    let findings = vec![
        finding(
            Category::Brand,
            Severity::High,
            Some("brand-palette-missing"),
            "A & B <tag> \"quoted\"",
            "Use <red>.",
        ),
        finding(
            Category::Seo,
            Severity::Low,
            Some("seo-meta-description-missing"),
            "no meta description",
            "",
        ),
    ];
    let html = render_html_with(
        "https://example.test/?a=1&b=2",
        &findings,
        "One & two.",
        &ReportEvidence::default(),
    );
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("Category Scores"));
    assert!(html.contains("Overall Score"));
    assert!(html.contains("Brand"), "{html}");
    assert!(html.contains("SEO"), "{html}");
    assert!(
        html.contains("A &amp; B &lt;tag&gt; &quot;quoted&quot;"),
        "{html}"
    );
    assert!(html.contains("Use &lt;red&gt;."), "{html}");
    assert!(html.contains("One &amp; two."), "{html}");
    assert!(!html.contains("<tag>"), "{html}");
    assert!(!html.contains("<red>"), "{html}");
}

#[test]
fn markdown_and_html_name_frames_ocr_text_and_snippets() {
    let findings = vec![finding(
        Category::Video,
        Severity::High,
        Some("vid-quality-low-resolution"),
        "Video is below SD resolution",
        "Re-export at 1080p.",
    )];
    let report = report("https://example.test/audit.mp4", findings, &[]);
    let snippets = derive(&report);
    let frames = vec![
        FrameRef {
            name: "frame-1.png".to_owned(),
            offset_s: Some(0.0),
        },
        FrameRef {
            name: "frame-2.png".to_owned(),
            offset_s: None,
        },
    ];
    let ocr = vec![OcrEntry {
        frame: Some("frame-1.png".to_owned()),
        at_s: Some(0.0),
        text: "Emergency plumber in Leeds".to_owned(),
    }];
    let evidence = ReportEvidence {
        frames: &frames,
        ocr: &ocr,
        snippets: &snippets,
    };

    let markdown = render_markdown_with(&report.url, &report.findings, "One finding.", &evidence);
    assert!(markdown.contains("## Extracted frames"), "{markdown}");
    assert!(markdown.contains("`frame-1.png` at 0.00s"), "{markdown}");
    assert!(markdown.contains("`frame-2.png`"), "{markdown}");
    assert!(markdown.contains("## OCR text"), "{markdown}");
    assert!(
        markdown.contains("frame-1.png: 0.00s: Emergency plumber in Leeds"),
        "{markdown}"
    );
    assert!(markdown.contains("## Snippets"), "{markdown}");
    assert!(
        markdown.contains("vid-quality-low-resolution"),
        "{markdown}"
    );
    assert!(
        markdown.contains("Video is below SD resolution"),
        "{markdown}"
    );

    let html = render_html_with(&report.url, &report.findings, "One finding.", &evidence);
    assert!(html.contains("Extracted frames"), "{html}");
    assert!(html.contains("frame-1.png at 0.00s"), "{html}");
    assert!(html.contains("OCR text"), "{html}");
    assert!(html.contains("Emergency plumber in Leeds"), "{html}");
    assert!(html.contains("Snippets"), "{html}");
    assert!(html.contains("vid-quality-low-resolution"), "{html}");
}

#[test]
fn plain_markdown_carries_no_evidence_sections() {
    let findings = vec![finding(
        Category::Seo,
        Severity::Low,
        Some("seo-a"),
        "a",
        "",
    )];
    let markdown = render_markdown_with(
        "https://example.test/",
        &findings,
        "Summary.",
        &ReportEvidence::default(),
    );
    assert!(!markdown.contains("## Extracted frames"), "{markdown}");
    assert!(!markdown.contains("## OCR text"), "{markdown}");
    assert!(!markdown.contains("## Snippets"), "{markdown}");
}

#[test]
fn ocr_entries_accept_the_media_executor_input_key() {
    let entry: OcrEntry =
        serde_json::from_value(serde_json::json!({"input": "frame.png", "text": "Leeds"}))
            .expect("the media ocr result shape parses");
    assert_eq!(entry.frame.as_deref(), Some("frame.png"));
    assert_eq!(entry.text, "Leeds");
}
