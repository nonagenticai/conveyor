//! BPMN 2.0 shapes (slice A4): the gateway diamond, the event circle, the pool and lane
//! containers, and the flow styles — a sequence flow is solid, a message flow is dashed.
//!
//! The UML and ArchiMate golden fixtures prove the other languages did not move a byte: every
//! non-BPMN kind still maps to a box.

use conveyor_domain::model::{ModelSnapshot, SnapshotElement, SnapshotModel, SnapshotRelationship};
use conveyor_render::render_svg;
use serde_json::json;
use uuid::Uuid;

/// The `<path …/>` element whose id names `relationship` (`r-<uuid>` for a synthetic wire).
fn path_of<'a>(text: &'a str, relationship: Uuid) -> &'a str {
    let id = format!("id=\"r-{relationship}\"");
    let start = text
        .find(&id)
        .unwrap_or_else(|| panic!("the wire {id} is drawn"));
    let end = start + text[start..].find("/>").expect("the path closes");
    &text[start..end]
}

/// A BPMN process draws its own forms, and only the flow kind decides the dash.
///
/// @verify=bpmn-render
#[test]
fn bpmn_forms_render_and_sequence_flows_stay_solid() {
    let start = Uuid::from_u128(0xB001);
    let task_a = Uuid::from_u128(0xB002);
    let gateway = Uuid::from_u128(0xB003);
    let end = Uuid::from_u128(0xB004);
    let task_b = Uuid::from_u128(0xB005);
    let start_to_a = Uuid::from_u128(0xB101);
    let a_to_gateway = Uuid::from_u128(0xB102);
    let gateway_to_end = Uuid::from_u128(0xB103);
    let a_to_b = Uuid::from_u128(0xB104);

    let element = |id: Uuid, kind: &str, name: &str| SnapshotElement {
        id,
        kind: kind.to_owned(),
        name: name.to_owned(),
        documentation: String::new(),
        parent_element_id: None,
        meta: json!({}),
    };
    let flow = |id: Uuid, kind: &str, source: Uuid, target: Uuid| SnapshotRelationship {
        id,
        kind: kind.to_owned(),
        source_id: source,
        target_id: target,
        meta: json!({}),
    };

    let model = ModelSnapshot {
        model: SnapshotModel {
            id: Uuid::from_u128(0xB000),
            language: "bpmn".to_owned(),
            language_version: "2.0".to_owned(),
            title: "Order fulfilment".to_owned(),
            description: String::new(),
            meta: json!({}),
        },
        elements: vec![
            element(start, "start_event", "Order received"),
            element(task_a, "task", "Check stock"),
            element(gateway, "exclusive_gateway", "In stock?"),
            element(end, "end_event", "Order closed"),
            element(task_b, "task", "Notify customer"),
        ],
        relationships: vec![
            flow(start_to_a, "sequence_flow", start, task_a),
            flow(a_to_gateway, "sequence_flow", task_a, gateway),
            flow(gateway_to_end, "sequence_flow", gateway, end),
            flow(a_to_b, "message_flow", task_a, task_b),
        ],
        views: Vec::new(),
    };

    let svg = render_svg(&model, None).expect("the BPMN model renders without a stored view");
    let text = String::from_utf8(svg).expect("the document is UTF-8");

    assert!(text.contains("<polygon"), "the gateway is a diamond");
    assert!(text.contains("<ellipse"), "the events are circles");

    let sequence = path_of(&text, a_to_gateway);
    assert!(
        !sequence.contains("stroke-dasharray"),
        "a sequence flow is solid: {sequence}"
    );
    let message = path_of(&text, a_to_b);
    assert!(
        message.contains("stroke-dasharray"),
        "a message flow is dashed: {message}"
    );
}
