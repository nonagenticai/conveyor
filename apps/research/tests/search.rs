//! `POST /api/search`: the non-contract web-search extension, against local
//! fixture servers standing in for Bing's and DuckDuckGo's HTML endpoints.
//!
//! @verify=A2UIV6-SEARCH-1

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post as post_route;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use conveyor_research::router::{AppState, Config, EXTENSION_ROUTES, ROUTES, build_app};

const BING_FIXTURE: &str = include_str!("fixtures/search/bing.html");
const DDG_FIXTURE: &str = include_str!("fixtures/search/ddg.html");

#[derive(Clone, Default)]
struct Stub {
    hits: Arc<AtomicUsize>,
}

async fn bing(State(stub): State<Stub>, body: String) -> impl IntoResponse {
    if !body.contains("q=") {
        return (StatusCode::BAD_REQUEST, "missing q").into_response();
    }
    stub.hits.fetch_add(1, Ordering::SeqCst);
    (
        StatusCode::OK,
        [("content-type", "text/html; charset=utf-8")],
        BING_FIXTURE,
    )
        .into_response()
}

async fn duckduckgo(State(stub): State<Stub>, body: String) -> impl IntoResponse {
    if !body.contains("q=") {
        return (StatusCode::BAD_REQUEST, "missing q").into_response();
    }
    stub.hits.fetch_add(1, Ordering::SeqCst);
    (
        StatusCode::OK,
        [("content-type", "text/html; charset=utf-8")],
        DDG_FIXTURE,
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

#[test]
fn the_extension_is_not_part_of_the_captured_contract() {
    assert_eq!(ROUTES.len(), 6);
    assert_eq!(EXTENSION_ROUTES, &[("POST", "/api/search")]);
    assert!(
        !ROUTES
            .iter()
            .any(|(_, path)| *path == EXTENSION_ROUTES[0].1)
    );
}

// @verify=WS-SEARCH-BING-1
#[tokio::test]
async fn a_bing_query_returns_titled_deduplicated_http_results() {
    let stub = Stub::default();
    let router = Router::new()
        .route("/search", post_route(bing))
        .with_state(stub.clone());
    let base = serve(router).await;

    let (status, body) = post(
        app(format!("{base}/search"), String::new()),
        json!({ "query": "  sourdough bakery  ", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["query"], "sourdough bakery");
    assert_eq!(body["engine"], "bing");
    let results = body["results"].as_array().expect("results array");
    assert_eq!(results.len(), 2, "{results:?}");
    assert_eq!(results[0]["url"], "https://example.com/sourdough");
    assert_eq!(results[0]["title"], "Sourdough Bakery — Example");
    assert_eq!(results[0]["snippet"], "Fresh sourdough baked daily.");
    assert_eq!(results[1]["url"], "https://second.example/menu");
    assert_eq!(results[1]["title"], "Second Bakery Menu");

    // One upstream hit, then the second identical call is answered from the
    // 5-minute cache.
    let (status, _) = post(
        app(format!("{base}/search"), String::new()),
        json!({ "query": "sourdough bakery", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stub.hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn the_limit_caps_the_answer() {
    let router = Router::new()
        .route("/search", post_route(bing))
        .with_state(Stub::default());
    let base = serve(router).await;
    let (status, body) = post(
        app(format!("{base}/search"), String::new()),
        json!({ "query": "bread", "limit": 1 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["results"].as_array().expect("array").len(), 1);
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

// @verify=WS-SEARCH-FALLBACK-2
#[tokio::test]
async fn a_failed_primary_falls_back_and_all_failures_are_a_named_502() {
    // A failing primary falls back once to DuckDuckGo and returns its parsed results.
    let stub = Stub::default();
    let router = Router::new()
        .route("/search", post_route(broken))
        .route("/duckduckgo/html", post_route(duckduckgo))
        .with_state(stub.clone());
    let base = serve(router).await;
    let (status, body) = post(
        app(format!("{base}/search"), format!("{base}/duckduckgo/html")),
        json!({ "query": "fallback topic", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["engine"], "duckduckgo");
    let results = body["results"].as_array().expect("results array");
    assert_eq!(results.len(), 2, "{results:?}");
    assert_eq!(results[0]["url"], "https://example.com/sourdough");
    assert_eq!(results[1]["url"], "https://second.example/menu");
    assert_eq!(stub.hits.load(Ordering::SeqCst), 1);

    // A 200 challenge page is a provider failure, not an empty success; when the
    // fallback also fails the answer is an honest 502.
    let router = Router::new()
        .route("/search", post_route(challenged))
        .route("/duckduckgo/html", post_route(broken));
    let base = serve(router).await;
    let (status, body) = post(
        app(format!("{base}/search"), format!("{base}/duckduckgo/html")),
        json!({ "query": "challenge topic", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(body["error"]["code"], "search_unavailable");

    // Every provider failing is a named 502.
    let router = Router::new()
        .route("/search", post_route(broken))
        .route("/duckduckgo/html", post_route(broken));
    let base = serve(router).await;
    let (status, body) = post(
        app(format!("{base}/search"), format!("{base}/duckduckgo/html")),
        json!({ "query": "unreachable topic", "limit": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(body["error"]["code"], "search_unavailable");
}
