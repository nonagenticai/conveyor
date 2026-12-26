//! `close-dormant-terms` against a stub token + billing HTTP server.
//!
//! The command mints the service-account token, asserts both role sets, reads the OPEN rows from
//! billing's three config collections and closes each matching tuple by POSTing the mirrored row
//! with `effective_from == effective_until`. The stub serves the token endpoint, the three list
//! routes and the three upsert routes (echoing the posted body as the committed row).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get as route_get, post as route_post};
use axum::{Json, Router};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use conveyor_licenses::commands::close_dormant_terms;
use conveyor_licenses::commands::terms_common::Settings;
use serde_json::{Value, json};

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

const TENANT: &str = "11111111-1111-4111-8111-111111111111";
const ACCESS_PATH: &str = "/api/config/access-charges";
const MARKUP_PATH: &str = "/api/config/markup-rules";
const PRICING_PATH: &str = "/api/config/provider-pricing";

#[derive(Debug, Clone, PartialEq)]
struct Call {
    path: String,
    authorization: Option<String>,
    body: Value,
}

#[derive(Clone)]
struct Stub {
    roles: Arc<Mutex<Vec<String>>>,
    calls: Arc<Mutex<Vec<Call>>>,
    access: Arc<Mutex<Vec<Value>>>,
    markup: Arc<Mutex<Vec<Value>>>,
    pricing: Arc<Mutex<Vec<Value>>>,
}

impl Stub {
    fn new(roles: &[&str]) -> Self {
        Self {
            roles: Arc::new(Mutex::new(
                roles.iter().map(|role| (*role).to_owned()).collect(),
            )),
            calls: Arc::new(Mutex::new(Vec::new())),
            access: Arc::new(Mutex::new(Vec::new())),
            markup: Arc::new(Mutex::new(Vec::new())),
            pricing: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().expect("stub lock").clone()
    }
}

async fn token(axum::extract::State(stub): axum::extract::State<Stub>) -> Json<Value> {
    let roles = stub.roles.lock().expect("stub lock").clone();
    let payload = URL_SAFE_NO_PAD.encode(
        json!({
            "azp": "service-account-licenses",
            "iss": "https://auth.example/realms/secure-apps",
            "realm_access": {"roles": roles},
        })
        .to_string(),
    );
    Json(json!({
        "access_token": format!("header.{payload}.signature"),
        "token_type": "Bearer",
        "expires_in": 3600,
    }))
}

async fn access_list(axum::extract::State(stub): axum::extract::State<Stub>) -> Json<Value> {
    Json(json!({"data": stub.access.lock().expect("stub lock").clone()}))
}

async fn markup_list(axum::extract::State(stub): axum::extract::State<Stub>) -> Json<Value> {
    Json(json!({"data": stub.markup.lock().expect("stub lock").clone()}))
}

async fn pricing_list(axum::extract::State(stub): axum::extract::State<Stub>) -> Json<Value> {
    Json(json!({"data": stub.pricing.lock().expect("stub lock").clone()}))
}

fn record_and_echo(
    stub: &Stub,
    path: &str,
    headers: &HeaderMap,
    body: Value,
) -> (StatusCode, Json<Value>) {
    let authorization = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let mut calls = stub.calls.lock().expect("stub lock");
    calls.push(Call {
        path: path.to_owned(),
        authorization,
        body: body.clone(),
    });
    let id = calls.len();
    drop(calls);
    let mut data = body;
    if let Some(object) = data.as_object_mut() {
        object.insert("id".to_owned(), json!(id));
    }
    (StatusCode::OK, Json(json!({"data": data})))
}

async fn access_post(
    axum::extract::State(stub): axum::extract::State<Stub>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    record_and_echo(&stub, ACCESS_PATH, &headers, body)
}

async fn markup_post(
    axum::extract::State(stub): axum::extract::State<Stub>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    record_and_echo(&stub, MARKUP_PATH, &headers, body)
}

async fn pricing_post(
    axum::extract::State(stub): axum::extract::State<Stub>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    record_and_echo(&stub, PRICING_PATH, &headers, body)
}

async fn start_stub(stub: Stub) -> String {
    let app = Router::new()
        .route("/token", route_post(token))
        .route(ACCESS_PATH, route_get(access_list).post(access_post))
        .route(MARKUP_PATH, route_get(markup_list).post(markup_post))
        .route(PRICING_PATH, route_get(pricing_list).post(pricing_post))
        .with_state(stub);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{address}")
}

fn tenant_file(text: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "close-terms-{}-{}.txt",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, text).expect("write tenant file");
    path
}

fn settings(base: &str, file: &Path) -> Settings {
    Settings {
        metering_url: base.to_owned(),
        token_url: format!("{base}/token"),
        client_id: "service-account-licenses".to_owned(),
        client_secret: "secret".to_owned(),
        tenants_file: file.to_path_buf(),
    }
}

fn access_row(id: i64, service_key: Option<&str>, cadence: &str) -> Value {
    let amount = if service_key.is_none() {
        "5000.00"
    } else {
        "25.00"
    };
    json!({
        "id": id,
        "tenant_id": TENANT,
        "service_key": service_key,
        "amount_usd": amount,
        "cadence": cadence,
        "included_cost_usd": null,
        "effective_from": "2026-09-10T00:00:00+00:00",
        "effective_until": null,
    })
}

fn markup_row(id: i64, byo: Option<bool>) -> Value {
    json!({
        "id": id,
        "tenant_id": TENANT,
        "license_id": null,
        "service_key": null,
        "provider": null,
        "model": null,
        "byo": byo,
        "markup_pct": 20.0,
        "surcharge_input_per_1m_usd": null,
        "surcharge_output_per_1m_usd": null,
        "surcharge_cache_creation_per_1m_usd": null,
        "surcharge_cache_read_per_1m_usd": null,
        "surcharge_per_request_usd": null,
        "effective_from": "2026-09-10T00:00:00+00:00",
        "effective_until": null,
    })
}

fn pricing_row(cost_model: &str) -> Value {
    json!({
        "id": 32,
        "provider": "video-analyzer",
        "model": "local",
        "service_key": "w2v-video-analyzer",
        "rate_class": "cost",
        "cost_model": cost_model,
        "cost_basis": "token",
        "input_per_1m_usd": 283.33333333,
        "output_per_1m_usd": null,
        "cache_creation_per_1m_usd": null,
        "cache_read_per_1m_usd": null,
        "per_request_usd": null,
        "monthly_fixed_cost_usd": null,
        "effective_from": "2026-09-10T00:00:00+00:00",
        "effective_until": null,
    })
}

/// @verify=CDT-1.1
#[tokio::test]
async fn all_closed_rows_are_skipped_with_exit_zero() {
    let stub = Stub::new(&["pricing-writer", "billing-internal"]);
    let base = start_stub(stub.clone()).await;
    let file = tenant_file(&format!("{TENANT}\n"));
    let outcome = close_dormant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 0, "stdout={}", outcome.stdout);
    assert!(
        outcome
            .stdout
            .contains("closed=0 already-closed=5 failed=0"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("all listed rows are closed"),
        "stdout={}",
        outcome.stdout
    );
    assert!(stub.calls().is_empty(), "no POST expected");
}

/// @verify=CDT-1.2
#[tokio::test]
async fn open_rows_are_closed_with_zero_width_intervals() {
    let stub = Stub::new(&["pricing-writer", "billing-internal"]);
    *stub.access.lock().expect("stub lock") = vec![
        access_row(1, None, "monthly"),
        access_row(2, Some("__seat__"), "monthly"),
    ];
    *stub.markup.lock().expect("stub lock") = vec![markup_row(3, None), markup_row(4, Some(true))];
    *stub.pricing.lock().expect("stub lock") = vec![pricing_row("per_token")];
    let base = start_stub(stub.clone()).await;
    let file = tenant_file(&format!("{TENANT}\n"));
    let outcome = close_dormant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 0, "stdout={}", outcome.stdout);
    assert!(
        outcome
            .stdout
            .contains("closed=5 already-closed=0 failed=0"),
        "stdout={}",
        outcome.stdout
    );

    let calls = stub.calls();
    assert_eq!(
        calls.len(),
        5,
        "two access charges, two markups, one pricing row"
    );

    let access: Vec<&Call> = calls.iter().filter(|c| c.path == ACCESS_PATH).collect();
    assert_eq!(access.len(), 2);
    let platform = access
        .iter()
        .find(|call| call.body["service_key"].is_null())
        .expect("platform fee POST");
    assert_eq!(platform.body["tenant_id"], json!(TENANT));
    assert_eq!(platform.body["amount_usd"], json!("5000.00"));
    assert_eq!(platform.body["cadence"], json!("monthly"));
    assert!(platform.body.get("id").is_none());
    assert_eq!(
        platform.body["effective_from"],
        platform.body["effective_until"]
    );
    assert!(platform.body["effective_from"].as_str().is_some());
    let seat = access
        .iter()
        .find(|call| call.body["service_key"] == json!("__seat__"))
        .expect("seat fee POST");
    assert_eq!(seat.body["amount_usd"], json!("25.00"));
    assert_eq!(seat.body["effective_from"], seat.body["effective_until"]);

    let markup: Vec<&Call> = calls.iter().filter(|c| c.path == MARKUP_PATH).collect();
    assert_eq!(markup.len(), 2);
    let plain = markup
        .iter()
        .find(|call| call.body["byo"].is_null())
        .expect("baseline markup POST");
    assert_eq!(plain.body["tenant_id"], json!(TENANT));
    assert_eq!(plain.body["markup_pct"], json!(20.0));
    assert!(plain.body["license_id"].is_null());
    assert!(plain.body["surcharge_input_per_1m_usd"].is_null());
    assert_eq!(plain.body["effective_from"], plain.body["effective_until"]);
    let byo = markup
        .iter()
        .find(|call| call.body["byo"] == json!(true))
        .expect("byo markup POST");
    assert_eq!(byo.body["effective_from"], byo.body["effective_until"]);

    let pricing: Vec<&Call> = calls.iter().filter(|c| c.path == PRICING_PATH).collect();
    assert_eq!(pricing.len(), 1);
    assert_eq!(pricing[0].body["provider"], json!("video-analyzer"));
    assert_eq!(pricing[0].body["model"], json!("local"));
    assert_eq!(pricing[0].body["service_key"], json!("w2v-video-analyzer"));
    assert_eq!(pricing[0].body["rate_class"], json!("cost"));
    assert_eq!(pricing[0].body["cost_model"], json!("per_token"));
    assert_eq!(
        pricing[0].body["effective_from"],
        pricing[0].body["effective_until"]
    );
    assert!(
        pricing[0]
            .authorization
            .as_deref()
            .is_some_and(|value| value.starts_with("Bearer ")),
        "authorization={:?}",
        pricing[0].authorization
    );
}

/// @verify=CDT-1.3
#[tokio::test]
async fn one_time_access_charge_is_refused_without_closing() {
    let stub = Stub::new(&["pricing-writer", "billing-internal"]);
    *stub.access.lock().expect("stub lock") = vec![access_row(1, None, "one_time")];
    let base = start_stub(stub.clone()).await;
    let file = tenant_file(&format!("{TENANT}\n"));
    let outcome = close_dormant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 1, "stdout={}", outcome.stdout);
    assert!(
        outcome
            .stdout
            .contains("cadence='one_time' cannot be closed through this endpoint"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome
            .stdout
            .contains("REFUSED access_charge platform_fee"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        stub.calls().is_empty(),
        "no POST expected for a one_time row"
    );
}

/// @verify=CDT-1.4
#[tokio::test]
async fn shadow_pricing_row_mismatch_is_refused_without_closing() {
    let stub = Stub::new(&["pricing-writer", "billing-internal"]);
    *stub.pricing.lock().expect("stub lock") = vec![pricing_row("per_second")];
    let base = start_stub(stub.clone()).await;
    let file = tenant_file(&format!("{TENANT}\n"));
    let outcome = close_dormant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 1, "stdout={}", outcome.stdout);
    assert!(
        outcome.stdout.contains("REFUSED provider_pricing id=32"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome
            .stdout
            .contains("the live row is not the shadow row this Job was written against"),
        "stdout={}",
        outcome.stdout
    );
    assert!(stub.calls().is_empty(), "no POST expected for a mismatch");
}

/// @verify=CDT-1.5
#[tokio::test]
async fn missing_writer_or_admin_role_exits_two_without_billing_calls() {
    for roles in [vec!["pricing-writer"], vec!["billing-internal"]] {
        let stub = Stub::new(&roles);
        let base = start_stub(stub.clone()).await;
        let file = tenant_file(&format!("{TENANT}\n"));
        let outcome = close_dormant_terms::run(&settings(&base, &file)).await;
        assert_eq!(outcome.code, 2, "roles={roles:?} stdout={}", outcome.stdout);
        assert!(
            outcome.stdout.contains("FATAL token holds none of"),
            "roles={roles:?} stdout={}",
            outcome.stdout
        );
        assert!(
            stub.calls().is_empty(),
            "roles={roles:?}: no billing call may be attempted"
        );
    }
}

/// @verify=CDT-1.6
#[tokio::test]
async fn empty_tenant_file_exits_one() {
    let stub = Stub::new(&["pricing-writer", "billing-internal"]);
    let base = start_stub(stub.clone()).await;
    let file = tenant_file("# no tenants\n");
    let outcome = close_dormant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 1, "stdout={}", outcome.stdout);
    assert!(
        outcome.stdout.contains("FATAL tenant list is empty"),
        "stdout={}",
        outcome.stdout
    );
    assert!(stub.calls().is_empty(), "no billing call expected");
}

/// @verify=CDT-1.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn binary_exposes_close_dormant_terms_subcommand() {
    let help = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .args(["close-dormant-terms", "--help"])
        .env_clear()
        .output()
        .expect("run the binary");
    assert!(help.status.success(), "help output={help:?}");
    let help_stdout = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_stdout.contains("close-dormant-terms"),
        "stdout={help_stdout}"
    );

    let stub = Stub::new(&["pricing-writer", "billing-internal"]);
    let base = start_stub(stub.clone()).await;
    let file = tenant_file(&format!("{TENANT}\n"));
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .args([
            "close-dormant-terms",
            "--tenants-file",
            file.to_str().expect("utf-8 path"),
        ])
        .env_clear()
        .env("METERING_SERVICE_URL", &base)
        .env("SERVICE_TOKEN_URL", format!("{base}/token"))
        .env("SERVICE_CLIENT_ID", "service-account-licenses")
        .env("SERVICE_CLIENT_SECRET", "secret")
        .output()
        .expect("run the binary");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("all listed rows are closed"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("closed=0 already-closed=5 failed=0"),
        "stdout={stdout}"
    );
    assert!(stub.calls().is_empty());
}
