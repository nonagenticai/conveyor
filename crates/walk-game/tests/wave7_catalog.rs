//! @verify=W7.1 — the portfolio, plan and card surfaces' ordered action surfaces, their row
//! routes and their versioned row actions parse from the catalog in parity order.
//!
//! Wave 7 of the GEMBA-WALK rollout. `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost if-match key or an invented prefill is
//! caught here, natively, before any browser runs.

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

/// The cell text of a read's single row, one per column, in catalog order.
fn first_row_cells(read: &screens::ReadSpec, response: &serde_json::Value) -> Vec<String> {
    let rows = read.table_rows(response);
    assert_eq!(
        rows.len(),
        1,
        "a record or one-item list read draws one row"
    );
    read.columns
        .iter()
        .map(|column| screens::cell(rows[0], &column.key))
        .collect()
}

#[test]
fn the_wave7_portfolio_and_plan_surfaces_parse_in_order() {
    let catalog = screens::load();

    // `/` and `/portfolio` share the same programme table: two create actions, and a
    // programmes.list read whose row action edits the programme by its own id and version.
    // `/portfolio` follows that table with the portfolio dashboard reads (#3672 BGG.20).
    for (path, expected_reads) in [
        ("/", vec!["portfolios.list", "programmes.list"]),
        (
            "/portfolio",
            vec![
                "portfolios.list",
                "programmes.list",
                "portfolio.in_flight",
                "value_stream_budgets.list",
                "stakeholders.list",
                "metrics.flow",
                "positions.chart",
                "raci.matrix",
            ],
        ),
    ] {
        let surface = screen(&catalog, path);
        assert_eq!(
            action_order(surface),
            ["programmes.create", "portfolios.create"],
            "{path}: the parity client's order"
        );
        let reads = surface.read_specs();
        let actions: Vec<&str> = reads.iter().map(|read| read.action.as_str()).collect();
        assert_eq!(actions, expected_reads, "{path}: the reads in order");
        assert_eq!(
            reads[0].action, "portfolios.list",
            "{path}: the first read is the portfolios list"
        );
        assert_eq!(
            reads[1].action, "programmes.list",
            "{path}: the second read is the programmes list"
        );
        assert_eq!(
            row_action_order(&reads[1]),
            ["programmes.update"],
            "{path}: the programme row action"
        );
        let update = &reads[1].row_actions[0];
        assert_eq!(
            update.field, "id",
            "{path}: update fills key from the row id"
        );
        assert_eq!(
            update.key, "id",
            "{path}: update takes the row id as its key"
        );
        assert_eq!(
            update.if_match_key.as_deref(),
            Some("version"),
            "{path}: programmes.update sends the row version as If-Match"
        );
        assert_eq!(
            update.prefill_from_row,
            vec![
                ("name".to_string(), "name".to_string()),
                ("status".to_string(), "status".to_string()),
            ],
            "{path}: programmes.update prefills name and status from the row"
        );
        assert!(
            !update.destructive,
            "{path}: programmes.update is not destructive"
        );
        assert_eq!(
            reads[1].row_route.as_deref(),
            Some("/portfolio/:programme_id"),
            "{path}: a programme row opens the portfolio"
        );
    }

    // /portfolio/:programme_id: programmes.get then the programme dashboard reads (#3672
    // BGG.21), the page reads scoped to the path's programme id.
    let programme = screen(&catalog, "/portfolio/:programme_id");
    let reads = programme.read_specs();
    let actions: Vec<&str> = reads.iter().map(|read| read.action.as_str()).collect();
    assert_eq!(
        actions,
        [
            "programmes.get",
            "benefits.list",
            "tranches.list",
            "metrics.programme",
            "programmes.stream_list",
            "stakeholders.list",
            "positions.chart",
            "raci.matrix",
        ],
        "/portfolio/:programme_id: the reads in order"
    );
    assert_eq!(
        reads[0].input,
        serde_json::json!({"id": "$programme_id"}),
        "/portfolio/:programme_id: programmes.get carries the path programme id"
    );
    for (index, action) in [
        (1, "benefits.list"),
        (2, "tranches.list"),
        (3, "metrics.programme"),
        (4, "programmes.stream_list"),
    ] {
        assert_eq!(reads[index].action, action);
        assert_eq!(
            reads[index].input,
            serde_json::json!({"programme_id": "$programme_id"}),
            "/portfolio/:programme_id: {action} carries the path programme id"
        );
    }
    assert_eq!(
        reads[6].input,
        serde_json::json!({"scope_kind": "programme", "scope_id": "$programme_id"}),
        "/portfolio/:programme_id: positions.chart is scoped to the programme"
    );
    assert_eq!(
        reads[7].input,
        serde_json::json!({"subject_kind": "programme", "subject_id": "$programme_id"}),
        "/portfolio/:programme_id: raci.matrix is scoped to the programme"
    );
    assert_eq!(
        reads[5].action, "stakeholders.list",
        "/portfolio/:programme_id: the stakeholders read"
    );

    // /boards: one create action.
    let boards = screen(&catalog, "/boards");
    assert_eq!(
        action_order(boards),
        ["projects.create"],
        "/boards: the parity client's order"
    );

    // /plan: no actions of its own; its projects table opens each project by row id.
    let plan = screen(&catalog, "/plan");
    assert!(plan.actions.is_empty(), "/plan: no screen actions");
    let reads = plan.read_specs();
    assert_eq!(reads.len(), 1, "/plan: one read");
    assert_eq!(
        reads[0].row_route.as_deref(),
        Some("/projects/:project_id"),
        "/plan: a project row opens the project"
    );

    // /projects/:project_id: the four actions, in catalog order, each keyed by the path param.
    let project = screen(&catalog, "/projects/:project_id");
    assert_eq!(
        action_order(project),
        [
            "changes.request",
            "wbs.create",
            "registers.create",
            "baselines.take",
        ],
        "/projects/:project_id: the parity client's order"
    );
    for action in &project.actions {
        assert_eq!(
            action.input,
            serde_json::json!({"project_id": "$project_id"}),
            "/projects/:project_id: {} carries the path project id",
            action.action
        );
    }
}

#[test]
fn the_wave7_card_surface_parses() {
    let catalog = screens::load();
    let card = screen(&catalog, "/card/:card_id");

    // The four card actions, in catalog order, all driven from read 0 (the card itself).
    assert_eq!(
        action_order(card),
        [
            "cards.update",
            "cards.release",
            "cards.claim",
            "runs.create"
        ],
        "/card/:card_id: the parity client's order"
    );
    let update = &card.actions[0];
    // The card's literal GET answers CardView { card: CardOut, ... }: the prefills and the
    // version key address the nested card record.
    assert_eq!(
        update.input,
        serde_json::json!({"id": "@0:/card/id", "name": "@0:/card/name"}),
        "cards.update: fills id and name from the card read's card record"
    );
    assert_eq!(
        update.if_match_key.as_deref(),
        Some("card.version"),
        "cards.update: sends the card version as If-Match"
    );
    let release = &card.actions[1];
    assert_eq!(
        release.input,
        serde_json::json!({"card_id": "@0:/card/id"}),
        "cards.release: fills card_id from the card read"
    );
    assert_eq!(release.if_match_key, None, "cards.release: no If-Match");
    let claim = &card.actions[2];
    assert_eq!(
        claim.input,
        serde_json::json!({"card_id": "@0:/card/id"}),
        "cards.claim: fills card_id from the card read"
    );
    assert_eq!(
        claim.if_match_key.as_deref(),
        Some("card.version"),
        "cards.claim: sends the card version as If-Match"
    );
    let run_create = &card.actions[3];
    assert_eq!(
        run_create.input,
        serde_json::json!({"card_id": "@0:/card/id"}),
        "runs.create: fills card_id from the card read"
    );
    assert_eq!(run_create.if_match_key, None, "runs.create: no If-Match");
    // The card read's columns address the nested record too (they rendered em-dashes before).
    let card_reads = card.read_specs();
    let columns: Vec<&str> = card_reads[0]
        .columns
        .iter()
        .map(|column| column.key.as_str())
        .collect();
    assert_eq!(
        columns,
        [
            "card.name",
            "card.list_id",
            "card.card_type_code",
            "card.version"
        ],
        "/card/:card_id: the card columns address CardView.card"
    );

    // Read 1: the runs table offers Start run keyed by the row id and opens each run.
    let reads = card.read_specs();
    assert_eq!(reads.len(), 3, "/card/:card_id: three reads");
    assert_eq!(
        reads[1].action, "runs.list",
        "/card/:card_id: the runs read"
    );
    assert_eq!(
        row_action_order(&reads[1]),
        ["runs.start"],
        "/card/:card_id: the runs row action"
    );
    let start = &reads[1].row_actions[0];
    assert_eq!(start.field, "id", "runs.start: fills key from the row id");
    assert_eq!(start.key, "id", "runs.start: takes the row id as its key");
    assert_eq!(start.if_match_key, None, "runs.start: no If-Match");
    assert!(!start.destructive, "runs.start is not destructive");
    assert_eq!(
        reads[1].row_route.as_deref(),
        Some("/runs/:run_id"),
        "/card/:card_id: a run row opens the run"
    );

    // Read 2: the approvals table offers Decide keyed by the approval id.
    assert_eq!(
        reads[2].action, "approvals.list",
        "/card/:card_id: the approvals read"
    );
    assert_eq!(
        row_action_order(&reads[2]),
        ["approvals.decide"],
        "/card/:card_id: the approvals row action"
    );
    let decide = &reads[2].row_actions[0];
    assert_eq!(
        decide.field, "id",
        "approvals.decide: fills key from the row id"
    );
    assert_eq!(
        decide.key, "approval_id",
        "approvals.decide: takes the row id as approval_id"
    );
    assert_eq!(decide.if_match_key, None, "approvals.decide: no If-Match");
    assert!(!decide.destructive, "approvals.decide is not destructive");
}

/// @verify=PROJREAD.4 — every Project column on the project screen and the work-package
/// screen finds its value in the nested project the real route answers.
#[test]
fn the_project_columns_address_the_nested_project() {
    let catalog = screens::load();
    // `GET /api/projects/<id>` answers `{project, boards, repositories}`.
    let view = serde_json::json!({
        "project": {
            "id": "p1",
            "key": "PRJ",
            "name": "Delivery",
            "status": "active",
            "phase_code": "build",
        },
        "boards": [],
        "repositories": [],
    });

    let project = screen(&catalog, "/projects/:project_id");
    let project_reads = project.read_specs();
    let read = &project_reads[0];
    assert_eq!(
        read.get.as_deref(),
        Some("/api/projects/$project_id"),
        "/projects/:project_id: the first read is the project route"
    );
    let labels: Vec<&str> = read
        .columns
        .iter()
        .map(|column| column.label.as_str())
        .collect();
    assert_eq!(
        labels,
        ["Project", "Status", "Phase"],
        "/projects/:project_id: the Project table columns"
    );
    assert_eq!(
        first_row_cells(read, &view),
        ["Delivery", "active", "build"],
        "/projects/:project_id: every Project column finds the nested project's value"
    );

    let gallery = screen(&catalog, "/projects/:project_id/wp/:card_id");
    let gallery_reads = gallery.read_specs();
    let read = &gallery_reads[0];
    assert_eq!(
        read.get.as_deref(),
        Some("/api/projects/$project_id"),
        "/projects/:project_id/wp/:card_id: the first read is the project route"
    );
    let labels: Vec<&str> = read
        .columns
        .iter()
        .map(|column| column.label.as_str())
        .collect();
    assert_eq!(
        labels,
        ["Project", "Key", "Status"],
        "/projects/:project_id/wp/:card_id: the Project columns"
    );
    assert_eq!(
        first_row_cells(read, &view),
        ["Delivery", "PRJ", "active"],
        "/projects/:project_id/wp/:card_id: every Project column finds the nested project's value"
    );
}

/// @verify=PROJREAD.5 — the Phase column of the Projects, Plan and Validation lists shows
/// the project's delivery phase from the flat list item the route answers.
#[test]
fn the_project_lists_show_the_delivery_phase() {
    let catalog = screens::load();
    // `GET /api/projects` answers `{items: [project, …]}` — the project itself, flat.
    let listed = serde_json::json!({
        "items": [{
            "id": "p1",
            "key": "PRJ",
            "name": "Delivery",
            "status": "active",
            "phase_code": "build",
        }]
    });

    for path in ["/projects", "/plan", "/validation"] {
        let list = screen(&catalog, path);
        let reads = list.read_specs();
        let read = &reads[0];
        assert!(
            read.get
                .as_deref()
                .is_some_and(|get| get.starts_with("/api/projects?")),
            "{path}: the first read is the projects list"
        );
        let phase = read
            .columns
            .iter()
            .find(|column| column.label == "Phase")
            .unwrap_or_else(|| panic!("{path}: the Phase column"));
        assert_eq!(
            phase.key, "phase_code",
            "{path}: the Phase column reads the project's delivery phase"
        );
        let rows = read.table_rows(&listed);
        assert_eq!(rows.len(), 1, "{path}: the list draws one row");
        assert_eq!(
            screens::cell(rows[0], &phase.key),
            "build",
            "{path}: the Phase column shows the delivery phase"
        );
    }
}

/// @verify=PROJREAD.6 — the Boards screen names each project, its status and its boards
/// from the `{project, boards}` item the list route answers.
#[test]
fn the_boards_screen_names_each_project() {
    let catalog = screens::load();
    let listed = serde_json::json!({
        "items": [{
            "project": {
                "id": "meridian",
                "name": "Meridian access",
                "status": "active",
            },
            "boards": [
                { "id": "access", "name": "Access delivery" },
            ],
        }]
    });

    let boards = screen(&catalog, "/boards");
    let boards_reads = boards.read_specs();
    let read = &boards_reads[0];
    assert_eq!(
        read.get.as_deref(),
        Some("/api/projects?limit=50&include=boards"),
        "/boards: the first read is the projects-with-boards list"
    );
    let labels: Vec<&str> = read
        .columns
        .iter()
        .map(|column| column.label.as_str())
        .collect();
    assert_eq!(
        labels,
        ["Project", "Status", "Boards"],
        "/boards: the Boards table columns"
    );
    let rows = read.table_rows(&listed);
    assert_eq!(rows.len(), 1, "/boards: the list draws one row");
    assert_eq!(
        screens::cell(rows[0], &read.columns[0].key),
        "Meridian access",
        "/boards: the Project column names the project"
    );
    assert_eq!(
        screens::cell(rows[0], &read.columns[1].key),
        "active",
        "/boards: the Status column shows the project's status"
    );
    let boards_cell = screens::cell(rows[0], &read.columns[2].key);
    assert!(
        boards_cell.contains("Access delivery"),
        "/boards: the Boards column names the project's boards: {boards_cell}"
    );
}
