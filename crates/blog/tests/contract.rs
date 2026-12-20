//! B09.2 — the field ranges and the claim are enforced exactly: 61-char title, 109-char
//! description, two-sentence claim, 201-char share text, and the claim must appear verbatim.
//!
//! `@verify=B09.2` names [field_ranges_and_claim_verbatim].

#[path = "common/mod.rs"]
mod common;

use conveyor_blog::{ArticleInput, ArticleReport, Severity, check_article};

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
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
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
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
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
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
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

/// `check_article` runs the same dossier contract as `blog.check`: existence, the ledger,
/// §13 row 5 artefact coverage and rq-stance consistency, with the homepage's rule ids/messages.
#[test]
fn check_article_enforces_the_dossier_contract() {
    let vocabulary = common::vocabulary();
    let card = common::clean_card();
    let clean_source = with_research(common::source("contract/fields-clean.html"), "fields-clean");
    let sources = common::source("homepage/sources.toml");
    let dossier = r#"
[meta]
slug = "fields-clean"
title = "Fields clean"
rqs = ["RQ-2:complicates"]

[[source]]
id = "msp-5"

[[source.claim]]
text = "A claim about the throughput result."
chapters = "ch. 4"
pages = "pp. 61–74"
"#;

    // A named dossier whose file is absent is `research.missing` with the homepage message.
    let missing = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean_source,
            og_card_png: Some(card.as_slice()),
            dossier_toml: None,
            dossier_present: false,
            sources_toml: None,
        },
        &vocabulary,
    );
    let finding = missing
        .findings
        .iter()
        .find(|finding| finding.rule == "research.missing")
        .unwrap_or_else(|| panic!("research.missing expected: {:?}", missing.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "research: 'research/fields-clean.toml' does not exist"
    );
    assert_eq!(
        missing
            .evidence
            .field_verdicts
            .get("research")
            .map(String::as_str),
        Some("failed")
    );

    // A clean, matching dossier passes with no findings.
    let clean = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean_source,
            og_card_png: Some(card.as_slice()),
            dossier_toml: Some(dossier),
            dossier_present: true,
            sources_toml: Some(&sources),
        },
        &vocabulary,
    );
    assert!(
        clean.findings.is_empty(),
        "the clean dossier must pass: {:?}",
        clean.findings
    );

    // A dossier that fails the B04 ledger surfaces the mapped rule id and message.
    let bad_ledger = dossier.replace("chapters = \"ch. 4\"\n", "");
    let ledger = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean_source,
            og_card_png: Some(card.as_slice()),
            dossier_toml: Some(&bad_ledger),
            dossier_present: true,
            sources_toml: Some(&sources),
        },
        &vocabulary,
    );
    let finding = ledger
        .findings
        .iter()
        .find(|finding| finding.rule == "research.dossier")
        .unwrap_or_else(|| panic!("research.dossier expected: {:?}", ledger.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "docs/blog/research/fields-clean.toml: msp-5 claim 1: chapters must name the chapter, \
         e.g. 'ch. 4'",
        "the ledger message is the homepage exact message"
    );

    // An article citing PR #123 that the dossier does not name is `research.artefacts`.
    let cited = format!("{clean_source}<!-- PR #123 -->");
    let artefacts = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &cited,
            og_card_png: Some(card.as_slice()),
            dossier_toml: Some(dossier),
            dossier_present: true,
            sources_toml: Some(&sources),
        },
        &vocabulary,
    );
    let finding = artefacts
        .findings
        .iter()
        .find(|finding| finding.rule == "research.artefacts")
        .unwrap_or_else(|| panic!("research.artefacts expected: {:?}", artefacts.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "cites PR #123 but no dossier artefact names it (§13 row 5)"
    );

    // A dossier whose meta.rqs differs from the manifest rqs is `research.rq_stance`.
    let mismatched = dossier.replace("rqs = [\"RQ-2:complicates\"]", "rqs = [\"RQ-1:supports\"]");
    let stance = check_article(
        ArticleInput {
            slug: "fields-clean",
            source: &clean_source,
            og_card_png: Some(card.as_slice()),
            dossier_toml: Some(&mismatched),
            dossier_present: true,
            sources_toml: Some(&sources),
        },
        &vocabulary,
    );
    let finding = stance
        .findings
        .iter()
        .find(|finding| finding.rule == "research.rq_stance")
        .unwrap_or_else(|| panic!("research.rq_stance expected: {:?}", stance.findings));
    assert_eq!(finding.level, Severity::Error);
    assert_eq!(
        finding.message,
        "rqs: ['RQ-2'] but the dossier records ['RQ-1']"
    );
}
