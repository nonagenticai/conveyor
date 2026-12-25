//! The ArchiMate 3.2 viewpoint catalogue — the accepted values of `model_view.meta.viewpoint`.
//!
//! Two layers make up the catalogue:
//!
//! 1. **The 25 standard registry viewpoints** from the committed snapshot
//!    `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/registry-viewpoints.json`
//!    (`archimate-3.2/archi-5.10.0`): each id, display name and `allowed_concepts`, copied
//!    verbatim. Every registry viewpoint declares `allowed_relationships: []`, so the profile's
//!    registry matrix governs edge kinds and no per-viewpoint edge list is invented here.
//! 2. **The authored conveyor viewpoints** named by `.claude/skills/archimate-modeller/SKILL.md`
//!    and carried by the committed models under `docs/architecture/**` — the dashboard/diagram
//!    view names the skills map seeded diagram keys to, plus the authored viewpoint of the
//!    committed `m2` solution-concept model.
//!
//! Validation matches a view's `meta.viewpoint` by its normalised (trimmed, lower-case) value
//! against the registry ids, the registry names and the authored names. This module carries the
//! catalogue as data; [`super::super::validate`] decides when a view's value is checked.

/// One ArchiMate 3.2 standard viewpoint from the registry snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewpoint {
    /// The registry viewpoint id, e.g. `capability`.
    pub id: &'static str,
    /// The registry display name, e.g. `Capability Map`.
    pub name: &'static str,
    /// The registry's `allowed_concepts`, every entry a profile element kind.
    pub allowed_concepts: &'static [&'static str],
}

/// The 25 standard ArchiMate 3.2 registry viewpoints, in snapshot order.
pub static STANDARD_VIEWPOINTS: &[Viewpoint] = &[
    Viewpoint {
        id: "organization",
        name: "Organization",
        allowed_concepts: &[
            "business_actor",
            "business_collaboration",
            "business_interface",
            "business_role",
            "grouping",
            "junction",
            "location",
        ],
    },
    Viewpoint {
        id: "business_process_cooperation",
        name: "Business Process Cooperation",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "business_actor",
            "business_collaboration",
            "business_event",
            "business_function",
            "business_interaction",
            "business_interface",
            "business_object",
            "business_process",
            "business_role",
            "business_service",
            "data_object",
            "grouping",
            "junction",
            "location",
            "representation",
        ],
    },
    Viewpoint {
        id: "product",
        name: "Product",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "artifact",
            "business_actor",
            "business_collaboration",
            "business_event",
            "business_function",
            "business_interaction",
            "business_interface",
            "business_object",
            "business_process",
            "business_role",
            "business_service",
            "contract",
            "data_object",
            "grouping",
            "junction",
            "material",
            "product",
            "technology_service",
            "value",
        ],
    },
    Viewpoint {
        id: "application_cooperation",
        name: "Application Cooperation",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "data_object",
            "grouping",
            "junction",
            "location",
        ],
    },
    Viewpoint {
        id: "application_structure",
        name: "Application Structure",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_interface",
            "data_object",
            "grouping",
            "junction",
        ],
    },
    Viewpoint {
        id: "application_usage",
        name: "Application Usage",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "business_actor",
            "business_collaboration",
            "business_event",
            "business_function",
            "business_interaction",
            "business_object",
            "business_process",
            "business_role",
            "data_object",
            "grouping",
            "junction",
        ],
    },
    Viewpoint {
        id: "implementation_deployment",
        name: "Implementation and Deployment",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "artifact",
            "data_object",
            "grouping",
            "junction",
            "path",
            "system_software",
            "technology_function",
            "technology_interaction",
            "technology_interface",
            "technology_process",
            "technology_service",
        ],
    },
    Viewpoint {
        id: "technology",
        name: "Technology",
        allowed_concepts: &[
            "artifact",
            "communication_network",
            "device",
            "grouping",
            "junction",
            "location",
            "node",
            "path",
            "system_software",
            "technology_collaboration",
            "technology_event",
            "technology_function",
            "technology_interaction",
            "technology_interface",
            "technology_process",
            "technology_service",
        ],
    },
    Viewpoint {
        id: "technology_usage",
        name: "Technology Usage",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_process",
            "artifact",
            "communication_network",
            "device",
            "grouping",
            "junction",
            "node",
            "path",
            "system_software",
            "technology_collaboration",
            "technology_event",
            "technology_function",
            "technology_interaction",
            "technology_interface",
            "technology_process",
            "technology_service",
        ],
    },
    Viewpoint {
        id: "information_structure",
        name: "Information Structure",
        allowed_concepts: &[
            "artifact",
            "business_object",
            "data_object",
            "grouping",
            "junction",
            "meaning",
            "representation",
        ],
    },
    Viewpoint {
        id: "service_realization",
        name: "Service Realization",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "business_actor",
            "business_collaboration",
            "business_event",
            "business_function",
            "business_interaction",
            "business_interface",
            "business_object",
            "business_process",
            "business_role",
            "business_service",
            "data_object",
            "grouping",
            "junction",
            "representation",
        ],
    },
    Viewpoint {
        id: "physical",
        name: "Physical",
        allowed_concepts: &[
            "communication_network",
            "device",
            "distribution_network",
            "equipment",
            "facility",
            "grouping",
            "junction",
            "location",
            "material",
            "node",
            "path",
        ],
    },
    Viewpoint {
        id: "stakeholder",
        name: "Stakeholder",
        allowed_concepts: &[
            "assessment",
            "driver",
            "goal",
            "grouping",
            "junction",
            "outcome",
            "stakeholder",
        ],
    },
    Viewpoint {
        id: "goal_realization",
        name: "Goal Realization",
        allowed_concepts: &[
            "constraint",
            "goal",
            "grouping",
            "junction",
            "outcome",
            "principle",
            "requirement",
        ],
    },
    Viewpoint {
        id: "requirements_realization",
        name: "Requirements Realization",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "artifact",
            "business_actor",
            "business_collaboration",
            "business_event",
            "business_function",
            "business_interaction",
            "business_interface",
            "business_object",
            "business_process",
            "business_role",
            "business_service",
            "capability",
            "communication_network",
            "constraint",
            "contract",
            "course_of_action",
            "data_object",
            "device",
            "goal",
            "grouping",
            "junction",
            "location",
            "meaning",
            "node",
            "outcome",
            "path",
            "principle",
            "product",
            "representation",
            "requirement",
            "resource",
            "system_software",
            "technology_collaboration",
            "technology_event",
            "technology_function",
            "technology_interaction",
            "technology_interface",
            "technology_process",
            "technology_service",
            "value",
            "value_stream",
        ],
    },
    Viewpoint {
        id: "motivation",
        name: "Motivation",
        allowed_concepts: &[
            "assessment",
            "constraint",
            "driver",
            "goal",
            "grouping",
            "junction",
            "meaning",
            "outcome",
            "principle",
            "requirement",
            "stakeholder",
            "value",
        ],
    },
    Viewpoint {
        id: "strategy",
        name: "Strategy",
        allowed_concepts: &[
            "capability",
            "course_of_action",
            "grouping",
            "junction",
            "outcome",
            "resource",
            "value_stream",
        ],
    },
    Viewpoint {
        id: "capability",
        name: "Capability Map",
        allowed_concepts: &["capability", "grouping", "junction", "outcome", "resource"],
    },
    Viewpoint {
        id: "value_stream",
        name: "Value Stream",
        allowed_concepts: &[
            "capability",
            "grouping",
            "junction",
            "outcome",
            "stakeholder",
            "value_stream",
        ],
    },
    Viewpoint {
        id: "outcome_realization",
        name: "Outcome Realization",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "artifact",
            "business_actor",
            "business_collaboration",
            "business_event",
            "business_function",
            "business_interaction",
            "business_interface",
            "business_object",
            "business_process",
            "business_role",
            "business_service",
            "capability",
            "communication_network",
            "contract",
            "data_object",
            "device",
            "grouping",
            "junction",
            "location",
            "meaning",
            "node",
            "outcome",
            "path",
            "product",
            "representation",
            "resource",
            "system_software",
            "technology_collaboration",
            "technology_event",
            "technology_function",
            "technology_interaction",
            "technology_interface",
            "technology_process",
            "technology_service",
            "value",
            "value_stream",
        ],
    },
    Viewpoint {
        id: "resource",
        name: "Resource Map",
        allowed_concepts: &[
            "capability",
            "grouping",
            "junction",
            "resource",
            "work_package",
        ],
    },
    Viewpoint {
        id: "project",
        name: "Project",
        allowed_concepts: &[
            "business_actor",
            "business_role",
            "deliverable",
            "goal",
            "grouping",
            "implementation_event",
            "junction",
            "outcome",
            "work_package",
        ],
    },
    Viewpoint {
        id: "migration",
        name: "Migration",
        allowed_concepts: &["gap", "grouping", "junction", "plateau"],
    },
    Viewpoint {
        id: "implementation_migration",
        name: "Implementation and Migration",
        allowed_concepts: &[
            "application_collaboration",
            "application_component",
            "application_event",
            "application_function",
            "application_interaction",
            "application_interface",
            "application_process",
            "application_service",
            "artifact",
            "business_actor",
            "business_collaboration",
            "business_event",
            "business_function",
            "business_interaction",
            "business_interface",
            "business_object",
            "business_process",
            "business_role",
            "business_service",
            "communication_network",
            "constraint",
            "contract",
            "data_object",
            "deliverable",
            "device",
            "gap",
            "goal",
            "grouping",
            "implementation_event",
            "junction",
            "location",
            "node",
            "path",
            "plateau",
            "product",
            "representation",
            "requirement",
            "system_software",
            "technology_collaboration",
            "technology_event",
            "technology_function",
            "technology_interaction",
            "technology_interface",
            "technology_process",
            "technology_service",
            "work_package",
        ],
    },
    Viewpoint {
        id: "layered",
        name: "Layered",
        allowed_concepts: &["grouping", "junction"],
    },
];

/// Authored conveyor viewpoint names the archimate-modeller skill maps seeded diagram keys to,
/// plus those carried by committed models under `docs/architecture/**`.
///
/// These are accepted alongside the registry ids and names because they are the documented
/// view names the skills tell a session to write to `meta.viewpoint`.
pub static AUTHORED_VIEWPOINTS: &[&str] = &[
    // `.claude/skills/archimate-modeller/SKILL.md` `### Viewpoints` mapping table.
    "Solution Concept",
    "Business Footprint",
    "Functional Decomposition",
    "Data",
    "Application Communication",
    "Implementation & Migration / Realization",
    "Implementation & Migration / Migration",
    "Implementation & Migration / Project",
    "Benefits",
    // `.claude/skills/archimate-modeller/SKILL.md` `### Viewpoints — strategy-architect keys`.
    "Stakeholder Map (Motivation)",
    "Goal (Motivation)",
    "Goal (Motivation) — drivers, assessments and goals with their outcomes",
    "Value Stream Map",
    // Committed `docs/architecture/m2/models/solution_concept.archimate.json` viewpoint.
    "Merqi content capability — application and business",
];

/// Normalise a `meta.viewpoint` value for comparison: trim and lower-case.
fn normalise(value: &str) -> String {
    value.trim().to_lowercase()
}

/// The standard viewpoint whose id or name matches `value` (normalised), when one does.
pub fn standard_viewpoint(value: &str) -> Option<&'static Viewpoint> {
    let needle = normalise(value);
    if needle.is_empty() {
        return None;
    }
    STANDARD_VIEWPOINTS
        .iter()
        .find(|viewpoint| normalise(viewpoint.id) == needle || normalise(viewpoint.name) == needle)
}

/// Whether `value` is a known ArchiMate viewpoint: a registry id, a registry name, or an
/// authored conveyor viewpoint name, ignoring case and surrounding whitespace.
pub fn is_known_viewpoint(value: &str) -> bool {
    if standard_viewpoint(value).is_some() {
        return true;
    }
    let needle = normalise(value);
    AUTHORED_VIEWPOINTS
        .iter()
        .any(|authored| normalise(authored) == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::archimate::PROFILE;
    use serde_json::Value;
    use std::collections::BTreeSet;

    /// The registry snapshot the catalogue is transcribed from. A change to either side is
    /// caught here rather than in a validation run over a live model.
    fn snapshot() -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/registry-viewpoints.json",
        );
        let raw = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
        serde_json::from_str(&raw).expect("the registry snapshot is JSON")
    }

    #[test]
    fn the_catalogue_carries_the_25_registry_viewpoints_verbatim() {
        let snapshot = snapshot();
        let views = snapshot["viewpoints"]
            .as_array()
            .expect("snapshot.viewpoints is an array");
        assert_eq!(STANDARD_VIEWPOINTS.len(), 25);
        assert_eq!(views.len(), STANDARD_VIEWPOINTS.len());
        for (entry, expected) in STANDARD_VIEWPOINTS.iter().zip(views) {
            assert_eq!(
                entry.id,
                expected["id"].as_str().expect("id"),
                "viewpoint id"
            );
            assert_eq!(
                entry.name,
                expected["name"].as_str().expect("name"),
                "viewpoint name for {}",
                entry.id
            );
            let concepts: Vec<&str> = expected["allowed_concepts"]
                .as_array()
                .expect("allowed_concepts is an array")
                .iter()
                .map(|concept| concept.as_str().expect("concept is a string"))
                .collect();
            assert_eq!(
                entry.allowed_concepts,
                concepts.as_slice(),
                "allowed_concepts for {}",
                entry.id
            );
        }
    }

    #[test]
    fn every_registry_viewpoint_is_unique_and_in_profile() {
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for viewpoint in STANDARD_VIEWPOINTS {
            assert!(ids.insert(viewpoint.id), "duplicate id {}", viewpoint.id);
            assert!(
                names.insert(viewpoint.name),
                "duplicate name {}",
                viewpoint.name
            );
            assert!(
                !viewpoint.allowed_concepts.is_empty(),
                "{} lists no allowed concepts",
                viewpoint.id
            );
            for concept in viewpoint.allowed_concepts {
                assert!(
                    PROFILE.has_element_kind(concept),
                    "{} names out-of-profile concept {concept:?}",
                    viewpoint.id
                );
            }
        }
    }

    #[test]
    fn ids_names_and_authored_names_are_known_after_normalisation() {
        for viewpoint in STANDARD_VIEWPOINTS {
            assert!(is_known_viewpoint(viewpoint.id), "id {}", viewpoint.id);
            assert!(
                is_known_viewpoint(viewpoint.name),
                "name {}",
                viewpoint.name
            );
        }
        for authored in AUTHORED_VIEWPOINTS {
            assert!(is_known_viewpoint(authored), "authored {authored}");
        }
        assert!(is_known_viewpoint("  Capability Map  "));
        assert!(is_known_viewpoint("CAPABILITY"));
        assert!(is_known_viewpoint("solution concept"));
        assert!(is_known_viewpoint("value stream map"));
        assert!(!is_known_viewpoint("Made Up Viewpoint"));
        assert!(!is_known_viewpoint(""));
        assert!(!is_known_viewpoint("   "));
    }
}
