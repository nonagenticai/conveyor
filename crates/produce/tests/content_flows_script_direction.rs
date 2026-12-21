//! M5T U1 (conveyor#2477) — the script, plan and direction stage rows carry their authored
//! parameters and published procedures, and the video-family blueprints bind them.
//!
//! The owned rows are the `coverage-register.json` rows whose owner is issue #2477: every stage
//! row in `seed/content-stages.json` that belongs to the script, plan and direction families.
//! Each row's `params` carries the legacy StageSpec declaration read from the pinned snapshot
//! (`docs/plans/merqi/M5T/legacy-source.json`) plus its authored parameter templates; every
//! knowledge-kind row has a published procedure row in `seed/content-produce-procedures.json`
//! that its owning blueprint phase names; and one video-family blueprint compiled in process
//! carries the caller's authored values into the node payload of every owned phase.
//!
//! @verify=U1.P1.1
//! @verify=U1.P2.1
//! @verify=U1.P3.1

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use conveyor_produce::define::{self, DefineError};
use conveyor_produce::manifest;
use conveyor_workflow::definition::{NodeKindTag, PublishFacts, validate_publish};
use conveyor_workflow::nodes::{input, input_context, procedure_inputs};
use serde_json::{Value, json};

const ISSUE: u64 = 2477;

/// The legacy StageSpec declaration fields the snapshot pins and every owned row carries.
const STAGE_SPEC_FIELDS: [&str; 6] = [
    "handler",
    "provider_slots",
    "depends_on",
    "parallel_group",
    "pause_after",
    "timeout_seconds",
];

/// The authored parameter vocabulary of the script and plan families.
const VOCAB: [&str; 13] = [
    "topic",
    "tone",
    "target_duration_ms",
    "duration_ms",
    "audience",
    "source_refs",
    "language",
    "pacing",
    "opt_in",
    "target_url",
    "feature",
    "document_id",
    "rubric",
];

/// The authored keys every script/plan row carries.
const SCRIPT_KEYS: [&str; 8] = [
    "topic",
    "tone",
    "target_duration_ms",
    "audience",
    "source_refs",
    "language",
    "pacing",
    "opt_in",
];

/// The script-and-plan stage names whose rows must carry the full authored vocabulary.
const SCRIPT_STAGES: [&str; 12] = [
    "app_review_script",
    "audiobook_plan",
    "brief_intake",
    "course_outline",
    "cro_audit_script",
    "demo_video_gen",
    "lesson_script",
    "promo_script",
    "script_doctor",
    "script_draft",
    "seo_audit_script",
    "website_review_script",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let raw =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

/// The `(blueprint, stage)` pairs the coverage register assigns to #2477.
fn owned_pairs() -> Vec<(String, String)> {
    let register = read_json(&repo_root().join("docs/plans/merqi/M5T/coverage-register.json"));
    let rows = register["rows"].as_array().expect("the register rows");
    let mut pairs = Vec::new();
    for row in rows {
        let owner = &row["owner"];
        if owner["issue"].as_u64() != Some(ISSUE) {
            continue;
        }
        let id = row["id"].as_str().expect("a register row id");
        let parts: Vec<&str> = id.split('|').collect();
        assert_eq!(
            parts.len(),
            3,
            "{id}: a stage row id is kind|blueprint|stage"
        );
        assert_eq!(parts[0], "stage", "{id}: #2477 owns stage rows only");
        pairs.push((parts[1].to_owned(), parts[2].to_owned()));
    }
    assert_eq!(
        pairs.len(),
        44,
        "the register assigns #2477 forty-four stage rows"
    );
    pairs
}

/// The committed stage row for `(blueprint, stage)`.
fn stage_row(rows: &[Value], blueprint: &str, stage: &str) -> Value {
    rows.iter()
        .find(|row| {
            row["blueprint"].as_str() == Some(blueprint) && row["stage"].as_str() == Some(stage)
        })
        .unwrap_or_else(|| panic!("no committed stage row for {blueprint}/{stage}"))
        .clone()
}

/// The legacy StageSpec snapshot for `(blueprint, stage)`.
fn legacy_stage(legacy: &Value, blueprint: &str, stage: &str) -> Value {
    let project = legacy["project_types"]
        .as_array()
        .expect("legacy project_types")
        .iter()
        .find(|pt| pt["code"].as_str() == Some(blueprint))
        .unwrap_or_else(|| panic!("legacy project type {blueprint}"));
    project["stages"]
        .as_array()
        .expect("legacy stages")
        .iter()
        .find(|s| s["name"].as_str() == Some(stage))
        .unwrap_or_else(|| panic!("legacy stage {blueprint}/{stage}"))
        .clone()
}

#[test]
// @verify=U1.P1.1 conveyor#2477: every owned row has non-empty params matching its legacy StageSpec fields and its authored keys.
fn every_owned_stage_row_carries_its_legacy_stage_spec_and_authored_params() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));

    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        let params = row["params"]
            .as_object()
            .unwrap_or_else(|| panic!("{id}: params is not an object"));
        assert!(!params.is_empty(), "{id}: params must not be empty");
        let snap = legacy_stage(&legacy, &blueprint, &stage);
        for field in STAGE_SPEC_FIELDS {
            assert_eq!(
                params.get(field),
                snap.get(field),
                "{id} ({blueprint}/{stage}): params.{field} must match the legacy StageSpec"
            );
        }
        let authored: Vec<&String> = params
            .keys()
            .filter(|key| VOCAB.contains(&key.as_str()))
            .collect();
        assert!(
            !authored.is_empty(),
            "{id} ({blueprint}/{stage}): no authored parameter reached params"
        );
        for key in &authored {
            let value = params
                .get(key.as_str())
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{id}: params.{key} is not a string template"));
            assert!(
                value.starts_with("{{ run.inputs.phases.") && value.ends_with(" }}"),
                "{id}: params.{key} must be a caller-input template, got {value:?}"
            );
            assert!(
                value.contains(&format!(".{key} }}")),
                "{id}: params.{key} must read its own authored field, got {value:?}"
            );
        }
        if SCRIPT_STAGES.contains(&stage.as_str()) {
            for key in SCRIPT_KEYS {
                assert!(
                    params.get(key).is_some_and(|value| value
                        .as_str()
                        .is_some_and(|text| text.contains("{{ run.inputs.phases."))),
                    "{id} ({stage}): a script/plan row must carry params.{key}"
                );
            }
        }
    }
}

#[test]
// @verify=U1.P2.1 conveyor#2477: every knowledge-kind row has a published procedure row and the owning blueprint phase names its procedure key.
fn every_knowledge_row_has_a_published_procedure_its_owning_phase_binds() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let published = procedures["procedures"]
        .as_array()
        .expect("the published procedures array");
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");

    let mut knowledge = 0;
    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        if row["kind"].as_str() != Some("knowledge") {
            continue;
        }
        knowledge += 1;
        let serving: Vec<&Value> = published
            .iter()
            .filter(|proc| {
                proc["serves"]
                    .as_array()
                    .is_some_and(|serves| serves.iter().any(|s| s.as_str() == Some(id)))
            })
            .collect();
        assert_eq!(
            serving.len(),
            1,
            "{id} ({blueprint}/{stage}): exactly one published procedure row must serve it, found {}",
            serving.len()
        );
        let proc = serving[0];
        let key = proc["key"].as_str().expect("a procedure key");
        let steps = proc["steps"].as_array().expect("procedure steps");
        assert!(!steps.is_empty(), "{key}: a published procedure has steps");
        for step in steps {
            let action = step["action"].as_str().expect("a step action");
            assert!(
                names.contains(&action),
                "{key}: step action {action} is not registered"
            );
            assert!(
                step["inspection"].is_object(),
                "{key}: step {action} carries its inspection"
            );
            assert!(
                step["acceptance_criteria"]
                    .as_array()
                    .is_some_and(|c| !c.is_empty()),
                "{key}: step {action} carries acceptance criteria"
            );
            assert!(
                step["outputs"].as_array().is_some_and(|o| !o.is_empty()),
                "{key}: step {action} names its outputs"
            );
            assert!(
                step["input_template"].is_object(),
                "{key}: step {action} carries its input template"
            );
        }
        // showcase refactors onto the demo_video blueprint (M1 PR-P14).
        let blueprint_key = if blueprint == "showcase" {
            "demo_video"
        } else {
            blueprint.as_str()
        };
        let loaded_blueprint = loaded
            .blueprints
            .iter()
            .find(|candidate| candidate.key == blueprint_key)
            .unwrap_or_else(|| panic!("{blueprint_key}: no committed blueprint"));
        let phase = loaded_blueprint
            .phases
            .iter()
            .find(|phase| phase.procedure_key.as_deref() == Some(key))
            .unwrap_or_else(|| {
                panic!(
                    "{id} ({blueprint}/{stage}): no phase in `{blueprint_key}` binds procedure {key}"
                )
            });
        assert_eq!(
            phase.id, stage,
            "{id}: the owning {blueprint_key} phase carries the stage name"
        );
    }
    assert_eq!(
        knowledge, 15,
        "the owned knowledge-kind rows of the script and direction families"
    );
}

#[test]
// @verify=U1.P3.1 conveyor#2477: one video-family run compiles the owned phases with authored params in their node payloads and refuses a missing phase by name.
fn one_video_family_run_carries_the_authored_params_into_its_phase_payloads() {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    let blueprint = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "demo_video")
        .expect("demo_video is committed");

    let sentinels = json!({
        "brief": "a launch story brief",
        "topic": "launch story",
        "tone": "confident",
        "target_duration_ms": 12000,
        "duration_ms": 4000,
        "audience": "developers",
        "source_refs": ["https://example.test/spec"],
        "language": "en",
        "pacing": "measured",
        "opt_in": true,
        "url": "https://demo.example.test/app",
        "target_url": "https://demo.example.test/app",
        "feature": "demo.feature",
        "document_id": "00000000-0000-0000-0000-000000000000",
        "rubric": "site",
        "session": "demo-session",
        "fps": 25,
        "width": 1280,
        "height": 720
    });

    // Supply the caller's phase input for every phase whose committed params read it.
    let mut inputs: BTreeMap<String, Value> = BTreeMap::new();
    for phase in &blueprint.phases {
        let own = format!("run.inputs.phases.{}", phase.id);
        let text = serde_json::to_string(&phase.params).expect("params serialise");
        let needs_input = phase
            .params
            .as_object()
            .is_some_and(|params| params.is_empty() || text.contains(&own));
        if needs_input {
            inputs.insert(phase.id.clone(), sentinels.clone());
        }
    }

    let definition = define::build(blueprint, &inputs).expect("the demo_video blueprint compiles");
    let facts: Vec<conveyor_domain::process::ActionFacts> = conveyor_actions::registry()
        .iter()
        .map(|spec| conveyor_domain::process::ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect();
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let procedure_keys: Vec<String> = procedures["procedures"]
        .as_array()
        .expect("procedures")
        .iter()
        .filter_map(|row| row["key"].as_str().map(str::to_owned))
        .collect();
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &facts,
            procedures: &procedure_keys,
            gates: &[],
        },
    )
    .expect("the bound procedures are published, the definition is publishable");

    let ctx = input_context(define::run_inputs(&inputs));
    let owned_phases: Vec<String> = owned_pairs()
        .into_iter()
        .filter(|(bp, _)| bp == "demo_video" || bp == "showcase")
        .map(|(_, stage)| stage)
        .collect();
    assert!(!owned_phases.is_empty());

    for phase_id in &owned_phases {
        let phase = blueprint
            .phases
            .iter()
            .find(|phase| &phase.id == phase_id)
            .unwrap_or_else(|| panic!("demo_video has no owned phase {phase_id}"));
        let node = definition
            .nodes
            .iter()
            .find(|node| &node.id == phase_id)
            .unwrap_or_else(|| panic!("the definition has no node for {phase_id}"));
        assert_eq!(
            node.kind,
            if phase.procedure_key.is_some() {
                NodeKindTag::Procedure
            } else {
                NodeKindTag::Action
            },
            "{phase_id}: the node kind follows the phase binding"
        );
        let payload = match node.kind {
            NodeKindTag::Procedure => procedure_inputs(node, &ctx),
            _ => input(node, &ctx),
        }
        .unwrap_or_else(|error| panic!("{phase_id}: payload resolves: {error}"));
        let params = phase.params.as_object().expect("the phase params object");
        let authored: Vec<&String> = params
            .keys()
            .filter(|key| VOCAB.contains(&key.as_str()))
            .collect();
        assert!(
            !authored.is_empty(),
            "{phase_id}: the owned phase carries authored params"
        );
        for key in authored {
            assert_eq!(
                payload.get(key.as_str()),
                sentinels.get(key.as_str()),
                "{phase_id}: the run's node payload carries the authored {key}"
            );
        }
    }

    // A phase whose caller input is missing is refused by name, never silently skipped.
    let mut incomplete = inputs.clone();
    incomplete.remove("claim_finish");
    let error =
        define::build(blueprint, &incomplete).expect_err("a missing phase input must be refused");
    match &error {
        DefineError::PhaseInputMissing { blueprint, phase } => {
            assert_eq!(blueprint, "demo_video");
            assert_eq!(phase, "claim_finish");
        }
        other => panic!("expected PhaseInputMissing for claim_finish, got {other:?}"),
    }
    assert!(
        error.to_string().contains("claim_finish"),
        "the refusal names the phase: {error}"
    );
}
