#![cfg(unix)]
//! U3 P1 — the host metric read: a registered host answers one typed sample, an agent failure is
//! a surfaced problem (never an invented value), and a role without the read scope is refused
//! before the handler.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::{Role, ScopePolicy};
use serde_json::{Value, json};
use uuid::Uuid;

/// A request as `role`, with the default policy.
fn request(role: Role, action: &str, input: Value) -> InvokeRequest {
    request_with_policy(role, ScopePolicy::default(), action, input)
}

/// A request with a stored scope override — the way a tenant withdraws a scope from a role.
fn request_with_policy(
    role: Role,
    policy: ScopePolicy,
    action: &str,
    input: Value,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: Uuid::now_v7(),
        actor_kind: "user".to_owned(),
        role,
        policy,
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-ops-metrics".to_owned()),
        trace_id: Some("trace-ops-metrics".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// Register one host row. `host_registry` is a platform fact (no RLS), so this write needs no
/// tenant scope. The unit allowlist is empty on purpose: the metric read names no unit.
async fn register_host(pg: &support::Pg, name: &str) {
    sqlx::query(
        "INSERT INTO host_registry (name, address, role, mechanism, agent_user, host_key, units) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(name)
    .bind("host.example.test")
    .bind("the test host")
    .bind("launchctl")
    .bind("agent")
    .bind("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIPINNED")
    .bind(Vec::<String>::new())
    .execute(&pg.runtime)
    .await
    .expect("register the host");
}

/// A stand-in for `ssh` that prints `body` and exits `code`.
fn fake_ssh(directory: &std::path::Path, body: &str, code: i32) -> String {
    let path = directory.join("fake-ssh");
    std::fs::write(
        &path,
        format!("#!/bin/sh\nprintf '%s' '{body}'\nexit {code}\n"),
    )
    .expect("write the fake ssh");
    let mut permissions = std::fs::metadata(&path).expect("stat").permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&path, permissions).expect("chmod");
    path.display().to_string()
}

/// Point the client at the fake ssh and a throwaway key/state directory.
fn configure(directory: &std::path::Path, body: &str, code: i32) {
    let key = directory.join("id");
    std::fs::write(&key, "not a real key").expect("write the key");
    support::set_env("CONVEYOR_HOST_AGENT_KEY", &key.display().to_string());
    support::set_env(
        "CONVEYOR_HOST_AGENT_STATE_DIR",
        &directory.join("state").display().to_string(),
    );
    support::set_env(
        "CONVEYOR_HOST_AGENT_SSH_BIN",
        &fake_ssh(directory, body, code),
    );
}

/// The agent's `metrics` answer, as the fixed-verb agent prints it.
const METRICS: &str = r#"{"verb":"metrics","mechanism":"launchctl","cpu":{"load_1":0.75,"load_5":0.5,"load_15":0.25,"cores":8},"memory":{"total_bytes":16000000000,"used_bytes":6000000000},"disk":{"mount":"/","total_bytes":1000000000,"used_bytes":400000000,"available_bytes":600000000},"captured_at_unix_ms":1700000000000}"#;

/// P1.1 — a registered host's CPU, memory and disk come back typed, with the sample's timestamp.
///
/// @verify=OPSM.P1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_metric_read_returns_the_hosts_sample() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    register_host(&pg, "example").await;
    let directory = tempfile::tempdir().expect("tempdir");
    configure(directory.path(), METRICS, 0);

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(Role::Admin, "ops.host_metrics", json!({"host": "example"})),
    )
    .await
    .expect("a registered host answers");

    let output = &outcome.body["output"];
    assert_eq!(output["host"], "example");
    assert_eq!(output["mechanism"], "launchctl");
    assert_eq!(output["cpu"]["load_1"], 0.75);
    assert_eq!(output["cpu"]["load_5"], 0.5);
    assert_eq!(output["cpu"]["load_15"], 0.25);
    assert_eq!(output["cpu"]["cores"], 8);
    assert_eq!(output["memory"]["total_bytes"], 16_000_000_000i64);
    assert_eq!(output["memory"]["used_bytes"], 6_000_000_000i64);
    assert_eq!(output["disk"]["mount"], "/");
    assert_eq!(output["disk"]["used_bytes"], 400_000_000i64);
    assert_eq!(output["disk"]["available_bytes"], 600_000_000i64);
    assert_eq!(output["captured_at_unix_ms"], 1_700_000_000_000i64);
}

/// P1.2 — a registered host whose agent fails surfaces the refusal; no metric value is invented.
///
/// @verify=OPSM.P1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_failure_is_a_problem_not_a_value() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    register_host(&pg, "example").await;
    let directory = tempfile::tempdir().expect("tempdir");
    configure(
        directory.path(),
        r#"{"error":{"code":"backend_failed","message":"vm_stat exited 1"}}"#,
        4,
    );

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(Role::Admin, "ops.host_metrics", json!({"host": "example"})),
    )
    .await
    .expect_err("the agent failed");

    assert_eq!(error.status, 502, "{}", error.detail);
    assert_eq!(error.code, "host-unavailable");
    assert!(
        error.detail.contains("backend_failed"),
        "the agent's own code survives: {}",
        error.detail
    );
}

/// P1.2b — an unregistered host refuses with a typed error, before any client exists.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unregistered_host_refuses() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(Role::Admin, "ops.host_metrics", json!({"host": "nowhere"})),
    )
    .await
    .expect_err("nothing is registered under that name");

    assert_eq!(error.status, 404, "{}", error.detail);
    assert_eq!(error.code, "host_not_registered");
}

/// P1.3 — a caller whose stored policy withdraws `ops:read` is refused before the handler.
/// Every built-in role holds the read scope (#1388), so the tenant's override is the way the
/// refusal is expressed; a 403 (not the handler's 404) proves the gate ran first.
///
/// @verify=OPSM.P1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_withheld_scope_is_refused_before_the_handler() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut overrides = BTreeMap::new();
    overrides.insert("ops:read".to_owned(), false);

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request_with_policy(
            Role::Viewer,
            ScopePolicy::new(overrides),
            "ops.host_metrics",
            json!({"host": "example"}),
        ),
    )
    .await
    .expect_err("the scope was withdrawn");

    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");
}
