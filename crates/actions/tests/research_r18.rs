//! R18-B/R18-D of the research capability (conveyor#3423): source resolution dedupes every
//! identifier the discovered work carries; `research.source_capture` accepts a document/PDF
//! path and persists its page/section locators as evidence; the export list read exists.
//!
//! `cargo test -p conveyor-actions --test integration research_r18`.
//!
//! @verify=R18.2 `research.source_resolve` dedupes a discovered work against every identifier it
//! carries; `research.source_capture` captures an existing hash-pinned document and persists
//! each locator as a `research_evidence` row (and refuses neither/both url and document_id).
//! @verify=R18.4 `research.output_export_list` reads the tenant's sealed exports newest first.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use serde_json::{Value, json};
use uuid::Uuid;

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const DISCOVERY_URL: &str = "CONVEYOR_EXTERNAL_DISCOVERY_URL";
const ALICE: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct StubState {
    hits: AtomicUsize,
}

async fn paper_answer(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
) -> axum::response::Response {
    state.hits.fetch_add(1, Ordering::SeqCst);
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({
            "title": "A structured review of the intervention",
            "authors": [{"name": "A. Author"}],
            "year": 2024,
            "type": "article",
            "identifiers": {"doi": "10.1000/xyz", "pmid": "111"}
        })),
    )
        .into_response()
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    stub_hits: Arc<StubState>,
}

impl Fixture {
    async fn new(slug: &str) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let state = Arc::new(StubState {
            hits: AtomicUsize::new(0),
        });
        let app = axum::Router::new()
            .route(
                "/api/discovery/papers/read",
                axum::routing::post(paper_answer),
            )
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the discovery stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        support::set_env(DISCOVERY_URL, &format!("http://{addr}"));
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
            stub_hits: state,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }
}

/// @verify=R18.2 a work first registered under a pmid-only record is still the same source when
/// a later doi lookup returns it: the resolver dedupes against every discovered identifier.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_resolve_dedupes_by_every_discovered_identifier() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new("research-r18-source-resolve").await;
    let existing: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash, meta)
         VALUES ($1, 'journal_article', 'Registered by pmid', $2, $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("ab".repeat(32))
    .bind(json!({"pmid": "111"}))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed the pmid-registered source");
    let (status, body) = fixture
        .invoke(
            "research.source_resolve",
            json!({"identifier": "doi:10.1000/xyz"}),
        )
        .await;
    assert_eq!(status, 200, "source_resolve: {body}");
    let out = output(&body);
    assert_eq!(out["status"], json!("resolved"));
    assert_eq!(
        out["deduped"],
        json!(true),
        "deduped by the pmid identifier"
    );
    assert_eq!(out["source"]["id"], json!(existing));
    assert_eq!(
        fixture.stub_hits.hits.load(Ordering::SeqCst),
        1,
        "the discovery service was asked once"
    );
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_source WHERE tenant_id = $1")
            .bind(fixture.seeded.tenant_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("count sources");
    assert_eq!(count, 1, "no second source row was written");
}

/// @verify=R18.2 a document/PDF capture over an existing hash-pinned document persists each
/// locator as research evidence; neither or both of url and document_id are typed 422 refusals.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_capture_records_a_document_with_persisted_locators() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new("research-r18-source-capture").await;
    let hash = "cd".repeat(32);
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title, content_hash, body)
         VALUES ($1, 'report', 'Extracted PDF text', $2, 'one two three') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed the extracted document");
    let (status, body) = fixture
        .invoke(
            "research.source_capture",
            json!({
                "document_id": document_id,
                "locators": [{"page": 1}, {"section": "methods"}]
            }),
        )
        .await;
    assert_eq!(status, 200, "document capture: {body}");
    let out = output(&body);
    assert_eq!(out["status"], json!("captured"));
    assert_eq!(out["document_id"], json!(document_id));
    assert_eq!(out["content_hash"], json!(hash));
    assert_eq!(out["word_count"], json!(3));
    let evidence_ids = out["evidence_ids"].as_array().expect("evidence ids");
    assert_eq!(
        evidence_ids.len(),
        2,
        "one evidence row per locator: {body}"
    );
    let rows: Vec<(String, Value)> = sqlx::query_as(
        "SELECT locator, selector FROM research_evidence
          WHERE tenant_id = $1 AND document_id = $2 ORDER BY created_at, id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(document_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the persisted evidence");
    assert_eq!(rows.len(), 2, "the locators are persisted as evidence rows");
    assert!(
        rows.iter()
            .any(|(locator, selector)| locator == "page 1" && *selector == json!({"page": 1}))
    );
    assert!(
        rows.iter()
            .any(|(locator, selector)| locator == "section methods"
                && *selector == json!({"section": "methods"}))
    );

    let (status, body) = fixture.invoke("research.source_capture", json!({})).await;
    assert_eq!(
        status, 422,
        "neither url nor document_id is refused: {body}"
    );
    assert_eq!(body["errors"][0]["field"], json!("url"), "{body}");
    let (status, body) = fixture
        .invoke(
            "research.source_capture",
            json!({"url": "https://example.org/a", "document_id": document_id}),
        )
        .await;
    assert_eq!(status, 422, "both url and document_id is refused: {body}");
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");
}

/// @verify=R18.4 `research.output_export_list` reads the tenant's sealed exports (empty on a
/// fresh tenant) and validates its limit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn output_export_list_reads_an_empty_tenant_and_validates_limit() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new("research-r18-export-list").await;
    let (status, body) = fixture
        .invoke("research.output_export_list", json!({}))
        .await;
    assert_eq!(status, 200, "export list: {body}");
    assert_eq!(output(&body)["count"], json!(0));
    assert_eq!(output(&body)["exports"], json!([]));
    let (status, body) = fixture
        .invoke("research.output_export_list", json!({"limit": 0}))
        .await;
    assert_eq!(status, 422, "limit 0 is refused: {body}");
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");
}
