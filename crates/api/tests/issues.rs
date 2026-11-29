//! U1 (#998): the live issue registry.
//!
//! `cargo test -p conveyor-api --test issues`.
//!
//! A stub GitHub serves the lists; the signed-in route matches its counts and its merged map;
//! no token serves the committed file marked stale; a signed-out caller is refused; a title is
//! redacted on both doors (the signed-in route and the signed-out pack path).

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Clone)]
struct Stub {
    issues: Value,
    pulls: Value,
}

async fn stub_issues(State(stub): State<Stub>) -> Json<Value> {
    Json(stub.issues.clone())
}

async fn stub_pulls(State(stub): State<Stub>) -> Json<Value> {
    Json(stub.pulls.clone())
}

/// A stub GitHub serving one page of issues and pulls, on its own loopback port.
async fn start_stub(issues: Value, pulls: Value) -> String {
    let app = Router::new()
        .route("/repos/nonagenticai/conveyor/issues", get(stub_issues))
        .route("/repos/nonagenticai/conveyor/pulls", get(stub_pulls))
        .with_state(Stub { issues, pulls });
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
    issue_pages: Vec<Value>,
    pull_pages: Vec<Value>,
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

/// A stub GitHub serving a distinct list per `page` query, so the pagination loop is exercised.
async fn start_paged_stub(issue_pages: Vec<Value>, pull_pages: Vec<Value>) -> String {
    let app = Router::new()
        .route("/repos/nonagenticai/conveyor/issues", get(paged_issues))
        .route("/repos/nonagenticai/conveyor/pulls", get(paged_pulls))
        .with_state(PagedStub {
            issue_pages,
            pull_pages,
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

fn config(
    pg: &support::Pg,
    token: Option<&str>,
    github_base: Option<&str>,
    web_root: Option<&str>,
) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let token = token.map(str::to_owned);
    let github_base = github_base.map(str::to_owned);
    let web_root = web_root.map(str::to_owned);
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_PUBLIC_TENANT" => Some("public".into()),
        "CONVEYOR_WEB_ROOT" => web_root.clone(),
        "GITHUB_READ_TOKEN" => token.clone(),
        "CONVEYOR_GITHUB_API_BASE" => github_base.clone(),
        _ => None,
    })
    .expect("test config")
}

async fn signed_in_get(running: &support::Running, path: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("{}{path}", running.base()))
        .header(reqwest::header::AUTHORIZATION, "Bearer dev:alice")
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
    support::seed(&pg, "public", "alice", "Alice").await;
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
    support::seed(&pg, "public", "alice", "Alice").await;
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
    support::seed(&pg, "public", "alice", "Alice").await;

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

#[tokio::test(flavor = "multi_thread")]
async fn missing_token_serves_file_stale() {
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

    let response = signed_in_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json");
    assert_eq!(body["source"], "file", "no token means the committed file");
    assert_eq!(body["stale"], true, "and it says so");
    assert!(body["age_seconds"].is_u64(), "with its age");
    assert_eq!(body["issues"].as_array().expect("rows").len(), 1);
    let _ = std::fs::remove_dir_all(&web_root);
}

#[tokio::test(flavor = "multi_thread")]
async fn redacts_titles_on_both_paths() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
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

#[tokio::test(flavor = "multi_thread")]
async fn signed_out_is_refused() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "public", "alice", "Alice").await;
    let running = support::Running::start_with_config(config(&pg, None, None, None)).await;
    let response = anonymous_get(&running, "/api/issues").await;
    assert_eq!(response.status(), 401, "the live route is signed in");
}
