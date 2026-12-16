//! M5T U4 (conveyor#2480) — the narration, audio and music stage rows carry their authored
//! parameters and bind the speech and music tools, with the loudness contract as a gate.
//!
//! The owned rows are the `coverage-register.json` rows whose owner is issue #2480: the ten
//! narration rows (`narrate`, `demo_video_narrate`, `lesson_narrate`, `promo_narrate`,
//! `seo_audit_narrate`, `cro_audit_narrate`, `audiobook_direct`, `audiobook_narrate`), the
//! `audiobook_cast` knowledge row and the `music_select` row in `seed/content-stages.json`.
//! Each row's `params` carries the legacy StageSpec declaration read from the pinned snapshot
//! (`docs/plans/merqi/M5T/legacy-source.json`) plus its authored parameter templates, and every
//! narration blueprint phase carries only the fields `produce.speech` accepts.
//!
//! @verify=U4.P1.1
//! @verify=U4.P1.2
//! @verify=U4.P2.1
//! @verify=U4.P3.1

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::process::ActionFacts;
use conveyor_produce::define;
use conveyor_produce::manifest::{self, Blueprint, Family, Phase};
use conveyor_workflow::definition::{NodeKindTag, PublishFacts, validate_publish};
use serde_json::{Value, json};

const ISSUE: u64 = 2480;

/// The legacy StageSpec declaration fields the snapshot pins and every owned row carries.
const STAGE_SPEC_FIELDS: [&str; 6] = [
    "handler",
    "provider_slots",
    "depends_on",
    "parallel_group",
    "pause_after",
    "timeout_seconds",
];

/// Every narration row's action-input binding keys, in `produce.speech`'s own spelling.
const NARRATION_KEYS: [&str; 5] = ["text", "voice", "speed", "voice_acting", "lexicon"];

/// The script binding keys every narration row carries for its blueprint/procedure template.
const SCRIPT_BINDINGS: [&str; 2] = ["text", "script"];

/// The audio-book rows' required casting, chapter-mode and two-voice parameters.
const AUDIOBOOK_KEYS: [&str; 3] = ["cast", "chapter_mode", "two_voice"];

/// The loudness contract the mixed narration must meet.
const LOUDNESS_CRITERION: &str = "the rendered mix meets the loudness contract: integrated loudness -14 LUFS +/- 0.5 and true peak at most -1 dBTP";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let raw =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

/// The `(blueprint, stage)` pairs the coverage register assigns to #2480.
fn owned_pairs() -> Vec<(String, String)> {
    let register = read_json(&repo_root().join("docs/plans/merqi/M5T/coverage-register.json"));
    let rows = register["rows"].as_array().expect("the register rows");
    let mut pairs = Vec::new();
    for row in rows {
        if row["owner"]["issue"].as_u64() != Some(ISSUE) {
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
        12,
        "the register assigns #2480 twelve stage rows"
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

fn assert_legacy_spec(
    row_id: &str,
    blueprint: &str,
    stage: &str,
    params: &serde_json::Map<String, Value>,
) {
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));
    let snap = legacy_stage(&legacy, blueprint, stage);
    for field in STAGE_SPEC_FIELDS {
        assert_eq!(
            params.get(field),
            snap.get(field),
            "{row_id} ({blueprint}/{stage}): params.{field} must match the legacy StageSpec"
        );
    }
}

fn loaded_blueprints() -> manifest::Manifest {
    manifest::load_all(&conveyor_actions::registry().names())
        .expect("the committed blueprints load against the live registry")
}

fn per_type_options(blueprint: &str, stage: &str) -> &'static [&'static str] {
    match (blueprint, stage) {
        ("action_reel", "narrate") => &["music_track_id", "target_duration_ms"],
        ("audiobook", "audiobook_direct" | "audiobook_narrate") => {
            &["direction", "acting_granularity", "pause_for_review"]
        }
        ("cro_audit", "cro_audit_narrate") => &["rubric", "duration_ms"],
        ("demo_video", "demo_video_narrate") => &["dialogue", "personas"],
        ("generic", "narrate") => &["angle", "source_refs"],
        ("lesson", "lesson_narrate") => &["audience", "course_id"],
        ("promo", "promo_narrate") => &["cta", "link"],
        ("seo_audit", "seo_audit_narrate") => &["rubric", "duration_ms"],
        ("showcase", "demo_video_narrate") => &["dialogue", "personas"],
        other => panic!("no per-type option set for {other:?}"),
    }
}

fn registry_facts() -> Vec<ActionFacts> {
    conveyor_actions::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect()
}

fn seed_procedures() -> Vec<String> {
    let document = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    document["procedures"]
        .as_array()
        .expect("the procedures array")
        .iter()
        .filter_map(|row| row["key"].as_str().map(str::to_owned))
        .collect()
}

#[test]
// @verify=U4.P1.1 conveyor#2480: every narration row has voice, speed and script bindings plus per-type options.
fn every_narration_row_has_authored_parameters() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let bindings = procedures["stages"]
        .as_array()
        .expect("the procedure seed's stage bindings");

    let mut narration = 0;
    for (blueprint, stage) in owned_pairs() {
        let row = stage_row(rows, &blueprint, &stage);
        if row["action"] != json!("produce.speech") {
            continue;
        }
        narration += 1;
        let id = row["id"].as_str().expect("a row id");
        let params = row["params"]
            .as_object()
            .unwrap_or_else(|| panic!("{id}: params is not an object"));
        assert!(!params.is_empty(), "{id}: params must not be empty");
        assert_legacy_spec(id, &blueprint, &stage, params);
        for key in NARRATION_KEYS {
            assert_row_template(id, params, &stage, key);
        }
        for key in SCRIPT_BINDINGS {
            assert_row_template(id, params, &stage, key);
        }
        for &key in per_type_options(&blueprint, &stage) {
            assert_row_template(id, params, &stage, key);
        }

        // The executable stage binding carries the speech step with the authored voice keys.
        let binding = bindings
            .iter()
            .find(|entry| entry["id"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("{id}: no stage binding"));
        assert_eq!(binding["action"], json!("produce.speech"));
        let step = &binding["steps"][0];
        assert_eq!(step["action"], json!("produce.speech"));
        let template = step["input_template"]
            .as_object()
            .expect("the step template");
        for key in NARRATION_KEYS {
            assert!(
                template.get(key).is_some_and(|value| value
                    .as_str()
                    .is_some_and(|text| text.contains(&format!("run.inputs.{key}")))),
                "{id}: the procedure step template must read run.inputs.{key}"
            );
        }
    }
    assert_eq!(narration, 10, "the ten narration rows");

    // Every committed narration blueprint phase carries the accepted speech params only.
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    let speech_schema = conveyor_actions::registry()
        .get("produce.speech")
        .expect("produce.speech is registered")
        .input_schema();
    let allowed: BTreeSet<&str> = speech_schema["properties"]
        .as_object()
        .expect("produce.speech properties")
        .keys()
        .map(String::as_str)
        .collect();

    let expected_phases: BTreeSet<(&str, &str)> = BTreeSet::from([
        ("action_reel", "narrate"),
        ("audiobook", "narration"),
        ("cro_audit", "narrate"),
        ("demo_video", "narration"),
        ("generic", "narration"),
        ("lesson", "narration"),
        ("promo", "promo_narrate"),
        ("seo_audit", "narrate"),
    ]);
    let mut seen = BTreeSet::new();
    for blueprint in &loaded.blueprints {
        for phase in &blueprint.phases {
            if phase.action != "produce.speech"
                || !expected_phases.contains(&(blueprint.key.as_str(), phase.id.as_str()))
            {
                continue;
            }
            seen.insert((blueprint.key.as_str(), phase.id.as_str()));
            let params = phase.params.as_object().unwrap_or_else(|| {
                panic!("{}/{}: params is not an object", blueprint.key, phase.id)
            });
            assert!(
                !params.is_empty(),
                "{}/{}: narration params must not be empty",
                blueprint.key,
                phase.id
            );
            for key in params.keys() {
                assert!(
                    allowed.contains(key.as_str()),
                    "{}/{}: parameter {key} is not a produce.speech input field",
                    blueprint.key,
                    phase.id
                );
            }
            for key in NARRATION_KEYS {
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
    assert_eq!(
        seen, expected_phases,
        "the eight narration blueprint phases carry params"
    );
}

#[test]
// @verify=U4.P1.2 conveyor#2480: the narrative procedure binds produce.script then produce.speech with the authored voice params, and the blueprint validates.
fn the_narrative_procedure_binds_the_script_phase() {
    let procedures_doc = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let published = procedures_doc["procedures"].as_array().expect("procedures");
    let narrative = published
        .iter()
        .find(|row| row["key"] == "merqi.process.narrative")
        .expect("merqi.process.narrative is committed");
    let steps = narrative["steps"].as_array().expect("narrative steps");
    let actions: Vec<&str> = steps
        .iter()
        .map(|step| step["action"].as_str().expect("a step action"))
        .collect();
    assert_eq!(
        actions,
        vec!["produce.script", "produce.speech"],
        "the narrative procedure binds produce.script then produce.speech"
    );
    let speech = &steps[1];
    let template = speech["input_template"]
        .as_object()
        .expect("the speech input template");
    assert_eq!(
        template.get("text").and_then(Value::as_str),
        Some("{{steps.1.output.storyline}}")
    );
    for key in ["voice", "speed", "voice_acting", "lexicon"] {
        assert!(
            template
                .get(key)
                .and_then(Value::as_str)
                .is_some_and(|text| text.contains(&format!("run.inputs.{key}"))),
            "the speech step template must carry the authored {key} parameter"
        );
    }

    // A blueprint phase named `script` bound to the procedure compiles to a procedure node and
    // the publish validator accepts it against the seeded procedure keys.
    let script = Phase {
        id: "script".to_owned(),
        action: "produce.script".to_owned(),
        params: json!({
            "brief": "{{ run.inputs.phases.script.brief }}",
            "target_duration_ms": "{{ run.inputs.phases.script.target_duration_ms }}",
        }),
        when: None,
        procedure_key: Some("merqi.process.narrative".to_owned()),
    };
    let blueprint = Blueprint {
        key: "narrative_probe".to_owned(),
        title: "A narrative procedure probe".to_owned(),
        family: Family::Production,
        phases: vec![script],
    };
    let mut inputs: BTreeMap<String, Value> = BTreeMap::new();
    inputs.insert(
        "script".to_owned(),
        json!({"brief": "a narration brief for the run", "target_duration_ms": 3000}),
    );
    let definition = define::build(&blueprint, &inputs).expect("the narrative blueprint compiles");
    let node = &definition.nodes[0];
    assert_eq!(node.id, "script");
    assert_eq!(node.kind, NodeKindTag::Procedure);
    assert_eq!(
        node.procedure_key.as_deref(),
        Some("merqi.process.narrative")
    );
    assert!(node.action.is_none());

    let facts = registry_facts();
    let procedures = seed_procedures();
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &facts,
            procedures: &procedures,
            gates: &[],
        },
    )
    .expect("the narrative procedure is published and the blueprint validates");
}

#[test]
// @verify=U4.P2.1 conveyor#2480: the audiobook rows carry the cast, chapter mode and two-voice binding.
fn the_audiobook_rows_carry_their_cast_and_chapter_parameters() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let bindings = procedures["stages"]
        .as_array()
        .expect("the procedure seed's stage bindings");

    let mut cast = 0;
    let mut direct = 0;
    let mut narrate = 0;
    for (blueprint, stage) in owned_pairs() {
        if blueprint != "audiobook"
            || !matches!(
                stage.as_str(),
                "audiobook_cast" | "audiobook_direct" | "audiobook_narrate"
            )
        {
            continue;
        }
        let row = stage_row(rows, &blueprint, &stage);
        let id = row["id"].as_str().expect("a row id");
        let params = row["params"]
            .as_object()
            .unwrap_or_else(|| panic!("{id}: params is not an object"));
        assert_legacy_spec(id, &blueprint, &stage, params);
        for key in AUDIOBOOK_KEYS {
            assert_row_template(id, params, &stage, key);
        }
        match stage.as_str() {
            "audiobook_cast" => {
                cast += 1;
                assert_eq!(row["kind"], json!("knowledge"));
                assert!(row["action"].is_null());
                for key in [
                    "voice",
                    "voice_acting",
                    "acting_granularity",
                    "pronunciations",
                    "lexicon",
                ] {
                    assert_row_template(id, params, &stage, key);
                }
            }
            "audiobook_direct" => {
                direct += 1;
                assert_eq!(row["action"], json!("produce.speech"));
                for key in NARRATION_KEYS {
                    assert_row_template(id, params, &stage, key);
                }
            }
            "audiobook_narrate" => {
                narrate += 1;
                assert_eq!(row["action"], json!("produce.speech"));
                for key in NARRATION_KEYS {
                    assert_row_template(id, params, &stage, key);
                }
            }
            _ => unreachable!(),
        }
        if row["action"] == json!("produce.speech") {
            let binding = bindings
                .iter()
                .find(|entry| entry["id"].as_str() == Some(id))
                .unwrap_or_else(|| panic!("{id}: no stage binding"));
            assert_eq!(binding["action"], json!("produce.speech"));
            let template = binding["steps"][0]["input_template"]
                .as_object()
                .expect("the binding template");
            for key in NARRATION_KEYS {
                assert!(
                    template.get(key).is_some_and(|value| value
                        .as_str()
                        .is_some_and(|text| text.contains(&format!("run.inputs.{key}")))),
                    "{id}: the binding template must carry {key}"
                );
            }
        }
    }
    assert_eq!(
        (cast, direct, narrate),
        (1, 1, 1),
        "one cast, one direct and one narrate row"
    );

    // The committed audiobook narration phase carries the accepted speech params.
    let loaded = loaded_blueprints();
    let audiobook = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "audiobook")
        .expect("audiobook is committed");
    let narration = audiobook
        .phases
        .iter()
        .find(|phase| phase.id == "narration")
        .expect("audiobook has a narration phase");
    assert_eq!(narration.action, "produce.speech");
    let params = narration.params.as_object().expect("narration params");
    for key in NARRATION_KEYS {
        let expected = format!("{{{{ run.inputs.phases.narration.{key} }}}}");
        assert_eq!(
            params.get(key).and_then(Value::as_str),
            Some(expected.as_str()),
            "audiobook/narration: params.{key} must read the caller's authored value"
        );
    }
}

#[test]
// @verify=U4.P3.1 conveyor#2480: music_select binds the tenant library and ducks the bed against the narration, and the mix phases declare the loudness gate.
fn music_selection_binds_the_library_and_the_loudness_contract() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let (blueprint, stage) = owned_pairs()
        .into_iter()
        .find(|(_, stage)| stage == "music_select")
        .expect("a music_select row");
    let row = stage_row(rows, &blueprint, &stage);
    let id = row["id"].as_str().expect("a row id");
    assert_eq!(row["action"], json!("music.list"));
    let params = row["params"].as_object().expect("params object");
    assert_legacy_spec(id, &blueprint, &stage, params);
    assert_eq!(
        params.get("library"),
        Some(&json!("tenant")),
        "music_select selects from the tenant library"
    );
    assert_eq!(params.get("tenant_scoped"), Some(&json!(true)));
    assert_eq!(
        params.get("duck_under"),
        Some(&json!("narration")),
        "the bed ducks under the narration"
    );
    for key in [
        "track_id",
        "query",
        "category",
        "mood",
        "duration_ms",
        "duck_db",
        "duck_attack_ms",
        "duck_release_ms",
        "duck_threshold",
        "music_offset_lu",
        "gain_db",
    ] {
        assert_row_template(id, params, &stage, key);
    }

    let procedures = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let binding = procedures["stages"]
        .as_array()
        .expect("stage bindings")
        .iter()
        .find(|entry| entry["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("{id}: no stage binding"));
    assert_eq!(binding["action"], json!("music.list"));
    let binding_step = &binding["steps"][0];
    assert_eq!(binding_step["action"], json!("music.list"));
    assert_eq!(
        binding_step["input_template"],
        json!({}),
        "music.list takes no parameters; the authored selection row stays on the stage row"
    );
    assert!(
        binding_step["acceptance_criteria"]
            .as_array()
            .is_some_and(|criteria| criteria.iter().any(|criterion| criterion
                .as_str()
                .is_some_and(|text| text.contains("tenant library") && text.contains("duck")))),
        "the music_select binding declares its tenant-library and ducking acceptance gate"
    );

    // The narrative procedure and every narration stage binding declare the loudness contract as
    // an acceptance criterion, and every narration blueprint carries a later mix phase.
    let narrative = procedures["procedures"]
        .as_array()
        .expect("procedures")
        .iter()
        .find(|row| row["key"] == "merqi.process.narrative")
        .expect("merqi.process.narrative");
    let speech_criteria = narrative["steps"][1]["acceptance_criteria"]
        .as_array()
        .expect("speech acceptance criteria");
    assert!(
        speech_criteria
            .iter()
            .any(|criterion| criterion.as_str() == Some(LOUDNESS_CRITERION)),
        "merqi.process.narrative declares the -14 LUFS / -1 dBTP loudness contract"
    );
    for entry in procedures["stages"].as_array().expect("stage bindings") {
        if entry["action"] != json!("produce.speech") {
            continue;
        }
        let criteria = entry["steps"][0]["acceptance_criteria"]
            .as_array()
            .expect("acceptance criteria");
        assert!(
            criteria
                .iter()
                .any(|criterion| criterion.as_str() == Some(LOUDNESS_CRITERION)),
            "{}: the narration step declares the loudness contract",
            entry["id"]
        );
    }

    let catalogue = read_json(&repo_root().join("seed/catalogue.json"));
    let video_project = catalogue["card_types"]
        .as_array()
        .expect("card_types")
        .iter()
        .find(|entry| entry["code"] == "video_project")
        .expect("video_project card type");
    let project = &video_project["definition"]["studio"]["project"];
    assert_eq!(project["loudness_lufs"], json!(-14.0));
    assert_eq!(project["true_peak_db"], json!(-1.0));

    let loaded = loaded_blueprints();
    for blueprint in &loaded.blueprints {
        let positions: Vec<usize> = blueprint
            .phases
            .iter()
            .enumerate()
            .filter(|(_, phase)| phase.action == "produce.speech")
            .map(|(index, _)| index)
            .collect();
        if positions.is_empty() {
            continue;
        }
        let last_speech = *positions.last().expect("at least one speech phase");
        let has_mix_after = blueprint.phases.iter().skip(last_speech + 1).any(|phase| {
            matches!(
                phase.action.as_str(),
                "media.compile_video" | "media.concat_audio"
            )
        });
        assert!(
            has_mix_after,
            "{}: the narration is followed by a mix phase (media.compile_video / media.concat_audio)",
            blueprint.key
        );
    }
}
