// Acceptance tags: MEDIA-COMMONS-1..2, MEDIA-LICENCE-2 (the PR contract binds each @verify id
// to this file).
//! The Wikimedia Commons image adapter, proven against a local stub.
//!
//! No test reaches the network. The API base points at a local axum stub that answers a
//! recorded MediaWiki image-search body; the mapping (attribution and licence classification
//! into `tags`), the media-type filter, the federated failure path and the health probe are
//! each exercised through the real adapter code.

#[path = "common/mod.rs"]
mod common;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::Query;
use axum::http::StatusCode;
use serde_json::{Value, json};

use conveyor_research::media::adapters::Adapter;
use conveyor_research::media::adapters::commons::{Commons, NAME};
use conveyor_research::media::{self, Config};

const EXPECTED_QUERY: &str = "sourdough & rye";
const EXPECTED_LIMIT: &str = "5";

const FIXTURE: &str = r#"{
  "query": {
    "pages": [
      {
        "title": "File:Sourdough loaves.jpg",
        "imageinfo": [{
          "url": "https://upload.wikimedia.org/sourdough.jpg",
          "thumburl": "https://upload.wikimedia.org/thumb/sourdough.jpg",
          "descriptionurl": "https://commons.wikimedia.org/wiki/File:Sourdough_loaves.jpg",
          "mime": "image/jpeg",
          "width": 2400,
          "height": 1600,
          "extmetadata": {
            "LicenseShortName": { "value": "CC BY-SA 4.0" },
            "LicenseUrl": { "value": "https://creativecommons.org/licenses/by-sa/4.0" },
            "Artist": { "value": "<b>Noor</b>" }
          }
        }]
      },
      {
        "title": "File:Icon.svg",
        "imageinfo": [{
          "url": "https://upload.wikimedia.org/icon.svg",
          "mime": "image/svg+xml",
          "width": 1200
        }]
      }
    ]
  }
}"#;

static CALLS: AtomicUsize = AtomicUsize::new(0);

fn configured(base: &str) -> Config {
    let mut config = common::media_config();
    config.commons_api_base = Some(base.to_string());
    config
}

fn adapter(base: &str) -> Commons {
    Commons::from_config(&configured(base), reqwest::Client::new()).expect("commons is configured")
}

// @verify=MEDIA-COMMONS-1
#[tokio::test]
async fn search_maps_a_photo_with_attribution_and_licence_tags() {
    let adapter = adapter(&format!("{}/w/api.php", upstream()));
    let items = adapter
        .search(EXPECTED_QUERY, &[], 5)
        .await
        .expect("the search answers");

    assert_eq!(items.len(), 1, "the SVG icon is not a photograph");
    let first = &items[0];
    assert_eq!(first.title, "Sourdough loaves.jpg");
    assert_eq!(first.url, "https://upload.wikimedia.org/sourdough.jpg");
    assert_eq!(first.source, NAME);
    assert_eq!(first.media_type, "image");
    assert_eq!(first.author_name.as_deref(), Some("Noor"));
    assert_eq!(first.tags["license"], json!("CC BY-SA 4.0"));
    assert_eq!(first.tags["license_class"], json!("by-sa"));
    assert_eq!(first.tags["commercial_ok"], json!(true));
    assert_eq!(first.tags["derivative_ok"], json!(true));
    assert_eq!(
        first.tags["foreign_landing_url"],
        json!("https://commons.wikimedia.org/wiki/File:Sourdough_loaves.jpg")
    );
    assert_eq!(first.tags["width"], json!(2400));
    assert!(
        first.tags.get("pages").is_none(),
        "the tags carry attribution keys, never the whole response object"
    );
}

// @verify=MEDIA-COMMONS-2
#[tokio::test]
async fn a_video_filter_returns_empty_without_calling_upstream() {
    let adapter = adapter(&format!("{}/count/w/api.php", upstream()));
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

// @verify=MEDIA-LICENCE-2
#[tokio::test]
async fn one_provider_failure_does_not_break_the_other() {
    let base = upstream();
    let mut config = configured(&format!("{base}/w/api.php"));
    // Openverse points at a path the stub does not serve: it fails, Commons still answers.
    config.openverse_api_base = Some(format!("{base}/missing"));
    let registry = media::adapters::Registry::from_config(&config, reqwest::Client::new());
    let federated = registry.search(EXPECTED_QUERY, &[], 5, &[]).await;
    assert_eq!(
        federated.failed,
        vec!["openverse".to_string()],
        "the failed provider is named"
    );
    assert_eq!(federated.items.len(), 1, "Commons still answered");
    assert_eq!(federated.items[0].source, NAME);
    assert!(federated.queried.contains(&"commons".to_string()));
}

// @verify=MEDIA-COMMONS-1
#[tokio::test]
async fn an_upstream_error_lands_in_sources_failed() {
    let config = configured(&format!("{}/fail/w/api.php", upstream()));
    let registry = media::adapters::Registry::from_config(&config, reqwest::Client::new());
    let federated = registry.search(EXPECTED_QUERY, &[], 5, &[]).await;
    assert_eq!(federated.queried, vec![NAME.to_string()]);
    assert_eq!(federated.failed, vec![NAME.to_string()]);
    assert!(federated.items.is_empty());
}

#[tokio::test]
async fn health_is_true_on_two_hundred_and_false_on_failure() {
    assert!(
        adapter(&format!("{}/health/w/api.php", upstream()))
            .health()
            .await
    );
    assert!(
        !adapter(&format!("{}/fail/w/api.php", upstream()))
            .health()
            .await
    );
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
                .route("/w/api.php", axum::routing::get(images_ok))
                .route("/health/w/api.php", axum::routing::get(health_ok))
                .route("/fail/w/api.php", axum::routing::get(images_fail))
                .route("/count/w/api.php", axum::routing::get(images_count));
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

/// Guarded answer: a request that mis-encodes the query, limit or generator is a `400`, so the
/// mapping scenario only passes when the adapter sends exactly what it must.
async fn images_ok(
    Query(params): Query<HashMap<String, String>>,
) -> Result<axum::Json<Value>, StatusCode> {
    if params.get("gsrsearch").map(String::as_str) != Some(EXPECTED_QUERY)
        || params.get("gsrlimit").map(String::as_str) != Some(EXPECTED_LIMIT)
        || params.get("generator").map(String::as_str) != Some("search")
        || params.get("gsrnamespace").map(String::as_str) != Some("6")
        || params.get("formatversion").map(String::as_str) != Some("2")
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    CALLS.fetch_add(1, Ordering::SeqCst);
    Ok(axum::Json(
        serde_json::from_str(FIXTURE).expect("the fixture is JSON"),
    ))
}

async fn health_ok() -> axum::Json<Value> {
    CALLS.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({"query": {"pages": []}}))
}

async fn images_fail() -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

async fn images_count() -> axum::Json<Value> {
    CALLS.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({"query": {"pages": []}}))
}
