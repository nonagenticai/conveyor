//! Profile validation — the checks `models.validate` runs in the worker (S08 §5.8).
//!
//! This module is pure: it takes a [`ModelSnapshot`], the [`Profile`] the model was created
//! against, and the governed assets the snapshot's elements claim to represent. The worker
//! resolves those assets in one query and passes the map in, so `conveyor-domain` stays free
//! of IO (CONTRACT §1).
//!
//! Findings are **sorted** before they leave here — by pointer, then code — so the same
//! snapshot always produces the same `model_validation_run.findings` document. The job's
//! dedupe key is the snapshot's content hash, so an unstable report would make "the same
//! graph produced a different verdict" possible.
//!
//! Write-time rejection and validation are deliberately different instruments. A `kind` the
//! profile does not contain is refused at the door with a `422`; everything that can only be
//! judged once the whole graph is in view — endpoints, containment, cycles, dangling view
//! connectors, asset links — is a finding here (slice trap 6: a full graph check must not
//! hold the model's row lock inside the mutation).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::{ModelSnapshot, SnapshotElement};
use crate::profile::{Language, Layer, Profile, RelationshipRule, archimate, viewpoints};

/// How a finding should be read. `Error` means the model is not publishable as-is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// A profile or integrity violation.
    Error,
    /// Legal but worth surfacing (a title that has drifted from its governed asset).
    Warning,
}

/// The stable finding vocabulary. The string form is what lands in `findings[].code`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingCode {
    /// The element or relationship kind is not in the model's profile.
    OutOfProfileKind,
    /// The relationship's ends violate the kind's rule.
    IllegalRelationshipEndpoints,
    /// The containment parent is missing or in a layer that may not contain the child.
    IllegalParent,
    /// The containment links form a cycle.
    ParentCycle,
    /// A relationship names an element the model does not hold.
    DanglingRelationship,
    /// A view connection names a relationship the model does not hold.
    ViewConnectionMissingRelationship,
    /// A view connection names an object that is not on its view.
    DanglingViewObject,
    /// A view object draws an element the model does not hold.
    ViewObjectMissingElement,
    /// A view object names a parent object that is not on its view.
    ViewObjectMissingParent,
    /// A drawn element kind is not a subject of the UML view's diagram family.
    DiagramElementNotInFamily,
    /// An ArchiMate view names a `meta.viewpoint` outside the viewpoint catalogue.
    UnknownViewpoint,
    /// An element names a governed asset that is not in the tenant.
    GovernedAssetMissing,
    /// An element's name has drifted from the governed asset's title.
    GovernedAssetTitleMismatch,
    /// A BPMN sequence or message flow names an element the model does not hold.
    /// conveyor#1577 rule `unresolved_endpoint`.
    UnresolvedEndpoint,
    /// A BPMN end event has no incoming sequence flow. conveyor#1577 rule `dead_end_event`.
    DeadEndEvent,
    /// A BPMN flow node has no sequence-flow path from any start event. conveyor#1577 rule
    /// `unreachable_node`.
    UnreachableNode,
    /// A BPMN sequence-flow cycle has no `loop_maximum` bound on a task or sub-process.
    /// conveyor#1577 rule `unbounded_loop`.
    UnboundedLoop,
    /// A BPMN exclusive, inclusive or event-based gateway offers two outgoing flows with the
    /// same outcome name. conveyor#1577 rule `duplicate_outcome_name`.
    DuplicateOutcomeName,
    /// A BPMN sequence or message flow names an endpoint that is in the model but is not a
    /// flow node (a pool or lane is a container, not a flow endpoint).
    FlowEndpointNotFlowNode,
}

impl FindingCode {
    /// The string stored in `findings[].code`.
    pub fn as_str(self) -> &'static str {
        match self {
            FindingCode::OutOfProfileKind => "out_of_profile_kind",
            FindingCode::IllegalRelationshipEndpoints => "illegal_relationship_endpoints",
            FindingCode::IllegalParent => "illegal_parent",
            FindingCode::ParentCycle => "parent_cycle",
            FindingCode::DanglingRelationship => "dangling_relationship",
            FindingCode::ViewConnectionMissingRelationship => {
                "view_connection_missing_relationship"
            }
            FindingCode::DanglingViewObject => "dangling_view_object",
            FindingCode::ViewObjectMissingElement => "view_object_missing_element",
            FindingCode::ViewObjectMissingParent => "view_object_missing_parent",
            FindingCode::DiagramElementNotInFamily => "diagram_element_not_in_family",
            FindingCode::UnknownViewpoint => "unknown_viewpoint",
            FindingCode::GovernedAssetMissing => "governed_asset_missing",
            FindingCode::GovernedAssetTitleMismatch => "governed_asset_title_mismatch",
            FindingCode::UnresolvedEndpoint => "unresolved_endpoint",
            FindingCode::DeadEndEvent => "dead_end_event",
            FindingCode::UnreachableNode => "unreachable_node",
            FindingCode::UnboundedLoop => "unbounded_loop",
            FindingCode::DuplicateOutcomeName => "duplicate_outcome_name",
            FindingCode::FlowEndpointNotFlowNode => "flow_endpoint_not_flow_node",
        }
    }
}

/// One thing wrong with a model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    /// What kind of problem this is.
    pub code: FindingCode,
    /// How serious it is.
    pub severity: Severity,
    /// The element the finding is about, when it is about one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<Uuid>,
    /// The relationship the finding is about, when it is about one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship_id: Option<Uuid>,
    /// A stable path into the snapshot, e.g. `/elements/<uuid>/kind`.
    pub pointer: String,
    /// A human sentence naming the offending value.
    pub message: String,
}

/// A governed asset an element may represent, resolved by the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GovernedAssetRef {
    /// `governed_asset.kind` — `requirement`, `principle` or `adr`.
    pub kind: String,
    /// `governed_asset.title`, which the element's name must still match.
    pub title: String,
}

/// Run every check. An empty result means the model is clean.
///
/// `assets` is keyed by `governed_asset.id`; the caller resolves every id named by an
/// element's `meta.governed_asset_id` in one in-tenant query. A referenced asset that is not
/// in the map is `governed_asset_missing` — the map is the in-tenant truth, so "absent" and
/// "belongs to another tenant" are the same answer.
pub fn check(
    snapshot: &ModelSnapshot,
    profile: &Profile,
    assets: &HashMap<Uuid, GovernedAssetRef>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut by_id: BTreeMap<Uuid, &SnapshotElement> = BTreeMap::new();
    for element in &snapshot.elements {
        by_id.insert(element.id, element);
    }

    let layer_of = |element: &SnapshotElement| -> Option<Layer> {
        profile.element(&element.kind).and_then(|entry| entry.layer)
    };

    check_elements(snapshot, profile, assets, &by_id, &layer_of, &mut findings);
    check_relationships(snapshot, profile, &by_id, &layer_of, &mut findings);
    check_views(snapshot, profile, &mut findings);
    if profile.language == Language::Bpmn {
        check_bpmn_flows(snapshot, &by_id, &mut findings);
    }

    // Deterministic output: two runs over the same graph produce the same document.
    findings.sort_by(|a, b| {
        a.pointer
            .cmp(&b.pointer)
            .then_with(|| a.code.as_str().cmp(b.code.as_str()))
    });
    findings
}

fn check_elements(
    snapshot: &ModelSnapshot,
    profile: &Profile,
    assets: &HashMap<Uuid, GovernedAssetRef>,
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    layer_of: &dyn Fn(&SnapshotElement) -> Option<Layer>,
    findings: &mut Vec<Finding>,
) {
    // Sorted so the cycle report below names the same element every run.
    let mut ids: Vec<Uuid> = snapshot.elements.iter().map(|e| e.id).collect();
    ids.sort_unstable();
    let parent_of: BTreeMap<Uuid, Option<Uuid>> = snapshot
        .elements
        .iter()
        .map(|element| (element.id, element.parent_element_id))
        .collect();

    for id in &ids {
        let element = by_id[id];

        if !profile.has_element_kind(&element.kind) {
            findings.push(Finding {
                code: FindingCode::OutOfProfileKind,
                severity: Severity::Error,
                element_id: Some(element.id),
                relationship_id: None,
                pointer: format!("/elements/{}/kind", element.id),
                message: format!(
                    "kind {:?} is not in profile {} — accepted kinds are listed in the ruleset",
                    element.kind, profile.ruleset
                ),
            });
        }

        if let Some(parent_id) = element.parent_element_id {
            match by_id.get(&parent_id) {
                None => findings.push(Finding {
                    code: FindingCode::IllegalParent,
                    severity: Severity::Error,
                    element_id: Some(element.id),
                    relationship_id: None,
                    pointer: format!("/elements/{}/parent_element_id", element.id),
                    message: format!("parent element {parent_id} is not in this model"),
                }),
                Some(parent) => {
                    // ArchiMate containment stays inside a layer; a composite groups anything.
                    if let (Some(child_layer), Some(parent_layer)) =
                        (layer_of(element), layer_of(parent))
                        && child_layer != parent_layer
                        && parent_layer != Layer::Composite
                    {
                        findings.push(Finding {
                            code: FindingCode::IllegalParent,
                            severity: Severity::Error,
                            element_id: Some(element.id),
                            relationship_id: None,
                            pointer: format!("/elements/{}/parent_element_id", element.id),
                            message: format!(
                                "a {} element may not be contained by a {} element",
                                child_layer.as_str(),
                                parent_layer.as_str()
                            ),
                        });
                    }
                }
            }
        }

        check_governed_asset(element, assets, findings);
    }

    report_cycles(&ids, &parent_of, findings);
}

/// Report each containment cycle exactly once, on its lowest id.
fn report_cycles(
    ids: &[Uuid],
    parent_of: &BTreeMap<Uuid, Option<Uuid>>,
    findings: &mut Vec<Finding>,
) {
    let mut reported: BTreeSet<Uuid> = BTreeSet::new();
    for id in ids {
        let mut path: Vec<Uuid> = Vec::new();
        let mut cursor = Some(*id);
        let mut repeated: Option<usize> = None;
        while let Some(current) = cursor {
            if let Some(position) = path.iter().position(|seen| *seen == current) {
                repeated = Some(position);
                break;
            }
            path.push(current);
            cursor = parent_of.get(&current).copied().flatten();
        }
        let Some(position) = repeated else { continue };
        let cycle: BTreeSet<Uuid> = path[position..].iter().copied().collect();
        let Some(first) = cycle.iter().next().copied() else {
            continue;
        };
        if reported.insert(first) {
            findings.push(Finding {
                code: FindingCode::ParentCycle,
                severity: Severity::Error,
                element_id: Some(first),
                relationship_id: None,
                pointer: format!("/elements/{first}/parent_element_id"),
                message: format!(
                    "{} element(s) form a containment cycle; the parent chain never terminates",
                    cycle.len()
                ),
            });
        }
    }
}

fn check_governed_asset(
    element: &SnapshotElement,
    assets: &HashMap<Uuid, GovernedAssetRef>,
    findings: &mut Vec<Finding>,
) {
    let Some(raw) = element
        .meta
        .get("governed_asset_id")
        .and_then(serde_json::Value::as_str)
    else {
        return;
    };
    let Ok(asset_id) = Uuid::parse_str(raw) else {
        findings.push(Finding {
            code: FindingCode::GovernedAssetMissing,
            severity: Severity::Error,
            element_id: Some(element.id),
            relationship_id: None,
            pointer: format!("/elements/{}/meta/governed_asset_id", element.id),
            message: format!("{raw:?} is not a uuid"),
        });
        return;
    };
    match assets.get(&asset_id) {
        None => findings.push(Finding {
            code: FindingCode::GovernedAssetMissing,
            severity: Severity::Error,
            element_id: Some(element.id),
            relationship_id: None,
            pointer: format!("/elements/{}/meta/governed_asset_id", element.id),
            message: format!("governed asset {asset_id} is not in this tenant"),
        }),
        Some(asset) if asset.title != element.name => findings.push(Finding {
            code: FindingCode::GovernedAssetTitleMismatch,
            severity: Severity::Warning,
            element_id: Some(element.id),
            relationship_id: None,
            pointer: format!("/elements/{}/name", element.id),
            message: format!(
                "element name {:?} no longer matches the {} asset's title {:?}",
                element.name, asset.kind, asset.title
            ),
        }),
        Some(_) => {}
    }
}

fn check_relationships(
    snapshot: &ModelSnapshot,
    profile: &Profile,
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    layer_of: &dyn Fn(&SnapshotElement) -> Option<Layer>,
    findings: &mut Vec<Finding>,
) {
    for relationship in &snapshot.relationships {
        let Some(entry) = profile.relationship(&relationship.kind) else {
            findings.push(Finding {
                code: FindingCode::OutOfProfileKind,
                severity: Severity::Error,
                element_id: None,
                relationship_id: Some(relationship.id),
                pointer: format!("/relationships/{}/kind", relationship.id),
                message: format!(
                    "relationship kind {:?} is not in profile {}",
                    relationship.kind, profile.ruleset
                ),
            });
            continue;
        };

        let source = by_id.get(&relationship.source_id).copied();
        let target = by_id.get(&relationship.target_id).copied();
        if source.is_none() || target.is_none() {
            let (missing, field) = if source.is_none() {
                (relationship.source_id, "source_id")
            } else {
                (relationship.target_id, "target_id")
            };
            // A BPMN sequence or message flow with a missing end is `unresolved_endpoint`'s
            // finding (one per bad end, naming the same field); do not report it twice.
            let bpmn_flow = profile.language == Language::Bpmn
                && matches!(relationship.kind.as_str(), "sequence_flow" | "message_flow");
            if !bpmn_flow {
                findings.push(Finding {
                    code: FindingCode::DanglingRelationship,
                    severity: Severity::Error,
                    element_id: None,
                    relationship_id: Some(relationship.id),
                    pointer: format!("/relationships/{}/{field}", relationship.id),
                    message: format!(
                        "element {missing} named by this relationship is not in the model"
                    ),
                });
            }
            continue;
        }
        let (source, target) = (source.expect("checked"), target.expect("checked"));

        let illegal = match entry.rule {
            RelationshipRule::Any => false,
            RelationshipRule::SameLayer => match (layer_of(source), layer_of(target)) {
                (Some(a), Some(b)) => a != b,
                // A UML kind has no layer; `SameLayer` is ArchiMate-only by construction.
                _ => false,
            },
            RelationshipRule::Kinds { sources, targets } => {
                sources.is_some_and(|allowed| !allowed.contains(&source.kind.as_str()))
                    || targets.is_some_and(|allowed| !allowed.contains(&target.kind.as_str()))
            }
            RelationshipRule::Matrix => {
                // Out-of-profile element kinds already carry their own finding; do not add a
                // second one for the edge.
                profile.has_element_kind(&source.kind)
                    && profile.has_element_kind(&target.kind)
                    && !archimate::relationship_allowed(
                        &relationship.kind,
                        &source.kind,
                        &target.kind,
                    )
            }
        };
        if illegal {
            findings.push(Finding {
                code: FindingCode::IllegalRelationshipEndpoints,
                severity: Severity::Error,
                element_id: None,
                relationship_id: Some(relationship.id),
                pointer: format!("/relationships/{}/kind", relationship.id),
                message: format!(
                    "{}:{} -> {}:{} is not a legal {} in {}",
                    source.kind,
                    source.id,
                    target.kind,
                    target.id,
                    relationship.kind,
                    profile.ruleset
                ),
            });
        }
    }
}

/// The documented drawn-element subjects of the eight UML diagram families
/// (`uml-modeller` SKILL `### Diagram families`), or `None` for an unknown family.
///
/// A UML `component` is a `Class` in the UML 2.5.1 metamodel, so a class diagram may draw
/// components. The package family's documented subject is "packages and their dependencies":
/// it carries no extra element kind beyond `package`, so classes are deliberately not admitted
/// there. The activity, state_machine and deployment families (2026-12-23) admit only the
/// constructs of their own UML package.
fn uml_family_element_kinds(diagram_kind: &str) -> Option<&'static [&'static str]> {
    match diagram_kind {
        "class" => Some(&["class", "interface", "enumeration", "datatype", "component"]),
        "package" => Some(&["package"]),
        "component" => Some(&["component", "interface"]),
        "use_case" => Some(&["actor", "use_case"]),
        "sequence" => Some(&["lifeline"]),
        "activity" => Some(&[
            "activity",
            "action",
            "initial_node",
            "final_node",
            "decision_node",
            "fork_node",
            "join_node",
        ]),
        "state_machine" => Some(&["state_machine", "state", "pseudostate", "final_state"]),
        "deployment" => Some(&["node", "device", "artifact", "deployment"]),
        _ => None,
    }
}

fn check_views(snapshot: &ModelSnapshot, profile: &Profile, findings: &mut Vec<Finding>) {
    let relationship_ids: BTreeSet<Uuid> = snapshot
        .relationships
        .iter()
        .map(|relationship| relationship.id)
        .collect();
    let element_kinds: BTreeMap<Uuid, &str> = snapshot
        .elements
        .iter()
        .map(|element| (element.id, element.kind.as_str()))
        .collect();

    for view in &snapshot.views {
        if !profile.has_view_kind(&view.kind) {
            findings.push(Finding {
                code: FindingCode::OutOfProfileKind,
                severity: Severity::Error,
                element_id: None,
                relationship_id: None,
                pointer: format!("/views/{}/kind", view.id),
                message: format!(
                    "view kind {:?} is not in profile {}",
                    view.kind, profile.ruleset
                ),
            });
        }
        if let Some(diagram) = view
            .meta
            .get("diagram_kind")
            .and_then(serde_json::Value::as_str)
            && !profile.has_diagram_kind(diagram)
        {
            findings.push(Finding {
                code: FindingCode::OutOfProfileKind,
                severity: Severity::Error,
                element_id: None,
                relationship_id: None,
                pointer: format!("/views/{}/meta/diagram_kind", view.id),
                message: format!(
                    "diagram kind {diagram:?} is not in profile {}",
                    profile.ruleset
                ),
            });
        }

        // An ArchiMate view's `meta.viewpoint`, when present and non-empty, must name a known
        // viewpoint (a registry id/name or an authored conveyor name). Presence is not required.
        if profile.language == Language::Archimate
            && matches!(view.kind.as_str(), "archimate_view" | "diagram")
            && let Some(viewpoint) = view
                .meta
                .get("viewpoint")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|viewpoint| !viewpoint.is_empty())
            && !viewpoints::is_known_viewpoint(viewpoint)
        {
            findings.push(Finding {
                code: FindingCode::UnknownViewpoint,
                severity: Severity::Error,
                element_id: None,
                relationship_id: None,
                pointer: format!("/views/{}/meta/viewpoint", view.id),
                message: format!(
                    "viewpoint {viewpoint:?} is not in the ArchiMate 3.2 viewpoint catalogue"
                ),
            });
        }

        let uml_family = (profile.language == Language::Uml)
            .then(|| {
                view.meta
                    .get("diagram_kind")
                    .and_then(serde_json::Value::as_str)
            })
            .flatten();

        let object_ids: BTreeSet<Uuid> = view.objects.iter().map(|object| object.id).collect();
        for object in &view.objects {
            if let Some(element_id) = object.element_id {
                match element_kinds.get(&element_id) {
                    None => findings.push(Finding {
                        code: FindingCode::ViewObjectMissingElement,
                        severity: Severity::Error,
                        element_id: None,
                        relationship_id: None,
                        pointer: format!("/views/{}/objects/{}/element_id", view.id, object.id),
                        message: format!(
                            "view object {} draws element {element_id}, which is not in the model",
                            object.id
                        ),
                    }),
                    Some(kind) => {
                        if let Some(diagram_kind) = uml_family
                            && let Some(allowed) = uml_family_element_kinds(diagram_kind)
                            && !allowed.contains(kind)
                        {
                            findings.push(Finding {
                                code: FindingCode::DiagramElementNotInFamily,
                                severity: Severity::Error,
                                element_id: Some(element_id),
                                relationship_id: None,
                                pointer: format!(
                                    "/views/{}/objects/{}/element_id",
                                    view.id, object.id
                                ),
                                message: format!(
                                    "{kind} element {element_id} is not a {diagram_kind} diagram \
                                     subject (allowed: {})",
                                    allowed.join(", ")
                                ),
                            });
                        }
                    }
                }
            }
            if let Some(parent_object_id) = object.parent_object_id
                && !object_ids.contains(&parent_object_id)
            {
                findings.push(Finding {
                    code: FindingCode::ViewObjectMissingParent,
                    severity: Severity::Error,
                    element_id: None,
                    relationship_id: None,
                    pointer: format!("/views/{}/objects/{}/parent_object_id", view.id, object.id),
                    message: format!(
                        "view object {} names parent object {parent_object_id}, which is not on \
                         this view",
                        object.id
                    ),
                });
            }
        }
        for connection in &view.connections {
            if let Some(relationship_id) = connection.relationship_id
                && !relationship_ids.contains(&relationship_id)
            {
                findings.push(Finding {
                    code: FindingCode::ViewConnectionMissingRelationship,
                    severity: Severity::Error,
                    element_id: None,
                    relationship_id: Some(relationship_id),
                    pointer: format!("/views/{}/connections/{}", view.id, connection.id),
                    message: format!(
                        "connection draws relationship {relationship_id}, which is not in the model"
                    ),
                });
            }
            for end in [connection.source_object_id, connection.target_object_id] {
                if !object_ids.contains(&end) {
                    findings.push(Finding {
                        code: FindingCode::DanglingViewObject,
                        severity: Severity::Error,
                        element_id: None,
                        relationship_id: None,
                        pointer: format!("/views/{}/connections/{}", view.id, connection.id),
                        message: format!(
                            "connection names object {end}, which is not on this view"
                        ),
                    });
                }
            }
        }
    }
}

/// The element kinds that participate in a BPMN flow graph. Pools and lanes are containers,
/// not flow nodes.
const FLOW_NODE_KINDS: &[&str] = &[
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
];

/// The gateway kinds whose outgoing flows are mutually exclusive outcomes.
const OUTCOME_GATEWAY_KINDS: &[&str] = &[
    "exclusive_gateway",
    "inclusive_gateway",
    "event_based_gateway",
];

fn is_flow_node(kind: &str) -> bool {
    FLOW_NODE_KINDS.contains(&kind)
}

/// conveyor#1577's flow-legality rules: they need the whole graph in view, so they are
/// findings rather than write-time refusals. A BPMN 2.0 gateway may omit its default flow, so
/// an unnamed outgoing flow is deliberately not a finding.
fn check_bpmn_flows(
    snapshot: &ModelSnapshot,
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    findings: &mut Vec<Finding>,
) {
    // The sequence-flow graph over flow nodes whose ends both resolve. `by_id` is a BTreeMap,
    // so every traversal and report below runs in id order.
    let mut edges: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
    for element in by_id.values() {
        if is_flow_node(&element.kind) {
            edges.entry(element.id).or_default();
        }
    }
    for relationship in &snapshot.relationships {
        if relationship.kind != "sequence_flow" {
            continue;
        }
        let (Some(source), Some(target)) = (
            by_id.get(&relationship.source_id),
            by_id.get(&relationship.target_id),
        ) else {
            continue;
        };
        if is_flow_node(&source.kind) && is_flow_node(&target.kind) {
            edges.entry(source.id).or_default().insert(target.id);
        }
    }

    check_unresolved_endpoints(snapshot, by_id, findings);
    check_flow_endpoint_kinds(snapshot, by_id, findings);
    check_dead_end_events(by_id, &edges, findings);
    check_unreachable_nodes(by_id, &edges, findings);
    check_unbounded_loops(by_id, &edges, findings);
    check_duplicate_outcome_names(snapshot, by_id, findings);
}

/// A sequence flow starts and ends at flow nodes; a message flow likewise, except that in a
/// BPMN 2.0 collaboration a message flow may join a `pool` (a participant, which may be a
/// black box with no flow nodes inside). A lane is never an endpoint of either flow. An end
/// that names no element at all is `unresolved_endpoint`'s finding, so it is skipped here; one
/// finding per bad end names the offending relationship end.
fn check_flow_endpoint_kinds(
    snapshot: &ModelSnapshot,
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    findings: &mut Vec<Finding>,
) {
    for relationship in &snapshot.relationships {
        if relationship.kind != "sequence_flow" && relationship.kind != "message_flow" {
            continue;
        }
        for (field, end) in [
            ("source_id", relationship.source_id),
            ("target_id", relationship.target_id),
        ] {
            let Some(element) = by_id.get(&end) else {
                continue;
            };
            if is_flow_node(&element.kind) {
                continue;
            }
            if relationship.kind == "message_flow" && element.kind == "pool" {
                continue;
            }
            findings.push(Finding {
                code: FindingCode::FlowEndpointNotFlowNode,
                severity: Severity::Error,
                element_id: None,
                relationship_id: Some(relationship.id),
                pointer: format!("/relationships/{}/{field}", relationship.id),
                message: format!(
                    "{} {field} {} is a {}, not a flow node",
                    relationship.kind, element.id, element.kind
                ),
            });
        }
    }
}

/// A sequence or message flow whose source or target is not an element in this snapshot is
/// `unresolved_endpoint`, one finding per bad end.
fn check_unresolved_endpoints(
    snapshot: &ModelSnapshot,
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    findings: &mut Vec<Finding>,
) {
    for relationship in &snapshot.relationships {
        if relationship.kind != "sequence_flow" && relationship.kind != "message_flow" {
            continue;
        }
        for (field, end) in [
            ("source_id", relationship.source_id),
            ("target_id", relationship.target_id),
        ] {
            if by_id.contains_key(&end) {
                continue;
            }
            findings.push(Finding {
                code: FindingCode::UnresolvedEndpoint,
                severity: Severity::Error,
                element_id: None,
                relationship_id: Some(relationship.id),
                pointer: format!("/relationships/{}/{field}", relationship.id),
                message: format!(
                    "{} {field} {end} is not an element in this model",
                    relationship.kind
                ),
            });
        }
    }
}

/// An end event that no sequence flow enters is a `dead_end_event`.
fn check_dead_end_events(
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    edges: &BTreeMap<Uuid, BTreeSet<Uuid>>,
    findings: &mut Vec<Finding>,
) {
    let mut entered: BTreeSet<Uuid> = BTreeSet::new();
    for targets in edges.values() {
        entered.extend(targets.iter().copied());
    }
    for element in by_id.values() {
        if element.kind == "end_event" && !entered.contains(&element.id) {
            findings.push(Finding {
                code: FindingCode::DeadEndEvent,
                severity: Severity::Error,
                element_id: Some(element.id),
                relationship_id: None,
                pointer: format!("/elements/{}/kind", element.id),
                message: "end event has no incoming sequence flow".to_owned(),
            });
        }
    }
}

/// Every flow node that no start event can sequence-reach is `unreachable_node`. Start and end
/// events are the exceptions: a start has no predecessor by definition, and a dead end event is
/// the `dead_end_event` rule's finding.
fn check_unreachable_nodes(
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    edges: &BTreeMap<Uuid, BTreeSet<Uuid>>,
    findings: &mut Vec<Finding>,
) {
    let mut reached: BTreeSet<Uuid> = BTreeSet::new();
    let mut stack: Vec<Uuid> = by_id
        .values()
        .filter(|element| element.kind == "start_event")
        .map(|element| element.id)
        .collect();
    while let Some(id) = stack.pop() {
        if !reached.insert(id) {
            continue;
        }
        if let Some(targets) = edges.get(&id) {
            stack.extend(targets.iter().copied());
        }
    }

    for element in by_id.values() {
        if !is_flow_node(&element.kind)
            || element.kind == "start_event"
            || element.kind == "end_event"
            || reached.contains(&element.id)
        {
            continue;
        }
        findings.push(Finding {
            code: FindingCode::UnreachableNode,
            severity: Severity::Error,
            element_id: Some(element.id),
            relationship_id: None,
            pointer: format!("/elements/{}/kind", element.id),
            message: format!(
                "{} {:?} has no sequence-flow path from any start event",
                element.kind, element.name
            ),
        });
    }
}

/// A sequence-flow cycle is `unbounded_loop` unless one of its tasks or sub-processes carries
/// `meta.loop_maximum` as an integer >= 1. One finding per cycle, on its lowest element id.
fn check_unbounded_loops(
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    edges: &BTreeMap<Uuid, BTreeSet<Uuid>>,
    findings: &mut Vec<Finding>,
) {
    // Kosaraju: the DFS finishing order of the flow graph, then one component per root in
    // reverse finishing order over the transposed graph. Both passes are iterative so a deep
    // chain cannot overflow the stack.
    let mut finish_order: Vec<Uuid> = Vec::with_capacity(edges.len());
    let mut visited: BTreeSet<Uuid> = BTreeSet::new();
    for root in edges.keys().copied() {
        if visited.contains(&root) {
            continue;
        }
        let mut stack: Vec<(Uuid, bool)> = vec![(root, false)];
        while let Some((node, expanded)) = stack.pop() {
            if expanded {
                finish_order.push(node);
                continue;
            }
            if !visited.insert(node) {
                continue;
            }
            stack.push((node, true));
            if let Some(targets) = edges.get(&node) {
                for target in targets.iter().rev() {
                    if !visited.contains(target) {
                        stack.push((*target, false));
                    }
                }
            }
        }
    }

    let mut incoming: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
    for node in edges.keys() {
        incoming.entry(*node).or_default();
    }
    for (source, targets) in edges {
        for target in targets {
            incoming.entry(*target).or_default().insert(*source);
        }
    }

    let mut assigned: BTreeSet<Uuid> = BTreeSet::new();
    for root in finish_order.iter().rev().copied() {
        if !assigned.insert(root) {
            continue;
        }
        let mut component: BTreeSet<Uuid> = BTreeSet::from([root]);
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            let Some(sources) = incoming.get(&node) else {
                continue;
            };
            for source in sources {
                if assigned.insert(*source) {
                    component.insert(*source);
                    stack.push(*source);
                }
            }
        }

        let has_self_loop = |id: &Uuid| edges.get(id).is_some_and(|targets| targets.contains(id));
        let is_cycle = component.len() > 1 || component.iter().any(has_self_loop);
        if !is_cycle {
            continue;
        }
        let bounded = component.iter().any(|id| {
            let element = by_id[id];
            matches!(element.kind.as_str(), "task" | "sub_process")
                && element
                    .meta
                    .get("loop_maximum")
                    .and_then(serde_json::Value::as_u64)
                    .is_some_and(|maximum| maximum >= 1)
        });
        if bounded {
            continue;
        }
        let lowest = *component.iter().next().expect("component is non-empty");
        findings.push(Finding {
            code: FindingCode::UnboundedLoop,
            severity: Severity::Error,
            element_id: Some(lowest),
            relationship_id: None,
            pointer: format!("/elements/{lowest}/kind"),
            message: format!(
                "{} flow node(s) form a sequence-flow cycle with no loop_maximum bound",
                component.len()
            ),
        });
    }
}

/// Two outgoing flows of one exclusive, inclusive or event-based gateway that share a
/// non-blank `meta.name` are `duplicate_outcome_name`; each flow after the first (by
/// relationship id) gets one finding.
fn check_duplicate_outcome_names(
    snapshot: &ModelSnapshot,
    by_id: &BTreeMap<Uuid, &SnapshotElement>,
    findings: &mut Vec<Finding>,
) {
    for gateway in by_id.values() {
        if !OUTCOME_GATEWAY_KINDS.contains(&gateway.kind.as_str()) {
            continue;
        }
        let mut outcomes: Vec<(&str, Uuid)> = snapshot
            .relationships
            .iter()
            .filter(|relationship| {
                relationship.kind == "sequence_flow" && relationship.source_id == gateway.id
            })
            .filter_map(|relationship| {
                let name = relationship
                    .meta
                    .get("name")
                    .and_then(serde_json::Value::as_str)?
                    .trim();
                (!name.is_empty()).then_some((name, relationship.id))
            })
            .collect();
        outcomes.sort_unstable_by_key(|(_, id)| *id);

        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for (name, flow_id) in outcomes {
            if seen.insert(name) {
                continue;
            }
            findings.push(Finding {
                code: FindingCode::DuplicateOutcomeName,
                severity: Severity::Error,
                element_id: None,
                relationship_id: Some(flow_id),
                pointer: format!("/relationships/{flow_id}/meta/name"),
                message: format!(
                    "gateway {} already offers an outgoing flow named {name:?}",
                    gateway.id
                ),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        ModelSnapshot, SnapshotConnection, SnapshotModel, SnapshotObject, SnapshotRelationship,
        SnapshotView,
    };
    use crate::profile::{archimate, uml};
    use serde_json::json;

    fn element(kind: &str, id: Uuid, name: &str) -> SnapshotElement {
        SnapshotElement {
            id,
            kind: kind.to_owned(),
            name: name.to_owned(),
            documentation: String::new(),
            parent_element_id: None,
            meta: json!({}),
        }
    }

    fn snapshot(elements: Vec<SnapshotElement>) -> ModelSnapshot {
        ModelSnapshot {
            model: SnapshotModel {
                id: Uuid::now_v7(),
                language: "archimate".to_owned(),
                language_version: "3.2".to_owned(),
                title: "Model".to_owned(),
                description: String::new(),
                meta: json!({}),
            },
            elements,
            relationships: Vec::new(),
            views: Vec::new(),
        }
    }

    fn codes(findings: &[Finding]) -> Vec<&'static str> {
        findings.iter().map(|f| f.code.as_str()).collect()
    }

    fn empty_view(id: Uuid, kind: &str, meta: serde_json::Value) -> SnapshotView {
        SnapshotView {
            id,
            kind: kind.to_owned(),
            name: "View".to_owned(),
            meta,
            objects: Vec::new(),
            connections: Vec::new(),
        }
    }

    fn view_object(
        id: Uuid,
        element_id: Option<Uuid>,
        parent_object_id: Option<Uuid>,
        position: f64,
    ) -> SnapshotObject {
        SnapshotObject {
            id,
            element_id,
            parent_object_id,
            kind: "element".to_owned(),
            bounds: json!({"x":0,"y":0,"w":180,"h":90}),
            style: json!({}),
            label: None,
            position,
        }
    }

    fn view_connection(
        id: Uuid,
        relationship_id: Option<Uuid>,
        source_object_id: Uuid,
        target_object_id: Uuid,
    ) -> SnapshotConnection {
        SnapshotConnection {
            id,
            relationship_id,
            source_object_id,
            target_object_id,
            bendpoints: json!([]),
            style: json!({}),
        }
    }

    #[test]
    fn a_clean_model_has_no_findings() {
        let mut snapshot = snapshot(vec![
            element("application_component", Uuid::now_v7(), "API"),
            element("application_service", Uuid::now_v7(), "Serve"),
        ]);
        let (source, target) = (snapshot.elements[0].id, snapshot.elements[1].id);
        snapshot.relationships.push(SnapshotRelationship {
            id: Uuid::now_v7(),
            kind: "serving".to_owned(),
            source_id: source,
            target_id: target,
            meta: json!({}),
        });
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert!(findings.is_empty(), "unexpected findings: {findings:?}");
    }

    #[test]
    fn an_out_of_profile_kind_is_reported_by_name() {
        let snapshot = snapshot(vec![element("widget", Uuid::now_v7(), "X")]);
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert_eq!(codes(&findings), vec!["out_of_profile_kind"]);
        assert!(findings[0].message.contains("widget"));
    }

    #[test]
    fn a_cross_layer_composition_is_an_illegal_endpoint() {
        let mut snapshot = snapshot(vec![
            element("business_actor", Uuid::now_v7(), "Customer"),
            element("node", Uuid::now_v7(), "Server"),
        ]);
        let (a, b) = (snapshot.elements[0].id, snapshot.elements[1].id);
        snapshot.relationships.push(SnapshotRelationship {
            id: Uuid::now_v7(),
            kind: "composition".to_owned(),
            source_id: a,
            target_id: b,
            meta: json!({}),
        });
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert_eq!(codes(&findings), vec!["illegal_relationship_endpoints"]);
    }

    #[test]
    fn a_plateau_aggregates_architecture_elements_and_sub_plateaus() {
        let mut snapshot = snapshot(vec![
            element("plateau", Uuid::now_v7(), "Target plateau"),
            element("plateau", Uuid::now_v7(), "Tranche sub-plateau"),
            element("capability", Uuid::now_v7(), "Capability"),
            element("business_service", Uuid::now_v7(), "Business service"),
        ]);
        let plateau = snapshot.elements[0].id;
        let target_ids: Vec<Uuid> = snapshot.elements[1..].iter().map(|e| e.id).collect();
        for target_id in target_ids {
            snapshot.relationships.push(SnapshotRelationship {
                id: Uuid::now_v7(),
                kind: "aggregation".to_owned(),
                source_id: plateau,
                target_id,
                meta: json!({}),
            });
        }
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert!(findings.is_empty(), "unexpected findings: {findings:?}");
    }

    #[test]
    fn a_plateau_aggregation_of_an_implementation_element_is_illegal() {
        let mut snapshot = snapshot(vec![
            element("plateau", Uuid::now_v7(), "Target plateau"),
            element("implementation_event", Uuid::now_v7(), "Go-live transition"),
            element("work_package", Uuid::now_v7(), "Work package"),
            element("deliverable", Uuid::now_v7(), "Deliverable"),
        ]);
        let plateau = snapshot.elements[0].id;
        let target_ids: Vec<Uuid> = snapshot.elements[1..].iter().map(|e| e.id).collect();
        for target_id in target_ids {
            snapshot.relationships.push(SnapshotRelationship {
                id: Uuid::now_v7(),
                kind: "aggregation".to_owned(),
                source_id: plateau,
                target_id,
                meta: json!({}),
            });
        }
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert_eq!(
            codes(&findings),
            vec![
                "illegal_relationship_endpoints",
                "illegal_relationship_endpoints",
                "illegal_relationship_endpoints"
            ]
        );
    }

    #[test]
    fn a_matrix_legal_relationship_across_layers_is_legal() {
        let mut snapshot = snapshot(vec![
            element("application_service", Uuid::now_v7(), "QuoteApi"),
            element("business_service", Uuid::now_v7(), "Quote"),
        ]);
        let (a, b) = (snapshot.elements[0].id, snapshot.elements[1].id);
        snapshot.relationships.push(SnapshotRelationship {
            id: Uuid::now_v7(),
            kind: "realization".to_owned(),
            source_id: a,
            target_id: b,
            meta: json!({}),
        });
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert!(findings.is_empty(), "unexpected findings: {findings:?}");
    }

    #[test]
    fn a_dangling_relationship_names_its_own_id() {
        let mut snapshot = snapshot(vec![element("node", Uuid::now_v7(), "Server")]);
        let relationship_id = Uuid::now_v7();
        snapshot.relationships.push(SnapshotRelationship {
            id: relationship_id,
            kind: "serving".to_owned(),
            source_id: snapshot.elements[0].id,
            target_id: Uuid::now_v7(),
            meta: json!({}),
        });
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert_eq!(codes(&findings), vec!["dangling_relationship"]);
        assert_eq!(findings[0].relationship_id, Some(relationship_id));
    }

    #[test]
    fn a_containment_cycle_is_reported_once_on_its_lowest_id() {
        let a = Uuid::now_v7();
        let b = Uuid::now_v7();
        let mut first = element("node", a, "A");
        let mut second = element("node", b, "B");
        first.parent_element_id = Some(b);
        second.parent_element_id = Some(a);
        let snapshot = snapshot(vec![first, second]);
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        let cycles: Vec<&Finding> = findings
            .iter()
            .filter(|f| f.code == FindingCode::ParentCycle)
            .collect();
        assert_eq!(cycles.len(), 1, "{findings:?}");
        let expected = if a < b { a } else { b };
        assert_eq!(cycles[0].element_id, Some(expected));
    }

    #[test]
    fn a_cross_layer_parent_is_illegal_unless_the_parent_is_composite() {
        let child = element("application_component", Uuid::now_v7(), "API");
        let parent = element("node", Uuid::now_v7(), "Server");

        let mut nested = child.clone();
        nested.parent_element_id = Some(parent.id);
        let illegal = snapshot(vec![nested, parent.clone()]);
        let findings = check(&illegal, &archimate::PROFILE, &HashMap::new());
        assert_eq!(codes(&findings), vec!["illegal_parent"]);

        let grouping = element("grouping", Uuid::now_v7(), "Everything");
        let mut nested = child;
        nested.parent_element_id = Some(grouping.id);
        let legal = snapshot(vec![nested, grouping]);
        let findings = check(&legal, &archimate::PROFILE, &HashMap::new());
        assert!(findings.is_empty(), "unexpected findings: {findings:?}");
    }

    #[test]
    fn a_view_connection_without_its_relationship_is_reported() {
        let element_id = Uuid::now_v7();
        let mut snapshot = snapshot(vec![element("node", element_id, "Server")]);
        let view_id = Uuid::now_v7();
        let object_id = Uuid::now_v7();
        let missing_relationship = Uuid::now_v7();
        snapshot.views.push(SnapshotView {
            id: view_id,
            kind: "archimate_view".to_owned(),
            name: "V".to_owned(),
            meta: json!({}),
            objects: vec![SnapshotObject {
                id: object_id,
                element_id: Some(element_id),
                parent_object_id: None,
                kind: "element".to_owned(),
                bounds: json!({"x":0,"y":0,"w":180,"h":90}),
                style: json!({}),
                label: None,
                position: 0.0,
            }],
            connections: vec![SnapshotConnection {
                id: Uuid::now_v7(),
                relationship_id: Some(missing_relationship),
                source_object_id: object_id,
                target_object_id: object_id,
                bendpoints: json!([]),
                style: json!({}),
            }],
        });
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert!(
            codes(&findings).contains(&"view_connection_missing_relationship"),
            "{findings:?}"
        );
    }

    #[test]
    fn a_governed_asset_element_is_checked_against_the_tenant() {
        let asset_id = Uuid::now_v7();
        let mut element = element("requirement", Uuid::now_v7(), "Fast");
        element.meta = json!({ "governed_asset_id": asset_id.to_string() });
        let snapshot = snapshot(vec![element]);

        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert_eq!(codes(&findings), vec!["governed_asset_missing"]);

        let mut assets = HashMap::new();
        assets.insert(
            asset_id,
            GovernedAssetRef {
                kind: "requirement".to_owned(),
                title: "Slow".to_owned(),
            },
        );
        let findings = check(&snapshot, &archimate::PROFILE, &assets);
        assert_eq!(codes(&findings), vec!["governed_asset_title_mismatch"]);
        assert_eq!(findings[0].severity, Severity::Warning);

        assets.insert(
            asset_id,
            GovernedAssetRef {
                kind: "requirement".to_owned(),
                title: "Fast".to_owned(),
            },
        );
        assert!(check(&snapshot, &archimate::PROFILE, &assets).is_empty());
    }

    #[test]
    fn findings_are_sorted_so_two_runs_agree() {
        // Three kinds outside the ArchiMate profile, so each element yields exactly one
        // out_of_profile_kind finding for the ordering assertion.
        let mut snapshot = snapshot(vec![
            element("widget", Uuid::now_v7(), "A"),
            element("gadget", Uuid::now_v7(), "B"),
            element("sprocket", Uuid::now_v7(), "C"),
        ]);
        snapshot.normalize();
        let first = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        let mut reordered = snapshot.clone();
        reordered.elements.reverse();
        reordered.normalize();
        let second = check(&reordered, &archimate::PROFILE, &HashMap::new());
        assert_eq!(first, second);
        assert_eq!(first.len(), 3);
    }

    #[test]
    fn view_objects_and_connections_must_resolve_within_the_model_and_view() {
        let element_id = Uuid::now_v7();
        let missing_element = Uuid::now_v7();
        let missing_parent = Uuid::now_v7();
        let missing_relationship = Uuid::now_v7();
        let missing_end = Uuid::now_v7();
        let (object_a, object_b, object_c) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let (connection_relationship, connection_object) = (Uuid::now_v7(), Uuid::now_v7());
        let view_id = Uuid::now_v7();
        let mut snapshot = snapshot(vec![element("node", element_id, "Server")]);
        snapshot.views.push(SnapshotView {
            id: view_id,
            kind: "archimate_view".to_owned(),
            name: "V".to_owned(),
            meta: json!({}),
            objects: vec![
                view_object(object_a, Some(element_id), None, 0.0),
                view_object(object_b, Some(missing_element), None, 1.0),
                view_object(object_c, None, Some(missing_parent), 2.0),
            ],
            connections: vec![
                view_connection(
                    connection_relationship,
                    Some(missing_relationship),
                    object_a,
                    object_b,
                ),
                view_connection(connection_object, None, object_a, missing_end),
            ],
        });

        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        let found = codes(&findings);
        assert!(
            found.contains(&"view_object_missing_element"),
            "a view object drawing an absent element is a finding: {findings:?}"
        );
        assert!(
            found.contains(&"view_object_missing_parent"),
            "a view object naming an absent parent is a finding: {findings:?}"
        );
        assert!(
            found.contains(&"view_connection_missing_relationship"),
            "a connection drawing an absent relationship is a finding: {findings:?}"
        );
        assert!(
            found.contains(&"dangling_view_object"),
            "a connection ending at an absent view object is a finding: {findings:?}"
        );

        let missing = findings
            .iter()
            .find(|finding| finding.code == FindingCode::ViewObjectMissingElement)
            .expect("view_object_missing_element");
        assert_eq!(
            missing.pointer,
            format!("/views/{view_id}/objects/{object_b}/element_id")
        );
        assert!(missing.message.contains(&missing_element.to_string()));

        let parent = findings
            .iter()
            .find(|finding| finding.code == FindingCode::ViewObjectMissingParent)
            .expect("view_object_missing_parent");
        assert_eq!(
            parent.pointer,
            format!("/views/{view_id}/objects/{object_c}/parent_object_id")
        );
        assert!(parent.message.contains(&missing_parent.to_string()));

        let relationship = findings
            .iter()
            .find(|finding| finding.code == FindingCode::ViewConnectionMissingRelationship)
            .expect("view_connection_missing_relationship");
        assert_eq!(
            relationship.pointer,
            format!("/views/{view_id}/connections/{connection_relationship}")
        );
        assert_eq!(relationship.relationship_id, Some(missing_relationship));

        let dangling = findings
            .iter()
            .find(|finding| finding.code == FindingCode::DanglingViewObject)
            .expect("dangling_view_object");
        assert_eq!(
            dangling.pointer,
            format!("/views/{view_id}/connections/{connection_object}")
        );
    }

    #[test]
    fn a_uml_diagram_family_draws_only_its_documented_element_kinds() {
        let families: [(&str, &[&str], &str); 8] = [
            (
                "class",
                &["class", "interface", "enumeration", "datatype", "component"],
                "package",
            ),
            ("package", &["package"], "class"),
            ("component", &["component", "interface"], "use_case"),
            ("use_case", &["actor", "use_case"], "lifeline"),
            ("sequence", &["lifeline"], "class"),
            (
                "activity",
                &[
                    "activity",
                    "action",
                    "initial_node",
                    "final_node",
                    "decision_node",
                    "fork_node",
                    "join_node",
                ],
                "node",
            ),
            (
                "state_machine",
                &["state_machine", "state", "pseudostate", "final_state"],
                "class",
            ),
            (
                "deployment",
                &["node", "device", "artifact", "deployment"],
                "actor",
            ),
        ];

        for (diagram_kind, allowed, disallowed) in families {
            let elements: Vec<SnapshotElement> = allowed
                .iter()
                .copied()
                .map(|kind| element(kind, Uuid::now_v7(), kind))
                .collect();
            let allowed_ids: Vec<Uuid> = elements.iter().map(|entry| entry.id).collect();

            let mut legal = snapshot(elements.clone());
            legal.model.language = "uml".to_owned();
            legal.model.language_version = "2.5.1".to_owned();
            let legal_view = Uuid::now_v7();
            legal.views.push(SnapshotView {
                id: legal_view,
                kind: "uml_diagram".to_owned(),
                name: format!("{diagram_kind} view"),
                meta: json!({"diagram_kind": diagram_kind}),
                objects: allowed_ids
                    .iter()
                    .enumerate()
                    .map(|(position, element_id)| {
                        view_object(Uuid::now_v7(), Some(*element_id), None, position as f64)
                    })
                    .collect(),
                connections: Vec::new(),
            });
            let findings = check(&legal, &uml::PROFILE, &HashMap::new());
            assert!(
                findings.is_empty(),
                "{diagram_kind} draws its documented subjects: {findings:?}"
            );

            let stranger = element(disallowed, Uuid::now_v7(), "Stranger");
            let stranger_id = stranger.id;
            let mut wrong_elements = elements;
            wrong_elements.push(stranger);
            let mut wrong = snapshot(wrong_elements);
            wrong.model.language = "uml".to_owned();
            wrong.model.language_version = "2.5.1".to_owned();
            let wrong_view = Uuid::now_v7();
            let stranger_object = Uuid::now_v7();
            wrong.views.push(SnapshotView {
                id: wrong_view,
                kind: "uml_diagram".to_owned(),
                name: format!("{diagram_kind} view"),
                meta: json!({"diagram_kind": diagram_kind}),
                objects: vec![
                    view_object(Uuid::now_v7(), Some(allowed_ids[0]), None, 0.0),
                    view_object(stranger_object, Some(stranger_id), None, 1.0),
                ],
                connections: Vec::new(),
            });
            let findings = check(&wrong, &uml::PROFILE, &HashMap::new());
            let finding = findings
                .iter()
                .find(|finding| finding.code == FindingCode::DiagramElementNotInFamily)
                .unwrap_or_else(|| {
                    panic!("{diagram_kind} must refuse a {disallowed} element: {findings:?}")
                });
            assert_eq!(finding.element_id, Some(stranger_id));
            assert_eq!(
                finding.pointer,
                format!("/views/{wrong_view}/objects/{stranger_object}/element_id")
            );
            assert!(finding.message.contains(disallowed));
        }
    }

    #[test]
    fn an_archimate_viewpoint_must_be_in_the_catalogue() {
        let known = [
            "Capability Map",
            "capability",
            "Solution Concept",
            "Merqi content capability — application and business",
            "  motivation  ",
            "Stakeholder Map (Motivation)",
            "Goal (Motivation)",
            "Value Stream Map",
            "Implementation & Migration / Realization",
            "Implementation and Migration",
        ];
        let mut snapshot = snapshot(Vec::new());
        for viewpoint in known {
            snapshot.views.push(empty_view(
                Uuid::now_v7(),
                "archimate_view",
                json!({"viewpoint": viewpoint, "metamodel": "ArchiMate 3.2"}),
            ));
        }
        // Absence of `meta.viewpoint` is not required to be a finding.
        snapshot
            .views
            .push(empty_view(Uuid::now_v7(), "archimate_view", json!({})));
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert!(
            findings.is_empty(),
            "known viewpoints and an absent viewpoint must pass: {findings:?}"
        );

        let bad_view = Uuid::now_v7();
        snapshot.views.push(empty_view(
            bad_view,
            "archimate_view",
            json!({"viewpoint": "Made Up Viewpoint", "metamodel": "ArchiMate 3.2"}),
        ));
        let findings = check(&snapshot, &archimate::PROFILE, &HashMap::new());
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].code, FindingCode::UnknownViewpoint);
        assert_eq!(
            findings[0].pointer,
            format!("/views/{bad_view}/meta/viewpoint")
        );
        assert!(findings[0].message.contains("Made Up Viewpoint"));
    }
}
