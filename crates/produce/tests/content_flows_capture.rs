//! M5T U2 (conveyor#2478) — the capture, ingest, asset and record stage rows carry their
//! authored parameters and bind the delivered tools.
//!
//! The owned rows are the `coverage-register.json` rows whose owner is issue #2478: the
//! `source_ingest`, `site_capture`, `media_discovery`, `ai_image_gen`, `ai_video_gen`,
//! `audiobook_ingest` and `demo_video_record` stage rows in `seed/content-stages.json`. Each row's
//! `params` carries the legacy StageSpec declaration read from the pinned snapshot
//! (`docs/plans/merqi/M5T/legacy-source.json`) plus its authored parameter templates, and the
//! blueprint phases over the same tools carry their params too. An `ai_video_gen` phase with no
//! `video_gen` registration reports the typed `unconfigured(video_gen)` refusal rather than a
//! silent skip.
//!
//! @verify=U2.P1.1
//! @verify=U2.P1.2
//! @verify=U2.P2.1
//! @verify=U2.P2.2

use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::process::ActionFacts;
use conveyor_produce::define;
use conveyor_produce::manifest::{self, Blueprint, Family, Phase};
use conveyor_workflow::definition::{PublishFacts, validate_publish};
use serde_json::{Value, json};

const ISSUE: u64 = 2478;

/// The legacy StageSpec declaration fields the snapshot pins and every owned row carries.
const STAGE_SPEC_FIELDS: [&str; 6] = [
    "handler",
    "provider_slots",
    "depends_on",
    "parallel_group",
    "pause_after",
    "timeout_seconds",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let raw =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

/// The `(blueprint, stage)` pairs the coverage register assigns to #2478.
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
        if parts.len() != 3 || parts[0] != "stage" {
            // The unit also owns the two upload routes; they carry no stage row here.
            continue;
        }
        pairs.push((parts[1].to_owned(), parts[2].to_owned()));
    }
    assert_eq!(
        pairs.len(),
        28,
        "the register assigns #2478 twenty-eight stage rows"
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

/// Assert one stage-row parameter is the caller-input template for its own authored field.
fn assert_row_template(
    row_id: &str,
    params: &serde_json::Map<String, Value>,
    stage: &str,
    key: &str,
) {
    let expected = format!("{{{{ run.inputs.phases.{stage}.{key} }}}}");
    assert_eq!(
        params.get(key).and_then(Value::as_str),
        Some(expected.as_str()),
        "{row_id}: params.{key} must read the caller's authored value"
    );
}

/// Assert a phase's params are a non-empty object.
fn phase_params<'a>(blueprint: &str, phase: &'a Phase) -> &'a serde_json::Map<String, Value> {
    let params = phase
        .params
        .as_object()
        .unwrap_or_else(|| panic!("{blueprint}/{}: phase params must be an object", phase.id));
    assert!(
        !params.is_empty(),
        "{blueprint}/{}: the phase must carry its authored params",
        phase.id
    );
    params
}

#[test]
// @verify=U2.P1.1 conveyor#2478: every ingest and capture row has non-empty authored parameters matching its legacy StageSpec fields.
fn every_ingest_and_capture_row_has_authored_parameters() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));
    let served = conveyor_actions::registry().names();

    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        let params = row["params"]
            .as_object()
            .unwrap_or_else(|| panic!("{id}: params is not an object"));
        assert!(
            !params.is_empty(),
            "{id} ({blueprint}/{stage}): params must not be empty"
        );
        let snap = legacy_stage(&legacy, &blueprint, &stage);
        for field in STAGE_SPEC_FIELDS {
            assert_eq!(
                params.get(field),
                snap.get(field),
                "{id} ({blueprint}/{stage}): params.{field} must match the legacy StageSpec"
            );
        }
        let action = row["action"].as_str().expect("a row action");
        assert!(
            served.contains(&action),
            "{id}: action {action} is not served by the registry"
        );
    }

    let mut ingest = 0;
    let mut capture = 0;
    let mut audiobook = 0;
    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        let params = row["params"].as_object().expect("params object");
        match stage.as_str() {
            "source_ingest" => {
                ingest += 1;
                assert_eq!(
                    row["action"],
                    json!("webscraper.scrape_bulk"),
                    "{id}: source_ingest binds webscraper.scrape_bulk"
                );
                for key in ["urls", "max_depth", "auth_config", "allow_network"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            "site_capture" => {
                capture += 1;
                assert_eq!(
                    row["action"],
                    json!("media.record_browser"),
                    "{id}: site_capture binds media.record_browser"
                );
                for key in ["url", "viewport", "session", "auth_refs", "allow_network"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            "audiobook_ingest" => {
                audiobook += 1;
                assert_eq!(
                    row["action"],
                    json!("documents.ingest"),
                    "{id}: audiobook_ingest binds documents.ingest"
                );
                for key in ["manuscript_ref", "chapter_mode", "pronunciations"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            _ => {}
        }
    }
    assert_eq!(ingest, 11, "the eleven source_ingest rows");
    assert_eq!(capture, 2, "the two site_capture rows");
    assert_eq!(audiobook, 1, "the one audiobook_ingest row");

    // Every owned row has its executable stage binding in the procedures seed, calling the tool
    // its stage row names.
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let bindings = procedures["stages"]
        .as_array()
        .expect("the procedure seed's stage bindings");
    let mut bound = 0;
    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        let action = row["action"].as_str().expect("a row action");
        let binding = bindings
            .iter()
            .find(|entry| entry["id"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("{id} ({blueprint}/{stage}): no stage binding"));
        assert_eq!(binding["action"].as_str(), Some(action));
        let steps = binding["steps"].as_array().expect("the binding's steps");
        assert!(!steps.is_empty(), "{id}: no executable step");
        for step in steps {
            assert_eq!(step["action"].as_str(), Some(action));
        }
        bound += 1;
    }
    assert_eq!(bound, 28, "every owned row has one stage binding");
}

#[test]
// @verify=U2.P1.2 conveyor#2478: a capture phase binds webscraper.scrape_bulk or media.record_browser and carries its params.
fn a_capture_phase_binds_its_tool() {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    assert!(
        loaded.unresolved.is_empty(),
        "every committed phase resolves at this build: {:?}",
        loaded.unresolved
    );

    let mut scrape = 0;
    let mut record = 0;
    for blueprint in &loaded.blueprints {
        for phase in &blueprint.phases {
            if matches!(
                phase.action.as_str(),
                "webscraper.scrape_bulk" | "media.record_browser"
            ) {
                let params = phase_params(&blueprint.key, phase);
                if phase.action == "webscraper.scrape_bulk" {
                    scrape += 1;
                    for key in ["urls", "max_depth", "auth_config"] {
                        let expected = format!("{{{{ run.inputs.phases.{}.{key} }}}}", phase.id);
                        assert_eq!(
                            params.get(key).and_then(Value::as_str),
                            Some(expected.as_str()),
                            "{}/{}: params.{key} must read the caller's authored value",
                            blueprint.key,
                            phase.id
                        );
                    }
                } else {
                    record += 1;
                }
            }
        }
    }
    assert!(
        scrape >= 3,
        "the video-family blueprints bind webscraper.scrape_bulk (found {scrape})"
    );
    assert!(
        record >= 4,
        "the blueprints bind media.record_browser (found {record})"
    );

    for key in ["action_reel", "demo_video", "generic", "lesson", "promo"] {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .unwrap_or_else(|| panic!("{key}: committed blueprint"));
        let capture = blueprint.phases.iter().find(|phase| {
            matches!(
                phase.action.as_str(),
                "webscraper.scrape_bulk" | "media.record_browser"
            )
        });
        let phase = capture.unwrap_or_else(|| {
            panic!("{key}: a video-family blueprint binds a capture/ingest tool")
        });
        assert!(
            phase
                .params
                .as_object()
                .is_some_and(|params| !params.is_empty()),
            "{key}/{}: the capture phase carries its params",
            phase.id
        );
    }
}

#[test]
// @verify=U2.P2.1 conveyor#2478: media_discovery, ai_image_gen and ai_video_gen rows carry their search, prompt, size, dialect and poll parameters.
fn asset_and_generation_rows_carry_their_parameters() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));

    let mut discovery = 0;
    let mut images = 0;
    let mut videos = 0;
    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        let params = row["params"].as_object().expect("params object");
        let snap = legacy_stage(&legacy, &blueprint, &stage);
        for field in STAGE_SPEC_FIELDS {
            assert_eq!(
                params.get(field),
                snap.get(field),
                "{id} ({blueprint}/{stage}): params.{field} must match the legacy StageSpec"
            );
        }
        match stage.as_str() {
            "media_discovery" => {
                discovery += 1;
                assert_eq!(row["action"], json!("media_discovery.search"));
                for key in ["query", "sources", "limit"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            "ai_image_gen" => {
                images += 1;
                assert_eq!(row["action"], json!("media.generate_image"));
                for key in ["prompt", "size", "provider"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            "ai_video_gen" => {
                videos += 1;
                assert_eq!(row["action"], json!("media.generate_video"));
                for key in [
                    "prompt",
                    "size",
                    "dialect",
                    "poll_budget_ms",
                    "poll_interval_ms",
                ] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            _ => {}
        }
    }
    assert_eq!(discovery, 5, "the five media_discovery rows");
    assert_eq!(images, 4, "the four ai_image_gen rows");
    assert_eq!(videos, 3, "the three ai_video_gen rows");

    // The delivered generation and search transports are registered, and the video transport's
    // declared budget bounds its poll.
    let registry = conveyor_actions::registry();
    for action in [
        "media_discovery.search",
        "media.generate_image",
        "media.generate_video",
    ] {
        assert!(
            registry.get(action).is_some(),
            "the delivered tool {action} is registered"
        );
    }
    let video = registry
        .get("media.generate_video")
        .expect("media.generate_video is registered");
    assert_eq!(
        video.timeout_ms, 1_200_000,
        "media.generate_video's declared budget bounds the poll"
    );
    let schema = video.input_schema();
    assert!(
        schema["required"]
            .as_array()
            .is_some_and(|required| required.iter().any(|field| field == "prompt")),
        "media.generate_video requires its prompt: {schema}"
    );

    // Every blueprint phase over these tools carries its authored params too.
    let loaded = manifest::load_all(&conveyor_actions::registry().names())
        .expect("the committed blueprints load");
    for blueprint in &loaded.blueprints {
        for phase in &blueprint.phases {
            if matches!(
                phase.action.as_str(),
                "media_discovery.search" | "media.generate_image" | "media.generate_video"
            ) {
                phase_params(&blueprint.key, phase);
            }
        }
    }
}

#[test]
// @verify=U2.P2.2 conveyor#2478: an ai_video_gen phase with no video_gen registration reports unconfigured(video_gen), never a silent skip.
fn a_missing_video_provider_is_a_typed_refusal() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");

    let (blueprint_name, stage) = owned_pairs()
        .into_iter()
        .find(|(_, stage)| stage == "ai_video_gen")
        .expect("an ai_video_gen row");
    let row = stage_row(rows, &blueprint_name, &stage);
    assert_eq!(row["action"], json!("media.generate_video"));

    // The phase validates against the live registry (it is never dropped or silently skipped),
    // and the action that runs it is registered.
    let blueprint = Blueprint {
        key: "synthetic_ai_video_gen".to_owned(),
        title: "A synthetic ai_video_gen phase".to_owned(),
        family: Family::Production,
        phases: vec![Phase {
            id: stage.clone(),
            action: row["action"].as_str().expect("row action").to_owned(),
            params: row["params"].clone(),
            when: None,
            procedure_key: None,
        }],
    };
    let mut inputs = std::collections::BTreeMap::new();
    inputs.insert(stage.clone(), json!({}));
    let definition = define::build(&blueprint, &inputs).expect("the ai_video_gen phase compiles");
    assert_eq!(definition.nodes.len(), 1);
    assert_eq!(
        definition.nodes[0].action.as_deref(),
        Some("media.generate_video")
    );
    let facts: Vec<ActionFacts> = conveyor_actions::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect();
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &facts,
            procedures: &[],
            gates: &[],
        },
    )
    .expect("the validated phase is not silently skipped");

    // With no tenant registration and no deployment environment, the transport's destination
    // resolution is the typed unconfigured(video_gen) refusal.
    let error = conveyor_actions::integrations::video::resolve_destination(None, None)
        .expect_err("no video_gen registration must refuse");
    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-service-unconfigured");
    assert!(
        error.detail.contains("video_gen"),
        "the refusal names the service: {}",
        error.detail
    );

    // The tenant registration wins over the environment; the environment is the fallback.
    let tenant = "https://tenant.example.test/videos";
    let environment = "https://env.example.test/videos";
    assert_eq!(
        conveyor_actions::integrations::video::resolve_destination(
            Some(tenant.to_owned()),
            Some(environment.to_owned()),
        )
        .expect("the tenant destination resolves"),
        tenant
    );
    assert_eq!(
        conveyor_actions::integrations::video::resolve_destination(
            None,
            Some(environment.to_owned())
        )
        .expect("the environment destination resolves"),
        environment
    );
}
