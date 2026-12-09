// The game's studio destination row (conveyor#1824).
//
// @verify=walk-studio-1
//
// The catalog is the census-derived contract: the `/studio` screen carries the action console and
// names every content action it plans, including `produce.redesign`, which is not a registered
// action yet — the destination renders an honest planned state rather than pretending it is absent.

use walk_game::destinations::screens;

const CONTENT_ACTIONS: [&str; 10] = [
    "produce.speech",
    "media.transcribe",
    "media.record_browser",
    "media.run_gherkin",
    "produce.redesign",
    "decks.render",
    "media.produce_video",
    "media.compile_video",
    "media.thumbnail",
    "media.probe_video",
];

#[test]
fn the_studio_row_carries_the_content_actions_it_plans() {
    let screens = screens::load();
    let studio = screens
        .iter()
        .find(|screen| screen.path == "/studio")
        .expect("the /studio screen row");
    assert!(
        studio.console,
        "the studio destination owns the action console"
    );
    for action in CONTENT_ACTIONS {
        assert!(
            studio.planned.iter().any(|planned| planned == action),
            "{action} is named on the /studio row"
        );
    }
}

#[test]
fn a_screen_without_planned_actions_parses_as_before() {
    let screens = screens::load();
    let feedback = screens
        .iter()
        .find(|screen| screen.path == "/feedback")
        .expect("the /feedback screen row");
    assert!(feedback.planned.is_empty());
}
