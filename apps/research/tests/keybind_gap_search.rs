//! Dedicated tests for the three closed-unit #2770 webscraper search keys (gap unit #3414).
//!
//! #2770 landed `POST /api/search` with Bing primary and a DuckDuckGo fallback; #2823 superseded
//! the provider chain with Seznam primary and an Mwmbl JSON fallback (the successor tags live on
//! the existing `search.rs` tests and are left untouched). These dedicated tests bind the closed
//! unit's three scenarios on the current provider chain: a primary-provider query returns titled,
//! deduplicated http(s) results within the limit and is cached; a failed primary falls back once
//! and every provider failing is a named 502; malformed queries are refused 422 before any fetch.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use conveyor_research::router::{AppState, Config, build_app};

const SEZNAM_FIXTURE: &str = include_str!("fixtures/search/seznam.html");
const MWMBL_FIXTURE: &str = include_str!("fixtures/search/mwmbl.json");

#[derive(Clone, Default)]
struct Stub {
    hits: Arc<AtomicUsize>,
}

async fn seznam(
    State(stub): State<Stub>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    if !params.contains_key("q") || params.get("lang").map(String::as_str) != Some("en") {
        return (StatusCode::BAD_REQUEST, "missing q or lang").into_response();
    }
    stub.hits.fetch_add(1, Ordering::SeqCst);
    (
        StatusCode::OK,
        [("content-type", "text/html; charset=utf-8")],
        SEZNAM_FIXTURE,
    )
        .into_response()
}

async fn mwmbl(
    State(stub): State<Stub>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    if !params.contains_key("s") {
        return (StatusCode::BAD_REQUEST, "missing s").into_response();
    }
    stub.hits.fetch_add(1, Ordering::SeqCst);
    (
        StatusCode::OK,
        [("content-type", "application/json; charset=utf-8")],
        MWMBL_FIXTURE,
    )
        .into_response()
}

async fn broken() -> impl IntoResponse {
    (StatusCode::SERVICE_UNAVAILABLE, "try later").into_response()
}

async fn challenged() -> impl IntoResponse {
    (
        StatusCode::OK,
        [("content-type", "text/html; charset=utf-8")],
        "<html><title>Making sure you're not a bot!</title></html>",
    )
        .into_response()
}

async fn serve(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    format!("http://127.0.0.1:{}", address.port())
}

fn app(search_base_url: String, search_fallback_url: String) -> Router {
    build_app(AppState::new(Config {
        bind_host: "127.0.0.1".to_string(),
        bind_port: 0,
        enable_docs: false,
        ssrf_allowed_hosts: vec!["127.0.0.1".to_string()],
        max_response_bytes: conveyor_research::router::DEFAULT_MAX_RESPONSE_BYTES,
        search_base_url,
        search_fallback_url,
        service_name: "webscraper-service".to_string(),
        version: "1.0.0".to_string(),
    }))
}

async fn post(app: Router, body: Value) -> (StatusCode, Value) {
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/search")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let value = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes).to_string() }));
    (status, value)
}

// @verify=WS-SEARCH-BING-1
#[tokio::test]
async fn a_primary_provider_query_returns_titled_deduplicated_http_results() {
    let stub = Stub::default();
    let router = Router::new()
        .route("/search", get(seznam))
        .with_state(stub.clone());
    let base = serve(router).await;

    let (status, body) = post(
        app(format!("{base}/search"), String::new()),
        json!({ "query": "  keybind gap primary query  ", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["query"], "keybind gap primary query");
    assert_eq!(body["engine"], "seznam");
    let results = body["results"].as_array().expect("results array");
    assert_eq!(
        results.len(),
        2,
        "duplicates and non-http links are dropped: {results:?}"
    );
    for result in results {
        assert!(
            result["title"]
                .as_str()
                .is_some_and(|title| !title.is_empty()),
            "{result}"
        );
        assert!(
            result["url"]
                .as_str()
                .is_some_and(|url| url.starts_with("https://")),
            "{result}"
        );
    }
    assert_eq!(results[0]["url"], "https://example.com/sourdough");
    assert_eq!(results[0]["title"], "Sourdough Bakery — Example");
    assert_eq!(results[1]["url"], "https://second.example/menu");

    // One upstream hit, then the second identical call is answered from the 5-minute cache.
    let (status, _) = post(
        app(format!("{base}/search"), String::new()),
        json!({ "query": "keybind gap primary query", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stub.hits.load(Ordering::SeqCst), 1);
}

// @verify=WS-SEARCH-FALLBACK-2
#[tokio::test]
async fn a_failed_primary_falls_back_once_and_all_failures_are_a_named_502() {
    // A failing primary falls back once to the fallback provider and returns its parsed results.
    let stub = Stub::default();
    let router = Router::new()
        .route("/search", get(broken))
        .route("/mwmbl/search", get(mwmbl))
        .with_state(stub.clone());
    let base = serve(router).await;
    let (status, body) = post(
        app(format!("{base}/search"), format!("{base}/mwmbl/search")),
        json!({ "query": "keybind gap fallback query", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["engine"], "mwmbl");
    let results = body["results"].as_array().expect("results array");
    assert_eq!(results.len(), 2, "{results:?}");
    assert_eq!(results[0]["title"], "Sourdough Bakery — Example");
    assert_eq!(stub.hits.load(Ordering::SeqCst), 1);

    // A 200 challenge page is a provider failure, not an empty success; when every provider
    // fails the answer is an honest 502 with the named error code.
    let router = Router::new()
        .route("/search", get(challenged))
        .route("/mwmbl/search", get(broken));
    let base = serve(router).await;
    let (status, body) = post(
        app(format!("{base}/search"), format!("{base}/mwmbl/search")),
        json!({ "query": "keybind gap challenge query", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(body["error"]["code"], "search_unavailable");

    let router = Router::new()
        .route("/search", get(broken))
        .route("/mwmbl/search", get(broken));
    let base = serve(router).await;
    let (status, body) = post(
        app(format!("{base}/search"), format!("{base}/mwmbl/search")),
        json!({ "query": "keybind gap unreachable query", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(body["error"]["code"], "search_unavailable");
}

// @verify=WS-SEARCH-REFUSAL-3
#[tokio::test]
async fn malformed_queries_are_refused_before_any_fetch() {
    let base = "http://127.0.0.1:9/search".to_string();
    let (status, _) = post(app(base.clone(), String::new()), json!({ "query": "   " })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = post(
        app(base.clone(), String::new()),
        json!({ "query": "x".repeat(201) }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = post(
        app(base.clone(), String::new()),
        json!({ "query": "bread", "limit": 0 }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = post(
        app(base, String::new()),
        json!({ "query": "bread", "limit": 11 }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
