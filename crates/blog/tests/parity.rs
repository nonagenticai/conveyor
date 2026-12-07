//! B06.7 (issue #1718) — the Rust `blog.check` is differentially equal to the pinned
//! `scripts/blog_check.py:check_article` over the whole committed corpus.
//!
//! The oracle is `docs/blog/fixtures/differential/blog_check_article_oracle.py`, a verbatim copy
//! of the pinned `check_article` (homepage commit `e181075b3bc3`) differing only in its file
//! wiring. The corpus is every `contract/*.html` and `corpus/*.html` fixture. The comparison is
//! by `(slug, rule, message)`: because a finding's rule is a pure function of its message, equal
//! messages on both sides carry equal rules; a message the Rust port does not produce is a
//! mismatch (a Rust checker defect, never a spec change).
//!
//! `@verify=B06.7`

mod common;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use conveyor_blog::{CheckInput, Severity, check, parse_manifest};

fn level_str(level: Severity) -> &'static str {
    match level {
        Severity::Error => "error",
        Severity::Warn => "warn",
    }
}

/// The OG dir the oracle reads, seeded exactly as the review gate's `og_cards` input: a card for
/// every fixture whose declared `og-slug` matches its slug, except the deliberately-missing one.
fn seed_og_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("b06-parity-og-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the OG temp dir");
    let card = common::card("contract/og-1200x630.png");
    for path in common::all_articles() {
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("a fixture stem");
        if stem == "og-missing" {
            continue;
        }
        std::fs::write(dir.join(format!("blog-{stem}.png")), &card).expect("write an OG card");
    }
    dir
}

/// Run the pinned oracle on one fixture and return its `[level, slug, msg]` findings.
fn python_findings(
    oracle: &Path,
    home: &Path,
    og_dir: &Path,
    fixture: &Path,
) -> Vec<(String, String, String)> {
    let output = Command::new("python3")
        .arg("-I")
        .arg(oracle)
        .arg(fixture)
        .arg("--home")
        .arg(home)
        .arg("--og-dir")
        .arg(og_dir)
        .output()
        .expect("run the pinned check_article oracle");
    assert!(
        output.status.success(),
        "the oracle failed on {}:\n{}",
        fixture.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    let document: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("the oracle emits JSON");
    document["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .map(|row| {
            let row = row.as_array().expect("a three-field row");
            (
                row[0].as_str().unwrap_or_default().to_string(),
                row[1].as_str().unwrap_or_default().to_string(),
                row[2].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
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
    let oracle = common::fixtures().join("differential/blog_check_article_oracle.py");
    let home = common::fixtures().join("homepage");
    let og_dir = seed_og_dir();

    let mut clean = 0usize;
    let mut failing = 0usize;
    let mut compared = 0usize;
    for path in &fixtures {
        let slug = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("a fixture stem")
            .to_string();
        let source = std::fs::read_to_string(path).expect("read a fixture");

        // The oracle's dossier-validation half is unavailable (it does not vendor the pinned
        // `research.check_dossier`). Assert the parity corpus carries no `research:` fixture, so
        // that unavailable branch is never exercised and never silently answered.
        if let Some(parsed) = parse_manifest(&source) {
            assert!(
                !parsed.fields.contains_key("research"),
                "{}: the oracle's dossier branch is unavailable; the parity corpus must not carry \
                 research: fixtures",
                path.display()
            );
        }

        // The review gate's own finding set, with its rule ids.
        let og_cards = if slug == "og-missing" {
            Vec::new()
        } else {
            vec![format!("blog-{slug}")]
        };
        let report = check(
            &CheckInput {
                slug: slug.clone(),
                source,
                og_cards,
                dossier_toml: None,
                dossier_present: false,
                sources_toml: None,
            },
            &vocabulary,
        );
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

        let python = python_findings(&oracle, &home, &og_dir, path);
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
