//! #1674 — the body-carrying twins of the media service's by-id reads.
//!
//! `HandlerRef::External` has no path templating and a GET carries no body
//! (`crates/actions/src/integrations/external.rs:17-20`), so the conveyor's action engine can only
//! reach a path-parameter route as a POST with the id in the document — the `coding_jobs.get`
//! shape. These tests hold each twin to its GET: same status, same body, same tenant scoping, and
//! the path routes untouched for outside callers.
//!
//! The score report is the one operation whose body is **not** compared byte-for-byte: both its
//! routes recompute and persist every score from `Utc::now()` (`routes/scoring.rs`,
//! `scoring::freshness`), so two calls a day apart can legitimately differ. That test compares the
//! document's identity and membership instead, which is what "the same report" means there.

#[path = "common/mod.rs"]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

use conveyor_research::media;

const SEED: &str = include_str!("../contract/media/seed.sql");
const TENANT: &str = "00000000-0000-7000-8000-000000000001";
const OTHER_TENANT: &str = "00000000-0000-7000-8000-000000000002";

/// Ids the capture's pre-state seeds.
const ITEM: &str = "10000000-0000-7000-8000-000000000001";
const UNKNOWN: &str = "10000000-0000-7000-8000-0000000000ff";

fn app(pool: sqlx::PgPool) -> axum::Router {
    let config = common::media_config();
    media::build_app(media::AppState::with_pool(config, pool))
}

async fn seeded() -> common::TestDb {
    let db = common::fresh().await;
    media::db::migrate(&db.pool)
        .await
        .expect("apply the embedded migrations");
    sqlx::raw_sql(SEED)
        .execute(&db.pool)
        .await
        .expect("load the capture's pre-state");
    db
}

/// One request, with the tenant header and the on-behalf vouch the suite's stub accepts.
async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-tenant-id", TENANT)
        .header("authorization", common::vouch_auth());
    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    let request = builder
        .body(match body {
            Some(document) => Body::from(document.to_string()),
            None => Body::empty(),
        })
        .expect("build the request");
    let response = app.clone().oneshot(request).await.expect("the app answers");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("read the body")
        .to_bytes();
    let document = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("a JSON body")
    };
    (status, document)
}

/// The envelope with its per-request members removed: `request_id` is a fresh uuid and `timestamp`
/// is the second the request was served, so neither is part of what a twin must reproduce.
fn without_request_id(body: &Value) -> Value {
    let mut copy = body.clone();
    if let Some(error) = copy.get_mut("error").and_then(Value::as_object_mut) {
        error.remove("request_id");
        error.remove("timestamp");
    }
    copy
}

/// A GET and its twin answer the same status and the same document, against the SAME database:
/// a fixture created in one app and compared in another would be a 404, not a twin.
async fn assert_twin_equal(app: &axum::Router, get_uri: &str, post_uri: &str, body: Value) {
    let (get_status, get_body) = call(app, "GET", get_uri, None).await;
    let (post_status, post_body) = call(app, "POST", post_uri, Some(body)).await;

    assert_eq!(get_status, StatusCode::OK, "{get_uri}: {get_body}");
    assert_eq!(
        post_status, get_status,
        "{post_uri} vs {get_uri}: {post_body}"
    );
    assert_eq!(post_body, get_body, "{post_uri} drifted from {get_uri}");
}

/// @verify=t14-media-byid-item
#[tokio::test]
async fn the_item_twin_answers_identically() {
    let db = seeded().await;
    let app = app(db.pool.clone());
    assert_twin_equal(
        &app,
        &format!("/api/items/{ITEM}"),
        "/api/items/lookup",
        serde_json::json!({"item_id": ITEM}),
    )
    .await;
}

/// @verify=t14-media-byid-related-and-transcript
#[tokio::test]
async fn the_related_twin_answers_identically() {
    let db = seeded().await;
    let app = app(db.pool.clone());
    assert_twin_equal(
        &app,
        &format!("/api/items/{ITEM}/related"),
        "/api/items/related",
        serde_json::json!({"item_id": ITEM}),
    )
    .await;
}

/// @verify=t14-media-byid-related-and-transcript
#[tokio::test]
async fn the_transcript_twin_answers_identically() {
    let db = seeded().await;
    let app = app(db.pool.clone());
    assert_twin_equal(
        &app,
        &format!("/api/items/{ITEM}/transcript"),
        "/api/items/transcript",
        serde_json::json!({"item_id": ITEM}),
    )
    .await;
}

/// @verify=t14-media-byid-collection
#[tokio::test]
async fn the_collection_twin_answers_identically() {
    let db = seeded().await;
    let app = app(db.pool.clone());

    // Create the collection rather than depend on the capture's pre-state carrying one: the id is
    // then the service's own answer, which is what the twin must be compared against.
    let (status, created) = call(
        &app,
        "POST",
        "/api/collections",
        Some(serde_json::json!({"name": "twin", "description": "by-id twin fixture"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let collection_id = created
        .get("id")
        .and_then(Value::as_str)
        .expect("the created collection names its id")
        .to_owned();

    assert_twin_equal(
        &app,
        &format!("/api/collections/{collection_id}"),
        "/api/collections/lookup",
        serde_json::json!({"collection_id": collection_id}),
    )
    .await;
}

/// @verify=t14-media-byid-report
#[tokio::test]
async fn the_report_twin_names_the_same_session_and_items() {
    let db = seeded().await;
    let app = app(db.pool.clone());

    // The seeded search session, taken from the capture's own pre-state.
    let session_id: String = sqlx::query_scalar("SELECT id::text FROM search_sessions LIMIT 1")
        .fetch_one(&db.pool)
        .await
        .expect("the capture seeds a search session");

    let (get_status, get_body) = call(
        &app,
        "GET",
        &format!("/api/score/report/{session_id}"),
        None,
    )
    .await;
    let (post_status, post_body) = call(
        &app,
        "POST",
        "/api/score/report",
        Some(serde_json::json!({"session_id": session_id})),
    )
    .await;

    assert_eq!(get_status, StatusCode::OK, "{get_body}");
    assert_eq!(post_status, get_status, "{post_body}");
    assert_eq!(post_body["session_id"], get_body["session_id"]);
    assert_eq!(post_body["total_items"], get_body["total_items"]);
    let ids = |body: &Value| -> Vec<String> {
        body["scores"]
            .as_array()
            .expect("scores is an array")
            .iter()
            .map(|score| score["item_id"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    assert_eq!(ids(&post_body), ids(&get_body));
}

/// @verify=t14-media-byid-unknown-id
#[tokio::test]
async fn an_unknown_id_is_the_same_refusal_on_both_shapes() {
    let db = seeded().await;
    let app = app(db.pool.clone());

    for (get_uri, post_uri) in [
        (
            format!("/api/items/{UNKNOWN}"),
            "/api/items/lookup".to_owned(),
        ),
        (
            format!("/api/items/{UNKNOWN}/related"),
            "/api/items/related".to_owned(),
        ),
        (
            format!("/api/items/{UNKNOWN}/transcript"),
            "/api/items/transcript".to_owned(),
        ),
    ] {
        let (get_status, get_body) = call(&app, "GET", &get_uri, None).await;
        let (post_status, post_body) = call(
            &app,
            "POST",
            &post_uri,
            Some(serde_json::json!({"item_id": UNKNOWN})),
        )
        .await;
        assert_eq!(get_status, StatusCode::NOT_FOUND, "{get_uri}: {get_body}");
        assert_eq!(post_status, get_status, "{post_uri}: {post_body}");
        assert_eq!(
            without_request_id(&post_body),
            without_request_id(&get_body),
            "{post_uri} refusal differs from {get_uri}"
        );
    }

    let (post_status, post_body) = call(
        &app,
        "POST",
        "/api/collections/lookup",
        Some(serde_json::json!({"collection_id": UNKNOWN})),
    )
    .await;
    assert_eq!(post_status, StatusCode::NOT_FOUND, "{post_body}");

    let (post_status, post_body) = call(
        &app,
        "POST",
        "/api/score/report",
        Some(serde_json::json!({"session_id": UNKNOWN})),
    )
    .await;
    assert_eq!(post_status, StatusCode::NOT_FOUND, "{post_body}");
}

#[tokio::test]
async fn the_twins_are_scoped_to_the_caller_tenant() {
    let db = seeded().await;
    let app = app(db.pool.clone());

    let request = Request::builder()
        .method("POST")
        .uri("/api/items/lookup")
        .header("x-tenant-id", OTHER_TENANT)
        .header("authorization", common::vouch_auth())
        .header("content-type", "application/json")
        .body(Body::from(serde_json::json!({"item_id": ITEM}).to_string()))
        .expect("build");
    let response = app.oneshot(request).await.expect("the app answers");
    assert_eq!(
        response.status(),
        StatusCode::NOT_FOUND,
        "another tenant's id must not resolve through the twin either"
    );
}

/// @verify=t14-media-byid-get-preserved
#[tokio::test]
async fn the_path_routes_are_unchanged() {
    let db = seeded().await;
    let app = app(db.pool.clone());

    // Every reference GET still answers after the twins were added: the twins are additive.
    for uri in [
        format!("/api/items/{ITEM}"),
        format!("/api/items/{ITEM}/related"),
        format!("/api/items/{ITEM}/transcript"),
        "/api/collections".to_owned(),
    ] {
        let (status, body) = call(&app, "GET", &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
}

/// @verify=t14-media-contract-relocked
#[test]
fn the_declared_extensions_are_served_and_the_lock_is_green() {
    media::contract::check(media::SERVED).expect("the lock check is green at this head");
    for (method, path) in media::contract::EXTENSIONS {
        let declared = format!("{method} {path}");
        let served = media::contract::route_set(media::SERVED);
        assert!(
            served.contains(&declared),
            "{declared} is declared as an extension but not in SERVED"
        );
    }
}
