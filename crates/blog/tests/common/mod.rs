//! Shared helpers for the B09 differential corpus tests.
//!
//! These tests read the committed corpus under `docs/blog/fixtures/` and the pinned homepage
//! vocabulary copies beside it. The Python oracle is the pinned `parse_manifest`; the Rust port
//! must equal it on the same bytes.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use conveyor_blog::{
    ArticleReport, CheckInput, CheckReport, Vocabulary, VocabularyInput, check, load_vocabulary,
    parse_manifest,
};

/// The repository root (`crates/blog/../..`).
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The committed fixture corpus root.
pub fn fixtures() -> PathBuf {
    repo_root().join("docs/blog/fixtures")
}

/// Read one fixture by its path under `docs/blog/fixtures/`.
pub fn source(relative: &str) -> String {
    std::fs::read_to_string(fixtures().join(relative)).expect("read a fixture")
}

/// Read one fixture's bytes (for the PNG cards).
pub fn card(relative: &str) -> Vec<u8> {
    std::fs::read(fixtures().join(relative)).expect("read a fixture")
}

/// The conforming 1200×630 card, supplied wherever an article declares a matching `og-slug`.
pub fn clean_card() -> Vec<u8> {
    card("contract/og-1200x630.png")
}

/// Build a [`Vocabulary`] from the pinned homepage fixture with the given taxonomy file.
fn build_vocabulary(taxonomy: &Path) -> Vocabulary {
    let home = fixtures().join("homepage");
    let read = |path: &Path| std::fs::read_to_string(path).expect("read a vocabulary fixture");
    let input = VocabularyInput {
        content_ref: "e181075b3bc3b1cce6c9fdb9193610d8a51f4afd".to_string(),
        taxonomy_json: read(taxonomy),
        role_map_md: read(&home.join("role-map.md")),
        research_questions_md: read(&home.join("research-questions.md")),
        sources_toml: read(&home.join("sources.toml")),
        build_py: read(&home.join("build.py")),
    };
    load_vocabulary(&input).expect("the pinned vocabulary loads")
}

/// The pinned vocabulary (taxonomy at the B01 pin).
pub fn vocabulary() -> Vocabulary {
    build_vocabulary(&fixtures().join("homepage/taxonomy-pinned.json"))
}

/// The renamed-taxonomy snapshot for the B09.7 migration report.
pub fn renamed_vocabulary() -> Vocabulary {
    build_vocabulary(&fixtures().join("taxonomy-renamed.json"))
}

/// A clean dossier matching the `contract/fields-clean.html` manifest (sources: msp-5,
/// rqs: RQ-2:complicates) and its `(msp-5, ch. 4, pp. 61–74)` citation. Tests that add a valid
/// `research:` path to an isolated fixture supply these bytes so the dossier checks run and pass.
pub const CLEAN_DOSSIER: &str = r#"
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

/// The rule ids a report carries, in order.
pub fn rules(report: &ArticleReport) -> Vec<&str> {
    report
        .findings
        .iter()
        .map(|finding| finding.rule.as_str())
        .collect()
}

/// Every `.html` fixture under `contract/` and `corpus/`, sorted.
pub fn all_articles() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for directory in ["contract", "corpus"] {
        let dir = fixtures().join(directory);
        let mut here: Vec<PathBuf> = std::fs::read_dir(&dir)
            .expect("read a fixture directory")
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("html"))
            .collect();
        here.sort();
        paths.extend(here);
    }
    paths
}

/// The OG dir the refreshed check_article oracle reads, seeded as the review gate's `og_cards`
/// input: a card for every fixture whose declared `og-slug` matches its slug, except the
/// deliberately-missing one.
pub fn corpus_og_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("b06-parity-og-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the OG temp dir");
    let card = card("contract/og-1200x630.png");
    for path in all_articles() {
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

/// Build the `blog.check` input for one corpus fixture, resolving a `research:` dossier path
/// relative to the fixture docs/blog root (`docs/blog/fixtures/homepage`). When the manifest
/// names no dossier, or the dossier is absent, the dossier inputs stay `None`/`false`.
pub fn check_fixture_input(path: &Path) -> CheckInput {
    let slug = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .expect("a fixture stem")
        .to_string();
    let source = std::fs::read_to_string(path).expect("read a fixture");
    let home = fixtures().join("homepage");
    let mut dossier_toml = None;
    let mut dossier_present = false;
    let mut sources_toml = None;
    if let Some(parsed) = parse_manifest(&source)
        && let Some(relative) = parsed.fields.get("research")
    {
        let relative = relative.trim();
        if !relative.is_empty() {
            let dossier_path = home.join(relative);
            if dossier_path.is_file() {
                dossier_toml =
                    Some(std::fs::read_to_string(&dossier_path).expect("read the dossier TOML"));
                dossier_present = true;
                sources_toml = Some(
                    std::fs::read_to_string(home.join("sources.toml"))
                        .expect("read the fixture sources.toml"),
                );
            }
        }
    }
    let og_cards = if slug == "og-missing" {
        Vec::new()
    } else {
        vec![format!("blog-{slug}")]
    };
    CheckInput {
        slug,
        source,
        og_cards,
        dossier_toml,
        dossier_present,
        sources_toml,
    }
}

/// Run the Rust `blog.check` over one corpus fixture with its dossier inputs resolved.
pub fn check_fixture(path: &Path, vocabulary: &Vocabulary) -> CheckReport {
    check(&check_fixture_input(path), vocabulary)
}

/// The refreshed differential oracle and the fixture home/OG directory it reads.
pub struct Oracle {
    pub oracle: PathBuf,
    pub home: PathBuf,
    pub og_dir: PathBuf,
}

impl Oracle {
    /// Prepare the oracle paths and the seeded OG directory for one test invocation.
    pub fn new(tag: &str) -> Self {
        Self {
            oracle: fixtures().join("differential/blog_check_article_oracle.py"),
            home: fixtures().join("homepage"),
            og_dir: corpus_og_dir(tag),
        }
    }

    /// Run the oracle on one fixture: `[level, slug, msg]` findings.
    pub fn findings(&self, fixture: &Path) -> Vec<(String, String, String)> {
        let output = Command::new("python3")
            .arg("-I")
            .arg(&self.oracle)
            .arg(fixture)
            .arg("--home")
            .arg(&self.home)
            .arg("--og-dir")
            .arg(&self.og_dir)
            .arg("--research-root")
            .arg(&self.home)
            .output()
            .expect("run the refreshed check_article oracle");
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
}

/// Run the pinned `parse_manifest` oracle on a fixture and return its JSON document.
pub fn python_parse(path: &Path) -> serde_json::Value {
    let oracle = fixtures().join("differential/blog_check_oracle.py");
    let output = Command::new("python3")
        .arg("-I")
        .arg(&oracle)
        .arg(path)
        .output()
        .expect("run the pinned parse_manifest oracle");
    assert!(
        output.status.success(),
        "the oracle failed on {}:\n{}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("the oracle emits JSON")
}
