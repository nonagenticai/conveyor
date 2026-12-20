//! T9 / conveyor#1575 — a contract declares the architecture.* actions it enacts.
//!
//! P3.2: `architecture.contracts_approve` refuses a contract that declares no enacting action,
//! and the declared action must be a registered `architecture.*` action.
//!
//! `cargo test -p conveyor-actions --test architecture_contract_vocabulary`.

#[path = "support/mod.rs"]
mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use serde_json::{Value, json};

async fn contract_with_body(f: &arch::Fixture, project: &str, body: Value) -> String {
    let created = arch::created(
        &f.running,
        "architecture.contracts_request",
        json!({
            "project_id": project,
            "kind": "delivery_contract",
            "phase_code": "f",
            "title": "Delivery contract",
            "purpose": "govern the delivery",
            "scope": "delivery contract vocabulary",
            "review_date": "2027-01-15",
            "body": body,
        }),
        None,
    )
    .await;
    arch::id_of(&created)
}

/// The board decision the delivery contract needs, then the approve as the reviewer.
async fn approve_raw(f: &arch::Fixture, id: &str) -> (u16, Value) {
    let (status, opened) = f
        .running
        .invoke(
            "architecture.board_open",
            arch::TOKEN,
            json!({
                "kind": "architecture_board",
                "key": format!("contract-board-{}", uuid::Uuid::now_v7().simple()),
                "name": "Contract board",
                "charter": "Approve the delivery contract",
                "commissioning_authority": "P0 programme board",
                "decision_limits": {},
                "members": [{ "role": "reviewer" }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "architecture.board_open: {opened}");
    let body_id = arch::id_of(arch::output(&opened));
    arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": body_id,
            "decision": "approved",
            "evidence": { "charter": "convene the contract board" },
            "subject_kind": "board",
        }),
        None,
    )
    .await;
    let (status, board) = f
        .running
        .invoke(
            "architecture.board_decide",
            arch::TOKEN,
            json!({
                "body_id": body_id,
                "decision": "approved",
                "delegation_ref": f.delegation,
                "evidence": {"delegation_ref": f.delegation},
                "subject_kind": "contract",
                "subject_id": id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "architecture.board_decide: {board}");
    let approval_id = arch::output(&board)["approval_id"]
        .as_str()
        .expect("the board approval id")
        .to_owned();
    f.running
        .invoke(
            "architecture.contracts_approve",
            support::REVIEWER,
            json!({
                "id": id,
                "approval_id": approval_id,
                "delegation_ref": f.delegation,
            }),
            Some("\"1\""),
            None,
            None,
        )
        .await
}

#[tokio::test]
async fn contract_without_enacting_action_is_refused() {
    let f = arch::fixture().await;
    let project = arch::project(&f.running, "architecture").await;
    let id = contract_with_body(&f, &project, json!({ "assignment": "the phase's work" })).await;

    let (status, refused) = approve_raw(&f, &id).await;
    assert_eq!(status, 409, "a contract with no action approved: {refused}");
    assert_eq!(
        refused["type"], "architecture_enacting_action_required",
        "{refused}"
    );
}

#[tokio::test]
async fn contract_with_an_unknown_enacting_action_is_refused() {
    let f = arch::fixture().await;
    let project = arch::project(&f.running, "architecture").await;
    let id = contract_with_body(
        &f,
        &project,
        json!({ "enacting_actions": ["architecture.not_a_real_action"] }),
    )
    .await;

    let (status, refused) = approve_raw(&f, &id).await;
    assert_eq!(status, 422, "an unknown action approved: {refused}");
    assert_eq!(
        refused["type"], "architecture_enacting_action_unknown",
        "{refused}"
    );
}

#[tokio::test]
async fn contract_with_its_enacting_action_is_approved() {
    let f = arch::fixture().await;
    let project = arch::project(&f.running, "architecture").await;
    // The support helper authors the standard declaration.
    let out = arch::request_contract(&f.running, &project, "delivery_contract", "f").await;
    let id = arch::id_of(&out);
    let approved = arch::approve_contract(&f, &id).await;
    assert_eq!(approved["status"], "live", "{approved}");
    assert!(
        approved["enacting_actions"]
            .as_array()
            .is_some_and(|rows| rows
                .iter()
                .any(|row| row == "architecture.contracts_approve")),
        "the approved contract lost its declaration: {approved}"
    );
}
