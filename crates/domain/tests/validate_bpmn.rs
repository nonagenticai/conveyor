//! conveyor#1692 A3 — `models.validate` reports the BPMN flow-legality rules that the frozen
//! profile's kind and endpoint rules cannot express, reusing conveyor#1577's rule-code strings.

use std::collections::HashMap;

use conveyor_domain::model::{ModelSnapshot, SnapshotElement, SnapshotModel, SnapshotRelationship};
use conveyor_domain::profile::bpmn;
use conveyor_domain::validate::{Finding, FindingCode, check};
use serde_json::{Value, json};
use uuid::Uuid;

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

fn with_meta(mut element: SnapshotElement, meta: Value) -> SnapshotElement {
    element.meta = meta;
    element
}

fn flow(id: Uuid, source_id: Uuid, target_id: Uuid) -> SnapshotRelationship {
    SnapshotRelationship {
        id,
        kind: "sequence_flow".to_owned(),
        source_id,
        target_id,
        meta: json!({}),
    }
}

fn named_flow(id: Uuid, source_id: Uuid, target_id: Uuid, name: &str) -> SnapshotRelationship {
    SnapshotRelationship {
        id,
        kind: "sequence_flow".to_owned(),
        source_id,
        target_id,
        meta: json!({ "name": name }),
    }
}

fn snapshot(
    elements: Vec<SnapshotElement>,
    relationships: Vec<SnapshotRelationship>,
) -> ModelSnapshot {
    ModelSnapshot {
        model: SnapshotModel {
            id: Uuid::now_v7(),
            language: "bpmn".to_owned(),
            language_version: "2.0".to_owned(),
            title: "Process".to_owned(),
            description: String::new(),
            meta: json!({}),
        },
        elements,
        relationships,
        views: Vec::new(),
    }
}

fn check_bpmn(snapshot: &ModelSnapshot) -> Vec<Finding> {
    check(snapshot, &bpmn::PROFILE, &HashMap::new())
}

fn codes(findings: &[Finding]) -> Vec<&'static str> {
    findings
        .iter()
        .map(|finding| finding.code.as_str())
        .collect()
}

#[test]
fn a_clean_flow_graph_has_no_findings() {
    let (start, task, end) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let snapshot = snapshot(
        vec![
            element("start_event", start, "Start"),
            element("task", task, "Do the work"),
            element("end_event", end, "End"),
        ],
        vec![
            flow(Uuid::now_v7(), start, task),
            flow(Uuid::now_v7(), task, end),
        ],
    );
    let findings = check_bpmn(&snapshot);
    assert!(findings.is_empty(), "unexpected findings: {findings:?}");
}

/// `@verify=bpmn-flow-legality`
#[test]
fn an_illegal_flow_graph_is_refused_by_rule_name() {
    // unresolved_endpoint: one end of the sequence flow is not an element in the model.
    {
        let (start, task, end) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let missing = Uuid::now_v7();
        let broken = Uuid::now_v7();
        let snapshot = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("task", task, "Do the work"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, task),
                flow(Uuid::now_v7(), task, end),
                flow(broken, task, missing),
            ],
        );
        let findings = check_bpmn(&snapshot);
        let finding = findings
            .iter()
            .find(|finding| finding.code == FindingCode::UnresolvedEndpoint)
            .unwrap_or_else(|| panic!("expected unresolved_endpoint, got {findings:?}"));
        assert_eq!(finding.relationship_id, Some(broken));
        assert_eq!(
            finding.pointer,
            format!("/relationships/{broken}/target_id")
        );
        assert!(finding.message.contains(&missing.to_string()));
        assert_eq!(
            codes(&findings),
            vec!["unresolved_endpoint"],
            "a missing flow end is reported once, as unresolved_endpoint"
        );
    }

    // dead_end_event: an end event with no incoming sequence flow.
    {
        let (start, end) = (Uuid::now_v7(), Uuid::now_v7());
        let snapshot = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("end_event", end, "End"),
            ],
            Vec::new(),
        );
        let findings = check_bpmn(&snapshot);
        assert_eq!(codes(&findings), vec!["dead_end_event"]);
        assert_eq!(findings[0].element_id, Some(end));
        assert_eq!(findings[0].pointer, format!("/elements/{end}/kind"));
    }

    // unreachable_node: a task with no path from the start event.
    {
        let (start, reached_task, orphan_task, end) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let snapshot = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("task", reached_task, "Reached"),
                element("task", orphan_task, "Orphan"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, reached_task),
                flow(Uuid::now_v7(), reached_task, end),
            ],
        );
        let findings = check_bpmn(&snapshot);
        assert_eq!(codes(&findings), vec!["unreachable_node"]);
        assert_eq!(findings[0].element_id, Some(orphan_task));
        assert_eq!(findings[0].pointer, format!("/elements/{orphan_task}/kind"));
    }

    // unbounded_loop: task A -> task B -> task A with no loop_maximum bound.
    {
        let (start, a, b, end) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let unbounded = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("task", a, "A"),
                element("task", b, "B"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, a),
                flow(Uuid::now_v7(), a, b),
                flow(Uuid::now_v7(), b, a),
                flow(Uuid::now_v7(), b, end),
            ],
        );
        let findings = check_bpmn(&unbounded);
        let loops: Vec<&Finding> = findings
            .iter()
            .filter(|finding| finding.code == FindingCode::UnboundedLoop)
            .collect();
        assert_eq!(loops.len(), 1, "unexpected findings: {findings:?}");
        assert_eq!(loops[0].element_id, Some(a.min(b)));
        assert_eq!(loops[0].pointer, format!("/elements/{}/kind", a.min(b)));
        assert!(
            loops[0].message.contains('2'),
            "the message names the cycle size: {loops:?}"
        );

        // The same cycle bounded by loop_maximum on A is legal.
        let bounded = snapshot(
            vec![
                element("start_event", start, "Start"),
                with_meta(element("task", a, "A"), json!({ "loop_maximum": 3 })),
                element("task", b, "B"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, a),
                flow(Uuid::now_v7(), a, b),
                flow(Uuid::now_v7(), b, a),
                flow(Uuid::now_v7(), b, end),
            ],
        );
        let findings = check_bpmn(&bounded);
        assert!(
            !codes(&findings).contains(&"unbounded_loop"),
            "loop_maximum 3 bounds the cycle: {findings:?}"
        );
    }

    // duplicate_outcome_name: two outgoing gateway flows named "yes"; the later one is
    // reported.
    {
        let (start, gateway, left, right, end) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
        let snapshot = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("exclusive_gateway", gateway, "Approved?"),
                element("task", left, "Left"),
                element("task", right, "Right"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, gateway),
                named_flow(first, gateway, left, "yes"),
                named_flow(second, gateway, right, "yes"),
                flow(Uuid::now_v7(), left, end),
                flow(Uuid::now_v7(), right, end),
            ],
        );
        let findings = check_bpmn(&snapshot);
        assert_eq!(codes(&findings), vec!["duplicate_outcome_name"]);
        let later = first.max(second);
        assert_eq!(findings[0].relationship_id, Some(later));
        assert_eq!(
            findings[0].pointer,
            format!("/relationships/{later}/meta/name")
        );
        assert!(findings[0].message.contains("yes"));
    }
}

/// Flow endpoints: a sequence flow starts and ends at flow nodes (a pool or lane is a container
/// and is a finding), a message flow may also join a pool (a BPMN 2.0 participant) but never a
/// lane, while an ordinary task-to-task sequence flow control is legal.
#[test]
fn a_flow_endpoint_that_is_not_a_flow_node_is_a_finding() {
    // Legal control: start -> task A -> task B -> end.
    {
        let (start, task_a, task_b, end) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let snapshot = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("task", task_a, "A"),
                element("task", task_b, "B"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, task_a),
                flow(Uuid::now_v7(), task_a, task_b),
                flow(Uuid::now_v7(), task_b, end),
            ],
        );
        let findings = check_bpmn(&snapshot);
        assert!(
            findings.is_empty(),
            "task -> task flow control is legal: {findings:?}"
        );
    }

    // A sequence flow starting at a pool is not a flow node.
    {
        let (start, pool, task, end, bad_flow) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let snapshot = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("pool", pool, "Customer"),
                element("task", task, "Do the work"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, task),
                flow(Uuid::now_v7(), task, end),
                flow(bad_flow, pool, task),
            ],
        );
        let findings = check_bpmn(&snapshot);
        assert_eq!(codes(&findings), vec!["flow_endpoint_not_flow_node"]);
        assert_eq!(findings[0].relationship_id, Some(bad_flow));
        assert_eq!(
            findings[0].pointer,
            format!("/relationships/{bad_flow}/source_id")
        );
        assert!(findings[0].message.contains("pool"), "{findings:?}");
        assert!(findings[0].message.contains("flow node"), "{findings:?}");
    }

    // A message flow ending at a lane is not a flow node either.
    {
        let (start, task, lane, end) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let bad_message = Uuid::now_v7();
        let snapshot = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("task", task, "Do the work"),
                element("lane", lane, "Named lane"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, task),
                flow(Uuid::now_v7(), task, end),
                SnapshotRelationship {
                    id: bad_message,
                    kind: "message_flow".to_owned(),
                    source_id: task,
                    target_id: lane,
                    meta: json!({}),
                },
            ],
        );
        let findings = check_bpmn(&snapshot);
        assert_eq!(codes(&findings), vec!["flow_endpoint_not_flow_node"]);
        assert_eq!(findings[0].relationship_id, Some(bad_message));
        assert_eq!(
            findings[0].pointer,
            format!("/relationships/{bad_message}/target_id")
        );
        assert!(findings[0].message.contains("lane"), "{findings:?}");
        assert!(findings[0].message.contains("flow node"), "{findings:?}");
    }

    // A message flow may join a pool (a BPMN 2.0 participant, which may be a black box) to a
    // flow node or to another pool; the pool is a legal message_flow end in either direction.
    {
        let (start, pool, task, end) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let snapshot = snapshot(
            vec![
                element("start_event", start, "Start"),
                element("pool", pool, "Supplier"),
                element("task", task, "Send invoice"),
                element("end_event", end, "End"),
            ],
            vec![
                flow(Uuid::now_v7(), start, task),
                flow(Uuid::now_v7(), task, end),
                SnapshotRelationship {
                    id: Uuid::now_v7(),
                    kind: "message_flow".to_owned(),
                    source_id: task,
                    target_id: pool,
                    meta: json!({}),
                },
                SnapshotRelationship {
                    id: Uuid::now_v7(),
                    kind: "message_flow".to_owned(),
                    source_id: pool,
                    target_id: task,
                    meta: json!({}),
                },
            ],
        );
        let findings = check_bpmn(&snapshot);
        assert!(
            findings.is_empty(),
            "a message flow may join a pool: {findings:?}"
        );
    }
}

/// `@verify=bpmn-gateway-default-legal`
#[test]
fn unnamed_gateway_outcomes_without_a_default_are_legal() {
    let (start, gateway, left, right, end) = (
        Uuid::now_v7(),
        Uuid::now_v7(),
        Uuid::now_v7(),
        Uuid::now_v7(),
        Uuid::now_v7(),
    );
    let snapshot = snapshot(
        vec![
            element("start_event", start, "Start"),
            element("exclusive_gateway", gateway, "Approved?"),
            element("task", left, "Left"),
            element("task", right, "Right"),
            element("end_event", end, "End"),
        ],
        vec![
            flow(Uuid::now_v7(), start, gateway),
            flow(Uuid::now_v7(), gateway, left),
            flow(Uuid::now_v7(), gateway, right),
            flow(Uuid::now_v7(), left, end),
            flow(Uuid::now_v7(), right, end),
        ],
    );
    let findings = check_bpmn(&snapshot);
    assert!(findings.is_empty(), "unexpected findings: {findings:?}");
    assert!(
        findings.iter().all(
            |finding| !finding.message.to_lowercase().contains("default")
                && !finding.code.as_str().contains("default")
        ),
        "a missing default must not be a finding: {findings:?}"
    );
}
