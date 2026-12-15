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
