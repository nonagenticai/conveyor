//! Issue #1258 P2 — the cord's actions are scoped and readable (SPEC_V2 D78).
//!
//! `cargo test -p conveyor-actions --test andon`
//!
//! P2.1: a second pull in the same state is `409 andon-engaged`, verbatim.
//! P2.2: a machine caller cannot release a cord — `403 person_required`, verbatim.
//! P2.3: `andon.state` and `andon.history` read the scope's current state and both
//! transitions back, and a sibling scope's history does not leak into them.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(action: &str, input: Value, actor_kind: &str, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: actor_kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// @verify=P2.1 — a second pull in the same state is `409 andon-engaged`, verbatim.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_pull_in_the_same_state_is_andon_engaged() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme = Uuid::now_v7();
    let input = json!({
        "reason": "programme drill",
        "scope_kind": "programme",
        "scope_id": programme,
    });

    let engaged = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("andon.engage", input.clone(), "user", seeded.user_id),
    )
    .await
    .expect("the first pull engages the programme cord");
    assert_eq!(engaged.status, 200, "{}", engaged.body);
    assert_eq!(engaged.body["output"]["engaged"], true);
    assert_eq!(engaged.body["output"]["scope_kind"], "programme");
    assert_eq!(
        engaged.body["output"]["scope_id"],
        programme.to_string(),
        "the state names the scope row it stops"
    );

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("andon.engage", input, "user", seeded.user_id),
    )
    .await
    .expect_err("a second pull in the engaged state is refused");

    // Verbatim: the status and the slug, not a generic `conflict`.
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "andon-engaged");
    let current = refused
        .current
        .expect("the refusal carries the current state");
    assert_eq!(current["engaged"], true, "{current}");
    assert_eq!(current["scope_kind"], "programme", "{current}");
    assert_eq!(current["scope_id"], programme.to_string(), "{current}");
}

/// @verify=P2.2 — a machine cannot release, verbatim; a person still can.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_machine_release_is_person_required() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme = Uuid::now_v7();
    let scope = json!({ "scope_kind": "programme", "scope_id": programme });

    let engaged = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "andon.engage",
            json!({
                "reason": "machine release probe",
                "scope_kind": "programme",
                "scope_id": programme,
            }),
            "service",
            seeded.user_id,
        ),
    )
    .await
    .expect("a machine may engage the cord");
    assert_eq!(engaged.status, 200, "{}", engaged.body);

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("andon.release", scope.clone(), "service", seeded.user_id),
    )
    .await
    .expect_err("a service must not release the cord");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "person_required");

    // The refusal changed nothing: a person's release still finds the cord engaged.
    let released = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("andon.release", scope, "user", seeded.user_id),
    )
    .await
    .expect("a person releases the cord");
    assert_eq!(released.status, 200, "{}", released.body);
    assert_eq!(released.body["output"]["engaged"], false);
}

/// @verify=P2.3 — a fresh client reads the state and both transitions for one scope.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_state_and_history_reads_name_the_scope_and_both_transitions() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme = Uuid::now_v7();
    let scope = json!({ "scope_kind": "programme", "scope_id": programme });

    for (action, input) in [
        (
            "andon.engage",
            json!({
                "reason": "programme drill",
                "scope_kind": "programme",
                "scope_id": programme,
            }),
        ),
        ("andon.release", scope.clone()),
    ] {
        let outcome = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(action, input, "user", seeded.user_id),
        )
        .await
        .unwrap_or_else(|error| panic!("{action}: {error:?}"));
        assert_eq!(outcome.status, 200, "{action}: {}", outcome.body);
    }

    let state = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("andon.state", scope.clone(), "user", seeded.user_id),
    )
    .await
    .expect("read the programme cord's state");
    assert_eq!(state.status, 200, "{}", state.body);
    let output = &state.body["output"];
    assert_eq!(output["scope_kind"], "programme");
    assert_eq!(output["scope_id"], programme.to_string());
    assert_eq!(output["engaged"], false, "the released state reads back");
    assert!(
        !output["released_at"].is_null(),
        "the release is stamped: {output}"
    );

    let history = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("andon.history", scope, "user", seeded.user_id),
    )
    .await
    .expect("read the programme cord's history");
    assert_eq!(history.status, 200, "{}", history.body);
    let transitions = history.body["output"]["transitions"]
        .as_array()
        .unwrap_or_else(|| panic!("transitions are an array: {}", history.body));
    assert_eq!(transitions.len(), 2, "{}", history.body);
    assert_eq!(transitions[0]["kind"], "andon.engaged");
    assert_eq!(transitions[0]["reason"], "programme drill");
    assert_eq!(transitions[0]["actor"], seeded.user_id.to_string());
    assert!(!transitions[0]["at"].is_null());
    assert_eq!(transitions[1]["kind"], "andon.released");
    assert!(transitions[1]["reason"].is_null());
    assert_eq!(transitions[1]["actor"], seeded.user_id.to_string());

    // The history filter is the scope: the tenant cord has no transitions, and its state is
    // the absent-row default rather than the programme row.
    let tenant_history = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("andon.history", json!({}), "user", seeded.user_id),
    )
    .await
    .expect("read the tenant cord's history");
    assert_eq!(tenant_history.status, 200, "{}", tenant_history.body);
    assert_eq!(
        tenant_history.body["output"]["transitions"],
        json!([]),
        "a programme cord's transitions are not the tenant's"
    );

    let tenant_state = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("andon.state", json!({}), "user", seeded.user_id),
    )
    .await
    .expect("read the tenant cord's state");
    assert_eq!(tenant_state.status, 200, "{}", tenant_state.body);
    assert_eq!(tenant_state.body["output"]["scope_kind"], "tenant");
    assert!(tenant_state.body["output"]["scope_id"].is_null());
    assert_eq!(tenant_state.body["output"]["engaged"], false);
    assert_eq!(tenant_state.body["output"]["version"], 0);
}

/// The model refuses a malformed scope as a 422 on the field that is wrong, never a CHECK
/// violation and never a silently ignored id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_scope_is_a_422() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    for (input, field) in [
        (
            json!({"reason": "x", "scope_kind": "tenant", "scope_id": Uuid::now_v7()}),
            "scope_id",
        ),
        (
            json!({"reason": "x", "scope_kind": "programme"}),
            "scope_id",
        ),
        (
            json!({"reason": "x", "scope_kind": "room", "scope_id": Uuid::now_v7()}),
            "scope_kind",
        ),
        (
            json!({"reason": "x", "scope_id": Uuid::now_v7()}),
            "scope_kind",
        ),
    ] {
        let refused = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request("andon.engage", input.clone(), "user", seeded.user_id),
        )
        .await
        .expect_err("a malformed scope is refused");
        assert_eq!(refused.status, 422, "{input}: {refused:?}");
        assert!(
            refused.errors.iter().any(|error| error.field == field),
            "{input}: expected an error on {field:?}, got {:?}",
            refused.errors
        );
    }
}
