//! T13 P1/P3 — the action contract states the gate and carries the affordance.
//!
//! `actions.describe` gains an `approval` object: `gated` says whether the invoke boundary will
//! demand an approval, and `target` names the target the action declares. The computed target
//! depends on a call's input, which a describe answer does not have, so it names the declarer
//! rather than inventing a value. Every prior field of the describe contract is unchanged, and
//! the manifest entry carries `effect`/`confirm` so a client picks an affordance without a
//! describe call per action.

mod support;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Internal,
        request_id: Some("rid-action-contract".to_owned()),
        trace_id: Some("trace-action-contract".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn describe(pg: &support::Pg, seeded: &support::Seeded, name: &str) -> Value {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, "actions.describe", json!({"name": name})),
    )
    .await
    .unwrap_or_else(|error| panic!("describe {name}: {}", error.detail))
    .body["output"]
        .clone()
}

/// action-contract.1 — a gated destructive action describes its gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gated_describe() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let view = describe(&pg, &seeded, "cards.archive").await;
    assert_eq!(view["approval"]["gated"], json!(true), "{view}");
    assert_eq!(
        view["approval"]["target"],
        json!("target_archive"),
        "the answer names the target the spec declares: {view}"
    );
}

/// action-contract.2 — ungated actions describe without a gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ungated_describe() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    for name in ["cards.get", "cards.update"] {
        let view = describe(&pg, &seeded, name).await;
        assert_eq!(view["approval"]["gated"], json!(false), "{name}: {view}");
        assert_eq!(view["approval"]["target"], Value::Null, "{name}: {view}");
    }
}

/// action-contract.3 — every field of the prior describe contract survives.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn describe_fields_preserved() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let spec = registry()
        .get("cards.get")
        .expect("cards.get is registered");

    let view = describe(&pg, &seeded, "cards.get").await;
    assert_eq!(view["name"], json!(spec.name), "{view}");
    assert_eq!(view["version"], json!(spec.version), "{view}");
    assert_eq!(view["kind"], json!(spec.kind.as_str()), "{view}");
    assert_eq!(view["scopes"], json!(spec.scope_names()), "{view}");
    assert_eq!(view["idempotent"], json!(spec.idempotent), "{view}");
    assert_eq!(view["timeout_ms"], json!(spec.timeout_ms), "{view}");
    assert_eq!(view["effect"], json!(spec.effect.as_str()), "{view}");
    assert_eq!(view["confirm"], json!(spec.confirm.as_str()), "{view}");
    assert_eq!(view["tenancy"], json!(spec.tenancy.as_str()), "{view}");
    assert_eq!(view["spec_hash"], json!(spec.spec_hash()), "{view}");
    assert_eq!(view["input"], spec.input_schema(), "{view}");
    assert_eq!(view["output"], spec.output_schema(), "{view}");
    assert_eq!(
        view["approval"],
        json!({"gated": false, "target": null}),
        "{view}"
    );
}

/// action-contract.5 — a destructive manifest entry names its effect and confirmation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn manifest_entry_names_effect_and_confirm() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let name = "cards.archive";
    let view = describe(&pg, &seeded, name).await;
    let manifest = registry().manifest(Role::Admin);
    let entry = manifest
        .iter()
        .find(|entry| entry["name"] == json!(name))
        .unwrap_or_else(|| panic!("{name} is not in the manifest"));

    assert_eq!(entry["effect"], json!("destructive"), "{entry}");
    assert_eq!(
        entry["confirm"], view["confirm"],
        "the manifest entry agrees with describe: {entry} vs {view}"
    );
}
