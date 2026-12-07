//! conveyor#1692 — BPMN 2.0's curated profile is the model layer's third language.
//!
//! The migration ledger is proved by `scripts/check-migration-ledger.py`: it checks the
//! embedded ledger in `crates/store/src/migrate.rs` and
//! `migrations/0152_bpmn_model_language.sql` name the same version and description.

use conveyor_domain::profile::{Language, ProfileError, bpmn, for_language};

/// `@verify=bpmn-profile`
#[test]
fn a_bpmn_2_0_model_resolves_to_the_curated_profile() {
    let profile = for_language("bpmn", "2.0").expect("bpmn 2.0 is curated");
    assert_eq!(profile.language, Language::Bpmn);
    assert_eq!(profile.language_version, "2.0");
    assert_eq!(profile.ruleset, "conveyor-bpmn-2.0-v1");
    assert_eq!(profile.ruleset_version, "1");
    assert_eq!(profile.view_kinds, &["diagram"]);
    assert_eq!(profile.diagram_kinds, &["process", "collaboration"]);
}

#[test]
fn the_element_kinds_are_exactly_the_twelve_curated_ones() {
    let kinds: Vec<&str> = bpmn::PROFILE
        .element_kinds
        .iter()
        .map(|element| element.kind)
        .collect();
    assert_eq!(
        kinds,
        vec![
            "task",
            "sub_process",
            "exclusive_gateway",
            "inclusive_gateway",
            "parallel_gateway",
            "event_based_gateway",
            "start_event",
            "end_event",
            "intermediate_catch_event",
            "intermediate_throw_event",
            "pool",
            "lane",
        ]
    );
    for element in bpmn::PROFILE.element_kinds {
        assert!(element.layer.is_none(), "{} carries a layer", element.kind);
    }
}

#[test]
fn the_relationship_kinds_are_exactly_the_three_curated_ones() {
    let kinds: Vec<&str> = bpmn::PROFILE
        .relationship_kinds
        .iter()
        .map(|relationship| relationship.kind)
        .collect();
    assert_eq!(kinds, vec!["sequence_flow", "message_flow", "association"]);
}

#[test]
fn an_uncurated_bpmn_version_is_an_unknown_version_refusal() {
    assert!(matches!(
        for_language("bpmn", "1.0"),
        Err(ProfileError::UnknownVersion {
            language: "bpmn",
            ..
        })
    ));
}

#[test]
fn bpmn_parses_to_its_variant_and_back() {
    assert_eq!(Language::parse("bpmn"), Some(Language::Bpmn));
    assert_eq!(Language::Bpmn.as_str(), "bpmn");
}
