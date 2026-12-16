//! B09.2 — the field ranges and the claim are enforced exactly: 61-char title, 109-char
//! description, two-sentence claim, 201-char share text, and the claim must appear verbatim.
//!
//! `@verify=B09.2` names [field_ranges_and_claim_verbatim].

mod common;

use conveyor_blog::{ArticleInput, ArticleReport, check_article};

/// The fixtures predate the unconditional research requirement (docs/blog fixtures are refreshed
/// by the parity slice); add a valid `research:` path so these tests isolate their own rule.
fn with_research(source: String, slug: &str) -> String {
    source.replacen(
        "sources: msp-5\n",
        &format!("sources: msp-5\nresearch: research/{slug}.toml\n"),
        1,
    )
}

fn report(name: &str, slug: &str, card: &[u8]) -> ArticleReport {
    let source = with_research(common::source(name), slug);
    let vocabulary = common::vocabulary();
    check_article(
        ArticleInput {
            slug,
            source: source.as_str(),
            og_card_png: Some(card),
        },
        &vocabulary,
    )
}

#[test]
fn field_ranges_and_claim_verbatim() {
    let card = common::clean_card();

    let clean = report("contract/fields-clean.html", "fields-clean", &card);
    assert!(
        clean.findings.is_empty(),
        "the conforming fixture must be clean: {:?}",
        clean.findings
    );

    let title = report(
        "contract/fields-title-range.html",
        "fields-title-range",
        &card,
    );
    assert_eq!(common::rules(&title), vec!["title.range"]);

    let desc = report(
        "contract/fields-desc-range.html",
        "fields-desc-range",
        &card,
    );
    assert_eq!(common::rules(&desc), vec!["desc.range"]);

    let sentences = report(
        "contract/fields-claim-sentences.html",
        "fields-claim-sentences",
        &card,
    );
    assert_eq!(common::rules(&sentences), vec!["claim.sentences"]);

    let verbatim = report(
        "contract/fields-claim-verbatim.html",
        "fields-claim-verbatim",
        &card,
    );
    assert_eq!(common::rules(&verbatim), vec!["claim.verbatim"]);

    let share = report(
        "contract/fields-share-length.html",
        "fields-share-length",
        &card,
    );
    assert_eq!(common::rules(&share), vec!["share.length"]);
}

#[test]
fn non_question_heading_label_is_refused() {
    let card = common::clean_card();
    let source = with_research(
        common::source("contract/fields-clean.html")
            .replace("<h2>What is the evidence?</h2>", "<h2>The evidence</h2>"),
        "fields-clean",
    );
    let vocabulary = common::vocabulary();
    let report = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: source.as_str(),
            og_card_png: Some(card.as_slice()),
        },
        &vocabulary,
    );
    assert_eq!(common::rules(&report), vec!["a11y.heading_label"]);
    assert!(
        report.findings[0].message.contains("The evidence"),
        "the finding names the beat-label heading: {:?}",
        report.findings
    );
}

#[test]
fn one_finding_per_rule_not_per_offending_value() {
    // Two invented topics still yield a single vocab.unknown_topic finding.
    let card = common::clean_card();
    let source = common::source("contract/fields-clean.html").replace(
        "topics: throughput, gates-and-approvals",
        "topics: nope-one, nope-two",
    );
    let vocabulary = common::vocabulary();
    let report = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: source.as_str(),
            og_card_png: Some(card.as_slice()),
        },
        &vocabulary,
    );
    assert_eq!(
        report
            .findings
            .iter()
            .filter(|finding| finding.rule == "vocab.unknown_topic")
            .count(),
        1,
        "{:?}",
        report.findings
    );
}
