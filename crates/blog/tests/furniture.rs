//! B09.4 — furniture is build-generated from manifest dates, never authored, and the build is
//! deterministic: the engine reads no clock source, so two builds are byte-identical.
//!
//! `@verify=B09.4` names [authored_furniture_refused_and_build_deterministic].

#[path = "common/mod.rs"]
mod common;

use conveyor_blog::{ArticleInput, ArticleReport, check_article};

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

    // Then (B09.4): "the build's byline uses published/updated only; two builds at different
    // clock values are byte-identical". The engine is pure, so two builds must be byte-identical,
    // and it must read no clock source at all — a fact this test fails on if one is ever added.
    let first = serde_json::to_vec(&report("contract/fields-clean.html", "fields-clean", &card))
        .expect("serialize the report");
    let second = serde_json::to_vec(&report("contract/fields-clean.html", "fields-clean", &card))
        .expect("serialize the report");
    assert_eq!(first, second, "two builds must be byte-identical");

    // Prove the builder path takes no clock source: scan the engine's own source for every clock
    // API. Any hit makes this assertion fail, which is the point — a second-granularity clock leak
    // would otherwise pass the byte-equality check above.
    let source_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(&source_dir).expect("read the engine source") {
        let path = entry.expect("a source entry").path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read a source file");
        for clock in [
            "SystemTime",
            "Instant::now",
            "Utc::now",
            "Local::now",
            "SOURCE_DATE_EPOCH",
            "std::env",
        ] {
            assert!(
                !text.contains(clock),
                "{} reads a clock source ({clock}); the build would not be byte-deterministic",
                path.display()
            );
        }
    }

    // And no build-clock field can leak into the evidence at all.
    let serialized = String::from_utf8(first).expect("utf-8");
    for field in ["generated_at", "build_time", "timestamp"] {
        assert!(
            !serialized.contains(field),
            "the evidence carries a build clock field: {field}"
        );
    }
}
