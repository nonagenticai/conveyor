//! `audiobook` per-type proof for the video family (conveyor#2118, VID.P8.1 to VID.P8.4).
//!
//! The committed `audiobook` blueprint declares `script` (ingest and plan the manuscript and its
//! cast), `narration` (synthesize the chapters through `produce.speech`) and `compile` (stitch the
//! narration through `media.concat_audio`). Every phase carries empty committed params, so the
//! compiler hands each phase the caller's whole phase input; each test supplies one variant — the
//! chapters, cast and QA, the container formats, the chapter/direction/review options, and the
//! span acting with its QA re-roll and pronunciation hooks — under the blueprint's real phase ids
//! and proves it sits at exactly the path its node template reads.

#[path = "family_support/mod.rs"]
mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node, NodeKindTag};
use family_support::{
    assert_publishable, compile, inputs_for, load_blueprint, phase_input_template, phase_params,
};
use serde_json::json;

/// conveyor#2118 VID.P8.1: a manuscript becomes a chaptered, cast audiobook with QA.
#[test]
// @verify=VID.P8.1 conveyor#2118: the manuscript's chapters, the cast voices and the QA findings reach the declared script, narration and compile phase params.
fn audiobook_chapters_cast_and_qa_reach_their_phases() {
    let blueprint = load_blueprint("audiobook");
    let mut inputs = inputs_for(&blueprint);

    inputs.insert(
        "script".to_owned(),
        json!({
            "manuscript": {
                "title": "The Long Field",
                "chapters": [
                    {"chapter_id": "ch-1", "title": "The gate", "text": "She opened the gate."},
                    {"chapter_id": "ch-2", "title": "The field", "text": "The field lay beyond."}
                ]
            },
            "cast": [
                {"character": "narrator", "voice_id": "af_heart"},
                {"character": "mara", "voice_id": "bf_emma"}
            ],
            "pronunciations": [{"term": "Kokoro", "say": "ko-ko-ro"}]
        }),
    );
    inputs.insert(
        "narration".to_owned(),
        json!({"qa": {"checks": ["pronunciation", "pacing"], "record_findings": true}}),
    );
    inputs.insert(
        "compile".to_owned(),
        json!({"chapter_order": ["ch-1", "ch-2"], "stitch": "concat"}),
    );

    let definition = compile("audiobook", &inputs);
    assert_publishable(&definition);

    let stages = [
        ("script", Some("produce.script")),
        ("audiobook_plan", Some("produce.script")),
        ("audiobook_segment", None),
        ("narration", Some("produce.speech")),
        ("compile", Some("media.concat_audio")),
    ];
    assert_eq!(
        definition.nodes.len(),
        stages.len(),
        "the definition carries exactly the declared audiobook stages"
    );
    for &(id, action) in &stages {
        let node = node(&definition, id);
        match action {
            Some(action) => assert_eq!(
                node.action.as_deref(),
                Some(action),
                "the `{id}` stage resolves to `{action}`"
            ),
            None => {
                assert_eq!(
                    node.kind,
                    NodeKindTag::Procedure,
                    "the `{id}` knowledge phase binds its published procedure"
                );
                assert_eq!(
                    node.procedure_key.as_deref(),
                    Some("merqi.audiobook.audiobook_segment")
                );
            }
        }
    }

    // The script phase carries the authored params as the node template and reads the caller's
    // manuscript, cast and pronunciations through them.
    let script = node(&definition, "script");
    assert_eq!(
        script.input_template,
        Some(phase_params(&blueprint, "script")),
        "the script phase carries its authored params as the node template"
    );
    let script_template = script.input_template.as_ref().expect("the script template");
    for key in ["manuscript", "cast", "pronunciations"] {
        assert_eq!(
            script_template[key],
            json!(format!("{{{{ run.inputs.phases.script.{key} }}}}")),
            "the script template reads the caller's {key}"
        );
    }
    let plan = node(&definition, "audiobook_plan");
    assert_eq!(
        plan.input_template,
        Some(phase_params(&blueprint, "audiobook_plan")),
        "the plan phase carries its authored params as the node template"
    );
    let segment = node(&definition, "audiobook_segment");
    assert_eq!(
        segment.inputs,
        Some(phase_params(&blueprint, "audiobook_segment")),
        "the segment procedure step carries the phase's authored params as its inputs template"
    );
    // The narration and compile phases still read the caller's whole phase input.
    for id in ["narration", "compile"] {
        assert_eq!(
            node(&definition, id).input_template,
            Some(phase_input_template(&blueprint, id)),
            "the `{id}` phase carries its committed params as its template"
        );
    }

    // The engine resolves each template to the caller's phase input, so the chapters, cast and QA
    // reach their phase params exactly here.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(
        run_inputs["phases"]["script"]["manuscript"]["chapters"]
            .as_array()
            .map(Vec::len),
        Some(2),
        "the manuscript carries its chapters"
    );
    assert_eq!(
        run_inputs["phases"]["script"]["manuscript"]["chapters"][1]["chapter_id"],
        json!("ch-2")
    );
    assert_eq!(
        run_inputs["phases"]["script"]["cast"][0]["voice_id"],
        json!("af_heart")
    );
    assert_eq!(
        run_inputs["phases"]["script"]["cast"][1]["voice_id"],
        json!("bf_emma")
    );
    assert_eq!(
        run_inputs["phases"]["script"]["pronunciations"][0]["say"],
        json!("ko-ko-ro")
    );
    assert_eq!(
        run_inputs["phases"]["narration"]["qa"]["checks"],
        json!(["pronunciation", "pacing"]),
        "the QA findings are recorded against the narration"
    );
    assert_eq!(
        run_inputs["phases"]["narration"]["qa"]["record_findings"],
        json!(true)
    );
    assert_eq!(
        run_inputs["phases"]["compile"]["chapter_order"],
        json!(["ch-1", "ch-2"])
    );
}

/// conveyor#2118 VID.P8.2: the three container formats are each produced.
#[test]
// @verify=VID.P8.2 conveyor#2118: each requested container (mp3, wav, m4b) reaches the compile phase params and the compiled definition stays publishable.
fn audiobook_produces_each_container_format() {
    let blueprint = load_blueprint("audiobook");

    for container in ["mp3", "wav", "m4b"] {
        let mut inputs = inputs_for(&blueprint);
        inputs.insert(
            "compile".to_owned(),
            json!({
                "container": container,
                "manifest": {"format": container, "record": true}
            }),
        );

        let definition = compile("audiobook", &inputs);
        assert_publishable(&definition);

        let compile_stage = node(&definition, "compile");
        assert_eq!(
            compile_stage.action.as_deref(),
            Some("media.concat_audio"),
            "the compile stage binds the audio concatenator"
        );
        let compile_params = compile_stage
            .input_template
            .as_ref()
            .expect("the compile phase carries its committed params");
        for key in ["clips", "output_format", "gap_ms"] {
            assert_eq!(
                compile_params[key],
                json!(format!("{{{{ run.inputs.phases.compile.{key} }}}}")),
                "the compile phase reads the caller's {key}"
            );
        }

        let run_inputs = define::run_inputs(&inputs);
        assert_eq!(
            run_inputs["phases"]["compile"]["container"],
            json!(container),
            "the requested container reaches the compile phase params"
        );
        assert_eq!(
            run_inputs["phases"]["compile"]["manifest"]["format"],
            json!(container),
            "the container's format is recorded in the manifest"
        );
    }
}

/// conveyor#2118 VID.P8.3: chapter mode, direction, review and casting options select behaviour.
#[test]
// @verify=VID.P8.3 conveyor#2118: chapter_mode auto and single each reach the script phase params, the narration direction reaches the narration phase params, and pause_for_review=false with voice_acting off reaches the narration phase params without pausing on review.
fn audiobook_chapter_mode_review_and_direction_select_their_behaviour() {
    let blueprint = load_blueprint("audiobook");

    for chapter_mode in ["auto", "single"] {
        let mut inputs = inputs_for(&blueprint);
        inputs.insert(
            "script".to_owned(),
            json!({
                "manuscript": {"title": "The Long Field", "chapters": 12},
                "chapter_mode": chapter_mode
            }),
        );
        inputs.insert(
            "narration".to_owned(),
            json!({
                "direction": {"tone": "warm", "pace": "measured", "emphasis": "restrained"},
                "pause_for_review": false,
                "voice_acting": false,
                "voice_id": "af_heart"
            }),
        );

        let definition = compile("audiobook", &inputs);
        assert_publishable(&definition);

        let narration = node(&definition, "narration");
        assert_eq!(
            narration.action.as_deref(),
            Some("produce.speech"),
            "the narration stage binds the speech action"
        );

        let run_inputs = define::run_inputs(&inputs);
        assert_eq!(
            run_inputs["phases"]["script"]["chapter_mode"],
            json!(chapter_mode),
            "the selected chapter mode reaches the script phase params"
        );
        assert_eq!(
            run_inputs["phases"]["narration"]["direction"]["tone"],
            json!("warm"),
            "the narration direction reaches the narration phase params"
        );
        assert_eq!(
            run_inputs["phases"]["narration"]["pause_for_review"],
            json!(false),
            "pause_for_review=false reaches the narration phase params so no review gate pauses the run"
        );
        assert_eq!(
            run_inputs["phases"]["narration"]["voice_acting"],
            json!(false),
            "voice_acting off reaches the narration phase params so the single project voice narrates every line"
        );
        assert_eq!(
            run_inputs["phases"]["narration"]["voice_id"],
            json!("af_heart")
        );
    }
}

/// conveyor#2118 VID.P8.4: span acting, the QA re-roll hook and the pronunciation hook.
#[test]
// @verify=VID.P8.4 conveyor#2118: acting_granularity=span, the QA re-roll hook and the pronunciation entries reach the declared narration and script phase params.
fn audiobook_span_acting_qa_reroll_and_pronunciation_hooks_reach_the_narration() {
    let blueprint = load_blueprint("audiobook");
    let mut inputs = inputs_for(&blueprint);

    inputs.insert(
        "script".to_owned(),
        json!({
            "pronunciations": [
                {"term": "Kokoro", "say": "ko-ko-ro"},
                {"term": "IKEA", "say": "eye-kee-ah"}
            ]
        }),
    );
    inputs.insert(
        "narration".to_owned(),
        json!({
            "acting_granularity": "span",
            "qa": {"reroll": {"on_fail": true, "max_attempts": 2}},
            "voice_id": "af_heart"
        }),
    );

    let definition = compile("audiobook", &inputs);
    assert_publishable(&definition);

    let narration = node(&definition, "narration");
    assert_eq!(
        narration.action.as_deref(),
        Some("produce.speech"),
        "the narration stage binds the speech action"
    );
    assert_eq!(
        narration.input_template,
        Some(phase_params(&blueprint, "narration")),
        "the narration phase carries its authored speech params as the node template"
    );

    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(
        run_inputs["phases"]["narration"]["acting_granularity"],
        json!("span"),
        "acting_granularity=span reaches the narration phase params"
    );
    assert_eq!(
        run_inputs["phases"]["narration"]["qa"]["reroll"]["on_fail"],
        json!(true),
        "the QA re-roll hook reaches the narration phase params"
    );
    assert_eq!(
        run_inputs["phases"]["narration"]["qa"]["reroll"]["max_attempts"],
        json!(2)
    );
    assert_eq!(
        run_inputs["phases"]["script"]["pronunciations"][1]["say"],
        json!("eye-kee-ah"),
        "the pronunciation entries reach the script phase params"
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
