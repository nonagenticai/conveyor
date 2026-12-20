//! The registered YouTube adapter, proven against the five `@verify` scenarios in conveyor#1760.
//!
//! No test reaches the network. The adapter's API base points at a local axum stub that answers
//! the recordings made from the live API (`tests/fixtures/youtube/`); the same recording is used by
//! the module's parser unit test, so the wire shape and the normalisation cannot drift apart.

#[path = "common/mod.rs"]
mod common;

use std::collections::HashMap;

use axum::body::Body;
use axum::extract::Query;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use conveyor_research::media::{self, Config};

const SEARCH_FIXTURE: &str = include_str!("fixtures/youtube/search.json");
const VIDEOS_FIXTURE: &str = include_str!("fixtures/youtube/videos.json");
const TENANT: &str = "00000000-0000-7000-8000-000000000001";
const OTHER_TENANT: &str = "00000000-0000-7000-8000-000000000002";

/// The bearer the token endpoint mints and the adapter must send.
const ACCESS_TOKEN: &str = "test-access-token";
/// The query every success scenario sends, and the limit it asks for.
const EXPECTED_QUERY: &str = "rust programming language";
const EXPECTED_MAX_RESULTS: &str = "5";

/// D2: what the adapter's `search.list` request must carry. The stub refuses anything else, so a
/// dropped bearer or a wrong `q`/`maxResults`/`type` fails the test instead of passing against a
/// stub that ignores its input.
fn search_request_is_expected(headers: &HeaderMap, params: &HashMap<String, String>) -> bool {
    let bearer = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    bearer == Some("Bearer test-access-token")
        && params.get("part").map(String::as_str) == Some("snippet")
        && params.get("type").map(String::as_str) == Some("video")
        && params.get("q").map(String::as_str) == Some(EXPECTED_QUERY)
        && params.get("maxResults").map(String::as_str) == Some(EXPECTED_MAX_RESULTS)
}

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

// ── @verify=media-youtube-malformed-200 ──────────────────────────────────────────────────────
#[tokio::test]
async fn a_malformed_two_hundred_lands_in_sources_failed() {
    let db = migrated().await;
    let base = format!("{}/malformed", upstream());
    let config = configured(&base, &format!("{}/token", upstream()));
    let app = app(config, Some(db.pool.clone()));

    let response = app
        .oneshot(search_request("rust programming language"))
        .await
        .expect("the app answers");

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    assert_eq!(body["sources_queried"], json!(["youtube"]));
    assert_eq!(
        body["sources_failed"],
        json!(["youtube"]),
        "a 200 with an unexpected body is a source failure, never an empty success"
    );
    assert_eq!(body["results"], json!([]));
    assert_eq!(body["total"], json!(0));
}

// ── @verify=media-youtube-request-params ─────────────────────────────────────────────────────
#[tokio::test]
async fn the_stub_rejects_a_request_that_drops_the_bearer_or_parameters() {
    let base = upstream();
    let client = reqwest::Client::new();
    let good = format!(
        "{base}/youtube/v3/search?part=snippet&type=video&maxResults={EXPECTED_MAX_RESULTS}&q=rust%20programming%20language"
    );

    let accepted = client
        .get(good.as_str())
        .bearer_auth(ACCESS_TOKEN)
        .send()
        .await
        .expect("the stub answers");
    assert_eq!(
        accepted.status(),
        StatusCode::OK,
        "the guard accepts the request the adapter must send"
    );

    let no_bearer = client
        .get(good.as_str())
        .send()
        .await
        .expect("the stub answers");
    assert_eq!(
        no_bearer.status(),
        StatusCode::BAD_REQUEST,
        "a request without the bearer is rejected"
    );

    let wrong_query = format!(
        "{base}/youtube/v3/search?part=snippet&type=video&maxResults={EXPECTED_MAX_RESULTS}&q=something%20else"
    );
    let wrong = client
        .get(wrong_query.as_str())
        .bearer_auth(ACCESS_TOKEN)
        .send()
        .await
        .expect("the stub answers");
    assert_eq!(
        wrong.status(),
        StatusCode::BAD_REQUEST,
        "a request with the wrong q is rejected"
    );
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
                .route(
                    "/malformed/youtube/v3/search",
                    axum::routing::get(search_malformed),
                )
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
        "access_token": ACCESS_TOKEN,
        "expires_in": 3600,
        "token_type": "Bearer"
    }))
}

/// The guarded search answer: a request that drops the bearer or mis-sends a parameter is a
/// `400`, so the adapter's success scenarios only pass when it sends exactly what it must.
async fn search_ok(
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Result<axum::Json<Value>, (StatusCode, axum::Json<Value>)> {
    if !search_request_is_expected(&headers, &params) {
        return Err((
            StatusCode::BAD_REQUEST,
            axum::Json(json!({
                "error": {
                    "code": 400,
                    "message": "the adapter's search request dropped the bearer or a parameter",
                    "received": params,
                }
            })),
        ));
    }
    Ok(axum::Json(
        serde_json::from_str(SEARCH_FIXTURE).expect("the search fixture is JSON"),
    ))
}

/// A `200` whose body is not a `searchListResponse`: the adapter must fail, not return `[]`.
async fn search_malformed() -> axum::Json<Value> {
    axum::Json(json!({"error": {"code": 200, "message": "unexpected answer"}}))
}

async fn videos_ok(headers: HeaderMap) -> Result<axum::Json<Value>, StatusCode> {
    let bearer = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    if bearer != Some("Bearer test-access-token") {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(axum::Json(
        serde_json::from_str(VIDEOS_FIXTURE).expect("the videos fixture is JSON"),
    ))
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
