//! #2377 — a capability definition is tenant-scoped: no read crosses a tenant boundary.
//!
//! `cargo test -p conveyor-actions --test capability_tenant`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::ActionError;
use conveyor_auth::Role;
use serde_json::{Value, json};

/// The action surface, as an admin user, with no precondition. A non-2xx handler outcome arrives
/// as `Err(ActionError)`; this helper asserts success only on the `Ok` path.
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

/// A capability created in one tenant is invisible to another — by code, by id and in a list.
///
/// @verify=capability-tenant-isolation
#[tokio::test]
async fn capability_tenant_isolation() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "iso-a", "alice", "Alice").await;
    let b = support::seed(&pg, "iso-b", "bob", "Bob").await;

    let created = call(
        &pg,
        &a,
        "capabilities.create",
        json!({
            "code": "iso",
            "label": "Isolated",
            "action_patterns": ["iso.*"],
            "status": "active",
        }),
    )
    .await
    .expect("create the capability in tenant A");
    let capability_id = created["id"].clone();
    let capability_id_text = created["id"]
        .as_str()
        .expect("the created capability id is a string")
        .to_owned();

    let by_code = call(&pg, &b, "capabilities.get", json!({"code": "iso"}))
        .await
        .expect_err("tenant A's code must not resolve in tenant B");
    assert_eq!(by_code.status, 404, "{}: {}", by_code.code, by_code.detail);

    let by_id = call(
        &pg,
        &b,
        "capabilities.get",
        json!({"capability_id": capability_id}),
    )
    .await
    .expect_err("tenant A's id must not resolve in tenant B");
    assert_eq!(by_id.status, 404, "{}: {}", by_id.code, by_id.detail);

    let listed = call(&pg, &b, "capabilities.list", json!({}))
        .await
        .expect("tenant B lists its own capabilities");
    let listed = listed.to_string();
    assert!(
        !listed.contains(&capability_id_text),
        "tenant B's list must not include tenant A's capability ({capability_id_text}): {listed}"
    );
}
