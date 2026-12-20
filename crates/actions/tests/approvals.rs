//! #2090 P2.5 — a human decision cites the gate that posed its question (v1-t2-6).
//!
//! A human decision is only as strong as the approval it cites. The approval must answer the
//! gate the decision is about; a second, unrelated approved approval in the tenant cannot
//! authorise it, and a decision that names neither a gate nor a card or project is refused
//! rather than matched to whichever approved approval the caller happened to find.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::Decision;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// One approved gate, decided by the seeded person.
async fn approved_gate(pg: &support::Pg, seeded: &support::Seeded, gate: &str) -> Uuid {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the gate");
    let approval = store::approval::insert_approval_tx(
        &mut tx,
        seeded.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: None,
            eval_id: None,
            gate: gate.to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: None,
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({}),
        },
    )
    .await
    .expect("insert the gate");
    store::approval::record_decision_tx(
        &mut tx,
        seeded.tenant,
        approval.id,
        &Decision::approve(seeded.user_id),
        false,
    )
    .await
    .expect("approve the gate");
    tx.commit().await.expect("commit the gate");
    approval.id
}

fn human_record(gate: Option<&str>, approval_id: Uuid) -> Value {
    let mut input = json!({
        "rung": "human",
        "kind": "gate.precheck",
        "answer": "approve",
        "outcome": "accepted",
        "approval_id": approval_id
    });
    if let Some(gate) = gate {
        input["gate"] = json!(gate);
    }
    input
}

/// Two approved approvals exist; the decision answers one gate and must cite that gate's
/// approval, not the other's.
// @verify=LIFE.9
#[tokio::test(flavor = "multi_thread")]
async fn a_decision_cites_the_gate_that_posed_it() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let asked = approved_gate(&pg, &seeded, "gate.precheck").await;
    let other = approved_gate(&pg, &seeded, "gate.other").await;

    // The question was posed by `gate.precheck`; the other gate's approval cannot answer it.
    let (status, refused) = running
        .invoke(
            "ladder.record",
            "dev:alice",
            human_record(Some("gate.precheck"), other),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        "approval_id",
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        "approval_missing",
        "{refused}"
    );

    // The gate's own approval records the decision, and the row names it.
    let (status, recorded) = running
        .invoke(
            "ladder.record",
            "dev:alice",
            human_record(Some("gate.precheck"), asked),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{recorded}");
    assert_eq!(
        output(&recorded)["approval_id"],
        asked.to_string(),
        "{recorded}"
    );

    // A decision with no gate and no card or project says nothing about which question it
    // answers; it is refused instead of citing any approved approval in the tenant.
    let (status, refused) = running
        .invoke(
            "ladder.record",
            "dev:alice",
            human_record(None, asked),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(output(&refused)["errors"][0]["field"], "gate", "{refused}");
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        "gate_missing",
        "{refused}"
    );

    running.shutdown().await;
}
