//! FAB.P1.1 — every content production definition is a catalogue row.
//!
//! @verify=FAB.P1.1
//!
//! Each content blueprint key must be an active `project_type` entry in `seed/catalogue.json`
//! whose ordered `meta.phases` equals the blueprint's phase ids, so that `projects.create`
//! accepts the code (it refuses a code with no active `project_type` catalogue row).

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
