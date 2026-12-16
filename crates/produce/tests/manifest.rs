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
