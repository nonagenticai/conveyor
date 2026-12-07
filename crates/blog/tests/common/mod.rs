//! Shared helpers for the B09 differential corpus tests.
//!
//! These tests read the committed corpus under `docs/blog/fixtures/` and the pinned homepage
//! vocabulary copies beside it. The Python oracle is the pinned `parse_manifest`; the Rust port
//! must equal it on the same bytes.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use conveyor_blog::{ArticleReport, Vocabulary, VocabularyInput, load_vocabulary};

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
