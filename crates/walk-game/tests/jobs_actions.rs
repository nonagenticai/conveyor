//! @verify=JOBS.1 — the catalog's Jobs actions parse in order, with their prefill, and the
//! bindings read carries its row action.
//!
//! The scenario is the catalog contract: `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost placeholder or a row action on the
//! wrong read is caught here, natively, before any browser runs.

use walk_game::destinations::screens;

#[test]
fn the_jobs_actions_parse_in_order() {
    let catalog = screens::load();
    let jobs = catalog
        .iter()
        .find(|screen| screen.path == "/jobs")
        .expect("the catalog has a /jobs screen");

    let order: Vec<&str> = jobs.actions.iter().map(|row| row.action.as_str()).collect();
    assert_eq!(
        order,
        ["job_releases.publish", "job_bindings.create"],
        "the parity client's order: Publish release, then Create binding"
    );
    assert_eq!(jobs.actions[0].label(), "Publish release");
    assert_eq!(jobs.actions[1].label(), "Create binding");
    for action in &jobs.actions {
        assert_eq!(
            action.input.get("job_id").and_then(|value| value.as_str()),
            Some("@0:/items/0/id"),
            "{} pre-fills the catalogue row's id",
            action.action
        );
    }

    let bindings = jobs
        .read_specs()
        .into_iter()
        .find(|read| read.action == "job_bindings.list")
        .expect("the catalog has the bindings read");
    assert_eq!(bindings.row_actions.len(), 1, "one row action");
    let row = &bindings.row_actions[0];
    assert_eq!(row.action, "runs.create");
    assert_eq!(row.label, "Start run");
    assert_eq!(row.field, "id", "the binding row's own id fills the input");
    assert_eq!(row.key, "job_binding_id");
    assert!(!row.destructive);
}
