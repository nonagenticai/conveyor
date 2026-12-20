//! B09.6 — naming, URL and accessibility: a seven-word slug and a slug colliding with an
//! `I18N_PAGES` basename are both refused; a conforming article is served at `/blog/<slug>` with
//! the required classes and WCAG AA contrast.
//!
//! `@verify=B09.6` names [slug_words_and_i18n_collision].

#[path = "common/mod.rs"]
mod common;

use conveyor_blog::{ArticleInput, ArticleReport, check_article, contrast_ratio};

fn report(name: &str, slug: &str, card: &[u8]) -> ArticleReport {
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
            og_card_png: Some(card),
            dossier_toml: Some(common::CLEAN_DOSSIER),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    )
}

#[test]
fn slug_words_and_i18n_collision() {
    let card = common::clean_card();

    let seven = "one-two-three-four-five-six-seven";
    let long = report("contract/slug-long.html", seven, &card);
    assert_eq!(common::rules(&long), vec!["slug.words"]);
    assert_eq!(long.evidence.slug.words, 7);

    let collision = report("contract/slug-i18n.html", "index", &card);
    assert_eq!(common::rules(&collision), vec!["slug.i18n_collision"]);
    assert!(collision.evidence.slug.i18n_collision);

    let clean = report("contract/fields-clean.html", "fields-clean", &card);
    assert!(clean.evidence.slug.kebab);
    assert_eq!(clean.evidence.canonical_url, "/blog/fields-clean");
    assert!(!clean.evidence.slug.i18n_collision);
    // Then (B09.6): "a conforming article is served at /blog/<slug> with the required classes and
    // WCAG AA". The required classes are present and the a11y verdict is clean.
    assert_eq!(
        clean
            .evidence
            .field_verdicts
            .get("a11y")
            .map(String::as_str),
        Some("ok"),
        "the conforming article reuses the shell and classes: {:?}",
        clean.findings
    );
}

#[test]
fn required_classes_and_wcag_contrast() {
    let card = common::clean_card();
    let vocabulary = common::vocabulary();

    // Removing a required class is refused: the article may not invent its own layout.
    let mut source = common::source("contract/fields-clean.html");
    source = source.replace("class=\"lede measure\"", "class=\"measure\"");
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
            .filter(|finding| finding.rule == "a11y.classes")
            .count(),
        1,
        "{:?}",
        report.findings
    );

    // The WCAG AA computation itself: black on white is 21:1; #767676 on white passes 4.5:1;
    // #999999 on white does not. (The site-wide text/background pair is in /site.css — B07's
    // `make verify` gate; see #1721.)
    let max = contrast_ratio("#ffffff", "#000000").expect("a hex pair");
    assert!(
        (max - 21.0).abs() < 0.01,
        "black on white is 21:1, got {max}"
    );
    let aa = contrast_ratio("#767676", "#ffffff").expect("a hex pair");
    assert!(aa >= 4.5, "#767676 on white must pass AA, got {aa}");
    let low = contrast_ratio("#999999", "#ffffff").expect("a hex pair");
    assert!(low < 4.5, "#999999 on white must fail AA, got {low}");
    assert!(contrast_ratio("not-a-colour", "#ffffff").is_none());
}
