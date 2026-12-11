//! FAB.P1.1 — every content production definition is a catalogue row.
//!
//! @verify=FAB.P1.1
//!
//! Each content blueprint key must be an active `project_type` entry in `seed/catalogue.json`
//! whose ordered `meta.phases` equals the blueprint's phase ids, so that `projects.create`
//! accepts the code (it refuses a code with no active `project_type` catalogue row).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use serde_json::Value;

/// The content project-type codes: the sixteen blueprint keys plus `showcase`. `showcase` has no
/// blueprint of its own — it refactors onto `demo_video` (authored lines/package as brief
/// parameters; M1 `procedure-inventory.md` PR-P14). `audit_video` is one of the sixteen.
const CONTENT_CODES: [&str; 17] = [
    "action_reel",
    "app_review",
    "audiobook",
    "audit_video",
    "course",
    "cro_audit",
    "demo_video",
    "generic",
    "growth_bundle",
    "lesson",
    "marketing_scorecard",
    "promo",
    "seo_audit",
    "web_design",
    "web_design_v2",
    "website_review",
    "showcase",
];

fn read_json(path: &str) -> Value {
    let raw = fs::read_to_string(path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"))
}

/// The ordered phase ids of the committed blueprint for `code`.
fn blueprint_phase_ids(code: &str) -> Vec<String> {
    let path = format!("{}/blueprints/{code}.json", env!("CARGO_MANIFEST_DIR"));
    let blueprint = read_json(&path);
    blueprint["phases"]
        .as_array()
        .unwrap_or_else(|| panic!("{code}: blueprint has no phases array"))
        .iter()
        .map(|phase| {
            phase["id"]
                .as_str()
                .unwrap_or_else(|| panic!("{code}: blueprint phase without an id"))
                .to_owned()
        })
        .collect()
}

#[test]
fn every_content_project_type_is_a_catalogue_row() {
    let catalogue_path = format!("{}/../../seed/catalogue.json", env!("CARGO_MANIFEST_DIR"));
    let catalogue = read_json(&catalogue_path);
    let entries = catalogue["entries"]
        .as_array()
        .expect("seed/catalogue.json has an entries array");

    for code in CONTENT_CODES {
        let entry = entries
            .iter()
            .find(|entry| {
                entry["kind"] == "project_type"
                    && entry["code"] == code
                    && entry["is_active"] == true
            })
            .unwrap_or_else(|| {
                panic!(
                    "{code}: no active project_type catalogue row — projects.create would refuse it"
                )
            });

        let phases: Vec<String> = entry["meta"]["phases"]
            .as_array()
            .unwrap_or_else(|| panic!("{code}: meta.phases is not an array"))
            .iter()
            .map(|phase| {
                phase
                    .as_str()
                    .unwrap_or_else(|| panic!("{code}: meta.phases holds a non-string"))
                    .to_owned()
            })
            .collect();

        // `showcase` has no blueprint of its own; it refactors onto `demo_video`.
        let blueprint_code = if code == "showcase" {
            "demo_video"
        } else {
            code
        };
        assert!(
            !phases.is_empty(),
            "{code}: the ordered phase list is empty"
        );
        assert_eq!(
            phases,
            blueprint_phase_ids(blueprint_code),
            "{code}: catalogue meta.phases must equal {blueprint_code}'s ordered phase ids"
        );
    }
}

// ---------------------------------------------------------------------------
// FAB.P2 — every M1 stage definition is exactly one row keyed (blueprint, stage).

/// The M1 stage inventory: `PR-P18`..`PR-P157`, 140 rows.
const M1_STAGE_ROWS: usize = 140;

fn committed_stage_rows() -> Vec<Value> {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-stages.json");
    let document = read_json(&path);
    document["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("{path}: rows is not an array"))
        .clone()
}

/// Refuse a row whose non-null action the registry does not serve. The refusal names both the
/// row id and the action, so a bad row is diagnosed rather than merely counted.
fn validate_stage_rows(rows: &[Value]) -> Result<(), String> {
    let served: BTreeSet<&str> = conveyor_actions::registry().names().into_iter().collect();
    for row in rows {
        let id = row["id"]
            .as_str()
            .ok_or_else(|| "a stage row has no string id".to_owned())?;
        // A knowledge row names no action (`action: null`); only a procedure row is checked.
        let Some(action) = row["action"].as_str() else {
            continue;
        };
        if !served.contains(action) {
            return Err(format!(
                "row {id} names action {action}, which conveyor_actions::registry() does not serve"
            ));
        }
    }
    Ok(())
}

/// @verify=FAB.P2.1
///
/// The 140 M1 stage definitions exist exactly once each, keyed `(blueprint, stage)`, and every
/// action a row names is one the registry actually serves.
#[test]
fn every_m1_stage_row_exists_once() {
    let rows = committed_stage_rows();
    assert_eq!(
        rows.len(),
        M1_STAGE_ROWS,
        "the M1 inventory has {M1_STAGE_ROWS} stage rows"
    );

    let ids: BTreeSet<String> = rows
        .iter()
        .map(|row| {
            row["id"]
                .as_str()
                .expect("every stage row has an id")
                .to_owned()
        })
        .collect();
    let expected: BTreeSet<String> = (18..=157).map(|n| format!("PR-P{n}")).collect();
    assert_eq!(
        ids, expected,
        "ids must be exactly PR-P18..PR-P157, each once"
    );

    let mut seen: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    for row in &rows {
        let id = row["id"].as_str().expect("id");
        let blueprint = row["blueprint"].as_str().expect("blueprint");
        let stage = row["stage"].as_str().expect("stage");
        let kind = row["kind"].as_str().expect("kind");
        assert!(
            kind == "procedure" || kind == "knowledge",
            "{id}: kind must be procedure or knowledge, not {kind}"
        );
        if let Some(previous) = seen.insert((blueprint, stage), id) {
            panic!("{id}: ({blueprint}, {stage}) is already row {previous}");
        }
    }

    validate_stage_rows(&rows).unwrap_or_else(|refusal| panic!("{refusal}"));
}

/// @verify=FAB.P2.2
///
/// A row whose action the registry does not serve is refused, and the refusal names both the row
/// id and the action. The committed set passes the same validator.
#[test]
fn an_unregistered_action_is_refused_by_row() {
    let committed = committed_stage_rows();
    assert!(
        validate_stage_rows(&committed).is_ok(),
        "the committed stage rows may only name registered actions"
    );

    let synthetic = serde_json::json!({
        "id": "PR-P999",
        "blueprint": "demo_video",
        "stage": "synthetic_unregistered",
        "kind": "procedure",
        "action": "not.a_registered_action",
        "params": {},
    });
    let result = validate_stage_rows(&[synthetic]);
    let refusal = result.expect_err("an unregistered action must be refused");
    assert!(
        refusal.contains("PR-P999"),
        "the refusal names the row: {refusal}"
    );
    assert!(
        refusal.contains("not.a_registered_action"),
        "the refusal names the action: {refusal}"
    );

    // A knowledge row names no action, so no action can be unregistered on it.
    let knowledge = serde_json::json!({
        "id": "PR-P998",
        "blueprint": "demo_video",
        "stage": "synthetic_knowledge",
        "kind": "knowledge",
        "action": null,
        "params": {},
    });
    assert!(validate_stage_rows(&[knowledge]).is_ok());
}
