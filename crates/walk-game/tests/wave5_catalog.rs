//! @verify=W5.1 — the improvement floor's ordered action surface, its added reads and its
//! versioned lesson row actions parse from the catalog, and so do the prompt-audit controls.
//!
//! Wave 5 of the GEMBA-WALK rollout. `data/screens.json` is the only place a destination's
//! action surface is declared, so a wrong order, a lost label, a dropped if-match key or an
//! invented prefill is caught here, natively, before any browser runs. Parity:
//! `apps/walk/src/destinations/{improve,prompt-audit}.js`. The catalog names three routes:
//! `/improve` and `/evals/improvement` (the same destination, improve.js serves both) and
//! `/measure/prompt-audit`.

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

/// The twelve controls the improve screen offers, in the parity client's order (improve.js:
/// `kata.open`, the lesson proposal, the coach interruption, then the nine Gets).
const IMPROVE_ACTIONS: [&str; 12] = [
    "kata.open",
    "lessons.propose",
    "coach.interrupt",
    "kata.observe",
    "kata.analyse",
    "kata.hypothesise",
    "kata.propose",
    "kata.measure",
    "kata.standardise",
    "kata.sustain",
    "kata.stretch",
    "kata.adopt",
];

const IMPROVE_LABELS: [&str; 12] = [
    "Open an improvement",
    "Propose a lesson",
    "Record an interruption",
    "Observe",
    "Analyse",
    "Hypothesise",
    "Propose",
    "Measure",
    "Standardise",
    "Sustain",
    "Stretch",
    "Adopt",
];

/// Both improve routes carry the twelve actions in order, open with an empty input, keep the
/// existing `kata.open` write, and read the coach queue then the lessons with their per-row
/// controls. The lesson row actions carry the row's `version` as If-Match; nothing else does.
fn assert_improve_surface(catalog: &[screens::ScreenSpec], path: &str) {
    let improve = screen(catalog, path);

    assert_eq!(
        action_order(improve),
        IMPROVE_ACTIONS,
        "{path}: the parity client's order"
    );
    let labels: Vec<&str> = improve
        .actions
        .iter()
        .map(|action| action.label())
        .collect();
    assert_eq!(labels, IMPROVE_LABELS, "{path}: the parity labels");
    for action in &improve.actions {
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty()),
            "{path}: {} opens with an empty prefill (the sheet asks for the id)",
            action.action
        );
        assert!(
            !action.destructive,
            "{path}: {} is not a destructive action",
            action.action
        );
        assert_eq!(
            action.if_match_key, None,
            "{path}: {} carries no screen-level If-Match",
            action.action
        );
    }
    let write = improve
        .write
        .as_ref()
        .expect("the improve screen keeps its primary write");
    assert_eq!(
        write.action, "kata.open",
        "{path}: the existing write stays"
    );

    let reads = improve.read_specs();
    assert_eq!(
        reads.len(),
        2,
        "{path}: two reads — the coach queue and the lessons"
    );
    assert_eq!(
        reads[0].action, "coach.list",
        "{path}: read index 0 is the coach queue"
    );
    assert_eq!(
        reads[1].action, "lessons.list",
        "{path}: read index 1 is the lessons"
    );
    for read in &reads {
        assert_eq!(
            read.input.get("limit").and_then(|value| value.as_i64()),
            Some(50),
            "{path}: {} asks for 50 rows",
            read.action
        );
    }

    // The coach queue rows offer triage, remedy and escalate, each keyed by the interruption id.
    assert_eq!(
        row_action_order(&reads[0]),
        ["coach.triage", "coach.remedy", "coach.escalate"],
        "{path}: the coach row actions"
    );
    let coach_labels: Vec<&str> = reads[0]
        .row_actions
        .iter()
        .map(|action| action.label.as_str())
        .collect();
    assert_eq!(
        coach_labels,
        ["Triage", "Remedy", "Escalate"],
        "{path}: the coach labels"
    );
    for action in &reads[0].row_actions {
        assert_eq!(
            action.field, "id",
            "{path}: {} reads the row id",
            action.action
        );
        assert_eq!(
            action.key, "interruption_id",
            "{path}: {} fills the interruption id",
            action.action
        );
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty()),
            "{path}: {} carries no fixed input",
            action.action
        );
        assert_eq!(
            action.if_match_key, None,
            "{path}: {} carries no If-Match (the interruption row has no version)",
            action.action
        );
        assert!(
            !action.destructive,
            "{path}: {} is not destructive",
            action.action
        );
    }

    // The lesson rows offer review and promote; both send the row's `version` as If-Match.
    assert_eq!(
        row_action_order(&reads[1]),
        ["lessons.review", "lessons.promote"],
        "{path}: the lesson row actions"
    );
    let lesson_labels: Vec<&str> = reads[1]
        .row_actions
        .iter()
        .map(|action| action.label.as_str())
        .collect();
    assert_eq!(
        lesson_labels,
        ["Review", "Promote"],
        "{path}: the lesson labels"
    );
    for action in &reads[1].row_actions {
        assert_eq!(
            action.field, "id",
            "{path}: {} reads the row id",
            action.action
        );
        assert_eq!(
            action.key, "lesson_id",
            "{path}: {} fills the lesson id",
            action.action
        );
        assert_eq!(
            action.if_match_key.as_deref(),
            Some("version"),
            "{path}: {} declares the row's version",
            action.action
        );
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty()),
            "{path}: {} carries no fixed input",
            action.action
        );
        assert!(
            !action.destructive,
            "{path}: {} is not destructive",
            action.action
        );
    }
}

#[test]
fn the_wave5_improvement_surfaces_parse_in_parity_order() {
    let catalog = screens::load();
    for path in ["/improve", "/evals/improvement"] {
        assert_improve_surface(&catalog, path);
    }
}

#[test]
fn the_wave5_prompt_audit_surfaces_parse_in_parity_order() {
    let catalog = screens::load();
    let audit = screen(&catalog, "/measure/prompt-audit");

    assert_eq!(
        action_order(audit),
        ["prompt_audits.start", "prompt_audits.check"],
        "/measure/prompt-audit: the parity controls"
    );
    let labels: Vec<&str> = audit.actions.iter().map(|action| action.label()).collect();
    assert_eq!(
        labels,
        ["Start an audit", "Check a draft for obsolete prompt text"],
        "/measure/prompt-audit: the parity labels"
    );
    for action in &audit.actions {
        assert!(
            action
                .input
                .as_object()
                .is_some_and(|object| object.is_empty()),
            "/measure/prompt-audit: {} opens with an empty prefill",
            action.action
        );
    }
    let write = audit
        .write
        .as_ref()
        .expect("/measure/prompt-audit keeps its primary write");
    assert_eq!(write.action, "prompt_audits.start");

    let reads = audit.read_specs();
    assert_eq!(reads.len(), 2, "/measure/prompt-audit: two reads");
    assert_eq!(reads[0].action, "prompt_audits.list");
    assert_eq!(reads[1].action, "prompt_findings.list");
    assert!(
        reads[0].row_actions.is_empty(),
        "/measure/prompt-audit: the audits table offers no row action"
    );

    // The findings table offers the one finding decide, keyed by the finding id.
    assert_eq!(
        row_action_order(&reads[1]),
        ["prompt_findings.decide"],
        "/measure/prompt-audit: the finding decide row action"
    );
    let decide = &reads[1].row_actions[0];
    assert_eq!(decide.label, "Decide");
    assert_eq!(decide.field, "id");
    assert_eq!(decide.key, "finding_id");
    assert!(
        decide
            .input
            .as_object()
            .is_some_and(|object| object.is_empty())
    );
    assert_eq!(decide.if_match_key, None);
    assert!(!decide.destructive);
}

/// W5.1's acceptance test: the improvement and prompt-audit surfaces parse in parity order. The
/// two focused scenarios above run here together so the scenario's `Verify:` target is one node.
#[test]
fn the_improvement_and_prompt_audit_surfaces_parse_in_parity_order() {
    the_wave5_improvement_surfaces_parse_in_parity_order();
    the_wave5_prompt_audit_surfaces_parse_in_parity_order();
}
