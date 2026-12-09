//! #1725 P8/S11 — the analysis and website actions execute against their declared services.
//!
//! `analyse.inspect` dispatches `webscraper`'s scrape path; `analyse.assess` runs a rubric over a
//! stored document; `analyse.extract_frames` enqueues the existing `media.thumbnail` executor job;
//! `produce.redesign` asks the inference router through the shared compose transport and binds the
//! answer to the local floor.
//!
//! The fixture is the one `media_discovery_tools.rs` established: a fresh Postgres, a seeded
//! tenant, one destination stub behind both external service URLs, and the tenant's sealed
//! licence token. The stub answers the inference path with an OpenAI-shaped redesign document and
//! every other path with the passthrough `{"stub": true, "path": ...}` body.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use base64::Engine as _;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};

/// One test at a time: the destination base URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";
const INFERENCE_URL: &str = "CONVEYOR_EXTERNAL_INFERENCE_URL";

/// The stub answers a duplicate change id when this is set, for the 422 path.
struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
    duplicate_ids: Arc<AtomicBool>,
}

async fn answer(
    axum::extract::State((hits, duplicate_ids)): axum::extract::State<(
        Arc<AtomicUsize>,
        Arc<AtomicBool>,
    )>,
    uri: axum::http::Uri,
    body: Option<axum::Json<Value>>,
) -> axum::response::Response {
    hits.fetch_add(1, Ordering::SeqCst);
    let user_turn = body
        .as_ref()
        .and_then(|axum::Json(body)| body.get("messages"))
        .and_then(Value::as_array)
        .and_then(|messages| {
            messages
                .iter()
                .rev()
                .find(|message| message.get("role").and_then(Value::as_str) == Some("user"))
        })
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let is_redesign = serde_json::from_str::<Value>(user_turn)
        .ok()
        .is_some_and(|request| request.get("document").is_some());
    if is_redesign {
        let second = if duplicate_ids.load(Ordering::SeqCst) {
            "c1"
        } else {
            "c2"
        };
        let content = json!({
            "title": "The stub's redesign",
            "summary": "The stub simplifies the hero and the form.",
            "changes": [
                {"id": "c1", "section": "hero", "instruction": "shorten the headline",
                 "rationale": "reads faster"},
                {"id": second, "section": "form", "instruction": "remove one field",
                 "rationale": "fewer decisions"}
            ]
        })
        .to_string();
        return axum::Json(json!({
            "choices": [{"finish_reason": "stop", "message": {"role": "assistant", "content": content}}]
        }))
        .into_response();
    }
    axum::Json(json!({"stub": true, "path": uri.path()})).into_response()
}

impl Stub {
    async fn start() -> Stub {
        let hits = Arc::new(AtomicUsize::new(0));
        let duplicate_ids = Arc::new(AtomicBool::new(false));
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state((hits.clone(), duplicate_ids.clone()));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            hits,
            duplicate_ids,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(WEBSCRAPER_URL, &stub.base);
        support::set_env(INFERENCE_URL, &stub.base);
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, "dev:alice", input, None, None, None)
            .await
    }

    /// A document with stored bytes, through the public `documents.create` path.
    async fn create_document(&self, content_type: &str, bytes: &[u8]) -> String {
        let (status, body) = self
            .invoke(
                "documents.create",
                json!({
                    "title": format!("S11 fixture ({content_type})"),
                    "content_type": content_type,
                    "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
                }),
            )
            .await;
        assert_eq!(status, 201, "documents.create: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the document id")
            .to_owned()
    }
}

/// A minimal ISO-BMFF-shaped mp4 the documents allowlist accepts.
fn mp4_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 32];
    bytes[4..8].copy_from_slice(b"ftyp");
    bytes[8..12].copy_from_slice(b"isom");
    bytes
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_site_family_executes_and_binds_the_model() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // ── inspect: the declaration reaches the scraper's own path ──────────────────────────
    let (status, body) = fixture
        .invoke("analyse.inspect", json!({"url": "https://example.test/"}))
        .await;
    assert_eq!(status, 200, "analyse.inspect: {body}");
    assert_eq!(body["output"]["path"], "/api/scrape/url", "{body}");

    // ── assess: a rubric over a stored page ──────────────────────────────────────────────
    let html = fixture
        .create_document(
            "text/plain",
            b"<html><head><title>Emergency plumber in Leeds</title></head>\
              <body><h1>Emergency plumber in Leeds</h1>\
              <p>An emergency plumber in Leeds answers burst pipes day and night.</p></body></html>",
        )
        .await;
    let (status, body) = fixture
        .invoke(
            "analyse.assess",
            json!({"document_id": html, "url": "https://example.test/", "rubric": "content"}),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess: {body}");
    assert_eq!(body["output"]["url"], "https://example.test/", "{body}");
    assert!(
        body["output"]["scorecard"]["overall_score"].is_number(),
        "the report carries a score: {body}"
    );

    // ── extract_frames: one enqueued media.thumbnail job naming the stored video ─────────
    let video = fixture.create_document("video/mp4", &mp4_bytes()).await;
    let (status, body) = fixture
        .invoke(
            "analyse.extract_frames",
            json!({"video_document": video, "count": 3}),
        )
        .await;
    assert_eq!(status, 200, "analyse.extract_frames: {body}");
    let job_id = body["output"]["job_id"]
        .as_str()
        .expect("the enqueued job id");
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scoped tx");
    let kind: String = sqlx::query_scalar("SELECT kind FROM job WHERE id = $1::uuid")
        .bind(job_id)
        .fetch_one(&mut *tx)
        .await
        .expect("the enqueued job row");
    let _ = tx.rollback().await;
    assert_eq!(kind, "media.thumbnail");

    // ── redesign: the compose transport asks the router, and the floor binds the answer ──
    let (status, body) = fixture
        .invoke(
            "produce.redesign",
            json!({"document_id": html, "brief": "make the hero say what we do"}),
        )
        .await;
    assert_eq!(status, 200, "produce.redesign: {body}");
    assert_eq!(body["output"]["title"], "The stub's redesign", "{body}");
    assert_eq!(
        body["output"]["changes"].as_array().map(Vec::len),
        Some(2),
        "{body}"
    );
    assert_eq!(body["output"]["changes"][0]["id"], "c1", "{body}");

    // A duplicate id is a 422, not a 5xx: the workflow tick must not re-buy the answer.
    fixture.stub.duplicate_ids.store(true, Ordering::SeqCst);
    let (status, body) = fixture
        .invoke(
            "produce.redesign",
            json!({"document_id": html, "brief": "make the hero say what we do"}),
        )
        .await;
    assert_eq!(status, 422, "duplicate id refused: {body}");
    assert!(
        body.to_string().contains("redesign-invalid"),
        "the refusal names its code: {body}"
    );

    assert!(
        fixture.stub.hits() >= 3,
        "the inspection and the two model turns reached the stub"
    );
}
