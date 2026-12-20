//! `promo` per-type proofs for the video family (conveyor#2118, VID.P4.1 and VID.P4.2).
//!
//! A promotion's caller-facing variants — the audience, value proposition, CTA, link and
//! instructions it is briefed with, and the format and caption mode each render is cut to — must
//! reach the phases that act on them. Every `promo` phase carries empty committed params, so the
//! compiler hands each phase the caller's whole phase input (`{{ run.inputs.phases.<id> }}`); the
//! tests supply the variants under the blueprint's real phase ids and prove each value sits at
//! exactly the path its node template reads.

#[path = "family_support/mod.rs"]
mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node, NodeKindTag};
use family_support::{assert_publishable, compile, inputs_for, load_blueprint};
use serde_json::json;

/// conveyor#2118 VID.P4.1: a promo runs the full stage list.
#[test]
// @verify=VID.P4.1 conveyor#2118: the promo brief's audience, value proposition, CTA, link and instructions reach the phases that act on them over the full stage list.
fn promo_runs_the_full_stage_list() {
    let blueprint = load_blueprint("promo");
    let mut inputs = inputs_for(&blueprint);

    let audience = "small-team founders";
    let value_proposition = "ship a review deck before the coffee goes cold";
    let cta = "Start the free trial";
    let link = "https://example.test/trial";
    let instructions = "Warm and concise, no hype; end on the CTA.";

    inputs.insert(
        "brief".to_owned(),
        json!({
            "audience": audience,
            "value_proposition": value_proposition,
            "cta": cta,
            "link": link,
            "instructions": instructions,
        }),
    );

    let definition = compile("promo", &inputs);
    assert_publishable(&definition);

    // The full stage list: the analysis and direction phases, the authored narration, the
    // brief/script chain, the growth bundle and the render.
    let stages = [
        ("promo_analyze", Some("analyse.content")),
        ("brief", Some("produce.brief")),
        ("script", Some("produce.script")),
        ("promo_narrate", Some("produce.speech")),
        ("promo_image_prompts", Some("media.generate_image")),
        ("promo_visual_director", None),
        ("promo_footage_direction", None),
        ("promo_sound_director", None),
        ("promo_motion_brief", Some("media.record_browser")),
        ("source_ingest", Some("webscraper.scrape_bulk")),
        ("asset_search", Some("media_discovery.search")),
        ("growth_bundle", Some("documents.compose")),
        ("slides", Some("decks.render")),
        ("render", Some("media.compile_video")),
    ];
    assert_eq!(
        definition.nodes.len(),
        stages.len(),
        "the definition carries exactly the fourteen declared promo stages"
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
                    "the `{id}` direction phase binds its published procedure"
                );
                assert!(
                    node.procedure_key
                        .as_deref()
                        .is_some_and(|key| key.starts_with("merqi.promo.")),
                    "the `{id}` direction phase names its procedure key: {:?}",
                    node.procedure_key
                );
            }
        }
    }

    // The brief phase carries its authored params as the node template and reads the caller's
    // authored variants through it.
    let brief = node(&definition, "brief");
    assert_eq!(brief.action.as_deref(), Some("produce.brief"));
    assert_eq!(
        brief.input_template,
        Some(family_support::phase_params(&blueprint, "brief")),
        "the brief phase carries its authored params as the node template"
    );
    let brief_template = brief.input_template.as_ref().expect("the brief template");
    for key in [
        "audience",
        "value_proposition",
        "cta",
        "link",
        "instructions",
    ] {
        assert_eq!(
            brief_template[key],
            json!(format!("{{{{ run.inputs.phases.brief.{key} }}}}")),
            "the brief template reads the caller's {key}"
        );
    }

    // The engine resolves the template against the caller's phase input, so the brief's variants
    // reach the phase params exactly when they sit at that path.
    let run_inputs = define::run_inputs(&inputs);
    assert_eq!(run_inputs["phases"]["brief"]["audience"], json!(audience));
    assert_eq!(
        run_inputs["phases"]["brief"]["value_proposition"],
        json!(value_proposition)
    );
    assert_eq!(run_inputs["phases"]["brief"]["cta"], json!(cta));
    assert_eq!(run_inputs["phases"]["brief"]["link"], json!(link));
    assert_eq!(
        run_inputs["phases"]["brief"]["instructions"],
        json!(instructions)
    );
}

/// conveyor#2118 VID.P4.2: each format and caption mode is honoured.
#[test]
// @verify=VID.P4.2 conveyor#2118: the four formats (16x9, 9x16, 1x1, 4x5) and three caption modes (none, burned_in, overlay) reach the render phase's declared params.
fn promo_formats_and_caption_modes() {
    let blueprint = load_blueprint("promo");

    for format in ["16x9", "9x16", "1x1", "4x5"] {
        for captions in ["none", "burned_in", "overlay"] {
            let mut inputs = inputs_for(&blueprint);
            inputs.insert(
                "render".to_owned(),
                json!({"format": format, "captions": captions}),
            );

            let definition = compile("promo", &inputs);
            assert_publishable(&definition);

            let render = node(&definition, "render");
            assert_eq!(
                render.action.as_deref(),
                Some("media.compile_video"),
                "{format}/{captions}: the render stage compiles the video"
            );
            let render_params = render
                .input_template
                .as_ref()
                .expect("{format}/{captions}: the render phase carries its committed params");
            for key in ["shots", "cadence", "width", "height", "name"] {
                assert_eq!(
                    render_params[key],
                    json!(format!("{{{{ run.inputs.phases.render.{key} }}}}")),
                    "{format}/{captions}: the render phase reads the caller's {key}"
                );
            }

            let run_inputs = define::run_inputs(&inputs);
            assert_eq!(
                run_inputs["phases"]["render"]["format"],
                json!(format),
                "{format}/{captions}: the format reaches the render params"
            );
            assert_eq!(
                run_inputs["phases"]["render"]["captions"],
                json!(captions),
                "{format}/{captions}: the caption mode reaches the render params"
            );
        }
    }
}

/// The compiled node for a blueprint phase id.
fn node<'a>(definition: &'a Definition, id: &str) -> &'a Node {
    definition
        .nodes
        .iter()
        .find(|node| node.id.as_str() == id)
        .unwrap_or_else(|| panic!("the compiled definition has a `{id}` node"))
}
