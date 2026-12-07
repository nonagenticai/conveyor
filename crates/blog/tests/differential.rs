//! B04.7 — export round-trips, and the Rust verdict agrees with the site's checker on the same
//! bytes.
//!
//! `fixtures/valid.toml` is the real B-001 dossier as the site repository carries it;
//! `fixtures/invalid.toml` breaks the same three rules the site refuses. `expected.json` records
//! the verdicts `scripts/research.py:check_dossier` (the rule `blog_check.py --check` calls)
//! produced on these exact files on 2026-12-07; the test asserts the Rust validator agrees, so a
//! divergent rule fails here rather than in a published article.

use std::path::PathBuf;

use conveyor_blog::Dossier;
use conveyor_blog::export::{ExportClaim, ExportRows, export};
use conveyor_blog::merge::merge;
use conveyor_blog::validate::{ValidateInput, validate};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn expected() -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(fixture("expected.json")).expect("expected.json"))
        .expect("expected.json parses")
}

fn verdict(name: &str) -> bool {
    let text = std::fs::read_to_string(fixture(name)).expect("fixture reads");
    let dossier = Dossier::parse_toml(&text).expect("fixture parses");
    validate(&ValidateInput {
        dossier: &dossier,
        sources_registry: None,
        article: None,
    })
    .ok
}

/// @verify=B04.7 — export round-trips and the verdict agrees with the site checker.
#[test]
fn differential() {
    let expected = expected();
    for name in ["valid", "invalid"] {
        let want = expected[name]["ok"].as_bool().expect("recorded verdict");
        let got = verdict(&format!("{name}.toml"));
        assert_eq!(
            got, want,
            "{name}.toml: the Rust verdict must match the site's"
        );
    }

    // Export -> merge round-trips to the same stable ids and sha256.
    let text = std::fs::read_to_string(fixture("valid.toml")).expect("fixture reads");
    let parsed = Dossier::parse_toml(&text).expect("fixture parses");
    let merged = merge(&[parsed]);
    let exported = export(&ExportRows {
        meta: merged.dossier.meta.clone(),
        claims: merged
            .dossier
            .claims()
            .map(|(source_id, claim)| ExportClaim {
                source_id: source_id.to_owned(),
                claim: claim.clone(),
            })
            .collect(),
        artefacts: merged.dossier.artefact.clone(),
        open_questions: merged.dossier.open_question.clone(),
    })
    .expect("exports");
    let reimported = Dossier::parse_toml(&exported).expect("re-imports");
    let again = merge(&[reimported]);
    assert_eq!(
        again.dossier.sha256().expect("hashes"),
        merged.dossier.sha256().expect("hashes"),
        "export -> merge keeps the same sha256"
    );
    let ids = |dossier: &Dossier| -> Vec<String> {
        dossier
            .claims()
            .filter_map(|(_, claim)| claim.stable_id.clone())
            .collect()
    };
    assert_eq!(
        ids(&again.dossier),
        ids(&merged.dossier),
        "export -> merge keeps the same stable ids"
    );
}
