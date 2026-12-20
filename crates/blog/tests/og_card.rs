//! B09.5 — the social card is committed at the contract path and size: absent is `og.missing`,
//! a non-1200×630 card is `og.dimensions`, and a committed 1200×630 card passes.
//!
//! `@verify=B09.5` names [og_missing_and_dimensions].

#[path = "common/mod.rs"]
mod common;

use conveyor_blog::{ArticleInput, ArticleReport, check_article};

fn report(name: &str, slug: &str, card: Option<&[u8]>) -> ArticleReport {
    // Fixtures predate the unconditional research requirement; add a valid dossier path.
    let source = common::source(name).replacen(
        "sources: msp-5\n",
        &format!("sources: msp-5\nresearch: research/{slug}.toml\n"),
        1,
    );
    let vocabulary = common::vocabulary();
    check_article(
        ArticleInput {
            slug,
            source: source.as_str(),
            og_card_png: card,
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    )
}

#[test]
fn og_missing_and_dimensions() {
    let missing = report("contract/og-missing.html", "og-missing", None);
    assert_eq!(common::rules(&missing), vec!["og.missing"]);
    assert!(!missing.evidence.og.present);

    let bad = common::card("contract/og-1200x600.png");
    let dimensions = report(
        "contract/og-bad-dims.html",
        "og-bad-dims",
        Some(bad.as_slice()),
    );
    assert_eq!(common::rules(&dimensions), vec!["og.dimensions"]);
    assert_eq!(dimensions.evidence.og.width, Some(1200));
    assert_eq!(dimensions.evidence.og.height, Some(600));

    let good = common::clean_card();
    let clean = report("contract/og-clean.html", "og-clean", Some(good.as_slice()));
    assert!(
        !common::rules(&clean)
            .iter()
            .any(|rule| rule.starts_with("og.")),
        "a committed 1200×630 card must pass: {:?}",
        clean.findings
    );
    assert_eq!(clean.evidence.og.width, Some(1200));
    assert_eq!(clean.evidence.og.height, Some(630));
}
