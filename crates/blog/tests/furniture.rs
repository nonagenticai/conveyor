//! B09.4 — furniture is build-generated from manifest dates, never authored, and the check is
//! deterministic: the same inputs yield the same report (no clock, no filesystem).
//!
//! `@verify=B09.4` names [authored_furniture_refused_and_build_deterministic].

mod common;

use conveyor_blog::{ArticleInput, ArticleReport, check_article};

fn report(name: &str, slug: &str, card: &[u8]) -> ArticleReport {
    let source = common::source(name);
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
fn authored_furniture_refused_and_build_deterministic() {
    let card = common::clean_card();

    let authored = report(
        "contract/furniture-authored.html",
        "furniture-authored",
        &card,
    );
    assert_eq!(common::rules(&authored), vec!["furniture.authored"]);
    assert!(
        !authored.evidence.furniture_absent,
        "the evidence records the authored furniture"
    );

    // The conforming article authors none; the build adds the byline, related block and JSON-LD.
    let clean = report("contract/fields-clean.html", "fields-clean", &card);
    assert!(clean.evidence.furniture_absent);
    assert!(!common::rules(&clean).contains(&"furniture.authored"));

    // Determinism: the same article bytes and vocabulary produce a byte-identical report, so no
    // build clock can leak into the verdict. (The two-`SOURCE_DATE_EPOCH` build proof is the
    // homepage build's, run in B07; this asserts the pure engine half.)
    let again = report("contract/fields-clean.html", "fields-clean", &card);
    assert_eq!(clean, again);
}
