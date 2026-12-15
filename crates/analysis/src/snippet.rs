//! Typed snippets derived from a report — the growth pack's traceable rows.
//!
//! Every snippet names its kind and cites the assessment row it came from: a finding's
//! `check_id` (or a stable `category#index` fallback when the finding carries none) or
//! `scorecard.<bucket>` for a scorecard bucket. No clock, no identity minted, deterministic
//! order — the same report always derives the same snippet pack.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::model::{Finding, Report, Severity};
use crate::report::display_category;

/// What a snippet is, so a pack consumer can route it without re-reading the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SnippetKind {
    /// The finding's own statement.
    Finding,
    /// The finding's recommendation.
    Recommendation,
    /// One scorecard bucket row.
    ScorecardBucket,
}

impl SnippetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SnippetKind::Finding => "finding",
            SnippetKind::Recommendation => "recommendation",
            SnippetKind::ScorecardBucket => "scorecard_bucket",
        }
    }
}

/// One typed snippet and the assessment row it cites.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Snippet {
    /// The snippet's kind.
    pub kind: SnippetKind,
    /// The snippet text.
    pub text: String,
    /// The assessment row it came from: the finding's `check_id` or a stable `category#index`
    /// fallback, or `scorecard.<bucket>` for a scorecard bucket.
    pub source_row: String,
    /// The assessment category of the cited row.
    pub category: String,
    /// The cited finding's severity, when the row is a finding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<Severity>,
    /// The cited bucket's score, when the row is a scorecard bucket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
}

/// Derive the typed snippet pack for one report: one snippet per finding, one per non-empty
/// recommendation, and one per scorecard bucket, in deterministic order.
pub fn derive(report: &Report) -> Vec<Snippet> {
    let mut snippets = Vec::new();
    for (index, finding) in report.findings.iter().enumerate() {
        let source_row = row_id(finding, index);
        let category = finding.category.as_str().to_owned();
        snippets.push(Snippet {
            kind: SnippetKind::Finding,
            text: if finding.description.trim().is_empty() {
                finding.title.clone()
            } else {
                finding.description.clone()
            },
            source_row: source_row.clone(),
            category: category.clone(),
            severity: Some(finding.severity),
            score: None,
        });
        if !finding.recommendation.trim().is_empty() {
            snippets.push(Snippet {
                kind: SnippetKind::Recommendation,
                text: finding.recommendation.clone(),
                source_row,
                category,
                severity: Some(finding.severity),
                score: None,
            });
        }
    }
    for (category, score) in &report.scorecard.buckets {
        snippets.push(Snippet {
            kind: SnippetKind::ScorecardBucket,
            text: format!("{} scored {score:.1}", display_category(category)),
            source_row: format!("scorecard.{category}"),
            category: category.clone(),
            severity: None,
            score: Some(*score),
        });
    }
    snippets
}

fn row_id(finding: &Finding, index: usize) -> String {
    let check_id = finding.check_id();
    if check_id.is_empty() {
        format!("{}#{}", finding.category.as_str(), index)
    } else {
        check_id.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Category, Grade, Scorecard};

    use super::*;

    #[test]
    fn every_snippet_is_typed_and_cites_its_row() {
        let report = Report {
            url: "https://example.test/".to_owned(),
            findings: vec![
                Finding {
                    check_id: Some("content-heading-missing".to_owned()),
                    category: Category::Content,
                    severity: Severity::High,
                    title: "the page has no h1".to_owned(),
                    description: "A page without a heading.".to_owned(),
                    recommendation: "Add a single H1.".to_owned(),
                    ..Finding::default()
                },
                Finding {
                    category: Category::Seo,
                    severity: Severity::Low,
                    title: "untagged".to_owned(),
                    description: "No check id.".to_owned(),
                    ..Finding::default()
                },
            ],
            scorecard: Scorecard {
                overall_score: 70.0,
                grade: Grade::C,
                buckets: [("content".to_owned(), 80.0), ("seo".to_owned(), 100.0)]
                    .into_iter()
                    .collect(),
            },
            intent: None,
            degraded: false,
            degraded_reason: None,
        };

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
        assert_eq!(snippets[3].score, Some(80.0));
        assert_eq!(snippets[4].kind, SnippetKind::ScorecardBucket);
        assert_eq!(snippets[4].source_row, "scorecard.seo");
    }
}
