//! B09.6 — naming, URL and accessibility: a seven-word slug and a slug colliding with an
//! `I18N_PAGES` basename are both refused, and a conforming article's canonical URL is
//! `/blog/<slug>`.
//!
//! `@verify=B09.6` names [slug_words_and_i18n_collision].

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
}
