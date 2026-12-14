//! @verify=W4.1 — the eval and benchmark screens' ordered action surfaces, their row routes and
//! their versioned case row actions parse from the catalog in parity order.
//!
//! Wave 4 of the GEMBA-WALK rollout. `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost if-match key or an invented prefill is
//! caught here, natively, before any browser runs. The sibling cards declare the catalog
//! actions for `/evals`, `/evals/:eval_id`, `/evals/:eval_id/:tab`, `/evals/benchmarks` and
//! `/evals/benchmarks/run/:run_id`; these tests pin exactly what they declare.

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

/// The cases table offers `eval_cases.update` then `eval_cases.delete`, both filled from the
/// row's own id; the delete is destructive and prefills the version id the server's input names.
/// No `if_match_key` here: `CaseView` carries no version, so a declared one could never fire.
fn assert_the_case_row_actions(read: &screens::ReadSpec, context: &str) {
    assert_eq!(read.action, "eval_cases.list", "{context}: the cases read");
    assert_eq!(
        row_action_order(read),
        ["eval_cases.update", "eval_cases.delete"],
        "{context}: the case row actions"
    );
    for row_action in &read.row_actions {
        assert_eq!(
            row_action.field, "id",
            "{context}: {} fills the key from the row id",
            row_action.action
        );
        assert_eq!(
            row_action.key, "id",
            "{context}: {} takes the row id as its key",
            row_action.action
        );
        assert_eq!(
            row_action.if_match_key, None,
            "{context}: {} carries no If-Match (the case row has no version)",
            row_action.action
        );
    }
    let delete = &read.row_actions[1];
    assert_eq!(
        delete.action, "eval_cases.delete",
        "{context}: the second row action is the delete"
    );
    assert!(
        delete.destructive,
        "{context}: eval_cases.delete is destructive"
    );
    assert_eq!(
        delete.prefill_from_row,
        vec![("version_id".to_string(), "version_id".to_string())],
        "{context}: eval_cases.delete prefills the version id from the row"
    );
}

#[test]
fn the_wave4_eval_surfaces_parse_in_order() {
    let catalog = screens::load();

    // /evals: one create action; its evals.list read opens each eval by its row id.
    let evals = screen(&catalog, "/evals");
    assert_eq!(
        action_order(evals),
        ["evals.create"],
        "/evals: the parity client's order"
    );
    let reads = evals.read_specs();
    assert_eq!(reads[0].action, "evals.list", "/evals: the list read");
    assert_eq!(
        reads[0].row_route.as_deref(),
        Some("/evals/:eval_id"),
        "/evals: a row opens the eval"
    );

    // /evals/:eval_id: the eight actions, in the catalog's own order.
    let eval = screen(&catalog, "/evals/:eval_id");
    assert_eq!(
        action_order(eval),
        [
            "eval_versions.create",
            "evals.draw_split",
            "eval_climbs.start",
            "eval_signoffs.request",
            "eval_signoffs.decide",
            "evals.retire",
            "eval_cases.create",
            "eval_cases.import",
        ],
        "/evals/:eval_id: the parity client's order"
    );
    let retire = eval
        .actions
        .iter()
        .find(|action| action.action == "evals.retire")
        .expect("the evals.retire action");
    assert!(retire.destructive, "evals.retire is destructive");

    // The cases table is the second read, and offers the two versioned row actions.
    let reads = eval.read_specs();
    assert_eq!(
        reads[1].action, "eval_cases.list",
        "/evals/:eval_id: the cases read"
    );
    assert_the_case_row_actions(&reads[1], "/evals/:eval_id");

    // /evals/:eval_id/:tab: four reads — runs, audits, the eval and its cases — plus the run and
    // audit start actions alongside the eval's own.
    let tab = screen(&catalog, "/evals/:eval_id/:tab");
    let reads = tab.read_specs();
    assert_eq!(reads.len(), 4, "/evals/:eval_id/:tab: four reads");
    assert_eq!(
        reads[0].action, "eval_runs.list",
        "/evals/:eval_id/:tab: the runs read"
    );
    assert_eq!(
        row_action_order(&reads[0]),
        [
            "eval_runs.cancel",
            "eval_runs.regrade",
            "eval_runs.export",
            "eval_runs.report",
        ],
        "/evals/:eval_id/:tab: the run row actions"
    );
    assert_eq!(
        reads[0].row_actions[1].key, "source_run_id",
        "eval_runs.regrade: the row id fills the source run"
    );
    assert_eq!(
        reads[0].row_actions[3].key, "run_id",
        "eval_runs.report: the row id fills the run id"
    );
    assert_eq!(
        reads[1].action, "eval_audits.list",
        "/evals/:eval_id/:tab: the audits read"
    );
    assert_eq!(
        reads[2].action, "evals.get",
        "/evals/:eval_id/:tab: the eval read"
    );
    assert_the_case_row_actions(&reads[3], "/evals/:eval_id/:tab");

    let actions = action_order(tab);
    assert!(
        actions.contains(&"eval_runs.start"),
        "/evals/:eval_id/:tab: starts a run"
    );
    assert!(
        actions.contains(&"eval_audits.start"),
        "/evals/:eval_id/:tab: starts an audit"
    );
}

#[test]
fn the_wave4_benchmark_surfaces_parse() {
    let catalog = screens::load();

    // /evals/benchmarks: one start action; its benchmark_runs.list read (the second, after the
    // suites table) opens the run by its row id.
    let benchmarks = screen(&catalog, "/evals/benchmarks");
    assert_eq!(
        action_order(benchmarks),
        ["benchmark_runs.start"],
        "/evals/benchmarks: the parity client's order"
    );
    let reads = benchmarks.read_specs();
    assert_eq!(
        reads[1].action, "benchmark_runs.list",
        "/evals/benchmarks: the runs read"
    );
    assert_eq!(
        reads[1].row_route.as_deref(),
        Some("/evals/benchmarks/run/:run_id"),
        "/evals/benchmarks: a run row opens the run"
    );

    // /evals/benchmarks/run/:run_id: the four run actions, in the catalog's own order.
    let run = screen(&catalog, "/evals/benchmarks/run/:run_id");
    assert_eq!(
        action_order(run),
        [
            "benchmark_runs.compare",
            "benchmark_runs.trend",
            "benchmark_runs.promote",
            "benchmark_runs.cancel",
        ],
        "/evals/benchmarks/run/:run_id: the parity client's order"
    );
}
