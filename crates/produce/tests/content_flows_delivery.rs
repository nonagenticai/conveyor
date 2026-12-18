//! M5T U7 (conveyor#2483) — the growth-bundle rows, the deliverable handoff and the publish
//! handoff carry their authored parameters and bind the delivered tools.
//!
//! The owned rows are the seven `growth_bundle` rows the coverage register assigns to issue
//! #2483: `PR-P33` (app_review), `PR-P47` (course), `PR-P71` (demo_video), `PR-P83`
//! (growth_bundle), `PR-P102` (promo), `PR-P139` (showcase) and `PR-P157` (website_review).
//! Every row carries its legacy StageSpec declaration, its per-type inputs and its output shape
//! bound to the `merqi.produce.growth_bundle` procedure; the deliverable handoff binds the
//! project's deliverable record to the manifest; and the publish handoff binds `youtube.upload`
//! for a publishable artefact, never uploading a non-publishable deliverable.
//!
//! @verify=U7.P1.1
//! @verify=U7.P2.1
//! @verify=U7.P2.2
//! @verify=U7.P3.1

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::template::{StepOutcome, TemplateCtx, resolve};
use conveyor_produce::define;
use conveyor_produce::deliver::{self, Entry};
use conveyor_produce::handoff::{DeliveryPhase, PUBLISH_ACTION, PublishPhase};
use conveyor_produce::manifest;
use serde_json::{Value, json};

const ISSUE: u64 = 2483;

/// The legacy StageSpec declaration fields the snapshot pins and every owned row carries.
const STAGE_SPEC_FIELDS: [&str; 6] = [
    "handler",
    "provider_slots",
    "depends_on",
    "parallel_group",
    "pause_after",
    "timeout_seconds",
];

/// The growth-bundle composed procedure.
const GROWTH_PROCEDURE: &str = "merqi.produce.growth_bundle";

/// The inputs the growth-bundle procedure's steps read.
const GROWTH_INPUT_KEYS: [&str; 5] = [
    "analysis_title",
    "analysis_body",
    "brief",
    "target_duration_ms",
    "title",
];

/// The snippet-pack document's output shape.
const GROWTH_OUTPUT_SHAPE: [&str; 5] = ["id", "status", "body", "meta", "category"];

/// The distinct blueprints that carry a `growth_bundle` phase. `showcase` refactors onto
/// `demo_video` (M1 `procedure-inventory.md` PR-P14), so its row shares the demo_video phase.
const GROWTH_BLUEPRINTS: [&str; 6] = [
    "app_review",
    "course",
    "demo_video",
    "growth_bundle",
    "promo",
    "website_review",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let raw =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

/// The `(blueprint, stage)` pairs the coverage register assigns to #2483.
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
            continue;
        }
        pairs.push((parts[1].to_owned(), parts[2].to_owned()));
    }
    assert_eq!(
        pairs.len(),
        7,
        "the register assigns #2483 seven growth_bundle stage rows"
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

fn entry(document_id: &str, content_hash: Option<&str>) -> Entry {
    Entry {
        document_id: document_id.to_owned(),
        title: format!("Document {document_id}"),
        kind: "output".to_owned(),
        category: Some("delivery".to_owned()),
        content_type: Some("video/mp4".to_owned()),
        size_bytes: Some(2048),
        content_hash: content_hash.map(str::to_owned),
        status: "active".to_owned(),
    }
}

fn procedure<'a>(procedures: &'a Value, key: &str) -> &'a Value {
    procedures["procedures"]
        .as_array()
        .expect("procedures")
        .iter()
        .find(|row| row["key"].as_str() == Some(key))
        .unwrap_or_else(|| panic!("{key} is committed"))
}

#[test]
// @verify=U7.P1.1 conveyor#2483: every growth_bundle row has authored inputs and output shape bound to the procedure.
fn every_growth_bundle_row_has_authored_parameters_bound_to_the_procedure() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let growth = procedure(&procedures, GROWTH_PROCEDURE);
    let serves: Vec<&str> = growth["serves"]
        .as_array()
        .expect("serves")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let last_step = growth["steps"]
        .as_array()
        .expect("steps")
        .last()
        .expect("the growth procedure carries steps");
    let outputs: Vec<&str> = last_step["outputs"]
        .as_array()
        .expect("outputs")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        outputs.as_slice(),
        GROWTH_OUTPUT_SHAPE.as_slice(),
        "the growth procedure's output shape is the snippet pack's document shape"
    );
    let bindings = procedures["stages"]
        .as_array()
        .expect("the procedure seed's stage bindings");

    let mut count = 0;
    for (blueprint, stage) in owned_pairs() {
        assert_eq!(stage, "growth_bundle", "{blueprint}: owned stage");
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        count += 1;
        assert_eq!(
            row["kind"], "knowledge",
            "{id}: growth_bundle is a knowledge row"
        );
        assert!(
            row["action"].is_null(),
            "{id}: a knowledge row names no action"
        );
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
        assert_eq!(
            params.get("procedure").and_then(Value::as_str),
            Some(GROWTH_PROCEDURE),
            "{id}: the row binds {GROWTH_PROCEDURE}"
        );
        let inputs = params
            .get("inputs")
            .and_then(Value::as_object)
            .unwrap_or_else(|| panic!("{id}: params.inputs is not an object"));
        let source_stage = inputs
            .get("source_stage")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("{id}: inputs.source_stage is missing"));
        let expected_source = snap["depends_on"]
            .as_array()
            .and_then(|deps| deps.first())
            .and_then(Value::as_str)
            .unwrap_or("analysis_report");
        assert_eq!(
            source_stage, expected_source,
            "{id} ({blueprint}): the per-type input source follows the legacy dependency"
        );
        for key in GROWTH_INPUT_KEYS {
            let expected = format!("{{{{ run.inputs.phases.{stage}.{key} }}}}");
            assert_eq!(
                inputs.get(key).and_then(Value::as_str),
                Some(expected.as_str()),
                "{id}: inputs.{key} must read the caller's authored value"
            );
        }
        let shape: Vec<&str> = params
            .get("output_shape")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("{id}: output_shape is missing"))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(
            shape.as_slice(),
            GROWTH_OUTPUT_SHAPE.as_slice(),
            "{id}: the row carries the procedure's output shape"
        );
        assert!(
            serves.contains(&id),
            "{id}: {GROWTH_PROCEDURE} serves this row"
        );
        let binding = bindings
            .iter()
            .find(|entry| entry["id"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("{id}: no stage binding in the procedure seed"));
        assert_eq!(
            binding["action"], "documents.compose",
            "{id}: the stage binding calls documents.compose"
        );
        assert!(
            !binding["steps"].as_array().expect("steps").is_empty(),
            "{id}: the stage binding has an executable step"
        );
    }
    assert_eq!(count, 7, "the seven growth_bundle rows");

    // Each type's blueprint carries the growth_bundle phase with its authored params bound to
    // the same procedure (showcase shares the demo_video blueprint).
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    for key in GROWTH_BLUEPRINTS {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .unwrap_or_else(|| panic!("{key}: committed blueprint"));
        let phase = blueprint
            .phases
            .iter()
            .find(|phase| phase.id == "growth_bundle")
            .unwrap_or_else(|| panic!("{key}: growth_bundle phase"));
        assert_eq!(
            phase.action, "documents.compose",
            "{key}: the growth_bundle phase composes the snippet pack"
        );
        let params = phase
            .params
            .as_object()
            .unwrap_or_else(|| panic!("{key}: growth_bundle params is not an object"));
        assert!(
            !params.is_empty(),
            "{key}: the growth_bundle phase must carry its authored params"
        );
        for field in ["title", "body"] {
            let expected = format!("{{{{ run.inputs.phases.growth_bundle.{field} }}}}");
            assert_eq!(
                params.get(field).and_then(Value::as_str),
                Some(expected.as_str()),
                "{key}: growth_bundle.{field} must read the caller's authored value"
            );
        }
        let meta = params
            .get("meta")
            .and_then(Value::as_object)
            .unwrap_or_else(|| panic!("{key}: growth_bundle meta is not an object"));
        let procedure_inputs = meta
            .get("inputs")
            .and_then(Value::as_object)
            .unwrap_or_else(|| panic!("{key}: growth_bundle meta.inputs is not an object"));
        for field in GROWTH_INPUT_KEYS {
            let expected = format!("{{{{ run.inputs.phases.growth_bundle.{field} }}}}");
            assert_eq!(
                procedure_inputs.get(field).and_then(Value::as_str),
                Some(expected.as_str()),
                "{key}: growth_bundle meta.inputs.{field} must read the caller's authored value"
            );
        }
        assert_eq!(
            meta.get("procedure").and_then(Value::as_str),
            Some(GROWTH_PROCEDURE),
            "{key}: the growth_bundle phase binds {GROWTH_PROCEDURE}"
        );
        let shape: Vec<&str> = meta
            .get("output_shape")
            .and_then(Value::as_array)
            .expect("the phase carries the output shape")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(
            shape.as_slice(),
            GROWTH_OUTPUT_SHAPE.as_slice(),
            "{key}: the phase carries the procedure's output shape"
        );
    }
}

#[test]
// @verify=U7.P2.1 conveyor#2483: a completed run registers its deliverable with its manifest reference.
fn a_completed_run_registers_its_deliverable() {
    let manifest = deliver::build(
        Some("Demo delivery".to_owned()),
        Some("source notes".to_owned()),
        "2026-12-15T00:00:00Z".to_owned(),
        vec![entry("artefact-doc", Some("hash-a"))],
    );
    let phase = DeliveryPhase {
        project_id: "project-1".to_owned(),
        name: "Demo video".to_owned(),
        kind: "video".to_owned(),
        description: "the rendered video".to_owned(),
        publishable: true,
        manifest_document_id: Some("manifest-doc".to_owned()),
        manifest: Some(manifest.clone()),
    };
    phase
        .validate()
        .expect("a delivery phase with a manifest and an artefact validates");
    let record = phase
        .register()
        .expect("the delivery phase registers its deliverable");
    assert_eq!(record.project_id, "project-1");
    assert_eq!(record.name, "Demo video");
    assert_eq!(record.kind, "video");
    assert!(record.publishable);
    assert_eq!(
        record.meta.document_id, "manifest-doc",
        "the deliverable carries the manifest document reference"
    );
    assert_eq!(record.meta.schema, deliver::SCHEMA);
    assert_eq!(
        record.meta.source_hash, manifest.source_hash,
        "the deliverable carries the manifest's source hash"
    );
    assert_eq!(record.meta.entry_count, 1);
    assert_eq!(
        record.meta.artefact_document_id, "artefact-doc",
        "the artefact is the manifest's named document"
    );

    // The committed delivery procedure binds the project's deliverable record and the manifest.
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let delivery = procedure(&procedures, "merqi.produce.delivery");
    let steps = delivery["steps"].as_array().expect("delivery steps");
    let first = steps
        .first()
        .expect("the delivery procedure carries a step");
    assert_eq!(
        first["action"], "produce.deliver",
        "the delivery phase runs produce.deliver for the manifest"
    );
    let outputs: Vec<&str> = first["outputs"]
        .as_array()
        .expect("delivery outputs")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for key in ["manifest_document_id", "source_hash", "entries"] {
        assert!(
            outputs.contains(&key),
            "the delivery step names its manifest output `{key}`"
        );
    }
    let binding = delivery["deliverable"]
        .as_object()
        .expect("the delivery procedure binds the deliverable record");
    assert_eq!(
        binding.get("record").and_then(Value::as_str),
        Some("project_deliverable"),
        "the delivery phase binds the project's deliverable record"
    );
    assert_eq!(
        binding.get("manifest_document_id").and_then(Value::as_str),
        Some("{{steps.1.output.manifest_document_id}}"),
        "the deliverable record carries the manifest document id"
    );
    assert_eq!(
        binding.get("manifest_source_hash").and_then(Value::as_str),
        Some("{{steps.1.output.source_hash}}"),
        "the deliverable record carries the manifest source hash"
    );
    assert_eq!(
        binding.get("project_id").and_then(Value::as_str),
        Some("{{run.project_id}}"),
        "the deliverable belongs to the run's project"
    );

    // Every committed deliver phase carries its manifest params and stays out of publishing.
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    let mut deliver_phases = 0;
    for blueprint in &loaded.blueprints {
        for phase in &blueprint.phases {
            if phase.action != "produce.deliver" {
                continue;
            }
            deliver_phases += 1;
            let params = phase.params.as_object().unwrap_or_else(|| {
                panic!(
                    "{}/{}: deliver params is not an object",
                    blueprint.key, phase.id
                )
            });
            assert!(
                !params.is_empty(),
                "{}/{}: the delivery phase binds its manifest params",
                blueprint.key,
                phase.id
            );
            assert!(
                params.contains_key("documents"),
                "{}/{}: the delivery phase binds the documents that become the manifest",
                blueprint.key,
                phase.id
            );
            assert!(
                !phase.action.starts_with("youtube."),
                "{}/{}: the deliverable and the upload stay separate",
                blueprint.key,
                phase.id
            );
        }
    }
    assert!(
        deliver_phases >= 5,
        "the committed blueprints carry the deliver phases (found {deliver_phases})"
    );
}

#[test]
// @verify=U7.P2.2 conveyor#2483: a delivery phase with no artefact is refused by name.
fn a_missing_deliverable_is_refused_by_name() {
    let phase = DeliveryPhase {
        project_id: "project-1".to_owned(),
        name: "Demo video".to_owned(),
        kind: String::new(),
        description: String::new(),
        publishable: false,
        manifest_document_id: None,
        manifest: None,
    };
    let error = phase
        .validate()
        .expect_err("a delivery phase with no artefact is refused");
    let message = error.to_string();
    assert!(
        message.contains("deliverable"),
        "the refusal names the deliverable: {message}"
    );
    assert!(
        message.contains("Demo video"),
        "the refusal names the missing deliverable by name: {message}"
    );
    assert!(
        message.contains("artefact"),
        "the refusal names the missing artefact: {message}"
    );
    assert!(
        phase.register().is_err(),
        "the registration refuses a delivery phase with no artefact"
    );

    // A manifest with no entries names no artefact and is refused the same way.
    let empty = deliver::build(None, None, "2026-12-15T00:00:00Z".to_owned(), Vec::new());
    let no_artefact = DeliveryPhase {
        manifest: Some(empty),
        manifest_document_id: Some("manifest-doc".to_owned()),
        ..phase
    };
    let error = no_artefact
        .validate()
        .expect_err("a manifest with no artefact is refused");
    let message = error.to_string();
    assert!(message.contains("deliverable"), "{message}");
    assert!(message.contains("no document"), "{message}");
}

#[test]
// @verify=U7.P3.1 conveyor#2483: a publishable artefact hands off to youtube.upload and a non-publishable one is never uploaded.
fn a_publishable_artefact_hands_off_to_youtube_upload() {
    let manifest = deliver::build(
        Some("Demo delivery".to_owned()),
        None,
        "2026-12-15T00:00:00Z".to_owned(),
        vec![entry("video-doc", Some("hash-v"))],
    );
    let phase = DeliveryPhase {
        project_id: "project-1".to_owned(),
        name: "Demo video".to_owned(),
        kind: "video".to_owned(),
        description: String::new(),
        publishable: true,
        manifest_document_id: Some("manifest-doc".to_owned()),
        manifest: Some(manifest),
    };
    let record = phase
        .register()
        .expect("the publishable deliverable registers");
    let metadata = PublishPhase {
        title: "Demo video".to_owned(),
        description: Some("a walkthrough".to_owned()),
        privacy: "private".to_owned(),
    };
    let invocation = record
        .publish_handoff(&metadata)
        .expect("a publishable deliverable hands off to upload");
    assert_eq!(invocation.action, PUBLISH_ACTION);
    assert_eq!(invocation.action, "youtube.upload");
    assert_eq!(
        invocation.input.document_id, "video-doc",
        "the upload receives the deliverable's artefact"
    );
    assert_eq!(invocation.input.title, "Demo video");
    assert_eq!(invocation.input.privacy, "private");

    // A non-publishable deliverable is refused by name and never uploaded.
    let private = DeliveryPhase {
        publishable: false,
        ..phase
    };
    let private_record = private
        .register()
        .expect("a non-publishable deliverable still registers");
    let refusal = private_record
        .publish_handoff(&metadata)
        .expect_err("a non-publishable deliverable is never uploaded");
    let message = refusal.to_string();
    assert!(
        message.contains("not publishable"),
        "the refusal names the publishable requirement: {message}"
    );
    assert!(
        message.contains("Demo video"),
        "the refusal names the deliverable: {message}"
    );

    // The committed publish procedure is separate from the delivery procedure and binds
    // youtube.upload for a publishable deliverable only.
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let publish = procedure(&procedures, "merqi.produce.publish");
    assert_ne!(
        publish["key"], "merqi.produce.delivery",
        "the publish phase stays separate from the deliverable phase"
    );
    let step = publish["steps"]
        .as_array()
        .expect("publish steps")
        .first()
        .expect("the publish procedure carries a step");
    assert_eq!(
        step["action"], "youtube.upload",
        "the publish procedure invokes youtube.upload"
    );
    let binding = publish["publishable"]
        .as_object()
        .expect("the publish procedure binds the publishable check");
    assert_eq!(
        binding.get("required").and_then(Value::as_bool),
        Some(true),
        "publishing requires a publishable deliverable"
    );
    assert_eq!(
        binding.get("action").and_then(Value::as_str),
        Some("youtube.upload")
    );
    assert_eq!(
        binding.get("deliverable_action").and_then(Value::as_str),
        Some("produce.deliver")
    );

    // The demo_video publish phase names youtube.upload after demo_film and resolves the
    // composed film document id into the upload input; title, description and privacy stay
    // caller-authored.
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    let demo = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "demo_video")
        .expect("demo_video is committed");
    let position = demo
        .phases
        .iter()
        .position(|phase| phase.id == "publish")
        .expect("demo_video carries a publish phase");
    let film_position = demo
        .phases
        .iter()
        .position(|phase| phase.id == "demo_film")
        .expect("demo_video carries demo_film");
    assert!(
        film_position < position,
        "publish follows demo_film: {:?}",
        demo.phases.iter().map(|p| &p.id).collect::<Vec<_>>()
    );
    let publish_phase = &demo.phases[position];
    assert_eq!(publish_phase.action, "youtube.upload");
    let params = publish_phase
        .params
        .as_object()
        .expect("publish params is an object");
    let film_step = film_position + 1;
    let expected_document = format!("{{{{ steps.{film_step}.output.film_document_id }}}}");
    assert_eq!(
        params.get("document_id").and_then(Value::as_str),
        Some(expected_document.as_str()),
        "publish.document_id must be the composed film output"
    );
    for key in ["title", "description", "privacy"] {
        let expected = format!("{{{{ run.inputs.phases.publish.{key} }}}}");
        assert_eq!(
            params.get(key).and_then(Value::as_str),
            Some(expected.as_str()),
            "publish.{key} must read the caller's authored value"
        );
    }
    let mut inputs: BTreeMap<String, Value> = BTreeMap::new();
    for candidate in &demo.phases {
        let own = format!("run.inputs.phases.{}", candidate.id);
        let serialised = serde_json::to_string(&candidate.params).expect("params serialise");
        let needs_input = candidate
            .params
            .as_object()
            .is_some_and(|fields| fields.is_empty() || serialised.contains(&own));
        if needs_input {
            inputs.insert(candidate.id.clone(), json!({}));
        }
    }
    inputs.insert(
        "publish".to_owned(),
        json!({
            "title": "Demo video",
            "description": "a walkthrough",
            "privacy": "private"
        }),
    );
    let definition = define::build(demo, &inputs).expect("demo_video compiles");
    let node = definition
        .nodes
        .iter()
        .find(|node| node.id == "publish")
        .expect("the compiled definition has the publish node");
    let mut steps = vec![StepOutcome { output: json!({}) }; position];
    steps[film_position] = StepOutcome {
        output: json!({"film_document_id": "film-doc-from-demo-film"}),
    };
    let ctx = TemplateCtx {
        run: json!({"inputs": define::run_inputs(&inputs)}),
        steps,
        card: json!({}),
        board: json!({}),
        process: json!({}),
        loops: json!({}),
        nodes: json!({}),
        position: position + 1,
    };
    let resolved = resolve(
        node.input_template
            .as_ref()
            .expect("the publish node carries its template"),
        &ctx,
    )
    .expect("the publish template resolves");
    assert_eq!(resolved["document_id"], json!("film-doc-from-demo-film"));
    assert_eq!(resolved["title"], json!("Demo video"));
    assert_eq!(resolved["privacy"], json!("private"));

    // A delivery phase never invokes youtube.*: the deliverable and the upload stay separate.
    for blueprint in &loaded.blueprints {
        for candidate in &blueprint.phases {
            if candidate.id == "deliver" || candidate.action == "produce.deliver" {
                assert!(
                    !candidate.action.starts_with("youtube."),
                    "{}/{}: the delivery phase does not upload",
                    blueprint.key,
                    candidate.id
                );
            }
        }
    }
}
