//! WP-1 — the UML 2.5.1 profile is complete: all 25 element kinds, 8 diagram families and the
//! 9 relationship kinds with their endpoint rules.
//!
//! S08 §7.2 records fr's `lib/modeling/uml.ts` (`UML_KIND_LABEL`) as the 25-kind source. That
//! source is absent from this repository; the 15 activity, state-machine and deployment kinds
//! deferred on 2026-11-08 take their standard UML 2.5.1 metaclass names (see S08 §7.2,
//! 2026-12-23). The tests assert the profile's exact vocabulary and its validation behaviour:
//! legal and illegal relationship endpoints, the family subject rules, and the refusals for an
//! unknown kind and an unknown diagram family.

use std::collections::HashMap;

use conveyor_domain::model::{
    ModelSnapshot, SnapshotElement, SnapshotModel, SnapshotObject, SnapshotRelationship,
    SnapshotView,
};
use conveyor_domain::profile::{RelationshipRule, uml};
use conveyor_domain::validate::{FindingCode, check};
use serde_json::json;
use uuid::Uuid;

const ELEMENT_KINDS: [&str; 25] = [
    "class",
    "interface",
    "enumeration",
    "datatype",
    "package",
    "component",
    "object",
    "actor",
    "use_case",
    "lifeline",
    "activity",
    "action",
    "initial_node",
    "final_node",
    "decision_node",
    "fork_node",
    "join_node",
    "state_machine",
    "state",
    "pseudostate",
    "final_state",
    "node",
    "device",
    "artifact",
    "deployment",
];

const DIAGRAM_KINDS: [&str; 8] = [
    "class",
    "package",
    "component",
    "use_case",
    "sequence",
    "activity",
    "state_machine",
    "deployment",
];

const RELATIONSHIP_KINDS: [&str; 9] = [
    "association",
    "aggregation",
    "composition",
    "generalization",
    "realization",
    "dependency",
    "include",
    "extend",
    "message",
];

fn element(kind: &str, name: &str) -> SnapshotElement {
    SnapshotElement {
        id: Uuid::now_v7(),
        kind: kind.to_owned(),
        name: name.to_owned(),
        documentation: String::new(),
        parent_element_id: None,
        meta: json!({}),
    }
}

fn snapshot(
    elements: Vec<SnapshotElement>,
    relationships: Vec<SnapshotRelationship>,
) -> ModelSnapshot {
    ModelSnapshot {
        model: SnapshotModel {
            id: Uuid::now_v7(),
            language: "uml".to_owned(),
            language_version: "2.5.1".to_owned(),
            title: "UML".to_owned(),
            description: String::new(),
            meta: json!({}),
        },
        elements,
        relationships,
        views: Vec::new(),
    }
}

fn relationship(
    kind: &str,
    source: &SnapshotElement,
    target: &SnapshotElement,
) -> SnapshotRelationship {
    SnapshotRelationship {
        id: Uuid::now_v7(),
        kind: kind.to_owned(),
        source_id: source.id,
        target_id: target.id,
        meta: json!({}),
    }
}

fn has_code(findings: &[conveyor_domain::validate::Finding], code: FindingCode) -> bool {
    findings.iter().any(|finding| finding.code == code)
}

/// `@verify=UMLPROF.1`
#[test]
fn the_uml_profile_has_all_25_element_kinds_and_none_invented() {
    let kinds: Vec<&str> = uml::PROFILE
        .element_kinds
        .iter()
        .map(|entry| entry.kind)
        .collect();
    assert_eq!(kinds, ELEMENT_KINDS.to_vec());
    assert_eq!(kinds.len(), 25);
    let unique: std::collections::BTreeSet<&str> = kinds.iter().copied().collect();
    assert_eq!(unique.len(), 25, "an element kind is listed twice");
    for entry in uml::PROFILE.element_kinds {
        assert!(
            entry.layer.is_none(),
            "{} carries an ArchiMate layer",
            entry.kind
        );
        assert!(uml::PROFILE.has_element_kind(entry.kind));
    }
    for invented in [
        "widget",
        "timing",
        "swimlane",
        "physical_node",
        "control_flow",
    ] {
        assert!(
            !uml::PROFILE.has_element_kind(invented),
            "{invented} is not one of the 25 kinds and must be refused"
        );
    }
    assert_eq!(uml::PROFILE.ruleset, "conveyor-uml-2.5.1-v1");
    assert_eq!(uml::PROFILE.ruleset_version, "1");
}

/// `@verify=UMLPROF.1`
#[test]
fn the_uml_profile_has_the_eight_diagram_families() {
    assert_eq!(uml::DIAGRAM_KINDS, DIAGRAM_KINDS.as_slice());
    assert_eq!(uml::PROFILE.diagram_kinds.len(), 8);
    for family in DIAGRAM_KINDS {
        assert!(
            uml::PROFILE.has_diagram_kind(family),
            "{family} must be an accepted diagram family"
        );
    }
    for unknown in [
        "timing",
        "interaction",
        "collaboration",
        "component_diagram",
    ] {
        assert!(
            !uml::PROFILE.has_diagram_kind(unknown),
            "{unknown} is not one of the eight families and must be refused"
        );
    }
}

#[test]
fn the_nine_relationship_kinds_keep_their_endpoint_rules() {
    let kinds: Vec<&str> = uml::PROFILE
        .relationship_kinds
        .iter()
        .map(|entry| entry.kind)
        .collect();
    assert_eq!(kinds, RELATIONSHIP_KINDS.to_vec());
    let rule = |kind: &str| {
        uml::PROFILE
            .relationship(kind)
            .unwrap_or_else(|| panic!("{kind} is in profile"))
            .rule
    };
    for kind in ["include", "extend"] {
        match rule(kind) {
            RelationshipRule::Kinds { sources, targets } => {
                assert_eq!(sources, Some(["use_case"].as_slice()), "{kind} sources");
                assert_eq!(targets, Some(["use_case"].as_slice()), "{kind} targets");
            }
            other => panic!("{kind} must be a Kinds rule, got {other:?}"),
        }
    }
    match rule("message") {
        RelationshipRule::Kinds { sources, targets } => {
            assert_eq!(sources, Some(["lifeline"].as_slice()));
            assert_eq!(targets, Some(["lifeline"].as_slice()));
        }
        other => panic!("message must be a Kinds rule, got {other:?}"),
    }
    match rule("realization") {
        RelationshipRule::Kinds { sources, targets } => {
            assert_eq!(sources, None);
            assert_eq!(targets, Some(["interface", "component"].as_slice()));
        }
        other => panic!("realization must be a Kinds rule, got {other:?}"),
    }
    for kind in [
        "association",
        "aggregation",
        "composition",
        "generalization",
        "dependency",
    ] {
        assert!(
            matches!(rule(kind), RelationshipRule::Any),
            "{kind} must stay unrestricted"
        );
    }
}

/// `@verify=UMLPROF.3`
#[test]
fn relationship_endpoints_are_legal_or_illegal_by_the_profile() {
    let legal_cases = [
        ("include", "use_case", "use_case"),
        ("extend", "use_case", "use_case"),
        ("message", "lifeline", "lifeline"),
        ("realization", "class", "interface"),
        ("realization", "class", "component"),
        ("dependency", "activity", "node"),
        ("association", "state_machine", "deployment"),
        ("generalization", "state", "state"),
    ];
    for (kind, source_kind, target_kind) in legal_cases {
        let source = element(source_kind, "Source");
        let target = element(target_kind, "Target");
        let edge = relationship(kind, &source, &target);
        let findings = check(
            &snapshot(vec![source, target], vec![edge]),
            &uml::PROFILE,
            &HashMap::new(),
        );
        assert!(
            !has_code(&findings, FindingCode::IllegalRelationshipEndpoints),
            "{kind} from {source_kind} to {target_kind} must be legal: {findings:?}"
        );
    }

    let illegal_cases = [
        ("include", "actor", "use_case"),
        ("include", "use_case", "actor"),
        ("extend", "class", "use_case"),
        ("message", "lifeline", "class"),
        ("message", "class", "lifeline"),
        ("realization", "class", "class"),
        ("realization", "class", "node"),
    ];
    for (kind, source_kind, target_kind) in illegal_cases {
        let source = element(source_kind, "Source");
        let target = element(target_kind, "Target");
        let edge = relationship(kind, &source, &target);
        let findings = check(
            &snapshot(vec![source, target], vec![edge]),
            &uml::PROFILE,
            &HashMap::new(),
        );
        assert!(
            has_code(&findings, FindingCode::IllegalRelationshipEndpoints),
            "{kind} from {source_kind} to {target_kind} must be an illegal endpoint: {findings:?}"
        );
    }
}

/// `@verify=UMLPROF.3`
#[test]
fn an_unknown_kind_and_an_unknown_family_are_refused_with_named_findings() {
    let widget = element("widget", "Widget");
    let mut model = snapshot(vec![widget.clone()], Vec::new());
    model.views.push(SnapshotView {
        id: Uuid::now_v7(),
        kind: "uml_diagram".to_owned(),
        name: "Timing".to_owned(),
        meta: json!({"diagram_kind": "timing"}),
        objects: Vec::new(),
        connections: Vec::new(),
    });
    let findings = check(&model, &uml::PROFILE, &HashMap::new());
    let element_finding = findings
        .iter()
        .find(|finding| {
            finding.code == FindingCode::OutOfProfileKind
                && finding.pointer == format!("/elements/{}/kind", widget.id)
        })
        .unwrap_or_else(|| panic!("unknown kind must be reported: {findings:?}"));
    assert!(element_finding.message.contains("widget"));
    assert!(element_finding.message.contains("conveyor-uml-2.5.1-v1"));
    let view_finding = findings
        .iter()
        .find(|finding| {
            finding.code == FindingCode::OutOfProfileKind
                && finding.pointer.ends_with("/meta/diagram_kind")
        })
        .unwrap_or_else(|| panic!("unknown diagram family must be reported: {findings:?}"));
    assert!(view_finding.message.contains("timing"));
}

#[test]
fn a_new_diagram_family_admits_only_its_own_constructs() {
    let action = element("action", "Approve");
    let node = element("node", "Host");
    let mut legal = snapshot(vec![node.clone()], Vec::new());
    legal.views.push(SnapshotView {
        id: Uuid::now_v7(),
        kind: "uml_diagram".to_owned(),
        name: "Deployment".to_owned(),
        meta: json!({"diagram_kind": "deployment"}),
        objects: vec![SnapshotObject {
            id: Uuid::now_v7(),
            element_id: Some(node.id),
            parent_object_id: None,
            kind: "element".to_owned(),
            bounds: json!({"x": 0.0, "y": 0.0, "w": 180.0, "h": 90.0}),
            style: json!({}),
            label: None,
            position: 0.0,
        }],
        connections: Vec::new(),
    });
    let findings = check(&legal, &uml::PROFILE, &HashMap::new());
    assert!(
        !has_code(&findings, FindingCode::DiagramElementNotInFamily),
        "a node belongs in a deployment diagram: {findings:?}"
    );

    let mut wrong = snapshot(vec![action.clone()], Vec::new());
    wrong.views.push(SnapshotView {
        id: Uuid::now_v7(),
        kind: "uml_diagram".to_owned(),
        name: "Deployment".to_owned(),
        meta: json!({"diagram_kind": "deployment"}),
        objects: vec![SnapshotObject {
            id: Uuid::now_v7(),
            element_id: Some(action.id),
            parent_object_id: None,
            kind: "element".to_owned(),
            bounds: json!({"x": 0.0, "y": 0.0, "w": 180.0, "h": 90.0}),
            style: json!({}),
            label: None,
            position: 0.0,
        }],
        connections: Vec::new(),
    });
    let findings = check(&wrong, &uml::PROFILE, &HashMap::new());
    assert!(
        has_code(&findings, FindingCode::DiagramElementNotInFamily),
        "an action is not a deployment diagram subject: {findings:?}"
    );
}
