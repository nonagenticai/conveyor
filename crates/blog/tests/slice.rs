//! B04.5 — slice is minimal and refuses the whole dossier.
//!
//! Verify: B04.5 `verify_slice_is_minimal_and_refuses_whole_dossier`
//! (`cargo nextest run -p conveyor-blog --test slice`).

mod common;

use conveyor_blog::{
    Artefact, Dossier, Meta, OpenQuestion, SliceError, Source, SourceClaim, claim_ids, merge_one,
    slice,
};

/// @verify=B04.5
#[test]
fn verify_slice_is_minimal_and_refuses_whole_dossier() {
    let claims: Vec<SourceClaim> = (1..=12)
        .map(|index| SourceClaim {
            text: format!("Claim number {index}."),
            chapters: format!("ch. {index}"),
            pages: format!("p. {index}"),
            quote: None,
            page: None,
        })
        .collect();
    let mut dossier = Dossier {
        meta: Some(Meta {
            slug: "b04-slice".to_owned(),
            ..Meta::default()
        }),
        source: vec![Source {
            id: "goldratt-goal".to_owned(),
            claim: claims,
        }],
        artefact: Vec::new(),
        open_question: vec![OpenQuestion {
            text: "An open question the frontier beat needs.".to_owned(),
        }],
    };

    let all = claim_ids(&dossier);
    assert_eq!(all.len(), 12, "the dossier has twelve claims");
    let seventh = &all[6];
    // Attach the artefact to the seventh claim by its text (the pilot shape).
    dossier.artefact.push(Artefact {
        claim: seventh.text.clone(),
        kind: Some("repo_path".to_owned()),
        ref_: "nonagenticai/conveyor crates/blog/src/slice.rs".to_owned(),
        date: "2026-12-06".to_owned(),
        note: None,
    });
    // The artefact resolves to the existing claim, so the dossier still has twelve claims.
    assert_eq!(claim_ids(&dossier).len(), 12);

    let merged = merge_one(&dossier);
    let sliced = slice(&dossier, std::slice::from_ref(&seventh.stable_id), None).expect("a slice");

    // The slice contains the named claim and its artefact, and no other claim.
    assert_eq!(sliced.claim_ids, vec![seventh.stable_id.clone()]);
    assert_eq!(sliced.claims.len(), 1, "no other claim is in the slice");
    assert_eq!(sliced.claims[0].stable_id, seventh.stable_id);
    assert_eq!(
        sliced.artefacts.len(),
        1,
        "the claim's artefact is included"
    );
    assert_eq!(sliced.artefacts[0].claim, seventh.text);
    assert!(
        sliced
            .claims
            .iter()
            .all(|claim| claim.stable_id == seventh.stable_id),
        "the slice carries no other claim"
    );

    // Its identity differs from the dossier's.
    assert_ne!(sliced.sha256, merged.sha256, "the slice sha256 differs");
    assert_ne!(
        sliced.document_id, merged.document_id,
        "the slice document_id differs"
    );

    // Open questions are only for the frontier beat (or when named).
    assert!(
        sliced.open_questions.is_empty(),
        "a non-frontier slice has no open questions"
    );
    let frontier = slice(
        &dossier,
        std::slice::from_ref(&seventh.stable_id),
        Some("frontier"),
    )
    .expect("a frontier slice");
    assert_eq!(
        frontier.open_questions.len(),
        1,
        "the frontier beat receives the open questions"
    );

    // A request that names every claim is refused: that is the dossier, not a slice.
    let every: Vec<String> = claim_ids(&dossier)
        .into_iter()
        .map(|claim| claim.stable_id)
        .collect();
    assert_eq!(
        slice(&dossier, &every, None),
        Err(SliceError::CoversWholeDossier),
        "a slice covering the whole dossier is refused"
    );

    // An unknown id is refused too.
    assert!(matches!(
        slice(&dossier, &["c000000000000".to_owned()], None),
        Err(SliceError::UnknownClaimId(_))
    ));
}
