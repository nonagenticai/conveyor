//! B06.7 (issue #1718) — the Rust `blog.check` is differentially equal to the pinned
//! `scripts/blog_check.py:check_article` over the whole committed corpus.
//!
//! The oracle is `docs/blog/fixtures/differential/blog_check_article_oracle.py`, a verbatim copy
//! of the pinned `check_article` (homepage commit `22b1cc1a`, blog_check blob `fe454bde268f`,
//! research ledger blob `7cad71f332`) plus its vendored `research.check_dossier`, differing only
//! in its file wiring. The corpus is every `contract/*.html` and `corpus/*.html` fixture. The
//! comparison is by `(level, slug, rule, message)`: because a finding's rule is a pure function
//! of its message, equal messages on both sides carry equal rules; a message the Rust port does
//! not produce is a mismatch (a Rust checker defect, never a spec change).
//!
//! Fixtures whose manifest names a `research:` dossier are compared with the dossier bytes and
//! the fixture home `sources.toml` supplied to `blog.check`, so the vendored ledger, the §13
//! row 5 artefact coverage and the rq-stance rules run on both sides.
//!
//! `@verify=B06.7`

#[path = "common/mod.rs"]
mod common;

use std::collections::BTreeMap;

use conveyor_blog::{Severity, check};

fn level_str(level: Severity) -> &'static str {
    match level {
        Severity::Error => "error",
        Severity::Warn => "warn",
    }
}

#[test]
fn differential_blog_check_py() {
    let fixtures = common::all_articles();
    assert!(
        fixtures.len() >= 18,
        "the differential corpus is too small: {} articles",
        fixtures.len()
    );

    let vocabulary = common::vocabulary();
    let oracle = common::Oracle::new("parity");

    let mut clean = 0usize;
    let mut failing = 0usize;
    let mut compared = 0usize;
    for path in &fixtures {
        let input = common::check_fixture_input(path);

        // The review gate's own finding set, with its rule ids.
        let report = check(&input, &vocabulary);
        if report.findings.is_empty() {
            clean += 1;
        } else {
            failing += 1;
        }

        // message → rule, from the Rust findings (a rule is a pure function of the message).
        let mut message_rule: BTreeMap<&str, &str> = BTreeMap::new();
        let rust_triples: Vec<(String, String, String, String)> = report
            .findings
            .iter()
            .map(|finding| {
                message_rule.insert(finding.message.as_str(), finding.rule.as_str());
                (
                    level_str(finding.level).to_string(),
                    finding.slug.clone(),
                    finding.rule.clone(),
                    finding.message.clone(),
                )
            })
            .collect();

        let python = oracle.findings(path);
        let mut python_triples: Vec<(String, String, String, String)> = Vec::new();
        for (level, oracle_slug, message) in python {
            let rule = message_rule.get(message.as_str()).unwrap_or_else(|| {
                panic!(
                    "{}: the Rust port does not produce the pinned message {:?} (a checker defect)",
                    path.display(),
                    message
                )
            });
            python_triples.push((level, oracle_slug, (*rule).to_string(), message));
        }

        let mut rust_sorted = rust_triples.clone();
        let mut python_sorted = python_triples.clone();
        rust_sorted.sort();
        python_sorted.sort();
        assert_eq!(
            rust_sorted,
            python_sorted,
            "{}: the finding set (slug, rule, message) diverges from the pinned check_article",
            path.display()
        );
        compared += 1;
    }

    assert_eq!(compared, fixtures.len());
    // The corpus must actually exercise both verdicts, or the differential proves nothing.
    assert!(clean > 0, "the corpus has no clean article");
    assert!(failing > 0, "the corpus has no failing article");
}
