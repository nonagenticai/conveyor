//! #2111 P4 — the slide stage consumes #1976's animation unit, never a second renderer.
//!
//! The blueprint phase list is the stage binding: `conveyor_produce::define::build` compiles
//! each phase to exactly one node — an `action` node unless the phase binds a published
//! procedure — so an unbound stage node's action is the action the stage invokes. An animated
//! slide stage binds #1976's registered `decks.animate` (merged by #2062); a static slide stage
//! binds `decks.render`, whose input requires no animation member.
//!
//! The clip production itself is proven by `crates/actions/tests/deck_animate.rs` —
//! `one_invocation_renders_stores_and_assembles_every_slide` records one `media.produce_video`
//! job per slide, stores the clip documents in slide order and assembles them. This file proves
//! the *stage* dispatches that action and not `decks.render`.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_produce::{define, manifest};
use serde_json::{Value, json};

/// The phase order the compiled definition carries: `(phase id, action)` per node.
fn nodes(manifest: &manifest::Manifest, key: &str) -> Vec<(String, Option<String>)> {
    let blueprint = manifest
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == key)
        .unwrap_or_else(|| panic!("blueprint `{key}` is committed"));
    // Only a phase whose committed params are empty or read its own caller input takes one; a
    // self-contained phase (e.g. `website_review`'s `store`, composed from run/step references)
    // refuses a caller key, exactly as `define::build` documents.
    let inputs: BTreeMap<String, Value> = blueprint
        .phases
        .iter()
        .filter(|phase| {
            let own = format!("run.inputs.phases.{}", phase.id);
            fn has_own(value: &Value, own: &str) -> bool {
                match value {
                    Value::String(text) => text.contains(own),
                    Value::Array(items) => items.iter().any(|item| has_own(item, own)),
                    Value::Object(map) => map.values().any(|item| has_own(item, own)),
                    _ => false,
                }
            }
            match &phase.params {
                Value::Object(map) => map.is_empty() || has_own(&phase.params, &own),
                _ => false,
            }
        })
        .map(|phase| (phase.id.clone(), json!({})))
        .collect();
    let definition =
        define::build(blueprint, &inputs).unwrap_or_else(|error| panic!("{key}: {error}"));
    definition
        .nodes
        .into_iter()
        .map(|node| (node.id, node.action))
        .collect()
}

fn action<'a>(nodes: &'a [(String, Option<String>)], phase: &str) -> &'a str {
    nodes
        .iter()
        .find(|(id, _)| id == phase)
        .and_then(|(_, action)| action.as_deref())
        .unwrap_or_else(|| panic!("no action node for phase `{phase}`"))
}

fn position(nodes: &[(String, Option<String>)], phase: &str) -> usize {
    nodes
        .iter()
        .position(|(id, _)| id == phase)
        .unwrap_or_else(|| panic!("no node for phase `{phase}`"))
}

fn loaded() -> manifest::Manifest {
    manifest::load_all(&conveyor_actions::registry().names())
        .expect("every committed blueprint loads against the live registry")
}

/// @verify=M5A-DK-4.1
#[test]
fn an_animated_slide_stage_uses_the_animation_action() {
    // #1976's action is registered, and its output is the animation unit's: one stored
    // `video/mp4` clip document per slide and the motion plan's deterministic identity.
    let registered = conveyor_actions::registry();
    let animate = registered
        .get("decks.animate")
        .expect("decks.animate is registered (#1976, merged by #2062)");
    let output = animate.output_schema();
    let properties = output["properties"]
        .as_object()
        .expect("decks.animate declares an output object");
    for member in ["clip_document_ids", "plan_hash"] {
        assert!(
            properties.contains_key(member),
            "decks.animate returns the animation unit's `{member}`"
        );
    }
    assert!(
        properties["clip_document_ids"]["description"]
            .as_str()
            .unwrap_or_default()
            .contains("video/mp4"),
        "the clips are the animation unit's stored video documents"
    );
    assert!(
        properties["plan_hash"]["description"]
            .as_str()
            .unwrap_or_default()
            .contains("conveyor_motion::plan_hash"),
        "the clip identity is the motion unit's plan hash"
    );

    // The slide stage that requests animation (`lesson`) binds the animation action as its own
    // phase, after the static slides it animates — and not `decks.render`.
    let manifest = loaded();
    let lesson = nodes(&manifest, "lesson");
    assert_eq!(
        action(&lesson, "slides"),
        "decks.render",
        "the still slides are the static renderer's"
    );
    assert_eq!(
        action(&lesson, "animate"),
        "decks.animate",
        "the animated leg is #1976's action, not a second renderer"
    );
    assert!(
        position(&lesson, "animate") > position(&lesson, "slides"),
        "the animation leg runs after the slides it animates"
    );

    // The two design blueprints that request animation bind the same action.
    for key in ["web_design", "web_design_v2"] {
        assert_eq!(
            action(&nodes(&manifest, key), "animate"),
            "decks.animate",
            "`{key}` requests animation through the animation unit"
        );
    }
}

/// @verify=M5A-DK-4.2
#[test]
fn a_static_slide_stage_uses_decks_render() {
    // The six render rows compile to `decks.render` action nodes.
    let manifest = loaded();
    const STATIC_ROWS: [(&str, &str); 6] = [
        ("cro_audit", "slides"),
        ("demo_video", "slides"),
        ("lesson", "slides"),
        ("promo", "slides"),
        ("seo_audit", "slides"),
        ("website_review", "slides"),
    ];
    for (key, phase) in STATIC_ROWS {
        assert_eq!(
            action(&nodes(&manifest, key), phase),
            "decks.render",
            "`{key}/{phase}` is the static slide stage"
        );
    }

    // `decks.render`'s input is the deck, the format and the base: no animation member is
    // required, and a deck that carries none deserializes.
    let render = conveyor_actions::registry()
        .get("decks.render")
        .expect("decks.render is registered");
    let schema = render.input_schema();
    let properties: BTreeSet<&str> = schema["properties"]
        .as_object()
        .expect("decks.render declares an input object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        properties,
        BTreeSet::from(["base", "deck", "format"]),
        "decks.render adds no animation member to its input"
    );

    let input: conveyor_actions::deck::DeckRenderIn = serde_json::from_value(json!({
        "deck": {
            "title": "Static deck",
            "slides": [
                {"layout": "title", "title": "Opening", "subtitle": null}
            ]
        },
        "format": "pptx"
    }))
    .expect("a static deck needs no animation member");
    assert!(
        input.deck.animation.is_empty(),
        "the static invocation carries the animation unit's empty default"
    );
}
