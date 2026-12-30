//! `@verify=RUP-TENANT.*` — the #2441 connections/tenant-provisioning acceptance scenarios.
//!
//! Run with `bash scripts/ci/tests/tenant_rollup.sh` (or
//! `cargo test -p conveyor-api --test integration tenant_rollup`).
//!
//! * `RUP-TENANT.1` — the committed P1 live receipts record the seven registered rows and a
//!   measured typed probe state each, and the live probe harness refuses to pass without env.
//! * `RUP-TENANT.2` — the committed P2 receipts record the measured consumer calls and the
//!   honest gaps (vlm/ocr consumer gap, `video_gen` unconfigured, `media.generate_image`
//!   NOT-RUN).
//! * `RUP-TENANT.3` — a signup request is queued, an unbound Telegram sender cannot decide it,
//!   and the bound approver's decision is recorded through the real decision door.
//! * `RUP-TENANT.4` — an approved request provisions the tenant, the first user and the
//!   one-time licence token (sealed once, served once at mint); a repeat request provisions
//!   nothing.

use crate::support;

use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use base64::Engine as _;
use conveyor_domain::TenantId;
use conveyor_store::signup;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use uuid::Uuid;

const TEST_JWK_KID: &str = "conveyor-tenant-rollup-test";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn read_json(rel: &str) -> Value {
    let text = std::fs::read_to_string(repo_root().join(rel))
        .unwrap_or_else(|error| panic!("read {rel}: {error}"));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("parse {rel}: {error}"))
}

// ── runtime-generated test JWKS and service-token doors ───────────────────────────────────

/// A throwaway RSA key living only under the process temp dir; removed on drop.
struct TestKey {
    dir: PathBuf,
    key_path: PathBuf,
}

impl Drop for TestKey {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Generate a throwaway RSA key with the host `openssl` and return `(key, JWK n)`.
/// No key material is committed: the key exists only for the signup door tests.
fn generate_test_key() -> (TestKey, String) {
    let dir = std::env::temp_dir().join(format!("conveyor-tenant-rollup-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).expect("create temp key dir");
    let key_path = dir.join("jwks-test-key.pem");
    let generated = Command::new("openssl")
        .args([
            "genpkey",
            "-algorithm",
            "RSA",
            "-pkeyopt",
            "rsa_keygen_bits:2048",
            "-out",
        ])
        .arg(&key_path)
        .output()
        .expect("run openssl genpkey");
    assert!(
        generated.status.success(),
        "openssl genpkey failed: {}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let modulus = Command::new("openssl")
        .arg("rsa")
        .arg("-in")
        .arg(&key_path)
        .args(["-noout", "-modulus"])
        .output()
        .expect("run openssl rsa -modulus");
    assert!(
        modulus.status.success(),
        "openssl rsa -modulus failed: {}",
        String::from_utf8_lossy(&modulus.stderr)
    );
    let stdout = String::from_utf8_lossy(&modulus.stdout);
    let hex = stdout
        .lines()
        .find_map(|line| line.strip_prefix("Modulus="))
        .map(str::trim)
        .map(str::to_owned)
        .unwrap_or_else(|| panic!("no Modulus line in: {stdout}"));
    assert!(
        hex.len() % 2 == 0 && hex.chars().all(|c| c.is_ascii_hexdigit()),
        "unexpected modulus hex"
    );
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).expect("hex pair"))
        .collect();
    let n = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    (TestKey { dir, key_path }, n)
}

async fn jwks_certs(State(body): State<Arc<Value>>) -> Json<Value> {
    Json((*body).clone())
}

/// Serve the test realm's JWKS at `<base>/realms/secure-apps/protocol/openid-connect/certs`.
async fn start_jwks_stub(jwk_n: &str) -> String {
    let jwks = Arc::new(json!({
        "keys": [{
            "kty": "RSA",
            "kid": TEST_JWK_KID,
            "use": "sig",
            "alg": "RS256",
            "n": jwk_n,
            "e": "AQAB"
        }]
    }));
    let app = Router::new()
        .route(
            "/realms/secure-apps/protocol/openid-connect/certs",
            get(jwks_certs),
        )
        .with_state(jwks);
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind jwks stub");
    let addr = listener.local_addr().expect("jwks addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("jwks stub server");
    });
    format!("http://{addr}")
}

fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Sign an RS256 service token with the runtime-generated key via `openssl dgst -sign`,
/// so the test needs no extra JWT crate and the real service-token verifier checks it.
fn service_token(key: &TestKey, issuer: &str, azp: &str, role: &str) -> String {
    let header = json!({"alg": "RS256", "typ": "JWT", "kid": TEST_JWK_KID});
    let claims = json!({
        "iss": issuer,
        "sub": format!("svc-{azp}"),
        "azp": azp,
        "aud": [azp],
        "exp": (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp(),
        "realm_access": { "roles": [role] }
    });
    let signing_input = format!(
        "{}.{}",
        b64url(header.to_string().as_bytes()),
        b64url(claims.to_string().as_bytes())
    );
    let mut child = Command::new("openssl")
        .args(["dgst", "-sha256", "-sign"])
        .arg(&key.key_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn openssl dgst -sign");
    child
        .stdin
        .take()
        .expect("openssl stdin")
        .write_all(signing_input.as_bytes())
        .expect("write the signing input");
    let output = child.wait_with_output().expect("openssl dgst -sign output");
    assert!(
        output.status.success(),
        "openssl dgst -sign failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    format!("{signing_input}.{}", b64url(&output.stdout))
}

// ── provisioning upstream stub ────────────────────────────────────────────────────────────

struct ProvisionStub {
    tenant_id: Uuid,
    users: Mutex<HashMap<String, Uuid>>,
    provision_calls: AtomicUsize,
    issue_token: bool,
}

async fn stub_token() -> Json<Value> {
    Json(json!({"access_token": "svc-token", "expires_in": 3600, "token_type": "Bearer"}))
}

async fn stub_provision(
    State(stub): State<Arc<ProvisionStub>>,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let call = stub.provision_calls.fetch_add(1, Ordering::SeqCst) + 1;
    let keycloak_user_id = body
        .get("keycloak_user_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let token = if stub.issue_token && call == 1 {
        json!("raw-licence-token-once")
    } else {
        Value::Null
    };
    (
        StatusCode::CREATED,
        Json(json!({
            "idempotency_key": body.get("idempotency_key").cloned().unwrap_or(Value::Null),
            "status": "success",
            "tenant_id": stub.tenant_id,
            "keycloak_user_id": keycloak_user_id,
            "already_existed": true,
            "temporary_password": null,
            "licenses": [{"app_key": "conveyor", "license_id": "lic-1", "token": token}],
            "warnings": [],
            "partial_failures": [],
            "replayed": call > 1
        })),
    )
}

async fn stub_find_user(
    State(stub): State<Arc<ProvisionStub>>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    let email = query.get("email").cloned().unwrap_or_default();
    let created = stub.users.lock().expect("stub lock").get(&email).copied();
    match created {
        None => Json(json!([])),
        Some(id) => Json(json!([{"id": id.to_string(), "username": email, "email": email}])),
    }
}

async fn stub_create_user(
    State(stub): State<Arc<ProvisionStub>>,
    Json(body): Json<Value>,
) -> StatusCode {
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    stub.users
        .lock()
        .expect("stub lock")
        .entry(email)
        .or_insert_with(Uuid::now_v7);
    StatusCode::CREATED
}

async fn stub_email(AxumPath(_id): AxumPath<String>) -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn stub_active_licence() -> Json<Value> {
    Json(json!({"active": true, "status": "active", "expires_at": null}))
}

async fn stub_billing(AxumPath(_id): AxumPath<String>) -> Json<Value> {
    Json(
        json!({"data": {"licenses": [{"app_key": "conveyor", "costs": {"billed_cost_usd": "1.20"}}]}, "meta": {}}),
    )
}

async fn stub_costs(AxumPath(_id): AxumPath<String>) -> Json<Value> {
    Json(json!({"data": {"by_project": [], "total_cost_usd": "1.20"}, "meta": {}}))
}

async fn stub_actors(AxumPath(_id): AxumPath<String>) -> Json<Value> {
    Json(json!({"data": {"by_actor": [], "total_cost_usd": "1.20"}, "meta": {}}))
}

async fn start_provision_stub(issue_token: bool) -> (String, Uuid, Arc<ProvisionStub>) {
    let tenant_id = Uuid::now_v7();
    let stub = Arc::new(ProvisionStub {
        tenant_id,
        users: Mutex::new(HashMap::new()),
        provision_calls: AtomicUsize::new(0),
        issue_token,
    });
    let app = Router::new()
        .route("/token", post(stub_token))
        .route(
            "/realms/conveyor/protocol/openid-connect/token",
            post(stub_token),
        )
        .route("/api/provision", post(stub_provision))
        .route("/admin/realms/conveyor/users", get(stub_find_user))
        .route("/admin/realms/conveyor/users", post(stub_create_user))
        .route(
            "/admin/realms/conveyor/users/{id}/execute-actions-email",
            put(stub_email),
        )
        .route("/licenses/active", get(stub_active_licence))
        .route("/api/billing/tenant/{id}", get(stub_billing))
        .route("/api/costs/tenant/{id}", get(stub_costs))
        .route("/api/costs/tenant/{id}/actors", get(stub_actors))
        .with_state(stub.clone());
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind provision stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("provision stub server");
    });
    (format!("http://{addr}"), tenant_id, stub)
}

fn rollup_config(pg: &support::Pg, services_base: &str, jwks_base: &str) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let base = services_base.to_owned();
    let issuer = format!("{jwks_base}/realms/secure-apps");
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "CONVEYOR_SIGNUP_ENABLED" => Some("1".into()),
        "CONVEYOR_SIGNUP_APPROVER_IDS" => Some("4242".into()),
        "CONVEYOR_SIGNUP_INTAKE_ISSUER" | "CONVEYOR_SIGNUP_DECIDER_ISSUER" => Some(issuer.clone()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "LICENCES_BASE_URL"
        | "PROVISIONING_BASE_URL"
        | "BILLING_BASE_URL"
        | "KEYCLOAK_ADMIN_URL" => Some(base.clone()),
        "SERVICE_TOKEN_URL" => Some(format!("{base}/token")),
        "SERVICE_CLIENT_ID" => Some("conveyor-backend".into()),
        "SERVICE_CLIENT_SECRET" => Some("test-secret".into()),
        "KEYCLOAK_ADMIN_REALM" => Some("conveyor".into()),
        "KEYCLOAK_ADMIN_CLIENT_ID" => Some("conveyor-backend".into()),
        "KEYCLOAK_ADMIN_CLIENT_SECRET" => Some("admin-secret".into()),
        _ => None,
    })
    .expect("test config")
}

async fn count_rows(pool: &sqlx::PgPool, table: &str) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table}");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .expect("count rows")
}

// ── RUP-TENANT.1 — P1 registered rows and typed probe states ──────────────────────────────

/// @verify=RUP-TENANT.1 — the committed P1 live receipts record the seven registered rows and
/// a measured typed probe state for each (404 vlm/ocr recorded, never a pass; video_gen
/// NOT-RUN), and the live probe harness refuses to pass without a deployed base URL/bearer.
#[tokio::test]
async fn rup_tenant_1_seven_registered_rows_and_typed_probe_states() {
    let rows = read_json("docs/evidence/live-connections/2026-12-14/rows.json");
    let probes = read_json("docs/evidence/live-connections/2026-12-14/probes.json");
    let services = rows["services"].as_array().expect("services array");
    let by_name: HashMap<&str, &Value> = services
        .iter()
        .map(|row| (row["service"].as_str().expect("service name"), row))
        .collect();

    // Seven GPU services are registered; video_gen is the honest unconfigured row.
    for service in ["inference", "tts", "asr", "image_gen", "vlm", "ocr", "laya"] {
        let row = by_name
            .get(service)
            .unwrap_or_else(|| panic!("row for {service}"));
        assert!(
            matches!(row["source"].as_str(), Some("tenant" | "env")),
            "{service} row source: {}",
            row["source"]
        );
    }
    assert_eq!(by_name["video_gen"]["source"], "unconfigured");
    assert!(by_name["video_gen"]["resolved_url"].is_null());

    // Each probe recorded a measured typed state, never fabricated.
    for service in ["inference", "tts", "asr", "laya"] {
        let probe = &probes[service];
        assert_eq!(probe["state"], "reachable", "{service} probe state");
        assert_eq!(probe["http_status"], 200, "{service} http status");
        assert_eq!(probe["source"], "tenant", "{service} source");
    }
    let image_gen = &probes["image_gen"];
    assert_eq!(image_gen["state"], "reachable");
    assert_eq!(image_gen["http_status"], 200);
    assert_eq!(image_gen["source"], "env");
    for service in ["vlm", "ocr"] {
        let probe = &probes[service];
        assert_eq!(
            probe["state"], "unexpected_status",
            "{service} typed failure"
        );
        assert_eq!(probe["http_status"], 404, "{service} http status");
        assert_eq!(probe["status_class"], "4xx", "{service} status class");
        assert!(
            probe["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("404")),
            "{service} detail: {}",
            probe["detail"]
        );
    }
    for (service, probe) in probes.as_object().expect("probes object") {
        assert!(
            probe["state"]
                .as_str()
                .is_some_and(|state| !state.is_empty()),
            "{service} carries a typed state"
        );
        assert!(
            probe["status_class"].as_str().is_some(),
            "{service} carries a status class"
        );
    }
    assert!(
        probes.get("video_gen").is_none(),
        "video_gen was never probed: it stays NOT-RUN"
    );

    // The live probe harness refuses to pass without deployed env.
    let output = Command::new("bash")
        .arg("scripts/ci/tests/service_connections_live.sh")
        .current_dir(repo_root())
        .env_remove("CONVEYOR_BASE_URL")
        .env_remove("CONVEYOR_TOKEN")
        .output()
        .expect("run service_connections_live.sh");
    assert_eq!(
        output.status.code(),
        Some(77),
        "the live probe harness exits 77 without env: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("NOT-RUN"),
        "the harness names the NOT-RUN state"
    );
}

// ── RUP-TENANT.2 — P2 consumer calls and honest gaps ──────────────────────────────────────

/// @verify=RUP-TENANT.2 — the committed P2 receipts record the measured consumer calls and
/// the honest gaps: the vlm/ocr consumer gap, video_gen unconfigured/NOT-RUN, and
/// media.generate_image NOT-RUN through the public row (never counted as a pass).
#[tokio::test]
async fn rup_tenant_2_five_consumer_calls_and_honest_gaps() {
    let calls = read_json("docs/evidence/live-connections/2026-12-14/calls.json");
    let map = calls.as_object().expect("calls object");
    for action in [
        "produce.speech",
        "media.transcribe",
        "produce.script",
        "laya.classify",
    ] {
        assert!(map.contains_key(action), "measured consumer call {action}");
    }
    assert!(
        calls["produce.speech"]["duration_sec"]
            .as_f64()
            .is_some_and(|seconds| seconds > 0.0),
        "produce.speech duration"
    );
    assert_eq!(calls["produce.speech"]["format"], "wav");
    assert!(
        calls["media.transcribe"]["text"]
            .as_str()
            .is_some_and(|text| !text.is_empty()),
        "media.transcribe text"
    );
    assert!(
        calls["produce.script"]["shots"]
            .as_u64()
            .is_some_and(|shots| shots > 0),
        "produce.script shots"
    );
    assert!(
        calls["laya.classify"]["confidence"]
            .as_f64()
            .is_some_and(|confidence| (0.0..=1.0).contains(&confidence)),
        "laya.classify confidence"
    );
    assert!(
        !map.contains_key("media.generate_image"),
        "the fifth named consumer is NOT-RUN and is never recorded as a measured result"
    );

    let readme = std::fs::read_to_string(
        repo_root().join("docs/evidence/live-connections/2026-12-14/README.md"),
    )
    .expect("read the receipts README");
    assert!(
        readme.contains("media.generate_image") && readme.contains("NOT-RUN"),
        "the image consumer gap is recorded honestly"
    );
    assert!(
        readme.contains("vlm and ocr answer 404"),
        "the vlm/ocr consumer gap is recorded"
    );
    assert!(readme.contains("#2474"), "the gap owner is named");
    assert!(
        readme.contains("video_gen") && readme.contains("unconfigured"),
        "video_gen is recorded unconfigured"
    );
}

// ── RUP-TENANT.3 — P3 signup intake and the bound Telegram approver ───────────────────────

/// @verify=RUP-TENANT.3 — a signup request is queued through the intake door and creates
/// nothing; an unbound Telegram sender cannot decide it; the bound approver's decision is
/// recorded through the real decision door.
#[tokio::test]
async fn rup_tenant_3_bound_telegram_approver_decides_and_unbound_sender_refused() {
    let (key, jwk_n) = generate_test_key();
    let jwks_base = start_jwks_stub(&jwk_n).await;
    let issuer = format!("{jwks_base}/realms/secure-apps");
    let pg = support::Pg::fresh().await;
    let tenants_before = count_rows(&pg.owner, "tenant").await;
    let (stub_base, _tenant_id, _stub) = start_provision_stub(false).await;
    let running =
        support::Running::start_with_config(rollup_config(&pg, &stub_base, &jwks_base)).await;
    let intake = service_token(&key, &issuer, "fr-signup-intake", "fr-signup-intake");
    let decider = service_token(
        &key,
        &issuer,
        "chat-bridge-signup-decider-fr",
        "fr-signup-decide",
    );
    let payload = json!({
        "email": "ann@acme.example",
        "name": "Ann Example",
        "company": "Acme Ltd",
        "message": "early access",
        "source": "web",
        "locale": "en"
    });

    // A caller with no service token is refused at the door.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/signup-approvals/intake",
            None,
            &[],
            Some(payload.clone()),
        )
        .await;
    assert_eq!(status, 401, "the intake door needs a bearer: {body}");

    // The intake service token queues a pending request and creates nothing else.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/signup-approvals/intake",
            Some(&intake),
            &[],
            Some(payload.clone()),
        )
        .await;
    assert_eq!(status, 202, "intake queues the request: {body}");
    assert_eq!(body["status"], "queued", "{body}");
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/signup-approvals/intake",
            Some(&intake),
            &[],
            Some(payload),
        )
        .await;
    assert_eq!(status, 202, "{body}");
    assert_eq!(body["status"], "already_pending", "{body}");
    let pending = signup::list(&pg.runtime, Some("pending"))
        .await
        .expect("list pending");
    assert_eq!(pending.len(), 1, "one pending row per address");
    let id = pending[0].id;
    assert_eq!(pending[0].status, "pending");
    assert!(pending[0].decided_at.is_none());
    assert!(pending[0].tenant_id.is_none());
    assert_eq!(count_rows(&pg.owner, "tenant").await, tenants_before);

    // An unbound Telegram sender cannot decide.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{id}/telegram-decision"),
            Some(&decider),
            &[],
            Some(json!({"action": "approve", "telegramUserId": 9999})),
        )
        .await;
    assert_eq!(status, 403, "an unbound sender is refused: {body}");
    assert_eq!(body["type"], "signup_approver_required", "{body}");
    let still = signup::load(&pg.runtime, id)
        .await
        .expect("load")
        .expect("row");
    assert_eq!(
        still.status, "pending",
        "no decision recorded by the unbound sender"
    );

    // The bound approver decides (reject) and the decision is recorded.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{id}/telegram-decision"),
            Some(&decider),
            &[],
            Some(json!({"action": "reject", "telegramUserId": 4242})),
        )
        .await;
    assert_eq!(status, 200, "the bound approver decides: {body}");
    assert_eq!(body["status"], "rejected", "{body}");
    let decided = signup::load(&pg.runtime, id)
        .await
        .expect("load")
        .expect("row");
    assert_eq!(decided.status, "rejected");
    assert_eq!(decided.decided_via.as_deref(), Some("telegram"));
    assert_eq!(decided.decider_actor.as_deref(), Some("telegram:4242"));
    assert!(decided.decided_at.is_some());
    assert!(decided.tenant_id.is_none());
    assert_eq!(
        count_rows(&pg.owner, "tenant").await,
        tenants_before,
        "a rejected signup provisions nothing"
    );
}

// ── RUP-TENANT.4 — P4 provisioning, first user and the one-time token ─────────────────────

/// @verify=RUP-TENANT.4 — an approved request provisions the tenant, its first admin user and
/// the one-time licence token (served once at mint, sealed once as `licence.token`); a repeat
/// request is already_decided and provisions nothing.
#[tokio::test]
async fn rup_tenant_4_approved_request_provisions_tenant_first_user_and_once_token() {
    let (key, jwk_n) = generate_test_key();
    let jwks_base = start_jwks_stub(&jwk_n).await;
    let issuer = format!("{jwks_base}/realms/secure-apps");
    let pg = support::Pg::fresh().await;
    // The migrated database carries the one tenant 0113_kata_tenant.sql seeds; provisioning
    // adds exactly one more.
    let tenants_before = count_rows(&pg.owner, "tenant").await;
    let (stub_base, provisioning_tenant_id, stub) = start_provision_stub(true).await;
    let running =
        support::Running::start_with_config(rollup_config(&pg, &stub_base, &jwks_base)).await;
    let intake = service_token(&key, &issuer, "fr-signup-intake", "fr-signup-intake");
    let decider = service_token(
        &key,
        &issuer,
        "chat-bridge-signup-decider-fr",
        "fr-signup-decide",
    );

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/signup-approvals/intake",
            Some(&intake),
            &[],
            Some(json!({
                "email": "owner@acme.example",
                "name": "Acme Owner",
                "company": "Acme Ltd",
                "source": "web",
                "locale": "en"
            })),
        )
        .await;
    assert_eq!(status, 202, "{body}");
    let pending = signup::list(&pg.runtime, Some("pending"))
        .await
        .expect("list pending");
    let id = pending[0].id;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{id}/telegram-decision"),
            Some(&decider),
            &[],
            Some(json!({"action": "approve", "telegramUserId": 4242})),
        )
        .await;
    assert_eq!(
        status, 200,
        "the bound approver's approve provisions: {body}"
    );
    assert_eq!(body["status"], "approved", "{body}");
    assert_eq!(
        body["tenant_id"],
        provisioning_tenant_id.to_string(),
        "{body}"
    );
    assert_eq!(stub.provision_calls.load(Ordering::SeqCst), 1);
    assert!(
        !body.to_string().contains("raw-licence-token-once"),
        "the raw licence bearer is never echoed: {body}"
    );

    // Tenant, first admin user and admin membership exist.
    let tenant_row: (String, String) =
        sqlx::query_as("SELECT slug, name FROM tenant WHERE id = $1")
            .bind(provisioning_tenant_id)
            .fetch_one(&pg.owner)
            .await
            .expect("the provisioned tenant row");
    assert_eq!(tenant_row, ("acme-ltd".to_owned(), "Acme Ltd".to_owned()));
    let (admin_user_id, email): (Uuid, String) =
        sqlx::query_as("SELECT id, email FROM app_user WHERE lower(email) = lower($1)")
            .bind("owner@acme.example")
            .fetch_one(&pg.owner)
            .await
            .expect("the first user row");
    assert_eq!(email, "owner@acme.example");
    let tenant = TenantId::from_uuid(provisioning_tenant_id).expect("tenant id");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the tenant");
    let (members, admins, this_user): (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*),
                count(*) FILTER (WHERE role = 'admin'),
                count(*) FILTER (WHERE role = 'admin' AND user_id = $2)
           FROM membership WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .bind(admin_user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("membership counts");
    tx.commit().await.expect("commit");
    assert_eq!((members, admins, this_user), (1, 1, 1));

    // The one-time licence token is sealed once as licence.token; the raw value is not in the
    // response and only one row exists.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the tenant");
    let opened = conveyor_store::secret::open_named_tx(&mut tx, tenant, "licence.token")
        .await
        .expect("the minted bearer is sealed as licence.token");
    let secret_count: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count licence secrets");
    tx.commit().await.expect("commit");
    assert_eq!(opened.as_slice(), &b"raw-licence-token-once"[..]);
    assert_eq!(secret_count, 1);

    // The row records the approved decision and the completed provisioning steps.
    let saved = signup::load(&pg.owner, id)
        .await
        .expect("load")
        .expect("row");
    assert_eq!(saved.status, "approved");
    assert_eq!(saved.decided_via.as_deref(), Some("telegram"));
    assert_eq!(saved.decider_actor.as_deref(), Some("telegram:4242"));
    assert_eq!(saved.tenant_id, Some(provisioning_tenant_id));
    assert_eq!(saved.tenant_slug.as_deref(), Some("acme-ltd"));
    assert_eq!(saved.steps["provision"]["status"], "ok");
    assert_eq!(saved.steps["licence_token"]["status"], "ok");

    // A repeat request is already_decided: no second tenant, user, token or provisioning call.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{id}/telegram-decision"),
            Some(&decider),
            &[],
            Some(json!({"action": "approve", "telegramUserId": 4242})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["status"], "already_decided", "{body}");
    assert_eq!(
        stub.provision_calls.load(Ordering::SeqCst),
        1,
        "the repeat request provisions nothing"
    );
    assert_eq!(
        count_rows(&pg.owner, "tenant").await,
        tenants_before + 1,
        "exactly one tenant was provisioned"
    );
    let signup_users: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM app_user WHERE lower(email) = 'owner@acme.example'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("count signup users");
    assert_eq!(
        signup_users, 1,
        "exactly one first user was provisioned for the signup"
    );
}

// ── RUP-TENANT.5 — P5 removal, removal-retry and resolve lifecycle ────────────────────────

async fn make_super_admin(pg: &support::Pg, login: &str) {
    let subject = format!("dev:{login}");
    sqlx::query(
        "INSERT INTO platform_admin (user_id)
         SELECT id FROM app_user WHERE oidc_subject = $1
         ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(subject)
    .execute(&pg.owner)
    .await
    .expect("grant platform_admin");
}

async fn pending_signup(pg: &support::Pg, email: &str, name: &str) -> signup::SignupRow {
    signup::insert_pending(
        &pg.runtime,
        signup::NewSignup {
            email,
            name,
            company: None,
            message: None,
            locale: Some("en"),
            source: "web",
            intake_client: Some("fr-signup-intake"),
        },
    )
    .await
    .expect("insert the pending signup")
    .expect("a new pending signup row")
}

/// @verify=RUP-TENANT.5 — a provisioned tenant's removal removes the tenant, the first user
/// and the outstanding one-time licence tokens while retaining the request/evidence per the
/// recorded policy; a failed removal retries idempotently; a stuck request resolves with a
/// recorded outcome/evidence and closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rup_tenant_5_removal_retry_and_resolve_follow_the_lifecycle() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    make_super_admin(&pg, "alice").await;
    let (stub_base, stub_tenant, _stub) = start_provision_stub(true).await;
    let running =
        support::Running::start_with_config(rollup_config(&pg, &stub_base, &stub_base)).await;
    let row = pending_signup(&pg, "remove@acme.example", "Remove Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Removal Workspace"})),
        )
        .await;
    assert_eq!(status, 200, "approve provisions the tenant: {body}");
    assert_eq!(body["tenant_id"], stub_tenant.to_string(), "{body}");

    let user_id: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE lower(email) = 'remove@acme.example'")
            .fetch_one(&pg.owner)
            .await
            .expect("the first user exists");
    let tenant = TenantId::from_uuid(stub_tenant).expect("tenant id");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the tenant");
    let secrets_before: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(stub_tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count licence secrets");
    let members_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM membership WHERE tenant_id = $1")
            .bind(stub_tenant)
            .fetch_one(&mut *tx)
            .await
            .expect("count memberships");
    tx.commit().await.expect("commit");
    assert_eq!(secrets_before, 1, "outstanding licence token is sealed");
    assert_eq!(members_before, 1, "first user membership exists");

    // A blocking invite from another tenant makes the user-deletion step fail after the
    // membership and tenant are gone (the recorded failed-removal state).
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope blocker tenant");
    sqlx::query(
        "INSERT INTO invite (tenant_id, email, role, status, invited_by)
         VALUES ($1, 'blocker@example.test', 'member', 'pending', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .expect("insert the blocking invite");
    tx.commit().await.expect("commit blocker");

    // A non-super-admin cannot remove.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal", row.id),
            Some("dev:bob"),
            &[],
            Some(json!({})),
        )
        .await;
    assert_eq!(status, 403, "non-super-admin refused: {body}");

    // Removal fails at the user step; tenant/membership are removed and the record says failed.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"reason": "customer asked for removal"})),
        )
        .await;
    assert_eq!(status, 500, "removal fails at the user step: {body}");
    assert_eq!(body["type"], "removal_failed", "{body}");
    let failed_row = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("the request row survives");
    assert_eq!(failed_row.status, "removed");
    let failed = failed_row.removal.clone().expect("failed removal record");
    assert_eq!(failed["state"], "failed", "{failed}");
    assert_eq!(failed["failed_step"], "user", "{failed}");

    // Clear the blocker; a non-super-admin retry is refused; the super-admin retry converges.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope unblock");
    sqlx::query(
        "DELETE FROM invite WHERE tenant_id = $1 AND lower(email) = 'blocker@example.test'",
    )
    .bind(seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect("delete the blocking invite");
    tx.commit().await.expect("commit unblock");
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal-retry", row.id),
            Some("dev:bob"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 403, "non-super-admin retry refused: {body}");
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal-retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "retry converges: {body}");
    assert_eq!(body["approval"]["status"], "removed", "{body}");
    let converged = body["approval"]["removal"].clone();
    assert_eq!(converged["state"], "removed", "{converged}");
    assert_eq!(converged["outcome"], "removed", "{converged}");
    for step in ["membership", "tenant", "user", "tokens"] {
        assert_eq!(
            converged["steps"][step]["status"], "ok",
            "step {step}: {converged}"
        );
    }

    // Tenant, user, membership and licence tokens are gone; the evidence is retained.
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM tenant WHERE id = $1")
            .bind(stub_tenant)
            .fetch_one(&pg.owner)
            .await
            .expect("count tenants"),
        0,
        "the tenant row is removed"
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM app_user WHERE id = $1")
            .bind(user_id)
            .fetch_one(&pg.owner)
            .await
            .expect("count users"),
        0,
        "the first user is removed"
    );
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope after removal");
    let secrets_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(stub_tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count secrets");
    let members_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM membership WHERE tenant_id = $1")
            .bind(stub_tenant)
            .fetch_one(&mut *tx)
            .await
            .expect("count memberships");
    tx.commit().await.expect("commit");
    assert_eq!(secrets_after, 0, "outstanding licence tokens are revoked");
    assert_eq!(members_after, 0, "membership is removed");
    let retained = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("the request row and evidence survive");
    assert_eq!(retained.status, "removed");
    let retained_removal = retained.removal.expect("retained removal evidence");
    assert_eq!(retained_removal["reason"], "customer asked for removal");
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal-retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "a further retry is a no-op: {body}");
    assert_eq!(
        body["approval"]["removal"], converged,
        "a further retry returns the same removed outcome"
    );

    // A stuck approved request (retry budget exhausted) is resolved with an outcome/evidence
    // and leaves the needs-attention queue.
    let stuck = pending_signup(&pg, "stuck@acme.example", "Stuck Owner").await;
    let stuck_steps = json!({
        "identity": {"status": "ok", "at": "2026-12-01T00:00:00Z"},
        "provision": {"status": "failed", "at": "2026-12-01T00:00:00Z", "code": "upstream_failed"},
        "email": {"status": "pending", "at": "2026-12-01T00:00:00Z"}
    });
    sqlx::query(
        "UPDATE signup_approvals
            SET status = 'approved',
                decided_at = now(),
                decided_by = (SELECT id::text FROM app_user WHERE oidc_subject = 'dev:alice'),
                decided_via = 'onboarding',
                decider_actor = 'super_admin:alice',
                steps = $2,
                steps_attempts = $3
          WHERE id = $1",
    )
    .bind(stuck.id)
    .bind(&stuck_steps)
    .bind(signup::PROVISIONING_RETRY_BUDGET)
    .execute(&pg.owner)
    .await
    .expect("mark the approved request stuck");
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals?status=needs_attention",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = body["items"].as_array().expect("items");
    assert!(
        items.iter().any(|item| item["id"] == stuck.id.to_string()),
        "the stuck request is in the operator queue: {body}"
    );
    let resolve_body = json!({
        "outcome": "abandoned",
        "reason": "provisioning failed after the retry budget",
        "evidence": ["ticket:2440", "run:provision-123"]
    });
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/resolve", stuck.id),
            Some("dev:bob"),
            &[],
            Some(resolve_body.clone()),
        )
        .await;
    assert_eq!(status, 403, "non-super-admin resolve refused: {body}");
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/resolve", stuck.id),
            Some("dev:alice"),
            &[],
            Some(resolve_body),
        )
        .await;
    assert_eq!(status, 200, "the stuck request resolves: {body}");
    assert_eq!(body["approval"]["status"], "removed", "{body}");
    let resolution = &body["approval"]["removal"];
    assert_eq!(resolution["state"], "resolved", "{resolution}");
    assert_eq!(resolution["outcome"], "abandoned", "{resolution}");
    assert_eq!(
        resolution["evidence"],
        json!(["ticket:2440", "run:provision-123"]),
        "{resolution}"
    );
    assert_eq!(
        resolution["attempts"],
        json!(signup::PROVISIONING_RETRY_BUDGET),
        "{resolution}"
    );
    assert!(resolution["resolved_at"].as_str().is_some(), "{resolution}");

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals?status=needs_attention",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = body["items"].as_array().expect("items");
    assert!(
        !items.iter().any(|item| item["id"] == stuck.id.to_string()),
        "the resolved request left the pending queue: {body}"
    );
    let stored = signup::load(&pg.owner, stuck.id)
        .await
        .expect("load")
        .expect("the resolved request row survives");
    assert_eq!(stored.status, "removed");
    assert_eq!(
        stored.removal.expect("resolution evidence")["state"],
        "resolved"
    );
}

/// @verify=CALLBACK.2
#[tokio::test]
async fn a_signup_door_settles_its_caller_before_the_body() {
    use crate::watched_body;
    use conveyor_api::routes::signup::{MAX_DECISION_BODY_BYTES, MAX_INTAKE_BODY_BYTES};

    let (key, jwk_n) = generate_test_key();
    let jwks_base = start_jwks_stub(&jwk_n).await;
    let issuer = format!("{jwks_base}/realms/secure-apps");
    let pg = support::Pg::fresh().await;
    let (stub_base, _tenant_id, _stub) = start_provision_stub(false).await;
    let state = conveyor_api::AppState::connect(rollup_config(&pg, &stub_base, &jwks_base))
        .await
        .expect("the app state");
    let bearer =
        |azp: &str, role: &str| format!("Bearer {}", service_token(&key, &issuer, azp, role));
    let intake = bearer("fr-signup-intake", "fr-signup-intake");
    let decider = bearer("chat-bridge-signup-decider-fr", "fr-signup-decide");
    let intake_path = "/api/signup-approvals/intake".to_owned();
    let decision_path = format!("/api/signup-approvals/{}/telegram-decision", Uuid::now_v7());

    for (path, other_door) in [(&intake_path, &decider), (&decision_path, &intake)] {
        for (case, headers, expected) in [
            ("no token", vec![], 401),
            (
                "not a service token",
                vec![("authorization", "Bearer not-a-jwt")],
                401,
            ),
            (
                "the other door's token",
                vec![("authorization", other_door.as_str())],
                403,
            ),
        ] {
            let (body, polled) = watched_body::watched(1024);
            let (status, answer) = watched_body::post(&state, path, &headers, body).await;
            assert_eq!(status, expected, "{path}, {case}: {answer}");
            assert!(
                !polled.load(Ordering::SeqCst),
                "{path}, {case}: the body was read"
            );
        }
    }

    // The door's own caller is read, up to the route's limit.
    let request = json!({
        "email": "ann@acme.example",
        "name": "Ann Example",
        "message": "early access",
        "source": "web"
    });
    let decision = json!({"action": "approve", "telegramUserId": 9999});
    for (path, token, body, limit, expected) in [
        (&intake_path, &intake, request, MAX_INTAKE_BODY_BYTES, 202),
        // This user is not an approver, which only the body can tell.
        (
            &decision_path,
            &decider,
            decision,
            MAX_DECISION_BODY_BYTES,
            403,
        ),
    ] {
        let headers = [("authorization", token.as_str())];
        let mut body = body.to_string();
        body.push_str(&" ".repeat(limit - body.len()));
        let (status, answer) =
            watched_body::post(&state, path, &headers, body.clone().into()).await;
        assert_eq!(status, expected, "{path}: {answer}");
        if expected == 403 {
            assert_eq!(answer["type"], "signup_approver_required", "{answer}");
        }
        body.push(' ');
        let (status, answer) = watched_body::post(&state, path, &headers, body.into()).await;
        assert_eq!(status, 413, "{path}: {answer}");
    }
}

/// Both routes of the portal that take a free JSON body measure it before it is parsed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tenant_service_body_with_too_many_values_is_refused() {
    use conveyor_api::memory::Pool;

    let (key, jwk_n) = generate_test_key();
    let jwks_base = start_jwks_stub(&jwk_n).await;
    let issuer = format!("{jwks_base}/realms/secure-apps");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (runtime_url, owner_url) = (pg.runtime_url.clone(), pg.owner_url.clone());
    let door = issuer.clone();
    let config = conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_ADMIN_DOOR_ISSUER" | "CONVEYOR_ADMIN_USER_ISSUER" => Some(door.clone()),
        "CONVEYOR_ADMIN_DOOR_AZP" => Some("portal-bff-provisioner".into()),
        "CONVEYOR_ADMIN_DOOR_ROLE" => Some("provision-caller".into()),
        "CONVEYOR_ADMIN_USER_ROLES" => Some("platform-admin".into()),
        _ => None,
    })
    .expect("test config");
    let running = support::Running::start_with_config(config).await;
    let service = service_token(&key, &issuer, "portal-bff-provisioner", "provision-caller");
    let person = service_token(&key, &issuer, "portal", "platform-admin");
    let body = format!("[{}]", vec![r#"{"":0}"#; 400_000].join(","));
    let path = format!(
        "{}/api/admin/tenants/{}/services/inference",
        running.base(),
        seeded.tenant_id
    );
    for (method, url) in [
        (reqwest::Method::PUT, path.clone()),
        (reqwest::Method::POST, format!("{path}/test")),
    ] {
        let response = reqwest::Client::new()
            .request(method, &url)
            .bearer_auth(&service)
            .header("x-forwarded-user-authorization", format!("Bearer {person}"))
            .header("content-type", "application/json")
            .body(body.clone())
            .send()
            .await
            .expect("the route answers");
        let status = response.status().as_u16();
        let answer: Value = response.json().await.expect("a problem");
        assert_eq!(status, 422, "{url}: {answer}");
        assert_eq!(
            answer["detail"], "the body holds too many values",
            "{url}: {answer}"
        );
    }
    let memory = &running.state.memory;
    for _ in 0..200 {
        if memory.used(Pool::General) == 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("{} bytes are still claimed", memory.used(Pool::General));
}
