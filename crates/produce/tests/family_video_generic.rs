//! `generic` per-type proof for the video family (conveyor#2118, VID.P3.1).
//!
//! A generic piece's caller-facing variants — the angle it is briefed with, the audience it is
//! made for and a supplied script — must reach the phases that act on them. `generic`'s `brief`
//! and `script` phases carry empty committed params, so the compiler hands each phase the
//! caller's whole phase input (`{{ run.inputs.phases.<id> }}`); the test supplies the variants
//! under the blueprint's real phase ids and proves each value sits at exactly the path its node
//! template reads, over the full eleven-phase stage list.

#[path = "family_support/mod.rs"]
mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node};
use family_support::{assert_publishable, compile, inputs_for, load_blueprint};
use serde_json::json;

/// conveyor#2118 VID.P3.1: a generic video runs with an angle, an audience and a supplied script.
#[test]
// @verify=VID.P3.1 conveyor#2118: the generic video's angle, audience and source_script reach the declared phase params over the full stage list.
fn generic_runs_every_phase() {
    let blueprint = load_blueprint("generic");
    let mut inputs = inputs_for(&blueprint);

    let angle = "a calm, plain-spoken explainer";
    let audience = "first-time buyers";
    let source_script = "A supplied script the script phase polishes.";

    inputs.insert(
        "brief".to_owned(),
        json!({"angle": angle, "audience": audience}),
    );
    inputs.insert("script".to_owned(), json!({"source_script": source_script}));

    let definition = compile("generic", &inputs);
    assert_publishable(&definition);

    // The full stage list: every declared generic phase resolves from brief intake to render.
    let stages = [
        ("brief", "produce.brief"),
        ("source_ingest", "webscraper.scrape_bulk"),
        ("script", "produce.script"),
        ("storyboard", "produce.storyboard"),
        ("asset_search", "media_discovery.search"),
        ("site_capture", "media.record_browser"),
        ("stills", "media.generate_image"),
        // conveyor#2478: the generated-video phase binds the delivered generative transport, not
        // the deterministic shot-list assembly action.
        ("generated_video", "media.generate_video"),
        ("motion_graphics", "media.record_browser"),
        ("narration", "produce.speech"),
        ("render", "media.compile_video"),
    ];
    assert_eq!(
        definition.nodes.len(),
        stages.len(),
        "the definition carries exactly the eleven declared generic phases"
    );
    for &(id, action) in &stages {
        assert_eq!(
            node(&definition, id).action.as_deref(),
            Some(action),
            "the `{id}` phase resolves to `{action}`"
        );
    }

    // The brief phase carries its authored params as the node template and reads the caller's
    // angle and audience through it.
    let brief = node(&definition, "brief");
    assert_eq!(brief.action.as_deref(), Some("produce.brief"));
    assert_eq!(
        brief.input_template,
        Some(family_support::phase_params(&blueprint, "brief")),
        "the brief phase carries its authored params as the node template"
    );
    let brief_template = brief.input_template.as_ref().expect("the brief template");
    assert_eq!(
        brief_template["angle"],
        json!("{{ run.inputs.phases.brief.angle }}")
    );
    assert_eq!(
        brief_template["audience"],
        json!("{{ run.inputs.phases.brief.audience }}")
    );

    // The script phase carries its authored params too, and reads the supplied source script.
    let script = node(&definition, "script");
    assert_eq!(script.action.as_deref(), Some("produce.script"));
    assert_eq!(
        script.input_template,
        Some(family_support::phase_params(&blueprint, "script")),
        "the script phase carries its authored params as the node template"
    );
    let script_template = script.input_template.as_ref().expect("the script template");
    assert_eq!(
        script_template["source_script"],
        json!("{{ run.inputs.phases.script.source_script }}"),
        "the script template reads the caller's source_script"
    );

    // The engine resolves each template against the caller's input for the phase it names, so the
    // variants reach the phase params exactly when they sit at those paths.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(run_inputs["phases"]["brief"]["angle"], json!(angle));
    assert_eq!(run_inputs["phases"]["brief"]["audience"], json!(audience));
    assert_eq!(
        run_inputs["phases"]["script"]["source_script"],
        json!(source_script)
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
