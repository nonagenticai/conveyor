//! @verify=W6.1 — the procedural floors' ordered action surfaces, the added `approvals.list`
//! read and the versioned draft edits parse from the catalog in parity order.
//!
//! Wave 6 of the GEMBA-WALK rollout. `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost label, a missing read index or a
//! precondition the server does not enforce is caught here, natively, before any browser runs.
//! Parity: `apps/walk/src/destinations/{authoring,process-map,processes,procedures}.js`.
//!
//! The versioned edits follow the server contract measured at `origin/main`: `processes.update`,
//! `process_maps.update` and `procedures.update` require `If-Match` and the precondition field
//! is `lock_version` (`routes` carry both the family `version` and `lock_version`); the
//! publish/retire/validate transitions are status-guarded and take no precondition.
//! `procedures.validate`'s server input is `{ process_id }`, so the catalog offers it on the
//! processes read, not on a procedure row.

use walk_game::destinations::screens;

/// The screen a catalog path names, or a panic naming the missing path.
fn screen<'a>(catalog: &'a [screens::ScreenSpec], path: &str) -> &'a screens::ScreenSpec {
    catalog
        .iter()
        .find(|screen| screen.path == path)
        .unwrap_or_else(|| panic!("the catalog has a {path} screen"))
}

/// The ordered action names a screen draws.
fn action_order(screen: &screens::ScreenSpec) -> Vec<&str> {
    screen
        .actions
        .iter()
        .map(|action| action.action.as_str())
        .collect()
}

/// The ordered action names a read's row action cell draws.
fn row_action_order(read: &screens::ReadSpec) -> Vec<&str> {
    read.row_actions
        .iter()
        .map(|action| action.action.as_str())
        .collect()
}

/// Every screen action opens with an empty input unless it fills a path parameter.
fn assert_screen_actions(
    screen: &screens::ScreenSpec,
    path: &str,
    expected: &[(&str, &str)],
    expected_input: &serde_json::Value,
) {
    let names: Vec<&str> = expected.iter().map(|(action, _)| *action).collect();
    let labels: Vec<&str> = expected.iter().map(|(_, label)| *label).collect();
    assert_eq!(
        action_order(screen),
        names,
        "{path}: the parity client's order"
    );
    let actual_labels: Vec<&str> = screen.actions.iter().map(|action| action.label()).collect();
    assert_eq!(actual_labels, labels, "{path}: the parity labels");
    for action in &screen.actions {
        assert_eq!(
            &action.input, expected_input,
            "{path}: {} carries the expected input",
            action.action
        );
    }
}

#[test]
fn the_wave6_authoring_surface_parses_in_parity_order() {
    let catalog = screens::load();
    let authoring = screen(&catalog, "/authoring");

    assert_screen_actions(
        authoring,
        "/authoring",
        &[("authoring.intake", "New intake")],
        &serde_json::json!({}),
    );
    assert_eq!(
        authoring.write.as_ref().map(|write| write.action.as_str()),
        Some("authoring.intake"),
        "/authoring: the existing write stays"
    );

    let reads = authoring.read_specs();
    assert_eq!(reads.len(), 2, "/authoring: two reads");
    assert_eq!(reads[0].action, "authoring.intakes");
    assert_eq!(reads[1].action, "authoring.assets");

    // Intakes offer Draft keyed by the intake id.
    assert_eq!(row_action_order(&reads[0]), ["authoring.draft"]);
    let draft = &reads[0].row_actions[0];
    assert_eq!(draft.label, "Draft");
    assert_eq!(draft.field, "id");
    assert_eq!(draft.key, "intake_id");
    assert_eq!(draft.if_match_key, None);
    assert!(
        draft
            .input
            .as_object()
            .is_some_and(|object| object.is_empty())
    );
    assert!(!draft.destructive);

    // Assets offer Send for review then Publish, keyed by the asset id.
    assert_eq!(
        row_action_order(&reads[1]),
        ["authoring.review", "authoring.publish"]
    );
    let labels: Vec<&str> = reads[1]
        .row_actions
        .iter()
        .map(|action| action.label.as_str())
        .collect();
    assert_eq!(labels, ["Send for review", "Publish"]);
    for action in &reads[1].row_actions {
        assert_eq!(action.field, "id");
        assert_eq!(action.key, "asset_id");
        assert_eq!(
            action.if_match_key, None,
            "{}: no If-Match (the server takes none)",
            action.action
        );
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty())
        );
        assert!(!action.destructive);
    }
}

#[test]
fn the_wave6_process_map_surfaces_parse_in_parity_order() {
    let catalog = screens::load();

    let list = screen(&catalog, "/build/process-map");
    assert_screen_actions(
        list,
        "/build/process-map",
        &[("process_maps.create", "New map")],
        &serde_json::json!({}),
    );
    assert_eq!(
        list.write.as_ref().map(|write| write.action.as_str()),
        Some("process_maps.create")
    );
    assert!(
        list.read_specs()
            .iter()
            .all(|read| read.row_actions.is_empty()),
        "/build/process-map: no row actions"
    );

    let detail = screen(&catalog, "/build/process-map/:map_id");
    assert_screen_actions(
        detail,
        "/build/process-map/:map_id",
        &[
            ("process_maps.update", "Edit"),
            ("process_maps.publish", "Publish"),
        ],
        &serde_json::json!({"map_id": "$map_id"}),
    );
    assert_eq!(
        detail.actions[0].if_match_key.as_deref(),
        Some("lock_version"),
        "process_maps.update: the server's precondition field is lock_version"
    );
    assert_eq!(
        detail.actions[1].if_match_key, None,
        "process_maps.publish: status-guarded, no If-Match"
    );
    assert_eq!(
        detail.write.as_ref().map(|write| write.action.as_str()),
        Some("process_maps.publish")
    );
    assert!(
        detail
            .read_specs()
            .iter()
            .all(|read| read.row_actions.is_empty()),
        "/build/process-map/:map_id: no row actions"
    );
}

#[test]
fn the_wave6_process_surfaces_parse_in_parity_order() {
    let catalog = screens::load();

    let list = screen(&catalog, "/build/processes");
    assert_screen_actions(
        list,
        "/build/processes",
        &[("processes.create", "New process")],
        &serde_json::json!({}),
    );
    assert_eq!(
        list.write.as_ref().map(|write| write.action.as_str()),
        Some("processes.create")
    );
    let reads = list.read_specs();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].action, "processes.list");
    assert_eq!(
        row_action_order(&reads[0]),
        ["processes.publish", "processes.retire"]
    );
    let labels: Vec<&str> = reads[0]
        .row_actions
        .iter()
        .map(|action| action.label.as_str())
        .collect();
    assert_eq!(labels, ["Publish", "Retire"]);
    for action in &reads[0].row_actions {
        assert_eq!(action.field, "id");
        assert_eq!(action.key, "process_id");
        assert_eq!(
            action.if_match_key, None,
            "{}: status-guarded, no If-Match",
            action.action
        );
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty())
        );
    }
    assert!(
        !reads[0].row_actions[0].destructive,
        "publish is not destructive"
    );
    assert!(reads[0].row_actions[1].destructive, "retire is destructive");

    let detail = screen(&catalog, "/build/processes/:process_id");
    assert_screen_actions(
        detail,
        "/build/processes/:process_id",
        &[
            ("process_runs.start", "Start a run"),
            ("processes.update", "Edit"),
        ],
        &serde_json::json!({"process_id": "$process_id"}),
    );
    assert_eq!(
        detail.actions[0].if_match_key, None,
        "process_runs.start: no If-Match"
    );
    assert_eq!(
        detail.actions[1].if_match_key.as_deref(),
        Some("lock_version"),
        "processes.update: the server's precondition field is lock_version"
    );
    assert_eq!(
        detail.write.as_ref().map(|write| write.action.as_str()),
        Some("process_runs.start")
    );
    assert!(
        detail
            .read_specs()
            .iter()
            .all(|read| read.row_actions.is_empty()),
        "/build/processes/:process_id: no row actions"
    );
}

#[test]
fn the_wave6_procedure_surfaces_parse_in_parity_order() {
    let catalog = screens::load();
    let procedures = screen(&catalog, "/procedures");

    assert_screen_actions(
        procedures,
        "/procedures",
        &[
            ("procedures.create", "New procedure"),
            ("procedures.ingest_sop", "Ingest SOP"),
            ("procedures.ingest_process", "Ingest process"),
            ("procedures.ingest_rdf", "Ingest RDF"),
        ],
        &serde_json::json!({}),
    );
    assert_eq!(
        procedures.write.as_ref().map(|write| write.action.as_str()),
        Some("procedures.create")
    );

    let reads = procedures.read_specs();
    assert_eq!(reads.len(), 4, "/procedures: four reads");
    assert_eq!(reads[0].action, "procedures.list");
    assert_eq!(reads[1].action, "processes.list");
    assert_eq!(reads[2].action, "capabilities.list");
    assert_eq!(
        reads[3].action, "approvals.list",
        "/procedures: approvals.list is read index 3"
    );
    assert_eq!(
        reads[3].input.get("limit").and_then(|value| value.as_i64()),
        Some(50)
    );
    assert_eq!(reads[3].title, "Approvals");
    let columns: Vec<(&str, &str)> = reads[3]
        .columns
        .iter()
        .map(|column| (column.label.as_str(), column.key.as_str()))
        .collect();
    assert_eq!(
        columns,
        [("Gate", "gate"), ("Kind", "kind"), ("Status", "status")]
    );
    assert!(reads[3].row_actions.is_empty());

    // The procedures list offers Edit (versioned), Publish and Retire (destructive).
    assert_eq!(
        row_action_order(&reads[0]),
        [
            "procedures.update",
            "procedures.publish",
            "procedures.retire"
        ]
    );
    let labels: Vec<&str> = reads[0]
        .row_actions
        .iter()
        .map(|action| action.label.as_str())
        .collect();
    assert_eq!(labels, ["Edit", "Publish", "Retire"]);
    for action in &reads[0].row_actions {
        assert_eq!(action.field, "id");
        assert_eq!(action.key, "procedure_id");
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty())
        );
    }
    assert_eq!(
        reads[0].row_actions[0].if_match_key.as_deref(),
        Some("lock_version"),
        "procedures.update: the server's precondition field is lock_version"
    );
    assert_eq!(reads[0].row_actions[1].if_match_key, None);
    assert_eq!(reads[0].row_actions[2].if_match_key, None);
    assert!(
        !reads[0].row_actions[0].destructive && !reads[0].row_actions[1].destructive,
        "update and publish are not destructive"
    );
    assert!(reads[0].row_actions[2].destructive, "retire is destructive");

    // The processes read offers Validate keyed by process_id: the server's ValidateIn names a
    // process, not a procedure, and denies unknown fields.
    assert!(reads[1].row_actions.len() == 1);
    let validate = &reads[1].row_actions[0];
    assert_eq!(validate.action, "procedures.validate");
    assert_eq!(validate.label, "Validate");
    assert_eq!(validate.field, "id");
    assert_eq!(validate.key, "process_id");
    assert_eq!(validate.if_match_key, None);
    assert!(
        validate
            .input
            .as_object()
            .is_some_and(|object| object.is_empty())
    );
    assert!(!validate.destructive);
    assert!(reads[2].row_actions.is_empty());
}

#[test]
fn the_wave6_studio_routes_declare_no_actions() {
    let catalog = screens::load();
    for path in ["/studio", "/studio/:tool"] {
        let studio = screen(&catalog, path);
        assert!(
            studio.actions.is_empty(),
            "{path}: the planned entries are copy, not controls"
        );
        assert!(
            studio
                .read_specs()
                .iter()
                .all(|read| read.row_actions.is_empty()),
            "{path}: no row actions"
        );
    }
    let studio = screen(&catalog, "/studio");
    assert!(
        studio
            .planned
            .iter()
            .any(|action| action == "produce.redesign"),
        "/studio: the planned list stays copy"
    );
}

/// W6.1's acceptance test: the six procedural routes parse their actions over the added read.
/// The five focused scenarios above run here together so the scenario's `Verify:` target is one
/// node.
#[test]
fn the_six_procedural_routes_parse_in_parity_order() {
    the_wave6_authoring_surface_parses_in_parity_order();
    the_wave6_process_map_surfaces_parse_in_parity_order();
    the_wave6_process_surfaces_parse_in_parity_order();
    the_wave6_procedure_surfaces_parse_in_parity_order();
    the_wave6_studio_routes_declare_no_actions();
}
