//! #2747 (F9) — `analyse.environment`: target health/login-chain/identity probe using sealed
//! credentials without echoing secrets, Mailpit confirmation retrieval and sanitised static-insert
//! capture, booking/queue window derivation without writes, and clean environment documents.
//!
//! Each acceptance scenario of issue #2747 is one test below, carrying its literal `@verify` tag.

use crate::support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use base64::Engine as _;
use serde_json::{Value, json};

/// One recorded fixture request, so tests can prove only GETs ran and where a bearer went.
#[derive(Clone, Debug)]
struct RecordedRequest {
    method: String,
    path: String,
    authorization: Option<String>,
}

#[derive(Clone)]
struct FixtureUser {
    username: String,
    roles: Vec<String>,
    groups: Vec<String>,
    attributes: BTreeMap<String, String>,
}

#[derive(Clone)]
struct MailpitMessage {
    id: String,
    to: Vec<String>,
    html: String,
}

#[derive(Clone)]
struct FixtureState {
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    users: Arc<Vec<FixtureUser>>,
    messages: Arc<Vec<MailpitMessage>>,
}

struct FixtureServer {
    base: String,
    state: FixtureState,
}

impl FixtureServer {
    async fn start(users: Vec<FixtureUser>, messages: Vec<MailpitMessage>) -> FixtureServer {
        let state = FixtureState {
            requests: Arc::new(Mutex::new(Vec::new())),
            users: Arc::new(users),
            messages: Arc::new(messages),
        };
        let app = axum::Router::new()
            .fallback(handle)
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the fixture server");
        let addr = listener.local_addr().expect("fixture address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        FixtureServer {
            base: format!("http://{addr}"),
            state,
        }
    }

    fn requests(&self) -> Vec<RecordedRequest> {
        self.state
            .requests
            .lock()
            .expect("fixture request lock")
            .clone()
    }
}

fn json_response(status: StatusCode, value: Value) -> Response {
    (status, axum::Json(value)).into_response()
}

async fn handle(State(state): State<FixtureState>, request: Request) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let query = request.uri().query().map(str::to_owned);
    let has_mfa = query
        .as_deref()
        .is_some_and(|value| value.contains("acr_values=mfa"));
    let authorization = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    state
        .requests
        .lock()
        .expect("fixture request lock")
        .push(RecordedRequest {
            method,
            path: path.clone(),
            authorization,
        });

    if path == "/health" {
        return json_response(StatusCode::OK, json!({"status": "ok"}));
    }
    if path == "/admin" {
        let mut response = StatusCode::FOUND.into_response();
        response.headers_mut().insert(
            header::LOCATION,
            axum::http::HeaderValue::from_static("/login"),
        );
        return response;
    }
    if path == "/login" {
        return Html("<html><body><h1>Sign in</h1></body></html>").into_response();
    }
    if path == "/api/v1/messages" {
        let messages: Vec<Value> = state
            .messages
            .iter()
            .map(|message| {
                json!({
                    "ID": message.id,
                    "Subject": "Confirm your booking",
                    "To": message.to.iter().map(|address| json!({"Address": address})).collect::<Vec<_>>(),
                })
            })
            .collect();
        return json_response(
            StatusCode::OK,
            json!({"total": messages.len(), "count": messages.len(), "messages": messages}),
        );
    }

    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() == 2 && segments[0] == "realms" && segments[1] == "demo" {
        return json_response(
            StatusCode::OK,
            json!({"realm": "demo", "claims": ["email", "role"]}),
        );
    }
    if segments.len() == 4 && segments[0] == "realms" && segments[2] == "clients" {
        return json_response(StatusCode::OK, json!({"clientId": segments[3]}));
    }
    if segments.len() == 4 && segments[0] == "realms" && segments[2] == "users" {
        let username = segments[3];
        return match state.users.iter().find(|user| user.username == username) {
            Some(user) => json_response(
                StatusCode::OK,
                json!({
                    "username": user.username,
                    "roles": user.roles,
                    "groups": user.groups,
                    "attributes": user.attributes,
                }),
            ),
            None => json_response(StatusCode::NOT_FOUND, json!({"error": "not_found"})),
        };
    }
    if segments.len() == 5
        && segments[0] == "realms"
        && segments[2] == "protocol"
        && segments[3] == "openid-connect"
        && segments[4] == "auth"
    {
        return json_response(
            StatusCode::OK,
            json!({"acr_values": "mfa", "mfa_required": has_mfa}),
        );
    }
    if segments.len() == 4
        && segments[0] == "api"
        && segments[1] == "v1"
        && segments[2] == "message"
    {
        let id = segments[3];
        return match state.messages.iter().find(|message| message.id == id) {
            Some(message) => json_response(
                StatusCode::OK,
                json!({
                    "ID": message.id,
                    "Subject": "Confirm your booking",
                    "To": message.to.iter().map(|address| json!({"Address": address})).collect::<Vec<_>>(),
                    "HTML": message.html,
                }),
            ),
            None => json_response(StatusCode::NOT_FOUND, json!({"error": "not_found"})),
        };
    }
    json_response(StatusCode::NOT_FOUND, json!({"error": "not_found"}))
}

fn fixture_user(
    username: &str,
    roles: &[&str],
    groups: &[&str],
    attributes: &[(&str, &str)],
) -> FixtureUser {
    FixtureUser {
        username: username.to_owned(),
        roles: roles.iter().map(|role| (*role).to_owned()).collect(),
        groups: groups.iter().map(|group| (*group).to_owned()).collect(),
        attributes: attributes
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect(),
    }
}

async fn invoke(running: &support::Running, input: Value) -> (u16, Value) {
    running
        .invoke("analyse.environment", "dev:alice", input, None, None, None)
        .await
}

async fn create_secret(running: &support::Running, name: &str, value: &str) {
    let (status, body) = running
        .invoke(
            "secrets.create",
            "dev:alice",
            json!({"name": name, "value": value}),
            None,
            None,
            None,
        )
        .await;
    assert!((200..300).contains(&status), "secrets.create: {body}");
}

async fn document_count(pg: &support::Pg) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the document count")
}

async fn download_bytes(running: &support::Running, id: &str) -> Vec<u8> {
    let (status, body) = running
        .invoke(
            "documents.download",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.download: {body}");
    base64::engine::general_purpose::STANDARD
        .decode(
            body["output"]["content_base64"]
                .as_str()
                .expect("the downloaded bytes"),
        )
        .expect("the download base64 decodes")
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn assert_no_secret(text: &str, secrets: &[&str]) {
    for secret in secrets {
        assert!(
            !text.contains(secret),
            "a sealed credential value was echoed in the result or an emitted document"
        );
    }
}

fn emitted_documents(body: &Value) -> Vec<(String, String, String, String)> {
    let documents = &body["output"]["documents"];
    ["descriptor", "accounts", "prerequisites", "setup_log"]
        .into_iter()
        .map(|key| {
            let entry = &documents[key];
            (
                entry["name"].as_str().unwrap_or_default().to_owned(),
                entry["document_id"].as_str().unwrap_or_default().to_owned(),
                entry["content_hash"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                entry["id"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

fn environment_documents(target_url: &str, metadata: Value) -> Value {
    json!({
        "package": "netcare-demo",
        "version": "1.0.0",
        "target_url": target_url,
        "deployed_sha": "a56a3676ed36b48a1d51e327ae3f88c9166fa49c",
        "environment": "demo",
        "generated_at": "2026-12-15T09:00:00Z",
        "metadata": metadata
    })
}

/// @verify=ENV.1 — health, login chain, present/missing users and an unconfigured credential.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn environment_probe_reports_health_login_and_missing_user() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(
        vec![fixture_user(
            "demo.operator",
            &["operator"],
            &["demo-staff"],
            &[("department", "care")],
        )],
        vec![],
    )
    .await;

    let (status, body) = invoke(
        &running,
        json!({
            "base_url": server.base,
            "allow_private_network": true,
            "expected_paths": [
                {"path": "/health", "kind": "health", "expect_status": 200},
                {"path": "/admin", "kind": "login_chain", "expect_status": 302, "expect_redirect_contains": "/login"},
                {"path": "/login", "kind": "login_chain", "expect_status": 200}
            ],
            "identity": {
                "credential_secret": "identity-admin-missing",
                "realm": "demo",
                "client": "demo-web",
                "claim_names": ["email", "role"],
                "role_values": ["operator"],
                "users": [
                    {"username": "demo.operator", "roles": ["operator"], "groups": ["demo-staff"], "attributes": {"department": "care"}},
                    {"username": "demo.missing", "roles": ["operator"], "groups": ["demo-staff"], "attributes": {"department": "care"}}
                ],
                "check_mfa": true
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];

    assert_eq!(output["health"]["state"], "ok", "{output}");
    let health_evidence = output["health"]["evidence"].as_str().unwrap_or_default();
    assert!(
        health_evidence.contains("/health") && health_evidence.contains("200"),
        "health evidence names the path and status: {health_evidence}"
    );
    let chain = output["login_chain"]
        .as_array()
        .expect("the login-chain checks");
    assert_eq!(chain.len(), 2, "{chain:?}");
    assert!(
        chain.iter().all(|check| check["state"] == "ok"),
        "every redirect-chain step is ok: {chain:?}"
    );
    let chain_evidence = chain
        .iter()
        .filter_map(|check| check["evidence"].as_str())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(
        chain_evidence.contains("/admin")
            && chain_evidence.contains("302")
            && chain_evidence.contains("/login"),
        "the redirect chain records the observed status and location: {chain_evidence}"
    );

    let identity = &output["identity"];
    assert_eq!(
        identity["credential"]["state"], "unconfigured",
        "{identity}"
    );
    assert_ne!(identity["credential"]["state"], "ok");
    assert!(
        identity["credential"]["owner_action"]
            .as_str()
            .is_some_and(|action| !action.is_empty()),
        "the unconfigured credential names an owner action: {identity}"
    );

    let users = identity["users"].as_array().expect("the user checks");
    let present = users
        .iter()
        .find(|user| user["username"] == "demo.operator")
        .expect("the present user");
    assert_eq!(present["state"], "ok", "{present}");
    assert!(
        present["roles"]
            .as_array()
            .is_some_and(|roles| roles.iter().any(|role| role == "operator")),
        "{present}"
    );
    assert!(
        present["groups"]
            .as_array()
            .is_some_and(|groups| groups.iter().any(|group| group == "demo-staff")),
        "{present}"
    );
    assert_eq!(present["attributes"]["department"], "care", "{present}");
    let missing = users
        .iter()
        .find(|user| user["username"] == "demo.missing")
        .expect("the missing user");
    assert_eq!(missing["state"], "missing", "{missing}");
    assert!(
        missing["owner_action"]
            .as_str()
            .is_some_and(|action| action.contains("Create")),
        "the missing user carries its owner action: {missing}"
    );

    let checks = output["checks"].as_array().expect("the flattened checks");
    assert!(
        checks.iter().any(|check| {
            check["name"] == "identity_credential" && check["state"] == "unconfigured"
        }),
        "the flattened checks keep the credential unconfigured: {checks:?}"
    );
    assert!(
        server
            .requests()
            .iter()
            .all(|request| request.authorization.is_none()),
        "no credential header is sent when the secret is unconfigured"
    );
    assert!(
        server
            .requests()
            .iter()
            .any(|request| request.method == "GET" && request.path == "/admin"),
        "the admin redirect was observed with a GET"
    );
}

/// @verify=ENV.2 — sealed credentials drive the identity checks and no secret is echoed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn identity_checks_use_sealed_credentials_without_echoing_secrets() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(
        vec![fixture_user(
            "demo.operator",
            &["operator", "manager"],
            &["demo-staff", "booking-reviewers"],
            &[("department", "care"), ("region", "north")],
        )],
        vec![],
    )
    .await;
    let token = "tok-admin-9f3a-super-secret";
    let password = "pw-admin-77-real";
    let cookie = "session=abc123cookie";
    let otp = "otp-9f8e7d6c";
    let secret = json!({
        "token": token,
        "password": password,
        "cookie": cookie,
        "otp": otp
    })
    .to_string();
    create_secret(&running, "identity-admin", &secret).await;

    let (status, body) = invoke(
        &running,
        json!({
            "base_url": server.base,
            "allow_private_network": true,
            "identity": {
                "credential_secret": "identity-admin",
                "realm": "demo",
                "client": "demo-web",
                "claim_names": ["email", "role"],
                "role_values": ["operator", "manager"],
                "users": [
                    {"username": "demo.operator", "roles": ["operator", "manager"], "groups": ["demo-staff", "booking-reviewers"], "attributes": {"department": "care", "region": "north"}}
                ],
                "check_mfa": true
            },
            "documents": environment_documents("https://demo.example", json!({"recording": "env2"}))
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];

    assert_eq!(output["identity"]["credential"]["state"], "ok", "{output}");
    let user = &output["identity"]["users"][0];
    assert_eq!(user["state"], "ok", "{user}");
    assert!(
        user["roles"]
            .as_array()
            .is_some_and(|roles| roles.iter().any(|role| role == "operator")
                && roles.iter().any(|role| role == "manager")),
        "the observed roles are reported: {user}"
    );
    assert!(
        user["groups"]
            .as_array()
            .is_some_and(|groups| groups.iter().any(|group| group == "demo-staff")
                && groups.iter().any(|group| group == "booking-reviewers")),
        "the observed groups are reported: {user}"
    );
    assert_eq!(user["attributes"]["department"], "care", "{user}");
    assert_eq!(user["attributes"]["region"], "north", "{user}");
    let user_evidence = user["evidence"].as_str().unwrap_or_default();
    assert!(
        user_evidence.contains("roles=[") && user_evidence.contains("operator"),
        "the user evidence names the observed roles: {user_evidence}"
    );
    assert!(
        user_evidence.contains("groups=[") && user_evidence.contains("demo-staff"),
        "the user evidence names the observed groups: {user_evidence}"
    );

    let mfa = &output["identity"]["mfa"];
    assert_eq!(mfa["state"], "ok", "{mfa}");
    assert_eq!(mfa["required"], true, "{mfa}");
    assert_eq!(mfa["acr_values"], "mfa", "{mfa}");
    let mfa_evidence = mfa["evidence"].as_str().unwrap_or_default();
    assert!(
        mfa_evidence.contains("acr_values=mfa") && mfa_evidence.contains("mfa_required=true"),
        "the MFA evidence carries the observed requirement: {mfa_evidence}"
    );

    let expected_bearer = format!("Bearer {token}");
    assert!(
        server.requests().iter().any(|request| {
            request.path.contains("/users/demo.operator")
                && request.authorization.as_deref() == Some(expected_bearer.as_str())
        }),
        "the sealed token is used as the bearer on the identity read"
    );
    assert!(
        server.requests().iter().any(|request| {
            request.path.contains("/protocol/openid-connect/auth")
                && request.authorization.as_deref() == Some(expected_bearer.as_str())
        }),
        "the sealed token is used as the bearer on the MFA check"
    );

    let literal_body = body.to_string();
    assert_no_secret(&literal_body, &[token, password, cookie, otp]);

    let documents = output["documents"].as_object().expect("emitted documents");
    assert!(documents.contains_key("descriptor"), "{output}");
    for (name, document_id, _, _) in emitted_documents(&body) {
        let bytes = download_bytes(&running, &document_id).await;
        let text = String::from_utf8(bytes).expect("the document is UTF-8");
        assert!(!name.is_empty(), "each emitted document reports its name");
        assert_no_secret(&text, &[token, password, cookie, otp]);
    }
}

/// @verify=ENV.3 — a real Mailpit message is sanitised, its token redacted and recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mailpit_capture_sanitises_redacts_and_records_message() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let message_html = r#"<!doctype html>
<html lang="nl">
<head><title>Bevestig uw afspraak</title></head>
<body>
  <script>window.track('pixel')</script>
  <p>Hello, <a href="https://demo.example/b/AbCdEf1234567890/confirm">confirm your booking</a></p>
  <div onclick="steal()">your appointment</div>
  <img src="https://tracker.example/pixel.gif" alt="">
  <img src="https://demo.example/static/brand/logo.png" alt="brand">
</body>
</html>"#;
    let message_id = "2fy3YsBY3glkpcXVXz92iM";
    let server = FixtureServer::start(
        vec![],
        vec![MailpitMessage {
            id: message_id.to_owned(),
            to: vec!["demo.burger+1797321732@example.org".to_owned()],
            html: message_html.to_owned(),
        }],
    )
    .await;

    let (status, body) = invoke(
        &running,
        json!({
            "allow_private_network": true,
            "mailpit": {
                "base_url": server.base,
                "recipient": "demo.burger+*@example.org",
                "run_address": "demo.burger+1797321732@example.org",
                "deployed_sha": "a56a3676ed36b48a1d51e327ae3f88c9166fa49c",
                "captured_at": "2026-12-15T08:02:27Z",
                "origin": "https://demo.example"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let mailpit = &body["output"]["mailpit"];
    assert_eq!(mailpit["state"], "captured", "{mailpit}");
    assert_eq!(mailpit["message_id"], message_id, "{mailpit}");
    assert_eq!(mailpit["confirmation_link_found"], true, "{mailpit}");
    let confirmation_link = mailpit["confirmation_link"]
        .as_str()
        .expect("the redacted confirmation link");
    assert!(
        confirmation_link.contains("/b/{token}"),
        "the confirmation link token is redacted: {confirmation_link}"
    );
    assert!(
        !confirmation_link.contains("AbCdEf1234567890"),
        "the raw confirmation token is not echoed: {confirmation_link}"
    );
    let record = &mailpit["capture_record"];
    assert_eq!(record["message_id"], message_id, "{record}");
    assert_eq!(record["captured_at"], "2026-12-15T08:02:27Z", "{record}");
    assert_eq!(
        record["run_address"], "demo.burger+1797321732@example.org",
        "{record}"
    );
    assert_eq!(
        record["deployed_sha"], "a56a3676ed36b48a1d51e327ae3f88c9166fa49c",
        "{record}"
    );
    assert_eq!(record["stripped_scripts"], 1, "{record}");
    assert_eq!(record["stripped_pixels"], 1, "{record}");
    assert_eq!(record["stripped_handlers"], 1, "{record}");
    assert_eq!(record["redacted_links"], 1, "{record}");
    assert_eq!(record["stripped_count"], 4, "{record}");

    let document = &mailpit["document"];
    assert_eq!(document["name"], "mailpit_static_insert.html", "{document}");
    assert_eq!(document["content_type"], "text/html", "{document}");
    assert!(
        is_sha256_hex(document["content_hash"].as_str().unwrap_or_default()),
        "the insert carries its content hash: {document}"
    );
    let document_id = document["document_id"]
        .as_str()
        .expect("the stored insert id");
    let stored = download_bytes(&running, document_id).await;
    assert_eq!(
        record["byte_size"].as_u64(),
        Some(stored.len() as u64),
        "the capture record names the stored byte count: {record}"
    );
    let stored_text = String::from_utf8(stored).expect("the stored insert is UTF-8");
    assert!(!stored_text.contains("<script"), "{stored_text}");
    assert!(!stored_text.contains("tracker.example"), "{stored_text}");
    assert!(!stored_text.contains("onclick"), "{stored_text}");
    assert!(!stored_text.contains("AbCdEf1234567890"), "{stored_text}");
    assert!(stored_text.contains("/b/{token}"), "{stored_text}");
    assert!(
        stored_text.contains("confirm your booking"),
        "{stored_text}"
    );
    assert!(
        stored_text.contains("https://demo.example/static/brand/logo.png"),
        "same-origin brand imagery is kept: {stored_text}"
    );

    // An oversized message is refused by a named size code and stores no second insert.
    let oversized_html = format!("<html><body><p>{}</p></body></html>", "a".repeat(600_000));
    let oversized_server = FixtureServer::start(
        vec![],
        vec![MailpitMessage {
            id: "big-message".to_owned(),
            to: vec!["big@example.org".to_owned()],
            html: oversized_html,
        }],
    )
    .await;
    let (status, body) = invoke(
        &running,
        json!({
            "allow_private_network": true,
            "mailpit": {
                "base_url": oversized_server.base,
                "recipient": "big@example.org",
                "run_address": "big@example.org",
                "deployed_sha": "a56a3676ed36b48a1d51e327ae3f88c9166fa49c",
                "captured_at": "2026-12-15T08:02:27Z"
            }
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| { error["field"] == "mailpit" && error["code"] == "too_large" }),
        "the oversized email is refused by the named size code: {body}"
    );
    assert_eq!(
        document_count(&pg).await,
        1,
        "the oversized message stores no second insert"
    );
}

/// @verify=ENV.4 — no matching message is pending with no insert; loopback needs opt-in.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mailpit_capture_requires_a_real_message_and_private_opt_in() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;

    let (status, body) = invoke(
        &running,
        json!({
            "allow_private_network": true,
            "mailpit": {
                "base_url": server.base,
                "recipient": "nobody@example.org",
                "run_address": "demo.burger+1@example.org",
                "deployed_sha": "deadbeef"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let mailpit = &body["output"]["mailpit"];
    let state = mailpit["state"].as_str().unwrap_or_default();
    assert!(
        state == "pending" || state == "no_message",
        "a missing message is reported pending: {mailpit}"
    );
    assert_eq!(mailpit["reason"], "no_message", "{mailpit}");
    assert!(
        mailpit.get("capture_record").is_none(),
        "no capture record is fabricated: {mailpit}"
    );
    assert!(
        mailpit.get("document").is_none(),
        "no insert document is stored: {mailpit}"
    );
    assert_eq!(
        document_count(&pg).await,
        0,
        "a pending capture stores no insert"
    );

    // The loopback endpoint without the explicit private-network opt-in is refused by name,
    // before a single request reaches the fixture.
    let refusal_server = FixtureServer::start(vec![], vec![]).await;
    let (status, body) = invoke(
        &running,
        json!({
            "mailpit": {
                "base_url": refusal_server.base,
                "recipient": "nobody@example.org",
                "run_address": "demo.burger+1@example.org",
                "deployed_sha": "deadbeef"
            }
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    let refusal = errors
        .iter()
        .find(|error| error["code"] == "private_network_not_allowed")
        .expect("the loopback refusal is a named field error");
    assert_eq!(refusal["field"], "mailpit.base_url", "{refusal}");
    assert!(
        refusal["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("allow_private_network")),
        "the refusal names the opt-in: {refusal}"
    );
    assert!(
        refusal_server.requests().is_empty(),
        "the refused endpoint receives no request"
    );
    assert_eq!(
        document_count(&pg).await,
        0,
        "a refused capture stores no insert"
    );
}

fn windows_input(now: &str, server_base: &str) -> Value {
    json!({
        "base_url": server_base,
        "allow_private_network": true,
        "now": now,
        "expected_paths": [
            {"path": "/health", "kind": "health", "expect_status": 200}
        ],
        "windows": {
            "slot_minutes": 30,
            "booking_notice_minutes": 120,
            "horizon_days": 14,
            "queue_visible_from": "2026-12-16T09:00:00Z",
            "rate_limit_per_hour": 6,
            "per_email_cap": 2,
            "requires_confirmation": true,
            "candidate_slot": "2026-12-17T09:00:00Z"
        }
    })
}

/// @verify=ENV.5 — windows derive with arithmetic, verdicts match, and no write is issued.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn booking_and_queue_windows_derive_without_writes() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;

    let (status, body) = invoke(
        &running,
        windows_input("2026-12-16T09:30:00Z", &server.base),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let windows = &body["output"]["windows"];
    assert_eq!(windows["slot_minutes"], 30, "{windows}");
    assert_eq!(windows["booking_notice_minutes"], 120, "{windows}");
    assert_eq!(windows["horizon_days"], 14, "{windows}");
    assert_eq!(
        windows["queue_visible_from"], "2026-12-16T09:00:00Z",
        "{windows}"
    );
    assert_eq!(windows["rate_limit_per_hour"], 6, "{windows}");
    assert_eq!(windows["per_email_cap"], 2, "{windows}");
    assert_eq!(windows["requires_confirmation"], true, "{windows}");
    assert!(
        windows["confirmation_requirement"]
            .as_str()
            .is_some_and(|value| !value.is_empty()),
        "the confirmation requirement is reported: {windows}"
    );
    assert_eq!(
        windows["earliest_bookable"], "2026-12-16T11:30:00Z",
        "{windows}"
    );
    assert_eq!(
        windows["latest_bookable"], "2026-12-30T09:30:00Z",
        "{windows}"
    );
    assert_eq!(
        windows["queue_window_start"], "2026-12-16T09:00:00Z",
        "{windows}"
    );
    assert_eq!(
        windows["queue_window_end"], "2026-12-30T09:00:00Z",
        "{windows}"
    );
    assert_eq!(
        windows["candidate_slot"], "2026-12-17T09:00:00Z",
        "{windows}"
    );
    assert_eq!(
        windows["slot_verdict"], "inside_booking_window",
        "{windows}"
    );
    assert_eq!(windows["slot_ready"], true, "{windows}");
    assert_eq!(windows["queue_verdict"], "inside_window", "{windows}");
    assert_eq!(windows["evaluated_at"], "2026-12-16T09:30:00Z", "{windows}");
    assert_eq!(windows["readiness"], "ready", "{windows}");
    let arithmetic = windows["arithmetic"]
        .as_array()
        .expect("the arithmetic lines")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" | ");
    for expected in [
        "slot_length = 30 minutes",
        "earliest_bookable",
        "booking_notice(120m)",
        "horizon(14d)",
        "queue_window",
        "rate_limit = 6/hour",
        "per_email_cap = 2",
        "inside_booking_window",
        "inside_window",
    ] {
        assert!(
            arithmetic.contains(expected),
            "the window arithmetic names {expected:?}: {arithmetic}"
        );
    }
    let actions = windows["owner_actions"]
        .as_array()
        .expect("the owner-gated actions");
    for key in ["create_booking", "confirm_booking", "set_dispatch"] {
        let action = actions
            .iter()
            .find(|action| action["key"] == key)
            .unwrap_or_else(|| panic!("owner action {key} is listed: {actions:?}"));
        assert_eq!(action["gated"], true, "{action}");
        assert_eq!(action["performed"], false, "{action}");
    }
    let top_actions = body["output"]["owner_actions"]
        .as_array()
        .expect("the flattened owner actions");
    assert!(
        top_actions
            .iter()
            .any(|action| action["key"] == "create_booking"),
        "{top_actions:?}"
    );

    // Before the visible window: not ready.
    let (status, body) = invoke(
        &running,
        windows_input("2026-12-16T08:30:00Z", &server.base),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let windows = &body["output"]["windows"];
    assert_eq!(
        windows["earliest_bookable"], "2026-12-16T10:30:00Z",
        "{windows}"
    );
    assert_eq!(windows["queue_verdict"], "before_window", "{windows}");
    assert_eq!(windows["readiness"], "not_ready", "{windows}");

    // After the horizon: closed, and the candidate is now before the notice.
    let (status, body) = invoke(
        &running,
        windows_input("2026-12-31T00:00:00Z", &server.base),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let windows = &body["output"]["windows"];
    assert_eq!(windows["queue_verdict"], "after_window", "{windows}");
    assert_eq!(windows["readiness"], "closed", "{windows}");
    assert_eq!(
        windows["slot_verdict"], "before_booking_notice",
        "{windows}"
    );
    assert_eq!(windows["slot_ready"], false, "{windows}");

    let requests = server.requests();
    assert!(!requests.is_empty(), "the health probe reached the fixture");
    assert!(
        requests.iter().all(|request| request.method == "GET"),
        "the probe issued no booking, dispatch or settings write: {requests:?}"
    );
    assert!(
        requests.iter().all(|request| {
            let path = request.path.to_ascii_lowercase();
            !path.contains("booking") && !path.contains("dispatch") && !path.contains("settings")
        }),
        "no write-route was requested: {requests:?}"
    );
    assert_eq!(
        document_count(&pg).await,
        0,
        "the window evaluation stores no document"
    );
}

fn full_environment_input(base: &str, documents: Value) -> Value {
    json!({
        "base_url": base,
        "allow_private_network": true,
        "now": "2026-12-16T09:30:00Z",
        "expected_paths": [
            {"path": "/health", "kind": "health", "expect_status": 200},
            {"path": "/admin", "kind": "login_chain", "expect_status": 302, "expect_redirect_contains": "/login"},
            {"path": "/login", "kind": "login_chain", "expect_status": 200}
        ],
        "identity": {
            "credential_secret": "identity-admin",
            "realm": "demo",
            "client": "demo-web",
            "claim_names": ["email", "role"],
            "role_values": ["operator"],
            "users": [
                {"username": "demo.operator", "roles": ["operator"], "groups": ["demo-staff"], "attributes": {"department": "care"}}
            ],
            "check_mfa": true
        },
        "mailpit": {
            "base_url": base,
            "recipient": "demo.burger+*@example.org",
            "run_address": "demo.burger+1797321732@example.org",
            "deployed_sha": "a56a3676ed36b48a1d51e327ae3f88c9166fa49c",
            "captured_at": "2026-12-15T08:02:27Z",
            "origin": "https://demo.example"
        },
        "windows": {
            "slot_minutes": 30,
            "booking_notice_minutes": 120,
            "horizon_days": 14,
            "queue_visible_from": "2026-12-16T09:00:00Z",
            "rate_limit_per_hour": 6,
            "per_email_cap": 2,
            "requires_confirmation": true,
            "candidate_slot": "2026-12-17T09:00:00Z"
        },
        "documents": documents
    })
}

/// @verify=ENV.6 — environment documents emit clean of secrets; a bad fixture writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn environment_documents_emit_clean_of_secrets() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let message_html = r#"<!doctype html>
<html><body>
  <script>track()</script>
  <p><a href="https://demo.example/b/EnvSixToken123456/confirm">confirm</a></p>
  <img src="https://tracker.example/pixel.gif" alt="">
</body></html>"#;
    let server = FixtureServer::start(
        vec![fixture_user(
            "demo.operator",
            &["operator"],
            &["demo-staff"],
            &[("department", "care")],
        )],
        vec![MailpitMessage {
            id: "msg-env-6".to_owned(),
            to: vec!["demo.burger+1797321732@example.org".to_owned()],
            html: message_html.to_owned(),
        }],
    )
    .await;
    let token = "env6-admin-token-secret";
    let password = "env6-password-secret";
    let cookie = "session=env6-cookie-secret";
    let otp = "env6-otp-secret";
    create_secret(
        &running,
        "identity-admin",
        &json!({
            "token": token,
            "password": password,
            "cookie": cookie,
            "otp": otp
        })
        .to_string(),
    )
    .await;
    let secrets = [token, password, cookie, otp];

    // A fixture with an injected credential fails the scan and writes nothing.
    let (status, body) = invoke(
        &running,
        full_environment_input(
            &server.base,
            environment_documents(
                "https://demo.example",
                json!({"recording": "demo-film", "operator_note": "admin password=Hunter2-Real"}),
            ),
        ),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "documents" && error["code"] == "secret_scan_failed"),
        "the injected credential fails the secret scan: {body}"
    );
    assert!(
        !body.to_string().contains("Hunter2-Real"),
        "the refused secret is not echoed: {body}"
    );
    assert_eq!(
        document_count(&pg).await,
        0,
        "the failing credential fixture writes no document or insert"
    );

    // A fixture with a private hostname also fails the scan and writes nothing.
    let (status, body) = invoke(
        &running,
        full_environment_input(
            &server.base,
            environment_documents(
                "http://mailpit.internal/demo",
                json!({"recording": "demo-film"}),
            ),
        ),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "documents" && error["code"] == "private_reference"),
        "the private hostname fails the private-reference scan: {body}"
    );
    assert_eq!(
        document_count(&pg).await,
        0,
        "the failing private-host fixture writes no document or insert"
    );

    // The passing probe emits the four clean environment documents plus the sanitised insert.
    let good_input = full_environment_input(
        &server.base,
        environment_documents("https://demo.example", json!({"recording": "demo-film"})),
    );
    let (status, body) = invoke(&running, good_input.clone()).await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["overall"], "ready", "{output}");
    assert_eq!(output["mailpit"]["state"], "captured", "{output}");
    let documents = &output["documents"];
    assert_eq!(documents["package"], "netcare-demo", "{documents}");
    assert_eq!(documents["version"], "1.0.0", "{documents}");
    assert_eq!(
        documents["target_url"], "https://demo.example",
        "{documents}"
    );
    assert_eq!(
        documents["deployed_sha"], "a56a3676ed36b48a1d51e327ae3f88c9166fa49c",
        "{documents}"
    );
    assert_eq!(documents["environment"], "demo", "{documents}");
    assert_eq!(
        documents["generated_at"], "2026-12-15T09:00:00Z",
        "{documents}"
    );
    assert!(
        is_sha256_hex(documents["content_hash"].as_str().unwrap_or_default()),
        "the environment documents carry a content hash: {documents}"
    );
    assert!(
        documents["id"]
            .as_str()
            .is_some_and(|id| id.starts_with("environment-")),
        "the environment id is deterministic: {documents}"
    );
    assert_eq!(documents["scan"]["passed"], true, "{documents}");
    assert_eq!(
        documents["scan"]["findings"].as_array().map(Vec::len),
        Some(0),
        "{documents}"
    );
    let owner_actions = documents["owner_actions"]
        .as_array()
        .expect("the owner-gated actions");
    for key in ["create_booking", "confirm_booking", "set_dispatch"] {
        assert!(
            owner_actions.iter().any(|action| action["key"] == key),
            "the documents carry the owner action {key}: {owner_actions:?}"
        );
    }
    let emitted = emitted_documents(&body);
    for (name, document_id, content_hash, id) in &emitted {
        assert!(!name.is_empty(), "every document has a name");
        assert!(
            !document_id.is_empty(),
            "every document has a stored row id"
        );
        assert!(
            is_sha256_hex(content_hash),
            "the document {name} carries its content hash: {content_hash}"
        );
        assert!(!id.is_empty(), "the document {name} has a deterministic id");
    }
    assert_eq!(
        emitted
            .iter()
            .map(|entry| entry.0.as_str())
            .collect::<Vec<_>>(),
        vec![
            "environment.json",
            "accounts.md",
            "prerequisites.md",
            "setup-log.md"
        ],
        "all four environment documents are emitted"
    );
    assert_eq!(
        document_count(&pg).await,
        5,
        "four environment documents plus the Mailpit static insert are stored"
    );
    assert_no_secret(&body.to_string(), &secrets);

    for (name, document_id, _, _) in &emitted {
        let bytes = download_bytes(&running, document_id).await;
        let text = String::from_utf8(bytes).expect("the emitted document is UTF-8");
        assert_no_secret(&text, &secrets);
        assert!(
            !text.contains("127.0.0.1") && !text.contains("localhost"),
            "the document {name} carries no private host reference"
        );
        match name.as_str() {
            "environment.json" => {
                let descriptor: Value =
                    serde_json::from_str(&text).expect("the descriptor is JSON");
                assert_eq!(descriptor["package"], "netcare-demo", "{descriptor}");
                assert_eq!(descriptor["version"], "1.0.0", "{descriptor}");
                assert_eq!(
                    descriptor["target_url"], "https://demo.example",
                    "{descriptor}"
                );
                assert_eq!(
                    descriptor["generated_at"], "2026-12-15T09:00:00Z",
                    "{descriptor}"
                );
                assert_eq!(
                    descriptor["metadata"]["recording"], "demo-film",
                    "{descriptor}"
                );
                assert!(
                    descriptor["owner_actions"]
                        .as_array()
                        .is_some_and(|actions| actions
                            .iter()
                            .any(|action| action["key"] == "create_booking")),
                    "{descriptor}"
                );
                let digests = descriptor["documents"]
                    .as_array()
                    .expect("the descriptor carries document digests");
                for (name, expected_hash) in [
                    ("accounts.md", &documents["accounts"]["content_hash"]),
                    (
                        "prerequisites.md",
                        &documents["prerequisites"]["content_hash"],
                    ),
                    ("setup-log.md", &documents["setup_log"]["content_hash"]),
                ] {
                    assert!(
                        digests.iter().any(|digest| {
                            digest["name"] == name
                                && digest["content_hash"].as_str() == expected_hash.as_str()
                        }),
                        "the descriptor carries the {name} content hash: {digests:?}"
                    );
                }
            }
            "accounts.md" => {
                assert!(text.contains("netcare-demo"), "{text}");
                assert!(text.contains("2026-12-15T09:00:00Z"), "{text}");
                assert!(text.contains("demo.operator"), "{text}");
                assert!(text.contains("operator"), "{text}");
            }
            "prerequisites.md" => {
                assert!(text.contains("netcare-demo"), "{text}");
                assert!(text.contains("2026-12-15T09:00:00Z"), "{text}");
                assert!(text.contains("create_booking"), "{text}");
                assert!(text.contains("Owner-gated actions"), "{text}");
            }
            "setup-log.md" => {
                assert!(
                    text.contains("2026-12-15T09:00:00Z — environment probe (netcare-demo @"),
                    "{text}"
                );
                assert!(
                    documents["accounts"]["content_hash"]
                        .as_str()
                        .is_some_and(|hash| text.contains(hash)),
                    "the setup log records the accounts content hash"
                );
                assert!(
                    text.contains("Owner actions:"),
                    "the setup log entry carries the owner actions: {text}"
                );
            }
            other => panic!("unexpected emitted document {other}"),
        }
    }
    let insert_id = output["mailpit"]["document"]["document_id"]
        .as_str()
        .expect("the stored insert id");
    let insert_text =
        String::from_utf8(download_bytes(&running, insert_id).await).expect("the insert is UTF-8");
    assert_no_secret(&insert_text, &secrets);
    assert!(
        !insert_text.contains("127.0.0.1") && !insert_text.contains("localhost"),
        "the sanitised insert carries no private host reference: {insert_text}"
    );

    // Deterministic ids and hashes: the same probe emits the same document ids and hashes.
    let (status, body2) = invoke(&running, good_input).await;
    assert_eq!(status, 200, "{body2}");
    let second = &body2["output"]["documents"];
    assert_eq!(
        second["id"], documents["id"],
        "the environment id is deterministic across runs"
    );
    assert_eq!(
        second["content_hash"], documents["content_hash"],
        "the environment content hash is deterministic across runs"
    );
    for key in ["descriptor", "accounts", "prerequisites", "setup_log"] {
        assert_eq!(
            second[key]["content_hash"], documents[key]["content_hash"],
            "the {key} content hash is deterministic across runs"
        );
        assert_eq!(
            second[key]["id"], documents[key]["id"],
            "the {key} deterministic id is stable across runs"
        );
    }
    let requests = server.requests();
    assert!(
        requests.iter().all(|request| request.method == "GET"),
        "the environment probe issues only reads: {requests:?}"
    );
}

fn mailpit_input(base_url: &str, recipient: &str, run_address: &str) -> Value {
    json!({
        "allow_private_network": true,
        "mailpit": {
            "base_url": base_url,
            "recipient": recipient,
            "run_address": run_address,
            "deployed_sha": "deadbeef"
        }
    })
}

fn field_refusal<'a>(body: &'a Value, field: &str, code: &str) -> &'a Value {
    body["errors"]
        .as_array()
        .and_then(|errors| {
            errors
                .iter()
                .find(|error| error["field"] == field && error["code"] == code)
        })
        .unwrap_or_else(|| panic!("expected {field}/{code} in {body}"))
}

/// @verify=PROBE-EMAIL.1.1 — a reserved run address is accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reserved_probe_address_is_accepted() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;
    let (status, body) = invoke(
        &running,
        mailpit_input(&server.base, "run@probe.test", "run@probe.test"),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !server.requests().is_empty(),
        "an accepted reserved probe reaches the Mailpit API"
    );
}

/// @verify=PROBE-EMAIL.1.2 — a real-mailbox run address is refused with probe_email_not_reserved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_reserved_run_address_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;
    let (status, body) = invoke(
        &running,
        mailpit_input(&server.base, "*", "adele@a-real-company.com"),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    let refusal = field_refusal(&body, "mailpit.run_address", "probe_email_not_reserved");
    let detail = refusal["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("example.com"),
        "detail names the reserved domains: {refusal}"
    );
    assert!(
        !body.to_string().contains("adele@a-real-company.com"),
        "the refusal never echoes the raw address: {body}"
    );
    assert_eq!(
        document_count(&pg).await,
        0,
        "a refused probe emits no document"
    );
}

/// @verify=PROBE-EMAIL.2.1 — a concrete non-reserved recipient is refused; a wildcard with a reserved run address passes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concrete_recipient_address_must_be_reserved() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;
    let (status, body) = invoke(
        &running,
        mailpit_input(&server.base, "adele@a-real-company.com", "run@probe.test"),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    let refusal = field_refusal(&body, "mailpit.recipient", "probe_email_not_reserved");
    assert!(
        refusal["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("example.org")),
        "the recipient refusal names the accepted reserved domains: {refusal}"
    );
    let (status, body) = invoke(&running, mailpit_input(&server.base, "*", "run@probe.test")).await;
    assert_eq!(
        status, 200,
        "a wildcard recipient with a reserved run address passes: {body}"
    );
}

/// @verify=PROBE-EMAIL.3.1 — a refused probe makes no network call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refused_probe_makes_no_network_call() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;
    let (status, body) = invoke(
        &running,
        mailpit_input(&server.base, "*", "adele@a-real-company.com"),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    field_refusal(&body, "mailpit.run_address", "probe_email_not_reserved");
    assert!(
        server.requests().is_empty(),
        "the refused probe sends zero requests"
    );
    assert_eq!(
        document_count(&pg).await,
        0,
        "no report document is written"
    );
}

/// @verify=PROBE-EMAIL.4.1 — domains normalise; non-ASCII, double-dot and real domains are refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn probe_domain_normalisation_and_non_ascii_refusal() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;
    for address in ["Run@Example.ORG", "run@probe.test."] {
        let (status, body) = invoke(&running, mailpit_input(&server.base, address, address)).await;
        assert_eq!(status, 200, "{address} should be accepted: {body}");
    }
    for address in ["run@ü.example.org", "run@example.com.."] {
        let (status, body) = invoke(&running, mailpit_input(&server.base, "*", address)).await;
        assert_eq!(status, 422, "{address} should be refused: {body}");
        field_refusal(&body, "mailpit.run_address", "probe_email_not_reserved");
    }
}

/// @verify=PROBE-EMAIL.4.2 — every address field the input carries is validated with its field name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_address_field_is_validated() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;
    let (status, body) = invoke(
        &running,
        mailpit_input(&server.base, "adele@a-real-company.com", "run@probe.test"),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    field_refusal(&body, "mailpit.recipient", "probe_email_not_reserved");
    let (status, body) = invoke(
        &running,
        mailpit_input(&server.base, "*", "adele@a-real-company.com"),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    let refusal = field_refusal(&body, "mailpit.run_address", "probe_email_not_reserved");
    let detail = refusal["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("example.com") && detail.contains("example.org"),
        "{refusal}"
    );
}

/// @verify=PROBE-EMAIL.5.1 — the refusal reads no secret, echoes no address and writes no document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refusal_reads_no_secret_and_audits_without_address() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;
    create_secret(&running, "mailpit-token", "super-secret-mailpit-token").await;
    let mut input = mailpit_input(&server.base, "*", "adele@a-real-company.com");
    input["mailpit"]["credential_secret"] = json!("mailpit-token");
    let (status, body) = invoke(&running, input).await;
    assert_eq!(status, 422, "{body}");
    field_refusal(&body, "mailpit.run_address", "probe_email_not_reserved");
    let text = body.to_string();
    assert!(
        !text.contains("adele@a-real-company.com"),
        "no raw address: {text}"
    );
    assert!(
        !text.contains("super-secret-mailpit-token"),
        "no secret: {text}"
    );
    assert!(server.requests().is_empty(), "zero requests reach the stub");
    assert_eq!(
        document_count(&pg).await,
        0,
        "no report document is written"
    );
}

/// @verify=PROBE-EMAIL.5.2 — the reserved-domain refusal precedes any credential lookup.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refusal_precedes_credential_lookup() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let server = FixtureServer::start(vec![], vec![]).await;
    let mut input = mailpit_input(&server.base, "*", "adele@a-real-company.com");
    input["mailpit"]["credential_secret"] = json!("missing-mailpit-token");
    let (status, body) = invoke(&running, input).await;
    assert_eq!(status, 422, "{body}");
    field_refusal(&body, "mailpit.run_address", "probe_email_not_reserved");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors.iter().all(|error| error["code"] != "unconfigured"),
        "the refusal is the reserved-domain guard, not a credential error: {body}"
    );
}
