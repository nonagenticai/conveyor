//! The registered YouTube adapter, proven against the five `@verify` scenarios in conveyor#1760.
//!
//! No test reaches the network. The adapter's API base points at a local axum stub that answers
//! the recordings made from the live API (`tests/fixtures/youtube/`); the same recording is used by
//! the module's parser unit test, so the wire shape and the normalisation cannot drift apart.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use conveyor_research::media::{self, Config};

const SEARCH_FIXTURE: &str = include_str!("fixtures/youtube/search.json");
const VIDEOS_FIXTURE: &str = include_str!("fixtures/youtube/videos.json");
const TENANT: &str = "00000000-0000-7000-8000-000000000001";
const OTHER_TENANT: &str = "00000000-0000-7000-8000-000000000002";

/// A config with the OAuth trio set and the API base pointed at the stub.
fn configured(base: &str, token_url: &str) -> Config {
    let mut config = common::media_config();
    config.youtube_api_key = None;
    config.youtube_oauth_client_id = Some("test-client".to_string());
    config.youtube_oauth_client_secret = Some("test-secret".to_string());
    config.youtube_oauth_refresh_token = Some("test-refresh".to_string());
    config.youtube_api_base = base.to_string();
    config.youtube_oauth_token_url = token_url.to_string();
    config
}

fn configured_against_the_stub() -> Config {
    let base = upstream().to_string();
    configured(&base, &format!("{base}/token"))
}

fn app(config: Config, pool: Option<sqlx::PgPool>) -> axum::Router {
    match pool {
        Some(pool) => media::build_app(media::AppState::with_pool(config, pool)),
        None => media::build_app(media::AppState::new(config)),
    }
}

async fn body_json(response: axum::response::Response) -> Value {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("read the body")
        .to_bytes();
    serde_json::from_slice(&bytes).expect("the answer is JSON")
}

fn search_request(query: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/api/search")
        .header("x-tenant-id", TENANT)
        .header("authorization", common::vouch_auth())
        .header("content-type", "application/json")
        .body(Body::from(json!({"query": query, "limit": 5}).to_string()))
        .expect("build the search request")
}

fn item_request(id: &str, tenant: &str) -> Request<Body> {
    Request::builder()
        .uri(format!("/api/items/{id}"))
        .header("x-tenant-id", tenant)
        .header("authorization", common::vouch_auth())
        .body(Body::empty())
        .expect("build the item request")
}

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    media::db::migrate(&db.pool)
        .await
        .expect("apply the embedded migrations");
    db
}

// ── @verify=media-adapter-unconfigured ─────────────────────────────────────────────────────────
#[tokio::test]
async fn without_a_credential_the_adapter_is_not_listed() {
    let app = app(common::media_config(), None);

    let sources = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/search/sources")
                .body(Body::empty())
                .expect("build"),
        )
        .await
        .expect("the app answers");
    assert_eq!(sources.status(), StatusCode::OK);
    assert_eq!(body_json(sources).await, json!([]));

    let health = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .expect("build"),
        )
        .await
        .expect("the app answers");
    assert_eq!(health.status(), StatusCode::OK);
    assert_eq!(body_json(health).await["status"], json!("healthy"));
}

// ── @verify=media-adapter-listed ──────────────────────────────────────────────────────────────
#[tokio::test]
async fn configured_adapter_is_listed_with_health() {
    let app = app(configured_against_the_stub(), None);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/search/sources")
                .body(Body::empty())
                .expect("build"),
        )
        .await
        .expect("the app answers");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        body_json(response).await,
        json!([{"name": "youtube", "enabled": true, "healthy": true}])
    );
}

// ── @verify=media-adapter-search ──────────────────────────────────────────────────────────────
#[tokio::test]
async fn search_returns_normalised_youtube_items() {
    let db = migrated().await;
    let app = app(configured_against_the_stub(), Some(db.pool.clone()));
    let response = app
        .oneshot(search_request("rust programming language"))
        .await
        .expect("the app answers");

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    assert_eq!(body["sources_queried"], json!(["youtube"]));
    assert_eq!(body["sources_failed"], json!([]));
    assert_eq!(body["sources_unknown"], json!([]));

    let results = body["results"].as_array().expect("results is an array");
    assert_eq!(results.len(), 5);
    let first = &results[0];
    assert!(
        first["id"].as_str().is_some_and(|id| !id.is_empty()),
        "the item carries a stable id"
    );
    assert_eq!(
        first["title"],
        json!("Stanford Seminar - The Rust Programming Language")
    );
    assert_eq!(
        first["url"],
        json!("https://www.youtube.com/watch?v=O5vzLKg7y-k")
    );
    assert_eq!(first["source"], json!("youtube"));
    assert_eq!(first["media_type"], json!("video"));
    assert_eq!(first["author_name"], json!("Stanford Online"));
    assert!(
        first["thumbnail_url"]
            .as_str()
            .is_some_and(|url| url.starts_with("https://i.ytimg.com/vi/O5vzLKg7y-k/"))
    );
    assert_eq!(first["external_ids"]["youtube"], json!("O5vzLKg7y-k"));
}

// ── @verify=media-adapter-items ────────────────────────────────────────────────────────────────
#[tokio::test]
async fn a_returned_item_is_readable_by_id() {
    let db = migrated().await;
    let app = app(configured_against_the_stub(), Some(db.pool.clone()));

    let search = app
        .clone()
        .oneshot(search_request("rust programming language"))
        .await
        .expect("the app answers");
    let id = body_json(search).await["results"][0]["id"]
        .as_str()
        .expect("the search returned an id")
        .to_string();

    // The unique `(tenant_id, url)` row makes a re-search an update, not a second row: the id a
    // caller saved in a `found` row keeps resolving after the next search.
    let again = app
        .clone()
        .oneshot(search_request("rust programming language"))
        .await
        .expect("the app answers");
    let again_id = body_json(again).await["results"][0]["id"]
        .as_str()
        .expect("the second search returned an id")
        .to_string();
    assert_eq!(again_id, id, "the same url keeps the same row id");

    let owned = app
        .clone()
        .oneshot(item_request(&id, TENANT))
        .await
        .expect("the app answers");
    assert_eq!(owned.status(), StatusCode::OK);
    let item = body_json(owned).await;
    assert_eq!(
        item["title"],
        json!("Stanford Seminar - The Rust Programming Language")
    );
    assert_eq!(item["external_ids"]["youtube"], json!("O5vzLKg7y-k"));

    let foreign = app
        .oneshot(item_request(&id, OTHER_TENANT))
        .await
        .expect("the app answers");
    assert_eq!(foreign.status(), StatusCode::NOT_FOUND);
}

// ── @verify=media-adapter-failure ─────────────────────────────────────────────────────────────
#[tokio::test]
async fn an_upstream_error_lands_in_sources_failed() {
    let db = migrated().await;
    let base = format!("{}/fail", upstream());
    let config = configured(&base, &format!("{}/token", upstream()));
    let app = app(config, Some(db.pool.clone()));

    let response = app
        .oneshot(search_request("rust programming language"))
        .await
        .expect("the app answers");

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    assert_eq!(body["sources_queried"], json!(["youtube"]));
    assert_eq!(body["sources_failed"], json!(["youtube"]));
    assert_eq!(body["results"], json!([]));
    assert_eq!(body["total"], json!(0));
}

// ── the local upstream ────────────────────────────────────────────────────────────────────────
//
// `upstream()` is `http://127.0.0.1:<port>`; the failure base appends `/fail`. The token endpoint
// is always the successful one, so the failure test isolates the API call.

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
                .route("/token", axum::routing::post(token))
                .route("/youtube/v3/search", axum::routing::get(search_ok))
                .route("/youtube/v3/videos", axum::routing::get(videos_ok))
                .route("/fail/youtube/v3/search", axum::routing::get(search_fail))
                .route("/fail/youtube/v3/videos", axum::routing::get(videos_fail));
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

async fn token() -> axum::Json<Value> {
    axum::Json(json!({
        "access_token": "test-access-token",
        "expires_in": 3600,
        "token_type": "Bearer"
    }))
}

async fn search_ok() -> axum::Json<Value> {
    axum::Json(serde_json::from_str(SEARCH_FIXTURE).expect("the search fixture is JSON"))
}

async fn videos_ok() -> axum::Json<Value> {
    axum::Json(serde_json::from_str(VIDEOS_FIXTURE).expect("the videos fixture is JSON"))
}

async fn search_fail() -> (StatusCode, axum::Json<Value>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        axum::Json(json!({"error": {"code": 500, "message": "upstream failed"}})),
    )
}

async fn videos_fail() -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}
