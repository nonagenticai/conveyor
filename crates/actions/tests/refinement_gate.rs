//! #2090 P2.4 — a refinement change is a gated policy change (SPEC §7.2).
//!
//! `refinements.publish` writes new configuration, so it must cite the approved
//! `refinement.publish` gate that authorised it. With no decision at all the call is refused
//! before any row is written, and the refusal names the gate the change requires.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};

const KIND: &str = "gate.precheck";
const GATE: &str = "capability_ready";

async fn fixture() -> (support::Pg, support::Running) {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn create_policy(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "decision_policies.create",
            "dev:alice",
            json!({
                "kind": KIND,
                "gate": GATE,
                "threshold": 0.8,
                "fail_policy": "closed",
                "action": "block"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

/// §7.2 — a refinement cannot publish without the decision the gate requires.
// @verify=LIFE.8
#[tokio::test(flavor = "multi_thread")]
async fn refinements_publish_requires_a_decision() {
    let (_pg, running) = fixture().await;
    let policy_id = create_policy(&running).await;

    let (status, refused) = running
        .invoke(
            "refinements.publish",
            "dev:alice",
            json!({"policy_id": policy_id, "threshold_override": 0.5}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    let error = &output(&refused)["errors"][0];
    assert_eq!(error["field"], "approval_id", "{refused}");
    assert_eq!(error["code"], "approval_missing", "{refused}");
    assert!(
        error["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("refinement.publish")),
        "the refusal must cite the gate §7.2 requires: {refused}"
    );

    // The refusal runs before the write: no refinement row and no version exist.
    let (status, list) = running
        .invoke(
            "refinements.list",
            "dev:alice",
            json!({"policy_id": policy_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{list}");
    assert_eq!(
        output(&list)["items"].as_array().expect("items").len(),
        0,
        "a refused publish wrote a refinement row: {list}"
    );

    running.shutdown().await;
}
