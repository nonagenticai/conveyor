//! The #1429 re-closure campaign's recorded evidence.
//!
//! The ten record-only projects were re-closed against the merged closure reviews (PR #1782);
//! each closure gate carries a human approve, and each close was read back. T20's live row
//! carries its plan. The transcript is the record of every act and its read-back.
//!
//! `@verify=RECLOSE.1.1` — the ten closed with a human decision on the closure gate.
//! `@verify=RECLOSE.2.1` — T20's live row carries its plan.

use std::path::PathBuf;

use serde_json::Value;

const TEN: [&str; 10] = [
    "S05", "S06", "S14", "S15", "S17", "S19", "S21", "T17", "T18", "T19F",
];

fn transcript() -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/evidence/record/reclosure-1429/transcript.jsonl");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("a transcript line is JSON"))
        .collect()
}

/// A line belongs to the project and names the action.
fn is_act(row: &Value, project: &str, action: &str) -> bool {
    row.get("project").and_then(Value::as_str) == Some(project)
        && row.get("action").and_then(Value::as_str) == Some(action)
}

/// @verify=RECLOSE.1.1
#[test]
fn the_ten_projects_closed_with_a_human_closure_decision() {
    let rows = transcript();
    for key in TEN {
        assert!(
            rows.iter().any(|row| is_act(row, key, "projects.close")
                && row.get("rc").and_then(Value::as_i64) == Some(0)),
            "{key}: no successful projects.close act"
        );
        let status = rows
            .iter()
            .rev()
            .find(|row| is_act(row, key, "projects.get"))
            .and_then(|row| row.get("output"))
            .and_then(|out| out.get("project"))
            .and_then(|project| project.get("status"))
            .and_then(Value::as_str);
        assert_eq!(status, Some("closed"), "{key}: the read-back is not closed");
        let human = rows
            .iter()
            .filter(|row| is_act(row, key, "approvals.list"))
            .filter_map(|row| row.get("output"))
            .filter_map(|out| out.get("items"))
            .filter_map(Value::as_array)
            .flatten()
            .filter(|gate| gate.get("gate").and_then(Value::as_str) == Some("closure"))
            .filter_map(|gate| gate.get("decisions"))
            .filter_map(Value::as_array)
            .flatten()
            .any(|decision| {
                decision.get("decision").and_then(Value::as_str) == Some("approve")
                    && decision.get("decided_by_kind").and_then(Value::as_str) == Some("human")
            });
        assert!(human, "{key}: no human approve on its closure gate");
    }
}

/// @verify=RECLOSE.2.1
#[test]
fn t20_row_carries_its_plan() {
    let rows = transcript();
    let row = rows
        .iter()
        .find(|row| is_act(row, "T20", "projects.get"))
        .expect("a T20 projects.get read");
    let project = &row["output"]["project"];
    assert_eq!(
        project["meta"]["plan"].as_str(),
        Some("docs/plans/T20-org-charts-and-chain-of-command.md")
    );
    assert_eq!(project["status"].as_str(), Some("active"));
}
