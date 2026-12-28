//! B-023 review run 01a2bb27: regressions cut from the recorded inputs of the failed review.
//!
//! The run ended `review_terminal_fail` on sentences no rewording could clear. Each loosened rule
//! here carries its negative cases.

use std::collections::BTreeMap;

use conveyor_blog::slice::{derived_claim_ids, slice, with_marker_claims};
use conveyor_blog::{
    ArticleSections, ClaimMapInput, ClaimMapResult, ClaimState, Dossier, SentenceMapping, claim_map,
};
use serde_json::Value;

const VERBATIM: &str = "The design record specifies that presence is a computed read projected from live run and lease state, never a stored heartbeat; there is no presence table and no heartbeat of its own";

fn run() -> Value {
    serde_json::from_str(include_str!("fixtures/b023_review_run_01a2bb27.json"))
        .expect("the recorded run fixture parses")
}

fn text(value: &Value) -> String {
    value.as_str().expect("a fixture string").to_owned()
}

fn map_beat(beat: &str, body: &str) -> ClaimMapResult {
    claim_map(&ClaimMapInput {
        slug: "visual-management-visible-without-asking".to_owned(),
        body: body.to_owned(),
        dossier_toml: text(&run()["dossier_toml"]),
        sections: Some(ArticleSections {
            order: vec![beat.to_owned()],
            beats: BTreeMap::from([(beat.to_owned(), body.to_owned())]),
        }),
    })
    .expect("the recorded dossier parses")
}

fn only(beat: &str, body: &str) -> SentenceMapping {
    let mapped = map_beat(beat, body);
    assert_eq!(mapped.sentences.len(), 1, "{body}: {mapped:?}");
    mapped.sentences[0].clone()
}

fn reason(sentence: &SentenceMapping) -> &str {
    sentence.reason.as_deref().unwrap_or_default()
}

/// `@verify=B023RUN3.1` — a plan for before the design is deployed and after the mechanism is live
/// is not a built claim: all recorded versions reach the verifier instead of failing.
#[test]
fn recorded_measurement_plan_sentences_are_not_built_claims() {
    let run = run();
    for version in ["original", "round_1", "round_2", "round_3"] {
        let body = text(&run["measurement_plan_versions"][version]);
        let sentence = only("action", &body);
        assert_eq!(
            sentence.state,
            ClaimState::Unresolved,
            "{version}: {sentence:?}"
        );
        assert_eq!(sentence.reason, None, "{version}: {sentence:?}");
    }
    let answer = map_beat("action", &text(&run["measurement_plan_question_answer"]));
    assert_eq!(
        answer.sentences[0].state,
        ClaimState::Unresolved,
        "{answer:?}"
    );
}

/// `@verify=B023RUN3.2` — every listed subordinator is honoured, fronted or trailing.
#[test]
fn built_words_inside_a_subordinate_clause_are_ignored() {
    for body in [
        "Once the presence stream is implemented, teams should measure rework.",
        "If the mechanism works as designed, rework should fall.",
        "Teams should wait until the presence stream is deployed.",
        "The outcome can be measured only when the presence stream is live.",
        "The baseline must be taken before the presence stream is live.",
        "The comparison will run after the rollout of the presence stream is complete.",
    ] {
        let sentence = only("mechanism", body);
        assert_eq!(
            sentence.state,
            ClaimState::Unresolved,
            "{body}: {sentence:?}"
        );
    }
}

/// `@verify=B023RUN3.3` — a main clause that asserts built status still fails, with or without a
/// subordinate clause beside it, and the reason names the matched phrase.
#[test]
fn main_clause_built_claims_still_fail_and_name_the_phrase() {
    for (body, phrase) in [
        ("The presence stream is implemented.", "is implemented"),
        (
            "Once the run commits, the presence stream is live.",
            "is live",
        ),
        (
            "The presence stream is implemented once the run commits.",
            "is implemented",
        ),
        (
            "Before the design is deployed, the presence stream is live.",
            "is live",
        ),
        (
            "The presence stream is deployed, and rework is measured after the board is live.",
            "is deployed",
        ),
        (
            "Once the design is approved and the presence stream is live, rework falls.",
            "is live",
        ),
        // No comma: the words after the subordinator hold two subjects, or no main clause exists.
        ("After review the presence stream is live.", "is live"),
        ("After the review the presence stream is live.", "is live"),
        ("After the run commits presence is live.", "is live"),
        // `after`/`before` as prepositions inside the main subject.
        ("The layer after the queue is live.", "is live"),
        // `at once` is an adverb.
        ("All at once the presence stream is live.", "is live"),
    ] {
        let sentence = only("mechanism", body);
        assert_eq!(sentence.state, ClaimState::Failed, "{body}: {sentence:?}");
        assert!(
            reason(&sentence).starts_with("unbuilt_as_built")
                && reason(&sentence).ends_with(&format!("matched phrase: \"{phrase}\"")),
            "{body}: {sentence:?}"
        );
    }
}

/// `@verify=B023RUN3.4` — the uncited classical sentences still fail; a citation moves them past
/// the deterministic gate to the verifier, which judges grounding.
#[test]
fn classical_sentences_still_need_a_citation() {
    let run = run();
    let never_cited = only("classical", &text(&run["classical_never_cited"]));
    assert_eq!(never_cited.state, ClaimState::Failed, "{never_cited:?}");
    assert!(
        reason(&never_cited).starts_with("uncited_external"),
        "{never_cited:?}"
    );
    for pair in run["classical_pairs"].as_array().expect("pairs") {
        let uncited = only("classical", &text(&pair["uncited"]));
        assert_eq!(uncited.state, ClaimState::Failed, "{uncited:?}");
        assert!(
            reason(&uncited).starts_with("uncited_external"),
            "{uncited:?}"
        );
        let cited = only("classical", &text(&pair["cited"]));
        assert_eq!(cited.state, ClaimState::Unresolved, "{cited:?}");
    }
}

/// `@verify=B023RUN3.5` — both sentences the editor wrongly rejected resolve against the dossier
/// and are listed for it as confirmed reproductions.
#[test]
fn editor_rejected_dossier_sentences_are_listed_as_verbatim() {
    let run = run();
    for round in ["round_1", "round_3"] {
        let verdict = &run["editor_verdicts"][round];
        assert_eq!(verdict["row"], "status_fidelity", "{round}");
        let quote = text(&verdict["quote"]);
        let mapped = map_beat("evidence", &quote);
        assert_eq!(
            mapped.sentences[0].state,
            ClaimState::Resolved,
            "{round}: {mapped:?}"
        );
        assert_eq!(mapped.verbatim_claims, quote, "{round}");
    }
}

/// `@verify=B023RUN3.6` — an unmarked, wrongly marked, unattributed, misdated or altered sentence
/// is never listed.
#[test]
fn altered_or_unmarked_dossier_sentences_are_not_listed() {
    let marker = "{{claim:c7b72b7c1724e}}";
    let bare = VERBATIM.trim_start_matches("The design record specifies that ");
    for body in [
        format!("{VERBATIM}."),
        format!("{VERBATIM} {{{{claim:c2757b08cdd33}}}}."),
        format!("{VERBATIM} {marker} {{{{claim:c2757b08cdd33}}}}."),
        format!("P{} {marker}.", &bare[1..]),
        format!("{VERBATIM}, and drift cannot occur {marker}."),
        format!(
            "{} {marker}.",
            VERBATIM.replace("no presence table", "one presence table")
        ),
        format!(
            "{} {marker}.",
            VERBATIM.replace("design record", "design document dated 2026-12-24")
        ),
        format!(
            "{} {marker}.",
            VERBATIM.replace("design record", "design document dated 2026-01-01")
        ),
    ] {
        let mapped = map_beat("evidence", &body);
        assert_eq!(mapped.verbatim_claims, "none", "{body}: {mapped:?}");
    }
}

/// `@verify=B023RUN3.7` — the run handed over five slices, so `action` is derived; the derived
/// slice carries the claims the beat's own markers name and stays a strict subset.
#[test]
fn derived_action_slice_carries_the_beats_marked_claims() {
    let run = run();
    let handed_over: BTreeMap<String, String> =
        serde_json::from_value(run["beat_slices"].clone()).expect("beat slices");
    assert_eq!(
        handed_over.keys().map(String::as_str).collect::<Vec<_>>(),
        ["claim", "classical", "frontier", "mechanism", "transfer"]
    );
    let dossier = Dossier::parse_toml(&text(&run["dossier_toml"])).expect("the dossier parses");
    let derived = derived_claim_ids(&dossier, "action", &[]);
    assert_eq!(derived, ["c85027da84a82", "c280435d2d990"]);

    let ids = with_marker_claims(&dossier, &derived, &text(&run["action_beat"]));
    assert_eq!(
        ids,
        [
            "c85027da84a82",
            "c280435d2d990",
            "c7b72b7c1724e",
            "c0900461daece"
        ]
    );
    let sliced = slice(&dossier, &ids, Some("action")).expect("a strict subset slices");
    assert_eq!(sliced.dossier.conveyor_claim.len(), 2);
    assert_eq!(sliced.dossier.artefact.len(), 2, "capture metadata travels");

    // No marker and an unknown marker add nothing.
    assert_eq!(
        with_marker_claims(&dossier, &derived, "No marker."),
        derived
    );
    assert_eq!(
        with_marker_claims(&dossier, &derived, "Unknown {{claim:c000000000000}}."),
        derived
    );

    // Markers that would complete the dossier drop a derived claim, never a marked one.
    let all_marked = "{{claim:c7b72b7c1724e}} {{claim:c2757b08cdd33}} {{claim:c0900461daece}}";
    let bounded = with_marker_claims(&dossier, &derived, all_marked);
    assert_eq!(
        bounded,
        [
            "c85027da84a82",
            "c7b72b7c1724e",
            "c2757b08cdd33",
            "c0900461daece"
        ]
    );
    slice(&dossier, &bounded, Some("action")).expect("never the whole dossier");
}
