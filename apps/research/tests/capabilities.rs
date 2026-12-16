//! The declared surface is truthful (@1731 P1).
//!
//! Three scenarios, one per `@verify` id in the issue:
//!
//! - `@verify=ws-capability-list-adopted` — every field of `ScrapeIn`/`BulkIn`
//!   either has its documented effect or is refused `422` naming it. Nothing is
//!   silently ignored.
//! - `@verify=ws-schema-errors-typed` — an extraction schema that cannot be
//!   honoured answers `422 schema_error` naming the selector, never `[]`.
//! - `@verify=ws-response-size-bounded` — a body past `MAX_RESPONSE_BYTES` is
//!   refused `413 payload_too_large`, and the cap is stated in the contract.
//!
//! The pages are served by a local fixture server, so the fetch path is real
//! and the SSRF allowlist is the test's own loopback exception.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use conveyor_research::router::{AppState, Config, DEFAULT_MAX_RESPONSE_BYTES, build_app};

const HOST: &str = "127.0.0.1";
const SMALL_CAP: usize = 4 * 1024;

/// A page with two `.card` records, a page with none, and a body larger than
/// the test cap.
async fn fixture_server() -> String {
    let router = Router::new()
        .route("/ok.html", get(cards_page))
        .route("/nocards.html", get(no_cards_page))
        .route("/huge.html", get(huge_page));
    let listener = tokio::net::TcpListener::bind((HOST, 0))
        .await
        .expect("bind fixture server");
    let address = listener.local_addr().expect("fixture address");
    tokio::spawn(async move {
        axum::serve(listener, router).await.expect("fixture server");
    });
    format!("http://{address}")
}

async fn cards_page() -> Response {
    (
        StatusCode::OK,
        [("content-type", "text/html; charset=utf-8")],
        "<html><body>\
         <div class=\"card\"><span class=\"name\">Alpha</span><span class=\"price\">1.00</span></div>\
         <div class=\"card\"><span class=\"name\">Beta</span><span class=\"price\">2.00</span></div>\
         </body></html>",
    )
        .into_response()
}

async fn no_cards_page() -> Response {
    (
        StatusCode::OK,
        [("content-type", "text/html; charset=utf-8")],
        "<html><body><p>nothing to extract</p></body></html>",
    )
        .into_response()
}

async fn huge_page() -> Response {
    // Twice the test cap, generated rather than checked in.
    let body = "x".repeat(SMALL_CAP * 2);
    (
        StatusCode::OK,
        [("content-type", "text/html; charset=utf-8")],
        body,
    )
        .into_response()
}

fn app(max_response_bytes: usize) -> Router {
    build_app(AppState::new(Config {
        bind_host: HOST.to_string(),
        bind_port: 0,
        enable_docs: false,
        ssrf_allowed_hosts: vec![HOST.to_string()],
        max_response_bytes,
        search_base_url: conveyor_research::search::DEFAULT_SEARCH_BASE_URL.to_string(),
        search_fallback_url: conveyor_research::search::DEFAULT_SEARCH_FALLBACK_URL.to_string(),
        service_name: "webscraper-service".to_string(),
        version: "1.0.0".to_string(),
    }))
}

async fn post(app: &Router, path: &str, body: &str) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(path)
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
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

#[tokio::test]
async fn every_declared_field_is_served_or_refused_by_name() {
    // @verify=ws-capability-list-adopted
    let base = fixture_server().await;
    let ok_url = format!("{base}/ok.html");
    let app = app(DEFAULT_MAX_RESPONSE_BYTES);

    // The fields this service cannot honour answer 422 naming themselves.
    let refused: &[(&str, &str, Value)] = &[
        (
            "auth_config",
            "/api/scrape/url",
            json!({"url": ok_url, "auth_config": {"credential_id": "x"}}),
        ),
        (
            "download_images",
            "/api/scrape/url",
            json!({"url": ok_url, "download_images": true}),
        ),
        (
            "viewport_width",
            "/api/scrape/url",
            json!({"url": ok_url, "viewport_width": 800}),
        ),
        (
            "viewport_height",
            "/api/scrape/url",
            json!({"url": ok_url, "viewport_height": 600}),
        ),
        (
            "follow_links",
            "/api/scrape/bulk",
            json!({"urls": [ok_url], "follow_links": true}),
        ),
        (
            "max_depth",
            "/api/scrape/bulk",
            json!({"urls": [ok_url], "max_depth": 2}),
        ),
        (
            "allowed_domains",
            "/api/scrape/bulk",
            json!({"urls": [ok_url], "allowed_domains": ["example.com"]}),
        ),
    ];

    for (field, path, body) in refused {
        let (status, served) = post(&app, path, &body.to_string()).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{field}: {served}"
        );
        let message = served["error"]["message"].as_str().expect("message");
        assert!(
            message.starts_with(&format!("{field}:")),
            "{field} must be named first, got {message}"
        );
    }

    // The fields this service does honour answer normally.
    let (status, served) = post(
        &app,
        "/api/scrape/url",
        &json!({"url": ok_url, "no_cache": true, "delay": 0.0}).to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{served}");
    assert_eq!(served["status"], "completed");

    let (status, served) = post(
        &app,
        "/api/scrape/bulk",
        &json!({"urls": [ok_url, ok_url], "delay": 0.05}).to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{served}");
    assert_eq!(served["completed"], 2);
}

#[tokio::test]
async fn a_schema_that_cannot_be_honoured_says_so() {
    // @verify=ws-schema-errors-typed
    let base = fixture_server().await;
    let app = app(DEFAULT_MAX_RESPONSE_BYTES);

    // An invalid base selector is refused before any page is fetched.
    let (status, served) = post(
        &app,
        "/api/scrape/url",
        &json!({
            "url": format!("{base}/ok.html"),
            "extraction_schema": {"baseSelector": "[[[", "fields": [{"name": "x"}]}
        })
        .to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{served}");
    assert_eq!(served["error"]["code"], "schema_error");

    // An invalid field selector names the field and the selector.
    let (status, served) = post(
        &app,
        "/api/scrape/url",
        &json!({
            "url": format!("{base}/ok.html"),
            "extraction_schema": {"baseSelector": ".card", "fields": [{"name": "name", "selector": "[["}]}
        })
        .to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{served}");
    assert_eq!(served["error"]["code"], "schema_error");
    assert!(
        served["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("name")),
        "{served}"
    );

    // A selector that matches no element is an error, not an empty array.
    let (status, served) = post(
        &app,
        "/api/scrape/url",
        &json!({
            "url": format!("{base}/nocards.html"),
            "extraction_schema": {"baseSelector": ".card", "fields": [{"name": "name", "selector": ".name"}]}
        })
        .to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{served}");
    assert_eq!(served["error"]["code"], "schema_error");
    assert!(
        served["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("matched no elements")),
        "{served}"
    );

    // A schema that can be honoured returns its records.
    let (status, served) = post(
        &app,
        "/api/scrape/url",
        &json!({
            "url": format!("{base}/ok.html"),
            "extraction_schema": {"baseSelector": ".card", "fields": [
                {"name": "name", "selector": ".name"},
                {"name": "price", "selector": ".price"}
            ]}
        })
        .to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{served}");
    let records = served["extracted_data"].as_array().expect("records");
    assert_eq!(records.len(), 2, "{served}");
    assert_eq!(records[0]["name"], "Alpha");
}

#[tokio::test]
async fn an_oversized_body_is_refused_not_buffered() {
    // @verify=ws-response-size-bounded
    let base = fixture_server().await;

    let refused = app(SMALL_CAP);
    let (status, served) = post(
        &refused,
        "/api/scrape/url",
        &json!({"url": format!("{base}/huge.html")}).to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{served}");
    assert_eq!(served["error"]["code"], "payload_too_large");

    // The same page under a cap that admits it is served normally.
    let accepted = app(SMALL_CAP * 4);
    let (status, served) = post(
        &accepted,
        "/api/scrape/url",
        &json!({"url": format!("{base}/huge.html")}).to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{served}");
    assert_eq!(served["status"], "completed");

    // The cap is stated in the contract, with its default.
    let readme =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/contract/README.md"))
            .expect("contract README");
    assert!(
        readme.contains("MAX_RESPONSE_BYTES") && readme.contains("8 MiB"),
        "the contract must state the response-size cap"
    );
    assert_eq!(DEFAULT_MAX_RESPONSE_BYTES, 8 * 1024 * 1024);
}
