//! #2347 — `webdesign.redesign` and `webdesign.refine` turn a stored page into a NEW stored,
//! self-contained HTML document, and an unusable answer is a 422.
//!
//! The fixture is the one `analyse_actions.rs` established: a fresh Postgres, a seeded tenant, one
//! destination stub behind the inference service URL, and the tenant's sealed licence token. The
//! stub answers the inference path with an OpenAI-shaped answer carrying a JSON page document and
//! every other path with the passthrough `{"stub": true, "path": ...}` body.
//!
//! The stub distinguishes a redesign from a refine by the user turn: a refine's source document
//! carries `data-webdesign="refine"`, and only then does the stub answer with a page — and, for the
//! title-default check, without a title.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use base64::Engine as _;
use serde_json::{Value, json};

/// One test at a time: the destination base URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const INFERENCE_URL: &str = "CONVEYOR_EXTERNAL_INFERENCE_URL";

/// What the stub answers. The default (`0`) is a usable page; the rest are the refusal cases.
const VALID: usize = 0;
const NO_HTML: usize = 1;
const SCRIPT: usize = 2;
const MALFORMED: usize = 3;

/// The inference stub: answers a usable page, or one of the three unusable answers.
struct Stub {
    base: String,
    mode: Arc<AtomicUsize>,
    /// The last request body the stub received, so a test can assert the exact wire shape
    /// (`WDN.1`/`WDN.2`: an absent model is omitted, a named one is forwarded).
    last: Arc<std::sync::Mutex<Option<Value>>>,
}

/// The stub's shared state: how it must answer, and the last body it was asked.
#[derive(Clone)]
struct StubState {
    mode: Arc<AtomicUsize>,
    last: Arc<std::sync::Mutex<Option<Value>>>,
}

async fn answer(
    axum::extract::State(state): axum::extract::State<StubState>,
    body: Option<axum::Json<Value>>,
) -> axum::response::Response {
    if let Some(body) = &body
        && let Ok(mut last) = state.last.lock()
    {
        *last = Some(body.0.clone());
    }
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
    let is_refine = serde_json::from_str::<Value>(user_turn)
        .ok()
        .and_then(|request| {
            request
                .get("document")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|document| document.contains("data-webdesign=\"refine\""));

    let mode = state.mode.load(Ordering::SeqCst);
    if mode == MALFORMED {
        // A content string that is not JSON: the action must refuse it as 422, not 502.
        return axum::Json(json!({
            "choices": [{"finish_reason": "stop", "message": {"role": "assistant", "content": "not json {"}}]
        }))
        .into_response();
    }

    let (html, title, summary) = match (mode, is_refine) {
        (NO_HTML, _) => (
            "<body><h1>no document element</h1></body>".to_owned(),
            "A page",
            "Not a document.",
        ),
        (SCRIPT, _) => (
            "<html><body><script>alert(1)</script></body></html>".to_owned(),
            "A page",
            "Carries a script.",
        ),
        (_, true) => (
            "<!doctype html><html><head><title>Refined</title></head>\
             <body><p>refined copy</p></body></html>"
                .to_owned(),
            // Deliberately empty: the refine must default the title from the source document.
            "",
            "Refined the page.",
        ),
        (_, false) => (
            "<!doctype html><html><head><style>body{font-family:system-ui}</style></head>\
             <body><h1>Redesigned</h1></body></html>"
                .to_owned(),
            "The redesign",
            "A modern hero.",
        ),
    };

    let content = json!({"title": title, "summary": summary, "html": html}).to_string();
    axum::Json(json!({
        "choices": [{"finish_reason": "stop", "message": {"role": "assistant", "content": content}}]
    }))
    .into_response()
}

impl Stub {
    async fn start() -> Stub {
        let mode = Arc::new(AtomicUsize::new(VALID));
        let last = Arc::new(std::sync::Mutex::new(None));
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(StubState {
                mode: mode.clone(),
                last: last.clone(),
            });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            mode,
            last,
        }
    }

    /// The last request body the stub answered.
    fn last_body(&self) -> Value {
        self.last
            .lock()
            .expect("the stub's recorder")
            .clone()
            .expect("the stub answered a request")
    }
}

struct Fixture {
    // Held for the test's duration: dropping the database or its seed tears the fixture down.
    _pg: support::Pg,
    _seeded: support::Seeded,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(INFERENCE_URL, &stub.base);
        let running = support::Running::start(&pg).await;
        Fixture {
            _pg: pg,
            _seeded: seeded,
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
    async fn create_document(&self, title: &str, content_type: &str, bytes: &[u8]) -> String {
        let (status, body) = self
            .invoke(
                "documents.create",
                json!({
                    "title": title,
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

/// Decode a `documents.download` output's bytes.
fn downloaded(body: &Value) -> String {
    let encoded = body["output"]["content_base64"]
        .as_str()
        .expect("the download carries base64");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .expect("the download is base64");
    String::from_utf8(bytes).expect("the stored page is UTF-8")
}

/// @verify=WD.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn redesign_stores_html() {
    redesign_stores_html_case().await;
}

async fn redesign_stores_html_case() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let source = fixture
        .create_document(
            "Captured page",
            "text/html",
            b"<html><body><h1>Old page</h1></body></html>",
        )
        .await;

    let (status, body) = fixture
        .invoke(
            "webdesign.redesign",
            json!({"document_id": source, "brief": "modernise the hero"}),
        )
        .await;
    assert_eq!(status, 200, "webdesign.redesign: {body}");
    let new_id = body["output"]["document_id"]
        .as_str()
        .expect("the new document id")
        .to_owned();
    assert_ne!(new_id, source, "a redesign is a new document: {body}");
    assert_eq!(body["output"]["title"], "The redesign", "{body}");
    assert_eq!(body["output"]["summary"], "A modern hero.", "{body}");
    assert!(
        body["output"]["bytes"].as_u64().unwrap_or(0) > 0,
        "the byte count is reported: {body}"
    );

    // The new row is a `document` stored as `text/html` under the model's title.
    let (status, body) = fixture.invoke("documents.get", json!({"id": new_id})).await;
    assert_eq!(status, 200, "documents.get: {body}");
    assert_eq!(body["output"]["kind"], "document", "{body}");
    assert_eq!(body["output"]["content_type"], "text/html", "{body}");
    assert_eq!(body["output"]["title"], "The redesign", "{body}");

    // The stored bytes are the model's complete document, read back through documents.download.
    let (status, body) = fixture
        .invoke("documents.download", json!({"id": new_id}))
        .await;
    assert_eq!(status, 200, "documents.download: {body}");
    let stored = downloaded(&body);
    assert!(
        stored.contains("<html"),
        "the stored bytes are HTML: {stored}"
    );
    assert!(stored.contains("Redesigned"), "{stored}");
}

/// @verify=WD.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn redesign_refuses_unusable() {
    redesign_refuses_unusable_case().await;
}

async fn redesign_refuses_unusable_case() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let source = fixture
        .create_document(
            "Captured page",
            "text/html",
            b"<html><body><h1>Old page</h1></body></html>",
        )
        .await;

    for (mode, label) in [
        (NO_HTML, "an answer without <html>"),
        (SCRIPT, "an answer carrying <script>"),
        (MALFORMED, "an answer that is not JSON"),
    ] {
        fixture.stub.mode.store(mode, Ordering::SeqCst);
        let (status, body) = fixture
            .invoke(
                "webdesign.redesign",
                json!({"document_id": source, "brief": "modernise the hero"}),
            )
            .await;
        assert_eq!(status, 422, "{label} is refused: {body}");
        assert!(
            body.to_string().contains("html-invalid"),
            "{label} names its code: {body}"
        );
    }
}

/// @verify=WD.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refine_new_document() {
    refine_new_document_case().await;
}

async fn refine_new_document_case() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // The source carries the refine marker so the stub answers a refine (with no title).
    let source = fixture
        .create_document(
            "First Draft Page",
            "text/html",
            b"<!doctype html><html data-webdesign=\"refine\"><body><h1>First draft</h1></body></html>",
        )
        .await;

    let (status, body) = fixture
        .invoke(
            "webdesign.refine",
            json!({"document_id": source, "feedback": "tighten the copy"}),
        )
        .await;
    assert_eq!(status, 200, "webdesign.refine: {body}");
    let new_id = body["output"]["document_id"]
        .as_str()
        .expect("the new document id")
        .to_owned();
    assert_ne!(new_id, source, "a refine is a new document: {body}");
    assert_eq!(
        body["output"]["title"], "First Draft Page",
        "the title defaults from the source document: {body}"
    );

    // The new row is a stored `text/html` document carrying the defaulted title.
    let (status, body) = fixture.invoke("documents.get", json!({"id": new_id})).await;
    assert_eq!(status, 200, "documents.get: {body}");
    assert_eq!(body["output"]["content_type"], "text/html", "{body}");
    assert_eq!(body["output"]["title"], "First Draft Page", "{body}");

    // The original is untouched: still readable, still the first draft.
    let (status, body) = fixture
        .invoke("documents.download", json!({"id": source}))
        .await;
    assert_eq!(status, 200, "the source survives: {body}");
    assert!(
        downloaded(&body).contains("First draft"),
        "the source still holds the first draft"
    );
}

/// @verify=WD.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rejects_unknown_members() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let source = fixture
        .create_document(
            "Captured page",
            "text/html",
            b"<html><body><h1>Old page</h1></body></html>",
        )
        .await;

    // Both inputs deny unknown members, so a stray key is a 422 before any document is read.
    let (status, body) = fixture
        .invoke(
            "webdesign.redesign",
            json!({"document_id": source, "brief": "modernise the hero", "surprise": true}),
        )
        .await;
    assert_eq!(status, 422, "redesign refuses an unknown member: {body}");

    let (status, body) = fixture
        .invoke(
            "webdesign.refine",
            json!({"document_id": source, "feedback": "tighten the copy", "surprise": true}),
        )
        .await;
    assert_eq!(status, 422, "refine refuses an unknown member: {body}");
}

/// @verify=WDN.1 — a caller that names no model sends NO `model` member. The router types
/// `ChatCompletionRequest.model` as a `String`, so a JSON `null` is a 422 (measured live
/// 2026-12-12: `502 inference answered 422`); an absent member is the router's own default.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_absent_model_is_omitted_from_the_router_request() {
    an_absent_model_is_omitted_from_the_router_request_case().await;
}

async fn an_absent_model_is_omitted_from_the_router_request_case() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let source = fixture
        .create_document(
            "Captured page",
            "text/html",
            b"<html><body><h1>Old page</h1></body></html>",
        )
        .await;

    let (status, body) = fixture
        .invoke(
            "webdesign.redesign",
            json!({"document_id": source, "brief": "modernise the hero"}),
        )
        .await;
    assert_eq!(status, 200, "webdesign.redesign: {body}");

    let request = fixture.stub.last_body();
    assert!(
        request.get("model").is_none(),
        "an absent model must not be on the wire at all: {request}"
    );
}

/// @verify=WDN.2 — a caller that names a model has it forwarded unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_named_model_is_forwarded_to_the_router() {
    a_named_model_is_forwarded_to_the_router_case().await;
}

async fn a_named_model_is_forwarded_to_the_router_case() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let source = fixture
        .create_document(
            "Captured page",
            "text/html",
            b"<html><body><h1>Old page</h1></body></html>",
        )
        .await;

    let (status, body) = fixture
        .invoke(
            "webdesign.redesign",
            json!({"document_id": source, "brief": "modernise the hero", "model": "local-llm"}),
        )
        .await;
    assert_eq!(status, 200, "webdesign.redesign with a model: {body}");

    let request = fixture.stub.last_body();
    assert_eq!(
        request.get("model").and_then(Value::as_str),
        Some("local-llm"),
        "the named model is forwarded unchanged: {request}"
    );
}

// @verify=RUP-MEDIA.5 — the chunk's binding: the design family completes to a stored document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn web_design_family_end_to_end() {
    redesign_stores_html_case().await;
    redesign_refuses_unusable_case().await;
    refine_new_document_case().await;
}

// @verify=RUP-MEDIA.6 — the chunk's binding: redesign variants/model routing reach their phases.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn redesign_variations_reach_declared_phases() {
    redesign_stores_html_case().await;
    an_absent_model_is_omitted_from_the_router_request_case().await;
    a_named_model_is_forwarded_to_the_router_case().await;
}
