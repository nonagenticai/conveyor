//! B04.6 — a producing step returns ids and verdicts, and an over-budget prompt is refused.
//!
//! Verify: B04.6 `verify_step_returns_ids_and_prompt_refuses_over_budget`
//! (`cargo nextest run -p conveyor-blog --test context`).
//!
//! **Scope of the over-budget claim.** `fit_prompt` is a pure mirror of the live prompt
//! compiler's rule (`crates/domain/src/prompt.rs`: characters, `measured > limit`, refusal code
//! `prompt_over_budget`, never truncation). This test proves the mirror and the step-payload
//! shape; it does **not** execute the live compiler. B01 wires the real compiler into the step
//! and B08 owns any budget change. (B04.7's differential is the separate oracle-agreement test.)

mod common;

use conveyor_blog::{
    Dossier, Meta, PROMPT_OVER_BUDGET, Source, SourceClaim, StepOutput, claim_ids, fit_prompt,
    merge_one, slice,
};

/// @verify=B04.6
#[test]
fn verify_step_returns_ids_and_prompt_refuses_over_budget() {
    let claims: Vec<SourceClaim> = (1..=20)
        .map(|index| SourceClaim {
            text: format!(
                "Claim number {index} carries enough prose to make the whole dossier over budget."
            ),
            chapters: format!("ch. {index}"),
            pages: format!("p. {index}"),
            quote: None,
            page: None,
        })
        .collect();
    let dossier = Dossier {
        meta: Some(Meta {
            slug: "b04-context".to_owned(),
            ..Meta::default()
        }),
        source: vec![Source {
            id: "goldratt-goal".to_owned(),
            claim: claims,
        }],
        ..Dossier::default()
    };

    let merged = merge_one(&dossier);

    // The step result carries only the document identity and verdicts — never the evidence body.
    let step = StepOutput::new(
        merged.document_id,
        merged.sha256.clone(),
        vec!["research_complete".to_owned()],
    );
    assert_eq!(step.document_id, merged.document_id);
    assert_eq!(step.sha256, merged.sha256);
    assert_eq!(step.verdicts, vec!["research_complete".to_owned()]);
    let serialized = serde_json::to_value(&step).expect("the step result serialises");
    let keys: Vec<&str> = serialized
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    let mut keys = keys;
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["document_id", "sha256", "verdicts"],
        "the step output has no field for evidence prose or TOML"
    );

    // Stuffing the whole dossier into the prompt is refused, never truncated.
    let all = claim_ids(&dossier);
    let sliced = slice(&dossier, &[all[0].stable_id.clone()], None).expect("a one-claim slice");
    let budget = sliced.toml.chars().count(); // fits the slice, not the whole dossier
    assert!(
        merged.toml.chars().count() > budget,
        "the whole dossier exceeds the budget"
    );
    let refusal = fit_prompt(&merged.toml, budget).expect_err("the whole dossier is over budget");
    assert_eq!(refusal.code, PROMPT_OVER_BUDGET);
    assert!(refusal.measured > refusal.limit);

    // The step succeeds only after it slices: the sliced prompt fits.
    assert!(
        fit_prompt(&sliced.toml, budget).is_ok(),
        "the sliced prompt fits the same budget"
    );
}
