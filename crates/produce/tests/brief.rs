//! #1725 P7 (S8) — `produce.brief`: the model fills the words, the conveyor owns the floor.
//!
//! Two properties carry the action, and neither needs a model:
//!
//! * an answer missing its title, its objective or every key message is refused by name
//!   (`required_fields_are_the_floor`);
//! * the request's audience survives a model that leaves it empty, and every list is trimmed with
//!   blank items dropped (`the_request_fills_the_model_s_gaps`).

use conveyor_produce::brief::{self, Answer, BriefError, Draft};

/// A draft every test shares.
fn draft<'a>(constraints: &'a [String]) -> Draft<'a> {
    Draft {
        topic: "a ninety-second explainer about stable shot ids",
        audience: Some("first-time editors"),
        target_duration_ms: Some(90_000),
        constraints,
    }
}

/// A complete answer.
fn answer() -> Answer {
    Answer {
        title: "Stable ids, stable shots".to_string(),
        objective: "Show why a shot list needs ids that survive a rerun.".to_string(),
        audience: "editors".to_string(),
        key_messages: vec![
            "A model must not number shots.".to_string(),
            "The brief and the position decide the id.".to_string(),
        ],
        tone: "calm and technical".to_string(),
        success_criteria: vec!["A viewer can say why the ids are stable.".to_string()],
    }
}

#[test]
fn a_complete_answer_becomes_a_brief() {
    let made = brief::assemble(&draft(&[]), answer()).expect("a complete answer is a brief");
    assert_eq!(made.title, "Stable ids, stable shots");
    assert_eq!(made.key_messages.len(), 2);
    assert_eq!(made.tone, "calm and technical");
}

#[test]
fn required_fields_are_the_floor() {
    let no_title = Answer {
        title: "   ".to_string(),
        ..answer()
    };
    assert_eq!(
        brief::assemble(&draft(&[]), no_title),
        Err(BriefError::EmptyTitle)
    );

    let no_objective = Answer {
        objective: String::new(),
        ..answer()
    };
    assert_eq!(
        brief::assemble(&draft(&[]), no_objective),
        Err(BriefError::EmptyObjective)
    );

    let no_messages = Answer {
        key_messages: vec![" ".to_string()],
        ..answer()
    };
    assert_eq!(
        brief::assemble(&draft(&[]), no_messages),
        Err(BriefError::NoKeyMessages)
    );
}

#[test]
fn the_request_fills_the_model_s_gaps() {
    // The model omitted the audience; the request said who the piece is for.
    let silent = Answer {
        audience: "  ".to_string(),
        ..answer()
    };
    let brief = brief::assemble(&draft(&[]), silent).expect("audience has a fallback");
    assert_eq!(brief.audience, "first-time editors");
}

#[test]
fn assembly_trims_and_drops_blank_items() {
    let noisy = Answer {
        title: "  A title  ".to_string(),
        objective: "\ta goal\n".to_string(),
        key_messages: vec![
            "  first  ".to_string(),
            String::new(),
            "   ".to_string(),
            "second".to_string(),
        ],
        tone: " dry ".to_string(),
        success_criteria: vec![" ".to_string()],
        ..answer()
    };
    let brief = brief::assemble(&draft(&[]), noisy).expect("the non-empty items survive");
    assert_eq!(brief.title, "A title");
    assert_eq!(brief.objective, "a goal");
    assert_eq!(brief.key_messages, vec!["first", "second"]);
    assert_eq!(brief.tone, "dry");
    assert!(brief.success_criteria.is_empty());
}
