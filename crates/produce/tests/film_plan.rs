//! #2738 F1 (P3) — `produce.film_plan`: the ordered persona-film steps, each naming its action,
//! required input slots and planned output document.
//!
//! The pure planner takes the registered action names as an argument, so the order, the slots and
//! the readiness check are testable without the compiled registry.

use conveyor_produce::film_plan::{self, StepState};

/// The eight actions a persona film is produced through, in plan order.
const ACTIONS: [&str; 8] = [
    "produce.film_storyboard",
    "produce.film_timeline",
    "media.record_browser",
    "media.capture_static_insert",
    "produce.vo_pack",
    "produce.demo_film",
    "decks.render",
    "produce.film_package",
];

/// The eight step names, in plan order.
const STEPS: [&str; 8] = [
    "storyboard",
    "timeline",
    "record_takes",
    "static_insert",
    "voice_over",
    "demo_film",
    "deck",
    "package_manifest",
];

/// The planned output document names, in plan order.
const OUTPUTS: [&str; 8] = [
    "storyboard.json",
    "timeline.json",
    "takes.json",
    "static-insert.json",
    "voice-over.json",
    "demo-film.mp4",
    "deck.pptx",
    "package-manifest.json",
];

// @verify=FST-3.1
#[test]
fn plan_lists_the_persona_film_steps_in_order() {
    let plan = film_plan::plan("burger", &ACTIONS);
    assert_eq!(plan.persona, "burger");
    assert_eq!(plan.steps.len(), 8, "eight persona-film steps");

    for (index, step) in plan.steps.iter().enumerate() {
        assert_eq!(step.step, STEPS[index], "step {index} order");
        assert_eq!(step.action, ACTIONS[index], "step {index} action");
        assert_eq!(
            step.output, OUTPUTS[index],
            "step {index} planned output name"
        );
        assert!(
            !step.inputs.is_empty(),
            "step {} names its required input slots",
            step.step
        );
        assert_eq!(
            step.state,
            StepState::Ready,
            "step {} is ready when its action is registered",
            step.step
        );
        assert!(step.blocked_by.is_none(), "step {}", step.step);
        assert!(step.detail.is_none(), "step {}", step.step);
    }

    // The input slots each step declares are the expected slots, in order.
    let expected_inputs: [&[&str]; 8] = [
        &["brief", "target_duration_ms", "scenes"],
        &[
            "storyboard_document",
            "slides",
            "takes",
            "stills",
            "chapters",
        ],
        &["params", "marks"],
        &["stills"],
        &["scenes", "narration"],
        &["chapters", "deck", "output"],
        &["deck", "format"],
        &["documents"],
    ];
    for (index, step) in plan.steps.iter().enumerate() {
        let slots: Vec<&str> = step.inputs.iter().map(String::as_str).collect();
        assert_eq!(
            slots, expected_inputs[index],
            "step {} input slots",
            step.step
        );
    }
}
