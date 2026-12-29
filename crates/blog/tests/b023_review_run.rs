//! B-023 review run 01a2bb27: regressions cut from the recorded inputs of the failed review.
//!
//! The run ended `review_terminal_fail` on sentences no rewording could clear. Each loosened rule
//! here carries its negative cases.

use std::collections::BTreeMap;

use conveyor_blog::slice::{derived_claim_ids, slice, with_marker_claims};
use conveyor_blog::{
    ArticleSections, ClaimMapInput, ClaimMapResult, ClaimState, Dossier, Question, RenderContract,
    SentenceMapping, Vocabulary, WordBudget, claim_map, rendered_word_count,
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

const MARKER: &str = "{{claim:c7b72b7c1724e}}";

/// The sentence as written, and as a marked claim under a design attribution.
fn with_marked_variants(body: &str) -> [String; 3] {
    let bare = body.trim_end_matches('.');
    let mut chars = bare.chars();
    let lowered = chars.next().expect("a sentence").to_lowercase().to_string() + chars.as_str();
    [
        body.to_owned(),
        format!("{bare} {MARKER}."),
        format!("The design record specifies that {lowered} {MARKER}."),
    ]
}

/// `@verify=B023RUN3.1` — the recorded plan (before the design is deployed, after the mechanism is
/// live) no longer fails deterministically, and never resolves either: marked or not, it goes to
/// the verifier with the matched phrases.
#[test]
fn recorded_measurement_plan_sentences_go_to_the_verifier() {
    let run = run();
    let mut bodies: Vec<String> = ["original", "round_1", "round_2", "round_3"]
        .iter()
        .map(|version| text(&run["measurement_plan_versions"][version]))
        .collect();
    let answer = text(&run["measurement_plan_question_answer"]);
    bodies.push(format!(
        "{}.",
        answer.split(". ").next().expect("a sentence")
    ));
    for body in bodies {
        let marked = format!(
            "{} {MARKER}.",
            body.trim_end_matches('.')
                .replace("a measurement plan", "a planned measurement plan")
        );
        for body in [body, marked] {
            let mapped = map_beat("action", &body);
            let sentence = &mapped.sentences[0];
            assert_eq!(sentence.state, ClaimState::Unresolved, "{sentence:?}");
            assert_eq!(sentence.claim_id, None, "{sentence:?}");
            assert!(!sentence.candidates.is_empty(), "{sentence:?}");
            assert!(
                reason(sentence).starts_with("built_phrase_in_plan")
                    && (reason(sentence).contains("\"is live\"")
                        || reason(sentence).contains("\"is implemented\"")),
                "{sentence:?}"
            );
            assert_eq!(mapped.verbatim_claims, "none");
        }
    }
}

/// `@verify=B023RUN3.2` — only an instruction followed by its own time condition is recognised.
#[test]
fn instructions_with_a_time_condition_go_to_the_verifier() {
    for body in [
        "Define a measurement plan before the design is deployed.",
        "The baseline must be taken before the presence stream is live.",
        "Teams should measure the rework rate once the presence stream is implemented.",
        "The next step is to record the baseline until the computed-presence mechanism is live.",
    ] {
        let sentence = only("mechanism", body);
        assert_eq!(
            sentence.state,
            ClaimState::Unresolved,
            "{body}: {sentence:?}"
        );
        assert!(
            reason(&sentence).starts_with("built_phrase_in_plan"),
            "{body}"
        );
    }
}

/// `@verify=B023RUN3.16` — a built claim beside a subordinator fails, also when it carries a claim
/// marker and a design attribution. The first nine are the validator's.
#[test]
fn built_claims_near_a_subordinator_never_pass() {
    for body in [
        "The queue once hidden is live.",
        "The signal teams once lacked is now live.",
        "What was once planned is live.",
        "Everything that was promised before launch is live.",
        "The status board that was manual until June is live.",
        "After the pilot Conveyor is live, giving every team a view of status.",
        "Before the end of the year Conveyor is live, for every team.",
        "After the rollout presence is live, rework fell.",
        "The design was approved in May, after the pilot Conveyor is live.",
        // The same traps in other shapes.
        "The board teams asked for before the merger is deployed.",
        "The mechanism nobody trusted until the pilot is running.",
        "Once a proposal, the presence stream is live.",
        "The layer drafted when the team was small is complete.",
        "If anyone asks, the board is live.",
        "Until recently a sketch, the stream is implemented.",
        "The view that teams wanted once the audit closed is built.",
        "When the shift starts the board is live.",
        "Rework fell after the presence stream is live.",
        "The teams record rework, and after the pilot the board is live.",
        // Instructions whose built phrase is not their own time condition.
        "Define a measurement plan, the presence stream is live.",
        "Define a measurement plan before the review and the presence stream is live.",
        "Define a measurement plan after the pilot Conveyor is live.",
        "Define a measurement plan before the end of the year the stream is live.",
        "Measure the queue that was manual until the board is live.",
        "Define a measurement plan before the design is deployed: the presence stream is live.",
        "Measure the rework rate now that the presence stream is live.",
        "Define a measurement plan once the presence stream is now live.",
        "Teams should celebrate, before the end of June the board is live.",
        // Readable as conditions, but outside the recognised form, so they stay flagged.
        "Once the presence stream is implemented, teams should measure rework.",
        "The outcome can be measured only when the presence stream is live.",
        "The comparison will run after the rollout of the presence stream is complete.",
    ] {
        for body in with_marked_variants(body) {
            let mapped = map_beat("mechanism", &body);
            for sentence in &mapped.sentences {
                assert_eq!(sentence.state, ClaimState::Failed, "{body}: {sentence:?}");
                assert!(
                    reason(sentence).starts_with("unbuilt_as_built"),
                    "{body}: {sentence:?}"
                );
            }
        }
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
            "is deployed",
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

struct Article {
    sections: ArticleSections,
    contract: RenderContract,
    questions: Vec<Question>,
    vocabulary: Vocabulary,
}

/// The recorded article, with its series minimum replaced by `min` when one is given.
fn recorded_article(min: Option<u64>) -> Article {
    let run = run();
    let contract: RenderContract =
        serde_json::from_value(run["contract"].clone()).expect("the recorded contract");
    let mut bands = run["series_bands"].clone();
    if let Some(min) = min {
        bands[contract.series.as_str()][0] = min.into();
    }
    Article {
        sections: serde_json::from_value(run["sections"].clone()).expect("the recorded sections"),
        questions: run["questions"]
            .as_array()
            .expect("the recorded questions")
            .iter()
            .map(|entry| Question {
                question: text(&entry["question"]),
                answer: text(&entry["answer"]),
            })
            .collect(),
        vocabulary: serde_json::from_value(serde_json::json!({
            "content_ref": "fixture",
            "digests": {},
            "taxonomy": {
                "beats": [], "beat_labels": {}, "series": bands, "audience": [],
                "evidence": [], "stance": [], "relevance": [], "topics": []
            },
            "roles": [], "rqs": {}, "sources": [], "sources_metadata": {}, "i18n_basenames": []
        }))
        .expect("a vocabulary"),
        contract,
    }
}

impl Article {
    fn budget(&self) -> WordBudget {
        WordBudget::measure(
            &self.sections,
            &self.contract,
            &self.vocabulary,
            &self.questions,
        )
        .expect("the recorded article measures")
    }

    /// Whether the guard refuses the article after `removed` filler words leave each named beat.
    fn refused_after(&self, budget: &WordBudget, removed: &[(&str, u64)]) -> bool {
        let mut next = self.sections.clone();
        for (beat, count) in removed {
            let prose = next.beats.get_mut(*beat).expect("a beat");
            for _ in 0..*count {
                *prose = prose
                    .strip_suffix(" filler")
                    .expect("enough filler")
                    .to_owned();
            }
        }
        let after = rendered_word_count(&next, &self.contract, &self.questions)
            .expect("the shortened article renders");
        budget.refuses(after)
    }
}

/// An article exactly `spare` words above its minimum, with removable filler ending two beats.
fn padded_article(spare: u64) -> Article {
    let base = recorded_article(None).budget().article_words;
    let filler = 40;
    let mut article = recorded_article(Some(base + 2 * filler - spare));
    for beat in ["evidence", "action"] {
        let prose = article.sections.beats.get_mut(beat).expect("a beat");
        prose.push_str(&" filler".repeat(filler as usize));
    }
    assert_eq!(article.budget().removable(), spare);
    article
}

/// `@verify=B023RUN3.12` — the budget one fixer sees is exactly what the guard enforces: spending
/// it all is accepted and one more word is refused.
#[test]
fn the_shown_word_budget_is_the_enforced_one() {
    let article = padded_article(7);
    let budget = article.budget();
    let share = budget.share(0, 1);
    assert_eq!(share, 7);
    assert!(!article.refused_after(&budget, &[("action", share)]));
    assert!(article.refused_after(&budget, &[("action", share + 1)]));
    let shown = budget.instruction(0, 1);
    for part in [
        format!("has {} visible words", budget.article_words),
        format!("series minimum is {}", budget.min_words),
        "at most 7 words shorter".to_owned(),
    ] {
        assert!(shown.contains(&part), "{part}: {shown}");
    }

    // At or below the minimum nothing may be removed, and an equal length is still accepted.
    for min_above in [0, 5] {
        let base = recorded_article(None).budget().article_words;
        let short = recorded_article(Some(base + min_above)).budget();
        assert_eq!(short.removable(), 0);
        assert!(!short.refuses(short.article_words));
        assert!(short.refuses(short.article_words - 1));
        assert!(short.instruction(0, 1).contains("must not be shorter"));
    }
}

/// `@verify=B023RUN3.13` — two beats fixed in one round share the article's budget, so spending
/// both shares is accepted while either beat spending the whole budget beside the other is not.
#[test]
fn two_beats_share_one_word_budget() {
    let article = padded_article(7);
    let budget = article.budget();
    let (first, second) = (budget.share(0, 2), budget.share(1, 2));
    assert_eq!((first, second), (4, 3));
    assert!(!article.refused_after(&budget, &[("evidence", first), ("action", second)]));
    assert!(article.refused_after(&budget, &[("evidence", first), ("action", second + 1)]));
    assert!(article.refused_after(&budget, &[("evidence", 7), ("action", second)]));
    for targets in 1..=9 {
        let total: u64 = (0..targets).map(|index| budget.share(index, targets)).sum();
        assert_eq!(total, budget.removable(), "{targets} targets");
    }
}
