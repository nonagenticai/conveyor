//! #4779: the issue list is there right after a fresh start, from the last good copy, and a list
//! that is not loaded yet is never shown as an error or as zero issues.
//!
//! `cargo test -p conveyor-api --test integration issues_cold_start`.

use crate::support;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use uuid::Uuid;

const SLUG: &str = "nonagenticai/conveyor";

async fn register_repository(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    slug: &str,
    alias: &str,
    token: &str,
) {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the repository fixture");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        tenant,
        alias,
        token.as_bytes(),
        "tenant",
    )
    .await
    .expect("seal the repository credential");
    conveyor_store::repository::create_repository_tx(
        &mut tx,
        tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: format!("https://github.com/{slug}.git"),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("register the repository");
    tx.commit().await.expect("commit the repository fixture");
}

async fn seeded_tenant(pg: &support::Pg) -> support::Seeded {
    let seeded = support::seed(pg, "public", "alice", "Alice").await;
    register_repository(pg, seeded.tenant, SLUG, "github.read", "read-token").await;
    seeded
}

fn config(
    pg: &support::Pg,
    token: Option<&str>,
    github_base: Option<&str>,
) -> conveyor_api::Config {
    config_with(pg, token, github_base, None, None, None)
}

fn config_with(
    pg: &support::Pg,
    token: Option<&str>,
    github_base: Option<&str>,
    designs_pack_root: Option<&str>,
    web_root: Option<&str>,
    public_repository: Option<&str>,
) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let token = token.map(str::to_owned);
    let github_base = github_base.map(str::to_owned);
    let designs_pack_root = designs_pack_root.map(str::to_owned);
    let web_root = web_root.map(str::to_owned);
    let public_repository = public_repository.map(str::to_owned);
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_PUBLIC_TENANT" => Some("public".into()),
        "CONVEYOR_PUBLIC_REPOSITORY" => public_repository.clone(),
        "CONVEYOR_DESIGN_PACK_ROOT" => designs_pack_root.clone(),
        "CONVEYOR_WEB_ROOT" => web_root.clone(),
        "GITHUB_READ_TOKEN" => token.clone(),
        "CONVEYOR_GITHUB_API_BASE" => github_base.clone(),
        _ => None,
    })
    .expect("test config")
}

async fn signed_in_get(running: &support::Running, path: &str) -> reqwest::Response {
    signed_in_as(running, "dev:alice", path).await
}

async fn signed_in_as(running: &support::Running, token: &str, path: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("{}{path}", running.base()))
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .expect("http request")
}

async fn anonymous_get(running: &support::Running, path: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("{}{path}", running.base()))
        .send()
        .await
        .expect("http request")
}

async fn health_get(running: &support::Running) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("{}/health/live", running.base()))
        .send()
        .await
        .expect("health request")
}

fn issue(number: u64, title: &str, state: &str) -> Value {
    json!({
        "number": number,
        "title": title,
        "state": state,
        "state_reason": if state == "closed" { Value::String("completed".into()) } else { Value::Null },
        "html_url": format!("https://github.com/nonagenticai/conveyor/issues/{number}"),
        "updated_at": "2026-11-29T00:00:00Z",
        "created_at": "2026-11-01T00:00:00Z",
        "labels": [{"name": "unit", "color": "1D76DB"}],
    })
}

fn empty_queue() -> Value {
    json!({"data": {"repository": {"pullRequests": {"nodes": []}, "refs": {"nodes": []}}}})
}

fn header_str<'a>(
    response: &'a reqwest::Response,
    name: reqwest::header::HeaderName,
) -> Option<&'a str> {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
}

fn retry_after(response: &reqwest::Response) -> Option<String> {
    header_str(response, reqwest::header::RETRY_AFTER).map(str::to_owned)
}

// ── Stub GitHub servers ─────────────────────────────────────────────────────────────────────

/// A multi-repository GitHub stub: routes every `/repos/{owner}/{repo}` path and records hits.
#[derive(Clone, Default)]
struct ScopedStub {
    repos: Arc<HashMap<String, (Value, Value)>>,
    hits: Arc<Mutex<HashMap<String, usize>>>,
    auth: Arc<Mutex<HashMap<String, String>>>,
}

impl ScopedStub {
    fn record(&self, slug: &str, headers: &HeaderMap) {
        *self
            .hits
            .lock()
            .expect("stub hits")
            .entry(slug.to_owned())
            .or_insert(0) += 1;
        if let Some(auth) = headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
        {
            self.auth
                .lock()
                .expect("stub auth")
                .insert(slug.to_owned(), auth.to_owned());
        }
    }

    fn hits_for(&self, slug: &str) -> usize {
        self.hits
            .lock()
            .expect("stub hits")
            .get(slug)
            .copied()
            .unwrap_or(0)
    }

    fn total_hits(&self) -> usize {
        self.hits.lock().expect("stub hits").values().sum()
    }
}

async fn scoped_issues(
    State(stub): State<ScopedStub>,
    Path((owner, repo)): Path<(String, String)>,
    headers: HeaderMap,
) -> Json<Value> {
    let slug = format!("{owner}/{repo}");
    stub.record(&slug, &headers);
    Json(
        stub.repos
            .get(&slug)
            .map(|(issues, _)| issues.clone())
            .unwrap_or_else(|| json!([])),
    )
}

async fn scoped_pulls(
    State(stub): State<ScopedStub>,
    Path((owner, repo)): Path<(String, String)>,
    headers: HeaderMap,
) -> Json<Value> {
    let slug = format!("{owner}/{repo}");
    stub.record(&slug, &headers);
    Json(
        stub.repos
            .get(&slug)
            .map(|(_, pulls)| pulls.clone())
            .unwrap_or_else(|| json!([])),
    )
}

async fn scoped_graphql(State(stub): State<ScopedStub>, headers: HeaderMap) -> Json<Value> {
    stub.record(SLUG, &headers);
    Json(empty_queue())
}

async fn start_scoped_stub(repos: HashMap<String, (Value, Value)>) -> (String, ScopedStub) {
    let stub = ScopedStub {
        repos: Arc::new(repos),
        ..ScopedStub::default()
    };
    let app = Router::new()
        .route("/repos/{owner}/{repo}/issues", get(scoped_issues))
        .route("/repos/{owner}/{repo}/pulls", get(scoped_pulls))
        .route("/graphql", post(scoped_graphql))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), stub)
}

/// A stub whose issues request can fail and which counts every attempt (with its time).
#[derive(Clone)]
struct FlakyStub {
    issues: Value,
    fail: Arc<AtomicBool>,
    calls: Arc<AtomicUsize>,
    times: Arc<Mutex<Vec<Instant>>>,
}

impl FlakyStub {
    fn new(issues: Value) -> FlakyStub {
        FlakyStub {
            issues,
            fail: Arc::new(AtomicBool::new(false)),
            calls: Arc::new(AtomicUsize::new(0)),
            times: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

async fn flaky_issues(State(stub): State<FlakyStub>) -> Response {
    stub.calls.fetch_add(1, Ordering::SeqCst);
    stub.times.lock().expect("stub times").push(Instant::now());
    if stub.fail.load(Ordering::SeqCst) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the source could not be read",
        )
            .into_response();
    }
    Json(stub.issues.clone()).into_response()
}

async fn no_pulls() -> Json<Value> {
    Json(json!([]))
}

async fn empty_graphql() -> Json<Value> {
    Json(empty_queue())
}

async fn start_flaky_stub(issues: Value) -> (String, FlakyStub) {
    let stub = FlakyStub::new(issues);
    let app = Router::new()
        .route("/repos/{owner}/{repo}/issues", get(flaky_issues))
        .route("/repos/{owner}/{repo}/pulls", get(no_pulls))
        .route("/graphql", post(empty_graphql))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), stub)
}

/// A GitHub stub whose issues page 1 stays open until the test releases it.
#[derive(Clone)]
struct SlowStub {
    issues: Value,
    hits: Arc<AtomicUsize>,
    started: Arc<tokio::sync::Notify>,
    release: Arc<tokio::sync::Notify>,
}

async fn slow_issues(State(stub): State<SlowStub>) -> Json<Value> {
    stub.hits.fetch_add(1, Ordering::SeqCst);
    stub.started.notify_one();
    let _ = tokio::time::timeout(Duration::from_secs(30), stub.release.notified()).await;
    Json(stub.issues.clone())
}

async fn start_slow_stub(issues: Value) -> (String, SlowStub) {
    let stub = SlowStub {
        issues,
        hits: Arc::new(AtomicUsize::new(0)),
        started: Arc::new(tokio::sync::Notify::new()),
        release: Arc::new(tokio::sync::Notify::new()),
    };
    let app = Router::new()
        .route("/repos/{owner}/{repo}/issues", get(slow_issues))
        .route("/repos/{owner}/{repo}/pulls", get(no_pulls))
        .route("/graphql", post(empty_graphql))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), stub)
}

/// A stub that returns 100 issues on page 1 and fails every later page, so one sweep finishes
/// partial with a non-empty `missing` list.
#[derive(Clone)]
struct PartialStub {
    page_one: Value,
    calls: Arc<AtomicUsize>,
}

async fn partial_issues(
    State(stub): State<PartialStub>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    stub.calls.fetch_add(1, Ordering::SeqCst);
    let page: usize = query
        .get("page")
        .and_then(|page| page.parse().ok())
        .unwrap_or(1);
    if page == 1 {
        return Json(stub.page_one.clone()).into_response();
    }
    (StatusCode::INTERNAL_SERVER_ERROR, "page failed").into_response()
}

async fn start_partial_stub() -> (String, PartialStub) {
    let page_one = Value::Array(
        (1..=100)
            .map(|number| issue(number, "page one", "open"))
            .collect(),
    );
    let stub = PartialStub {
        page_one,
        calls: Arc::new(AtomicUsize::new(0)),
    };
    let app = Router::new()
        .route("/repos/{owner}/{repo}/issues", get(partial_issues))
        .route("/repos/{owner}/{repo}/pulls", get(no_pulls))
        .route("/graphql", post(empty_graphql))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), stub)
}

// ── Stored copy fixtures ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, sqlx::FromRow)]
struct CopyRow {
    issues: String,
    loaded_at: DateTime<Utc>,
    confirmed_at: DateTime<Utc>,
    written_at: DateTime<Utc>,
}

async fn repository_id(pg: &support::Pg, tenant_id: Uuid, slug: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM repository WHERE tenant_id = $1 AND url = $2")
        .bind(tenant_id)
        .bind(format!("https://github.com/{slug}.git"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("repository id")
}

async fn stored_copy_opt(pg: &support::Pg, tenant_id: Uuid, slug: &str) -> Option<CopyRow> {
    let repository_id = repository_id(pg, tenant_id, slug).await;
    sqlx::query_as::<_, CopyRow>(
        "SELECT issues, loaded_at, confirmed_at, written_at \
         FROM issue_registry_snapshot WHERE tenant_id = $1 AND repository_id = $2",
    )
    .bind(tenant_id)
    .bind(repository_id)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("stored copy")
}

async fn stored_copy(pg: &support::Pg, tenant_id: Uuid, slug: &str) -> CopyRow {
    stored_copy_opt(pg, tenant_id, slug)
        .await
        .expect("a stored copy exists")
}

async fn write_stored_copy(
    pg: &support::Pg,
    tenant_id: Uuid,
    slug: &str,
    rows: Value,
    loaded_ago_secs: i64,
) {
    let repository_id = repository_id(pg, tenant_id, slug).await;
    sqlx::query(
        "INSERT INTO issue_registry_snapshot \
         (tenant_id, repository_id, issues, loaded_at, confirmed_at, written_at) \
         VALUES ($1, $2, $3, now() - make_interval(secs => $4), \
                 now() - make_interval(secs => $4), now() - make_interval(secs => $4)) \
         ON CONFLICT (tenant_id, repository_id) DO UPDATE \
         SET issues = EXCLUDED.issues, loaded_at = EXCLUDED.loaded_at, \
             confirmed_at = EXCLUDED.confirmed_at, written_at = EXCLUDED.written_at",
    )
    .bind(tenant_id)
    .bind(repository_id)
    .bind(rows.to_string())
    .bind(loaded_ago_secs as f64)
    .execute(&pg.super_pool)
    .await
    .expect("write the stored copy");
}

async fn wait_calls_at_least(stub: &FlakyStub, at_least: usize, within: Duration) -> bool {
    let deadline = Instant::now() + within;
    loop {
        if stub.calls() >= at_least {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn wait_for_copy(pg: &support::Pg, tenant_id: Uuid, slug: &str, within: Duration) -> CopyRow {
    let deadline = Instant::now() + within;
    loop {
        if let Some(row) = stored_copy_opt(pg, tenant_id, slug).await {
            return row;
        }
        assert!(
            Instant::now() < deadline,
            "the stored copy did not appear within {within:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn row_numbers(row: &CopyRow) -> Vec<u64> {
    let rows: Value = serde_json::from_str(&row.issues).expect("stored rows");
    rows.as_array()
        .expect("stored rows array")
        .iter()
        .filter_map(|row| row["number"].as_u64())
        .collect()
}

async fn project_for_repository(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    key: &str,
    slug: &str,
    role: &str,
) -> Uuid {
    let repository_id = repository_id(pg, tenant.as_uuid(), slug).await;
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, meta) \
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(format!("Project {key}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project");
    sqlx::query(
        "INSERT INTO project_repository (tenant_id, project_id, repository_id, role) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(repository_id)
    .bind(role)
    .execute(&pg.super_pool)
    .await
    .expect("link project repository");
    project_id
}

// ── ISSCOLD.1 ───────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.1 — a fresh start answers from the last good copy
#[tokio::test(flavor = "multi_thread")]
async fn a_fresh_server_answers_from_the_last_good_copy() {
    let pg = support::Pg::fresh().await;
    let seeded = seeded_tenant(&pg).await;
    let (base_a, _stub_a) =
        start_flaky_stub(json!([issue(7, "from the first server", "open")])).await;
    let server_a =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base_a))).await;
    let response = signed_in_get(&server_a, "/api/issues").await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["issues"][0]["number"], 7);
    let _stored = wait_for_copy(&pg, seeded.tenant_id, SLUG, Duration::from_secs(5)).await;

    // Age the copy: its age must count from the moment it was loaded.
    sqlx::query(
        "UPDATE issue_registry_snapshot \
         SET loaded_at = now() - interval '300 seconds', \
             confirmed_at = now() - interval '300 seconds', \
             written_at = now() - interval '300 seconds'",
    )
    .execute(&pg.super_pool)
    .await
    .expect("age the stored copy");

    let (base_b, stub_b) =
        start_slow_stub(json!([issue(8, "from the second server", "open")])).await;
    let server_b =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base_b))).await;
    let started = Instant::now();
    let response = tokio::time::timeout(
        Duration::from_secs(2),
        signed_in_get(&server_b, "/api/issues"),
    )
    .await
    .expect("the last good copy is shown within 2 seconds");
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(
        body["stale"], true,
        "the stored copy is marked as older data: {body}"
    );
    assert_eq!(body["issues"][0]["number"], 7);
    let age = body["age_seconds"].as_u64().expect("age");
    assert!(
        age >= 299,
        "the age counts from the moment the copy was loaded: {age}s (elapsed {:?})",
        started.elapsed()
    );
    assert!(age < 400, "the age is the copy's real age: {age}s");

    // The fresh server also loads a new list in the background.
    tokio::time::timeout(Duration::from_secs(5), stub_b.started.notified())
        .await
        .expect("the background refresh reaches GitHub");
    stub_b.release.notify_one();
    let refreshed = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let body: Value = signed_in_get(&server_b, "/api/issues")
                .await
                .json()
                .await
                .expect("json");
            if body["stale"] == false && body["issues"][0]["number"] == 8 {
                break body;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the background refresh replaces the copy with the new list");
    assert_eq!(refreshed["issues"][0]["number"], 8);
    assert_eq!(
        stub_b.hits.load(Ordering::SeqCst),
        1,
        "one background sweep loads the new list"
    );
}

// ── ISSCOLD.2 ───────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.2 — a copy stays inside its own tenant and repository
#[tokio::test(flavor = "multi_thread")]
async fn a_copy_is_read_only_by_its_own_tenant_and_repository() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "tenant-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "tenant-b", "bob", "Bob").await;
    let carol = support::seed(&pg, "tenant-c", "carol", "Carol").await;
    register_repository(&pg, alice.tenant, "acme/alpha", "github.read", "token-a").await;
    register_repository(&pg, bob.tenant, "acme/beta", "github.read", "token-b").await;
    register_repository(&pg, carol.tenant, "acme/gamma-1", "github.read", "token-c1").await;
    register_repository(&pg, carol.tenant, "acme/gamma-2", "github.read", "token-c2").await;
    // Tenant C has two repositories: the default resolves gamma-1 (the only primary link) and
    // the second is reached through its project.
    let _project_one =
        project_for_repository(&pg, carol.tenant, "P1", "acme/gamma-1", "primary").await;
    let project_two =
        project_for_repository(&pg, carol.tenant, "P2", "acme/gamma-2", "secondary").await;
    write_stored_copy(
        &pg,
        alice.tenant_id,
        "acme/alpha",
        json!([issue(11, "alpha issue", "open")]),
        60,
    )
    .await;
    write_stored_copy(
        &pg,
        bob.tenant_id,
        "acme/beta",
        json!([issue(22, "beta issue", "open")]),
        60,
    )
    .await;

    let (base, _stub) = start_scoped_stub(HashMap::new()).await;
    // Tenant C has no stored copy; the empty stub makes its sweep fail fast.
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;

    let alpha: Value = signed_in_as(&running, "dev:alice", "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let alpha_rows = alpha["issues"].as_array().expect("rows");
    assert_eq!(alpha_rows.len(), 1, "{alpha}");
    assert_eq!(alpha_rows[0]["number"], 11);
    assert_eq!(alpha["provenance"]["tenant"], "tenant-a");
    assert_eq!(alpha["provenance"]["source"], "github:acme/alpha");
    assert_eq!(
        alpha["stale"], true,
        "the stored copy is marked older data: {alpha}"
    );

    let beta: Value = signed_in_as(&running, "dev:bob", "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let beta_rows = beta["issues"].as_array().expect("rows");
    assert_eq!(beta_rows.len(), 1, "{beta}");
    assert_eq!(beta_rows[0]["number"], 22);
    assert_eq!(beta["provenance"]["tenant"], "tenant-b");
    assert_eq!(beta["provenance"]["source"], "github:acme/beta");
    assert_eq!(
        beta["stale"], true,
        "the stored copy is marked older data: {beta}"
    );
    assert!(
        !beta_rows.iter().any(|row| row["number"] == 11),
        "tenant B never receives tenant A's stored copy"
    );

    // Tenant C's default repository (gamma-1) has no copy: it gets no list of another one.
    let gamma_one = signed_in_as(&running, "dev:carol", "/api/issues").await;
    assert_eq!(gamma_one.status(), 503);
    let gamma_one: Value = gamma_one.json().await.expect("json");
    assert_eq!(gamma_one["type"], "issue-registry-not-loaded");
    assert!(
        gamma_one.get("issues").is_none(),
        "a repository without a copy never gets another repository's rows: {gamma_one}"
    );

    // Tenant C's second repository (gamma-2, via its project) also has no copy.
    let gamma_two = signed_in_as(
        &running,
        "dev:carol",
        &format!("/api/issues?project_id={project_two}"),
    )
    .await;
    assert_eq!(gamma_two.status(), 503);
    let gamma_two: Value = gamma_two.json().await.expect("json");
    assert_eq!(gamma_two["type"], "issue-registry-not-loaded");
    assert!(
        gamma_two.get("issues").is_none(),
        "the second repository never gets another repository's rows: {gamma_two}"
    );

    let copies: i64 = sqlx::query_scalar("SELECT count(*) FROM issue_registry_snapshot")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count copies");
    assert_eq!(copies, 2, "only the two tenants with a copy hold one");
}

// ── ISSCOLD.3 ───────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.3 — a worse list never replaces a better copy
#[tokio::test(flavor = "multi_thread")]
async fn an_incomplete_or_older_list_does_not_replace_the_copy() {
    let pg = support::Pg::fresh().await;
    let seeded = seeded_tenant(&pg).await;
    write_stored_copy(
        &pg,
        seeded.tenant_id,
        SLUG,
        json!([issue(5, "the complete stored list", "open")]),
        60,
    )
    .await;
    let complete = stored_copy(&pg, seeded.tenant_id, SLUG).await;

    // An incomplete (partial) list never replaces the complete copy.
    let (partial_base, partial_stub) = start_partial_stub().await;
    let partial_server =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&partial_base)))
            .await;
    let finished = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let response = signed_in_get(&partial_server, "/api/issues").await;
            if response.status() == 200 {
                let body: Value = response.json().await.expect("json");
                if body["partial"] == true {
                    break body;
                }
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
    })
    .await
    .expect("the partial list finishes");
    assert_eq!(finished["partial"], true);
    assert!(
        !finished["missing"].as_array().expect("missing").is_empty(),
        "the list is incomplete: {finished}"
    );
    assert!(partial_stub.calls.load(Ordering::SeqCst) >= 2);
    let after_partial = stored_copy(&pg, seeded.tenant_id, SLUG).await;
    assert_eq!(
        after_partial.issues, complete.issues,
        "an incomplete list never replaces the stored copy"
    );
    assert_eq!(after_partial.loaded_at, complete.loaded_at);
    assert_eq!(after_partial.confirmed_at, complete.confirmed_at);
    assert_eq!(after_partial.written_at, complete.written_at);

    // A list loaded earlier than the stored copy never replaces it either.
    sqlx::query(
        "UPDATE issue_registry_snapshot \
         SET loaded_at = now() + interval '1 hour', \
             confirmed_at = now() + interval '1 hour', \
             written_at = now() + interval '1 hour'",
    )
    .execute(&pg.super_pool)
    .await
    .expect("place the copy in the future");
    let future_copy = stored_copy(&pg, seeded.tenant_id, SLUG).await;
    let (older_base, older_stub) =
        start_flaky_stub(json!([issue(99, "an older list", "open")])).await;
    let older_server =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&older_base)))
            .await;
    let served = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let body: Value = signed_in_get(&older_server, "/api/issues")
                .await
                .json()
                .await
                .expect("json");
            if body["stale"] == false && body["issues"][0]["number"] == 99 {
                break body;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the older list finishes loading");
    assert_eq!(served["issues"][0]["number"], 99);
    assert!(older_stub.calls() >= 1);
    let after_older = stored_copy(&pg, seeded.tenant_id, SLUG).await;
    assert_eq!(
        after_older.issues, future_copy.issues,
        "a list loaded earlier than the copy never replaces it"
    );
    assert_eq!(after_older.loaded_at, future_copy.loaded_at);
    assert_eq!(after_older.confirmed_at, future_copy.confirmed_at);
    assert_eq!(after_older.written_at, future_copy.written_at);
}

// ── ISSCOLD.4 ───────────────────────────────────────────────────────────────────────────────

async fn wait_for_live(running: &support::Running, number: u64, within: Duration) -> Value {
    tokio::time::timeout(within, async {
        loop {
            let response = signed_in_get(running, "/api/issues").await;
            if response.status() == 200 {
                let body: Value = response.json().await.expect("json");
                if body["stale"] == false && body["issues"][0]["number"] == number {
                    break body;
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the live list is served")
}

// @verify=ISSCOLD.4 — the copy is not written without need
#[tokio::test(flavor = "multi_thread")]
async fn an_unchanged_list_is_not_written_again() {
    let pg = support::Pg::fresh().await;
    let seeded = seeded_tenant(&pg).await;
    let (base_a, _stub_a) = start_flaky_stub(json!([issue(5, "the same list", "open")])).await;
    let server_a =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base_a))).await;
    let _ = wait_for_live(&server_a, 5, Duration::from_secs(5)).await;
    let after_first = wait_for_copy(&pg, seeded.tenant_id, SLUG, Duration::from_secs(5)).await;
    sqlx::query("UPDATE issue_registry_snapshot SET confirmed_at = now() - interval '1 hour'")
        .execute(&pg.super_pool)
        .await
        .expect("age the confirmation");
    let before_confirm = stored_copy(&pg, seeded.tenant_id, SLUG).await;

    let (base_b, _stub_b) = start_flaky_stub(json!([issue(5, "the same list", "open")])).await;
    let server_b =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base_b))).await;
    let _ = wait_for_live(&server_b, 5, Duration::from_secs(5)).await;
    let after_confirm = stored_copy(&pg, seeded.tenant_id, SLUG).await;
    assert_eq!(
        after_confirm.issues, before_confirm.issues,
        "the same list leaves the stored rows alone"
    );
    assert_eq!(
        after_confirm.loaded_at, after_first.loaded_at,
        "an unchanged list never renews the moment the copy was loaded"
    );
    assert_eq!(
        after_confirm.written_at, before_confirm.written_at,
        "an unchanged list is not written again"
    );
    assert!(
        after_confirm.confirmed_at > before_confirm.confirmed_at,
        "an unchanged list only renews the time at which it was confirmed"
    );

    // A changed list immediately after a changed write is held back by the pause.
    let (base_c, stub_c) = start_flaky_stub(json!([issue(6, "a changed list", "open")])).await;
    let server_c =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base_c))).await;
    let _ = wait_for_live(&server_c, 6, Duration::from_secs(5)).await;
    assert!(stub_c.calls() >= 1);
    let after_quick_change = stored_copy(&pg, seeded.tenant_id, SLUG).await;
    assert_eq!(
        after_quick_change.issues, after_confirm.issues,
        "changed lists are written with a pause between them"
    );
    assert_eq!(after_quick_change.loaded_at, after_confirm.loaded_at);
    assert_eq!(after_quick_change.written_at, after_confirm.written_at);
    assert_eq!(after_quick_change.confirmed_at, after_confirm.confirmed_at);

    // After the pause the changed list is written.
    sqlx::query("UPDATE issue_registry_snapshot SET written_at = now() - interval '2 minutes'")
        .execute(&pg.super_pool)
        .await
        .expect("age the last changed write");
    let before_replacement = stored_copy(&pg, seeded.tenant_id, SLUG).await;
    let (base_d, _stub_d) = start_flaky_stub(json!([issue(6, "a changed list", "open")])).await;
    let server_d =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base_d))).await;
    let _ = wait_for_live(&server_d, 6, Duration::from_secs(5)).await;
    let replaced = stored_copy(&pg, seeded.tenant_id, SLUG).await;
    assert_eq!(
        row_numbers(&replaced),
        vec![6],
        "after the pause the changed list replaces the copy"
    );
    assert!(replaced.loaded_at > before_replacement.loaded_at);
    assert!(replaced.written_at > before_replacement.written_at);
    assert!(replaced.confirmed_at >= before_replacement.confirmed_at);
}

// ── ISSCOLD.5 ───────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.5 — the public list is loaded without a visitor
#[tokio::test(flavor = "multi_thread")]
async fn the_public_list_is_loaded_without_a_visitor() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let (base, stub) = start_slow_stub(json!([issue(1, "loaded in the background", "open")])).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;

    let start = Instant::now();
    running.state.issues.start(&running.state);
    assert!(
        start.elapsed() < Duration::from_millis(500),
        "starting the background load never waits on the source"
    );
    tokio::time::timeout(Duration::from_secs(5), stub.started.notified())
        .await
        .expect("the background load reaches GitHub without any request");

    // The server was ready before the load ended.
    let health = health_get(&running).await;
    assert_eq!(health.status(), 200, "/health/live answers during the load");
    assert_eq!(stub.hits.load(Ordering::SeqCst), 1, "one background sweep");

    stub.release.notify_one();
    let first = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let response = signed_in_get(&running, "/api/issues").await;
            if response.status() == 200 {
                let body: Value = response.json().await.expect("json");
                if body["issues"][0]["number"] == 1 {
                    break body;
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the first visitor gets the loaded list");
    assert_eq!(first["stale"], false);
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        1,
        "the visitor did not trigger a second load"
    );
}

// ── ISSCOLD.6 ───────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.6 — a failed first load is followed by a pause
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_first_load_waits_before_it_tries_again() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let (base, stub) =
        start_flaky_stub(json!([issue(55, "loaded on the second try", "open")])).await;
    stub.fail.store(true, Ordering::SeqCst);
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;
    let pause = Duration::from_millis(800);
    running.state.issues.set_retry_pause(pause);
    running.state.issues.start(&running.state);

    // The first sweep fails after its page retries (3 attempts).
    assert!(
        wait_calls_at_least(&stub, 3, Duration::from_secs(5)).await,
        "the first load attempt failed after its retries"
    );
    tokio::time::sleep(Duration::from_millis(150)).await;
    stub.fail.store(false, Ordering::SeqCst);
    let calls_after_failure = stub.calls();

    // A visitor during the pause gets the honest not-loaded answer and starts no attempt.
    let visitor = signed_in_get(&running, "/api/issues").await;
    assert_eq!(visitor.status(), 503);
    assert_eq!(retry_after(&visitor).as_deref(), Some("5"));
    let body: Value = visitor.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-not-loaded");
    assert!(body.get("issues").is_none(), "no empty issue list: {body}");
    assert_eq!(
        stub.calls(),
        calls_after_failure,
        "a visitor during the pause starts no new attempt"
    );

    // After the pause one new attempt starts and its list is shown.
    let second = wait_calls_at_least(&stub, calls_after_failure + 1, Duration::from_secs(5)).await;
    assert!(second, "one new attempt starts after the pause");
    assert_eq!(
        stub.calls(),
        calls_after_failure + 1,
        "exactly one new attempt starts after the pause"
    );
    let times = stub.times.lock().expect("times").clone();
    let gap = times[times.len() - 1] - times[times.len() - 2];
    assert!(
        gap >= Duration::from_millis(500),
        "the server waited before it tried again: {gap:?}"
    );
    let shown = wait_for_live(&running, 55, Duration::from_secs(5)).await;
    assert_eq!(shown["issues"][0]["number"], 55);
}

// ── ISSCOLD.7 ───────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.7 — the public route says that the list is not loaded yet
#[tokio::test(flavor = "multi_thread")]
async fn the_public_route_says_not_loaded_yet() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let (base, stub) = start_slow_stub(json!([issue(1, "the public list", "open")])).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;
    running.state.issues.start(&running.state);
    tokio::time::timeout(Duration::from_secs(5), stub.started.notified())
        .await
        .expect("the first load is in flight");

    let response = anonymous_get(&running, "/design/data/issues.json").await;
    assert_eq!(response.status(), 503);
    assert_eq!(retry_after(&response).as_deref(), Some("5"));
    assert_eq!(
        header_str(&response, reqwest::header::CONTENT_TYPE),
        Some("application/problem+json")
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-not-loaded");
    assert_eq!(body["status"], 503);
    assert!(
        body.get("issues").is_none(),
        "not a list of zero issues: {body}"
    );

    stub.release.notify_one();
    let loaded = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let response = anonymous_get(&running, "/design/data/issues.json").await;
            if response.status() == 200 {
                let body: Value = response.json().await.expect("json");
                if body["issues"][0]["number"] == 1 {
                    break body;
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("after the load the answer is 200 with the issues");
    assert_eq!(loaded["issues"].as_array().expect("rows").len(), 1);
    assert_eq!(loaded["stale"], false);
}

// ── ISSCOLD.8 ───────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.8 — the signed-in route says that the list is not loaded yet
#[tokio::test(flavor = "multi_thread")]
async fn the_signed_in_route_says_not_loaded_yet() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    support::seed(&pg, "tenant-zero", "bob", "Bob").await;
    let (base, stub) = start_slow_stub(json!([issue(1, "the signed-in list", "open")])).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;
    running.state.issues.start(&running.state);
    tokio::time::timeout(Duration::from_secs(5), stub.started.notified())
        .await
        .expect("the first load is in flight");

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 503);
    assert_eq!(retry_after(&response).as_deref(), Some("5"));
    assert_eq!(
        header_str(&response, reqwest::header::CONTENT_TYPE),
        Some("application/problem+json")
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-not-loaded");
    assert_eq!(body["status"], 503);
    assert!(
        body.get("issues").is_none(),
        "not a list of zero issues: {body}"
    );

    // A tenant without a repository gets the same answer as before.
    let unconfigured = signed_in_as(&running, "dev:bob", "/api/issues").await;
    assert_eq!(unconfigured.status(), 503);
    assert!(
        retry_after(&unconfigured).is_none(),
        "the missing-repository refusal is not a temporary retry"
    );
    assert_eq!(
        header_str(&unconfigured, reqwest::header::CONTENT_TYPE),
        Some("application/problem+json")
    );
    let body: Value = unconfigured.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-unconfigured");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or("")
            .contains("no registered repository"),
        "{body}"
    );
    assert!(body.get("issues").is_none());
}

// ── ISSCOLD.11 ──────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.11 — a file beside the pages is never the answer
#[tokio::test(flavor = "multi_thread")]
async fn a_file_beside_the_pages_is_never_served() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let base_dir = std::env::temp_dir().join(format!("conveyor-iscold-file-{}", Uuid::new_v4()));
    let web_root = base_dir.join("image");
    let design_root = base_dir.join("live");
    for root in [&web_root, &design_root] {
        let design = root.join("design/data");
        std::fs::create_dir_all(&design).expect("temp root");
        std::fs::write(
            design.join("issues.json"),
            serde_json::to_vec(&json!({
                "schema": "issue-registry/v1",
                "issues": [issue(999, "from a file beside the pages", "open")],
            }))
            .expect("fixture"),
        )
        .expect("write the fixture");
    }
    let (base, _stub) = start_flaky_stub(json!([issue(1, "from github", "open")])).await;
    let running = support::Running::start_with_config(config_with(
        &pg,
        Some("read-token"),
        Some(&base),
        design_root.to_str(),
        web_root.to_str(),
        None,
    ))
    .await;

    let signed_in: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let signed_rows = signed_in["issues"].as_array().expect("rows");
    assert_eq!(signed_rows.len(), 1, "{signed_in}");
    assert_eq!(signed_rows[0]["number"], 1);
    assert!(
        !signed_rows.iter().any(|row| row["number"] == 999),
        "the file beside the pages is never served: {signed_in}"
    );
    assert_ne!(signed_in["source"], "file");

    let public: Value = anonymous_get(&running, "/design/data/issues.json")
        .await
        .json()
        .await
        .expect("json");
    let public_rows = public["issues"].as_array().expect("rows");
    assert_eq!(public_rows.len(), 1, "{public}");
    assert_eq!(public_rows[0]["number"], 1);
    assert_ne!(public["source"], "file");
    let _ = std::fs::remove_dir_all(&base_dir);
}

// ── ISSCOLD.14 ──────────────────────────────────────────────────────────────────────────────

async fn assert_unconfigured_public(running: &support::Running, stub: &ScopedStub) {
    let response = anonymous_get(running, "/design/data/issues.json").await;
    assert_eq!(response.status(), 503);
    assert!(
        retry_after(&response).is_none(),
        "an unconfigured public tenant is not a temporary retry"
    );
    assert_eq!(
        header_str(&response, reqwest::header::CONTENT_TYPE),
        Some("application/problem+json")
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-unconfigured");
    assert_eq!(body["status"], 503);
    assert_eq!(
        body["detail"], "no usable repository is set up",
        "the answer carries nothing more about the reason: {body}"
    );
    assert!(
        body.get("issues").is_none(),
        "it contains no issues and no list of zero issues: {body}"
    );
    assert_eq!(
        stub.total_hits(),
        0,
        "no repository is guessed and no GitHub request is made"
    );
}

// @verify=ISSCOLD.14 — a visitor is told that no repository is set up
#[tokio::test(flavor = "multi_thread")]
async fn the_public_route_names_a_missing_repository() {
    // 1. No registered repository.
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let (base, stub) = start_scoped_stub(HashMap::new()).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;
    assert_unconfigured_public(&running, &stub).await;

    // 2. Several registered repositories and none chosen.
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    register_repository(&pg, seeded.tenant, "acme/alpha", "github.read", "token-a").await;
    register_repository(&pg, seeded.tenant, "acme/beta", "github.read", "token-b").await;
    let (base, stub) = start_scoped_stub(HashMap::new()).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;
    assert_unconfigured_public(&running, &stub).await;

    // 3. One registered repository that cannot be used (no sealed credential).
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the repository fixture");
    conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: format!("https://github.com/{SLUG}.git"),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: None,
        },
    )
    .await
    .expect("register the repository without a credential");
    tx.commit().await.expect("commit the repository fixture");
    let (base, stub) = start_scoped_stub(HashMap::new()).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;
    assert_unconfigured_public(&running, &stub).await;
}

// ── ISSCOLD.15 ──────────────────────────────────────────────────────────────────────────────

// @verify=ISSCOLD.15 — a database fault is not reported as a missing repository
#[tokio::test(flavor = "multi_thread")]
async fn a_database_fault_is_not_a_missing_repository() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    // The repository binding resolves, but the stored-copy read cannot reach its table.
    sqlx::query("DROP TABLE issue_registry_snapshot")
        .execute(&pg.super_pool)
        .await
        .expect("drop the stored-copy table");
    let (base, _stub) = start_scoped_stub(HashMap::new()).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base))).await;

    let response = anonymous_get(&running, "/design/data/issues.json").await;
    assert_eq!(response.status(), 503);
    assert_eq!(
        retry_after(&response).as_deref(),
        Some("5"),
        "a database fault is a temporary 503 with Retry-After"
    );
    assert_eq!(
        header_str(&response, reqwest::header::CONTENT_TYPE),
        Some("application/problem+json")
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-unavailable");
    assert_eq!(body["status"], 503);
    let detail = body["detail"].as_str().unwrap_or("");
    assert!(
        !detail.contains("no usable repository")
            && !detail.contains("no registered repository")
            && !detail.to_lowercase().contains("no repository"),
        "a database fault never says that no repository is set up: {detail:?}"
    );
    assert!(body.get("issues").is_none(), "no empty issue list: {body}");
}
