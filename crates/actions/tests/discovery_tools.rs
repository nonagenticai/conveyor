//! T14 (#1743) — the discovery service's five declared reads.
//!
//! Every test runs against a fresh Postgres and a destination stub that records the method, path
//! and body it was given: the path is the instrument for "the declaration reached the operation it
//! names", and the body for "the input travelled unmodified". A 4xx from the service must arrive
//! as the engine's own RFC 9457 `action-external-refused` — the upstream body is logged, never
//! echoed, and never becomes a silent empty success.
//!
//! The suite is serial for the same reason `research_tools.rs` is: `CONVEYOR_EXTERNAL_<SERVICE>_URL`
//! is process-global.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::response::IntoResponse as _;
use serde_json::{Value, json};

/// One test at a time: the destination base URL is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const DISCOVERY_URL: &str = "CONVEYOR_EXTERNAL_DISCOVERY_URL";

/// What the stub saw, in call order: method, path, body.
#[derive(Clone, Default)]
struct Captured {
    calls: Arc<tokio::sync::Mutex<Vec<(String, String, String)>>>,
    refuse_graph: Arc<AtomicBool>,
}

impl Captured {
    async fn last(&self) -> (String, String, String) {
        self.calls
            .lock()
            .await
            .last()
            .cloned()
            .expect("the stub was called")
    }
}

async fn answer(
    axum::extract::State(captured): axum::extract::State<Captured>,
    method: axum::http::Method,
    uri: axum::http::Uri,
    body: String,
) -> impl axum::response::IntoResponse {
    captured
        .calls
        .lock()
        .await
        .push((method.to_string(), uri.path().to_string(), body.clone()));
    if captured.refuse_graph.load(Ordering::SeqCst) && uri.path().ends_with("/references") {
        return (
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            axum::Json(json!({
                "error": {
                    "code": "source_lacks_graph",
                    "message": "source 'openlibrary' does not implement references"
                }
            })),
        )
            .into_response();
    }
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({"stub": true, "path": uri.path()})),
    )
        .into_response()
}

struct Stub {
    base: String,
    captured: Captured,
}

impl Stub {
    async fn start() -> Stub {
        let captured = Captured::default();
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(captured.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            captured,
        }
    }
}

struct Fixture {
    // Held for the test's lifetime: dropping the handle tears the database down.
    _pg: support::Pg,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(DISCOVERY_URL, &stub.base);
        let running = support::Running::start(&pg).await;
        Fixture {
            _pg: pg,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, "dev:alice", input, None, None, None)
            .await
    }
}

/// @verify=discovery-action-sources-live
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sources_reaches_the_declared_path() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let (status, body) = fixture.invoke("discovery.sources", json!({})).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["path"], "/api/discovery/sources", "{body}");

    let (method, path, _) = fixture.stub.captured.last().await;
    assert_eq!(method, "GET");
    assert_eq!(path, "/api/discovery/sources");
}

/// @verify=discovery-action-search-deduped-live
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_reaches_the_declared_path_with_its_body() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke(
            "discovery.search",
            json!({"query": "goldratt theory of constraints", "limit": 5}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["path"], "/api/discovery/search", "{body}");
    // The scenario's second Then: the engine's envelope carries the request id
    // that names this invocation, not only the service's document.
    assert!(
        body["request_id"].is_string(),
        "the invocation carries a request id: {body}"
    );

    let (method, path, sent) = fixture.stub.captured.last().await;
    assert_eq!(method, "POST");
    assert_eq!(path, "/api/discovery/search");
    let sent: Value = serde_json::from_str(&sent).expect("the stub saw JSON");
    assert_eq!(sent["query"], "goldratt theory of constraints");
    assert_eq!(sent["limit"], 5);
}

/// @verify=discovery-action-reads-live
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_by_id_reads_travel_in_the_body() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    for (action, path) in [
        ("discovery.paper", "/api/discovery/papers/read"),
        ("discovery.references", "/api/discovery/papers/references"),
        ("discovery.citations", "/api/discovery/papers/citations"),
    ] {
        let (status, body) = fixture
            .invoke(action, json!({"id": "doi:10.1000/xyz123"}))
            .await;
        assert_eq!(status, 200, "{action}: {body}");
        assert_eq!(body["output"]["path"], path, "{action}");

        let (method, sent_path, sent) = fixture.stub.captured.last().await;
        assert_eq!(method, "POST", "{action}");
        assert_eq!(sent_path, path, "{action}");
        let sent: Value = serde_json::from_str(&sent).expect("the stub saw JSON");
        assert_eq!(sent["id"], "doi:10.1000/xyz123", "{action}");
    }
}

/// @verify=discovery-action-graph-refusal
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_graph_refusal_is_never_an_empty_success() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture
        .stub
        .captured
        .refuse_graph
        .store(true, Ordering::SeqCst);

    let (status, body) = fixture
        .invoke(
            "discovery.references",
            json!({"id": "doi:10.1000/xyz123", "sources": "openlibrary"}),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-external-refused", "{body}");
    // The upstream body is untrusted and stays out of the problem detail.
    let detail = body["detail"].as_str().expect("a problem detail");
    assert!(
        !detail.contains("source_lacks_graph"),
        "the upstream body leaked into the detail: {detail}"
    );
    assert_ne!(status, 200, "a refusal is never a success");
}
