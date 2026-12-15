//! `produce.film_plan` — the ordered persona-film production plan, checked against the registry.
//!
//! The plan is fixed data: the eight steps a persona film is produced through, in order, each
//! naming its action, required input slots and planned output document. The registry check turns
//! each step's state into `ready` or `blocked`: a step whose action this build does not serve is
//! reported blocked by name, never silently dropped and never claimed runnable.
//!
//! Transport-free: the action above this module supplies the live registry names.

use serde::{Deserialize, Serialize};

/// Whether a plan step can run in this build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepState {
    Ready,
    Blocked,
}

/// One step of the persona-film production plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanStep {
    /// The step name (`storyboard`, `timeline`, …).
    pub step: String,
    /// The registry action the step dispatches to.
    pub action: String,
    /// The required input slots the step consumes.
    pub inputs: Vec<String>,
    /// The planned output document name.
    pub output: String,
    /// `ready` when the action is registered, `blocked` otherwise.
    pub state: StepState,
    /// The absent action name when the step is blocked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked_by: Option<String>,
    /// What blocks the step, when blocked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// The served plan for one persona.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersonaPlan {
    pub persona: String,
    pub steps: Vec<PlanStep>,
}

/// The fixed step table: order, name, action, required input slots and planned output.
const STEPS: [(&str, &str, &[&str], &str); 8] = [
    (
        "storyboard",
        "produce.film_storyboard",
        &["brief", "target_duration_ms", "scenes"],
        "storyboard.json",
    ),
    (
        "timeline",
        "produce.film_timeline",
        &[
            "storyboard_document",
            "slides",
            "takes",
            "stills",
            "chapters",
        ],
        "timeline.json",
    ),
    (
        "record_takes",
        "media.record_browser",
        &["params", "marks"],
        "takes.json",
    ),
    (
        "static_insert",
        "media.capture_static_insert",
        &["stills"],
        "static-insert.json",
    ),
    (
        "voice_over",
        "produce.vo_pack",
        &["scenes", "narration"],
        "voice-over.json",
    ),
    (
        "demo_film",
        "produce.demo_film",
        &["chapters", "deck", "output"],
        "demo-film.mp4",
    ),
    ("deck", "decks.render", &["deck", "format"], "deck.pptx"),
    (
        "package_manifest",
        "produce.film_package",
        &["documents"],
        "package-manifest.json",
    ),
];

/// The ordered persona-film plan for `persona`, checking every action against `registered`.
pub fn plan(persona: &str, registered: &[&str]) -> PersonaPlan {
    let known: std::collections::BTreeSet<&str> = registered.iter().copied().collect();
    let steps = STEPS
        .iter()
        .map(|&(step, action, inputs, output)| {
            let ready = known.contains(action);
            PlanStep {
                step: step.to_owned(),
                action: action.to_owned(),
                inputs: inputs.iter().map(|slot| (*slot).to_owned()).collect(),
                output: output.to_owned(),
                state: if ready {
                    StepState::Ready
                } else {
                    StepState::Blocked
                },
                blocked_by: (!ready).then(|| action.to_owned()),
                detail: (!ready).then(|| format!("action `{action}` is not registered")),
            }
        })
        .collect();
    PersonaPlan {
        persona: persona.to_owned(),
        steps,
    }
}
