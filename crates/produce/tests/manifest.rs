//! P2/P4 — the sixteen blueprints are data over the actions the registry actually serves.
//!
//! Loading refuses a phase naming an unregistered action, reports the phases whose action is not
//! built yet instead of dropping them, and pins that report to `blueprints/unresolved.json` so a
//! capability landing is a visible, reviewed change rather than a silent one.

use std::collections::BTreeSet;
use std::fs;

use conveyor_produce::manifest::{self, Family, ManifestError, UnresolvedPhase};

/// The sixteen keys of plan 04 §2, sorted.
const SIXTEEN: [&str; 16] = [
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
];

fn registered() -> Vec<&'static str> {
    conveyor_actions::registry().names()
}

#[test]
fn unknown_action_is_refused() {
    let json = r#"{
      "key": "sample",
      "title": "A sample",
      "family": "production",
      "phases": [
        { "id": "render", "action": "media.not_registered", "params": {} }
      ],
      "unresolved": []
    }"#;

    let error = manifest::load(json, &registered())
        .expect_err("a phase naming an unregistered action is refused");
    match &error {
        ManifestError::UnknownAction {
            blueprint,
            phase,
            action,
        } => {
            assert_eq!(blueprint, "sample");
            assert_eq!(phase, "render");
            assert_eq!(action, "media.not_registered");
        }
        other => panic!("expected UnknownAction, got {other:?}"),
    }
    let message = error.to_string();
    for named in ["sample", "render", "media.not_registered"] {
        assert!(
            message.contains(named),
            "the refusal must name `{named}`: {message}"
        );
    }
}

// @verify=FAB.P1.2
// @verify=ANA.P4.2
// @verify=P6.5.1
#[test]
fn all_sixteen_load() {
    let loaded = manifest::load_all(&registered())
        .expect("every committed blueprint loads against the live registry");

    let keys: Vec<&str> = loaded
        .blueprints
        .iter()
        .map(|blueprint| blueprint.key.as_str())
        .collect();
    assert_eq!(keys, SIXTEEN, "the committed set is plan 04 §2's sixteen");

    let production = loaded
        .blueprints
        .iter()
        .filter(|blueprint| blueprint.family == Family::Production)
        .count();
    assert_eq!(
        production, 7,
        "plan 04 §2 names seven production blueprints"
    );
    assert_eq!(
        loaded.blueprints.len() - production,
        9,
        "and nine analysis blueprints"
    );

    let known: BTreeSet<&str> = registered().into_iter().collect();
    let declared: BTreeSet<(&str, &str)> = loaded
        .unresolved
        .iter()
        .map(|phase| (phase.blueprint.as_str(), phase.phase.as_str()))
        .collect();
    for blueprint in &loaded.blueprints {
        assert!(
            !blueprint.phases.is_empty(),
            "blueprint `{}` has no phases",
            blueprint.key
        );
        for phase in &blueprint.phases {
            assert!(
                known.contains(phase.action.as_str())
                    || declared.contains(&(blueprint.key.as_str(), phase.id.as_str())),
                "blueprint `{}` phase `{}` names `{}`, which is neither registered nor declared unresolved",
                blueprint.key,
                phase.id,
                phase.action
            );
        }
    }
}

#[test]
fn unresolved_phases_are_declared() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/blueprints/unresolved.json");
    let committed = fs::read_to_string(path).expect("blueprints/unresolved.json is committed");
    let expected: Vec<UnresolvedPhase> =
        serde_json::from_str(&committed).expect("blueprints/unresolved.json is valid JSON");

    let loaded = manifest::load_all(&registered()).expect("every committed blueprint loads");
    assert_eq!(
        loaded.unresolved, expected,
        "a capability landed or a blueprint changed: update blueprints/unresolved.json in the same change"
    );
}

#[test]
// @verify=U2.P3.1 conveyor#2478: every record phase is parameterised and precedes reconcile and compile, and every *_record stage row carries its parameters.
fn record_phases_are_ordered_and_parameterised() {
    let loaded = manifest::load_all(&registered()).expect("every committed blueprint loads");
    let video_family = [
        "action_reel",
        "audiobook",
        "course",
        "demo_video",
        "generic",
        "lesson",
        "promo",
    ];

    let mut record_phases = 0usize;
    let mut video_records = 0usize;
    for blueprint in &loaded.blueprints {
        for (index, phase) in blueprint.phases.iter().enumerate() {
            let is_record = phase.action == "media.record_browser"
                || phase.id == "record"
                || phase.id.ends_with("_record");
            if !is_record {
                continue;
            }
            record_phases += 1;
            if video_family.contains(&blueprint.key.as_str()) {
                video_records += 1;
            }
            let params = phase.params.as_object().unwrap_or_else(|| {
                panic!(
                    "{}/{}: a record phase carries a params object",
                    blueprint.key, phase.id
                )
            });
            assert!(
                !params.is_empty(),
                "{}/{}: a record phase carries its parameters",
                blueprint.key,
                phase.id
            );
            for (other_index, other) in blueprint.phases.iter().enumerate() {
                let is_compile = matches!(
                    other.action.as_str(),
                    "media.compile_video" | "media.produce_video"
                );
                let is_reconcile = other.id.contains("reconcile");
                if is_compile || is_reconcile {
                    assert!(
                        index < other_index,
                        "{}/{}: the record phase must precede {}/{}",
                        blueprint.key,
                        phase.id,
                        blueprint.key,
                        other.id
                    );
                }
            }
        }
    }
    assert!(
        record_phases > 0,
        "the committed blueprints carry a record phase"
    );
    assert!(
        video_records > 0,
        "a video-family blueprint carries a record phase"
    );

    // Every *_record row in the stage inventory carries its parameters too.
    let path = format!(
        "{}/../../seed/content-stages.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    let stages: serde_json::Value =
        serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"));
    let mut record_rows = 0usize;
    for row in stages["rows"].as_array().expect("content-stages rows") {
        let stage = row["stage"].as_str().expect("a stage name");
        if !stage.ends_with("_record") {
            continue;
        }
        record_rows += 1;
        let id = row["id"].as_str().expect("a row id");
        let params = row["params"]
            .as_object()
            .unwrap_or_else(|| panic!("{id} ({stage}): params is not an object"));
        assert!(
            !params.is_empty(),
            "{id} ({stage}): a *_record row must carry its parameters"
        );
    }
    assert_eq!(record_rows, 7, "the inventory carries seven *_record rows");
}

#[test]
// @verify=U1.P2.2 conveyor#2477: a phase naming a missing procedure is refused by name, never silently skipped.
fn a_phase_naming_a_missing_procedure_is_refused_by_name() {
    use std::collections::BTreeMap;

    use conveyor_domain::process::ActionFacts;
    use conveyor_produce::define;
    use conveyor_produce::manifest::{Blueprint, Phase};
    use conveyor_workflow::definition::{PublishError, PublishFacts, validate_publish};
    use serde_json::json;

    let blueprint = Blueprint {
        key: "synthetic".to_owned(),
        title: "A synthetic blueprint".to_owned(),
        family: Family::Production,
        phases: vec![Phase {
            id: "claim_finish".to_owned(),
            action: "produce.script".to_owned(),
            params: json!({"tone": "{{ run.inputs.phases.claim_finish.tone }}"}),
            when: None,
            procedure_key: Some("merqi.demo_video.claim_finish".to_owned()),
        }],
    };
    let mut inputs = BTreeMap::new();
    inputs.insert("claim_finish".to_owned(), json!({"tone": "confident"}));
    let definition = define::build(&blueprint, &inputs).expect("the synthetic blueprint compiles");
    let facts: Vec<ActionFacts> = conveyor_actions::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect();

    let error = validate_publish(
        &definition,
        &PublishFacts {
            actions: &facts,
            procedures: &[],
            gates: &[],
        },
    )
    .expect_err("an unpublished procedure key is refused");
    match &error {
        PublishError::UnknownProcedure { node, key } => {
            assert_eq!(node, "claim_finish");
            assert_eq!(key, "merqi.demo_video.claim_finish");
        }
        other => panic!("expected UnknownProcedure, got {other:?}"),
    }
    let message = error.to_string();
    for named in ["claim_finish", "merqi.demo_video.claim_finish"] {
        assert!(
            message.contains(named),
            "the refusal names `{named}`: {message}"
        );
    }

    // The same definition is accepted once the procedure key is published.
    let published = vec!["merqi.demo_video.claim_finish".to_owned()];
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &facts,
            procedures: &published,
            gates: &[],
        },
    )
    .expect("a published procedure key is accepted");
}
