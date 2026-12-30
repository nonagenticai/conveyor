//! U1 (#998): the live issue registry.
//!
//! `cargo test -p conveyor-api --test issues`.
//!
//! A stub GitHub serves the lists; the signed-in route matches its counts and its merged map;
//! no token serves the committed file marked stale; a signed-out caller is refused; a title is
//! redacted on both doors (the signed-in route and the signed-out pack path).

use crate::support;

use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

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
    register_repository(
        pg,
        seeded.tenant,
        "nonagenticai/conveyor",
        "github.read",
        "read-token",
    )
    .await;
    seeded
}

/// A multi-repository GitHub stub: routes every `/repos/{owner}/{repo}` path and records which
/// repository was hit and with which bearer.
#[derive(Clone, Default)]
struct StubRecorder {
    repos: Arc<HashMap<String, (Value, Value)>>,
    hits: Arc<Mutex<HashMap<String, usize>>>,
    auth: Arc<Mutex<HashMap<String, String>>>,
}

impl StubRecorder {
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

    fn auth_for(&self, slug: &str) -> Option<String> {
        self.auth.lock().expect("stub auth").get(slug).cloned()
    }
}

async fn scoped_issues(
    State(stub): State<StubRecorder>,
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
    State(stub): State<StubRecorder>,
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

async fn scoped_graphql(
    State(stub): State<StubRecorder>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    let owner = body["variables"]["owner"].as_str().unwrap_or("");
    let name = body["variables"]["name"].as_str().unwrap_or("");
    stub.record(&format!("{owner}/{name}"), &headers);
    Json(empty_queue())
}

async fn start_scoped_stub(repos: HashMap<String, (Value, Value)>) -> (String, StubRecorder) {
    let stub = StubRecorder {
        repos: Arc::new(repos),
        ..StubRecorder::default()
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

/// The GraphQL answer for "no open pull requests".
fn empty_queue() -> Value {
    json!({"data": {"repository": {"pullRequests": {"nodes": []}, "refs": {"nodes": []}}}})
}

#[derive(Clone)]
struct Stub {
    issues: Value,
    pulls: Value,
    queue: Value,
}

async fn stub_issues(State(stub): State<Stub>) -> Json<Value> {
    Json(stub.issues.clone())
}

async fn stub_pulls(State(stub): State<Stub>) -> Json<Value> {
    Json(stub.pulls.clone())
}

async fn stub_graphql(State(stub): State<Stub>) -> Json<Value> {
    Json(stub.queue.clone())
}

/// A stub GitHub serving one page of issues and pulls, on its own loopback port.
async fn start_stub(issues: Value, pulls: Value) -> String {
    start_stub_with_queue(issues, pulls, empty_queue()).await
}

/// The same stub with a GraphQL queue answer.
async fn start_stub_with_queue(issues: Value, pulls: Value, queue: Value) -> String {
    let app = Router::new()
        .route("/repos/nonagenticai/conveyor/issues", get(stub_issues))
        .route("/repos/nonagenticai/conveyor/pulls", get(stub_pulls))
        .route("/graphql", post(stub_graphql))
        .with_state(Stub {
            issues,
            pulls,
            queue,
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{address}")
}

#[derive(Clone)]
struct PagedStub {
    // Shared, not owned: axum clones the state for every request, so owned pages would be
    // deep-copied in full on each one.
    issue_pages: Arc<Vec<Value>>,
    pull_pages: Arc<Vec<Value>>,
    queue: Value,
}

fn page_of(pages: &[Value], query: &HashMap<String, String>) -> Json<Value> {
    let page: usize = query
        .get("page")
        .and_then(|page| page.parse().ok())
        .unwrap_or(1);
    Json(
        pages
            .get(page.saturating_sub(1))
            .cloned()
            .unwrap_or_else(|| json!([])),
    )
}

async fn paged_issues(
    State(stub): State<PagedStub>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    page_of(&stub.issue_pages, &query)
}

async fn paged_pulls(
    State(stub): State<PagedStub>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    page_of(&stub.pull_pages, &query)
}

async fn paged_graphql(State(stub): State<PagedStub>) -> Json<Value> {
    Json(stub.queue.clone())
}

/// A stub GitHub serving a distinct list per `page` query, so the pagination loop is exercised.
async fn start_paged_stub(issue_pages: Vec<Value>, pull_pages: Vec<Value>) -> String {
    let app = Router::new()
        .route("/repos/nonagenticai/conveyor/issues", get(paged_issues))
        .route("/repos/nonagenticai/conveyor/pulls", get(paged_pulls))
        .route("/graphql", post(paged_graphql))
        .with_state(PagedStub {
            issue_pages: Arc::new(issue_pages),
            pull_pages: Arc::new(pull_pages),
            queue: empty_queue(),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{address}")
}

/// A Link-less, paged issues stub that records the peak number of concurrent page requests, so
/// the live `/issues` shape (a `Link` header naming only `rel="next"`) is proved to sweep pages
/// concurrently instead of one request per round trip.
#[derive(Clone)]
struct ConcurrentStub {
    pages: Vec<Value>,
    active: Arc<AtomicUsize>,
    max_active: Arc<AtomicUsize>,
}

async fn concurrent_issues(
    State(stub): State<ConcurrentStub>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    let current = stub.active.fetch_add(1, Ordering::SeqCst) + 1;
    stub.max_active.fetch_max(current, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(40)).await;
    stub.active.fetch_sub(1, Ordering::SeqCst);
    page_of(&stub.pages, &query)
}

async fn concurrent_pulls() -> Json<Value> {
    Json(json!([]))
}

async fn concurrent_graphql() -> Json<Value> {
    Json(empty_queue())
}

async fn start_concurrent_stub(pages: Vec<Value>) -> (String, Arc<AtomicUsize>) {
    let max_active = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route(
            "/repos/nonagenticai/conveyor/issues",
            get(concurrent_issues),
        )
        .route("/repos/nonagenticai/conveyor/pulls", get(concurrent_pulls))
        .route("/graphql", post(concurrent_graphql))
        .with_state(ConcurrentStub {
            pages,
            active: Arc::new(AtomicUsize::new(0)),
            max_active: Arc::clone(&max_active),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), max_active)
}

/// A GitHub stub whose issues page 1 stays open until the test releases it, so a refresh can
/// be held in flight while concurrent readers arrive. It counts the issues requests it saw.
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

async fn slow_pulls() -> Json<Value> {
    Json(json!([]))
}

async fn slow_graphql() -> Json<Value> {
    Json(empty_queue())
}

async fn start_slow_stub(issues: Value) -> (String, SlowStub) {
    let stub = SlowStub {
        issues,
        hits: Arc::new(AtomicUsize::new(0)),
        started: Arc::new(tokio::sync::Notify::new()),
        release: Arc::new(tokio::sync::Notify::new()),
    };
    let app = Router::new()
        .route("/repos/nonagenticai/conveyor/issues", get(slow_issues))
        .route("/repos/nonagenticai/conveyor/pulls", get(slow_pulls))
        .route("/graphql", post(slow_graphql))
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

fn config(
    pg: &support::Pg,
    token: Option<&str>,
    github_base: Option<&str>,
    web_root: Option<&str>,
) -> conveyor_api::Config {
    config_with(pg, token, github_base, web_root, None, None)
}

#[allow(clippy::too_many_arguments)]
fn config_with(
    pg: &support::Pg,
    token: Option<&str>,
    github_base: Option<&str>,
    web_root: Option<&str>,
    public_repository: Option<&str>,
    design_pack_root: Option<&str>,
) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let token = token.map(str::to_owned);
    let github_base = github_base.map(str::to_owned);
    let web_root = web_root.map(str::to_owned);
    let public_repository = public_repository.map(str::to_owned);
    let design_pack_root = design_pack_root.map(str::to_owned);
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_PUBLIC_TENANT" => Some("public".into()),
        "CONVEYOR_PUBLIC_REPOSITORY" => public_repository.clone(),
        "CONVEYOR_DESIGN_PACK_ROOT" => design_pack_root.clone(),
        "CONVEYOR_WEB_ROOT" => web_root.clone(),
        "GITHUB_READ_TOKEN" => token.clone(),
        "CONVEYOR_GITHUB_API_BASE" => github_base.clone(),
        _ => None,
    })
    .expect("test config")
}

async fn signed_in_as(running: &support::Running, token: &str, path: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("{}{path}", running.base()))
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .expect("http request")
}

async fn signed_in_get(running: &support::Running, path: &str) -> reqwest::Response {
    signed_in_as(running, "dev:alice", path).await
}

async fn anonymous_get(running: &support::Running, path: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("{}{path}", running.base()))
        .send()
        .await
        .expect("http request")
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

#[tokio::test(flavor = "multi_thread")]
async fn live_route_matches_github() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let issues = json!([
        issue(3, "the third", "open"),
        issue(2, "the second", "closed"),
        issue(1, "the first", "open"),
    ]);
    let pulls = json!([
        {
            "number": 100,
            "state": "closed",
            "merged_at": "2026-11-29T01:00:00Z",
            "updated_at": "2026-11-29T01:00:00Z",
            "head": {"ref": "issue/2-the-second"},
            "body": "Closes #2",
        },
        {
            "number": 101,
            "state": "open",
            "merged_at": null,
            "updated_at": "2026-11-29T02:00:00Z",
            "head": {"ref": "issue/1-the-first"},
            "body": "Fixes #1",
        },
    ]);
    let base = start_stub(issues, pulls).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 200, "the signed-in route answers");
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "github");
    assert_eq!(body["stale"], false);
    let rows = body["issues"].as_array().expect("rows");
    assert_eq!(rows.len(), 3, "one row per issue, no pull row");
    let by_number = |number: u64| {
        rows.iter()
            .find(|row| row["number"] == number)
            .expect("a row")
            .clone()
    };
    assert_eq!(by_number(2)["state"], "closed");
    assert_eq!(by_number(1)["state"], "open");
    assert_eq!(by_number(2)["labels"][0]["name"], "unit");
}

#[tokio::test(flavor = "multi_thread")]
async fn merged_pr_marks_completion() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let issues = json!([
        issue(10, "closed by the body", "closed"),
        issue(11, "closed by the branch", "closed"),
        issue(12, "not linked", "closed"),
    ]);
    let pulls = json!([
        {
            "number": 200,
            "state": "closed",
            "merged_at": "2026-11-29T03:00:00Z",
            "updated_at": "2026-11-29T03:00:00Z",
            "head": {"ref": "docs/unrelated"},
            "body": "This one RESOLVES: #10 in prose.",
        },
        {
            "number": 201,
            "state": "closed",
            "merged_at": "2026-11-29T04:00:00Z",
            "updated_at": "2026-11-29T04:00:00Z",
            "head": {"ref": "issue/11-closed-by-the-branch"},
            "body": "No keyword here.",
        },
        {
            "number": 202,
            "state": "open",
            "merged_at": null,
            "updated_at": "2026-11-29T05:00:00Z",
            "head": {"ref": "issue/12-not-linked"},
            "body": "Closes #12",
        },
    ]);
    let base = start_stub(issues, pulls).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let body: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let rows = body["issues"].as_array().expect("rows");
    let by_number = |number: u64| {
        rows.iter()
            .find(|row| row["number"] == number)
            .expect("a row")
            .clone()
    };
    assert_eq!(by_number(10)["merged"], true, "the body's keyword links it");
    assert_eq!(by_number(10)["mergedAt"], "2026-11-29T03:00:00Z");
    assert_eq!(by_number(11)["merged"], true, "the lane branch links it");
    assert_eq!(by_number(11)["mergedAt"], "2026-11-29T04:00:00Z");
    assert_eq!(
        by_number(12)["merged"],
        false,
        "an open pull merges nothing"
    );
    assert_eq!(by_number(12)["mergedAt"], Value::Null);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_merged_pull_is_found_beyond_the_oldest_open_issue() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;

    // The old stop compared the pull page with the oldest *open* issue. The open issue here is
    // newer than every pull on page 1, and the merged pull is on page 2: the old code stopped
    // before it and reported merged:false for a closed issue that had been delivered.
    let mut target = issue(5000, "delivered long ago", "closed");
    target["created_at"] = json!("2026-09-01T00:00:00Z");
    let mut open = issue(5001, "still open", "open");
    open["created_at"] = json!("2026-11-29T00:00:00Z");

    let mut issue_page = vec![target, open];
    for number in 1..=98u64 {
        issue_page.push(issue(number, "filler", "closed"));
    }
    let issue_pages = vec![json!(issue_page), json!([])];

    let mut old_pulls = Vec::new();
    for number in 1..=100u64 {
        old_pulls.push(json!({
            "number": number,
            "state": "closed",
            "merged_at": null,
            "updated_at": "2026-09-02T00:00:00Z",
            "head": {"ref": format!("docs/filler-{number}")},
            "body": "",
        }));
    }
    let merged = json!({
        "number": 900,
        "state": "closed",
        "merged_at": "2026-09-03T00:00:00Z",
        "updated_at": "2026-09-03T00:00:00Z",
        "head": {"ref": "issue/5000-delivered-long-ago"},
        "body": "",
    });
    let pull_pages = vec![json!(old_pulls), json!([merged])];

    let base = start_paged_stub(issue_pages, pull_pages).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let body: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let row = body["issues"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["number"] == 5000)
        .expect("the target row")
        .clone();
    assert_eq!(row["merged"], true, "the page-2 pull links it");
    assert_eq!(row["mergedAt"], "2026-09-03T00:00:00Z");
}

#[derive(Clone)]
struct LinkedStub {
    issue_last: usize,
    pull_last: usize,
    issue_hits: Arc<AtomicUsize>,
    pull_hits: Arc<AtomicUsize>,
}

fn with_link(body: Value, last: usize) -> axum::response::Response {
    let mut response = Json(body).into_response();
    // The live shape: GitHub echoes the request's `per_page` ahead of `page`, so the first
    // `page=` in the URL sits inside `per_page=`. A stub without it cannot see that trap.
    let link = format!(
        "<http://stub.invalid/repos/nonagenticai/conveyor/issues?state=all&per_page=100&page=2>; rel=\"next\", <http://stub.invalid/repos/nonagenticai/conveyor/issues?state=all&per_page=100&page={last}>; rel=\"last\""
    );
    response.headers_mut().insert(
        axum::http::header::LINK,
        axum::http::HeaderValue::from_str(&link).expect("link header"),
    );
    response
}

async fn linked_issues(
    State(stub): State<LinkedStub>,
    Query(query): Query<HashMap<String, String>>,
) -> axum::response::Response {
    stub.issue_hits.fetch_add(1, Ordering::Relaxed);
    let page: usize = query
        .get("page")
        .and_then(|page| page.parse().ok())
        .unwrap_or(1);
    let batch: Vec<Value> = (0..100)
        .map(|index| issue(page as u64 * 1000 + index as u64, "linked", "open"))
        .collect();
    with_link(json!(batch), stub.issue_last)
}

async fn linked_pulls(
    State(stub): State<LinkedStub>,
    Query(query): Query<HashMap<String, String>>,
) -> axum::response::Response {
    stub.pull_hits.fetch_add(1, Ordering::Relaxed);
    let page: usize = query
        .get("page")
        .and_then(|page| page.parse().ok())
        .unwrap_or(1);
    let batch: Vec<Value> = (0..100)
        .map(|index| {
            let number = page as u64 * 1000 + index as u64;
            json!({
                "number": number,
                "state": "closed",
                "html_url": format!("https://example.test/pull/{number}"),
                "merged_at": Value::Null,
                "created_at": "2026-11-01T00:00:00Z",
                "updated_at": "2026-11-01T00:00:00Z",
                "body": "",
                "head": {"ref": "issue/1-linked"},
            })
        })
        .collect();
    with_link(json!(batch), stub.pull_last)
}

async fn linked_graphql() -> Json<Value> {
    Json(empty_queue())
}

/// #1145: `/issues` returns issues AND pull requests, so this repository has ~11 issue pages.
/// The sweep follows the Link last page exactly; the budget covers 11 + 6 pages.
#[tokio::test(flavor = "multi_thread")]
async fn the_link_header_bounds_the_sweep() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let stub = LinkedStub {
        issue_last: 11,
        pull_last: 6,
        issue_hits: Arc::new(AtomicUsize::new(0)),
        pull_hits: Arc::new(AtomicUsize::new(0)),
    };
    let app = Router::new()
        .route("/repos/nonagenticai/conveyor/issues", get(linked_issues))
        .route("/repos/nonagenticai/conveyor/pulls", get(linked_pulls))
        .route("/graphql", post(linked_graphql))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let base = format!("http://{address}");
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let body: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    assert_eq!(
        body["issues"].as_array().expect("rows").len(),
        1100,
        "every issue page is collected"
    );
    assert_eq!(
        stub.issue_hits.load(Ordering::Relaxed),
        11,
        "exactly the Link's pages are fetched, page 1 included"
    );
    assert_eq!(
        stub.pull_hits.load(Ordering::Relaxed),
        6,
        "exactly the pull Link's pages are fetched"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_without_credential_refuses() {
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
            url: "https://github.com/nonagenticai/conveyor.git".to_owned(),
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
        support::Running::start_with_config(config(&pg, Some("platform-token"), Some(&base), None))
            .await;

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 503);
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-unconfigured");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or("")
            .contains("sealed credential"),
        "{body}"
    );
    assert_eq!(
        stub.total_hits(),
        0,
        "no GitHub request is made without a sealed credential"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn public_route_falls_back_to_committed_file_without_binding() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let web_root = std::env::temp_dir().join(format!("conveyor-998-{}", uuid::Uuid::new_v4()));
    let design = web_root.join("design/data");
    std::fs::create_dir_all(&design).expect("temp root");
    std::fs::write(
        design.join("issues.json"),
        serde_json::to_vec(&json!({
            "schema": "issue-registry/v1",
            "issues": [issue(7, "from the committed file", "open")],
        }))
        .expect("fixture"),
    )
    .expect("write the fixture");
    let running =
        support::Running::start_with_config(config(&pg, None, None, web_root.to_str())).await;

    let response = anonymous_get(&running, "/design/data/issues.json").await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(
        body["source"], "file",
        "no binding means the committed file"
    );
    assert_eq!(body["stale"], true, "and it says so");
    assert!(body["age_seconds"].is_u64(), "with its age");
    assert_eq!(body["issues"].as_array().expect("rows").len(), 1);
    let _ = std::fs::remove_dir_all(&web_root);
}

#[tokio::test(flavor = "multi_thread")]
async fn redacts_titles_on_both_paths() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let raw = "at /Users/georgedekker/secret and a@b.com and ghp_ABCDEFGHIJKLMNOPQRSTUVWX and 10.1.2.3 via nonagenticai/gitops-production / strato-vps";
    let issues = json!([issue(20, raw, "open")]);
    let base = start_stub(issues, json!([])).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let signed_in: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let signed_in_title = signed_in["issues"][0]["title"]
        .as_str()
        .expect("a title")
        .to_owned();
    assert!(
        !signed_in_title.contains("/Users/georgedekker"),
        "{signed_in_title}"
    );
    assert!(!signed_in_title.contains("a@b.com"), "{signed_in_title}");
    assert!(!signed_in_title.contains("ghp_"), "{signed_in_title}");
    assert!(!signed_in_title.contains("10.1.2.3"), "{signed_in_title}");
    assert!(
        !signed_in_title.contains("nonagenticai/gitops-production"),
        "the org link is stripped: {signed_in_title}"
    );
    assert!(!signed_in_title.contains("strato-vps"), "{signed_in_title}");
    assert!(
        signed_in_title.contains("[redacted-path]"),
        "{signed_in_title}"
    );

    let signed_out: Value = anonymous_get(&running, "/design/data/issues.json")
        .await
        .json()
        .await
        .expect("json");
    let signed_out_title = signed_out["issues"][0]["title"].as_str().expect("a title");
    assert_eq!(
        signed_out_title, signed_in_title,
        "the pack path serves the same redacted rows from the same cache"
    );
}

/// #1097 P2: a unit row carries the four typed artefacts on both doors; a non-unit row carries
/// none; the raw body and its author never appear; every published string is redacted.
#[tokio::test(flavor = "multi_thread")]
async fn unit_rows_publish_the_readiness_detail_on_both_paths() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let body = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/ci/tests/fixtures/unit_readiness/01-full.md"
    ))
    .expect("the fixture body");
    let private_body = "## User story\n\nAs /Users/georgedekker/x, I want a thing, so that the path is redacted.\n";
    let row = |number: u64, labels: Value, body: &str| {
        json!({
            "number": number,
            "title": "a registry row",
            "state": "open",
            "state_reason": Value::Null,
            "html_url": format!("https://github.com/nonagenticai/conveyor/issues/{number}"),
            "updated_at": "2026-11-29T00:00:00Z",
            "created_at": "2026-11-01T00:00:00Z",
            "labels": labels,
            "body": body,
        })
    };
    let issues = json!([
        row(41, json!([{"name": "unit", "color": "1D76DB"}]), &body),
        row(42, json!([{"name": "bug", "color": "D73A4A"}]), &body),
        row(
            43,
            json!([{"name": "unit", "color": "1D76DB"}]),
            private_body
        ),
    ]);
    let base = start_stub(issues, json!([])).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let signed_in: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let rows = signed_in["issues"].as_array().expect("rows");
    let unit = rows
        .iter()
        .find(|row| row["number"] == 41)
        .expect("the unit row");
    let readiness = &unit["readiness"];
    assert_eq!(readiness["schema"], "unit-readiness-detail/v1");
    assert_eq!(
        readiness["story"],
        "As a fixture author, I want a synthetic unit body, so that the detail parser has a known answer."
    );
    assert_eq!(readiness["scenarios"].as_array().map(Vec::len), Some(3));
    assert_eq!(readiness["scenarios"][0]["key"], "P1.1");
    assert_eq!(readiness["scenarios"][0]["part"], "P1");
    assert_eq!(readiness["scenarios"][0]["given"][0], "a synthetic body");
    assert_eq!(readiness["invest"].as_array().map(Vec::len), Some(6));
    assert_eq!(readiness["dod"].as_array().map(Vec::len), Some(3));
    assert_eq!(readiness["dod"][0]["verify"], "true");
    let routes = readiness["routes"].as_array().expect("routes");
    assert_eq!(routes.len(), 3);
    assert_eq!(routes[0]["id"], "P1.1");
    assert_eq!(routes[0]["route"], "refused");
    assert!(
        routes[0]["reason"]
            .as_str()
            .is_some_and(|reason| !reason.is_empty()),
        "a refused route carries its repair"
    );
    for forbidden in ["body", "author"] {
        assert!(
            unit.get(forbidden).is_none(),
            "the unit row carries a {forbidden}"
        );
    }

    let ordinary = rows
        .iter()
        .find(|row| row["number"] == 42)
        .expect("the ordinary row");
    assert!(
        ordinary.get("readiness").is_none(),
        "a non-unit row carries readiness"
    );

    let private = rows
        .iter()
        .find(|row| row["number"] == 43)
        .expect("the private row");
    let story = private["readiness"]["story"].as_str().expect("a story");
    assert!(!story.contains("/Users/georgedekker"), "{story}");
    assert!(story.contains("[redacted-path]"), "{story}");

    let signed_out: Value = anonymous_get(&running, "/design/data/issues.json")
        .await
        .json()
        .await
        .expect("json");
    let public_unit = signed_out["issues"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["number"] == 41)
        .expect("the unit row");
    assert_eq!(
        public_unit["readiness"], *readiness,
        "both doors serve the same readiness from the same cache"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn signed_out_is_refused() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let running = support::Running::start_with_config(config(&pg, None, None, None)).await;
    let response = anonymous_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 401, "the live route is signed in");
}

/// @verify=REPOSP1.1 — two tenants read their own repository issues; cache entries are separated
/// by repository and each request uses its tenant's sealed credential.
#[tokio::test(flavor = "multi_thread")]
async fn two_tenants_read_their_own_repository_issues() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "tenant-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "tenant-b", "bob", "Bob").await;
    register_repository(&pg, alice.tenant, "acme/alpha", "github.read", "token-a").await;
    register_repository(&pg, bob.tenant, "acme/beta", "github.read", "token-b").await;
    let mut repos = HashMap::new();
    repos.insert(
        "acme/alpha".to_owned(),
        (json!([issue(11, "alpha issue", "open")]), json!([])),
    );
    repos.insert(
        "acme/beta".to_owned(),
        (json!([issue(22, "beta issue", "open")]), json!([])),
    );
    let (base, stub) = start_scoped_stub(repos).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("platform-token"), Some(&base), None))
            .await;

    let alpha = signed_in_as(&running, "dev:alice", "/api/issues").await;
    assert_eq!(alpha.status(), 200);
    let alpha: Value = alpha.json().await.expect("json");
    let alpha_rows = alpha["issues"].as_array().expect("rows");
    assert_eq!(alpha_rows.len(), 1, "{alpha}");
    assert_eq!(alpha_rows[0]["number"], 11);
    assert_eq!(alpha["provenance"]["source"], "github:acme/alpha");
    assert_eq!(alpha["provenance"]["tenant"], "tenant-a");

    let beta = signed_in_as(&running, "dev:bob", "/api/issues").await;
    assert_eq!(beta.status(), 200);
    let beta: Value = beta.json().await.expect("json");
    let beta_rows = beta["issues"].as_array().expect("rows");
    assert_eq!(beta_rows.len(), 1, "{beta}");
    assert_eq!(beta_rows[0]["number"], 22);
    assert_eq!(beta["provenance"]["source"], "github:acme/beta");
    assert_eq!(beta["provenance"]["tenant"], "tenant-b");
    assert!(
        !beta_rows.iter().any(|row| row["number"] == 11),
        "tenant B never receives tenant A's repository issues"
    );

    // Asking tenant A again must return its own cached snapshot, not tenant B's.
    let alpha_hits = stub.hits_for("acme/alpha");
    let beta_hits = stub.hits_for("acme/beta");
    let alpha_again: Value = signed_in_as(&running, "dev:alice", "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    assert_eq!(alpha_again["issues"][0]["number"], 11);
    assert_eq!(
        stub.hits_for("acme/alpha"),
        alpha_hits,
        "the repeat alpha read is served from the cache, not GitHub"
    );
    assert_eq!(
        stub.hits_for("acme/beta"),
        beta_hits,
        "the beta cache entry is separate and untouched by the alpha repeat read"
    );
    assert_eq!(
        alpha_hits, 4,
        "one issue page, the pull page plus its no-Link short-page probe, and one queue call for alpha"
    );
    assert_eq!(
        beta_hits, 4,
        "one issue page, the pull page plus its no-Link short-page probe, and one queue call for beta"
    );
    assert_eq!(
        stub.auth_for("acme/alpha").as_deref(),
        Some("Bearer token-a"),
        "the alpha read uses the bound sealed credential, not the platform token"
    );
    assert_eq!(
        stub.auth_for("acme/beta").as_deref(),
        Some("Bearer token-b"),
        "the beta read uses its own bound sealed credential"
    );
}

/// @verify=REPOSP1.2 — a tenant with no registered repository gets a named not-configured error,
/// never the conveyor repository's issues.
#[tokio::test(flavor = "multi_thread")]
async fn tenant_without_registered_repository_is_refused() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "tenant-zero", "alice", "Alice").await;
    let mut repos = HashMap::new();
    repos.insert(
        "nonagenticai/conveyor".to_owned(),
        (json!([issue(1, "conveyor issue", "open")]), json!([])),
    );
    let (base, stub) = start_scoped_stub(repos).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("platform-token"), Some(&base), None))
            .await;

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 503);
    assert_eq!(
        response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("application/problem+json")
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-unconfigured");
    assert_eq!(body["status"], 503);
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or("")
            .contains("no registered repository"),
        "{body}"
    );
    assert!(
        body.get("issues").is_none(),
        "never the conveyor repository's issues"
    );
    assert_eq!(
        stub.total_hits(),
        0,
        "an unregistered tenant makes no GitHub request"
    );
}

/// P1.3: every issue row carries the pull requests that name it — open and merged.
#[tokio::test(flavor = "multi_thread")]
async fn issue_rows_carry_their_prs() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let issues = json!([
        issue(30, "in review", "open"),
        issue(31, "delivered", "closed"),
        issue(32, "with no pull", "open"),
    ]);
    let pulls = json!([
        {
            "number": 300,
            "state": "open",
            "merged_at": null,
            "html_url": "https://github.com/nonagenticai/conveyor/pull/300",
            "head": {"ref": "issue/30-in-review"},
            "body": "Closes #30",
        },
        {
            "number": 301,
            "state": "closed",
            "merged_at": "2026-11-29T06:00:00Z",
            "html_url": "https://github.com/nonagenticai/conveyor/pull/301",
            "head": {"ref": "issue/31-delivered"},
            "body": "Closes #31",
        },
    ]);
    let base = start_stub(issues, pulls).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let body: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let rows = body["issues"].as_array().expect("rows");
    let by_number = |number: u64| {
        rows.iter()
            .find(|row| row["number"] == number)
            .expect("a row")
            .clone()
    };
    let review = by_number(30);
    assert_eq!(review["prs"][0]["number"], 300);
    assert_eq!(review["prs"][0]["state"], "open");
    assert_eq!(review["prs"][0]["merged"], false);
    assert_eq!(
        review["prs"][0]["url"],
        "https://github.com/nonagenticai/conveyor/pull/300"
    );
    let delivered = by_number(31);
    assert_eq!(delivered["prs"][0]["number"], 301);
    assert_eq!(delivered["prs"][0]["merged"], true);
    assert_eq!(delivered["prs"][0]["mergedAt"], "2026-11-29T06:00:00Z");
    let none = by_number(32);
    assert_eq!(
        none["prs"].as_array().expect("a list").len(),
        0,
        "an issue with no pull carries an empty list, never an invented delivery fact"
    );
}

/// P1.1: a registry spread over several pages is fetched in full.
#[tokio::test(flavor = "multi_thread")]
async fn sweep_is_complete() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;

    let mut first_page = Vec::new();
    for number in 1..=100u64 {
        first_page.push(issue(number, "filler", "open"));
    }
    let issue_pages = vec![json!(first_page), json!([issue(101, "the last", "open")])];

    let mut first_pulls = Vec::new();
    for number in 1..=100u64 {
        first_pulls.push(json!({
            "number": 1000 + number,
            "state": "closed",
            "merged_at": null,
            "html_url": format!("https://github.com/nonagenticai/conveyor/pull/{}", 1000 + number),
            "head": {"ref": format!("docs/filler-{number}")},
            "body": "",
        }));
    }
    let pull_pages = vec![
        json!(first_pulls),
        json!([{
            "number": 2000,
            "state": "closed",
            "merged_at": "2026-11-29T07:00:00Z",
            "html_url": "https://github.com/nonagenticai/conveyor/pull/2000",
            "head": {"ref": "issue/101-the-last"},
            "body": "Closes #101",
        }]),
    ];
    let base = start_paged_stub(issue_pages, pull_pages).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let body: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    assert_eq!(body["source"], "github");
    let rows = body["issues"].as_array().expect("rows");
    assert_eq!(rows.len(), 101, "every page of issues is served");
    let last = rows
        .iter()
        .find(|row| row["number"] == 101)
        .expect("the page-2 issue");
    assert_eq!(last["prs"][0]["number"], 2000, "the page-2 pull links it");
    assert_eq!(last["merged"], true);
}

/// P1.2: a budget that cannot finish the sweep is an error, never a short map.
// @verify=IRPB.2 — an exhausted MAX_CALLS budget is an explicit error, never a short map.
#[tokio::test(flavor = "multi_thread")]
async fn truncated_refresh_refuses_instead_of_serving_a_short_map() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;

    // MAX_CALLS full pages plus the pull list's one call need MAX_CALLS + 1 calls, so the
    // shared budget truncates the sweep whatever its value.
    let full_page: Vec<Value> = (1..=100u64)
        .map(|number| issue(number, "filler", "open"))
        .collect();
    let issue_pages: Vec<Value> = (0..conveyor_api::issues::MAX_CALLS)
        .map(|_| json!(full_page.clone()))
        .collect();
    let base = start_paged_stub(issue_pages, vec![json!([])]).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(
        response.status(),
        502,
        "a truncated sweep must not be served as a github snapshot"
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["type"], "issue-registry-unavailable");
    assert!(
        body.get("issues").is_none(),
        "no shortened issue list is served"
    );
}

/// A slow GitHub refresh holds the single refresh slot without blocking any reader: the first
/// cold reader is answered from the committed file immediately, the refresh runs in the
/// background, and a concurrent reader also gets the committed file without fanning out.
// @verify=REGLOCK.1 — a slow refresh does not block a concurrent reader.
#[tokio::test(flavor = "multi_thread")]
async fn a_slow_refresh_does_not_block_a_concurrent_reader() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let web_root = std::env::temp_dir().join(format!("conveyor-reglock-{}", uuid::Uuid::new_v4()));
    write_committed_registry(&web_root, 7, "from the committed file");
    let (base, stub) = start_slow_stub(json!([issue(1, "from github", "open")])).await;
    let running = support::Running::start_with_config(config(
        &pg,
        Some("read-token"),
        Some(&base),
        web_root.to_str(),
    ))
    .await;

    let first = tokio::time::timeout(
        Duration::from_secs(5),
        anonymous_get(&running, "/design/data/issues.json"),
    )
    .await
    .expect("the cold reader is not blocked by the slow refresh");
    assert_eq!(first.status(), 200);
    let first_body: Value = first.json().await.expect("json");
    assert_eq!(
        first_body["source"], "file",
        "the cold reader gets the committed file"
    );
    assert_eq!(first_body["stale"], true);

    tokio::time::timeout(Duration::from_secs(10), stub.started.notified())
        .await
        .expect("the background refresh reaches GitHub");
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        1,
        "one refresh is in flight"
    );

    let response = tokio::time::timeout(
        Duration::from_secs(5),
        anonymous_get(&running, "/design/data/issues.json"),
    )
    .await
    .expect("a concurrent reader is not blocked by the slow refresh");
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(
        body["source"], "file",
        "the concurrent reader gets the committed file"
    );
    assert_eq!(body["stale"], true);
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        1,
        "the concurrent reader does not fan out to GitHub"
    );

    stub.release.notify_one();
    let refreshed = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let body: Value = anonymous_get(&running, "/design/data/issues.json")
                .await
                .json()
                .await
                .expect("json");
            if body["source"] == "github" {
                break body;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the background refresh stores the fresh snapshot");
    assert_eq!(refreshed["stale"], false);
    assert_eq!(refreshed["issues"][0]["number"], 1);

    let _ = std::fs::remove_dir_all(&web_root);
}

/// Concurrent readers never fan out to GitHub: while one refresh is in flight every other
/// reader answers from the committed file and the stub sees only the single issues request.
// @verify=REGLOCK.2 — concurrent readers do not fan out to GitHub while a refresh is in flight.
#[tokio::test(flavor = "multi_thread")]
async fn concurrent_readers_do_not_fan_out_to_github_while_a_refresh_is_in_flight() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let web_root =
        std::env::temp_dir().join(format!("conveyor-reglock-fanout-{}", uuid::Uuid::new_v4()));
    write_committed_registry(&web_root, 7, "from the committed file");
    let (base, stub) = start_slow_stub(json!([issue(1, "from github", "open")])).await;
    let running = support::Running::start_with_config(config(
        &pg,
        Some("read-token"),
        Some(&base),
        web_root.to_str(),
    ))
    .await;

    let first = tokio::time::timeout(
        Duration::from_secs(5),
        anonymous_get(&running, "/design/data/issues.json"),
    )
    .await
    .expect("the cold reader answers from the committed file");
    assert_eq!(first.status(), 200);
    let first_body: Value = first.json().await.expect("json");
    assert_eq!(first_body["source"], "file");
    tokio::time::timeout(Duration::from_secs(10), stub.started.notified())
        .await
        .expect("the background refresh reaches GitHub");

    let base_url = running.base();
    let readers: Vec<_> = (0..3)
        .map(|_| {
            let url = format!("{base_url}/design/data/issues.json");
            tokio::spawn(async move { reqwest::Client::new().get(url).send().await })
        })
        .collect();
    let responses = tokio::time::timeout(Duration::from_secs(5), async {
        let mut out = Vec::new();
        for reader in readers {
            out.push(
                reader
                    .await
                    .expect("reader task finishes")
                    .expect("reader request succeeds"),
            );
        }
        out
    })
    .await
    .expect("concurrent readers are not blocked by the slow refresh");
    for response in responses {
        assert_eq!(response.status(), 200);
        let body: Value = response.json().await.expect("json");
        assert_eq!(body["source"], "file");
        assert_eq!(body["stale"], true);
    }
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        1,
        "concurrent readers add no GitHub requests while a refresh is in flight"
    );

    stub.release.notify_one();
    let _ = std::fs::remove_dir_all(&web_root);
}

/// Measured live 2026-12-27: `/issues?state=all` returns 3,841 objects (1,942 issues + 1,899
/// pull requests) = 38 full pages and a 41-item page 39; `/pulls?state=all` returns 1,899 pulls
/// = 18 full pages and a 99-item page 19. 39 + 19 = 58 calls, inside `MAX_CALLS`; the live
/// `/issues` Link names only `rel="next"`, so the walk stops at the first short page.
// @verify=REGPAGE.1 — the measured 39 issue pages + 19 pull pages complete inside MAX_CALLS.
#[tokio::test(flavor = "multi_thread")]
async fn the_measured_registry_page_counts_fit_the_budget() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;

    let mut issue_pages: Vec<Value> = Vec::new();
    let mut number = 0u64;
    for page in 1..=39 {
        let count = if page == 39 { 41 } else { 100 };
        let batch: Vec<Value> = (0..count)
            .map(|_| {
                number += 1;
                issue(number, "measured", "closed")
            })
            .collect();
        issue_pages.push(json!(batch));
    }
    let mut pull_pages: Vec<Value> = Vec::new();
    let mut pull_number = 0u64;
    for page in 1..=19 {
        let count = if page == 19 { 99 } else { 100 };
        let batch: Vec<Value> = (0..count)
            .map(|_| {
                pull_number += 1;
                json!({
                    "number": 10_000 + pull_number,
                    "state": "closed",
                    "html_url": format!("https://example.test/pull/{}", 10_000 + pull_number),
                    "merged_at": Value::Null,
                    "created_at": "2026-11-01T00:00:00Z",
                    "updated_at": "2026-11-01T00:00:00Z",
                    "body": "",
                    "head": {"ref": format!("chore/filler-{pull_number}")},
                })
            })
            .collect();
        pull_pages.push(json!(batch));
    }
    let base = start_paged_stub(issue_pages, pull_pages).await;
    // A committed registry, here a fixture, answers the cold read; production does not ship that
    // file. So this test proves the page budget and not that the sweep beats `COLD_WAIT` on a
    // loaded runner. The sweep runs in the background; a sweep that exhausts `MAX_CALLS` never
    // becomes a `github` snapshot.
    let web_root =
        std::env::temp_dir().join(format!("conveyor-page-budget-{}", uuid::Uuid::new_v4()));
    write_committed_registry(&web_root, 7, "from the committed file");
    let running = support::Running::start_with_config(config(
        &pg,
        Some("read-token"),
        Some(&base),
        web_root.to_str(),
    ))
    .await;

    let body = tokio::time::timeout(conveyor_api::issues::REFRESH_TIMEOUT, async {
        loop {
            let response = signed_in_get(&running, "/api/issues").await;
            assert_eq!(response.status(), 200, "the registry answers every read");
            let body: Value = response.json().await.expect("json");
            if body["source"] == "github" {
                break body;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the measured 39 issue pages + 19 pull pages fit MAX_CALLS");
    assert_eq!(body["stale"], false);
    assert_eq!(body["partial"], false, "no page of either list is missing");
    assert_eq!(
        body["issues"].as_array().expect("rows").len(),
        3_841,
        "every row from all 39 issue pages is served"
    );
    let _ = std::fs::remove_dir_all(&web_root);
}

/// GitHub's live `/issues` list names only `rel="next"` in its `Link` header (measured
/// 2026-12-28) — no `rel="last"`. Without it the sweep used to walk ~38 pages one request at a
/// time (~31-32 s, exceeding the old 30 s ceiling). The Link-less walk must still fetch its
/// pages concurrently and stop at the first short page without serving a short map.
// @verify=IRSWEEP.1 — a Link-less multi-page issue sweep fetches pages concurrently and completely.
#[tokio::test(flavor = "multi_thread")]
async fn a_linkless_issue_sweep_fetches_pages_concurrently() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let mut pages: Vec<Value> = Vec::new();
    let mut number = 0u64;
    for page in 1..=20u64 {
        let count = if page == 20 { 5 } else { 100 };
        let batch: Vec<Value> = (0..count)
            .map(|_| {
                number += 1;
                issue(number, "linkless", "closed")
            })
            .collect();
        pages.push(json!(batch));
    }
    let (base, max_active) = start_concurrent_stub(pages).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 200, "the Link-less sweep completes");
    let body: Value = response.json().await.expect("json");
    assert_eq!(
        body["issues"].as_array().expect("rows").len(),
        1_905,
        "every row from all 20 pages is served"
    );
    assert!(
        max_active.load(Ordering::SeqCst) >= 2,
        "the Link-less issue pages are fetched concurrently, not one per round trip"
    );
}

/// P1.4/P3.1: both routes carry the same open-PR queue, including a label-only claim.
#[tokio::test(flavor = "multi_thread")]
async fn open_pulls_carry_merge_state() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let issues = json!([
        issue(1045, "the delivery tree", "open"),
        json!({
            "number": 1048,
            "title": "claimed, no branch",
            "state": "open",
            "state_reason": Value::Null,
            "html_url": "https://github.com/nonagenticai/conveyor/issues/1048",
            "updated_at": "2026-11-29T15:00:00Z",
            "created_at": "2026-11-01T00:00:00Z",
            "labels": [{"name": "status:claimed", "color": "FBCA04"}],
        }),
    ]);
    let queue = json!({"data": {"repository": {"pullRequests": {"nodes": [
        {
            "number": 1045,
            "title": "the delivery tree",
            "url": "https://github.com/nonagenticai/conveyor/pull/1045",
            "state": "OPEN",
            "isDraft": false,
            "mergeStateStatus": "CLEAN",
            "mergeable": "MERGEABLE",
            "autoMergeRequest": null,
            "statusCheckRollup": {"state": "SUCCESS"},
            "headRefName": "issue/1045-readmodel-panels",
            "createdAt": "2026-11-29T17:00:00Z",
            "updatedAt": "2026-11-29T18:00:00Z",
            "closingIssuesReferences": {"nodes": [{"number": 1045}]},
        },
        {
            "number": 1046,
            "title": "armed",
            "url": "https://github.com/nonagenticai/conveyor/pull/1046",
            "state": "OPEN",
            "isDraft": true,
            "mergeStateStatus": "DRAFT",
            "mergeable": "UNKNOWN",
            "autoMergeRequest": {"enabledAt": "2026-11-29T17:30:00Z"},
            "statusCheckRollup": null,
            "headRefName": "issue/1046-armed",
            "createdAt": "2026-11-29T17:10:00Z",
            "updatedAt": "2026-11-29T17:40:00Z",
            "closingIssuesReferences": {"nodes": []},
        },
    ]}, "refs": {"nodes": [
        {"name": "issue/1045-readmodel-panels", "target": {"committedDate": "2026-11-29T17:05:00Z"}},
        {"name": "issue/1047-claimed-no-pr", "target": {"committedDate": "2026-11-29T16:00:00Z"}},
    ]}}}});
    let base = start_stub_with_queue(issues, json!([]), queue).await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let body: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    let queue = &body["queue"];
    assert_eq!(queue["stale"], false);
    assert!(queue["error"].is_null());
    let pulls = queue["pulls"].as_array().expect("queue rows");
    assert_eq!(pulls.len(), 2);
    assert_eq!(pulls[0]["mergeStateStatus"], "CLEAN");
    assert_eq!(pulls[0]["armed"], false);
    assert_eq!(pulls[0]["checks"], "SUCCESS");
    assert_eq!(pulls[0]["issues"][0]["number"], 1045);
    assert_eq!(pulls[0]["head"], "issue/1045-readmodel-panels");
    assert_eq!(pulls[1]["armed"], true);
    assert_eq!(pulls[1]["isDraft"], true);
    assert!(pulls[1]["checks"].is_null());
    let claims = queue["claims"].as_array().expect("claims");
    assert_eq!(claims.len(), 2, "the branch claim and the label-only claim");
    assert_eq!(claims[0]["branch"], "issue/1047-claimed-no-pr");
    assert_eq!(claims[0]["issue"], 1047);
    assert_eq!(claims[0]["at"], "2026-11-29T16:00:00Z");
    let label_only = claims
        .iter()
        .find(|claim| claim["issue"] == 1048)
        .expect("the claimed issue with no branch");
    assert!(label_only["branch"].is_null());
    assert_eq!(label_only["state"], "claimed, no branch");

    let public: Value = anonymous_get(&running, "/design/data/issues.json")
        .await
        .json()
        .await
        .expect("json");
    assert_eq!(
        public["queue"], body["queue"],
        "the public pack carries the same queue the signed-in route returns"
    );
    assert!(
        public["issues"][0].get("prs").is_some(),
        "the public rows still carry their PR identity for the tree"
    );
}

/// A cold in-memory cache with the committed registry serves the file immediately (`source:
/// "file"`, `stale: true`, `age_seconds` from the file mtime) while the GitHub refresh runs in
/// the background; the next read after the refresh gets the live snapshot.
// @verify=IRSWEEP.5 — an empty cache serves the committed file fast while the refresh is in flight.
#[tokio::test(flavor = "multi_thread")]
async fn a_cold_signed_in_cache_serves_the_committed_file_while_the_refresh_runs() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let web_root =
        std::env::temp_dir().join(format!("conveyor-cold-file-{}", uuid::Uuid::new_v4()));
    write_committed_registry(&web_root, 7, "from the committed file");
    let file = std::fs::File::options()
        .write(true)
        .open(web_root.join("design/data/issues.json"))
        .expect("open the committed registry");
    file.set_modified(std::time::SystemTime::now() - Duration::from_secs(120))
        .expect("age the committed registry");
    drop(file);
    let (base, stub) = start_slow_stub(json!([issue(1, "from github", "open")])).await;
    let running = support::Running::start_with_config(config(
        &pg,
        Some("read-token"),
        Some(&base),
        web_root.to_str(),
    ))
    .await;

    let response = tokio::time::timeout(
        Duration::from_secs(2),
        signed_in_get(&running, "/api/issues"),
    )
    .await
    .expect("the cold request does not wait for the slow GitHub sweep");
    assert_eq!(
        response.status(),
        200,
        "a cold cache with committed data never 502s"
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "file");
    assert_eq!(body["stale"], true);
    assert_eq!(body["provenance"]["source"], "committed-file");
    assert!(
        body["age_seconds"].as_u64().expect("age") >= 120,
        "the age comes from the file mtime: {body}"
    );
    let rows = body["issues"].as_array().expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["number"], 7);
    assert_eq!(rows[0]["title"], "from the committed file");

    // The background refresh started and hit GitHub without fanning out.
    let hits = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let hits = stub.hits.load(Ordering::SeqCst);
            if hits >= 1 {
                break hits;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the background refresh reaches GitHub");
    assert_eq!(hits, 1, "one background sweep starts from the cold read");

    stub.release.notify_one();
    let refreshed = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let body: Value = signed_in_get(&running, "/api/issues")
                .await
                .json()
                .await
                .expect("json");
            if body["source"] == "github" {
                break body;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the background refresh warms the cache");
    assert_eq!(refreshed["stale"], false);
    assert_eq!(refreshed["issues"][0]["number"], 1);
    let _ = std::fs::remove_dir_all(&web_root);
}

/// A paged GitHub stub that injects bounded or permanent page failures as a 200 HTML body (the
/// non-JSON shape a proxy or GitHub error page returns, which reqwest reports as
/// `error decoding response body`). Records per-page hit counts so the retries are observable.
#[derive(Clone)]
struct FaultyStub {
    issue_pages: Arc<Vec<Value>>,
    pull_pages: Arc<Vec<Value>>,
    issue_last: Option<usize>,
    failures_left: Arc<Mutex<HashMap<(String, usize), usize>>>,
    always_fail: Arc<HashSet<(String, usize)>>,
    hits: Arc<Mutex<HashMap<(String, usize), usize>>>,
}

impl FaultyStub {
    fn hits_for(&self, kind: &str, page: usize) -> usize {
        self.hits
            .lock()
            .expect("stub hits")
            .get(&(kind.to_owned(), page))
            .copied()
            .unwrap_or(0)
    }

    fn response(&self, kind: &str, query: &HashMap<String, String>) -> axum::response::Response {
        let page: usize = query
            .get("page")
            .and_then(|page| page.parse().ok())
            .unwrap_or(1);
        let key = (kind.to_owned(), page);
        *self
            .hits
            .lock()
            .expect("stub hits")
            .entry(key.clone())
            .or_insert(0) += 1;
        if self.always_fail.contains(&key) {
            return html_error();
        }
        if let Some(remaining) = self
            .failures_left
            .lock()
            .expect("stub failures")
            .get_mut(&key)
            && *remaining > 0
        {
            *remaining -= 1;
            return html_error();
        }
        let pages = if kind == "issues" {
            &self.issue_pages
        } else {
            &self.pull_pages
        };
        let body = pages
            .get(page.saturating_sub(1))
            .cloned()
            .unwrap_or_else(|| json!([]));
        if kind == "issues"
            && let Some(last) = self.issue_last
        {
            return with_link(body, last);
        }
        Json(body).into_response()
    }
}

fn html_error() -> axum::response::Response {
    (
        axum::http::StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "text/html")],
        "<html><body>upstream error</body></html>",
    )
        .into_response()
}

async fn faulty_issues(
    State(stub): State<FaultyStub>,
    Query(query): Query<HashMap<String, String>>,
) -> axum::response::Response {
    stub.response("issues", &query)
}

async fn faulty_pulls(
    State(stub): State<FaultyStub>,
    Query(query): Query<HashMap<String, String>>,
) -> axum::response::Response {
    stub.response("pulls", &query)
}

async fn faulty_graphql() -> Json<Value> {
    Json(empty_queue())
}

async fn start_faulty_stub(
    issue_pages: Vec<Value>,
    pull_pages: Vec<Value>,
    issue_last: Option<usize>,
    failures_left: Vec<((&str, usize), usize)>,
    always_fail: Vec<(&str, usize)>,
) -> (String, FaultyStub) {
    let stub = FaultyStub {
        issue_pages: Arc::new(issue_pages),
        pull_pages: Arc::new(pull_pages),
        issue_last,
        failures_left: Arc::new(Mutex::new(
            failures_left
                .into_iter()
                .map(|((kind, page), count)| ((kind.to_owned(), page), count))
                .collect(),
        )),
        always_fail: Arc::new(
            always_fail
                .into_iter()
                .map(|(kind, page)| (kind.to_owned(), page))
                .collect(),
        ),
        hits: Arc::new(Mutex::new(HashMap::new())),
    };
    let app = Router::new()
        .route("/repos/nonagenticai/conveyor/issues", get(faulty_issues))
        .route("/repos/nonagenticai/conveyor/pulls", get(faulty_pulls))
        .route("/graphql", post(faulty_graphql))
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

/// One page fails once with a non-JSON body; the bounded retry fetches it and the full sweep is
/// served complete.
// @verify=IRSWEEP.6 — a single failed page is retried and the full sweep recovers.
#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_fails_once_is_retried_and_the_full_sweep_recovers() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let first_page: Vec<Value> = (1..=100u64)
        .map(|number| issue(number, "first page", "closed"))
        .collect();
    let second_page = vec![issue(101, "the second page", "open")];
    let (base, stub) = start_faulty_stub(
        vec![json!(first_page), json!(second_page)],
        vec![json!([])],
        None,
        vec![(("issues", 2), 1)],
        vec![],
    )
    .await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 200, "the retried sweep completes");
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "github");
    assert_eq!(
        body["partial"], false,
        "a recovered page is not partial: {body}"
    );
    assert!(body.get("missing").is_none(), "{body}");
    let rows = body["issues"].as_array().expect("rows");
    assert_eq!(rows.len(), 101, "the retried page's row is included");
    assert!(
        rows.iter().any(|row| row["number"] == 101),
        "page 2's row survived the retry"
    );
    assert_eq!(
        stub.hits_for("issues", 2),
        2,
        "page 2 failed once and succeeded on its retry"
    );
    assert_eq!(stub.hits_for("issues", 1), 1);
}

/// One page keeps failing with a non-JSON body after its retries: the sweep is still usable and
/// keeps every page it fetched (including pages after the failed one), marked partial with the
/// gap listed.
// @verify=IRSWEEP.7 — a permanently failing page yields a partial sweep, never a discarded one.
#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_keeps_failing_leaves_a_usable_partial_sweep() {
    let pg = support::Pg::fresh().await;
    seeded_tenant(&pg).await;
    let first_page: Vec<Value> = (1..=100u64)
        .map(|number| issue(number, "first page", "closed"))
        .collect();
    let second_page: Vec<Value> = (101..=200u64)
        .map(|number| issue(number, "missing page", "closed"))
        .collect();
    let third_page = vec![issue(201, "the third page", "open")];
    let (base, stub) = start_faulty_stub(
        vec![json!(first_page), json!(second_page), json!(third_page)],
        vec![json!([])],
        Some(3),
        vec![],
        vec![("issues", 2)],
    )
    .await;
    let running =
        support::Running::start_with_config(config(&pg, Some("read-token"), Some(&base), None))
            .await;

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(
        response.status(),
        200,
        "one bad page does not fail the whole sweep"
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "github");
    assert_eq!(body["partial"], true, "{body}");
    let missing = body["missing"].as_array().expect("missing pages");
    assert!(
        missing.iter().any(|entry| {
            entry
                .as_str()
                .is_some_and(|text| text.contains("issues page 2") && text.contains("non-JSON"))
        }),
        "the gap names the page and classifies it as a non-JSON fetch error: {body}"
    );
    let rows = body["issues"].as_array().expect("rows");
    assert_eq!(
        rows.len(),
        101,
        "page 1 and page 3 rows are kept; only the failed page is missing"
    );
    assert!(rows.iter().any(|row| row["number"] == 1));
    assert!(
        rows.iter().any(|row| row["number"] == 201),
        "pages after the failed page are kept: {body}"
    );
    assert!(!rows.iter().any(|row| row["number"] == 101));
    assert_eq!(
        stub.hits_for("issues", 2),
        3,
        "the failed page is tried once plus two retries"
    );
    assert_eq!(stub.hits_for("issues", 3), 1);

    let again: Value = signed_in_get(&running, "/api/issues")
        .await
        .json()
        .await
        .expect("json");
    assert_eq!(
        again["partial"], true,
        "the partial snapshot is cached usable"
    );
    assert_eq!(again["issues"].as_array().expect("rows").len(), 101);
}

/// Write one committed registry fixture under `root/design/data/issues.json`.
fn write_committed_registry(root: &std::path::Path, number: u64, title: &str) {
    let design = root.join("design/data");
    std::fs::create_dir_all(&design).expect("temp root");
    std::fs::write(
        design.join("issues.json"),
        serde_json::to_vec(&json!({
            "schema": "issue-registry/v1",
            "issues": [issue(number, title, "open")],
        }))
        .expect("fixture"),
    )
    .expect("write the fixture");
}

/// @verify=DATAISSUES.1 — a public tenant with two registered repositories uses the explicitly
/// configured public repository and refreshes from its GitHub API rather than the file fallback.
#[tokio::test(flavor = "multi_thread")]
async fn public_tenant_resolves_configured_repository_with_two_bindings() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    register_repository(
        &pg,
        seeded.tenant,
        "nonagenticai/conveyor",
        "github.read",
        "read-token",
    )
    .await;
    register_repository(
        &pg,
        seeded.tenant,
        "nonagenticai/nonagentic_homepage",
        "github.read.home",
        "home-token",
    )
    .await;
    let mut repos = HashMap::new();
    repos.insert(
        "nonagenticai/conveyor".to_owned(),
        (
            json!([issue(3348, "the configured repository issue", "open")]),
            json!([]),
        ),
    );
    repos.insert(
        "nonagenticai/nonagentic_homepage".to_owned(),
        (
            json!([issue(100, "the other repository issue", "open")]),
            json!([]),
        ),
    );
    let (base, stub) = start_scoped_stub(repos).await;
    let running = support::Running::start_with_config(config_with(
        &pg,
        Some("platform-token"),
        Some(&base),
        None,
        Some("nonagenticai/conveyor"),
        None,
    ))
    .await;

    let response = anonymous_get(&running, "/design/data/issues.json").await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(
        body["source"], "github",
        "the configured repository refreshes live instead of returning the file fallback: {body}"
    );
    assert_eq!(body["stale"], false);
    assert_eq!(body["provenance"]["source"], "github:nonagenticai/conveyor");
    let rows = body["issues"].as_array().expect("rows");
    assert_eq!(rows.len(), 1, "{body}");
    assert_eq!(rows[0]["number"], 3348);
    assert!(
        stub.hits_for("nonagenticai/conveyor") > 0,
        "the configured repository was read from GitHub"
    );
    assert_eq!(
        stub.hits_for("nonagenticai/nonagentic_homepage"),
        0,
        "the other registered repository was never read"
    );
    assert_eq!(
        stub.auth_for("nonagenticai/conveyor").as_deref(),
        Some("Bearer read-token"),
        "the configured repository's sealed credential is used"
    );
}

/// @verify=DATAISSUES.2 — an ambiguous public tenant binding with no configured repository is
/// surfaced as a payload warning and the fallback is explicitly marked stale; no repository is
/// guessed.
#[tokio::test(flavor = "multi_thread")]
async fn public_tenant_ambiguous_binding_is_surfaced() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "public", "alice", "Alice").await;
    register_repository(
        &pg,
        seeded.tenant,
        "nonagenticai/conveyor",
        "github.read",
        "read-token",
    )
    .await;
    register_repository(
        &pg,
        seeded.tenant,
        "nonagenticai/nonagentic_homepage",
        "github.read.home",
        "home-token",
    )
    .await;
    let web_root = std::env::temp_dir().join(format!("conveyor-3373-amb-{}", uuid::Uuid::new_v4()));
    write_committed_registry(&web_root, 7, "from the committed file");
    let (base, stub) = start_scoped_stub(HashMap::new()).await;
    let running = support::Running::start_with_config(config_with(
        &pg,
        Some("platform-token"),
        Some(&base),
        web_root.to_str(),
        None,
        Some("/nonexistent-design-pack-root-for-3373"),
    ))
    .await;

    let response = anonymous_get(&running, "/design/data/issues.json").await;
    assert_eq!(
        response.status(),
        200,
        "an ambiguous binding still answers the stale fallback"
    );
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "file");
    assert_eq!(
        body["stale"], true,
        "the fallback is explicitly marked stale: {body}"
    );
    assert_eq!(body["issues"][0]["number"], 7);
    let warning = body["warning"]
        .as_str()
        .expect("the ambiguity is surfaced in a payload warning");
    assert!(
        warning.contains("issue-registry-repository-ambiguous"),
        "{warning}"
    );
    assert!(
        warning.contains('2'),
        "the warning names the count: {warning}"
    );
    assert_eq!(
        stub.total_hits(),
        0,
        "no repository is guessed and no GitHub request is made"
    );
    let _ = std::fs::remove_dir_all(&web_root);
}

/// #3373 review: the public fallback warning is a stable generic code and tenant slug; an
/// unconfigured binding's raw credential/store detail stays in the server log.
#[tokio::test(flavor = "multi_thread")]
async fn public_tenant_unresolved_binding_warning_is_generic() {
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
            url: "https://github.com/nonagenticai/conveyor.git".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: None,
        },
    )
    .await
    .expect("register the repository without a credential");
    tx.commit().await.expect("commit the repository fixture");
    let web_root =
        std::env::temp_dir().join(format!("conveyor-3373-unresolved-{}", uuid::Uuid::new_v4()));
    write_committed_registry(&web_root, 7, "from the committed file");
    let (base, stub) = start_scoped_stub(HashMap::new()).await;
    let running = support::Running::start_with_config(config_with(
        &pg,
        Some("platform-token"),
        Some(&base),
        web_root.to_str(),
        None,
        Some("/nonexistent-design-pack-root-for-3373-unresolved"),
    ))
    .await;

    let response = anonymous_get(&running, "/design/data/issues.json").await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "file");
    assert_eq!(body["stale"], true);
    assert_eq!(body["issues"][0]["number"], 7);
    let warning = body["warning"]
        .as_str()
        .expect("the unresolved binding is surfaced in a payload warning");
    assert_eq!(
        warning,
        "issue-registry-repository-unresolved: tenant public; repository binding could not be resolved",
        "the public warning carries no raw store or credential detail"
    );
    assert_eq!(stub.total_hits(), 0, "no GitHub request is made");
    let _ = std::fs::remove_dir_all(&web_root);
}

/// @verify=DATAISSUES.3 — the committed-file fallback serves the design-pack root's rows when
/// both the design-pack root and the image web root carry issues.json.
#[tokio::test(flavor = "multi_thread")]
async fn fallback_prefers_design_pack_root_over_image() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let base_dir =
        std::env::temp_dir().join(format!("conveyor-3373-live-{}", uuid::Uuid::new_v4()));
    let image = base_dir.join("image");
    let live = base_dir.join("live");
    write_committed_registry(&image, 3275, "from the image root");
    write_committed_registry(&live, 3348, "from the design-pack root");
    let running = support::Running::start_with_config(config_with(
        &pg,
        None,
        None,
        image.to_str(),
        None,
        live.to_str(),
    ))
    .await;

    let response = anonymous_get(&running, "/design/data/issues.json").await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "file");
    assert_eq!(body["stale"], true);
    let rows = body["issues"].as_array().expect("rows");
    assert_eq!(rows.len(), 1, "{body}");
    assert_eq!(
        rows[0]["number"], 3348,
        "the design-pack root's rows win over the image root's: {body}"
    );
    assert_eq!(rows[0]["title"], "from the design-pack root");
    let _ = std::fs::remove_dir_all(&base_dir);
}

/// @verify=DATAISSUES.4 — with no CONVEYOR_DESIGN_PACK_ROOT the image web root's issues.json is
/// served unchanged.
#[tokio::test(flavor = "multi_thread")]
async fn fallback_uses_image_root_when_design_pack_root_unset() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let web_root =
        std::env::temp_dir().join(format!("conveyor-3373-image-{}", uuid::Uuid::new_v4()));
    write_committed_registry(&web_root, 7, "from the image root");
    let running = support::Running::start_with_config(config_with(
        &pg,
        None,
        None,
        web_root.to_str(),
        None,
        None,
    ))
    .await;

    let response = anonymous_get(&running, "/design/data/issues.json").await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "file");
    assert_eq!(body["stale"], true);
    let rows = body["issues"].as_array().expect("rows");
    assert_eq!(rows.len(), 1, "{body}");
    assert_eq!(rows[0]["number"], 7);
    assert_eq!(rows[0]["title"], "from the image root");
    assert!(
        body.get("warning").is_none(),
        "an unset design-pack root carries no ambiguity warning: {body}"
    );
    let _ = std::fs::remove_dir_all(&web_root);
}
