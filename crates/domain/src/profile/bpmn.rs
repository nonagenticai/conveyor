//! `conveyor-bpmn-2.0-v1` — the element and relationship kinds this application accepts from
//! BPMN 2.0.
//!
//! The profile governs which stored kinds are legal. The flow-legality rules the schema cannot
//! express (an unresolved flow endpoint, a dead-end event, an unreachable node, an unbounded
//! loop) are the validator's, not kind/endpoint rules, and are deliberately absent here.

use super::{ElementKind, Language, Profile, RelationshipKind, RelationshipRule};

pub static ELEMENT_KINDS: &[ElementKind] = &[
    ElementKind {
        kind: "task",
        layer: None,
    },
    ElementKind {
        kind: "sub_process",
        layer: None,
    },
    ElementKind {
        kind: "exclusive_gateway",
        layer: None,
    },
    ElementKind {
        kind: "inclusive_gateway",
        layer: None,
    },
    ElementKind {
        kind: "parallel_gateway",
        layer: None,
    },
    ElementKind {
        kind: "event_based_gateway",
        layer: None,
    },
    ElementKind {
        kind: "start_event",
        layer: None,
    },
    ElementKind {
        kind: "end_event",
        layer: None,
    },
    ElementKind {
        kind: "intermediate_catch_event",
        layer: None,
    },
    ElementKind {
        kind: "intermediate_throw_event",
        layer: None,
    },
    ElementKind {
        kind: "pool",
        layer: None,
    },
    ElementKind {
        kind: "lane",
        layer: None,
    },
];

/// Neither flow kind restricts its endpoints: a sequence flow joins any flow node, and a message
/// flow may cross a pool boundary.
pub static RELATIONSHIP_KINDS: &[RelationshipKind] = &[
    RelationshipKind {
        kind: "sequence_flow",
        rule: RelationshipRule::Any,
    },
    RelationshipKind {
        kind: "message_flow",
        rule: RelationshipRule::Any,
    },
    RelationshipKind {
        kind: "association",
        rule: RelationshipRule::Any,
    },
];

pub static VIEW_KINDS: &[&str] = &["diagram"];
pub static DIAGRAM_KINDS: &[&str] = &["process", "collaboration"];

/// The frozen profile. `language_version` is the BPMN version, not this table's.
pub static PROFILE: Profile = Profile {
    language: Language::Bpmn,
    language_version: "2.0",
    ruleset: "conveyor-bpmn-2.0-v1",
    ruleset_version: "1",
    element_kinds: ELEMENT_KINDS,
    relationship_kinds: RELATIONSHIP_KINDS,
    view_kinds: VIEW_KINDS,
    diagram_kinds: DIAGRAM_KINDS,
};
