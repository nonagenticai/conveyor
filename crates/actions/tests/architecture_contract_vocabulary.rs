//! T9 / conveyor#1575 — a contract declares the architecture.* actions it enacts.
//!
//! P3.2: `architecture.contracts_approve` refuses a contract that declares no enacting action,
//! and the declared action must be a registered `architecture.*` action.
//!
//! `cargo test -p conveyor-actions --test architecture_contract_vocabulary`.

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
                "decision_limits": { "approval": "contracts" },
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

async fn trace_edges_from(f: &arch::Fixture, from: &str) -> Value {
    arch::ok(
        &f.running,
        "trace_links.list",
        json!({
            "from_type": "architecture_contract",
            "from_id": from,
        }),
        None,
    )
    .await
}

/// #3153 P2: approving a contract in the four-kind chain records the contract-to-contract
/// `trace_link` edge from its live predecessor, readable through `trace_links.list`, and an
/// existing edge is never duplicated.
#[tokio::test]
async fn approved_contracts_write_the_four_kind_chain_trace_links() {
    let f = arch::fixture().await;
    let project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Contract chain").await;
    let project_id = project.to_string();

    let request = arch::live_contract(&f, &project_id, "request_for_architecture", "h").await;
    let saw = arch::live_contract(&f, &project_id, "statement_of_architecture_work", "a").await;
    let delivery = arch::live_contract(&f, &project_id, "delivery_contract", "f").await;
    let soi = arch::live_contract(&f, &project_id, "statement_of_intent", "g").await;

    // Each approval links to its live predecessor; the final kind has no successor.
    let chain = [
        (
            request.clone(),
            saw.clone(),
            "request_for_architecture",
            "statement_of_architecture_work",
        ),
        (
            saw.clone(),
            delivery.clone(),
            "statement_of_architecture_work",
            "delivery_contract",
        ),
        (
            delivery.clone(),
            soi.clone(),
            "delivery_contract",
            "statement_of_intent",
        ),
    ];
    for (from_id, to_id, from_kind, to_kind) in &chain {
        let listed = trace_edges_from(&f, from_id).await;
        let items = listed["items"].as_array().expect("items");
        assert_eq!(items.len(), 1, "one chain edge from {from_id}: {listed}");
        let edge = &items[0];
        assert_eq!(edge["from_type"], "architecture_contract", "{edge}");
        assert_eq!(edge["from_id"], from_id.as_str(), "{edge}");
        assert_eq!(edge["to_type"], "architecture_contract", "{edge}");
        assert_eq!(edge["to_id"], to_id.as_str(), "{edge}");
        assert_eq!(edge["kind"], "derives", "{edge}");
        assert_eq!(edge["meta"]["from_kind"], *from_kind, "{edge}");
        assert_eq!(edge["meta"]["to_kind"], *to_kind, "{edge}");
    }
    let delivery_edges = trace_edges_from(&f, &delivery).await;
    assert_eq!(
        delivery_edges["items"][0]["to_id"],
        soi.as_str(),
        "the delivery_contract -> statement_of_intent edge is the chain edge: {delivery_edges}"
    );
    let soi_edges = trace_edges_from(&f, &soi).await;
    assert_eq!(
        soi_edges["items"].as_array().expect("items").len(),
        0,
        "statement_of_intent is the chain's last kind: {soi_edges}"
    );

    // A pre-existing edge is not duplicated when its successor is approved.
    let replay_project = arch::raw_project(&f.pg, f.seeded.tenant_id, "Chain replay").await;
    let replay_id = replay_project.to_string();
    let replay_delivery = arch::live_contract(&f, &replay_id, "delivery_contract", "f").await;
    let draft = arch::request_contract(&f.running, &replay_id, "statement_of_intent", "g").await;
    let draft_id = arch::id_of(&draft);
    arch::created(
        &f.running,
        "trace_links.create",
        json!({
            "from_type": "architecture_contract",
            "from_id": replay_delivery,
            "to_type": "architecture_contract",
            "to_id": draft_id,
            "kind": "derives",
            "meta": {
                "chain": "contract",
                "from_kind": "delivery_contract",
                "to_kind": "statement_of_intent",
            },
        }),
        None,
    )
    .await;
    arch::approve_contract(&f, &draft_id).await;
    let listed = arch::ok(
        &f.running,
        "trace_links.list",
        json!({
            "from_type": "architecture_contract",
            "from_id": replay_delivery,
        }),
        None,
    )
    .await;
    assert_eq!(
        listed["items"].as_array().expect("items").len(),
        1,
        "the pre-existing chain edge was duplicated on approval: {listed}"
    );
}
