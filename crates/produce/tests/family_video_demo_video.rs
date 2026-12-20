//! `demo_video` per-type proof for the video family (conveyor#2118, VID.P2.1).
//!
//! A product demonstration's caller-facing variants — the site it targets, the areas it focuses
//! on, how many scenarios each feature may take and the auth it records behind — must reach the
//! phases that act on them. `demo_video`'s `screen_capture` phase declares its params as
//! templates over the caller's phase input (`url`, `session`, `duration_ms`, `fps`, `width`,
//! `height`), and its empty-params `brief` phase carries the caller's whole input. The test
//! supplies the variants under the blueprint's real phase and param names and proves each value
//! sits at exactly the path its node template reads.

#[path = "family_support/mod.rs"]
mod family_support;

use std::collections::BTreeSet;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node};
use family_support::{assert_publishable, compile, inputs_for, load_blueprint};
use serde_json::json;

/// DI-1.1 — the committed `demo_video` blueprint binds the delivered demo-film chain with threaded
/// inputs and outputs, and every phase action is registered.
#[test]
// @verify=DI-1.1
fn demo_video_blueprint_binds_the_demo_film_chain() {
    let blueprint = load_blueprint("demo_video");
    let phase = |id: &str| {
        blueprint
            .phases
            .iter()
            .find(|phase| phase.id == id)
            .unwrap_or_else(|| panic!("demo_video has no phase `{id}`"))
    };
    let position = |id: &str| {
        blueprint
            .phases
            .iter()
            .position(|phase| phase.id == id)
            .unwrap_or_else(|| panic!("demo_video has no phase `{id}`"))
    };

    // The delivered chain: storyboard -> timeline -> recording/static insert -> vo_pack ->
    // demo_film -> package.
    let chain = [
        ("film_storyboard", "produce.film_storyboard"),
        ("film_timeline", "produce.film_timeline"),
        ("screen_capture", "media.record_browser"),
        ("static_insert", "media.capture_static_insert"),
        ("vo_pack", "produce.vo_pack"),
        ("demo_film", "produce.demo_film"),
        ("package", "produce.package"),
    ];
    for (id, action) in chain {
        assert_eq!(
            phase(id).action,
            action,
            "demo_video/{id} must bind {action}"
        );
    }
    assert!(position("film_storyboard") < position("film_timeline"));
    assert!(position("film_timeline") < position("screen_capture"));
    assert!(position("film_timeline") < position("static_insert"));
    assert!(position("screen_capture") < position("vo_pack"));
    assert!(position("static_insert") < position("vo_pack"));
    assert!(position("vo_pack") < position("demo_film"));
    assert!(position("demo_film") < position("package"));

    // Threaded outputs: the storyboard document feeds the timeline, the timeline document feeds
    // the voice-over alignment and the film composer, and the package file map names every
    // delivered document.
    let storyboard_step = position("film_storyboard") + 1;
    let timeline_step = position("film_timeline") + 1;
    let static_step = position("static_insert") + 1;
    let vo_step = position("vo_pack") + 1;
    let film_step = position("demo_film") + 1;

    assert_eq!(
        phase("film_timeline").params["storyboard_document"],
        json!(format!(
            "{{{{ steps.{storyboard_step}.output.document_id }}}}"
        )),
        "film_timeline consumes the storyboard document"
    );
    assert_eq!(
        phase("vo_pack").params["storyboard"],
        json!(format!(
            "{{{{ steps.{timeline_step}.output.document_id }}}}"
        )),
        "vo_pack aligns against the film timeline document"
    );
    assert_eq!(
        phase("demo_film").params["timeline_document"],
        json!(format!(
            "{{{{ steps.{timeline_step}.output.document_id }}}}"
        )),
        "demo_film composes the film from the film timeline document"
    );

    let file_map = phase("package").params["file_map"]
        .as_array()
        .expect("package carries its file_map array");
    let threaded = |path: &str, reference: String| {
        let entry = file_map
            .iter()
            .find(|entry| entry["path"] == json!(path))
            .unwrap_or_else(|| panic!("package file_map has no entry for {path}"));
        assert_eq!(
            entry["document_id"],
            json!(reference),
            "package file_map entry {path} threads its output"
        );
    };
    threaded(
        "film/storyboard.json",
        format!("{{{{ steps.{storyboard_step}.output.document_id }}}}"),
    );
    threaded(
        "film/timeline.json",
        format!("{{{{ steps.{timeline_step}.output.document_id }}}}"),
    );
    threaded(
        "capture/static-insert.html",
        format!("{{{{ steps.{static_step}.output.document.id }}}}"),
    );
    threaded(
        "vo/timing.json",
        format!("{{{{ steps.{vo_step}.output.timing_document_id }}}}"),
    );
    threaded(
        "film/marks.json",
        format!("{{{{ steps.{film_step}.output.marks_document_id }}}}"),
    );
    threaded(
        "film/demo-film.mp4",
        format!("{{{{ steps.{film_step}.output.film_document_id }}}}"),
    );

    // Caller-facing inputs stay templates over each delivered phase's own input.
    for (id, field) in [
        ("film_storyboard", "scenes"),
        ("film_timeline", "chapters"),
        ("screen_capture", "url"),
        ("static_insert", "source_message_id"),
        ("vo_pack", "scenes"),
        ("package", "name"),
    ] {
        assert_eq!(
            phase(id).params[field],
            json!(format!("{{{{ run.inputs.phases.{id}.{field} }}}}")),
            "demo_video/{id} reads the caller's {field}"
        );
    }

    // Every phase action is registered by this build.
    let registered: BTreeSet<&str> = conveyor_actions::registry().names().into_iter().collect();
    for phase in &blueprint.phases {
        assert!(
            registered.contains(phase.action.as_str()),
            "demo_video/{} names {}, which this build does not register",
            phase.id,
            phase.action
        );
    }

    // The whole blueprint compiles and publishes against the shipped procedure keys.
    let inputs = inputs_for(&blueprint);
    let definition = compile("demo_video", &inputs);
    assert_publishable(&definition);
    assert_eq!(definition.nodes.len(), blueprint.phases.len());
}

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
