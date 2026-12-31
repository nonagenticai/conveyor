//! `provision-bdd-playwright` against a real Postgres built by `common` and a stub billing server:
//! a fresh provision creates the netcare tenant, `bdd_playwright` app/plan, `bdd-playwright`
//! bundle and the metered tenant-bundle licence; a re-run writes nothing new; metering
//! unavailability still creates the licence and exits 6; the reference failure codes are kept.

use crate::common;

use std::process::Command;
use std::sync::{Arc, Mutex};

use axum::extract::State as AxumState;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post as route_post;
use axum::{Json, Router};
use conveyor_auth::oauth::ClientCredentials;
use conveyor_licenses::billing::metering::MeteringProvisioner;
use conveyor_licenses::commands::provision_bdd_playwright::{self, APP_KEY, BUNDLE_KEY, TENANT_ID};
use conveyor_licenses::db;
use serde_json::{Value, json};
use uuid::Uuid;

const TENANT: &str = "01a1ff14-338d-7293-93ea-28e5e17ac4b0";

/// `(code, rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly, region_id)`.
type PlanQueryRow = (
    String,
    Option<i32>,
    Option<i32>,
    Option<i32>,
    Option<i32>,
    Option<Uuid>,
);

/// `(id, status, bundle_id, provisioned_by, metering_provisioned_at)`.
type LicenceQueryRow = (
    Uuid,
    String,
    Option<Uuid>,
    Option<String>,
    Option<chrono::DateTime<chrono::Utc>>,
);

// ---------------------------------------------------------------------------------------------
// The billing stub: records every push and answers 200.
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct Call {
    path: String,
}

#[derive(Clone)]
struct Stub {
    calls: Arc<Mutex<Vec<Call>>>,
}

impl Stub {
    fn new() -> Self {
        Self {
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().expect("stub lock").clone()
    }
}

async fn budget_push(
    AxumState(stub): AxumState<Stub>,
    _headers: HeaderMap,
    Json(_body): Json<Value>,
) -> StatusCode {
    stub.calls.lock().expect("stub lock").push(Call {
        path: "/api/budget".to_owned(),
    });
    StatusCode::OK
}

async fn quota_push(
    AxumState(stub): AxumState<Stub>,
    _headers: HeaderMap,
    Json(_body): Json<Value>,
) -> StatusCode {
    stub.calls.lock().expect("stub lock").push(Call {
        path: "/api/quota/config".to_owned(),
    });
    StatusCode::OK
}

async fn token() -> Json<Value> {
    Json(json!({"access_token": "stub-token", "token_type": "Bearer", "expires_in": 3600}))
}

/// Serve the billing stub on its OWN thread and runtime: the binary test blocks its test thread
/// in `Command::output()`, which would starve a stub task hosted on the `#[tokio::test]`
/// current-thread runtime and make every push fail.
fn start_stub(stub: Stub) -> String {
    let (address_tx, address_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("stub runtime");
        runtime.block_on(async move {
            let app = Router::new()
                .route("/api/budget", route_post(budget_push))
                .route("/api/quota/config", route_post(quota_push))
                .route("/token", route_post(token))
                .with_state(stub);
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("bind stub");
            let address = listener.local_addr().expect("stub address");
            let _ = address_tx.send(address);
            let _ = axum::serve(listener, app).await;
        });
    });
    let address = address_rx.recv().expect("stub address");
    format!("http://{address}")
}

fn provisioner(base: &str) -> MeteringProvisioner {
    let creds = ClientCredentials::new(&format!("{base}/token"), "licenses", "secret")
        .expect("client credentials");
    MeteringProvisioner::new(base, Some(creds)).expect("metering provisioner")
}

// ---------------------------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------------------------

/// A migrated database with the `platform` `tenant_owner` row the provision references.
async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    db::migrate(&db.pool).await.expect("migrate");
    sqlx::query(
        "INSERT INTO tenant_owner (key, display_name) VALUES ('platform', 'Platform')
         ON CONFLICT (key) DO NOTHING",
    )
    .execute(&db.pool)
    .await
    .expect("tenant_owner");
    db
}

fn licence_line(stdout: &str) -> &str {
    stdout
        .lines()
        .find(|line| line.starts_with("licence: "))
        .unwrap_or_else(|| panic!("no licence line in stdout:\n{stdout}"))
}

async fn row_count(pool: &sqlx::PgPool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .expect("count rows")
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

/// @verify=BPP-1.1
#[tokio::test]
async fn fresh_provision_creates_catalogue_bundle_licence_and_meters() {
    let db = migrated().await;
    let stub = Stub::new();
    let meter = provisioner(&start_stub(stub.clone()));

    let outcome = provision_bdd_playwright::run(&db.pool, Some(&meter)).await;
    assert_eq!(outcome.code, 0, "stderr={}", outcome.stderr);
    assert!(
        outcome
            .stdout
            .contains("tenant: 01a1ff14-338d-7293-93ea-28e5e17ac4b0 netcare kind=customer"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("app: created bdd_playwright "),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("plan: created standard"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("bundle: created bdd-playwright "),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("bundle_app: inserted"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("tenant_bundle : INSERT"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("APPLIED."),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("provision_tenant_bundle rc=0"),
        "stdout={}",
        outcome.stdout
    );

    // tenant netcare
    let (name, kind, owner): (String, String, String) =
        sqlx::query_as("SELECT name, kind, owner_key FROM tenants WHERE id = $1")
            .bind(TENANT_ID)
            .fetch_one(&db.pool)
            .await
            .expect("tenant row");
    assert_eq!(name, "netcare");
    assert_eq!(kind, "customer");
    assert_eq!(owner, "platform");

    // app bdd_playwright + issuer
    let (app_id, app_name, description, audience): (Uuid, String, Option<String>, String) =
        sqlx::query_as("SELECT id, name, description, audience FROM app WHERE key = $1")
            .bind(APP_KEY)
            .fetch_one(&db.pool)
            .await
            .expect("app row");
    assert_eq!(app_name, "BDD Playwright");
    assert_eq!(
        description.as_deref(),
        Some(
            "Gherkin + playwright-bdd test-suite generation (nonagenticai/bdd_playwright_service)"
        )
    );
    assert_eq!(audience, "platform");
    let issuers: Vec<String> =
        sqlx::query_scalar("SELECT owner_key FROM app_issuer WHERE app_id = $1 ORDER BY owner_key")
            .bind(app_id)
            .fetch_all(&db.pool)
            .await
            .expect("issuers");
    assert_eq!(issuers, vec!["platform".to_owned()]);

    // plan standard
    let (plan_code, rpm, burst, quota, budget, region): PlanQueryRow = sqlx::query_as(
        "SELECT code, rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly, region_id
           FROM plan WHERE app_id = $1 AND code = 'standard'",
    )
    .bind(app_id)
    .fetch_one(&db.pool)
    .await
    .expect("plan row");
    assert_eq!(plan_code, "standard");
    assert_eq!(rpm, Some(600));
    assert_eq!(burst, Some(60));
    assert_eq!(quota, Some(1_000_000));
    assert_eq!(budget, Some(1_000_000_000));
    assert_eq!(region, None);

    // bundle + ensurer + membership
    let bundle_id: Uuid = sqlx::query_scalar("SELECT id FROM bundle WHERE key = $1")
        .bind(BUNDLE_KEY)
        .fetch_one(&db.pool)
        .await
        .expect("bundle row");
    let ensurers: Vec<String> = sqlx::query_scalar(
        "SELECT owner_key FROM bundle_ensurer WHERE bundle_id = $1 ORDER BY owner_key",
    )
    .bind(bundle_id)
    .fetch_all(&db.pool)
    .await
    .expect("ensurers");
    assert_eq!(ensurers, vec!["platform".to_owned()]);
    let bundle_apps: i64 =
        sqlx::query_scalar("SELECT count(*) FROM bundle_app WHERE bundle_id = $1 AND app_id = $2")
            .bind(bundle_id)
            .bind(app_id)
            .fetch_one(&db.pool)
            .await
            .expect("bundle_app count");
    assert_eq!(bundle_apps, 1);

    // the tenant holds the bundle, and holds ONE active licensed service subject
    let holds: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_bundle WHERE tenant_id = $1 AND bundle_id = $2",
    )
    .bind(TENANT_ID)
    .bind(bundle_id)
    .fetch_one(&db.pool)
    .await
    .expect("tenant_bundle count");
    assert_eq!(holds, 1);

    let licences: Vec<LicenceQueryRow> = sqlx::query_as(
        "SELECT id, status, bundle_id, metadata->>'provisioned_by', metering_provisioned_at
               FROM license WHERE tenant_id = $1 AND app_id = $2",
    )
    .bind(TENANT_ID)
    .bind(app_id)
    .fetch_all(&db.pool)
    .await
    .expect("licence rows");
    assert_eq!(licences.len(), 1, "one active licence");
    let (licence_id, status, licence_bundle, provisioned_by, metered_at) = &licences[0];
    assert_eq!(status, "active");
    assert_eq!(*licence_bundle, Some(bundle_id));
    assert_eq!(
        provisioned_by.as_deref(),
        Some("provision_tenant_bundle.py")
    );
    assert!(
        metered_at.is_some(),
        "the stub push stamped metering_provisioned_at"
    );

    let subject_sub: String = sqlx::query_scalar(
        "SELECT s.keycloak_sub FROM license l JOIN subject s ON s.id = l.subject_id WHERE l.id = $1",
    )
    .bind(licence_id)
    .fetch_one(&db.pool)
    .await
    .expect("subject");
    assert_eq!(subject_sub, format!("svc:{TENANT}:{APP_KEY}"));

    let line = licence_line(&outcome.stdout);
    assert!(
        line.contains(&licence_id.to_string()),
        "licence line missing id: {line}"
    );
    assert!(line.contains("status=active"), "licence line: {line}");
    assert!(
        line.contains(&format!("bundle_id={bundle_id}")),
        "licence line: {line}"
    );
    assert!(
        !stub.calls().is_empty(),
        "the fresh insert pushed its metering config"
    );
}

/// @verify=BPP-1.2
#[tokio::test]
async fn rerun_is_idempotent_and_keeps_the_same_licence() {
    let db = migrated().await;
    let stub = Stub::new();
    let meter = provisioner(&start_stub(stub.clone()));

    let first = provision_bdd_playwright::run(&db.pool, Some(&meter)).await;
    assert_eq!(first.code, 0, "stderr={}", first.stderr);
    let first_line = licence_line(&first.stdout).to_owned();
    let pushes_after_first = stub.calls().len();

    let second = provision_bdd_playwright::run(&db.pool, Some(&meter)).await;
    assert_eq!(second.code, 0, "stderr={}", second.stderr);
    assert!(
        second.stdout.contains("app: exists bdd_playwright"),
        "stdout={}",
        second.stdout
    );
    assert!(
        second.stdout.contains("plan: exists standard"),
        "stdout={}",
        second.stdout
    );
    assert!(
        second.stdout.contains("bundle: exists bdd-playwright"),
        "stdout={}",
        second.stdout
    );
    assert!(
        second.stdout.contains("bundle_app: exists"),
        "stdout={}",
        second.stdout
    );
    assert!(
        second.stdout.contains("tenant_bundle : exists"),
        "stdout={}",
        second.stdout
    );
    assert!(
        second
            .stdout
            .contains("summary       : exists=1 adopt=0 insert=0 REFUSE=0"),
        "stdout={}",
        second.stdout
    );
    assert_eq!(licence_line(&second.stdout), first_line);

    assert_eq!(row_count(&db.pool, "tenants").await, 1);
    assert_eq!(row_count(&db.pool, "app").await, 1);
    assert_eq!(row_count(&db.pool, "plan").await, 1);
    assert_eq!(row_count(&db.pool, "bundle").await, 1);
    assert_eq!(row_count(&db.pool, "bundle_app").await, 1);
    assert_eq!(row_count(&db.pool, "tenant_bundle").await, 1);
    assert_eq!(row_count(&db.pool, "license").await, 1);
    assert_eq!(
        stub.calls().len(),
        pushes_after_first,
        "a re-run pushes nothing to billing"
    );
}

/// @verify=BPP-1.3
#[tokio::test]
async fn metering_unavailable_records_pending_and_exits_six() {
    let db = migrated().await;
    let outcome = provision_bdd_playwright::run(&db.pool, None).await;
    assert_eq!(outcome.code, 6, "stderr={}", outcome.stderr);
    assert!(
        outcome.stderr.contains("METERING NOT PROVISIONED"),
        "stderr={}",
        outcome.stderr
    );
    assert!(
        outcome.stdout.contains("provision_tenant_bundle rc=6"),
        "stdout={}",
        outcome.stdout
    );

    let app_id: Uuid = sqlx::query_scalar("SELECT id FROM app WHERE key = $1")
        .bind(APP_KEY)
        .fetch_one(&db.pool)
        .await
        .expect("app id");
    let (licence_id, metered_at): (Uuid, Option<chrono::DateTime<chrono::Utc>>) = sqlx::query_as(
        "SELECT id, metering_provisioned_at FROM license WHERE tenant_id = $1 AND app_id = $2",
    )
    .bind(TENANT_ID)
    .bind(app_id)
    .fetch_one(&db.pool)
    .await
    .expect("licence row");
    assert!(
        metered_at.is_none(),
        "the licence is created with metering_provisioned_at NULL"
    );

    // A re-run with a reachable provisioner finds the licence exists: exit 0, no billing push.
    let stub = Stub::new();
    let meter = provisioner(&start_stub(stub.clone()));
    let rerun = provision_bdd_playwright::run(&db.pool, Some(&meter)).await;
    assert_eq!(rerun.code, 0, "stderr={}", rerun.stderr);
    assert!(
        rerun.stdout.contains(&licence_id.to_string()),
        "stdout={}",
        rerun.stdout
    );
    assert!(
        stub.calls().is_empty(),
        "an existing licence is never pushed to billing again: {:?}",
        stub.calls()
    );
}

/// @verify=BPP-1.4
#[tokio::test]
async fn archived_tenant_and_revoked_bundle_exit_codes() {
    let db = migrated().await;
    let first = provision_bdd_playwright::run(&db.pool, None).await;
    assert_eq!(first.code, 6, "stderr={}", first.stderr);
    let licences_before = row_count(&db.pool, "license").await;

    // An archived tenant is refused with exit 4 and nothing written.
    sqlx::query("UPDATE tenants SET archived_at = now() WHERE id = $1")
        .bind(TENANT_ID)
        .execute(&db.pool)
        .await
        .expect("archive tenant");
    let archived = provision_bdd_playwright::run(&db.pool, None).await;
    assert_eq!(archived.code, 4, "stderr={}", archived.stderr);
    assert!(
        archived.stderr.contains("is ARCHIVED"),
        "stderr={}",
        archived.stderr
    );
    assert_eq!(row_count(&db.pool, "license").await, licences_before);

    // A revoked bundle is refused with exit 1 and nothing written.
    sqlx::query("UPDATE tenants SET archived_at = NULL WHERE id = $1")
        .bind(TENANT_ID)
        .execute(&db.pool)
        .await
        .expect("unarchive tenant");
    sqlx::query("UPDATE bundle SET revoked = true WHERE key = $1")
        .bind(BUNDLE_KEY)
        .execute(&db.pool)
        .await
        .expect("revoke bundle");
    let revoked = provision_bdd_playwright::run(&db.pool, None).await;
    assert_eq!(revoked.code, 1, "stderr={}", revoked.stderr);
    assert!(
        revoked.stderr.contains("not found or revoked"),
        "stderr={}",
        revoked.stderr
    );
    assert_eq!(row_count(&db.pool, "license").await, licences_before);

    // The binary refuses a missing DATABASE_URL with exit 2.
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .args(["provision-bdd-playwright"])
        .output()
        .expect("run the binary");
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("DATABASE_URL is required"),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// @verify=BPP-1.5
#[tokio::test]
async fn binary_exposes_provision_bdd_playwright_subcommand() {
    let help = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .args(["provision-bdd-playwright", "--help"])
        .output()
        .expect("run the binary");
    assert_eq!(help.status.code(), Some(0));
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_text.contains("provision-bdd-playwright"),
        "help does not name the subcommand: {help_text}"
    );

    let db = migrated().await;
    let stub = Stub::new();
    let base = start_stub(stub.clone());
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .env("DATABASE_URL", &db.url)
        .env("METERING_SERVICE_URL", &base)
        .args(["provision-bdd-playwright"])
        .output()
        .expect("run the binary");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("provision_tenant_bundle rc=0"),
        "stdout={stdout}"
    );
    assert!(
        stdout
            .lines()
            .any(|line| line.starts_with("licence: ") && line.contains("status=active")),
        "stdout={stdout}"
    );
}
