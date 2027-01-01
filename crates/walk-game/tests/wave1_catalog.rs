//! @verify=W1.1 — the design room's action surfaces parse in parity order, with their prefill,
//! and the model-views read carries its row action.
//!
//! The scenario is the catalog contract: `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost placeholder or a row action on the wrong
//! read is caught here, natively, before any browser runs. The parity reference is
//! `apps/walk/src/destinations/{architecture,adm,models,requirements}.js` (wave 1 of the
//! GEMBA-WALK rollout, measured 2026-12-12).

use walk_game::destinations::screens;

fn screen<'a>(catalog: &'a [screens::ScreenSpec], path: &str) -> &'a screens::ScreenSpec {
    catalog
        .iter()
        .find(|screen| screen.path == path)
        .unwrap_or_else(|| panic!("the catalog has a {path} screen"))
}

/// The ordered names of a screen's reads: the action, or the path of a literal GET.
fn read_order(screen: &screens::ScreenSpec) -> Vec<String> {
    screen
        .read_specs()
        .into_iter()
        .map(|read| read.get.unwrap_or(read.action))
        .collect()
}

#[test]
fn the_wave1_actions_parse_in_parity_order() {
    let catalog = screens::load();

    // `/architecture` is read-only in the parity client: every `ctx.hasAction` there gates a
    // read, so the catalog must not invent a control.
    assert!(
        screen(&catalog, "/architecture").actions.is_empty(),
        "/architecture carries no action"
    );

    // `/design/adm` — the seven architecture controls, in the parity client's order.
    let adm = screen(&catalog, "/design/adm");
    let order: Vec<&str> = adm.actions.iter().map(|row| row.action.as_str()).collect();
    assert_eq!(
        order,
        [
            "architecture.phases_advance",
            "architecture.artifacts_create",
            "architecture.contracts_request",
            "architecture.reviews_record",
            "architecture.board_open",
            "architecture.maturity_assess",
            "architecture.profile_tailor",
        ],
        "the parity client's order: advance, artefact, contract, review, board, maturity, tailor"
    );
    let labels: Vec<&str> = adm.actions.iter().map(|row| row.label()).collect();
    assert_eq!(
        labels,
        [
            "Advance a phase",
            "New artefact",
            "Request a contract",
            "Record a review",
            "Open the Board",
            "Assess maturity",
            "Tailor the profile",
        ]
    );
    for action in &adm.actions {
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty()),
            "{} opens with empty input",
            action.action
        );
    }
    assert_eq!(
        read_order(adm),
        [
            "architecture.profile_get",
            "architecture.board_list",
            "architecture.contracts_list",
            "architecture.artifacts_list",
            "architecture.repository_search",
            "architecture.waivers_list",
            "architecture.reviews_list",
            "positions.chart",
            "departments.list",
        ],
        "/design/adm: the reads in order"
    );

    // `/design/models` — create and import, both with an empty base input.
    let models = screen(&catalog, "/design/models");
    let order: Vec<&str> = models
        .actions
        .iter()
        .map(|row| row.action.as_str())
        .collect();
    assert_eq!(order, ["models.create", "models.import_xmi"]);
    assert_eq!(models.actions[0].label(), "New model");
    assert_eq!(models.actions[1].label(), "Import XMI");
    for action in &models.actions {
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty()),
            "{} opens with empty input",
            action.action
        );
    }

    // `/design/models/:model_id` — update/validate/publish, prefilled from the route's model id.
    let model = screen(&catalog, "/design/models/:model_id");
    let order: Vec<&str> = model
        .actions
        .iter()
        .map(|row| row.action.as_str())
        .collect();
    assert_eq!(
        order,
        ["models.update", "models.validate", "models.publish"]
    );
    for action in &model.actions {
        assert_eq!(
            action.input.get("id").and_then(|value| value.as_str()),
            Some("$model_id"),
            "{} prefills the route's model id",
            action.action
        );
    }
    // The version-guarded actions send the model's held version; validate is not gated.
    assert_eq!(
        model.actions[0].if_match_key.as_deref(),
        Some("version"),
        "models.update sends the model's held version"
    );
    assert_eq!(
        model.actions[1].if_match_key, None,
        "models.validate carries no precondition"
    );
    assert_eq!(
        model.actions[2].if_match_key.as_deref(),
        Some("version"),
        "models.publish sends the model's held version"
    );

    assert_eq!(
        read_order(model),
        ["models.get", "model_views.list"],
        "/design/models/:model_id: the reads in order"
    );
    // The views read carries the per-view generate row action.
    let views = model
        .read_specs()
        .into_iter()
        .find(|read| read.action == "model_views.list")
        .expect("the catalog has the views read");
    assert_eq!(views.row_actions.len(), 1, "one row action");
    let row = &views.row_actions[0];
    assert_eq!(row.action, "model_views.generate");
    assert_eq!(row.label, "Generate");
    assert_eq!(row.field, "id", "the view row's own id fills the input");
    assert_eq!(row.key, "view_id");
    assert_eq!(
        row.if_match_key.as_deref(),
        Some("version"),
        "generate sends the clicked view's held version"
    );
    assert!(!row.destructive);

    // `/design/requirements` — create, and the detail route's update/transition/compare.
    let requirements = screen(&catalog, "/design/requirements");
    let order: Vec<&str> = requirements
        .actions
        .iter()
        .map(|row| row.action.as_str())
        .collect();
    assert_eq!(order, ["requirements.create"]);
    assert_eq!(requirements.actions[0].label(), "New requirement");

    let requirement = screen(&catalog, "/design/requirements/:id");
    let order: Vec<&str> = requirement
        .actions
        .iter()
        .map(|row| row.action.as_str())
        .collect();
    assert_eq!(
        order,
        [
            "requirements.update",
            "requirements.transition",
            "requirements.compare",
        ]
    );
    for action in &requirement.actions {
        assert_eq!(
            action.input.get("id").and_then(|value| value.as_str()),
            Some("$id"),
            "{} prefills the route's requirement id",
            action.action
        );
    }
    // The edit is version-guarded; transition and compare are not.
    assert_eq!(
        requirement.actions[0].if_match_key.as_deref(),
        Some("version"),
        "requirements.update sends the requirement's held version"
    );
    assert_eq!(requirement.actions[1].if_match_key, None);
    assert_eq!(requirement.actions[2].if_match_key, None);
}
