#![cfg(unix)]
//! #1444 P2 — dependency health and the whole-stack read: each enabled dependency is a probed
//! row, a down one is marked and never fails the read, and the two tiers (the `platform_admin`
//! grant vs a tenant seat) decide full rows or a redacted summary.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeMap;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::{Role, ScopePolicy};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use uuid::Uuid;

/// A request as `role`, acting as `actor` (the id the platform-admin grant is checked against).
fn request(role: Role, actor: Uuid, action: &str) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input: json!({}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role,
        policy: ScopePolicy::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-ops-dependencies".to_owned()),
        trace_id: Some("trace-ops-dependencies".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// Register one dependency row; the action never accepts an endpoint from a caller.
async fn register(
    pg: &support::Pg,
    name: &str,
    kind: &str,
    endpoint: &str,
    health_path: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO dependency_registry (name, kind, endpoint, health_path) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(name)
    .bind(kind)
    .bind(endpoint)
    .bind(health_path)
    .execute(&pg.runtime)
    .await
    .expect("register the dependency");
}

/// The one global grant (0028), for the platform tier.
async fn grant_platform_admin(pg: &support::Pg, user_id: Uuid) {
    sqlx::query(
        "INSERT INTO platform_admin (user_id) VALUES ($1) ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(user_id)
    .execute(&pg.owner)
    .await
    .expect("grant the platform role");
}

/// A local HTTP surface answering every request with `status` and `body`.
async fn http_serving(status: u16, body: &'static str) -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    let handle = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut buffer = [0u8; 2048];
            let _ = socket.read(&mut buffer).await;
            let reason = if (200..300).contains(&status) {
                "OK"
            } else {
                "Service Unavailable"
            };
            let response = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    (format!("http://{address}"), handle)
}

/// A local TCP surface: a connect succeeds while the listener lives.
async fn tcp_accepting() -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the tcp stub");
    let address = listener.local_addr().expect("stub address");
    let handle = tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            drop(socket);
        }
    });
    (format!("127.0.0.1:{}", address.port()), handle)
}

fn clear_ops_env() {
    support::unset_env("OPS_API_URL");
    support::unset_env("OPS_TOKEN");
    support::unset_env("KUBERNETES_SERVICE_HOST");
    support::unset_env("KUBERNETES_SERVICE_PORT");
    support::unset_env("CONVEYOR_OPS_NAMESPACE");
}

/// P2.1 — every registered dependency is a row naming its status, its checked_at and, when it is
/// down, the reason.
///
/// @verify=OPSM.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_dependency_is_a_row_with_its_status_and_reason() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    grant_platform_admin(&pg, seeded.user_id).await;

    let (up_url, up) = http_serving(200, "ok").await;
    let (down_url, down) = http_serving(503, "down").await;
    let (tcp_address, tcp) = tcp_accepting().await;
    register(&pg, "down-http", "http", &down_url, None).await;
    register(&pg, "up-http", "http", &up_url, Some("/health")).await;
    register(&pg, "up-tcp", "tcp", &tcp_address, None).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(Role::Admin, seeded.user_id, "ops.dependency_health"),
    )
    .await
    .expect("the platform tier reads every row");

    let output = &outcome.body["output"];
    assert_eq!(output["tier"], "platform");
    let rows = output["dependencies"].as_array().expect("rows");
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rows[0]["key"], "down-http");
    assert_eq!(rows[0]["status"], "down");
    assert!(
        rows[0]["reason"]
            .as_str()
            .expect("a down row carries its reason")
            .contains("503"),
        "{}",
        rows[0]["reason"]
    );
    assert_eq!(rows[1]["key"], "up-http");
    assert_eq!(rows[1]["status"], "up");
    assert!(
        rows[1]["checked_at"]
            .as_str()
            .expect("a row carries its timestamp")
            .len()
            > 10
    );
    assert_eq!(rows[2]["key"], "up-tcp");
    assert_eq!(rows[2]["status"], "up");

    up.abort();
    down.abort();
    tcp.abort();
}

/// P2.2 — a down dependency never fails the whole-stack read; the pods section is withheld when
/// the process holds no cluster credential and is read when it does, never inferred.
///
/// @verify=OPSM.P2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_down_dependency_never_fails_the_stack_read() {
    clear_ops_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    grant_platform_admin(&pg, seeded.user_id).await;

    let (up_url, up) = http_serving(200, "ok").await;
    let (down_url, down) = http_serving(503, "down").await;
    register(&pg, "estate-up", "http", &up_url, None).await;
    register(&pg, "estate-down", "http", &down_url, None).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(Role::Admin, seeded.user_id, "ops.stack"),
    )
    .await
    .expect("a down dependency is a row, not a failed read");

    let output = &outcome.body["output"];
    assert_eq!(output["tier"], "platform");
    assert_eq!(output["app"]["status"], "up");
    assert_eq!(
        output["pods"]["state"], "withheld",
        "no credential in this process: {}",
        output["pods"]["reason"]
    );
    assert!(
        output["pods"]["reason"]
            .as_str()
            .expect("the withheld state carries its reason")
            .contains("tools.call")
    );
    let rows = output["dependencies"]["dependencies"]
        .as_array()
        .expect("the full rows");
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0]["key"], "estate-down");
    assert_eq!(rows[0]["status"], "down");
    assert_eq!(rows[1]["key"], "estate-up");
    assert_eq!(rows[1]["status"], "up");

    // The platform lane that carries the cluster credential reads the live pod list.
    let (api_url, api) =
        http_serving(200, r#"{"items":[{"metadata":{"name":"conveyor-1"}}]}"#).await;
    support::set_env("OPS_API_URL", &api_url);
    support::set_env("OPS_TOKEN", "test-token");
    support::set_env("CONVEYOR_OPS_NAMESPACE", "conveyor");
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(Role::Admin, seeded.user_id, "ops.stack"),
    )
    .await
    .expect("the configured platform lane answers");
    let output = &outcome.body["output"];
    assert_eq!(output["pods"]["state"], "ok", "{}", output["pods"]);
    assert_eq!(output["pods"]["namespace"], "conveyor");
    assert_eq!(output["pods"]["count"], 1);
    assert_eq!(output["pods"]["items"][0]["metadata"]["name"], "conveyor-1");
    clear_ops_env();
    api.abort();
    up.abort();
    down.abort();
}

/// P2.3 — the platform caller sees the full estate; a tenant operations seat sees its own app
/// and a redacted health summary; a caller without the read scope is refused before the handler.
///
/// @verify=OPSM.P2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_two_tiers_read_the_same_stack_differently() {
    let pg = support::Pg::fresh().await;
    let platform = support::seed(&pg, "dev-a", "alice", "Alice").await;
    grant_platform_admin(&pg, platform.user_id).await;
    let tenant = support::seed(&pg, "dev-c", "carol", "Carol").await;

    let (up_url, up) = http_serving(200, "ok").await;
    let (down_url, down) = http_serving(503, "down").await;
    register(&pg, "estate-up", "http", &up_url, None).await;
    register(&pg, "estate-down", "http", &down_url, None).await;

    // The tenant tier: the app and the counts, never the estate's names. `dependencies` is
    // required by the declared output schema (#2164), so the tenant body carries an empty list
    // rather than omitting the member.
    let outcome = invoke(
        &pg.runtime,
        registry(),
        tenant.tenant,
        request(Role::Admin, tenant.user_id, "ops.stack"),
    )
    .await
    .expect("a tenant seat reads its stack");
    let output = &outcome.body["output"];
    assert_eq!(output["tier"], "tenant");
    assert_eq!(output["app"]["status"], "up");
    assert_eq!(
        output["dependencies"]["dependencies"],
        json!([]),
        "the tenant tier never sees the estate rows: {}",
        output["dependencies"]
    );
    assert_eq!(output["dependencies"]["summary"]["up"], 1);
    assert_eq!(output["dependencies"]["summary"]["down"], 1);
    assert_eq!(output["dependencies"]["summary"]["total"], 2);

    // The platform tier: the same read, full rows.
    let outcome = invoke(
        &pg.runtime,
        registry(),
        platform.tenant,
        request(Role::Admin, platform.user_id, "ops.stack"),
    )
    .await
    .expect("the platform tier reads the estate");
    let output = &outcome.body["output"];
    assert_eq!(output["tier"], "platform");
    assert_eq!(
        output["dependencies"]["dependencies"]
            .as_array()
            .expect("full rows")
            .len(),
        2
    );

    // A caller whose stored policy withdraws `ops:read` is refused before the handler.
    let mut overrides = BTreeMap::new();
    overrides.insert("ops:read".to_owned(), false);
    let mut withdrawn = request(Role::Viewer, tenant.user_id, "ops.stack");
    withdrawn.policy = ScopePolicy::new(overrides);
    let error = invoke(&pg.runtime, registry(), tenant.tenant, withdrawn)
        .await
        .expect_err("the scope was withdrawn");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");

    up.abort();
    down.abort();
}
