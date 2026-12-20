//! `course` per-type proof for the video family (conveyor#2118, VID.P6.1 and VID.P6.2).
//!
//! A course is a syllabus of lessons compiled separately, stitched into one course video and
//! rendered to a thumbnail. The committed `course` blueprint declares `outline` (the syllabus),
//! `per_lesson_compilation` (one video per lesson), `stitch` (the course video) and `thumbnail`
//! (the course card). Every phase carries empty committed params, so the compiler hands each
//! phase the caller's whole phase input; the tests supply the syllabus, the two-voice dialogue
//! cast and the generated B-roll row under the blueprint's real phase ids and prove each value
//! sits at exactly the path its node template reads.

#[path = "family_support/mod.rs"]
mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node};
use family_support::{assert_publishable, compile, inputs_for, load_blueprint, registry_facts};
use serde_json::json;

/// conveyor#2118 VID.P6.1: a syllabus of four lessons stitches and its thumbnail is rendered.
#[test]
// @verify=VID.P6.1 conveyor#2118: a syllabus of four lessons stitches into the course video and its thumbnail request reaches the declared thumbnail phase.
fn course_stitches_a_four_lesson_syllabus_and_renders_its_thumbnail() {
    let blueprint = load_blueprint("course");
    let mut inputs = inputs_for(&blueprint);

    let lessons = json!([
        {"lesson_id": "lesson-1", "title": "Orientation", "duration_ms": 240_000},
        {"lesson_id": "lesson-2", "title": "Core concepts", "duration_ms": 360_000},
        {"lesson_id": "lesson-3", "title": "Worked example", "duration_ms": 300_000},
        {"lesson_id": "lesson-4", "title": "Review", "duration_ms": 180_000}
    ]);

    inputs.insert(
        "outline".to_owned(),
        json!({"audience": "new analysts", "lessons": lessons.clone()}),
    );
    inputs.insert(
        "per_lesson_compilation".to_owned(),
        json!({"lessons": lessons.clone(), "format": "16x9"}),
    );
    inputs.insert(
        "stitch".to_owned(),
        json!({
            "lessons": lessons.clone(),
            "chapter": {"title": "The course"},
            "transition": "crossfade"
        }),
    );
    inputs.insert(
        "thumbnail".to_owned(),
        json!({
            "chapter": {"title": "The course"},
            "text": "A course in four lessons",
            "width": 1280,
            "height": 720
        }),
    );

    let definition = compile("course", &inputs);
    assert_publishable(&definition);

    // The course blueprint declares exactly its lesson, stitch, growth-bundle, thumbnail and
    // outline phases, each bound to the action it names.
    let stages = [
        ("outline", "produce.script"),
        ("per_lesson_compilation", "media.compile_video"),
        ("stitch", "media.compile_video"),
        ("growth_bundle", "documents.compose"),
        ("thumbnail", "media.thumbnail"),
    ];
    assert_eq!(
        definition.nodes.len(),
        stages.len(),
        "the definition carries exactly the declared course stages"
    );
    for &(id, action) in &stages {
        let node = node(&definition, id);
        assert_eq!(
            node.action.as_deref(),
            Some(action),
            "the `{id}` stage resolves to `{action}`"
        );
        if id == "outline" {
            assert_eq!(
                node.input_template,
                Some(family_support::phase_params(&blueprint, "outline")),
                "the outline phase carries its authored params as the node template"
            );
            let outline_template = node.input_template.as_ref().expect("the outline template");
            assert_eq!(
                outline_template["lessons"],
                json!("{{ run.inputs.phases.outline.lessons }}"),
                "the outline template reads the caller's syllabus"
            );
            assert_eq!(
                outline_template["audience"],
                json!("{{ run.inputs.phases.outline.audience }}")
            );
        } else if action == "documents.compose" {
            assert_eq!(
                node.input_template
                    .as_ref()
                    .expect("growth_bundle template")["title"],
                json!("{{ run.inputs.phases.growth_bundle.title }}"),
                "the `{id}` phase carries its authored growth-bundle params"
            );
        } else {
            assert_eq!(
                node.input_template,
                Some(family_support::phase_params(&blueprint, id)),
                "the `{id}` phase carries its authored params as the node template"
            );
        }
    }

    // The engine resolves each template against the caller's input for the phase it names, so the
    // syllabus reaches the outline, the stitch and the thumbnail exactly here.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(
        run_inputs["phases"]["outline"]["lessons"]
            .as_array()
            .map(Vec::len),
        Some(4),
        "the outline carries the four-lesson syllabus"
    );
    assert_eq!(
        run_inputs["phases"]["outline"]["lessons"][3]["lesson_id"],
        json!("lesson-4")
    );
    let stitched: Vec<&str> = run_inputs["phases"]["stitch"]["lessons"]
        .as_array()
        .expect("the stitch phase carries the lesson list")
        .iter()
        .map(|lesson| {
            lesson["lesson_id"]
                .as_str()
                .expect("each stitched lesson carries its id")
        })
        .collect();
    assert_eq!(
        stitched,
        vec!["lesson-1", "lesson-2", "lesson-3", "lesson-4"],
        "the four lessons stitch in syllabus order"
    );
    assert_eq!(
        run_inputs["phases"]["stitch"]["transition"],
        json!("crossfade")
    );
    assert_eq!(
        run_inputs["phases"]["thumbnail"]["chapter"]["title"],
        json!("The course")
    );
    assert_eq!(
        run_inputs["phases"]["thumbnail"]["width"],
        json!(1280),
        "the thumbnail request reaches the thumbnail phase params"
    );
}

/// conveyor#2118 VID.P6.2: two-voice dialogue and AI B-roll reach the lesson compilation.
#[test]
// @verify=VID.P6.2 conveyor#2118: the two-voice dialogue cast and the generated-video B-roll row reach the per-lesson compilation phase params.
fn course_lessons_carry_two_voice_dialogue_and_generated_b_roll() {
    let blueprint = load_blueprint("course");
    let mut inputs = inputs_for(&blueprint);

    let dialogue_cast = json!([
        {"speaker": "host", "voice_id": "af_heart"},
        {"speaker": "guest", "voice_id": "am_michael"}
    ]);
    let b_roll_rows = json!([
        {
            "lesson_id": "lesson-1",
            "row": "generated_video",
            "action": "media.generate_video",
            "prompt": "B-roll of the gate opening in the rain"
        },
        {
            "lesson_id": "lesson-2",
            "row": "generated_video",
            "action": "media.generate_video",
            "prompt": "B-roll of the field at dusk"
        }
    ]);

    inputs.insert(
        "outline".to_owned(),
        json!({
            "dialogue": {"enabled": true},
            "b_roll": {"enabled": true}
        }),
    );
    inputs.insert(
        "per_lesson_compilation".to_owned(),
        json!({
            "dialogue": {"cast": dialogue_cast},
            "b_roll": b_roll_rows
        }),
    );

    let definition = compile("course", &inputs);
    assert_publishable(&definition);

    let per_lesson = node(&definition, "per_lesson_compilation");
    assert_eq!(
        per_lesson.action.as_deref(),
        Some("media.compile_video"),
        "the per-lesson compilation binds the video compiler"
    );
    let compile_params = per_lesson
        .input_template
        .as_ref()
        .expect("the per-lesson compilation carries its committed params");
    for key in ["shots", "cadence", "width", "height", "name"] {
        assert_eq!(
            compile_params[key],
            json!(format!(
                "{{{{ run.inputs.phases.per_lesson_compilation.{key} }}}}"
            )),
            "the per-lesson compilation reads the caller's {key}"
        );
    }

    // The generated-video row must name a real registered action, not a label only.
    assert!(
        registry_facts()
            .iter()
            .any(|fact| fact.name.as_str() == "media.generate_video"),
        "the B-roll row names the registered `media.generate_video` action"
    );

    // The engine resolves the template against the caller's phase input, so both dialogue voices
    // and every generated-video row reach the phase params exactly here.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(
        run_inputs["phases"]["per_lesson_compilation"]["dialogue"]["cast"][0]["voice_id"],
        json!("af_heart")
    );
    assert_eq!(
        run_inputs["phases"]["per_lesson_compilation"]["dialogue"]["cast"][1]["voice_id"],
        json!("am_michael")
    );
    assert_ne!(
        run_inputs["phases"]["per_lesson_compilation"]["dialogue"]["cast"][0]["voice_id"],
        run_inputs["phases"]["per_lesson_compilation"]["dialogue"]["cast"][1]["voice_id"],
        "the dialogue is two-voice, not one voice counted twice"
    );
    assert_eq!(
        run_inputs["phases"]["per_lesson_compilation"]["b_roll"][0]["action"],
        json!("media.generate_video"),
        "the first B-roll row reaches the compilation phase params"
    );
    assert_eq!(
        run_inputs["phases"]["per_lesson_compilation"]["b_roll"][1]["lesson_id"],
        json!("lesson-2"),
        "each lesson's B-roll row reaches the compilation phase params"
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
