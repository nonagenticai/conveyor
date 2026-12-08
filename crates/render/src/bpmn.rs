#![forbid(unsafe_code)]
//! BPMN 2.0 XML export (slice A5 of conveyor#1692).
//!
//! # What this codec is
//!
//! A transport adapter between a [`ModelSnapshot`] and the OMG BPMN 2.0 `definitions`
//! document. It is a scoped subset — a process holding flow nodes, a lane set and the two flow
//! kinds — and it is deliberately **not** a claim of BPMN schema validity or of executable
//! semantics. The procedure draft remains the executable home (`docs/SPEC_V2.md` D53/D63).
//!
//! What it guarantees:
//!
//! 1. every in-profile flow node, pool/lane and flow appears **exactly once**, with an XML id;
//! 2. elements are written in id order and relationships in id order, so the same snapshot
//!    always produces the same bytes;
//! 3. every construct the export cannot carry is **reported** in [`BpmnExport::unsupported`],
//!    never dropped in silence and never a reason to refuse the document;
//! 4. a flow is written even when an endpoint does not resolve — the export mirrors the graph
//!    and the validator reports the dangling end.
//!
//! # Ids
//!
//! An `xs:ID` may not begin with a digit and a UUID usually does, so every id is prefixed:
//! `e_` element, `r_` relationship.
//!
//! # Reported, never dropped
//!
//! One skipped construct is one `"{construct}|{id}|{reason}"` note: the action layer splits it
//! back into the shared `unsupported[]` wire shape. Neither a construct slug nor an
//! `e_…`/`r_…` id may contain `|`, so the split is unambiguous.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::model::{ModelSnapshot, SnapshotElement, SnapshotRelationship};
use conveyor_domain::profile::{Language, for_language};
use quick_xml::escape::escape;
use serde_json::Value;
use uuid::Uuid;

use crate::RenderError;

/// The BPMN 2.0 model namespace.
pub const BPMN_NS: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
/// The target namespace every exported document declares.
pub const TARGET_NAMESPACE: &str = "https://conveyor.nonagentic.ai/bpmn";
/// The `exporter` stamp every exported document carries.
pub const EXPORTER: &str = "conveyor";

/// Flow-node kind → the BPMN element name.
const FLOW_NODE_TYPES: &[(&str, &str)] = &[
    ("task", "bpmn:task"),
    ("sub_process", "bpmn:subProcess"),
    ("exclusive_gateway", "bpmn:exclusiveGateway"),
    ("inclusive_gateway", "bpmn:inclusiveGateway"),
    ("parallel_gateway", "bpmn:parallelGateway"),
    ("event_based_gateway", "bpmn:eventBasedGateway"),
    ("start_event", "bpmn:startEvent"),
    ("end_event", "bpmn:endEvent"),
    ("intermediate_catch_event", "bpmn:intermediateCatchEvent"),
    ("intermediate_throw_event", "bpmn:intermediateThrowEvent"),
];

/// The element kinds that become one `<bpmn:lane>` in the single lane set.
const LANE_KINDS: &[&str] = &["pool", "lane"];

/// An exported document and everything that could not be said in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BpmnExport {
    /// The XML document, UTF-8.
    pub xml: String,
    /// Constructs omitted, one `"{construct}|{id}|{reason}"` note each.
    pub unsupported: Vec<String>,
}

/// The BPMN element name for a flow-node kind, when the kind is a flow node.
fn flow_node_type(kind: &str) -> Option<&'static str> {
    FLOW_NODE_TYPES
        .iter()
        .find(|(name, _)| *name == kind)
        .map(|(_, bpmn)| *bpmn)
}

/// One unsupported note in the documented `"{construct}|{id}|{reason}"` shape.
fn note(construct: &str, id: &str, reason: &str) -> String {
    format!("{construct}|{id}|{reason}")
}

/// Serialise a model as BPMN 2.0 XML.
///
/// Returns the document **and** the list of constructs it could not carry — a caller must
/// surface the list; it is never the codec's job to decide that silence is acceptable.
pub fn export_bpmn(model: &ModelSnapshot) -> Result<BpmnExport, RenderError> {
    let profile =
        for_language(&model.model.language, &model.model.language_version).map_err(|_| {
            RenderError::UnknownProfile {
                language: model.model.language.clone(),
                version: model.model.language_version.clone(),
            }
        })?;
    if profile.language != Language::Bpmn {
        return Err(RenderError::BpmnLanguage {
            language: profile.language.as_str(),
        });
    }

    let mut elements: Vec<&SnapshotElement> = model.elements.iter().collect();
    elements.sort_by_key(|element| element.id);

    // The lane containers, and the flow nodes each one names through `parent_element_id`.
    let lane_ids: BTreeSet<Uuid> = elements
        .iter()
        .filter(|element| LANE_KINDS.contains(&element.kind.as_str()))
        .map(|element| element.id)
        .collect();
    let mut lane_refs: BTreeMap<Uuid, Vec<Uuid>> = BTreeMap::new();
    for element in &elements {
        if flow_node_type(&element.kind).is_none() {
            continue;
        }
        if let Some(parent) = element.parent_element_id
            && lane_ids.contains(&parent)
        {
            lane_refs.entry(parent).or_default().push(element.id);
        }
    }

    let mut unsupported = Vec::new();
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<bpmn:definitions xmlns:bpmn=\"{BPMN_NS}\" id=\"definitions\" \
         targetNamespace=\"{TARGET_NAMESPACE}\" exporter=\"{EXPORTER}\">\n"
    ));
    xml.push_str("  <bpmn:process id=\"process\" isExecutable=\"false\">\n");

    // One lane set, holding every pool and lane. BPMN's process sequence puts the lane set
    // before the flow elements, and a lane references its flow nodes by id.
    if !lane_ids.is_empty() {
        xml.push_str("    <bpmn:laneSet id=\"lanes\">\n");
        for lane in elements
            .iter()
            .filter(|element| lane_ids.contains(&element.id))
        {
            let id = format!("e_{}", lane.id);
            let name = escape(&lane.name);
            let children = lane_refs.get(&lane.id).map(Vec::as_slice).unwrap_or(&[]);
            if children.is_empty() {
                xml.push_str(&format!("      <bpmn:lane id=\"{id}\" name=\"{name}\"/>\n"));
                continue;
            }
            xml.push_str(&format!("      <bpmn:lane id=\"{id}\" name=\"{name}\">\n"));
            for child in children {
                xml.push_str(&format!(
                    "        <bpmn:flowNodeRef>e_{child}</bpmn:flowNodeRef>\n"
                ));
            }
            xml.push_str("      </bpmn:lane>\n");
        }
        xml.push_str("    </bpmn:laneSet>\n");
    }

    for element in &elements {
        if lane_ids.contains(&element.id) {
            continue;
        }
        let Some(bpmn_name) = flow_node_type(&element.kind) else {
            unsupported.push(note(
                "element",
                &format!("e_{}", element.id),
                &format!(
                    "element kind {:?} is not exported as a BPMN 2.0 flow node",
                    element.kind
                ),
            ));
            continue;
        };
        let name = escape(&element.name);
        xml.push_str(&format!(
            "    <{bpmn_name} id=\"e_{}\" name=\"{name}\"/>\n",
            element.id
        ));
    }

    let mut relationships: Vec<&SnapshotRelationship> = model.relationships.iter().collect();
    relationships.sort_by_key(|relationship| relationship.id);
    let mut sequence_flows: Vec<&SnapshotRelationship> = Vec::new();
    let mut message_flows: Vec<&SnapshotRelationship> = Vec::new();
    for relationship in relationships {
        match relationship.kind.as_str() {
            "sequence_flow" => sequence_flows.push(relationship),
            "message_flow" => message_flows.push(relationship),
            _ => unsupported.push(note(
                "relationship",
                &format!("r_{}", relationship.id),
                &format!(
                    "relationship kind {:?} is not exported as a BPMN 2.0 flow",
                    relationship.kind
                ),
            )),
        }
    }
    // A flow is written even when an end does not resolve: the export mirrors the graph,
    // and the validator reports the dangling end.
    let flow_name = |relationship: &SnapshotRelationship| {
        relationship
            .meta
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .map(|name| format!(" name=\"{}\"", escape(name)))
            .unwrap_or_default()
    };
    for relationship in &sequence_flows {
        let name = flow_name(relationship);
        xml.push_str(&format!(
            "    <bpmn:sequenceFlow id=\"r_{}\" sourceRef=\"e_{}\" targetRef=\"e_{}\"{name}/>\n",
            relationship.id, relationship.source_id, relationship.target_id
        ));
    }

    xml.push_str("  </bpmn:process>\n");
    // A message flow is a `tCollaboration` member, never a process `flowElement`: the official
    // schema gives `tProcess` the `flowElement` substitution group and `tMessageFlow` is not in
    // it (vendor/bpmn20/xsd/Semantic.xsd). It is exported in its own collaboration, so the
    // document validates and a re-parse keeps the relationship.
    if !message_flows.is_empty() {
        xml.push_str("  <bpmn:collaboration id=\"collaboration\">\n");
        for relationship in &message_flows {
            let name = flow_name(relationship);
            xml.push_str(&format!(
                "    <bpmn:messageFlow id=\"r_{}\" sourceRef=\"e_{}\" targetRef=\"e_{}\"{name}/>\n",
                relationship.id, relationship.source_id, relationship.target_id
            ));
        }
        xml.push_str("  </bpmn:collaboration>\n");
    }
    xml.push_str("</bpmn:definitions>\n");
    Ok(BpmnExport { xml, unsupported })
}

#[cfg(test)]
mod tests {
    use super::*;
    use conveyor_domain::model::{SnapshotElement, SnapshotModel, SnapshotRelationship};
    use serde_json::json;
    use uuid::Uuid;

    fn element(id: Uuid, kind: &str, name: &str, parent: Option<Uuid>) -> SnapshotElement {
        SnapshotElement {
            id,
            kind: kind.to_owned(),
            name: name.to_owned(),
            documentation: String::new(),
            parent_element_id: parent,
            meta: json!({}),
        }
    }

    fn flow(id: Uuid, kind: &str, source: Uuid, target: Uuid) -> SnapshotRelationship {
        SnapshotRelationship {
            id,
            kind: kind.to_owned(),
            source_id: source,
            target_id: target,
            meta: json!({}),
        }
    }

    fn snapshot(
        elements: Vec<SnapshotElement>,
        relationships: Vec<SnapshotRelationship>,
    ) -> ModelSnapshot {
        ModelSnapshot {
            model: SnapshotModel {
                id: Uuid::from_u128(0xB000),
                language: "bpmn".to_owned(),
                language_version: "2.0".to_owned(),
                title: "A process".to_owned(),
                description: String::new(),
                meta: json!({}),
            },
            elements,
            relationships,
            views: Vec::new(),
        }
    }

    #[test]
    fn the_same_snapshot_always_exports_the_same_bytes() {
        let task_b = Uuid::from_u128(0xB002);
        let task_a = Uuid::from_u128(0xB001);
        let flow_a = Uuid::from_u128(0xB101);
        let model = snapshot(
            vec![
                element(task_b, "task", "Send invoice", None),
                element(task_a, "task", "Check <stock> & \"pay\"", None),
            ],
            vec![flow(flow_a, "sequence_flow", task_a, task_b)],
        );

        let first = export_bpmn(&model).expect("a bpmn model exports");
        let second = export_bpmn(&model).expect("a bpmn model exports");
        assert_eq!(
            first, second,
            "the export is a pure function of the snapshot"
        );

        // The elements are written in id order, whatever order the snapshot held them in.
        let earlier = first
            .xml
            .find(&format!("e_{task_a}"))
            .expect("task_a is written");
        let later = first
            .xml
            .find(&format!("e_{task_b}"))
            .expect("task_b is written");
        assert!(earlier < later, "elements are sorted by id");

        // The name is an attribute value, escaped and unable to break out of the document.
        assert!(
            first
                .xml
                .contains("name=\"Check &lt;stock&gt; &amp; &quot;pay&quot;\""),
            "the name is escaped: {}",
            first.xml
        );
        assert!(
            first.xml.ends_with("</bpmn:definitions>\n"),
            "the document ends with one newline"
        );
        assert!(!first.xml.ends_with("\n\n"), "and only one");
        assert!(first.unsupported.is_empty(), "nothing was skipped");
    }

    #[test]
    fn a_non_bpmn_model_is_refused_by_name() {
        let mut model = snapshot(Vec::new(), Vec::new());
        model.model.language = "archimate".to_owned();
        model.model.language_version = "3.2".to_owned();
        let error = export_bpmn(&model).expect_err("only a bpmn model exports as BPMN 2.0");
        assert!(
            matches!(error, RenderError::BpmnLanguage { language } if language == "archimate"),
            "expected the typed refusal, got {error:?}"
        );
    }

    #[test]
    fn lanes_hold_their_flow_nodes_and_every_other_kind_is_reported() {
        let pool = Uuid::from_u128(0xB001);
        let lane = Uuid::from_u128(0xB002);
        let task = Uuid::from_u128(0xB003);
        let association = Uuid::from_u128(0xB101);
        let model = snapshot(
            vec![
                element(pool, "pool", "Order handling", None),
                element(lane, "lane", "Back office", Some(pool)),
                element(task, "task", "Check stock", Some(lane)),
                element(Uuid::from_u128(0xB004), "business_actor", "Customer", None),
            ],
            vec![flow(association, "association", task, pool)],
        );

        let export = export_bpmn(&model).expect("a bpmn model exports");
        assert!(export.xml.contains("<bpmn:laneSet id=\"lanes\">"));
        assert!(
            export
                .xml
                .contains(&format!("<bpmn:lane id=\"e_{lane}\" name=\"Back office\">"))
        );
        assert!(
            export
                .xml
                .contains(&format!("<bpmn:flowNodeRef>e_{task}</bpmn:flowNodeRef>")),
            "the lane references its flow node"
        );
        assert_eq!(export.unsupported.len(), 2, "{:?}", export.unsupported);
        assert!(
            export.unsupported[0].starts_with("element|e_")
                && export.unsupported[0].contains("business_actor"),
            "the out-of-profile element is named: {:?}",
            export.unsupported
        );
        assert!(
            export.unsupported[1].starts_with("relationship|r_")
                && export.unsupported[1].contains("association"),
            "the out-of-profile relationship is named: {:?}",
            export.unsupported
        );
    }
}
