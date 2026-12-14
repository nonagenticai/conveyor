//! @verify=W2.1 — the knowledge floor's lesson controls parse in parity order, with no prefill.
//!
//! The scenario is the catalog contract: `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost label or an invented prefill is caught
//! here, natively, before any browser runs. The parity reference is
//! `apps/walk/src/destinations/{knowledge,memory}.js` (wave 2 of the GEMBA-WALK rollout,
//! measured 2026-12-12): each route opens the lesson lifecycle with an empty `initial`.

use walk_game::destinations::screens;

#[test]
fn the_wave2_lesson_actions_parse_in_parity_order() {
    let catalog = screens::load();

    for path in ["/knowledge", "/knowledge/memory"] {
        let screen = catalog
            .iter()
            .find(|screen| screen.path == path)
            .unwrap_or_else(|| panic!("the catalog has a {path} screen"));

        let order: Vec<&str> = screen
            .actions
            .iter()
            .map(|row| row.action.as_str())
            .collect();
        assert_eq!(
            order,
            ["lessons.propose", "lessons.review", "lessons.promote"],
            "{path}: the parity client's order"
        );
        let labels: Vec<&str> = screen.actions.iter().map(|row| row.label()).collect();
        assert_eq!(
            labels,
            ["Propose a lesson", "Review a lesson", "Promote a lesson"],
            "{path}: the parity labels"
        );
        for action in &screen.actions {
            assert!(
                action
                    .input
                    .as_object()
                    .is_some_and(|object| object.is_empty()),
                "{path}: {} opens with empty input",
                action.action
            );
        }
    }
}
