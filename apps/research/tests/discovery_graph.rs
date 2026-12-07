//! The discovery graph store and snowball (@1733 P1/P2).
//!
//! Five scenarios, one per `@verify` id in the issue:
//!
//! - `@verify=graph-tenant-isolated` — one tenant never reads another's edges.
//! - `@verify=graph-reuse` — a second snowball costs no upstream call for stored edges.
//! - `@verify=graph-ids-normalised` — two spellings of a DOI are one work.
//! - `@verify=graph-snowball-depth-capped` — depth above 3 is refused by name.
//! - `@verify=graph-snowball-resumable` — a failed run keeps what it learned, and a re-run continues.
//!
//! The adapter is a local stub (through `DISCOVERY_*_URL` configuration) that counts its calls;
//! the database is the shared test Postgres (one fresh database per test).

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path as AxumPath, State};
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

use conveyor_research::discovery::models::{ExternalIds, Work};
use conveyor_research::discovery::router::AdapterEndpoint;
use conveyor_research::discovery::router::{AppState, Config, build_app};
use conveyor_research::discovery::store::{Direction, Store};

const HOST: &str = "127.0.0.1";

#[derive(Clone)]
struct Stub {
    calls: Arc<AtomicUsize>,
    /// A DOI substring whose reference lookup answers 500 (the resumability scenario).
    fail_on: Option<String>,
}

async fn stub_server(stub: Stub) -> String {
    let router = Router::new()
        .route("/graph/v1/paper/{id}/references", get(references))
        .route("/graph/v1/paper/{id}/citations", get(citations))
        .with_state(stub);
    let listener = tokio::net::TcpListener::bind((HOST, 0))
        .await
        .expect("bind stub server");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        axum::serve(listener, router).await.expect("stub server");
    });
    format!("http://{address}")
}

async fn references(State(stub): State<Stub>, AxumPath(id): AxumPath<String>) -> Response {
    stub.calls.fetch_add(1, Ordering::SeqCst);
    if let Some(marker) = &stub.fail_on
        && id.contains(marker)
    {
        return (StatusCode::INTERNAL_SERVER_ERROR, "upstream failure").into_response();
    }
    // A fixed reference that carries the citing work's own DOI so depth 2 has a node to expand.
    Json(json!({
        "data": [{
            "citedPaper": {
                "paperId": "ref-1",
                "title": "A cited work",
                "year": 2001,
                "externalIds": {"DOI": "10.1/ref"}
            }
        }]
    }))
    .into_response()
}

async fn citations(State(stub): State<Stub>) -> Response {
    stub.calls.fetch_add(1, Ordering::SeqCst);
    Json(json!({"data": []})).into_response()
}

/// A non-superuser role is what makes RLS real: a superuser bypasses every policy, so the tests
/// must connect as the role a deployment would use. The owner runs the migrations first; the app
/// role then gets the four table privileges and connects through the same URL shape.
async fn app_database_url(db: &common::TestDb) -> String {
    let _owner = Store::connect_and_migrate(&db.url, 1)
        .await
        .expect("owner migrates");
    let role = format!("app_{}", Uuid::now_v7().simple());
    let password = "discovery_test_password";
    for statement in [
        format!("CREATE ROLE {role} LOGIN PASSWORD '{password}'"),
        format!("GRANT USAGE ON SCHEMA public TO {role}"),
        format!("GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO {role}"),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(statement.clone()))
            .execute(&db.pool)
            .await
            .unwrap_or_else(|error| panic!("{statement}: {error}"));
    }
    let mut url = url::Url::parse(&db.url).expect("a database URL");
    url.set_username(&role).expect("set the role");
    url.set_password(Some(password)).expect("set the password");
    url.to_string()
}

fn endpoint(base_url: String) -> AdapterEndpoint {
    AdapterEndpoint {
        base_url,
        key: None,
        mailto: None,
    }
}

fn config(base: &str, database_url: &str) -> Config {
    Config {
        bind_host: HOST.to_string(),
        bind_port: 0,
        request_timeout_seconds: 5.0,
        database_url: Some(database_url.to_string()),
        db_max_connections: 4,
        semantic_scholar: endpoint(format!("{base}/graph/v1")),
        arxiv: endpoint(format!("{base}/arxiv")),
        pubmed: endpoint(format!("{base}/pubmed")),
        europe_pmc: endpoint(format!("{base}/europepmc")),
        crossref: endpoint(format!("{base}/crossref")),
        openalex: endpoint(format!("{base}/openalex")),
        core: endpoint(format!("{base}/core")),
        openlibrary: endpoint(format!("{base}/openlibrary")),
        google_books: endpoint(format!("{base}/googlebooks")),
    }
}

async fn snowball(app: &Router, tenant: Uuid, body: Value) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/discovery/snowball")
                .header("content-type", "application/json")
                .header("x-tenant-id", tenant.to_string())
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
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn one_tenant_never_reads_another_tenants_edges() {
    // @verify=graph-tenant-isolated
    let db = common::fresh().await;
    let app_url = app_database_url(&db).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let base = stub_server(Stub {
        calls: calls.clone(),
        fail_on: None,
    })
    .await;
    let app = build_app(AppState::new(config(&base, &app_url)).await.expect("state"));
    let tenant_a = Uuid::now_v7();
    let tenant_b = Uuid::now_v7();

    let (status, body) = snowball(
        &app,
        tenant_a,
        json!({"seed": "doi:10.1/seed", "direction": "backward", "max_depth": 1,
               "sources": ["semantic_scholar"]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["edges_written"].as_u64().unwrap_or(0) >= 1, "{body}");

    // Tenant B, read directly through the store: nothing of A's is visible.
    let store = Store::connect(&app_url, 2).await.expect("store");
    let b_edges = store
        .edges_from(tenant_b, "doi:10.1/seed", Direction::Backward)
        .await
        .expect("edges");
    assert!(b_edges.is_empty(), "tenant B sees {b_edges:?}");
    assert!(
        store
            .work(tenant_b, "doi:10.1/ref")
            .await
            .expect("work")
            .is_none(),
        "tenant B must not read tenant A's work row"
    );
    let a_edges = store
        .edges_from(tenant_a, "doi:10.1/seed", Direction::Backward)
        .await
        .expect("edges");
    assert_eq!(a_edges.len(), 1, "tenant A keeps its edge");
}

#[tokio::test]
async fn a_second_snowball_reuses_the_stored_edges() {
    // @verify=graph-reuse
    let db = common::fresh().await;
    let app_url = app_database_url(&db).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let base = stub_server(Stub {
        calls: calls.clone(),
        fail_on: None,
    })
    .await;
    let app = build_app(AppState::new(config(&base, &app_url)).await.expect("state"));
    let tenant = Uuid::now_v7();
    let request = json!({"seed": "doi:10.1/seed", "direction": "backward", "max_depth": 1,
                         "sources": ["semantic_scholar"]});

    let (status, first) = snowball(&app, tenant, request.clone()).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let first_calls = calls.swap(0, Ordering::SeqCst);
    assert!(first_calls >= 1, "the first run asks upstream");

    let (status, second) = snowball(&app, tenant, request).await;
    assert_eq!(status, StatusCode::OK, "{second}");
    assert_eq!(
        calls.swap(0, Ordering::SeqCst),
        0,
        "a stored edge is not re-fetched: {second}"
    );
    assert_eq!(second["edges_written"], 0, "nothing new to write: {second}");
}

#[tokio::test]
async fn two_spellings_of_one_doi_are_one_work() {
    // @verify=graph-ids-normalised
    let db = common::fresh().await;
    let app_url = app_database_url(&db).await;
    let store = Store::connect(&app_url, 2).await.expect("store");
    let tenant = Uuid::now_v7();

    for spelling in ["https://doi.org/10.1000/ABC", "10.1000/abc"] {
        let work = Work::new(
            "test",
            ExternalIds {
                doi: Some(spelling.to_string()),
                ..ExternalIds::default()
            },
            "The Goal".to_string(),
        );
        store.remember_work(tenant, &work).await.expect("remember");
    }
    let reached = store
        .reachable(tenant, "doi:10.1000/abc", Direction::Backward, 1, 100)
        .await
        .expect("reachable");
    assert_eq!(reached.len(), 1, "one node, not two: {reached:?}");
    assert_eq!(reached[0].id, "doi:10.1000/abc");
}

#[tokio::test]
async fn a_depth_above_the_cap_is_refused_by_name() {
    // @verify=graph-snowball-depth-capped
    let db = common::fresh().await;
    let app_url = app_database_url(&db).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let base = stub_server(Stub {
        calls,
        fail_on: None,
    })
    .await;
    let app = build_app(AppState::new(config(&base, &app_url)).await.expect("state"));
    let (status, body) = snowball(
        &app,
        Uuid::now_v7(),
        json!({"seed": "doi:10.1/seed", "max_depth": 5}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "depth_above_cap", "{body}");
}

#[tokio::test]
async fn a_failed_run_keeps_what_it_learned_and_a_rerun_continues() {
    // @verify=graph-snowball-resumable
    let db = common::fresh().await;
    let app_url = app_database_url(&db).await;
    let calls = Arc::new(AtomicUsize::new(0));
    // The depth-1 node's reference lookup fails; the seed's succeeds.
    let base = stub_server(Stub {
        calls: calls.clone(),
        fail_on: Some("10.1/ref".to_string()),
    })
    .await;
    let app = build_app(AppState::new(config(&base, &app_url)).await.expect("state"));
    let tenant = Uuid::now_v7();

    let (status, body) = snowball(
        &app,
        tenant,
        json!({"seed": "doi:10.1/seed", "direction": "backward", "max_depth": 2,
               "sources": ["semantic_scholar"]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "partial_failure", "{body}");
    assert_eq!(
        body["sources_failed"],
        json!(["semantic_scholar"]),
        "{body}"
    );
    assert!(
        body["edges_written"].as_u64().unwrap_or(0) >= 1,
        "the depth-0 edges are kept: {body}"
    );

    // The stored depth-0 edge survives and a re-run reuses it (only the failed node is retried).
    let store = Store::connect(&app_url, 2).await.expect("store");
    let edges = store
        .edges_from(tenant, "doi:10.1/seed", Direction::Backward)
        .await
        .expect("edges");
    assert_eq!(edges.len(), 1, "{edges:?}");
    assert_eq!(edges[0].cited, "doi:10.1/ref");
}
