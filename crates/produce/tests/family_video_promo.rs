//! `promo` per-type proofs for the video family (conveyor#2118, VID.P4.1 and VID.P4.2).
//!
//! A promotion's caller-facing variants — the audience, value proposition, CTA, link and
//! instructions it is briefed with, and the format and caption mode each render is cut to — must
//! reach the phases that act on them. Every `promo` phase carries empty committed params, so the
//! compiler hands each phase the caller's whole phase input (`{{ run.inputs.phases.<id> }}`); the
//! tests supply the variants under the blueprint's real phase ids and prove each value sits at
//! exactly the path its node template reads.

mod family_support;

use conveyor_produce::define;
use conveyor_workflow::definition::{Definition, Node};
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

    // The full stage list: brief, script, narration, source ingest, asset search, growth bundle,
    // slides and render.
    let stages = [
        ("brief", "produce.brief"),
        ("script", "produce.script"),
        ("promo_narrate", "produce.speech"),
        ("source_ingest", "webscraper.scrape_bulk"),
        ("asset_search", "media_discovery.search"),
        ("growth_bundle", "documents.compose"),
        ("slides", "decks.render"),
        ("render", "media.compile_video"),
    ];
    assert_eq!(
        definition.nodes.len(),
        stages.len(),
        "the definition carries exactly the seven declared promo stages"
    );
    for &(id, action) in &stages {
        assert_eq!(
            node(&definition, id).action.as_deref(),
            Some(action),
            "the `{id}` stage resolves to `{action}`"
        );
    }

    // The brief phase carries empty committed params, so it reads the caller's whole phase input.
    let brief = node(&definition, "brief");
    assert_eq!(brief.action.as_deref(), Some("produce.brief"));
    assert_eq!(
        brief.input_template,
        Some(json!("{{ run.inputs.phases.brief }}")),
        "the brief phase reads the caller's whole phase input"
    );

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
