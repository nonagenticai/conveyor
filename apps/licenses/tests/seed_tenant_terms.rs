//! `seed-tenant-terms` against a stub token + billing HTTP server.
//!
//! The command mints the service-account token, decodes its realm roles as a precondition, reads
//! the tenant list and POSTs `{}` to `/api/config/tenants/{id}/terms`, checking billing's own
//! `fully_configured` predicate on the committed response. The stub serves the token endpoint and
//! records every billing call.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::{Path as AxumPath, State as AxumState};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post as route_post;
use axum::{Json, Router};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use conveyor_licenses::commands::seed_tenant_terms;
use conveyor_licenses::commands::terms_common::Settings;
use serde_json::{Value, json};

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

const TENANT: &str = "11111111-1111-4111-8111-111111111111";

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
    status: Arc<Mutex<u16>>,
    fully_configured: Arc<Mutex<bool>>,
}

impl Stub {
    fn new(roles: &[&str]) -> Self {
        Self {
            roles: Arc::new(Mutex::new(
                roles.iter().map(|role| (*role).to_owned()).collect(),
            )),
            calls: Arc::new(Mutex::new(Vec::new())),
            status: Arc::new(Mutex::new(201)),
            fully_configured: Arc::new(Mutex::new(true)),
        }
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().expect("stub lock").clone()
    }
}

async fn token(AxumState(stub): AxumState<Stub>) -> Json<Value> {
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

async fn tenant_terms(
    AxumState(stub): AxumState<Stub>,
    AxumPath(tenant): AxumPath<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let status = *stub.status.lock().expect("stub lock");
    let authorization = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    stub.calls.lock().expect("stub lock").push(Call {
        path: format!("/api/config/tenants/{tenant}/terms"),
        authorization,
        body,
    });
    let fully = *stub.fully_configured.lock().expect("stub lock");
    (
        StatusCode::from_u16(status).expect("status"),
        Json(json!({"data": {
            "platform_fee": {"value": "5000.00", "source": "row"},
            "seat_fee": {"value": "25.00", "source": "row"},
            "markup": {"value": "0", "source": "row"},
            "byo_markup": {"value": "0", "source": "row"},
            "seat_count": 3,
            "seat_basis": "fixed",
            "fully_configured": fully,
        }})),
    )
}

async fn start_stub(stub: Stub) -> String {
    let app = Router::new()
        .route("/token", route_post(token))
        .route(
            "/api/config/tenants/{tenant}/terms",
            route_post(tenant_terms),
        )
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
        "seed-terms-{}-{}.txt",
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

/// @verify=STT-1.1
#[tokio::test]
async fn empty_tenant_list_is_a_successful_no_op() {
    let stub = Stub::new(&["pricing-writer"]);
    let base = start_stub(stub.clone()).await;
    let file = tenant_file("# no commercial tenants\n");
    let outcome = seed_tenant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 0, "stdout={}", outcome.stdout);
    assert!(
        outcome
            .stdout
            .contains("no tenants listed -- nothing to seed"),
        "stdout={}",
        outcome.stdout
    );
    assert!(stub.calls().is_empty(), "no billing call expected");
}

/// @verify=STT-1.2
#[tokio::test]
async fn listed_tenant_posts_empty_body_and_checks_fully_configured() {
    let stub = Stub::new(&["pricing-writer"]);
    let base = start_stub(stub.clone()).await;
    let file = tenant_file(&format!("{TENANT} # synthetic tenant\n"));
    let outcome = seed_tenant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 0, "stdout={}", outcome.stdout);
    assert!(
        outcome.stdout.contains(&format!("OK {TENANT}: HTTP 201")),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("fully_configured=True"),
        "stdout={}",
        outcome.stdout
    );
    let calls = stub.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].path, format!("/api/config/tenants/{TENANT}/terms"));
    assert_eq!(calls[0].body, json!({}));
    assert!(
        calls[0]
            .authorization
            .as_deref()
            .is_some_and(|value| value.starts_with("Bearer ")),
        "authorization={:?}",
        calls[0].authorization
    );
}

/// @verify=STT-1.3
#[tokio::test]
async fn not_fully_configured_tenant_exits_one() {
    let stub = Stub::new(&["pricing-writer"]);
    *stub.status.lock().expect("stub lock") = 200;
    *stub.fully_configured.lock().expect("stub lock") = false;
    let base = start_stub(stub).await;
    let file = tenant_file(&format!("{TENANT}\n"));
    let outcome = seed_tenant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 1, "stdout={}", outcome.stdout);
    assert!(
        outcome
            .stdout
            .contains("FAIL fully_configured=false after a 2xx POST"),
        "stdout={}",
        outcome.stdout
    );
}

/// @verify=STT-1.4
#[tokio::test]
async fn refused_tenant_exits_one() {
    let stub = Stub::new(&["license-admin"]);
    *stub.status.lock().expect("stub lock") = 403;
    let base = start_stub(stub).await;
    let file = tenant_file(&format!("{TENANT}\n"));
    let outcome = seed_tenant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 1, "stdout={}", outcome.stdout);
    assert!(
        outcome
            .stdout
            .contains(&format!("REFUSED {TENANT}: HTTP 403")),
        "stdout={}",
        outcome.stdout
    );
}

/// @verify=STT-1.5
#[tokio::test]
async fn token_without_pricing_writer_role_exits_two_without_writes() {
    let stub = Stub::new(&["offline_access"]);
    let base = start_stub(stub.clone()).await;
    let file = tenant_file(&format!("{TENANT}\n"));
    let outcome = seed_tenant_terms::run(&settings(&base, &file)).await;
    assert_eq!(outcome.code, 2, "stdout={}", outcome.stdout);
    assert!(
        outcome.stdout.contains("FATAL token holds none of"),
        "stdout={}",
        outcome.stdout
    );
    assert!(stub.calls().is_empty(), "no billing write may be attempted");
}

/// @verify=STT-1.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn binary_exposes_seed_tenant_terms_subcommand() {
    let help = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .args(["seed-tenant-terms", "--help"])
        .env_clear()
        .output()
        .expect("run the binary");
    assert!(help.status.success(), "help output={help:?}");
    let help_stdout = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_stdout.contains("seed-tenant-terms"),
        "stdout={help_stdout}"
    );

    let stub = Stub::new(&["pricing-writer"]);
    let base = start_stub(stub.clone()).await;
    let file = tenant_file("# none\n");
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .args([
            "seed-tenant-terms",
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
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("no tenants listed -- nothing to seed"),
        "stdout={}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(stub.calls().is_empty());
}
