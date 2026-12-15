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

// ---------------------------------------------------------------------------
// FAB.P3 — the five authoring presets carry their measured style knobs, and the
// 21 prompt templates are knowledge rows a compile can bind, not repository files.

/// The authoring presets named by PR-P158..PR-P162.
const PRESET_CODES: [&str; 5] = [
    "default",
    "launch_film_punchy",
    "explainer_calm",
    "demo_forward",
    "founder_story",
];

/// The seven measured style knobs every preset carries.
const PRESET_KNOBS: [&str; 7] = [
    "wpm",
    "lufs",
    "tone",
    "voices",
    "dialogue",
    "transition",
    "mode",
];

fn committed_knowledge() -> Value {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-knowledge.json");
    read_json(&path)
}

/// Refuse a preset whose code or knob the authoring presets do not define. The refusal names both
/// the row id and the offending key, so a bad row is diagnosed rather than merely counted.
fn validate_preset_rows(rows: &[Value]) -> Result<(), String> {
    let codes: BTreeSet<&str> = PRESET_CODES.into_iter().collect();
    let knobs: BTreeSet<&str> = PRESET_KNOBS.into_iter().collect();
    for row in rows {
        let id = row["id"]
            .as_str()
            .ok_or_else(|| "a preset row has no string id".to_owned())?;
        let code = row["code"]
            .as_str()
            .ok_or_else(|| format!("row {id} has no string code"))?;
        if !codes.contains(code) {
            return Err(format!(
                "row {id} names preset code {code}, which the authoring presets do not carry"
            ));
        }
        let row_knobs = row["knobs"]
            .as_object()
            .ok_or_else(|| format!("row {id} has no knobs object"))?;
        for key in row_knobs.keys() {
            if !knobs.contains(key.as_str()) {
                return Err(format!(
                    "row {id} carries unknown style key {key}, which the presets do not define"
                ));
            }
        }
    }
    Ok(())
}

/// @verify=FAB.P3.1
///
/// The five authoring presets exist exactly once each (PR-P158..PR-P162) and carry all seven
/// measured style knobs with the values stated in the M1 inventory. A preset whose code or knob is
/// unknown is refused by name.
#[test]
fn the_five_presets_carry_their_measured_knobs() {
    let document = committed_knowledge();
    let presets = document["presets"]
        .as_array()
        .unwrap_or_else(|| panic!("seed/content-knowledge.json: presets is not an array"));

    let expected: BTreeMap<&str, Value> = BTreeMap::from([
        (
            "default",
            serde_json::json!({
                "wpm": 150, "lufs": -16, "tone": "neutral", "voices": 2,
                "dialogue": true, "transition": "cut", "mode": "autopilot",
            }),
        ),
        (
            "launch_film_punchy",
            serde_json::json!({
                "wpm": 165, "lufs": -14, "tone": "energetic", "voices": 2,
                "dialogue": true, "transition": "cut", "mode": "autopilot",
            }),
        ),
        (
            "explainer_calm",
            serde_json::json!({
                "wpm": 135, "lufs": -16, "tone": "calm", "voices": 1,
                "dialogue": false, "transition": "dissolve", "mode": "preview",
            }),
        ),
        (
            "demo_forward",
            serde_json::json!({
                "wpm": 155, "lufs": -15, "tone": "confident", "voices": 2,
                "dialogue": true, "transition": "cut", "mode": "preview",
            }),
        ),
        (
            "founder_story",
            serde_json::json!({
                "wpm": 145, "lufs": -16, "tone": "warm", "voices": 1,
                "dialogue": false, "transition": "dissolve", "mode": "careful",
            }),
        ),
    ]);

    assert_eq!(
        presets.len(),
        PRESET_CODES.len(),
        "the M1 inventory has five authoring presets"
    );

    let ids: BTreeSet<String> = presets
        .iter()
        .map(|row| {
            row["id"]
                .as_str()
                .expect("every preset row has an id")
                .to_owned()
        })
        .collect();
    let expected_ids: BTreeSet<String> = (158..=162).map(|n| format!("PR-P{n}")).collect();
    assert_eq!(
        ids, expected_ids,
        "ids must be exactly PR-P158..PR-P162, each once"
    );

    for row in presets {
        let code = row["code"].as_str().expect("every preset row has a code");
        let expected_knobs = expected
            .get(code)
            .unwrap_or_else(|| panic!("{code}: not an authoring preset"));
        assert_eq!(
            row["knobs"], *expected_knobs,
            "{code}: the measured style knobs"
        );
        for key in PRESET_KNOBS {
            assert!(
                row["knobs"].get(key).is_some(),
                "{code}: knob {key} is missing"
            );
        }
    }

    validate_preset_rows(presets).unwrap_or_else(|refusal| panic!("{refusal}"));

    let unknown_code = serde_json::json!({
        "id": "PR-P999",
        "code": "unknown",
        "knobs": {},
    });
    let refusal =
        validate_preset_rows(&[unknown_code]).expect_err("an unknown preset code must be refused");
    assert!(
        refusal.contains("PR-P999"),
        "the refusal names the row: {refusal}"
    );
    assert!(
        refusal.contains("unknown"),
        "the refusal names the key: {refusal}"
    );

    let unknown_key = serde_json::json!({
        "id": "PR-P998",
        "code": "default",
        "knobs": {"style": "unknown"},
    });
    let refusal =
        validate_preset_rows(&[unknown_key]).expect_err("an unknown style key must be refused");
    assert!(
        refusal.contains("PR-P998"),
        "the refusal names the row: {refusal}"
    );
    assert!(
        refusal.contains("style"),
        "the refusal names the key: {refusal}"
    );
}

/// @verify=FAB.P3.2
///
/// The 21 M1 prompt templates exist exactly once each (PR-P163..PR-P183), carry the exact §4
/// paths, and hold non-empty template content.
#[test]
fn the_21_templates_are_rows() {
    let document = committed_knowledge();
    let templates = document["templates"]
        .as_array()
        .unwrap_or_else(|| panic!("seed/content-knowledge.json: templates is not an array"));

    assert_eq!(
        templates.len(),
        21,
        "the M1 inventory has 21 prompt templates"
    );

    let ids: BTreeSet<String> = templates
        .iter()
        .map(|row| {
            row["id"]
                .as_str()
                .expect("every template row has an id")
                .to_owned()
        })
        .collect();
    let expected_ids: BTreeSet<String> = (163..=183).map(|n| format!("PR-P{n}")).collect();
    assert_eq!(
        ids, expected_ids,
        "ids must be exactly PR-P163..PR-P183, each once"
    );

    let paths: BTreeSet<&str> = templates
        .iter()
        .map(|row| row["path"].as_str().expect("every template row has a path"))
        .collect();
    let expected_paths: BTreeSet<&str> = [
        "analysis/site_analysis.md",
        "editing/video_edit_plan.md",
        "scripts/base_prompt.md",
        "scripts/about.md",
        "scripts/blog_index.md",
        "scripts/blog_post.md",
        "scripts/contact.md",
        "scripts/dashboard.md",
        "scripts/documentation.md",
        "scripts/faq.md",
        "scripts/form_page.md",
        "scripts/gallery.md",
        "scripts/generic.md",
        "scripts/homepage.md",
        "scripts/landing.md",
        "scripts/login.md",
        "scripts/pricing.md",
        "scripts/product_listing.md",
        "scripts/product_page.md",
        "storyline/chapter_structure.md",
        "storyline/storyline_development.md",
    ]
    .into_iter()
    .collect();
    assert_eq!(
        paths, expected_paths,
        "the rows must carry exactly the §4 template paths"
    );

    for row in templates {
        let id = row["id"].as_str().expect("template id");
        let content = row["content"]
            .as_str()
            .unwrap_or_else(|| panic!("{id}: content is not a string"));
        assert!(!content.trim().is_empty(), "{id}: content is empty");
    }
}

// ---------------------------------------------------------------------------
// FAB.P4 — the six archived predecessor microservices are procedure/knowledge
// rows, not services, schemas or a Python library. 05 §2 line 51 records them
// as "subsumed by the site-analysis and content services": the site-analysis
// family lands on `crates/analysis`/`analyse.*` (05 §2 line 35) and the content
// service on `produce.script` (05 §2 line 41). CI-D25 names the six.

/// The six predecessor services named by M1 `capability-inventory.md` CI-D25.
const PREDECESSORS: [&str; 6] = [
    "analyzer",
    "brand",
    "critique",
    "review",
    "narrative",
    "script",
];

fn committed_predecessor_rows() -> Vec<Value> {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-predecessors.json");
    let document = read_json(&path);
    document["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("{path}: rows is not an array"))
        .clone()
}

/// @verify=FAB.P4.1
///
/// The six predecessor microservices each have at least one row, the predecessor set is exactly
/// those six by name, and every stage names an action the registry actually serves. A failure
/// reports the row count per predecessor by name.
#[test]
fn the_six_predecessor_processes_have_rows() {
    let rows = committed_predecessor_rows();
    let served: BTreeSet<&str> = conveyor_actions::registry().names().into_iter().collect();

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for row in &rows {
        let id = row["id"].as_str().expect("every predecessor row has an id");
        let predecessor = row["predecessor"]
            .as_str()
            .unwrap_or_else(|| panic!("{id}: predecessor is not a string"));
        *counts.entry(predecessor.to_owned()).or_insert(0) += 1;

        let kind = row["kind"]
            .as_str()
            .unwrap_or_else(|| panic!("{id}: kind is not a string"));
        assert!(
            kind == "procedure" || kind == "knowledge",
            "{id}: kind must be procedure or knowledge, not {kind}"
        );

        let stages = row["stages"]
            .as_array()
            .unwrap_or_else(|| panic!("{id}: stages is not an array"));
        assert!(!stages.is_empty(), "{id}: has no stage rows");
        for stage in stages {
            let stage_name = stage["stage"]
                .as_str()
                .unwrap_or_else(|| panic!("{id}: a stage has no string name"));
            let action = stage["action"]
                .as_str()
                .unwrap_or_else(|| panic!("{id}: stage {stage_name} names no string action"));
            assert!(
                served.contains(action),
                "{id}: stage {stage_name} names action {action}, which conveyor_actions::registry() does not serve"
            );
        }
    }

    // The row count per predecessor, by name — the failure message's first line.
    let per_predecessor: String = PREDECESSORS
        .iter()
        .map(|name| format!("{name}={}", counts.get(*name).copied().unwrap_or(0)))
        .collect::<Vec<_>>()
        .join(", ");

    let present: BTreeSet<&str> = counts.keys().map(String::as_str).collect();
    let expected: BTreeSet<&str> = PREDECESSORS.into_iter().collect();
    assert_eq!(
        present, expected,
        "predecessors must be exactly the six, by name; row counts: {per_predecessor}"
    );

    for name in PREDECESSORS {
        assert!(
            counts.get(name).copied().unwrap_or(0) >= 1,
            "predecessor {name} has no row; row counts: {per_predecessor}"
        );
    }
}

// ---------------------------------------------------------------------------
// FAB.P5 — a project type row serves the phase list a run reads, and each phase
// maps to a registered action.

/// @verify=FAB.P5.1
///
/// Every active content `project_type` row in `seed/catalogue.json` offers a `meta.phases` list
/// that resolves, phase id by phase id, against its blueprint loaded through the production
/// manifest loader. Each such phase maps to an action `conveyor_actions::registry()` serves, and
/// the loaded manifest's unresolved list stays empty: a phase with no registered action would be
/// reported there rather than silently dropped, so a run never reads a phase it cannot execute.
///
/// `showcase` refactors onto `demo_video`, so that is the blueprint its phase list is checked
/// against.
#[test]
fn a_project_type_row_serves_its_phase_list() {
    let catalogue_path = format!("{}/../../seed/catalogue.json", env!("CARGO_MANIFEST_DIR"));
    let catalogue = read_json(&catalogue_path);
    let entries = catalogue["entries"]
        .as_array()
        .expect("seed/catalogue.json has an entries array");

    let registered = conveyor_actions::registry().names();
    let served: BTreeSet<&str> = registered.iter().copied().collect();
    let loaded = conveyor_produce::manifest::load_all(&registered)
        .expect("every committed blueprint loads against the live registry");
    assert!(
        loaded.unresolved.is_empty(),
        "the loaded manifest's unresolved list must be empty, but declares: {}",
        loaded
            .unresolved
            .iter()
            .map(|phase| format!("{}:{}", phase.blueprint, phase.phase))
            .collect::<Vec<_>>()
            .join(", ")
    );

    for code in CONTENT_CODES {
        let entry = entries
            .iter()
            .find(|entry| {
                entry["kind"] == "project_type"
                    && entry["code"] == code
                    && entry["is_active"] == true
            })
            .unwrap_or_else(|| panic!("{code}: no active project_type catalogue row"));

        // `showcase` has no blueprint of its own; it refactors onto `demo_video`.
        let blueprint_code = if code == "showcase" {
            "demo_video"
        } else {
            code
        };
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == blueprint_code)
            .unwrap_or_else(|| panic!("{code}: blueprint `{blueprint_code}` was not loaded"));

        for phase in entry["meta"]["phases"]
            .as_array()
            .unwrap_or_else(|| panic!("{code}: meta.phases is not an array"))
        {
            let phase_id = phase
                .as_str()
                .unwrap_or_else(|| panic!("{code}: meta.phases holds a non-string"));
            let blueprint_phase = blueprint
                .phases
                .iter()
                .find(|candidate| candidate.id == phase_id)
                .unwrap_or_else(|| {
                    panic!(
                        "{code}: phase `{phase_id}` is not a phase of blueprint `{blueprint_code}`"
                    )
                });
            assert!(
                served.contains(blueprint_phase.action.as_str()),
                "{code}: phase `{phase_id}` maps to action `{}`, which conveyor_actions::registry() does not serve",
                blueprint_phase.action
            );
        }
    }
}

/// The `run.inputs.<key>` paths a template reads, e.g. `{{run.inputs.topic}}` -> `topic`.
fn run_input_keys(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::String(text) => {
            let mut rest = text.as_str();
            while let Some(start) = rest.find("{{") {
                let after = &rest[start + 2..];
                let Some(end) = after.find("}}") else {
                    break;
                };
                let expr = after[..end].trim();
                if let Some(key) = expr.strip_prefix("run.inputs.") {
                    out.insert(key.trim().to_owned());
                }
                rest = &after[end + 2..];
            }
        }
        Value::Array(items) => items.iter().for_each(|item| run_input_keys(item, out)),
        Value::Object(map) => map.values().for_each(|item| run_input_keys(item, out)),
        _ => {}
    }
}

#[test]
// @verify=U1.P1.2 conveyor#2477: the authoring procedure binds each family's script phase and the phase's params reach the procedure's step.
fn the_authoring_procedure_binds_each_familys_script_phase() {
    use conveyor_produce::manifest;

    let root = env!("CARGO_MANIFEST_DIR");
    let procedures = read_json(&format!(
        "{root}/../../seed/content-produce-procedures.json"
    ));
    let procedure = procedures["procedures"]
        .as_array()
        .expect("procedures")
        .iter()
        .find(|row| row["key"] == "merqi.produce.authoring")
        .expect("merqi.produce.authoring is committed");
    let steps = procedure["steps"].as_array().expect("authoring steps");

    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    let families = procedures["families"].as_array().expect("families");
    assert_eq!(families.len(), 8, "the eight production families");

    for family in families {
        let blueprint_key = family["blueprint"].as_str().expect("a family blueprint");
        assert_eq!(
            family["procedure"].as_str(),
            Some("merqi.produce.authoring"),
            "{blueprint_key}: the family's authoring procedure"
        );
        // showcase refactors onto the demo_video blueprint (M1 PR-P14).
        let blueprint_name = if blueprint_key == "showcase" {
            "demo_video"
        } else {
            blueprint_key
        };
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == blueprint_name)
            .unwrap_or_else(|| panic!("{blueprint_key}: no committed blueprint"));
        let authoring_phases = family["authoring_phases"]
            .as_array()
            .expect("authoring phases");
        assert!(
            !authoring_phases.is_empty(),
            "{blueprint_key}: no authoring phase"
        );
        for phase_name in authoring_phases {
            let phase_name = phase_name.as_str().expect("a phase id");
            let phase = blueprint
                .phases
                .iter()
                .find(|phase| phase.id == phase_name)
                .unwrap_or_else(|| panic!("{blueprint_key}/{phase_name}: no committed phase"));
            let action = phase.action.as_str();
            assert!(
                matches!(
                    action,
                    "produce.brief" | "produce.script" | "produce.storyboard"
                ),
                "{blueprint_key}/{phase_name}: {action} is not an authoring action"
            );
            let step = steps
                .iter()
                .find(|step| step["action"].as_str() == Some(action))
                .unwrap_or_else(|| panic!("the authoring procedure has no step calling {action}"));
            // The phase's params reach the procedure's step: every run.inputs.<key> the step
            // template reads is carried by the phase params under the same authored key.
            let mut read = BTreeSet::new();
            run_input_keys(&step["input_template"], &mut read);
            let params = phase
                .params
                .as_object()
                .unwrap_or_else(|| panic!("{blueprint_key}/{phase_name}: params is not an object"));
            for key in read {
                let value = params.get(&key).unwrap_or_else(|| {
                    panic!(
                        "{blueprint_key}/{phase_name}: the phase params must carry `{key}`, which the authoring procedure's {action} step reads"
                    )
                });
                let text = value.as_str().unwrap_or_else(|| {
                    panic!("{blueprint_key}/{phase_name}: params.{key} must be a template")
                });
                assert_eq!(
                    text,
                    format!("{{{{ run.inputs.phases.{phase_name}.{key} }}}}"),
                    "{blueprint_key}/{phase_name}: params.{key} must read the caller's authored value"
                );
            }
        }
    }
}
