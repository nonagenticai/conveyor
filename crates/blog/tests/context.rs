//! B04.6 — a step returns identities and verdicts, and an over-budget prompt is refused.
//!
//! The rule is B08's (`prompt_over_budget`, refuse never truncate). This test proves the blog
//! side of it: the text never enters the step result, an over-budget input is refused, and the
//! step only succeeds after it has sliced the dossier down to the evidence it needs.

use conveyor_blog::Dossier;
use conveyor_blog::context::{ContextError, StepInput, prepare_step_input};
use conveyor_blog::merge::merge;
use conveyor_blog::slice::{claim_ids, slice};
use serde_json::json;

const DOSSIER: &str = r#"
[meta]
slug = "context"
title = "Context"

[[source]]
id = "goldratt-goal"

[[source.claim]]
text = "The goal of a plant is throughput, not local efficiency."
chapters = "ch. 12"
pages = "pp. 128-131"
quote = "an hour lost at the bottleneck is an hour lost for the entire system"
page = 130

[[source.claim]]
text = "Local optima do not compose into a global optimum."
chapters = "ch. 14"
pages = "pp. 140-142"
"#;

/// @verify=B04.6 — the step returns ids and verdicts; an over-budget prompt is refused.
#[test]
fn verify_step_returns_ids_and_prompt_refuses_over_budget() {
    let merged = merge(&[Dossier::parse_toml(DOSSIER).expect("fixture parses")]);
    let whole = merged.dossier.to_toml().expect("renders");
    // One byte under the whole: the whole is refused, and any real slice (one claim fewer)
    // fits. A half-size budget is wrong here because the shared `[meta]` dominates.
    let budget = whole.len() - 1;

    // The whole dossier is over budget: refused by name, never truncated.
    let refused = prepare_step_input(
        &StepInput {
            document_id: "01a00000-0000-7000-8000-000000000001".to_owned(),
            sha256: merged.dossier.sha256().expect("hashes"),
            text: whole.clone(),
        },
        budget,
        json!({"ok": true}),
    );
    assert_eq!(
        refused,
        Err(ContextError::PromptOverBudget {
            bytes: whole.len(),
            budget
        }),
        "an over-budget input is a typed refusal"
    );

    // After a slice, the same step succeeds — identity and verdicts only.
    let ids = claim_ids(&merged.dossier);
    let one =
        slice(&merged.dossier, std::slice::from_ref(&ids[0]), None).expect("a one-claim slice");
    let slice_text = one.dossier.to_toml().expect("renders");
    assert!(slice_text.len() <= budget, "the slice fits the budget");

    let result = prepare_step_input(
        &StepInput {
            document_id: "01a00000-0000-7000-8000-000000000002".to_owned(),
            sha256: one.dossier.sha256().expect("hashes"),
            text: slice_text,
        },
        budget,
        json!({"ok": true, "claims": 1}),
    )
    .expect("the sliced step succeeds");

    assert_eq!(result.document_id, "01a00000-0000-7000-8000-000000000002");
    assert_eq!(result.sha256, one.dossier.sha256().expect("hashes"));
    assert_eq!(result.verdicts["claims"], 1);
    // `StepResult` has no text field at all: the evidence cannot leak into the verdict.
}
