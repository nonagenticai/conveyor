//! #4770 — an MCP session keeps working whichever instance of the server answers.
//!
//! Two real server instances share one Postgres: a session opened on the first is restored
//! from the shared session store by the second. Each call's own credential decides its rights
//! (the `/mcp` auth gate runs before the session is read), and an unknown or ended session is
//! a 404 that names the session, never the route.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// Provision one human `app_user` and its membership in `tenant` (the same rows the
/// operator's onboarding writes).
async fn provision(pg: &support::Pg, tenant_id: Uuid, subject: &str, role: &str) -> Uuid {
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind) VALUES ($1, $1, 'human')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET kind = excluded.kind
         RETURNING id",
    )
    .bind(subject)
    .fetch_one(&pg.owner)
    .await
    .expect("insert app_user");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, user_id) DO UPDATE SET role = excluded.role",
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(role)
    .execute(&mut *tx)
    .await
    .expect("insert membership");
    tx.commit().await.expect("commit provision");
    user_id
}

/// Open a session on `instance`: `initialize` (which mints the `Mcp-Session-Id`), then the
/// `notifications/initialized` handshake, exactly as an MCP client does.
async fn open_session(instance: &support::Running, token: &str) -> String {
    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/mcp", instance.base()))
        .header("authorization", format!("Bearer {token}"))
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json")
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "conveyor-session-test", "version": "1"}
            }
        }))
        .send()
        .await
        .expect("mcp initialize");
    let status = response.status();
    assert!(status.is_success(), "initialize failed with {status}");
    let session = response
        .headers()
        .get("mcp-session-id")
        .and_then(|value| value.to_str().ok())
        .expect("the server mints a session id")
        .to_owned();
    let _ = response.bytes().await;
    let initialized = client
        .post(format!("{}/mcp", instance.base()))
        .header("authorization", format!("Bearer {token}"))
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json")
        .header("mcp-session-id", &session)
        .json(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
        .send()
        .await
        .expect("mcp initialized notification");
    assert!(
        initialized.status().is_success(),
        "notifications/initialized failed with {}",
        initialized.status()
    );
    session
}

/// End a session through the transport's `DELETE`.
async fn close_session(instance: &support::Running, token: &str, session: &str) {
    let response = reqwest::Client::new()
        .delete(format!("{}/mcp", instance.base()))
        .header("authorization", format!("Bearer {token}"))
        .header("mcp-session-id", session)
        .send()
        .await
        .expect("mcp delete");
    assert!(
        response.status().is_success(),
        "DELETE /mcp failed with {}",
        response.status()
    );
}

/// One JSON-RPC request on `/mcp` (JSON or SSE response), optionally naming a session and
/// carrying a bearer. Returns the HTTP status and the JSON body (a problem document on a
/// transport refusal).
async fn rpc(
    instance: &support::Running,
    token: Option<&str>,
    session: Option<&str>,
    method: &str,
    params: Value,
) -> (u16, Value) {
    let client = reqwest::Client::new();
    let mut request = client
        .post(format!("{}/mcp", instance.base()))
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json");
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    if let Some(session) = session {
        request = request.header("mcp-session-id", session);
    }
    let response = request
        .json(&json!({"jsonrpc": "2.0", "id": 2, "method": method, "params": params}))
        .send()
        .await
        .unwrap_or_else(|error| panic!("mcp {method}: {error}"));
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let bytes = response.bytes().await.unwrap_or_default();
    let body = if content_type.starts_with("text/event-stream") {
        String::from_utf8_lossy(&bytes)
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .filter_map(|data| serde_json::from_str::<Value>(data.trim()).ok())
            .find(|value| value.get("id").is_some())
            .unwrap_or(Value::Null)
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, body)
}

/// The operation names a `tools/list` result exposes, sorted.
fn operations(body: &Value) -> Vec<String> {
    let mut names: Vec<String> = body["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("tools/list returned no tools: {body}"))
        .iter()
        .map(|tool| {
            tool["_meta"]["operation"]
                .as_str()
                .unwrap_or_else(|| panic!("a tool without _meta.operation: {tool}"))
                .to_owned()
        })
        .collect();
    names.sort();
    names
}

/// @verify=MCPSESS.1 — a session opened on one instance is answered on another.
#[tokio::test]
async fn a_session_holds_on_another_instance() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let first = support::Running::start(&pg).await;
    let second = support::Running::start(&pg).await;

    // The session is opened on the first instance ...
    let session = open_session(&first, "dev:alice").await;
    // ... and the next calls of that session reach the second.
    let (status, listed_on_second) = rpc(
        &second,
        Some("dev:alice"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(
        status, 200,
        "tools/list on the second instance: {listed_on_second}"
    );
    let (status, listed_on_first) = rpc(
        &first,
        Some("dev:alice"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(
        status, 200,
        "tools/list on the first instance: {listed_on_first}"
    );
    let second_ops = operations(&listed_on_second);
    let first_ops = operations(&listed_on_first);
    assert!(!first_ops.is_empty(), "the session lists its tools");
    assert_eq!(
        second_ops, first_ops,
        "the second instance answers the session as the first does"
    );

    // A tool call carried by the session through the second answers, and its result is visible
    // through the first: the session is one session on either instance.
    let (status, created) = rpc(
        &second,
        Some("dev:alice"),
        Some(&session),
        "tools/call",
        json!({"name": "projects_create", "arguments": {"title": "an mcp session across instances"}}),
    )
    .await;
    assert_eq!(status, 200, "projects_create on the second: {created}");
    assert_eq!(created["result"]["isError"], false, "{created}");
    let project_id = created["result"]["structuredContent"]["output"]["id"]
        .as_str()
        .expect("the created project id")
        .to_owned();
    let (status, got) = rpc(
        &first,
        Some("dev:alice"),
        Some(&session),
        "tools/call",
        json!({"name": "projects_get", "arguments": {"id": project_id}}),
    )
    .await;
    assert_eq!(status, 200, "projects_get on the first: {got}");
    assert_eq!(got["result"]["isError"], false, "{got}");
    assert_eq!(
        got["result"]["structuredContent"]["output"]["project"]["id"],
        project_id
    );

    first.shutdown().await;
    second.shutdown().await;
}

/// @verify=MCPSESS.2 — the rights follow the credential of the call, and an unauthenticated
/// call is refused before the session is read.
#[tokio::test]
async fn the_rights_follow_the_credential_of_the_call() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    provision(&pg, seeded.tenant_id, "dev:dave", "viewer").await;
    let first = support::Running::start(&pg).await;
    let second = support::Running::start(&pg).await;

    // A session opened by an admin on the first instance, used through both.
    let session = open_session(&first, "dev:alice").await;
    let (status, admin_tools) = rpc(
        &second,
        Some("dev:alice"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(status, 200, "admin tools/list on the second: {admin_tools}");
    let admin = operations(&admin_tools);
    assert!(
        admin.iter().any(|name| name == "projects.create"),
        "{admin:?}"
    );

    // The same session, called with the viewer credential: the rights are the viewer's on
    // either instance, never the admin who opened the session.
    let (status, viewer_tools_second) = rpc(
        &second,
        Some("dev:dave"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(
        status, 200,
        "viewer tools/list on the second: {viewer_tools_second}"
    );
    let viewer_second = operations(&viewer_tools_second);
    let (status, viewer_tools_first) = rpc(
        &first,
        Some("dev:dave"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(
        status, 200,
        "viewer tools/list on the first: {viewer_tools_first}"
    );
    let viewer_first = operations(&viewer_tools_first);
    assert_eq!(
        viewer_first, viewer_second,
        "the same credential sees the same tools on both instances"
    );
    assert!(
        !viewer_second.iter().any(|name| name == "projects.create"),
        "a viewer does not see projects.create: {viewer_second:?}"
    );
    assert!(viewer_second.len() < admin.len());
    let (status, refused) = rpc(
        &second,
        Some("dev:dave"),
        Some(&session),
        "tools/call",
        json!({"name": "projects_create", "arguments": {"title": "viewer cannot create"}}),
    )
    .await;
    assert_eq!(
        status, 200,
        "viewer projects_create on the second: {refused}"
    );
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    assert_eq!(
        refused["result"]["structuredContent"]["status"], 403,
        "the viewer's call is refused as the viewer: {refused}"
    );
    let (status, allowed) = rpc(
        &second,
        Some("dev:alice"),
        Some(&session),
        "tools/call",
        json!({"name": "projects_create", "arguments": {"title": "admin may create"}}),
    )
    .await;
    assert_eq!(
        status, 200,
        "admin projects_create on the second: {allowed}"
    );
    assert_eq!(allowed["result"]["isError"], false, "{allowed}");

    // A call without a valid credential is refused before the session is read: the session
    // exists on the first instance (and in the shared store), yet the second answers 401.
    let (status, missing) = rpc(&second, None, Some(&session), "tools/list", json!({})).await;
    assert_eq!(
        status, 401,
        "a call with no credential is refused: {missing}"
    );
    assert_eq!(missing["type"], "unauthorized", "{missing}");
    let (status, bad) = rpc(
        &second,
        Some("not-a-real-token"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(
        status, 401,
        "a call with an unknown credential is refused: {bad}"
    );
    assert_eq!(bad["type"], "unauthorized", "{bad}");
    // An unknown session named with a bad credential is 401 too, not 404: authentication runs
    // before any session lookup.
    let unknown = format!("unknown-{}", Uuid::now_v7());
    let (status, bad_unknown) = rpc(
        &second,
        Some("not-a-real-token"),
        Some(&unknown),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(
        status, 401,
        "bad credential before session read: {bad_unknown}"
    );
    assert_eq!(bad_unknown["type"], "unauthorized", "{bad_unknown}");

    // The session still answers a valid caller after those refusals.
    let (status, still) = rpc(
        &second,
        Some("dev:dave"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(
        status, 200,
        "the session survives the refused calls: {still}"
    );

    first.shutdown().await;
    second.shutdown().await;
}

/// @verify=MCPSESS.3 — an unknown or ended session is a 404 that names the session.
#[tokio::test]
async fn an_unknown_session_is_named() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let unknown = format!("unknown-{}", Uuid::now_v7());
    let (status, body) = rpc(
        &running,
        Some("dev:alice"),
        Some(&unknown),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(status, 404, "an unknown session: {body}");
    assert_eq!(body["status"], 404, "{body}");
    assert_eq!(body["type"], "mcp_session_unknown", "{body}");
    assert_eq!(body["instance"], "/mcp", "{body}");
    let detail = body["detail"].as_str().unwrap_or("").to_lowercase();
    assert!(
        detail.contains("session"),
        "the answer names the session: {detail}"
    );
    assert!(
        detail.contains("unknown"),
        "the answer says the session is unknown: {detail}"
    );
    assert!(
        detail.contains("new session") && detail.contains("open"),
        "the answer says a new session must be opened: {detail}"
    );
    assert!(
        !detail.contains("route"),
        "an unknown session must not be reported as a missing route: {detail}"
    );

    // A session that ended with DELETE is unknown in the same way.
    let session = open_session(&running, "dev:alice").await;
    let (status, listed) = rpc(
        &running,
        Some("dev:alice"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(status, 200, "the session works before it ends: {listed}");
    close_session(&running, "dev:alice", &session).await;
    let (status, ended) = rpc(
        &running,
        Some("dev:alice"),
        Some(&session),
        "tools/list",
        json!({}),
    )
    .await;
    assert_eq!(status, 404, "an ended session: {ended}");
    assert_eq!(ended["type"], "mcp_session_unknown", "{ended}");
    let ended_detail = ended["detail"].as_str().unwrap_or("").to_lowercase();
    assert!(ended_detail.contains("unknown"), "{ended_detail}");
    assert!(!ended_detail.contains("route"), "{ended_detail}");

    running.shutdown().await;
}
