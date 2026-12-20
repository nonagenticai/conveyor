//! #1595 P8 — approval gates as an enumerated vocabulary.
//!
//! `cargo test -p conveyor-actions --test gate_schema`.
//!
//! @verify=SAFE-P8.1 `arbitrary_gate_registers`: a gate key not seeded in the vocabulary still inserts
//! an approval, and the gate kind is then readable with boundary `other`.
//! @verify=SAFE-P8.2 `seeded_safe_gates_carry_boundary`: the seeded SAFe value-boundary gates name
//! their real boundary.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::ActionError;
use conveyor_auth::Role;
use serde_json::{Value, json};

/// The action surface, as an admin user, with no precondition. A success is asserted.
async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    (pg, seeded)
}

fn kind<'a>(kinds: &'a Value, key: &str) -> &'a Value {
    let items = kinds["items"].as_array().expect("items");
    items
        .iter()
        .find(|item| item["key"] == key)
        .unwrap_or_else(|| panic!("the vocabulary carries {key}: {kinds}"))
}

#[tokio::test]
async fn arbitrary_gate_registers() {
    let (pg, seeded) = fixture().await;
    // A raw insert is the harness's arbitrary writer: the gate is not in the seeded vocabulary.
    for gate in ["novel.gate.x", "novel.gate.x"] {
        sqlx::query("INSERT INTO approval (tenant_id, gate, kind) VALUES ($1, $2, 'test')")
            .bind(seeded.tenant_id)
            .bind(gate)
            .execute(&pg.super_pool)
            .await
            .expect("an unknown gate still inserts");
    }
    let registered: i64 =
        sqlx::query_scalar("SELECT count(*) FROM gate_kind WHERE key = 'novel.gate.x'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the registered kind");
    assert_eq!(registered, 1, "two inserts of one gate leave one kind");

    let kinds = call(&pg, &seeded, "gate_kinds.list", json!({}))
        .await
        .expect("list the vocabulary");
    let row = kind(&kinds, "novel.gate.x");
    assert_eq!(row["boundary"], "other", "{row}");
    assert_eq!(row["required_decisions"], 1, "{row}");
}

#[tokio::test]
async fn seeded_safe_gates_carry_boundary() {
    let (pg, seeded) = fixture().await;
    let kinds = call(&pg, &seeded, "gate_kinds.list", json!({}))
        .await
        .expect("list the vocabulary");
    let done = kind(&kinds, "card_done");
    assert_eq!(done["boundary"], "team", "{done}");
    let review = kind(&kinds, "tranche_review");
    assert_eq!(review["boundary"], "programme_increment", "{review}");
    let action_gate = kind(&kinds, "tranches.review");
    assert_eq!(
        action_gate["boundary"], "programme_increment",
        "{action_gate}"
    );
    // The list is ordered by boundary then key, so a consumer can group it without sorting.
    let items = kinds["items"].as_array().expect("items");
    let boundaries: Vec<&str> = items
        .iter()
        .map(|item| item["boundary"].as_str().unwrap_or_default())
        .collect();
    let mut sorted = boundaries.clone();
    sorted.sort_unstable();
    assert_eq!(boundaries, sorted, "ordered by boundary");
}
