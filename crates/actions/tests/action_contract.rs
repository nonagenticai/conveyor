//! T13 P1/P3 — the action contract states the gate and carries the affordance.
//!
//! `actions.describe` gains an `approval` object: `gated` says whether the invoke boundary will
//! demand an approval, and `target` names the target the action declares. The computed target
//! depends on a call's input, which a describe answer does not have, so it names the declarer
//! rather than inventing a value. Every prior field of the describe contract is unchanged, and
//! the manifest entry carries `effect`/`confirm` so a client picks an affordance without a
//! describe call per action.

#[path = "support/mod.rs"]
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

/// `@verify=COACH.19` — the seed grant `coach.remedy` and the v2 process agree: the role text
/// declares the coach may call `coach.remedy`, and the process's `allowed_actions` includes it.
/// Neither record may carry the grant alone.
#[test]
fn seed_grant_coach_remedy_is_in_v2_allowed_actions() {
    const KEY: &str = "cap.kanban_coach.handle_error.v2";

    let role_agents: Value = serde_json::from_str(include_str!("../../../seed/role-agents.json"))
        .expect("the embedded role declaration parses");
    let role_text = role_agents["role_text"][KEY]
        .as_str()
        .expect("the coach's declared role text");
    assert!(
        role_text.contains("coach.remedy"),
        "the seed grant names coach.remedy: {role_text}"
    );

    let catalogue =
        conveyor_store::process_seed::catalogue().expect("the embedded catalogue validates");
    let named = catalogue.named.as_ref().expect("named.yaml is embedded");
    let agent = named
        .agents
        .iter()
        .find(|agent| agent.key == KEY)
        .expect("the coach v2 agent is embedded");
    assert!(
        agent
            .allowed_actions
            .iter()
            .any(|action| action == "coach.remedy"),
        "the v2 process's allowed_actions carries the seed grant: {:?}",
        agent.allowed_actions
    );
}

/// `@verify=COACH.15` — the close sweep's notification half cannot lose a closure notice between
/// the status guard and its sweep (S06d-R1). The approval's status guard is the arbiter;
/// `interaction.close` is only the notification half. A notice survives a close that commits after
/// an earlier guard because each tick re-selects every terminal approval whose dispatch is still
/// un-notified, re-reads the terminal status inside the send, queues the closure notice, and only
/// then stamps `closed_notified_at`. Invert any step and a dispatch is either never selected or
/// stamped before its notice exists — the loss this scenario forbids.
#[test]
fn close_sweep_notice_survives_status_guard() {
    const STORE: &str = include_str!("../../store/src/interaction.rs");
    const SCHEDULE: &str = include_str!("../../store/src/schedule.rs");
    const WORKER: &str = include_str!("../../../apps/server/src/worker.rs");

    // The notification half has a live caller: a scheduled job kind the worker dispatches, so a
    // close committed after the guard is swept on the next tick rather than stranded.
    assert!(
        SCHEDULE.contains("(\"interaction.close\", \"* * * * *\")"),
        "the close sweep is scheduled, so a close committed after the guard is still swept"
    );

    // Selection is live, not a snapshot: only un-notified dispatches whose approval is already
    // terminal. A closure committed after any earlier guard matches on the next tick.
    assert!(
        STORE.contains("d.closed_notified_at IS NULL"),
        "only un-notified dispatches are selected, so a later closure is not skipped"
    );
    assert!(
        STORE.contains("a.status IN ('approved', 'rejected', 'expired', 'voided')"),
        "every terminal approval status is swept, not only the one the guard observed"
    );

    // Inside the handler the order is: re-read status -> queue the notice -> stamp notified.
    let start = WORKER
        .find("async fn interaction_close")
        .expect("the interaction.close handler exists");
    let rest = &WORKER[start..];
    let end = rest.find("\nasync fn ").unwrap_or(rest.len());
    let handler = &rest[..end];
    let guard = handler
        .find("SELECT status FROM approval")
        .expect("the sweep re-reads the terminal status inside the send");
    let notice = handler
        .find("close_text")
        .expect("the sweep builds the closure notice");
    let stamp = handler
        .find("mark_dispatch_notified_tx")
        .expect("the sweep stamps the dispatch after the notice is queued");
    assert!(
        guard < notice && notice < stamp,
        "order is re-read status ({guard}) -> notice ({notice}) -> stamp ({stamp})"
    );
}
