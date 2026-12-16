//! `demo_video` per-type proof for the video family (conveyor#2118, VID.P2.1).
//!
//! A product demonstration's caller-facing variants — the site it targets, the areas it focuses
//! on, how many scenarios each feature may take and the auth it records behind — must reach the
//! phases that act on them. `demo_video`'s `screen_capture` phase declares its params as
//! templates over the caller's phase input (`url`, `session`, `duration_ms`, `fps`, `width`,
//! `height`), and its empty-params `brief` phase carries the caller's whole input. The test
//! supplies the variants under the blueprint's real phase and param names and proves each value
//! sits at exactly the path its node template reads.

mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node};
use family_support::{assert_publishable, compile, inputs_for, load_blueprint};
use serde_json::json;

/// conveyor#2118 VID.P2.1: the demo's variants reach the declared phase params.
#[test]
// @verify=VID.P2.1 conveyor#2118: the demo's target URL, focus areas, scenario cap and auth payload reach the declared phase params.
fn demo_video_variants_reach_the_declared_phase_params() {
    let blueprint = load_blueprint("demo_video");
    let mut inputs = inputs_for(&blueprint);

    let target_url = "https://demo.example.test/app";
    let session = "demo-video-session";

    inputs.insert(
        "screen_capture".to_owned(),
        json!({
            "url": target_url,
            "session": session,
            "duration_ms": 120_000,
            "fps": 30,
            "width": 1920,
            "height": 1080,
        }),
    );
    inputs.insert(
        "brief".to_owned(),
        json!({
            "focus_areas": ["checkout", "search"],
            "max_scenarios_per_feature": 3,
            "auth_config": {"mode": "none"},
        }),
    );

    let definition = compile("demo_video", &inputs);
    assert_publishable(&definition);

    let screen_capture = node(&definition, "screen_capture");
    assert_eq!(
        screen_capture.action.as_deref(),
        Some("media.record_browser")
    );
    let capture_params = screen_capture
        .input_template
        .as_ref()
        .expect("screen_capture carries its committed params as the node template");
    assert_eq!(
        capture_params["url"],
        json!("{{ run.inputs.phases.screen_capture.url }}")
    );
    assert_eq!(
        capture_params["session"],
        json!("{{ run.inputs.phases.screen_capture.session }}")
    );
    assert_eq!(
        capture_params["duration_ms"],
        json!("{{ run.inputs.phases.screen_capture.duration_ms }}")
    );
    assert_eq!(
        capture_params["fps"],
        json!("{{ run.inputs.phases.screen_capture.fps }}")
    );
    assert_eq!(
        capture_params["width"],
        json!("{{ run.inputs.phases.screen_capture.width }}")
    );
    assert_eq!(
        capture_params["height"],
        json!("{{ run.inputs.phases.screen_capture.height }}")
    );
    assert_eq!(capture_params["allow_network"], json!(true));

    let brief = node(&definition, "brief");
    assert_eq!(brief.action.as_deref(), Some("produce.brief"));
    assert_eq!(
        brief.input_template,
        Some(family_support::phase_params(&blueprint, "brief")),
        "the brief phase carries its authored params as the node template"
    );
    let brief_template = brief.input_template.as_ref().expect("the brief template");
    for key in ["focus_areas", "max_scenarios_per_feature", "auth_config"] {
        assert_eq!(
            brief_template[key],
            json!(format!("{{{{ run.inputs.phases.brief.{key} }}}}")),
            "the brief template reads the caller's {key}"
        );
    }

    // The engine resolves each template against the caller's phase input, so the variants reach
    // the declared params exactly when they sit at the paths those params name: the capture's
    // `url` takes the target URL, and the brief's whole input takes the focus, scenario cap and
    // auth payload.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(
        run_inputs["phases"]["screen_capture"]["url"],
        json!(target_url)
    );
    assert_eq!(
        run_inputs["phases"]["brief"]["focus_areas"],
        json!(["checkout", "search"])
    );
    assert_eq!(
        run_inputs["phases"]["brief"]["max_scenarios_per_feature"],
        json!(3)
    );
    assert_eq!(
        run_inputs["phases"]["brief"]["auth_config"],
        json!({"mode": "none"})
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
