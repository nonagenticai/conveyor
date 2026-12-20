// Acceptance tags: MEDIAIMG-1..4 (the PR contract binds each @verify id to this file).
//! The Openverse image adapter, proven against a local stub.
//!
//! No test reaches the network. The adapter's API base points at a local axum stub that answers a
//! recorded image-search body; the mapping (attribution into `tags`), the media-type filter (which
//! must not call upstream), the federated failure path and the health probe are each exercised
//! through the real adapter code.

#[path = "common/mod.rs"]
mod common;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::Query;
use axum::http::StatusCode;
use serde_json::{Value, json};

use conveyor_research::media::adapters::Adapter;
use conveyor_research::media::adapters::openverse::{NAME, Openverse};
use conveyor_research::media::{self, Config};

/// A query carrying a space and `&`: if the adapter did not form-encode it, the stub would see a
/// different parameter set and reject the request.
const EXPECTED_QUERY: &str = "rust & web";
const EXPECTED_PAGE_SIZE: &str = "5";

const FIXTURE: &str = r#"{
  "result_count": 2,
  "results": [
    {
      "id": "abc-123",
      "title": "Rust logo",
      "description": "The Rust programming language logo",
      "url": "https://upload.wikimedia.org/rust-logo.png",
      "thumbnail": "https://api.openverse.org/v1/images/abc-123/thumb/",
      "creator": "Mozilla",
      "creator_url": "https://www.mozilla.org",
      "foreign_landing_url": "https://commons.wikimedia.org/wiki/File:Rust_logo.png",
      "license": "by",
      "license_version": "4.0",
      "license_url": "https://creativecommons.org/licenses/by/4.0/",
      "width": 2000,
      "height": 2000
    },
    {
      "id": "def-456",
      "title": null,
      "description": null,
      "url": "https://example.org/crab.jpg",
      "thumbnail": null,
      "creator": "Ferris",
      "creator_url": null,
      "foreign_landing_url": null,
      "license": "cc0",
      "license_version": "1.0",
      "license_url": null,
      "width": 640,
      "height": 480
    }
  ]
}"#;

/// Counts requests that reach the stub, so the filter test can prove no upstream call was made.
static CALLS: AtomicUsize = AtomicUsize::new(0);

fn configured(base: &str) -> Config {
    let mut config = common::media_config();
    config.openverse_api_base = Some(base.to_string());
    config
}

fn adapter(base: &str) -> Openverse {
    Openverse::from_config(&configured(base), reqwest::Client::new())
        .expect("openverse is configured for the test")
}

// @verify=MEDIAIMG-1
#[tokio::test]
async fn search_maps_two_images_with_attribution_tags() {
    let adapter = adapter(upstream());
    let items = adapter
        .search(EXPECTED_QUERY, &[], 5)
        .await
        .expect("the search answers");

    assert_eq!(items.len(), 2);
    let first = &items[0];
    assert_eq!(first.title, "Rust logo");
    assert_eq!(
        first.description.as_deref(),
        Some("The Rust programming language logo")
    );
    assert_eq!(first.url, "https://upload.wikimedia.org/rust-logo.png");
    assert_eq!(first.media_type, "image");
    assert_eq!(first.source, NAME);
    assert_eq!(first.external_ids["openverse"], json!("abc-123"));
    assert_eq!(
        first.thumbnail_url.as_deref(),
        Some("https://api.openverse.org/v1/images/abc-123/thumb/")
    );
    assert_eq!(first.author_name.as_deref(), Some("Mozilla"));
    assert_eq!(
        first.author_channel_url.as_deref(),
        Some("https://www.mozilla.org")
    );
    assert_eq!(first.tags["openverse_id"], json!("abc-123"));
    assert_eq!(first.tags["license"], json!("by"));
    assert_eq!(first.tags["license_version"], json!("4.0"));
    assert_eq!(first.tags["creator"], json!("Mozilla"));
    assert_eq!(first.tags["width"], json!(2000));
    assert!(
        first.tags.get("results").is_none(),
        "the tags carry attribution keys, never the whole response object"
    );

    // A titleless hit falls back to its id and omits the null attribution keys.
    let second = &items[1];
    assert_eq!(second.title, "def-456");
    assert_eq!(second.url, "https://example.org/crab.jpg");
    assert_eq!(second.author_name.as_deref(), Some("Ferris"));
    assert!(second.tags.get("creator_url").is_none());
    assert!(second.tags.get("license_url").is_none());
    assert!(second.tags.get("foreign_landing_url").is_none());
}

// @verify=MEDIAIMG-2
#[tokio::test]
async fn a_video_filter_returns_empty_without_calling_upstream() {
    let adapter = adapter(&format!("{}/count", upstream()));
    let before = CALLS.load(Ordering::SeqCst);

    let items = adapter
        .search(EXPECTED_QUERY, &["video".to_string()], 5)
        .await
        .expect("a filter that names no image is not an error");

    assert!(items.is_empty());
    assert_eq!(
        CALLS.load(Ordering::SeqCst),
        before,
        "the media-type filter must return before calling upstream"
    );
}

// @verify=MEDIAIMG-4
#[tokio::test]
async fn an_upstream_error_lands_in_sources_failed() {
    let config = configured(&format!("{}/fail", upstream()));
    let registry = media::adapters::Registry::from_config(&config, reqwest::Client::new());

    let federated = registry.search(EXPECTED_QUERY, &[], 5, &[]).await;

    assert_eq!(federated.queried, vec![NAME.to_string()]);
    assert_eq!(federated.failed, vec![NAME.to_string()]);
    assert!(federated.items.is_empty());
    assert!(federated.unknown.is_empty());
}

// @verify=MEDIAIMG-3
#[tokio::test]
async fn health_is_true_on_two_hundred_and_false_on_failure() {
    let healthy = adapter(&format!("{}/health", upstream()));
    assert!(healthy.health().await);

    let unhealthy = adapter(&format!("{}/fail", upstream()));
    assert!(!unhealthy.health().await);
}

// ── the local upstream ────────────────────────────────────────────────────────────────────────

fn upstream() -> &'static str {
    static URL: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    URL.get_or_init(start_stub)
}

fn start_stub() -> String {
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("stub runtime");
        runtime.block_on(async move {
            let app = axum::Router::new()
                .route("/v1/images/", axum::routing::get(images_ok))
                .route("/health/v1/images/", axum::routing::get(health_ok))
                .route("/fail/v1/images/", axum::routing::get(images_fail))
                .route("/count/v1/images/", axum::routing::get(images_count));
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("stub bind");
            let address = listener.local_addr().expect("stub address");
            ready_tx
                .send(format!("http://{address}"))
                .expect("stub ready channel");
            axum::serve(listener, app).await.expect("stub serve");
        });
    });
    ready_rx.recv().expect("the stub starts")
}

/// Guarded answer: a request that mis-encodes the query or sends the wrong page size is a `400`, so
/// the mapping scenario only passes when the adapter sends exactly what it must.
async fn images_ok(
    Query(params): Query<HashMap<String, String>>,
) -> Result<axum::Json<Value>, StatusCode> {
    if params.get("q").map(String::as_str) != Some(EXPECTED_QUERY)
        || params.get("page_size").map(String::as_str) != Some(EXPECTED_PAGE_SIZE)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(axum::Json(
        serde_json::from_str(FIXTURE).expect("the fixture is JSON"),
    ))
}

async fn health_ok() -> axum::Json<Value> {
    axum::Json(json!({"results": []}))
}

async fn images_fail() -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

async fn images_count() -> StatusCode {
    CALLS.fetch_add(1, Ordering::SeqCst);
    StatusCode::INTERNAL_SERVER_ERROR
}
