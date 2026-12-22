//! `demo_video` per-type proof for the video family (conveyor#2118, VID.P2.1).
//!
//! The blueprint binds the delivered film chain with schema-valid phase templates: storyboard →
//! voice-over pack → film timeline (with the voice-over document) → demo film (with the deck) →
//! verification → package/publish. The caller's capture and brief variants reach the declared
//! phase params.

use crate::family_support;

use std::collections::BTreeSet;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node, NodeKindTag};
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

    // The delivered chain: storyboard -> vo_pack -> film_timeline -> screen_capture ->
    // static_insert -> demo_film -> verify_recording -> package/publish.
    let chain = [
        ("film_storyboard", "produce.film_storyboard"),
        ("vo_pack", "produce.vo_pack"),
        ("film_timeline", "produce.film_timeline"),
        ("screen_capture", "media.record_browser"),
        ("static_insert", "media.capture_static_insert"),
        ("demo_film", "produce.demo_film"),
        ("verify_recording", "media.verify_recording"),
        ("package", "produce.package"),
        ("publish", "youtube.upload"),
    ];
    for (id, action) in chain {
        assert_eq!(
            phase(id).action,
            action,
            "demo_video/{id} must bind {action}"
        );
    }
    assert!(position("film_storyboard") < position("vo_pack"));
    assert!(position("vo_pack") < position("film_timeline"));
    assert!(position("film_timeline") < position("screen_capture"));
    assert!(position("screen_capture") < position("static_insert"));
    assert!(position("film_timeline") < position("demo_film"));
    assert!(position("demo_film") < position("verify_recording"));
    assert!(position("demo_film") < position("publish"));

    // Threaded outputs: the storyboard feeds vo_pack and the timeline, the voice-over timing
    // feeds the timeline, the timeline feeds demo_film, the film feeds verification and publish,
    // and the package file map names every delivered document.
    let step = |id: &str| position(id) + 1;
    let output_ref =
        |id: &str, field: &str| json!(format!("{{{{ steps.{}.output.{field} }}}}", step(id)));
    assert_eq!(
        phase("vo_pack").params["storyboard"],
        output_ref("film_storyboard", "document_id"),
        "vo_pack aligns against the storyboard"
    );
    assert_eq!(
        phase("film_timeline").params["storyboard_document"],
        output_ref("film_storyboard", "document_id"),
        "film_timeline consumes the storyboard document"
    );
    assert_eq!(
        phase("film_timeline").params["voice_over_document"],
        output_ref("vo_pack", "timing_document_id"),
        "film_timeline consumes the voice-over timing document"
    );
    assert_eq!(
        phase("demo_film").params["timeline_document"],
        output_ref("film_timeline", "document_id"),
        "demo_film composes the film from the film timeline document"
    );
    assert_eq!(
        phase("demo_film").params["deck"],
        json!("{{ run.inputs.phases.demo_film.deck }}"),
        "demo_film receives the deck so slide chapters work"
    );
    assert_eq!(
        phase("verify_recording").params["film_document"],
        output_ref("demo_film", "film_document_id"),
        "verify_recording checks the composed film"
    );
    assert_eq!(
        phase("publish").params["document_id"],
        output_ref("demo_film", "film_document_id"),
        "publish uploads the composed film"
    );

    let file_map = phase("package").params["file_map"]
        .as_array()
        .expect("package carries its file_map array");
    let threaded = |path: &str, reference: serde_json::Value| {
        let entry = file_map
            .iter()
            .find(|entry| entry["path"] == json!(path))
            .unwrap_or_else(|| panic!("package file_map has no entry for {path}"));
        assert_eq!(
            entry["document_id"], reference,
            "package file_map entry {path} threads its output"
        );
    };
    threaded(
        "film/storyboard.json",
        output_ref("film_storyboard", "document_id"),
    );
    threaded(
        "film/timeline.json",
        output_ref("film_timeline", "document_id"),
    );
    threaded(
        "capture/static-insert.html",
        output_ref("static_insert", "document.id"),
    );
    threaded(
        "vo/timing.json",
        output_ref("vo_pack", "timing_document_id"),
    );
    threaded(
        "film/marks.json",
        output_ref("demo_film", "marks_document_id"),
    );
    threaded(
        "film/demo-film.mp4",
        output_ref("demo_film", "film_document_id"),
    );
    threaded(
        "film/verification.json",
        output_ref("verify_recording", "report_document_id"),
    );

    // Caller-facing inputs stay templates over each delivered phase's own input.
    for (id, field) in [
        ("film_storyboard", "scenes"),
        ("film_timeline", "chapters"),
        ("screen_capture", "url"),
        ("static_insert", "source_message_id"),
        ("vo_pack", "scenes"),
        ("demo_film", "deck"),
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
    for id in [
        "script_doctor",
        "claim_finish",
        "retention_plan",
        "reconcile_timeline",
        "demo_video_sound_director",
        "demo_video_footage_direction",
    ] {
        assert_eq!(
            node(&definition, id).kind,
            NodeKindTag::Procedure,
            "demo_video/{id} binds its published procedure"
        );
    }
}

/// conveyor#2118 VID.P2.1: the demo's target URL and brief variants reach the declared phase params.
#[test]
// @verify=VID.P2.1 conveyor#2118: the demo's target URL, feature and brief constraints reach the declared phase params.
fn demo_video_variants_reach_the_declared_phase_params() {
    let blueprint = load_blueprint("demo_video");
    let mut inputs = inputs_for(&blueprint);

    let target_url = "https://demo.example.test/app";
    let feature = "demo-feature";
    inputs.insert(
        "demo_video_gen".to_owned(),
        json!({
            "target_url": target_url,
            "feature": feature,
        }),
    );
    inputs.insert(
        "brief".to_owned(),
        json!({
            "constraints": ["checkout", "search"],
            "model": "local-llm",
        }),
    );

    let definition = compile("demo_video", &inputs);
    assert_publishable(&definition);

    let capture = node(&definition, "demo_video_gen");
    assert_eq!(capture.action.as_deref(), Some("media.run_gherkin"));
    let capture_params = capture
        .input_template
        .as_ref()
        .expect("demo_video_gen carries its committed params as the node template");
    assert_eq!(
        capture_params["target_url"],
        json!("{{ run.inputs.phases.demo_video_gen.target_url }}")
    );
    assert_eq!(
        capture_params["feature"],
        json!("{{ run.inputs.phases.demo_video_gen.feature }}")
    );
    assert_eq!(capture_params["allow_network"], json!(true));
    assert_eq!(capture_params["video"], json!(true));
    assert_eq!(capture_params["marks"], json!(true));

    let brief = node(&definition, "brief");
    assert_eq!(brief.action.as_deref(), Some("produce.brief"));
    assert_eq!(
        brief.input_template,
        Some(family_support::phase_params(&blueprint, "brief")),
        "the brief phase carries its authored params as the node template"
    );
    let brief_template = brief.input_template.as_ref().expect("the brief template");
    for key in [
        "topic",
        "audience",
        "target_duration_ms",
        "constraints",
        "model",
    ] {
        assert_eq!(
            brief_template[key],
            json!(format!("{{{{ run.inputs.phases.brief.{key} }}}}")),
            "the brief template reads the caller's {key}"
        );
    }

    // The engine resolves each template against the caller's phase input, so the variants reach
    // the declared params exactly when they sit at the paths those params name.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(
        run_inputs["phases"]["demo_video_gen"]["target_url"],
        json!(target_url)
    );
    assert_eq!(
        run_inputs["phases"]["demo_video_gen"]["feature"],
        json!(feature)
    );
    assert_eq!(
        run_inputs["phases"]["brief"]["constraints"],
        json!(["checkout", "search"])
    );
    assert_eq!(run_inputs["phases"]["brief"]["model"], json!("local-llm"));
}

/// The compiled node for a blueprint phase id.
fn node<'a>(definition: &'a Definition, id: &str) -> &'a Node {
    definition
        .nodes
        .iter()
        .find(|node| node.id.as_str() == id)
        .unwrap_or_else(|| panic!("the compiled definition has a `{id}` node"))
}
