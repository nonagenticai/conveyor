//! #2111 P3 — the seven slide stage rows bind one renderer.
//!
//! The M1 rows PR-P53, PR-P85, PR-P106, PR-P119, PR-P132, PR-P154 and PR-P155 are carried by
//! the committed blueprint data: the six render rows bind `decks.render` and the
//! website-review slide-plan row binds `analyse.assess`. The blueprint phase is the stage's
//! binding — the manifest is the measurement source (M2 §4) and `conveyor_produce::define`
//! compiles each unbound phase to exactly one action node (a procedure-bound phase compiles to
//! a procedure node).
//!
//! `PR-P132` (`showcase_slides`) is carried by `demo_video`: issue #2111's open question 1
//! settles the showcase project on `demo_video`, with no second blueprint.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_produce::manifest;
use serde_json::Value;

/// One M1 slide row: its inventory id, the blueprint carrying it, the phase and the action.
const ROWS: [(&str, &str, &str, &str); 7] = [
    ("PR-P53", "cro_audit", "slides", "decks.render"),
    ("PR-P85", "lesson", "slides", "decks.render"),
    ("PR-P106", "promo", "slides", "decks.render"),
    ("PR-P119", "seo_audit", "slides", "decks.render"),
    ("PR-P132", "demo_video", "slides", "decks.render"),
    ("PR-P154", "website_review", "slide_plan", "analyse.assess"),
    ("PR-P155", "website_review", "slides", "decks.render"),
];

/// The blueprints the issue names as gaining a slides phase.
const SLIDE_BEARING: [&str; 5] = [
    "cro_audit",
    "demo_video",
    "promo",
    "seo_audit",
    "website_review",
];

fn loaded() -> manifest::Manifest {
    manifest::load_all(&conveyor_actions::registry().names())
        .expect("every committed blueprint loads against the live registry")
}

/// @verify=M5A-DK-3.1
#[test]
fn the_seven_slide_stage_rows_bind_one_renderer() {
    let manifest = loaded();
    let by_key: BTreeMap<&str, &manifest::Blueprint> = manifest
        .blueprints
        .iter()
        .map(|blueprint| (blueprint.key.as_str(), blueprint))
        .collect();

    for (row, key, phase_id, action) in ROWS {
        let blueprint = by_key
            .get(key)
            .unwrap_or_else(|| panic!("{row}: blueprint `{key}` is committed"));
        let phase = blueprint
            .phases
            .iter()
            .find(|phase| phase.id == phase_id)
            .unwrap_or_else(|| panic!("{row}: `{key}` carries no phase `{phase_id}`"));
        assert_eq!(
            phase.action, action,
            "{row}: `{key}/{phase_id}` must bind `{action}`"
        );
    }

    // The five blueprints that lacked a slides phase now carry one.
    for key in SLIDE_BEARING {
        let blueprint = by_key
            .get(key)
            .unwrap_or_else(|| panic!("blueprint `{key}` is committed"));
        assert!(
            blueprint.phases.iter().any(|phase| phase.id == "slides"),
            "blueprint `{key}` carries a slides phase"
        );
    }

    // The six render rows are exactly the phases bound to `decks.render`; a seventh would be a
    // second deck stage the inventory does not declare.
    let mut render_phases: Vec<(&str, &str)> = Vec::new();
    for blueprint in &manifest.blueprints {
        for phase in &blueprint.phases {
            if phase.action == "decks.render" {
                render_phases.push((blueprint.key.as_str(), phase.id.as_str()));
            }
        }
    }
    let expected: BTreeSet<(&str, &str)> = ROWS
        .iter()
        .filter(|(_, _, _, action)| *action == "decks.render")
        .map(|(_, key, phase, _)| (*key, *phase))
        .collect();
    assert_eq!(
        render_phases.into_iter().collect::<BTreeSet<_>>(),
        expected,
        "the six render rows are the whole set of `decks.render` phases"
    );

    // The plan row is the only slide plan, and it resolves to the assessment action.
    let mut plans: Vec<(&str, &str)> = Vec::new();
    for blueprint in &manifest.blueprints {
        for phase in &blueprint.phases {
            if phase.id == "slide_plan" {
                plans.push((blueprint.key.as_str(), phase.action.as_str()));
            }
        }
    }
    assert_eq!(
        plans,
        vec![("website_review", "analyse.assess")],
        "the one slide plan row resolves to `analyse.assess`"
    );

    // The phase order settled at delivery, against the captured stage order: the slides run
    // after the content stage that feeds them and before the deliverable they render into. The
    // slide plan runs before the report (issue open question 2's default).
    for (key, earlier, later) in [
        ("cro_audit", "analyse", "slides"),
        ("cro_audit", "slides", "report"),
        ("seo_audit", "analyse", "slides"),
        ("seo_audit", "slides", "report"),
        ("promo", "script", "slides"),
        ("promo", "slides", "render"),
        ("website_review", "analyse", "slide_plan"),
        ("website_review", "slide_plan", "slides"),
        ("website_review", "slides", "report"),
        ("demo_video", "narration", "slides"),
        ("demo_video", "slides", "render"),
    ] {
        let blueprint = by_key
            .get(key)
            .unwrap_or_else(|| panic!("blueprint `{key}` is committed"));
        let position = |phase: &str| {
            blueprint
                .phases
                .iter()
                .position(|candidate| candidate.id == phase)
                .unwrap_or_else(|| panic!("`{key}` has no phase `{phase}`"))
        };
        assert!(
            position(earlier) < position(later),
            "`{key}`: `{earlier}` must run before `{later}` (the captured stage order)"
        );
    }
}

/// @verify=M5A-DK-3.2
#[test]
fn no_second_deck_renderer_exists() {
    // The registered deck surface: the static renderer, #1976's animation composer, and the
    // persisted media path. Nothing else may appear without this test reding.
    let registered = conveyor_actions::registry().names();
    let deck_actions: BTreeSet<&str> = registered
        .iter()
        .copied()
        .filter(|name| name.to_ascii_lowercase().contains("deck"))
        .collect();
    // #2331: `produce.deck` is §10.4's alias for `decks.render` — it calls `decks_render`, same
    // renderer (`crates/deck`), so this stays "no second renderer"; a new renderer still reds it.
    // #2346: `decks.slide_preview` calls `conveyor_deck::to_pngs`, the same renderer `decks.render`'s
    // `png` archive uses; `decks.templates` renders nothing (a layout catalogue). Neither is a renderer.
    assert_eq!(
        deck_actions,
        BTreeSet::from([
            "decks.animate",
            "decks.render",
            "decks.slide_preview",
            "decks.templates",
            "media.generate_deck",
            "produce.deck",
        ]),
        "the only deck entry points are `decks.render`, `decks.animate`, `media.generate_deck`, #2331's `produce.deck` alias, and #2346's `decks.slide_preview` (→ `to_pngs`) and `decks.templates` (no renderer)"
    );

    // No committed phase binds a second renderer. `media.generate_deck` is the persisted entry
    // point a caller invokes directly (CI-A17: no blueprint phase binds it), not a stage.
    let manifest = loaded();
    for blueprint in &manifest.blueprints {
        for phase in &blueprint.phases {
            let action = phase.action.to_ascii_lowercase();
            if action.contains("deck") || action.contains("slide") || action.contains("pptx") {
                assert!(
                    matches!(phase.action.as_str(), "decks.render" | "decks.animate"),
                    "blueprint `{}` phase `{}` binds `{}`; the slide stages bind `decks.render` \
                     or #1976's `decks.animate`, never a second renderer",
                    blueprint.key,
                    phase.id,
                    phase.action
                );
            }
        }
    }
}

/// @verify=U3.P3.1
#[test]
fn the_slide_plan_params_are_authored_and_the_slides_bind_the_renderer() {
    let manifest = loaded();
    let website_review = manifest
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "website_review")
        .expect("website_review is committed");
    let slide_plan = website_review
        .phases
        .iter()
        .find(|phase| phase.id == "slide_plan")
        .expect("website_review carries slide_plan");
    assert_eq!(slide_plan.action, "analyse.assess");
    let plan_params = slide_plan
        .params
        .as_object()
        .expect("slide_plan params is an object");
    for key in [
        "document_id",
        "url",
        "rubric",
        "slide_count",
        "theme",
        "aspect",
        "title_card",
        "ken_burns",
        "source",
    ] {
        let expected = format!("{{{{ run.inputs.phases.slide_plan.{key} }}}}");
        assert_eq!(
            plan_params.get(key).and_then(Value::as_str),
            Some(expected.as_str()),
            "slide_plan.{key} must read the caller's authored plan value"
        );
    }

    let slides = website_review
        .phases
        .iter()
        .find(|phase| phase.id == "slides")
        .expect("website_review carries slides");
    assert_eq!(
        slides.action, "decks.render",
        "the website_review slides bind the offline deck renderer"
    );
    let slide_params = slides
        .params
        .as_object()
        .expect("slides params is an object");
    for key in [
        "deck",
        "format",
        "base",
        "theme",
        "aspect",
        "presenter_notes",
        "captions_policy",
        "source",
        "title_card",
        "ken_burns",
        "slide_durations_ms",
        "title_card_duration_ms",
    ] {
        let expected = format!("{{{{ run.inputs.phases.slides.{key} }}}}");
        assert_eq!(
            slide_params.get(key).and_then(Value::as_str),
            Some(expected.as_str()),
            "slides.{key} must read the caller's authored slide value"
        );
    }

    // Every slide row in the seed carries non-empty authored params and binds its declared tool;
    // the website-review plan row carries its plan params.
    let path = format!(
        "{}/../../seed/content-stages.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    let stages: Value =
        serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let mut slide_rows = 0;
    for row in rows {
        let stage = row["stage"].as_str().expect("a stage name");
        if !stage.ends_with("_slides") && stage != "website_review_slide_plan" {
            continue;
        }
        let id = row["id"].as_str().expect("a row id");
        let params = row["params"]
            .as_object()
            .unwrap_or_else(|| panic!("{id} ({stage}): params is not an object"));
        assert!(
            !params.is_empty(),
            "{id} ({stage}): params must be non-empty"
        );
        if stage == "website_review_slide_plan" {
            assert_eq!(
                row["action"].as_str(),
                Some("analyse.assess"),
                "{id}: the plan row"
            );
            for key in ["slide_count", "theme", "aspect", "source"] {
                assert!(
                    params.get(key).is_some(),
                    "{id}: the plan row carries {key}"
                );
            }
        } else {
            assert_eq!(
                row["action"].as_str(),
                Some("decks.render"),
                "{id}: slides bind the offline deck renderer"
            );
            slide_rows += 1;
        }
    }
    assert_eq!(slide_rows, 6, "the six slide rows bind the renderer");
}
