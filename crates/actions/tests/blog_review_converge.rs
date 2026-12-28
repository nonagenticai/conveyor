//! R08 (#1979) — the deterministic convergence: any failed sentence fails the article, and an
//! all-resolved set (including the empty set) passes.
//!
//! These are pure tests over `conveyor_workflow::blog_review::review_converge`; R08.1 and R08.4
//! drive the workflow in `crates/workflow/tests/blog_fanout.rs`.

use conveyor_blog::{Candidate, ClaimMapResult, ClaimState, SentenceMapping};
use conveyor_workflow::blog_review::{ReviewConvergeIn, ReviewConvergeOut, review_converge};
use serde_json::json;

fn unresolved(index: usize) -> SentenceMapping {
    SentenceMapping {
        text: format!("claim sentence {index}"),
        state: ClaimState::Unresolved,
        claim_id: None,
        artefact: None,
        candidates: vec![Candidate {
            kind: "artefact".to_owned(),
            id: Some(format!("c{index:012}")),
            text: format!("supporting artefact {index}"),
            date: Some("2026-12-06".to_owned()),
            note: None,
        }],
        reason: None,
    }
}

fn resolved(index: usize) -> SentenceMapping {
    SentenceMapping {
        text: format!("resolved sentence {index}"),
        state: ClaimState::Resolved,
        claim_id: Some(format!("c{index:012}")),
        artefact: None,
        candidates: Vec::new(),
        reason: None,
    }
}

fn open_question(index: usize) -> SentenceMapping {
    SentenceMapping {
        text: format!("open-question sentence {index}"),
        state: ClaimState::Failed,
        claim_id: None,
        artefact: None,
        candidates: vec![Candidate {
            kind: "open_question".to_owned(),
            id: None,
            text: "is this settled?".to_owned(),
            date: None,
            note: None,
        }],
        reason: Some("answered_from_open_question".to_owned()),
    }
}

/// One collected verdict, as the loop records it: `{"output": "<JSON text>"}`.
fn verdict(sentence: &str, verdict: &str, reason: &str) -> serde_json::Value {
    json!({
        "output": serde_json::to_string(&json!({
            "sentence": sentence,
            "verdict": verdict,
            "reason": reason,
        }))
        .expect("the verdict serialises"),
    })
}

fn converge(
    sentences: Vec<SentenceMapping>,
    verdicts: Vec<serde_json::Value>,
) -> ReviewConvergeOut {
    let input = ReviewConvergeIn {
        sentences,
        verdicts,
        cleared: Vec::new(),
    };
    let first = review_converge(&input);
    let second = review_converge(&input);
    assert_eq!(first, second, "convergence is deterministic");
    first
}

/// @verify=R08.2
#[test]
fn converge_fails_on_one_failed() {
    // Six unresolved verdicts, one of them failed.
    let sentences: Vec<SentenceMapping> = (1..=6).map(unresolved).collect();
    let verdicts: Vec<serde_json::Value> = sentences
        .iter()
        .enumerate()
        .map(|(index, sentence)| {
            if index == 3 {
                verdict(&sentence.text, "fail", "no dated artefact supports it")
            } else {
                verdict(&sentence.text, "pass", "")
            }
        })
        .collect();

    let out = converge(sentences.clone(), verdicts);
    assert!(!out.ok, "one failed verdict fails the article");
    assert_eq!(out.failing.len(), 1, "{:?}", out.failing);
    assert_eq!(
        out.failing[0].sentence, sentences[3].text,
        "the failing sentence is named"
    );
    assert_eq!(out.failing[0].reason, "no dated artefact supports it");
    assert_eq!(out.resolved, 5);

    // A sentence whose only candidate is an open question is failed — even when a verdict claims
    // it passed.
    let mut with_question: Vec<SentenceMapping> = (1..=6).map(unresolved).collect();
    with_question.push(open_question(7));
    let mut verdicts: Vec<serde_json::Value> = with_question
        .iter()
        .filter(|sentence| sentence.state == ClaimState::Unresolved)
        .map(|sentence| verdict(&sentence.text, "pass", ""))
        .collect();
    // The verifier's own "pass" on the open-question sentence never arrives (the plan excludes
    // failed sentences); if one did, the claim map still fails it.
    verdicts.push(verdict("open-question sentence 7", "pass", ""));
    let out = converge(with_question, verdicts);
    assert!(!out.ok, "an open-question-only sentence fails");
    assert!(
        out.failing
            .iter()
            .any(|failing| failing.sentence == "open-question sentence 7"),
        "the open-question sentence is named: {:?}",
        out.failing
    );

    // A missing verdict fails rather than silently passing.
    let out = converge(vec![unresolved(1)], Vec::new());
    assert!(!out.ok);
    assert_eq!(out.failing[0].sentence, "claim sentence 1");
}

/// @verify=R08.3
#[test]
fn converge_passes_all_resolved() {
    let mut sentences: Vec<SentenceMapping> = (1..=6).map(unresolved).collect();
    sentences.push(resolved(7));
    let verdicts: Vec<serde_json::Value> = sentences
        .iter()
        .filter(|sentence| sentence.state == ClaimState::Unresolved)
        .map(|sentence| verdict(&sentence.text, "supported", ""))
        .collect();

    let out = converge(sentences, verdicts);
    assert!(out.ok, "{:?}", out.failing);
    assert!(out.failing.is_empty());
    assert_eq!(
        out.resolved, 7,
        "six verifier passes plus one dossier artefact"
    );

    // The empty set is the happy path: a clean draft with nothing unresolved passes.
    let out = converge(Vec::new(), Vec::new());
    assert!(out.ok, "an empty claim map converges to pass");
    assert!(out.failing.is_empty());
    assert_eq!(out.resolved, 0);
}

/// `@verify=B023R.3` — a literal `not_a_claim` verdict clears its sentence, `unverifiable` still
/// fails it, and the live 36-sentence shape converges to resolved 24 / failing 12.
#[test]
fn converge_accepts_not_a_claim_and_counts_live_shape() {
    // 36 sentences: 3 resolved by dossier artefacts + 33 unresolved verified sentences.
    let mut sentences: Vec<SentenceMapping> = (1..=3).map(resolved).collect();
    sentences.extend((1..=33).map(unresolved));
    let verdicts: Vec<serde_json::Value> = sentences
        .iter()
        .filter(|sentence| sentence.state == ClaimState::Unresolved)
        .enumerate()
        .map(|(index, sentence)| {
            if index < 12 {
                verdict(&sentence.text, "fail", "no dated artefact supports it")
            } else if index == 12 {
                // The prompt asks for pass with reason not_a_claim; a literal verdict is also
                // accepted and must clear the sentence.
                verdict(&sentence.text, "not_a_claim", "not_a_claim")
            } else {
                verdict(&sentence.text, "pass", "a dated artefact supports it")
            }
        })
        .collect();
    let out = converge(sentences, verdicts);
    assert!(!out.ok, "12 failing sentences fail the article");
    assert_eq!(out.failing.len(), 12, "{:?}", out.failing);
    assert_eq!(out.resolved, 24, "3 resolved + 21 passing/unresolved");
    assert!(
        !out.failing
            .iter()
            .any(|failing| failing.sentence == "claim sentence 13"),
        "the literal not_a_claim verdict clears its sentence: {:?}",
        out.failing
    );

    // A pass verdict with reason not_a_claim clears the sentence; unverifiable still fails.
    let out = converge(
        vec![unresolved(1), unresolved(2)],
        vec![
            verdict("claim sentence 1", "pass", "not_a_claim"),
            verdict("claim sentence 2", "unverifiable", "not enough context"),
        ],
    );
    assert_eq!(out.resolved, 1);
    assert_eq!(out.failing.len(), 1);
    assert_eq!(out.failing[0].sentence, "claim sentence 2");
}

/// The claim map's own shape is the fixture contract: only `unresolved` sentences are verified.
#[test]
fn only_unresolved_sentences_carry_verdicts() {
    let map = ClaimMapResult {
        slug: "r08".to_owned(),
        sentences: vec![unresolved(1), resolved(2), open_question(3)],
        slice_claim_ids: Vec::new(),
        verbatim_claims: "none".to_owned(),
    };
    assert_eq!(
        map.sentences
            .iter()
            .filter(|sentence| sentence.state == ClaimState::Unresolved)
            .count(),
        1,
        "one unresolved sentence needs one verifier"
    );
}

/// B023REV.6 (actions side) — a cleared unchanged sentence is carried without consuming a new
/// verdict, a changed sentence is planned and verified, and a previous failure is not carried.
#[test]
fn converge_reuses_cleared_sentences_and_reverifies_changed() {
    let a = unresolved(1);
    let b = unresolved(2);
    let carried = review_converge(&ReviewConvergeIn {
        sentences: vec![a.clone(), b.clone()],
        verdicts: vec![verdict(&b.text, "fail", "no dated artefact")],
        cleared: vec![a.text.clone()],
    });
    assert!(!carried.ok, "the previously failed sentence still fails");
    assert_eq!(carried.failing.len(), 1);
    assert_eq!(carried.failing[0].sentence, b.text);
    assert_eq!(
        carried.resolved, 1,
        "the unchanged cleared sentence resolves"
    );
    assert_eq!(carried.cleared, vec![a.text.clone()]);

    // A changed sentence is not in the cleared set: it consumes a fresh verdict and both clear.
    let b_changed = unresolved(3);
    let fixed = review_converge(&ReviewConvergeIn {
        sentences: vec![a.clone(), b_changed.clone()],
        verdicts: vec![verdict(
            &b_changed.text,
            "pass",
            "a dated artefact supports it",
        )],
        cleared: vec![a.text.clone()],
    });
    assert!(fixed.ok, "{:?}", fixed.failing);
    assert_eq!(fixed.resolved, 2);
    assert!(
        fixed.cleared.contains(&a.text) && fixed.cleared.contains(&b_changed.text),
        "the cleared union carries both: {:?}",
        fixed.cleared
    );

    // A sentence changed away and back is only carried if the prior convergence cleared that
    // exact text; with a different cleared set it must be verified again.
    let changed_back = review_converge(&ReviewConvergeIn {
        sentences: vec![a.clone(), b.clone()],
        verdicts: Vec::new(),
        cleared: vec![b.text.clone()],
    });
    assert!(!changed_back.ok, "an unverified sentence cannot pass");
    assert_eq!(changed_back.failing.len(), 1);
    assert_eq!(changed_back.failing[0].sentence, a.text);
    assert_eq!(
        changed_back.failing[0].reason,
        "no verdict was recorded for this sentence"
    );
}
