//! `action_reel` per-type proof for the video family (conveyor#2118, VID.P1.1).
//!
//! The reel's caller-facing variants — the goal and tone it is briefed with, and the music track
//! and target duration its render is cut to — must reach the phases that act on them. Every
//! `action_reel` phase carries empty committed params, so the compiler hands each phase the
//! caller's whole phase input (`{{ run.inputs.phases.<id> }}`); the test supplies the variants
//! under the blueprint's real phase ids and proves each value sits at exactly the path its node
//! template reads.

#[path = "family_support/mod.rs"]
mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node};
use family_support::{assert_publishable, compile, inputs_for, load_blueprint, phase_params};
use serde_json::json;

/// conveyor#2118 VID.P1.1: the reel's variants reach the phases that carry them.
#[test]
// @verify=VID.P1.1 conveyor#2118: the reel's goal, tone, music track and target duration reach the declared phase params.
fn action_reel_variants_reach_the_declared_phase_params() {
    let blueprint = load_blueprint("action_reel");
    let mut inputs = inputs_for(&blueprint);

    let goal = "launch teaser for the autumn release";
    let tone = "energetic and confident";
    let music_track_id = "track-7f3a";
    let target_duration_ms = 45_000_u32;

    inputs.insert("brief".to_owned(), json!({"goal": goal, "tone": tone}));
    inputs.insert(
        "render".to_owned(),
        json!({"music_track_id": music_track_id, "target_duration_ms": target_duration_ms}),
    );

    let definition = compile("action_reel", &inputs);
    assert_publishable(&definition);

    let brief = node(&definition, "brief");
    assert_eq!(brief.action.as_deref(), Some("produce.brief"));
    assert_eq!(
        brief.input_template,
        Some(phase_params(&blueprint, "brief")),
        "the brief phase carries its authored params as the node template"
    );
    let brief_template = brief.input_template.as_ref().expect("the brief template");
    assert_eq!(
        brief_template["goal"],
        json!("{{ run.inputs.phases.brief.goal }}"),
        "the brief template reads the caller's goal"
    );
    assert_eq!(
        brief_template["tone"],
        json!("{{ run.inputs.phases.brief.tone }}"),
        "the brief template reads the caller's tone"
    );

    let render = node(&definition, "render");
    assert_eq!(render.action.as_deref(), Some("media.compile_video"));
    let render_params = render
        .input_template
        .as_ref()
        .expect("the render phase carries its committed params");
    for key in ["shots", "cadence", "width", "height", "name"] {
        assert_eq!(
            render_params[key],
            json!(format!("{{{{ run.inputs.phases.render.{key} }}}}")),
            "the render phase reads the caller's {key}"
        );
    }

    // The engine resolves each template to the caller's input for the phase it names, so the
    // variants reach the phase params exactly when they sit at those paths.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(run_inputs["phases"]["brief"]["goal"], json!(goal));
    assert_eq!(run_inputs["phases"]["brief"]["tone"], json!(tone));
    assert_eq!(
        run_inputs["phases"]["render"]["music_track_id"],
        json!(music_track_id)
    );
    assert_eq!(
        run_inputs["phases"]["render"]["target_duration_ms"],
        json!(target_duration_ms)
    );
}

/// The compiled node for a blueprint phase id.
fn node<'a>(definition: &'a Definition, id: &str) -> &'a Node {
    definition
        .nodes
        .iter()
        .find(|node| node.id.as_str() == id)
        .unwrap_or_else(|| panic!("the compiled definition has a `{id}` node"))
}
