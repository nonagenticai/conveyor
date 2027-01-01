//! B-023 prompt contract: synthesiser per-sentence citations, design/requirement attribution and
//! the seeded catalogue mirror.

use std::path::PathBuf;

use conveyor_blog::{ClaimState, SentenceMapping};
use conveyor_workflow::blog::{SYNTHESISER_SYSTEM, WRITER_SYSTEM, divergent_authoring_definition};
use conveyor_workflow::blog_review::{
    EDITOR_SYSTEM, EDITOR_USER, FIXER_SYSTEM, FIXER_USER, ReviewPlanIn, ReviewPlanResult,
    VERIFIER_SYSTEM, VERIFIER_USER, review_definition, review_plan,
};
use conveyor_workflow::definition::Definition;

fn seeded_definition(key: &str) -> Definition {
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
    envelope
        .workflows
        .into_iter()
        .find(|spec| spec.key == key)
        .unwrap_or_else(|| panic!("{key} is seeded"))
        .definition
}

fn prompt(definition: &Definition, node: &str, message: usize) -> String {
    definition
        .node(node)
        .and_then(|node| node.input_template.as_ref())
        .and_then(|template| template["messages"][message]["content"].as_str())
        .unwrap_or_else(|| panic!("{node} message {message}"))
        .to_owned()
}

/// @verify=B023SYNTH.1
#[test]
fn synthesise_prompt_requires_per_sentence_citations_and_design_attribution() {
    let markers = [
        "Attach a citation marker to EVERY external or classical assertion sentence",
        "one citation at the start of a paragraph does not cover later uncited sentences",
        "CITATION COVERAGE RULE",
        "Every conveyor sentence drawn from a design/requirement-only slice MUST carry design/requirement attribution",
        "presence is a computed read",
        "the stream adds",
        "the board reflects run state",
        "are sound as architecture",
    ];
    for marker in markers {
        assert!(
            SYNTHESISER_SYSTEM.contains(marker),
            "SYNTHESISER_SYSTEM misses {marker:?}"
        );
    }
    assert!(
        !SYNTHESISER_SYSTEM
            .contains("Attach each citation marker to the sentence or paragraph that discusses that source's idea"),
        "the paragraph-level permission is removed"
    );
    assert!(
        WRITER_SYSTEM.contains("Every conveyor sentence drawn from a design/requirement-only slice MUST carry design/requirement attribution"),
        "WRITER_SYSTEM carries the design-attribution rule"
    );
    let seeded = seeded_definition("blog.divergent_authoring");
    let seeded_system = prompt(&seeded, "synthesise", 0);
    for marker in markers {
        assert!(
            seeded_system.contains(marker),
            "seeded synthesiser system misses {marker:?}"
        );
    }
    assert!(
        !seeded_system.contains("sentence or paragraph that discusses that source's idea"),
        "the seeded synthesiser removes the paragraph-level permission"
    );
}

/// @verify=B023SYNTH.2
#[test]
fn review_prompt_contract_and_seed_mirror_multi_beat() {
    for marker in [
        "Repair EVERY failing sentence/check finding listed for this beat, not only the first",
        "never return the current beat text unchanged",
        "review_fix_no_progress",
        "presence is a computed read",
        "CITATION COVERAGE FIX RULE",
    ] {
        assert!(
            FIXER_SYSTEM.contains(marker),
            "FIXER_SYSTEM misses {marker:?}"
        );
    }
    for marker in [
        "All failures recorded for this beat",
        "Repair EVERY failing sentence or check finding listed for this beat",
        "review_fix_no_progress",
        "CITATION COVERAGE FIX RULE",
    ] {
        assert!(FIXER_USER.contains(marker), "FIXER_USER misses {marker:?}");
    }
    for (label, prompt) in [
        ("EDITOR_SYSTEM", EDITOR_SYSTEM),
        ("VERIFIER_SYSTEM", VERIFIER_SYSTEM),
        ("VERIFIER_USER", VERIFIER_USER),
    ] {
        assert!(
            prompt.contains("every failing beat")
                || prompt.contains("every failing sentence")
                || prompt.contains("every uncited or unbuilt sentence")
                || prompt.contains("each uncited external/classical assertion")
                || prompt.contains("Judge every sentence individually"),
            "{label} addresses every failing sentence"
        );
        assert!(
            prompt.contains("design") && prompt.contains("built"),
            "{label} keeps the design/requirement attribution contract"
        );
    }
    let seeded_review = seeded_definition("blog.review");
    let rust_review = review_definition();
    assert_eq!(
        seeded_review, rust_review,
        "the seeded blog.review mirrors the Rust builder"
    );
    let seeded_authoring = seeded_definition("blog.divergent_authoring");
    assert_eq!(
        seeded_authoring,
        divergent_authoring_definition(),
        "the seeded blog.divergent_authoring mirrors the Rust builder"
    );
    let seeded_fix = prompt(&seeded_review, "fix1", 1);
    assert!(
        seeded_fix.contains("All failures recorded for this beat")
            && seeded_fix.contains("Repair EVERY failing sentence"),
        "the seeded fixer prompt carries the per-beat failure list: {seeded_fix}"
    );
    assert!(
        seeded_review
            .node("fixloop1")
            .is_some_and(|node| node.kind == conveyor_workflow::definition::NodeKindTag::Loop),
        "the seeded review carries the per-beat fixer loop"
    );
}

/// `@verify=B023RW.1` — the fixer prompts never hard-code a source id, URL or section example;
/// they instruct the fixer to copy the exact source id and locator from the Dossier slice's
/// declared claim, and the seeded `blog.review` mirrors the Rust builder.
#[test]
fn fixer_prompt_copies_exact_slice_source_and_seed_mirrors() {
    for (label, prompt) in [("FIXER_SYSTEM", FIXER_SYSTEM), ("FIXER_USER", FIXER_USER)] {
        for forbidden in [
            "imai-gemba-kaizen",
            "www.lean.org",
            "visual-management",
            "https://web.archive.org/web/20261124070813/",
            "lean.org/lexicon-terms",
        ] {
            assert!(
                !prompt.contains(forbidden),
                "{label} hard-codes a source/URL example {forbidden:?}: {prompt}"
            );
        }
        assert!(
            prompt.contains(
                "Copy the exact source id and locator from the Dossier slice's declared [[source]] claim"
            ) || prompt.contains(
                "copy the exact source id and locator the Dossier slice records"
            ),
            "{label} must instruct copying the exact source id and locator from the slice: {prompt}"
        );
        assert!(
            prompt.contains("never hard-code") || prompt.contains("Never hard-code"),
            "{label} forbids hard-coding a locator: {prompt}"
        );
    }
    let seeded = seeded_definition("blog.review");
    assert_eq!(
        seeded,
        review_definition(),
        "the seeded blog.review mirrors the Rust builder after the prompt change"
    );
    for id in ["fix1", "fix2", "fix3"] {
        for message in [0usize, 1] {
            let content = prompt(&seeded, id, message);
            for forbidden in [
                "imai-gemba-kaizen",
                "www.lean.org",
                "visual-management",
                "lean.org/lexicon-terms",
            ] {
                assert!(
                    !content.contains(forbidden),
                    "seeded {id} message {message} hard-codes {forbidden:?}: {content}"
                );
            }
            assert!(
                content.contains("WORD BAND RULE"),
                "seeded {id} message {message} carries the word-band rule"
            );
        }
    }
}

/// `@verify=B023RL.5` — the fixer prompts forbid attaching a citation to an unsupported general
/// claim (`claim_not_grounded`) and require rewriting it as design-attributed/recommendation or
/// removing the unsupported external assertion; the seeded blog.review mirrors the Rust builder.
#[test]
fn fixer_prompt_forbids_citing_unsupported_general_claim() {
    for (label, prompt) in [("FIXER_SYSTEM", FIXER_SYSTEM), ("FIXER_USER", FIXER_USER)] {
        for marker in [
            "GROUNDING RULE",
            "claim_not_grounded",
            "only cite a claim where the sentence is actually supported by the capture/claim text",
            "general principle",
            "design-attributed statement or a recommendation",
            "remove the unsupported external assertion",
        ] {
            assert!(
                prompt.contains(marker),
                "{label} misses {marker:?}: {prompt}"
            );
        }
        assert!(
            prompt.contains("never attach a citation")
                || prompt.contains("Never attach a citation"),
            "{label} forbids attaching a citation to an unsupported claim: {prompt}"
        );
    }
    let seeded = seeded_definition("blog.review");
    assert_eq!(
        seeded,
        review_definition(),
        "the seeded blog.review mirrors the Rust builder after the fixer prompt change"
    );
    for id in ["fix1", "fix2", "fix3"] {
        for message in [0usize, 1] {
            let content = prompt(&seeded, id, message);
            assert!(
                content.contains("claim_not_grounded")
                    && content
                        .contains("only cite a claim where the sentence is actually supported"),
                "seeded {id} message {message} carries the grounding rule: {content}"
            );
        }
    }
}

/// `@verify=B023RUN3.8` — the editor passes only sentences word for word in the list its own
/// round's claim map confirmed.
#[test]
fn editor_prompt_passes_attributed_dossier_claims() {
    for marker in [
        "Dossier claim rule:",
        "only when it is identical, word for word, to a sentence in that list",
        "including every clause after a semicolon",
        "never fail status_fidelity on a listed sentence",
        "A sentence with a missing, added or changed word is not in the list and does not qualify, whatever marker or attribution it carries",
        "when the list is 'none', no sentence qualifies",
        "there is no presence table",
    ] {
        assert!(
            EDITOR_SYSTEM.contains(marker),
            "EDITOR_SYSTEM misses {marker:?}"
        );
    }
    assert!(EDITOR_USER.contains("Sentences confirmed as attributed dossier claims"));
    let seeded = seeded_definition("blog.review");
    assert_eq!(seeded, review_definition(), "the seed mirrors the builder");
    for (editor, claim_map) in [
        ("editor", "claim_map"),
        ("editor1", "claim_map1"),
        ("editor2", "claim_map2"),
        ("editor3", "claim_map3"),
    ] {
        let user = prompt(&seeded, editor, 1);
        assert!(
            user.contains(&format!("{{{{nodes.{claim_map}.output.verbatim_claims}}}}"))
                && !user.contains("__VERBATIM__"),
            "{editor} reads {claim_map}: {user}"
        );
    }
}

/// `@verify=B023RUN3.9` — in the classical beat the fixer deletes or cites; it is no longer offered
/// a rewrite the citation gate refuses, nor told that a beat may not get shorter. The article
/// minimum stays.
#[test]
fn fixer_prompt_allows_deletion_and_drops_classical_softening() {
    for (label, prompt) in [("FIXER_SYSTEM", FIXER_SYSTEM), ("FIXER_USER", FIXER_USER)] {
        for marker in [
            "Outside the classical beat, when a sentence is",
            "In the classical beat neither rewrite clears the failure",
            "delete the unsupported sentence, or replace it with a faithful paraphrase",
            "or delete it when the slice cannot support it",
            "review_fix_word_shrink",
        ] {
            assert!(prompt.contains(marker), "{label} misses {marker:?}");
        }
        for dropped in ["keep the beat at least as long", "remove/soften"] {
            assert!(!prompt.contains(dropped), "{label} still says {dropped:?}");
        }
    }
}

/// `@verify=B023RUN3.14` — every fixer round measures the budget from the inputs the guard uses and
/// shows the fixer its own beat's share.
#[test]
fn every_fixer_round_shows_the_word_budget() {
    let seeded = seeded_definition("blog.review");
    assert_eq!(seeded, review_definition(), "the seed mirrors the builder");
    for round in 1..=3 {
        let user = prompt(&seeded, &format!("fix{round}"), 1);
        assert!(
            user.contains(&format!(
                "Word budget for this beat: {{{{loops.fixloop{round}.item.word_budget_text}}}}"
            )),
            "fix{round}: {user}"
        );
        let input = |node: &str| {
            seeded
                .node(&format!("{node}{round}"))
                .and_then(|node| node.input_template.clone())
                .expect("an input template")
        };
        let (target, apply) = (input("target"), input("apply"));
        for field in ["contract", "vocabulary", "questions", "sections"] {
            assert_eq!(target[field], apply[field], "round {round} {field}");
        }
    }
    assert!(FIXER_SYSTEM.contains("no more words than the Word budget in the user message"));
}

/// `@verify=B023RUN3.17` — the verifier sees the phrase the deterministic check matched.
#[test]
fn the_verifier_receives_the_matched_phrase() {
    let mapping = SentenceMapping {
        text: "Define a measurement plan before the design is deployed.".to_owned(),
        state: ClaimState::Unresolved,
        claim_id: None,
        artefact: None,
        candidates: Vec::new(),
        reason: Some("built_phrase_in_plan: matched phrase \"is deployed\"".to_owned()),
    };
    let ReviewPlanResult::Plan { items, .. } = review_plan(&ReviewPlanIn {
        sentences: vec![mapping],
        cleared: Vec::new(),
    }) else {
        panic!("one sentence is planned");
    };
    assert!(
        items[0]
            .candidates_text
            .contains("matched phrase \"is deployed\"")
    );
    assert!(VERIFIER_USER.contains("{{loops.sentences.item.candidates_text}}"));
}

/// `@verify=B023ED.1` — every editor node asks for every failing sentence in one pass.
#[test]
fn editor_prompt_asks_for_every_failing_sentence() {
    let seeded = seeded_definition("blog.review");
    assert_eq!(seeded, review_definition(), "the seed mirrors the builder");
    assert_eq!(conveyor_workflow::blog_review::MAX_ATTEMPTS, 3);
    for editor in ["editor", "editor1", "editor2", "editor3"] {
        let system = prompt(&seeded, editor, 0);
        for marker in [
            "report every one of them in this one pass",
            "`failures` lists every failing sentence in the article, each once with its own row and reason",
            "A verdict or a listed failure without a quotation is refused",
        ] {
            assert!(system.contains(marker), "{editor} misses {marker:?}");
        }
        assert!(
            !system.contains("quote the first offending sentence"),
            "{editor} still asks for one sentence"
        );
        assert!(
            prompt(&seeded, editor, 1).contains("(row, verdict, quote, reason, failures)"),
            "{editor} user prompt names the failures list"
        );
    }
}
