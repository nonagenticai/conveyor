//! `conveyor-uml-2.5.1-v1` — the 25 element kinds and 9 relationship kinds this application
//! accepts from UML 2.5.1.
//!
//! S08 §7.2 records fr's `lib/modeling/uml.ts` (`UML_KIND_LABEL`) as the 25-kind source. That
//! source is not present in this repository; the 15 activity, state-machine and deployment
//! constructs deferred on 2026-11-08 take their standard UML 2.5.1 metaclass names (S08 §7.2
//! completion record, 2026-12-23). All 25 kinds are here; OCL, profiles and stereotypes
//! beyond `meta.stereotype` stay out of scope.
//!
//! Diagram kinds are not `model_view.kind` — that column holds one of three values and is
//! CHECKed by the database. The specific UML diagram is `model_view.meta.diagram_kind`, and
//! when it is present it must be one of [`DIAGRAM_KINDS`].

use super::{ElementKind, Language, Profile, RelationshipKind, RelationshipRule};

/// The accepted element kinds (S08 slice §5.5).
pub static ELEMENT_KINDS: &[ElementKind] = &[
    ElementKind {
        kind: "class",
        layer: None,
    },
    ElementKind {
        kind: "interface",
        layer: None,
    },
    ElementKind {
        kind: "enumeration",
        layer: None,
    },
    ElementKind {
        kind: "datatype",
        layer: None,
    },
    ElementKind {
        kind: "package",
        layer: None,
    },
    ElementKind {
        kind: "component",
        layer: None,
    },
    ElementKind {
        kind: "object",
        layer: None,
    },
    ElementKind {
        kind: "actor",
        layer: None,
    },
    ElementKind {
        kind: "use_case",
        layer: None,
    },
    ElementKind {
        kind: "lifeline",
        layer: None,
    },
    // Activity constructs (UML 2.5.1 Activities): the 7 previously deferred kinds.
    ElementKind {
        kind: "activity",
        layer: None,
    },
    ElementKind {
        kind: "action",
        layer: None,
    },
    ElementKind {
        kind: "initial_node",
        layer: None,
    },
    ElementKind {
        kind: "final_node",
        layer: None,
    },
    ElementKind {
        kind: "decision_node",
        layer: None,
    },
    ElementKind {
        kind: "fork_node",
        layer: None,
    },
    ElementKind {
        kind: "join_node",
        layer: None,
    },
    // State-machine constructs (UML 2.5.1 StateMachines): 4 deferred kinds.
    ElementKind {
        kind: "state_machine",
        layer: None,
    },
    ElementKind {
        kind: "state",
        layer: None,
    },
    ElementKind {
        kind: "pseudostate",
        layer: None,
    },
    ElementKind {
        kind: "final_state",
        layer: None,
    },
    // Deployment constructs (UML 2.5.1 Deployments): 4 deferred kinds.
    ElementKind {
        kind: "node",
        layer: None,
    },
    ElementKind {
        kind: "device",
        layer: None,
    },
    ElementKind {
        kind: "artifact",
        layer: None,
    },
    ElementKind {
        kind: "deployment",
        layer: None,
    },
];

/// The accepted relationship kinds, with the endpoint restrictions UML actually states.
///
/// `include`/`extend` join use cases to use cases; `message` joins lifelines; `realization`
/// targets an interface or a component. Everything else is unrestricted — multiplicity
/// expressions, combined fragments and OCL are out of v1.
pub static RELATIONSHIP_KINDS: &[RelationshipKind] = &[
    RelationshipKind {
        kind: "association",
        rule: RelationshipRule::Any,
    },
    RelationshipKind {
        kind: "aggregation",
        rule: RelationshipRule::Any,
    },
    RelationshipKind {
        kind: "composition",
        rule: RelationshipRule::Any,
    },
    RelationshipKind {
        kind: "generalization",
        rule: RelationshipRule::Any,
    },
    RelationshipKind {
        kind: "realization",
        rule: RelationshipRule::Kinds {
            sources: None,
            targets: Some(&["interface", "component"]),
        },
    },
    RelationshipKind {
        kind: "dependency",
        rule: RelationshipRule::Any,
    },
    RelationshipKind {
        kind: "include",
        rule: RelationshipRule::Kinds {
            sources: Some(&["use_case"]),
            targets: Some(&["use_case"]),
        },
    },
    RelationshipKind {
        kind: "extend",
        rule: RelationshipRule::Kinds {
            sources: Some(&["use_case"]),
            targets: Some(&["use_case"]),
        },
    },
    RelationshipKind {
        kind: "message",
        rule: RelationshipRule::Kinds {
            sources: Some(&["lifeline"]),
            targets: Some(&["lifeline"]),
        },
    },
];

/// The `model_view.kind` values this language accepts.
pub static VIEW_KINDS: &[&str] = &["diagram", "uml_diagram"];

/// The eight UML diagram families, carried in `model_view.meta.diagram_kind`.
///
/// `activity`, `state_machine` and `deployment` complete the five families kept on 2026-11-08;
/// each is the home of the deferred element kinds above.
pub static DIAGRAM_KINDS: &[&str] = &[
    "class",
    "package",
    "component",
    "use_case",
    "sequence",
    "activity",
    "state_machine",
    "deployment",
];

/// The frozen profile. `language_version` is the UML version, not this table's.
pub static PROFILE: Profile = Profile {
    language: Language::Uml,
    language_version: "2.5.1",
    ruleset: "conveyor-uml-2.5.1-v1",
    ruleset_version: "1",
    element_kinds: ELEMENT_KINDS,
    relationship_kinds: RELATIONSHIP_KINDS,
    view_kinds: VIEW_KINDS,
    diagram_kinds: DIAGRAM_KINDS,
};
