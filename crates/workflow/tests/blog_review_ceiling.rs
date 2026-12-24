//! `@verify=BR.8 @verify=BR.9 @verify=BR.10` — the review sentence ceiling fits a legitimate
//! origins article, still refuses above the ceiling, matches the seeded loop, and the verifier
//! prompt separates a non-factual sentence from an unsupported conveyor claim.

use std::path::PathBuf;

use conveyor_blog::{ClaimState, SentenceMapping};
use conveyor_workflow::blog_review::{
    ReviewPlanIn, ReviewPlanResult, SENTENCE_CAP, VERIFIER_SYSTEM, VERIFIER_USER,
    review_definition, review_plan,
};
use conveyor_workflow::definition::Definition;

fn unresolved(count: usize) -> Vec<SentenceMapping> {
    (1..=count)
        .map(|index| SentenceMapping {
            text: format!("Unresolved sentence {index}."),
            state: ClaimState::Unresolved,
            claim_id: None,
            artefact: None,
            candidates: Vec::new(),
            reason: None,
        })
        .collect()
}

/// `@verify=BR.8`
#[test]
fn review_plan_accepts_a_full_origins_article() {
    let sentences = unresolved(55);
    let plan = review_plan(&ReviewPlanIn {
        sentences,
        cleared: Vec::new(),
    });
    match plan {
        ReviewPlanResult::Plan { items, count } => {
            assert_eq!(count, 55, "all 55 sentences are planned in one run");
            assert_eq!(items.len(), 55);
            assert_eq!(items[0].id, "sentence-1");
            assert_eq!(items[54].id, "sentence-55");
        }
        other => panic!("a 55-sentence origins draft must not need split: {other:?}"),
    }
}

/// `@verify=BR.9`
#[test]
fn review_plan_refuses_above_ceiling_and_seed_matches() {
    let cap = SENTENCE_CAP as usize;
    assert!(cap >= 55, "the ceiling fits a legitimate origins article");
    match review_plan(&ReviewPlanIn {
        sentences: unresolved(cap),
        cleared: Vec::new(),
    }) {
        ReviewPlanResult::Plan { count, .. } => assert_eq!(count, cap),
        other => panic!("exactly the ceiling is a plan: {other:?}"),
    }
    let overflow = review_plan(&ReviewPlanIn {
        sentences: unresolved(cap + 2),
        cleared: Vec::new(),
    });
    match overflow {
        ReviewPlanResult::NeedsSplit { sentences } => {
            assert_eq!(sentences.len(), 2, "only the overflow sentences are named");
            assert_eq!(sentences[0], format!("Unresolved sentence {}.", cap + 1));
            assert_eq!(sentences[1], format!("Unresolved sentence {}.", cap + 2));
        }
        other => panic!("above the ceiling refuses: {other:?}"),
    }

    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == "blog.review")
        .expect("blog.review is seeded")
        .definition
        .clone();
    let seeded_loop = seeded
        .node("sentences")
        .expect("the seeded review declares the sentences loop");
    assert_eq!(
        seeded_loop.max_iterations,
        Some(SENTENCE_CAP),
        "the seeded review loop uses the same ceiling"
    );
    let rust_definition = review_definition();
    let rust_loop = rust_definition
        .node("sentences")
        .expect("the review builder declares the sentences loop");
    assert_eq!(rust_loop.max_iterations, Some(SENTENCE_CAP));
}

/// `@verify=B023R.2` — the verifier prompt (Rust builder and seeded workflow) explicitly
/// classifies the live B-023 non-claim families as pass/not_a_claim and keeps unsupported
/// conveyor claims failing.
#[test]
fn verifier_prompt_classifies_non_claims_clearly() {
    let markers = [
        "definition or paraphrase attributed to a cited external source",
        "manufacturing, gemba, kaizen, a physical board or the lean literature",
        "general principle, argument, synthesis, transition, conclusion or recommendation",
        "hypothesis or falsifier statement",
        "discussion of an open question",
        "not yet measured, unproven or unevidenced",
        "no candidate dated artefact supports it",
        "fail or unverifiable",
    ];
    for marker in markers {
        assert!(
            VERIFIER_SYSTEM.contains(marker),
            "the Rust verifier system prompt is missing {marker:?}: {VERIFIER_SYSTEM}"
        );
    }
    for marker in [
        "definition attributed to an external source",
        "manufacturing/gemba/lean",
        "argument, synthesis, transition, recommendation, hypothesis, falsifier, open-question discussion",
        "statement that something is not yet measured",
    ] {
        assert!(
            VERIFIER_USER.contains(marker),
            "the Rust verifier user prompt is missing {marker:?}: {VERIFIER_USER}"
        );
    }

    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == "blog.review")
        .expect("blog.review is seeded")
        .definition
        .clone();
    let verify = seeded
        .node("verify")
        .expect("the seeded review declares verify");
    let messages = &verify
        .input_template
        .as_ref()
        .expect("verify input template")["messages"];
    let system = messages[0]["content"]
        .as_str()
        .expect("verify system content");
    let user = messages[1]["content"]
        .as_str()
        .expect("verify user content");
    for marker in markers {
        assert!(
            system.contains(marker),
            "the seeded verifier system is missing {marker:?}: {system}"
        );
    }
    for marker in [
        "definition attributed to an external source",
        "manufacturing/gemba/lean",
        "argument, synthesis, transition, recommendation, hypothesis, falsifier, open-question discussion",
        "statement that something is not yet measured",
    ] {
        assert!(
            user.contains(marker),
            "the seeded verifier user is missing {marker:?}: {user}"
        );
    }
}

/// `@verify=BR.10`
#[test]
fn verifier_prompt_distinguishes_non_claims() {
    for marker in [
        "no factual claim about conveyor",
        "not_a_claim",
        "no candidate dated artefact supports it",
        "fail or unverifiable",
    ] {
        assert!(
            VERIFIER_SYSTEM.contains(marker),
            "the Rust verifier prompt is missing {marker:?}: {VERIFIER_SYSTEM}"
        );
    }

    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: Definition,
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the workflow seed parses");
    let seeded = envelope
        .workflows
        .iter()
        .find(|spec| spec.key == "blog.review")
        .expect("blog.review is seeded")
        .definition
        .clone();
    let verify = seeded
        .node("verify")
        .expect("the seeded review declares verify");
    let system = verify
        .input_template
        .as_ref()
        .expect("verify input template")["messages"][0]["content"]
        .as_str()
        .expect("verify system content");
    for marker in [
        "no factual claim about conveyor",
        "not_a_claim",
        "no candidate dated artefact supports it",
        "fail or unverifiable",
    ] {
        assert!(
            system.contains(marker),
            "the seeded verifier system is missing {marker:?}: {system}"
        );
    }
}
