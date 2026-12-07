//! B09.3 — labels come only from the pinned taxonomy and role map, and the vocabulary digests
//! are recorded while conveyor holds no copy of the vocabulary.
//!
//! `@verify=B09.3` names [unknown_label_refused_and_digests_recorded].

mod common;

use conveyor_blog::{ArticleInput, check_article, check_corpus};

#[test]
fn unknown_label_refused_and_digests_recorded() {
    let vocabulary = common::vocabulary();
    let card = common::clean_card();
    let source = common::source("contract/vocab-unknown.html");
    let report = check_article(
        ArticleInput {
            slug: "vocab-unknown",
            source: source.as_str(),
            og_card_png: Some(card.as_slice()),
        },
        &vocabulary,
    );

    for expected in [
        "vocab.unknown_topic",
        "vocab.unknown_role",
        "roles.too_many_primary",
        "vocab.unknown_stance",
    ] {
        assert_eq!(
            report
                .findings
                .iter()
                .filter(|finding| finding.rule == expected)
                .count(),
            1,
            "expected exactly one {expected}: {:?}",
            report.findings
        );
    }

    // The digests are recorded for the two files the scenario names, and are real sha256 hex.
    for key in ["taxonomy.json", "role-map.md"] {
        let digest = vocabulary.digests.get(key).expect("a recorded digest");
        assert_eq!(digest.len(), 64, "{key} digest length");
        assert!(
            digest.chars().all(|c| c.is_ascii_hexdigit()),
            "{key} digest"
        );
    }

    // conveyor holds no canonical vocabulary file — it reads the pin, never a vendored copy.
    let root = common::repo_root();
    assert!(!root.join("docs/blog/taxonomy.json").exists());
    assert!(!root.join("docs/blog/role-map.md").exists());
}

#[test]
fn a_vocabulary_change_is_a_corpus_migration() {
    let renamed = common::renamed_vocabulary();
    let article_a = common::source("corpus/article-a.html");
    let article_b = common::source("corpus/article-b.html");
    let report = check_corpus(
        &[
            ArticleInput {
                slug: "article-a",
                source: article_a.as_str(),
                og_card_png: None,
            },
            ArticleInput {
                slug: "article-b",
                source: article_b.as_str(),
                og_card_png: None,
            },
        ],
        &renamed,
    );

    assert!(report.affected.contains(&"article-a".to_string()));
    assert!(report.affected.contains(&"article-b".to_string()));
    for article in &report.articles {
        assert!(
            article
                .findings
                .iter()
                .any(|finding| finding.rule == "vocab.unknown_topic"),
            "{} must be named by the migration: {:?}",
            article.slug,
            article.findings
        );
    }
    // The evidence names the ref the snapshot was read at.
    assert_eq!(report.content_ref, renamed.content_ref);
    assert!(report.digests.contains_key("taxonomy.json"));
}
