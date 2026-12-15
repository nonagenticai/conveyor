//! M5T U6 (conveyor#2482) — the compile, render and manifest stage rows carry their authored
//! parameters, bind the media executor and record their artefacts.
//!
//! The owned rows are the `coverage-register.json` rows whose owner is issue #2482: the compile,
//! encode-master, stitch, thumbnail, promo-html, assemble and render-manifest stage rows in
//! `seed/content-stages.json`. Each row's `params` carries the legacy StageSpec declaration read
//! from the pinned snapshot (`docs/plans/merqi/M5T/legacy-source.json`) plus its authored
//! parameter templates; the blueprint phases over the same tools carry their action-valid params,
//! and the procedure seed binds every owned row to its executor.
//!
//! @verify=U6.P1.1
//! @verify=U6.P1.2
//! @verify=U6.P2.1
//! @verify=U6.P2.2
//! @verify=U6.P3.1

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::template::{TemplateCtx, resolve};
use conveyor_produce::define;
use conveyor_produce::deliver::{Entry, body_json, build as build_manifest};
use conveyor_produce::manifest::{self, ManifestError, Phase};
use serde_json::{Value, json};

const ISSUE: u64 = 2482;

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

/// The `(blueprint, stage)` pairs the coverage register assigns to #2482.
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
        21,
        "the register assigns #2482 twenty-one stage rows"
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

/// Assert one phase's parameter is the caller-input template for its own authored field.
fn assert_phase_template(
    blueprint: &str,
    phase: &Phase,
    params: &serde_json::Map<String, Value>,
    key: &str,
) {
    let expected = format!("{{{{ run.inputs.phases.{}.{key} }}}}", phase.id);
    assert_eq!(
        params.get(key).and_then(Value::as_str),
        Some(expected.as_str()),
        "{blueprint}/{}: params.{key} must read the caller's authored value",
        phase.id
    );
}

/// Assert the shared legacy StageSpec fields and the stage binding for one owned row.
fn assert_stage_spec_and_binding(
    row: &Value,
    legacy: &Value,
    bindings: &[Value],
    blueprint: &str,
    stage: &str,
) {
    let id = row["id"].as_str().expect("a row id");
    let action = row["action"].as_str().expect("a row action");
    let params = row["params"]
        .as_object()
        .unwrap_or_else(|| panic!("{id}: params is not an object"));
    assert!(
        !params.is_empty(),
        "{id} ({blueprint}/{stage}): params must not be empty"
    );
    let snap = legacy_stage(legacy, blueprint, stage);
    for field in STAGE_SPEC_FIELDS {
        assert_eq!(
            params.get(field),
            snap.get(field),
            "{id} ({blueprint}/{stage}): params.{field} must match the legacy StageSpec"
        );
    }
    let binding = bindings
        .iter()
        .find(|entry| entry["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("{id} ({blueprint}/{stage}): no stage binding"));
    assert_eq!(
        binding["action"].as_str(),
        Some(action),
        "{id}: binding action"
    );
    let steps = binding["steps"].as_array().expect("the binding's steps");
    assert!(!steps.is_empty(), "{id}: no executable step");
    for step in steps {
        assert_eq!(step["action"].as_str(), Some(action), "{id}: step action");
    }
}

#[test]
// @verify=U6.P1.1 conveyor#2482: every compile and render row carries resolution, fps, format, input binding and output name params.
fn every_compile_row_has_authored_parameters() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let bindings = procedures["stages"]
        .as_array()
        .expect("the procedure seed's stage bindings");
    let served = conveyor_actions::registry().names();

    let mut compile_rows = 0;
    let mut bound = 0;
    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        let action = row["action"].as_str().expect("a row action");
        assert!(
            served.contains(&action),
            "{id}: action {action} is not served by the registry"
        );
        assert_stage_spec_and_binding(&row, &legacy, bindings, &blueprint, &stage);
        bound += 1;

        if action == "media.compile_video" || action == "media.render_timeline" {
            compile_rows += 1;
            let params = row["params"].as_object().expect("params object");
            assert_row_template(id, params, &stage, "shots");
            assert_row_template(id, params, &stage, "name");
            assert_row_template(id, params, &stage, "format");
            if action == "media.compile_video" {
                assert_row_template(id, params, &stage, "width");
                assert_row_template(id, params, &stage, "height");
                assert_row_template(id, params, &stage, "cadence");
            } else {
                assert_row_template(id, params, &stage, "plan");
                assert_row_template(id, params, &stage, "fps");
            }
        }
    }
    assert_eq!(compile_rows, 14, "the fourteen media.compile_video rows");
    assert_eq!(bound, 21, "every owned row has one stage binding");
}

#[test]
// @verify=U6.P1.2 conveyor#2482: a compile phase binds media.compile_video or media.render_timeline with its params.
fn a_compile_phase_binds_the_media_executor_with_its_params() {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    assert!(
        loaded.unresolved.is_empty(),
        "every committed phase resolves at this build: {:?}",
        loaded.unresolved
    );

    let mut compile_phases = 0;
    for blueprint in &loaded.blueprints {
        for phase in &blueprint.phases {
            if !matches!(
                phase.action.as_str(),
                "media.compile_video" | "media.render_timeline"
            ) {
                continue;
            }
            compile_phases += 1;
            let params = phase.params.as_object().unwrap_or_else(|| {
                panic!("{}/{}: params is not an object", blueprint.key, phase.id)
            });
            assert!(
                !params.is_empty(),
                "{}/{}: the compile phase carries its params",
                blueprint.key,
                phase.id
            );
            for key in ["shots", "cadence", "width", "height", "name"] {
                assert_phase_template(&blueprint.key, phase, params, key);
            }
        }
    }
    assert_eq!(compile_phases, 10, "the ten committed compile phases");

    for key in [
        "action_reel",
        "audiobook",
        "course",
        "cro_audit",
        "demo_video",
        "generic",
        "lesson",
        "promo",
        "seo_audit",
        "website_review",
    ] {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .unwrap_or_else(|| panic!("{key}: committed blueprint"));
        let compile = blueprint
            .phases
            .iter()
            .find(|phase| {
                matches!(
                    phase.action.as_str(),
                    "media.compile_video" | "media.render_timeline"
                )
            })
            .unwrap_or_else(|| panic!("{key}: a compile phase"));
        let params = compile
            .params
            .as_object()
            .unwrap_or_else(|| panic!("{key}/{}: params object", compile.id));
        assert!(
            !params.is_empty(),
            "{key}/{}: the compile phase carries its params",
            compile.id
        );
    }

    // The demo_video render phase resolves the caller's resolution, cadence, shots and output
    // name into the executor's params.
    let demo = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "demo_video")
        .expect("demo_video is committed");
    let mut inputs: BTreeMap<String, Value> = demo
        .phases
        .iter()
        .filter(|phase| {
            let own = format!("run.inputs.phases.{}", phase.id);
            phase.params.as_object().is_some_and(|params| {
                params.is_empty()
                    || params
                        .values()
                        .any(|value| value.as_str().is_some_and(|text| text.contains(&own)))
            })
        })
        .map(|phase| (phase.id.clone(), json!({})))
        .collect();
    let caller = json!({
        "shots": [
            {"id": "shot-1", "seconds": 1.5, "video_url": "clip.mp4"},
            {"id": "shot-2", "seconds": 2.0, "image_url": "card.png"}
        ],
        "cadence": 30,
        "width": 1920,
        "height": 1080,
        "name": "demo.mp4"
    });
    inputs.insert("render".to_owned(), caller);
    let definition = define::build(demo, &inputs).expect("demo_video compiles");
    let node = definition
        .nodes
        .iter()
        .find(|node| node.id == "render")
        .expect("the render node");
    let ctx = TemplateCtx {
        run: json!({"inputs": define::run_inputs(&inputs)}),
        steps: Vec::new(),
        card: json!({}),
        board: json!({}),
        process: json!({}),
        loops: json!({}),
        nodes: json!({}),
        position: 1,
    };
    let resolved = resolve(
        node.input_template.as_ref().expect("the render template"),
        &ctx,
    )
    .expect("the render template resolves");
    assert_eq!(resolved["cadence"], json!(30));
    assert_eq!(resolved["width"], json!(1920));
    assert_eq!(resolved["height"], json!(1080));
    assert_eq!(resolved["name"], json!("demo.mp4"));
    assert_eq!(resolved["shots"][1]["id"], json!("shot-2"));
}

#[test]
// @verify=U6.P2.1 conveyor#2482: encode-master, course-stitch, audiobook-stitch, promo-html and assemble rows carry their mastering, ordering and container params.
fn master_and_stitch_rows_carry_their_parameters() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let bindings = procedures["stages"]
        .as_array()
        .expect("the procedure seed's stage bindings");

    let mut masters = 0;
    let mut course_stitch = 0;
    let mut audiobook_stitch = 0;
    let mut promo_html = 0;
    let mut assemble = 0;
    let mut thumbnails = 0;
    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        let action = row["action"].as_str().expect("a row action");
        assert_stage_spec_and_binding(&row, &legacy, bindings, &blueprint, &stage);
        let params = row["params"].as_object().expect("params object");

        match (stage.as_str(), action) {
            ("demo_video_encode_master", "media.compile_video") => {
                masters += 1;
                for key in [
                    "mastering",
                    "loudness_lufs",
                    "true_peak_db",
                    "bitrate_mode",
                    "codec",
                ] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            ("course_stitch", "media.compile_video") => {
                course_stitch += 1;
                for key in ["chapter_order", "lesson_order", "transition"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            ("audiobook_stitch", "media.concat_audio") => {
                audiobook_stitch += 1;
                for key in ["clips", "output_format", "gap_ms", "container"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            ("promo_html", "media.render_html") => {
                promo_html += 1;
                for key in ["html", "format", "name", "width", "height"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            ("assemble", "produce.deliver") => {
                assemble += 1;
                for key in ["documents", "ordering", "title", "notes"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            ("course_thumbnail", "media.thumbnail") => {
                thumbnails += 1;
                for key in ["video_url", "count", "format"] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            _ => {}
        }
    }
    assert_eq!(masters, 2, "the two encode-master rows");
    assert_eq!(course_stitch, 1, "the one course-stitch row");
    assert_eq!(audiobook_stitch, 1, "the one audiobook-stitch row");
    assert_eq!(promo_html, 1, "the one promo-html row");
    assert_eq!(assemble, 1, "the one assemble row");
    assert_eq!(thumbnails, 1, "the one course-thumbnail row");
}

#[test]
// @verify=U6.P2.2 conveyor#2482: a compile phase with no input binding is refused by the missing input's name.
fn a_missing_input_is_refused_by_name() {
    let names = conveyor_actions::registry().names();
    let document = json!({
        "key": "compile_probe",
        "title": "A compile phase with no input binding",
        "family": "production",
        "phases": [
            {
                "id": "compile",
                "action": "media.compile_video",
                "params": {
                    "width": "{{ run.inputs.phases.compile.width }}",
                    "height": "{{ run.inputs.phases.compile.height }}",
                    "cadence": "{{ run.inputs.phases.compile.cadence }}",
                    "name": "{{ run.inputs.phases.compile.name }}"
                }
            }
        ],
        "unresolved": []
    })
    .to_string();
    let error = manifest::load(&document, &names).expect_err("a missing input binding is refused");
    match &error {
        ManifestError::MissingInput {
            blueprint,
            phase,
            action,
            input,
        } => {
            assert_eq!(blueprint, "compile_probe");
            assert_eq!(phase, "compile");
            assert_eq!(action, "media.compile_video");
            assert_eq!(input, "shots");
        }
        other => panic!("expected MissingInput, got {other:?}"),
    }
    let message = error.to_string();
    for named in ["compile_probe", "compile", "shots"] {
        assert!(
            message.contains(named),
            "the refusal must name `{named}`: {message}"
        );
    }

    // A timeline render phase is refused by the reserved `plan` input name.
    let timeline = json!({
        "key": "timeline_probe",
        "title": "A timeline phase with no plan",
        "family": "production",
        "phases": [
            {
                "id": "render",
                "action": "media.render_timeline",
                "params": {
                    "settings": {
                        "width": "{{ run.inputs.phases.render.width }}"
                    }
                }
            }
        ],
        "unresolved": []
    })
    .to_string();
    let error = manifest::load(&timeline, &names).expect_err("a missing plan binding is refused");
    match &error {
        ManifestError::MissingInput { input, .. } => assert_eq!(input, "plan"),
        other => panic!("expected MissingInput, got {other:?}"),
    }
    assert!(
        error.to_string().contains("plan"),
        "the refusal names the missing input: {error}"
    );

    // The committed blueprints all carry their compile/render input bindings.
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    assert!(loaded.unresolved.is_empty());
}

#[test]
// @verify=U6.P3.1 conveyor#2482: the manifest records every artefact's id, hash and size once and is idempotent on repeat.
fn the_manifest_records_every_artefact_idempotently() {
    let entries = vec![
        Entry {
            document_id: "doc-render".to_owned(),
            title: "Compiled video".to_owned(),
            kind: "document".to_owned(),
            category: Some("delivery".to_owned()),
            content_type: Some("video/mp4".to_owned()),
            size_bytes: Some(2_048),
            content_hash: Some("ab".repeat(32)),
            status: "active".to_owned(),
        },
        Entry {
            document_id: "doc-report".to_owned(),
            title: "Audit report".to_owned(),
            kind: "document".to_owned(),
            category: Some("evidence".to_owned()),
            content_type: Some("application/pdf".to_owned()),
            size_bytes: Some(8_192),
            content_hash: Some("cd".repeat(32)),
            status: "active".to_owned(),
        },
    ];
    let first = build_manifest(
        Some("Render manifest".to_owned()),
        None,
        "2026-12-15T12:00:00Z".to_owned(),
        entries.clone(),
    );
    let second = build_manifest(
        Some("Render manifest".to_owned()),
        None,
        "2026-12-15T12:00:00Z".to_owned(),
        entries.clone(),
    );
    assert_eq!(first.entries.len(), 2);
    for (manifest_entry, source) in first.entries.iter().zip(&entries) {
        assert_eq!(manifest_entry.document_id, source.document_id);
        assert_eq!(manifest_entry.content_hash, source.content_hash);
        assert_eq!(manifest_entry.size_bytes, source.size_bytes);
    }
    assert_eq!(
        body_json(&first),
        body_json(&second),
        "a repeated manifest run over the same artefacts is idempotent"
    );
    assert_eq!(first.source_hash, second.source_hash);
    // The source hash is the stable idempotency identity independent of the timestamp/title.
    let later = build_manifest(
        Some("Render manifest (repeat)".to_owned()),
        None,
        "2030-01-01T00:00:00Z".to_owned(),
        entries,
    );
    assert_eq!(first.source_hash, later.source_hash);

    // Every render_manifest row carries the record fields and idempotency declaration; every
    // family's procedure step names produce.deliver and records the manifest's outputs.
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let record_fields = json!(["document_id", "content_hash", "size_bytes"]);
    let mut manifests = 0;
    for row in rows {
        if row["stage"].as_str() != Some("render_manifest") {
            continue;
        }
        manifests += 1;
        let id = row["id"].as_str().expect("row id");
        let params = row["params"].as_object().expect("params object");
        assert_eq!(
            params.get("record_fields"),
            Some(&record_fields),
            "{id}: records each artefact's document id, content hash and size"
        );
        assert_eq!(
            params.get("idempotent"),
            Some(&json!(true)),
            "{id}: the manifest run is idempotent"
        );
        assert_row_template(id, params, "render_manifest", "idempotency_key");
    }
    assert_eq!(manifests, 3, "three families carry a render_manifest row");

    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let bindings = procedures["stages"]
        .as_array()
        .expect("stage bindings")
        .iter()
        .filter(|entry| entry["stage"].as_str() == Some("render_manifest"))
        .collect::<Vec<_>>();
    assert_eq!(bindings.len(), 3, "three render_manifest stage bindings");
    for binding in bindings {
        let id = binding["id"].as_str().expect("binding id");
        assert_eq!(binding["action"], json!("produce.deliver"), "{id}");
        let step = &binding["steps"][0];
        assert_eq!(step["action"], json!("produce.deliver"), "{id}");
        let outputs = step["outputs"].as_array().expect("outputs");
        for output in ["manifest_document_id", "source_hash", "entries"] {
            assert!(
                outputs.iter().any(|value| value.as_str() == Some(output)),
                "{id}: output {output} is declared"
            );
        }
        let criteria = step["acceptance_criteria"].to_string();
        for expected in ["document id", "content hash", "size", "idempotent"] {
            assert!(
                criteria.contains(expected),
                "{id}: acceptance names {expected}: {criteria}"
            );
        }
    }

    // The final-critique gate's delivery step reads the manifest record.
    let gate = procedures["procedures"]
        .as_array()
        .expect("procedures")
        .iter()
        .find(|procedure| procedure["key"] == json!("merqi.produce.final_critique_gate"))
        .expect("the final-critique gate procedure");
    let deliver = gate["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .find(|step| step["action"] == json!("produce.deliver"))
        .expect("the gate's delivery step");
    let criteria = deliver["acceptance_criteria"].to_string();
    for expected in ["manifest", "document id", "content hash", "size"] {
        assert!(
            criteria.contains(expected),
            "the final-critique gate reads the manifest ({expected}): {criteria}"
        );
    }
    assert!(
        deliver["outputs"]
            .as_array()
            .expect("outputs")
            .iter()
            .any(|value| value.as_str() == Some("entries")),
        "the gate's delivery step declares the manifest entries"
    );
}
