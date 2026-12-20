//! B09.3 — labels come only from the pinned taxonomy and role map, and the vocabulary digests
//! are recorded while conveyor holds no copy of the vocabulary.
//!
//! `@verify=B09.3` names [unknown_label_refused_and_digests_recorded].

#[path = "common/mod.rs"]
mod common;

use conveyor_blog::{
    ArticleInput, Vocabulary, VocabularyInput, check_article, check_corpus, load_vocabulary,
};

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
            dossier_toml: None,
            dossier_present: true,
            sources_toml: None,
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

/// @verify=B09.7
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
                dossier_toml: None,
                dossier_present: true,
                sources_toml: None,
            },
            ArticleInput {
                slug: "article-b",
                source: article_b.as_str(),
                og_card_png: None,
                dossier_toml: None,
                dossier_present: true,
                sources_toml: None,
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

    // B09.7: conveyor still holds no taxonomy copy on the production path.
    assert!(!common::repo_root().join("docs/blog/taxonomy.json").exists());
}

#[test]
fn pinned_homepage_fixtures_match_the_content_ref() {
    // The fixtures ARE verbatim copies of the homepage files at the B01 pin, so their sha256 must
    // equal the digests recorded for commit e181075b3bc3. Any drift or edit fails here.
    let home = common::fixtures().join("homepage");
    let manifest = std::fs::read_to_string(home.join("PINNED.sha256")).expect("PINNED.sha256");
    assert!(
        manifest.contains("e181075b3bc3b1cce6c9fdb9193610d8a51f4afd"),
        "the manifest must name the pinned commit"
    );
    let mut checked = 0;
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (digest, name) = line.split_once("  ").expect("`<sha256>  <file>`");
        let bytes = std::fs::read(home.join(name)).expect("a pinned fixture");
        assert_eq!(
            conveyor_blog::sha256_hex(&bytes),
            digest,
            "{name} drifted from the pinned ref"
        );
        checked += 1;
    }
    assert_eq!(checked, 5, "five verbatim pinned files");
}

#[test]
fn production_holds_no_vocabulary_copy() {
    // The pinned files live under fixtures/ and are digest-checked there; the production path
    // (`docs/blog/<file>`) the loader would read must hold none of them.
    let blog = common::repo_root().join("docs/blog");
    for canonical in [
        "taxonomy.json",
        "role-map.md",
        "research-questions.md",
        "sources.toml",
    ] {
        assert!(
            !blog.join(canonical).exists(),
            "docs/blog/{canonical} must not exist"
        );
    }
    assert!(
        blog.join("fixtures/homepage/PINNED.sha256").is_file(),
        "the pinned fixtures carry their recorded digests"
    );
}

/// The vocabulary retains the `sources.toml` registry metadata (`kind`, `form`) per source id,
/// and a vocabulary stored before that field existed still deserializes.
#[test]
fn vocabulary_retains_source_kind_and_form_metadata() {
    let home = common::fixtures().join("homepage");
    let read = |name: &str| std::fs::read_to_string(home.join(name)).expect("read fixture");
    let sources = r#"
[paper-1]
id = "paper-1"
kind = "primary"
form = "paper"

[secondary-1]
id = "secondary-1"
kind = "secondary"
"#;
    let vocabulary = load_vocabulary(&VocabularyInput {
        content_ref: "test-pin".to_owned(),
        taxonomy_json: read("taxonomy-pinned.json"),
        role_map_md: read("role-map.md"),
        research_questions_md: read("research-questions.md"),
        sources_toml: sources.to_owned(),
        build_py: read("build.py"),
    })
    .expect("a vocabulary carrying source metadata loads");

    let paper = vocabulary
        .sources_metadata
        .get("paper-1")
        .expect("the paper source metadata");
    assert_eq!(paper.kind, Some(serde_json::json!("primary")));
    assert_eq!(paper.form, Some(serde_json::json!("paper")));
    let secondary = vocabulary
        .sources_metadata
        .get("secondary-1")
        .expect("the secondary source metadata");
    assert_eq!(secondary.kind, Some(serde_json::json!("secondary")));
    assert_eq!(secondary.form, None);
    assert_eq!(
        vocabulary.sources,
        ["paper-1".to_owned(), "secondary-1".to_owned()]
            .into_iter()
            .collect()
    );

    // A vocabulary serialized before `sources_metadata` existed deserializes: the field defaults
    // to empty while the source ids stay resolvable.
    let mut stored = serde_json::to_value(common::vocabulary()).expect("serialise the vocabulary");
    stored
        .as_object_mut()
        .expect("a vocabulary object")
        .remove("sources_metadata");
    let legacy: Vocabulary =
        serde_json::from_value(stored).expect("a stored vocabulary without metadata deserializes");
    assert!(legacy.sources_metadata.is_empty());
    assert!(legacy.sources.contains("msp-5"));
}
