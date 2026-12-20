//! `lesson` per-type proof for the video family (conveyor#2118, VID.P5.1).
//!
//! A lesson compiled as a course child carries its own audience, a link to its parent course and
//! a supplied source script, and compiles from its own slides, stills, narration and recording.
//! `lesson`'s `record` phase declares its params as templates over the caller's phase input
//! (`url`, `session`, `duration_ms`, `fps`, `width`, `height`), and its empty-params `script`
//! phase carries the caller's whole input. The test supplies the course-child markers and the
//! recording settings under the blueprint's real phase and param names and proves each value sits
//! at exactly the path its node template reads.

#[path = "family_support/mod.rs"]
mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node};
use family_support::{assert_publishable, compile, inputs_for, load_blueprint};
use serde_json::json;

/// conveyor#2118 VID.P5.1: a child lesson compiles its own video.
#[test]
// @verify=VID.P5.1 conveyor#2118: the child lesson's audience, parent course link and source_script reach the declared phase params, and the lesson compiles from its own slides, stills, narration and recording.
fn lesson_compiles_a_child_lesson() {
    let blueprint = load_blueprint("lesson");
    let mut inputs = inputs_for(&blueprint);

    let audience = "year-7 students";
    let course_id = "course-4b1c";
    let source_script = "A supplied lesson script the script phase polishes.";
    let record_url = "https://course.example.test/lesson-3";
    let session = "lesson-child-session";

    inputs.insert(
        "script".to_owned(),
        json!({
            "audience": audience,
            "course_id": course_id,
            "source_script": source_script,
        }),
    );
    inputs.insert(
        "record".to_owned(),
        json!({
            "url": record_url,
            "session": session,
            "duration_ms": 480_000,
            "fps": 30,
            "width": 1920,
            "height": 1080,
        }),
    );

    let definition = compile("lesson", &inputs);
    assert_publishable(&definition);

    // Every declared lesson stage resolves: script, slides, stills, narration, animate, record and
    // compile.
    let stages = [
        ("script", "produce.script"),
        ("slides", "decks.render"),
        ("stills", "media.generate_image"),
        ("narration", "produce.speech"),
        ("animate", "decks.animate"),
        ("record", "media.record_browser"),
        ("compile", "media.compile_video"),
    ];
    assert_eq!(
        definition.nodes.len(),
        stages.len(),
        "the definition carries exactly the declared lesson stages"
    );
    for &(id, action) in &stages {
        assert_eq!(
            node(&definition, id).action.as_deref(),
            Some(action),
            "the `{id}` stage resolves to `{action}`"
        );
    }

    // The script phase carries its authored params as the node template: the course-child
    // markers reach it through the template's own paths.
    let script = node(&definition, "script");
    assert_eq!(script.action.as_deref(), Some("produce.script"));
    assert_eq!(
        script.input_template,
        Some(family_support::phase_params(&blueprint, "script")),
        "the script phase carries its authored params as the node template"
    );
    let script_template = script.input_template.as_ref().expect("the script template");
    for key in ["audience", "course_id", "source_script"] {
        assert_eq!(
            script_template[key],
            json!(format!("{{{{ run.inputs.phases.script.{key} }}}}")),
            "the script template reads the caller's {key}"
        );
    }

    // The record phase declares its params over the caller's phase input, so each recording value
    // reaches the declared param that names it.
    let record = node(&definition, "record");
    assert_eq!(record.action.as_deref(), Some("media.record_browser"));
    let record_params = record
        .input_template
        .as_ref()
        .expect("record carries its committed params as the node template");
    assert_eq!(
        record_params["url"],
        json!("{{ run.inputs.phases.record.url }}")
    );
    assert_eq!(
        record_params["session"],
        json!("{{ run.inputs.phases.record.session }}")
    );
    assert_eq!(
        record_params["duration_ms"],
        json!("{{ run.inputs.phases.record.duration_ms }}")
    );
    assert_eq!(
        record_params["fps"],
        json!("{{ run.inputs.phases.record.fps }}")
    );
    assert_eq!(
        record_params["width"],
        json!("{{ run.inputs.phases.record.width }}")
    );
    assert_eq!(
        record_params["height"],
        json!("{{ run.inputs.phases.record.height }}")
    );
    assert_eq!(record_params["allow_network"], json!(true));

    // The engine resolves each template against the caller's input for the phase it names, so the
    // course-child markers and recording settings reach the phase params exactly here.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(run_inputs["phases"]["script"]["audience"], json!(audience));
    assert_eq!(
        run_inputs["phases"]["script"]["course_id"],
        json!(course_id)
    );
    assert_eq!(
        run_inputs["phases"]["script"]["source_script"],
        json!(source_script)
    );
    assert_eq!(run_inputs["phases"]["record"]["url"], json!(record_url));
    assert_eq!(run_inputs["phases"]["record"]["session"], json!(session));
}

/// The compiled node for a blueprint phase id.
fn node<'a>(definition: &'a Definition, id: &str) -> &'a Node {
    definition
        .nodes
        .iter()
        .find(|node| node.id.as_str() == id)
        .unwrap_or_else(|| panic!("the compiled definition has a `{id}` node"))
}
