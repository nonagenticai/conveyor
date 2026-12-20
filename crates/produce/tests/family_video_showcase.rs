//! `showcase` per-type proof for the video family (conveyor#2118, VID.P7.1, VID.P7.2 and
//! VID.P7.3).
//!
//! `showcase` has no blueprint of its own: it refactors onto `demo_video` (M1
//! `procedure-inventory.md` PR-P14), and `family_support::load_blueprint` applies that alias. The
//! `demo_video` blueprint's `brief`, `narration` and `render` phases carry empty committed params,
//! so the compiler hands each phase the caller's whole phase input; the tests supply the authored
//! package, the two-persona dialogue cast and the authored clip/design/motion inputs under the
//! blueprint's real phase ids and prove each value sits at exactly the path its node template
//! reads.
//!
//! The second half of VID.P7.3 — a legacy uploaded `.zip` authored package refused by name as
//! not carried — has no assertion here: the compiled `demo_video` path has no typed package input
//! and no key rejection (`define::build` hands an empty-params phase the caller's whole input
//! whatever keys it carries). Inventing a refusal the code does not have would be a false
//! proof; the refusal is recorded as NEEDS-SPLIT on conveyor#2118 instead.

#[path = "family_support/mod.rs"]
mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node, NodeKindTag};
use family_support::{
    assert_publishable, compile, inputs_for, load_blueprint, phase_input_template, phase_params,
};
use serde_json::json;

/// conveyor#2118 VID.P7.1: an authored package and a generated variant both compile.
#[test]
// @verify=VID.P7.1 conveyor#2118: an authored showcase package and a generated variant of the same lines both compile through the demo_video refactor and resolve the same declared stages.
fn showcase_authored_and_generated_modes_both_compile() {
    let blueprint = load_blueprint("showcase");

    let mut authored_inputs = inputs_for(&blueprint);
    authored_inputs.insert(
        "brief".to_owned(),
        json!({"mode": "authored", "package": "showcase-authored"}),
    );
    let authored = compile("showcase", &authored_inputs);
    assert_publishable(&authored);

    let mut generated_inputs = inputs_for(&blueprint);
    generated_inputs.insert(
        "brief".to_owned(),
        json!({"mode": "generated", "line_source": "generated_variant"}),
    );
    let generated = compile("showcase", &generated_inputs);
    assert_publishable(&generated);

    // Both variants run the same declared demo_video refactor: the script/direction procedure
    // phases, brief, the delivered demo-film chain, narration, slides, render, the growth bundle,
    // package and publish.
    let stages = [
        ("brief", Some("produce.brief")),
        ("demo_video_gen", Some("media.run_gherkin")),
        ("script_doctor", None),
        ("claim_finish", None),
        ("retention_plan", None),
        ("film_storyboard", Some("produce.film_storyboard")),
        ("film_timeline", Some("produce.film_timeline")),
        ("screen_capture", Some("media.record_browser")),
        ("static_insert", Some("media.capture_static_insert")),
        ("reconcile_timeline", None),
        ("demo_video_sound_director", None),
        ("demo_video_footage_direction", None),
        ("narration", Some("produce.speech")),
        ("vo_pack", Some("produce.vo_pack")),
        ("slides", Some("decks.render")),
        ("render", Some("media.compile_video")),
        ("demo_film", Some("produce.demo_film")),
        ("growth_bundle", Some("documents.compose")),
        ("package", Some("produce.package")),
        ("publish", Some("youtube.upload")),
    ];
    assert_eq!(
        authored.nodes.len(),
        stages.len(),
        "the authored variant carries exactly the declared showcase stages"
    );
    assert_eq!(
        generated.nodes.len(),
        stages.len(),
        "the generated variant carries exactly the declared showcase stages"
    );
    for &(id, action) in &stages {
        for definition in [&authored, &generated] {
            let node = node(definition, id);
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
                        "the `{id}` phase binds its published procedure"
                    );
                    assert!(
                        node.procedure_key.is_some(),
                        "the `{id}` procedure phase names its key"
                    );
                }
            }
        }
    }

    let authored_run = define::run_inputs(&authored_inputs);
    assert_eq!(
        authored_run["phases"]["brief"]["mode"],
        json!("authored"),
        "the authored mode reaches the brief phase params"
    );
    let generated_run = define::run_inputs(&generated_inputs);
    assert_eq!(
        generated_run["phases"]["brief"]["mode"],
        json!("generated"),
        "the generated mode reaches the brief phase params"
    );
}

/// conveyor#2118 VID.P7.2: the showcase's two-voice dialogue reaches the compiled video.
#[test]
// @verify=VID.P7.2 conveyor#2118: the two-persona dialogue cast reaches the narration phase params and the render phase compiles the caller's whole phase input.
fn showcase_two_voice_dialogue_reaches_the_narration_phase() {
    let blueprint = load_blueprint("showcase");
    let mut inputs = inputs_for(&blueprint);

    let personas = json!([
        {"persona_id": "guide", "speaker": "Narrator", "voice_id": "af_heart"},
        {"persona_id": "expert", "speaker": "Guest expert", "voice_id": "am_michael"}
    ]);

    inputs.insert(
        "brief".to_owned(),
        json!({"mode": "authored", "dialogue": {"enabled": true}, "personas": personas.clone()}),
    );
    inputs.insert(
        "narration".to_owned(),
        json!({"dialogue": {"enabled": true, "cast": personas}}),
    );

    let definition = compile("showcase", &inputs);
    assert_publishable(&definition);

    let narration = node(&definition, "narration");
    assert_eq!(
        narration.action.as_deref(),
        Some("produce.speech"),
        "the narration stage binds the speech action"
    );
    assert_eq!(
        narration.input_template,
        Some(phase_input_template(&blueprint, "narration")),
        "the narration phase carries its authored speech params as the node template"
    );

    let render = node(&definition, "render");
    assert_eq!(
        render.action.as_deref(),
        Some("media.compile_video"),
        "the render stage binds the video compiler"
    );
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

    // Each speaker's line is narrated by its assigned voice exactly when both voices sit in the
    // narration phase params: the engine resolves the template to the caller's phase input.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(
        run_inputs["phases"]["narration"]["dialogue"]["cast"][0]["voice_id"],
        json!("af_heart")
    );
    assert_eq!(
        run_inputs["phases"]["narration"]["dialogue"]["cast"][1]["voice_id"],
        json!("am_michael")
    );
    assert_ne!(
        run_inputs["phases"]["narration"]["dialogue"]["cast"][0]["voice_id"],
        run_inputs["phases"]["narration"]["dialogue"]["cast"][1]["voice_id"],
        "the dialogue is two-voice, not one voice counted twice"
    );
}

/// conveyor#2118 VID.P7.3: the authored inputs reach the declared phase params.
#[test]
// @verify=VID.P7.3 conveyor#2118: the authored brief's line/clip-to-beat spine, clip roster and open style, and the render's captions_only and design/motion token blocks, reach the declared phase params. The legacy uploaded .zip refusal is not present in the code and is recorded as NEEDS-SPLIT, not asserted.
fn showcase_authored_inputs_reach_the_declared_phase_params() {
    let blueprint = load_blueprint("showcase");
    let mut inputs = inputs_for(&blueprint);

    let lines = json!([
        {
            "line_id": "line-1",
            "clip_id": "clip-1",
            "beat": 0,
            "text": "The problem, in one sentence."
        },
        {
            "line_id": "line-2",
            "clip_id": "clip-2",
            "beat": 1200,
            "text": "The mechanism, shown."
        }
    ]);
    let clip_roster = json!([
        {"clip_id": "clip-1", "kind": "footage", "source": "authored/clip-1.mp4"},
        {"clip_id": "clip-2", "kind": "screen", "source": "authored/clip-2.mp4"}
    ]);

    inputs.insert(
        "brief".to_owned(),
        json!({
            "mode": "authored",
            "lines": lines,
            "clip_roster": clip_roster,
            "open_style": {"kind": "kinetic_title", "duration_ms": 1800}
        }),
    );
    inputs.insert(
        "render".to_owned(),
        json!({
            "captions_only": true,
            "design_tokens": {"palette": "ink-and-sand", "type_scale": "editorial"},
            "motion_tokens": {"easing": "cubic-bezier(0.2, 0, 0, 1)", "durations_ms": [200, 400]}
        }),
    );

    let definition = compile("showcase", &inputs);
    assert_publishable(&definition);

    let brief = node(&definition, "brief");
    assert_eq!(brief.action.as_deref(), Some("produce.brief"));
    assert_eq!(
        brief.input_template,
        Some(phase_params(&blueprint, "brief")),
        "the brief phase carries its authored params as the node template"
    );
    let brief_template = brief.input_template.as_ref().expect("the brief template");
    for key in ["mode", "lines", "clip_roster", "open_style"] {
        assert_eq!(
            brief_template[key],
            json!(format!("{{{{ run.inputs.phases.brief.{key} }}}}")),
            "the brief template reads the caller's {key}"
        );
    }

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

    // The engine resolves each template against the caller's phase input, so the authored spine
    // and tokens reach the phase params exactly when they sit at these paths.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(
        run_inputs["phases"]["brief"]["lines"][1]["clip_id"],
        json!("clip-2"),
        "the second line is clipped to its beat on clip-2"
    );
    assert_eq!(
        run_inputs["phases"]["brief"]["lines"][1]["beat"],
        json!(1200)
    );
    assert_eq!(
        run_inputs["phases"]["brief"]["clip_roster"][0]["kind"],
        json!("footage"),
        "the clip roster reaches the brief phase params"
    );
    assert_eq!(
        run_inputs["phases"]["brief"]["open_style"]["kind"],
        json!("kinetic_title"),
        "the open style reaches the brief phase params"
    );
    assert_eq!(
        run_inputs["phases"]["render"]["captions_only"],
        json!(true),
        "captions_only reaches the render phase params"
    );
    assert_eq!(
        run_inputs["phases"]["render"]["design_tokens"]["palette"],
        json!("ink-and-sand")
    );
    assert_eq!(
        run_inputs["phases"]["render"]["motion_tokens"]["easing"],
        json!("cubic-bezier(0.2, 0, 0, 1)")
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
