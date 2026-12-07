//! B04.5 — a slice is the minimal evidence and never the whole dossier.

use conveyor_blog::Dossier;
use conveyor_blog::merge::merge;
use conveyor_blog::slice::{SliceError, claim_ids, slice};

fn dossier() -> Dossier {
    let mut text = String::from(
        r#"
[meta]
slug = "twelve-claims"
title = "Twelve claims"

[[source]]
id = "goldratt-goal"
"#,
    );
    for index in 1..=12 {
        text.push_str(&format!(
            "\n[[source.claim]]\ntext = \"claim number {index}\"\nchapters = \"ch. {index}\"\n\
             pages = \"pp. {index}-{index}\"\n"
        ));
    }
    text.push_str(
        "\n[[artefact]]\nclaim = \"claim number 7\"\nkind = \"migration\"\n\
         ref = \"crates/store/migrations/0007.sql\"\ndate = \"2026-12-07\"\n",
    );
    Dossier::parse_toml(&text).expect("fixture parses")
}

/// @verify=B04.5 — a slice is minimal and the whole dossier is refused.
#[test]
fn verify_slice_is_minimal_and_refuses_whole_dossier() {
    let merged = merge(&[dossier()]);
    let all = claim_ids(&merged.dossier);
    assert_eq!(all.len(), 12, "twelve claims");
    let seventh = all[6].clone();

    let out =
        slice(&merged.dossier, std::slice::from_ref(&seventh), None).expect("a one-claim slice");
    let selected: Vec<String> = out
        .dossier
        .claims()
        .filter_map(|(_, claim)| claim.stable_id.clone())
        .collect();
    assert_eq!(selected, vec![seventh.clone()], "only the named claim");
    assert_eq!(
        out.dossier.artefact.len(),
        1,
        "the claim's artefact travels with it"
    );
    assert_eq!(out.dossier.artefact[0].claim, seventh);
    assert!(
        out.dossier.sha256().expect("hashes") != merged.dossier.sha256().expect("hashes"),
        "the slice's sha256 differs from the dossier's"
    );
    assert!(
        out.dossier.to_toml().expect("renders") != merged.dossier.to_toml().expect("renders"),
        "the slice's bytes differ from the dossier's"
    );

    let refused = slice(&merged.dossier, &all, None);
    assert_eq!(
        refused,
        Err(SliceError::CoversWholeDossier),
        "every claim is not a slice"
    );
}
