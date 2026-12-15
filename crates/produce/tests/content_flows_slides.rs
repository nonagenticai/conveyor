//! M5T U3 (conveyor#2479) — the slide and motion stage rows carry their authored parameters
//! and bind the delivered render tools.
//!
//! The owned rows are the `coverage-register.json` rows whose owner is issue #2479: the six
//! `*_slides` rows, the two `motion_graphics_gen` rows and the one `website_review_slide_plan`
//! row in `seed/content-stages.json`. Each row's `params` carries the legacy StageSpec
//! declaration read from the pinned snapshot (`docs/plans/merqi/M5T/legacy-source.json`) plus
//! its authored parameter templates; the blueprint phases over the same tools carry their
//! params too.
//!
//! @verify=U3.P1.1
//! @verify=U3.P1.2
//! @verify=U3.P2.1
//! @verify=U3.P2.2

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::template::{TemplateCtx, resolve};
use conveyor_produce::define;
use conveyor_produce::manifest::{self, ManifestError, Phase};
use serde_json::{Value, json};

const ISSUE: u64 = 2479;

/// The legacy StageSpec declaration fields the snapshot pins and every owned row carries.
const STAGE_SPEC_FIELDS: [&str; 6] = [
    "handler",
    "provider_slots",
    "depends_on",
    "parallel_group",
    "pause_after",
    "timeout_seconds",
];

/// The deck parameters every slide row carries for `decks.render`.
const SLIDE_ROW_KEYS: [&str; 5] = [
    "theme",
    "aspect",
    "presenter_notes",
    "captions_policy",
    "source",
];

/// The full template set a slide phase carries.
const SLIDE_PHASE_KEYS: [&str; 12] = [
    "deck",
    "format",
    "base",
    "theme",
    "aspect",
    "presenter_notes",
    "captions_policy",
    "source",
    "title_card",
    "ken_burns",
    "slide_durations_ms",
    "title_card_duration_ms",
];

/// The motion row template keys: timing, the motion HTML, the render binding and title cards.
const MOTION_ROW_KEYS: [&str; 11] = [
    "part_id",
    "motion_html",
    "duration_ms",
    "fps",
    "width",
    "height",
    "allow_network",
    "title_card",
    "ken_burns",
    "slide_durations_ms",
    "title_card_duration_ms",
];

/// The slide-plan row template keys.
const PLAN_KEYS: [&str; 9] = [
    "document_id",
    "url",
    "rubric",
    "slide_count",
    "theme",
    "aspect",
    "title_card",
    "ken_burns",
    "source",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let raw =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

/// The `(blueprint, stage)` pairs the coverage register assigns to #2479.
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
    assert_eq!(pairs.len(), 9, "the register assigns #2479 nine stage rows");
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

/// The template context a run hands a node at execution time.
fn template_ctx(inputs: &BTreeMap<String, Value>) -> TemplateCtx {
    TemplateCtx {
        run: json!({"inputs": define::run_inputs(inputs)}),
        steps: Vec::new(),
        card: json!({}),
        board: json!({}),
        process: json!({}),
        loops: json!({}),
        nodes: json!({}),
        position: 1,
    }
}

#[test]
// @verify=U3.P1.1 conveyor#2479: every slide row has theme, aspect, presenter notes, captions policy and source params.
fn every_slide_row_has_authored_parameters() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let bindings = procedures["stages"]
        .as_array()
        .expect("the procedure seed's stage bindings");
    let served = conveyor_actions::registry().names();

    let mut slides = 0;
    let mut motion = 0;
    let mut plans = 0;
    let mut bound = 0;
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

        let binding = bindings
            .iter()
            .find(|entry| entry["id"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("{id} ({blueprint}/{stage}): no stage binding"));
        assert_eq!(
            binding["action"].as_str(),
            Some(action),
            "{id}: the stage binding calls the row's action"
        );
        let steps = binding["steps"].as_array().expect("the binding's steps");
        assert!(!steps.is_empty(), "{id}: no executable step");
        for step in steps {
            assert_eq!(
                step["action"].as_str(),
                Some(action),
                "{id}: every step calls the row's action"
            );
        }
        bound += 1;

        match stage.as_str() {
            "cro_audit_slides"
            | "lesson_slides"
            | "promo_slides"
            | "seo_audit_slides"
            | "showcase_slides"
            | "website_review_slides" => {
                slides += 1;
                assert_eq!(
                    row["action"],
                    json!("decks.render"),
                    "{id}: slides bind decks.render"
                );
                for key in SLIDE_ROW_KEYS {
                    assert_row_template(id, params, &stage, key);
                }
                for key in [
                    "deck",
                    "format",
                    "base",
                    "title_card",
                    "ken_burns",
                    "slide_durations_ms",
                    "title_card_duration_ms",
                ] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            "motion_graphics_gen" => {
                motion += 1;
                assert_eq!(
                    row["action"],
                    json!("media.record_browser"),
                    "{id}: motion graphics bind the browser renderer"
                );
                for key in MOTION_ROW_KEYS {
                    assert_row_template(id, params, &stage, key);
                }
                let html = format!("{{{{ run.inputs.phases.{stage}.motion_html }}}}");
                assert_eq!(
                    params.get("html").and_then(Value::as_str),
                    Some(html.as_str()),
                    "{id}: params.html binds the authored motion HTML"
                );
                assert_eq!(
                    params.get("renderer"),
                    Some(&json!("media.record_browser")),
                    "{id}: the row carries its render binding"
                );
            }
            "website_review_slide_plan" => {
                plans += 1;
                assert_eq!(
                    row["action"],
                    json!("analyse.assess"),
                    "{id}: the slide plan binds the assessment action"
                );
                for key in PLAN_KEYS {
                    assert_row_template(id, params, &stage, key);
                }
            }
            other => panic!("unexpected owned stage {other:?}"),
        }
    }
    assert_eq!(slides, 6, "the six slide rows");
    assert_eq!(motion, 2, "the two motion_graphics_gen rows");
    assert_eq!(plans, 1, "the one website_review_slide_plan row");
    assert_eq!(bound, 9, "every owned row has one stage binding");
}

#[test]
// @verify=U3.P1.2 conveyor#2479: a slide phase binds decks.render and carries its params.
fn a_slide_phase_binds_decks_render_with_its_params() {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    assert!(
        loaded.unresolved.is_empty(),
        "every committed phase resolves at this build: {:?}",
        loaded.unresolved
    );

    let mut render_phases = 0;
    for blueprint in &loaded.blueprints {
        for phase in &blueprint.phases {
            if phase.action != "decks.render" {
                continue;
            }
            render_phases += 1;
            let params = phase_params(&blueprint.key, phase);
            // Every slide phase carries the action's own input bindings.
            for key in ["deck", "format", "base"] {
                let expected = format!("{{{{ run.inputs.phases.{}.{key} }}}}", phase.id);
                assert_eq!(
                    params.get(key).and_then(Value::as_str),
                    Some(expected.as_str()),
                    "{}/{}: params.{key} must read the caller's authored value",
                    blueprint.key,
                    phase.id
                );
            }
        }
    }
    assert_eq!(render_phases, 6, "the six slide phases bind decks.render");

    for key in [
        "cro_audit",
        "demo_video",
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
        let slides = blueprint
            .phases
            .iter()
            .find(|phase| phase.id == "slides")
            .unwrap_or_else(|| panic!("{key}: a slides phase"));
        assert_eq!(
            slides.action, "decks.render",
            "{key}: slides bind decks.render"
        );
        let params = phase_params(key, slides);
        for action_key in ["deck", "format", "base"] {
            let expected = format!("{{{{ run.inputs.phases.slides.{action_key} }}}}");
            assert_eq!(
                params.get(action_key).and_then(Value::as_str),
                Some(expected.as_str()),
                "{key}: slides.{action_key} must read the caller's authored value"
            );
        }
        // The video-family slide phases carry the deck's authored parameters too.
        if matches!(key, "demo_video" | "lesson" | "promo") {
            for authored_key in SLIDE_PHASE_KEYS {
                let expected = format!("{{{{ run.inputs.phases.slides.{authored_key} }}}}");
                assert_eq!(
                    params.get(authored_key).and_then(Value::as_str),
                    Some(expected.as_str()),
                    "{key}: slides.{authored_key} must read the caller's authored value"
                );
            }
        }
    }

    // Resolve the lesson slides template against a caller input: the deck, theme, aspect,
    // notes, captions, source and title-card/timing values reach the phase params.
    let lesson = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "lesson")
        .expect("lesson is committed");
    let mut inputs: BTreeMap<String, Value> = lesson
        .phases
        .iter()
        .map(|phase| (phase.id.clone(), json!({})))
        .collect();
    let caller = json!({
        "deck": {
            "title": "Lesson one",
            "slides": [{"layout": "title", "title": "Opening", "subtitle": null}]
        },
        "format": "pptx",
        "base": ".",
        "theme": "editorial",
        "aspect": "16:9",
        "presenter_notes": true,
        "captions_policy": "burned_in",
        "source": "script",
        "title_card": true,
        "ken_burns": {"from": {"scale": 1.0}, "to": {"scale": 1.1}},
        "slide_durations_ms": [3200, 4100],
        "title_card_duration_ms": 1800
    });
    inputs.insert("slides".to_owned(), caller);
    let definition = define::build(lesson, &inputs).expect("the lesson blueprint compiles");
    let node = definition
        .nodes
        .iter()
        .find(|node| node.id == "slides")
        .expect("the slides node");
    let resolved = resolve(
        node.input_template.as_ref().expect("the slides template"),
        &template_ctx(&inputs),
    )
    .expect("the slides template resolves");
    assert_eq!(resolved["theme"], json!("editorial"));
    assert_eq!(resolved["aspect"], json!("16:9"));
    assert_eq!(resolved["presenter_notes"], json!(true));
    assert_eq!(resolved["captions_policy"], json!("burned_in"));
    assert_eq!(resolved["source"], json!("script"));
    assert_eq!(resolved["title_card"], json!(true));
    assert_eq!(resolved["ken_burns"]["to"]["scale"], json!(1.1));
    assert_eq!(resolved["slide_durations_ms"], json!([3200, 4100]));
    assert_eq!(resolved["title_card_duration_ms"], json!(1800));
    assert_eq!(resolved["deck"]["title"], json!("Lesson one"));
}

#[test]
// @verify=U3.P2.1 conveyor#2479: motion and title-card parameters are authored and reach the phase.
fn motion_and_title_card_parameters_reach_the_phase() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));

    let mut motion_rows = 0;
    for (blueprint, stage) in owned_pairs() {
        if stage != "motion_graphics_gen" {
            continue;
        }
        motion_rows += 1;
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        assert_eq!(
            row["action"],
            json!("media.record_browser"),
            "{id}: motion graphics bind the browser renderer"
        );
        let params = row["params"].as_object().expect("params object");
        let snap = legacy_stage(&legacy, &blueprint, &stage);
        for field in STAGE_SPEC_FIELDS {
            assert_eq!(
                params.get(field),
                snap.get(field),
                "{id} ({blueprint}/{stage}): params.{field} must match the legacy StageSpec"
            );
        }
        for key in MOTION_ROW_KEYS {
            assert_row_template(id, params, &stage, key);
        }
        let html = format!("{{{{ run.inputs.phases.{stage}.motion_html }}}}");
        assert_eq!(
            params.get("html").and_then(Value::as_str),
            Some(html.as_str()),
            "{id}: params.html binds the authored motion HTML"
        );
        assert_eq!(
            params.get("renderer"),
            Some(&json!("media.record_browser")),
            "{id}: the row carries its render binding"
        );
    }
    assert_eq!(motion_rows, 2, "the two motion_graphics_gen rows");

    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");

    let generic = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "generic")
        .expect("generic is committed");
    let motion = generic
        .phases
        .iter()
        .find(|phase| phase.id == "motion_graphics")
        .expect("generic carries motion_graphics");
    assert_eq!(motion.action, "media.record_browser");
    let params = phase_params("generic", motion);
    for key in [
        "url",
        "session",
        "duration_ms",
        "fps",
        "width",
        "height",
        "part_id",
        "motion_html",
        "title_card",
        "ken_burns",
        "slide_durations_ms",
        "title_card_duration_ms",
    ] {
        let expected = format!("{{{{ run.inputs.phases.motion_graphics.{key} }}}}");
        assert_eq!(
            params.get(key).and_then(Value::as_str),
            Some(expected.as_str()),
            "generic/motion_graphics: params.{key} must read the caller's authored value"
        );
    }
    assert_eq!(
        params.get("html").and_then(Value::as_str),
        Some("{{ run.inputs.phases.motion_graphics.motion_html }}"),
        "generic/motion_graphics: params.html binds the authored motion HTML"
    );
    assert_eq!(
        params.get("allow_network"),
        Some(&json!(true)),
        "generic/motion_graphics keeps the capture egress flag"
    );
    assert_eq!(
        params.get("renderer"),
        Some(&json!("media.record_browser")),
        "generic/motion_graphics carries its render binding"
    );

    let lesson = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "lesson")
        .expect("lesson is committed");
    let animate = lesson
        .phases
        .iter()
        .find(|phase| phase.id == "animate")
        .expect("lesson carries animate");
    assert_eq!(animate.action, "decks.animate");
    let animate_params = phase_params("lesson", animate);
    for key in [
        "deck",
        "base",
        "motion",
        "slide_durations_ms",
        "assemble",
        "output_name",
        "narration",
        "title_card",
        "ken_burns",
        "title_card_duration_ms",
    ] {
        let expected = format!("{{{{ run.inputs.phases.animate.{key} }}}}");
        assert_eq!(
            animate_params.get(key).and_then(Value::as_str),
            Some(expected.as_str()),
            "lesson/animate: params.{key} must read the caller's authored value"
        );
    }

    // The video-family slide phases carry the title-card/Ken Burns/timing params too.
    for key in ["demo_video", "lesson", "promo"] {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .unwrap_or_else(|| panic!("{key}: committed blueprint"));
        let slides = blueprint
            .phases
            .iter()
            .find(|phase| phase.id == "slides")
            .unwrap_or_else(|| panic!("{key}: a slides phase"));
        let params = phase_params(key, slides);
        for field in [
            "title_card",
            "ken_burns",
            "slide_durations_ms",
            "title_card_duration_ms",
        ] {
            let expected = format!("{{{{ run.inputs.phases.slides.{field} }}}}");
            assert_eq!(
                params.get(field).and_then(Value::as_str),
                Some(expected.as_str()),
                "{key}/slides: params.{field} must read the caller's authored value"
            );
        }
    }

    // The generic motion template resolves the timing, motion HTML and title-card values into
    // the phase params.
    let mut inputs: BTreeMap<String, Value> = generic
        .phases
        .iter()
        .map(|phase| (phase.id.clone(), json!({})))
        .collect();
    let caller = json!({
        "url": "https://example.test/motion",
        "session": {"cookies": [{"name": "sid", "value": "SEALED-BY-THE-ACTION"}]},
        "duration_ms": 5200,
        "fps": 30,
        "width": 1920,
        "height": 1080,
        "part_id": "motion-1",
        "motion_html": "<html><body>motion</body></html>",
        "title_card": true,
        "ken_burns": {"from": {"scale": 1.0}, "to": {"scale": 1.08}},
        "slide_durations_ms": [3200, 4100],
        "title_card_duration_ms": 1800
    });
    inputs.insert("motion_graphics".to_owned(), caller);
    let definition = define::build(generic, &inputs).expect("the generic blueprint compiles");
    let node = definition
        .nodes
        .iter()
        .find(|node| node.id == "motion_graphics")
        .expect("the motion node");
    let resolved = resolve(
        node.input_template.as_ref().expect("the motion template"),
        &template_ctx(&inputs),
    )
    .expect("the motion template resolves");
    assert_eq!(
        resolved["motion_html"],
        json!("<html><body>motion</body></html>")
    );
    assert_eq!(resolved["html"], json!("<html><body>motion</body></html>"));
    assert_eq!(resolved["duration_ms"], json!(5200));
    assert_eq!(resolved["fps"], json!(30));
    assert_eq!(resolved["title_card"], json!(true));
    assert_eq!(resolved["ken_burns"]["to"]["scale"], json!(1.08));
    assert_eq!(resolved["slide_durations_ms"], json!([3200, 4100]));
    assert_eq!(resolved["title_card_duration_ms"], json!(1800));
    assert_eq!(resolved["renderer"], json!("media.record_browser"));
}

#[test]
// @verify=U3.P2.2 conveyor#2479: a missing renderer is refused by name, never a silent skip.
fn a_missing_motion_renderer_is_refused_by_name() {
    let names = conveyor_actions::registry().names();
    let missing = "media.motion_renderer_missing";
    assert!(!names.contains(&missing));

    let document = json!({
        "key": "motion_probe",
        "title": "A motion phase with no renderer",
        "family": "production",
        "phases": [
            {
                "id": "motion_graphics",
                "action": missing,
                "params": {
                    "motion_html": "{{ run.inputs.phases.motion_graphics.motion_html }}"
                }
            }
        ],
        "unresolved": []
    })
    .to_string();
    let error = manifest::load(&document, &names).expect_err("a missing renderer is refused");
    match &error {
        ManifestError::UnknownAction {
            blueprint,
            phase,
            action,
        } => {
            assert_eq!(blueprint, "motion_probe");
            assert_eq!(phase, "motion_graphics");
            assert_eq!(action, missing);
        }
        other => panic!("expected UnknownAction, got {other:?}"),
    }
    let message = error.to_string();
    for named in ["motion_probe", "motion_graphics", missing] {
        assert!(
            message.contains(named),
            "the refusal must name `{named}`: {message}"
        );
    }

    // A declared unresolved motion phase is reported, not silently dropped.
    let document = json!({
        "key": "motion_probe",
        "title": "A motion phase with no renderer",
        "family": "production",
        "phases": [
            {
                "id": "motion_graphics",
                "action": missing,
                "params": {
                    "motion_html": "{{ run.inputs.phases.motion_graphics.motion_html }}"
                }
            }
        ],
        "unresolved": ["motion_graphics"]
    })
    .to_string();
    let loaded = manifest::load(&document, &names).expect("a declared unresolved phase loads");
    assert_eq!(loaded.blueprint.phases.len(), 1);
    assert_eq!(loaded.unresolved.len(), 1);
    assert_eq!(loaded.unresolved[0].blueprint, "motion_probe");
    assert_eq!(loaded.unresolved[0].phase, "motion_graphics");
    assert_eq!(loaded.unresolved[0].action, missing);
}
