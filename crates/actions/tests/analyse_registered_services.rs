//! #2484 / #3079 — `analyse.vision` and `analyse.ocr` over the tenant's registered `vlm` / `ocr`
//! rows.
//!
//! The actions are declared external (the engine owns the destination, the bearer, the timeout,
//! the breaker and the audit row) and translate the caller's stored document into the provider's
//! real wire contract: OpenAI chat completions for `vlm` and the Mistral document-OCR request for
//! `ocr`. These tests prove the translation against a local HTTP stub, including the exact
//! method, path, headers and body, the typed refusals before any call, the upstream error
//! mapping, credential precedence and credential hygiene.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use base64::Engine as _;
use conveyor_actions::{Authority, InvokeRequest};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const PNG_BYTES: &[u8] = b"\x89PNG\r\n\x1a\nconveyor-vision-fixture";
const PDF_BYTES: &[u8] = b"%PDF-1.7\nconveyor-ocr-fixture\n%%EOF\n";
const SVG_BYTES: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
const VISION_MODEL: &str = "mlx-community/Qwen2-VL-2B-Instruct-4bit";
const OCR_MODEL: &str = "mlx-community/PaddleOCR-VL-1.5-bf16";

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// What a stub records about the calls it received.
struct Recorder {
    hits: AtomicUsize,
    method: Mutex<Option<String>>,
    auth: Mutex<Option<String>>,
    content_type: Mutex<Option<String>>,
    path: Mutex<Option<String>>,
    body: Mutex<Value>,
    status: u16,
    reply: Value,
}

/// A local HTTP stub: counts calls, records the method, path, headers and JSON body, answers one
/// document with a configurable status.
struct Marker {
    base: String,
    recorder: Arc<Recorder>,
    task: tokio::task::JoinHandle<()>,
}

impl Marker {
    async fn start(reply: Value) -> Marker {
        Marker::start_with_status(200, reply).await
    }

    async fn start_with_status(status: u16, reply: Value) -> Marker {
        let recorder = Arc::new(Recorder {
            hits: AtomicUsize::new(0),
            method: Mutex::new(None),
            auth: Mutex::new(None),
            content_type: Mutex::new(None),
            path: Mutex::new(None),
            body: Mutex::new(Value::Null),
            status,
            reply,
        });
        let app = axum::Router::new()
            .fallback(answer)
            .with_state(recorder.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the marker stub");
        let addr = listener.local_addr().expect("marker address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Marker {
            base: format!("http://{addr}"),
            recorder,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.recorder.hits.load(Ordering::SeqCst)
    }

    fn method(&self) -> Option<String> {
        self.recorder
            .method
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn auth(&self) -> Option<String> {
        self.recorder
            .auth
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn content_type(&self) -> Option<String> {
        self.recorder
            .content_type
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn path(&self) -> Option<String> {
        self.recorder
            .path
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn body(&self) -> Value {
        self.recorder
            .body
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

impl Drop for Marker {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn answer(
    State(recorder): State<Arc<Recorder>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    // A destination with no async-job surface answers 404 at /v1/jobs (the job transport's
    // documented fallback signal); it is a probe, not a destination call, so it is neither
    // counted nor recorded.
    if uri.path().starts_with("/v1/jobs") {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "not found"})));
    }
    recorder.hits.fetch_add(1, Ordering::SeqCst);
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let content_type = headers
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    *recorder
        .method
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some(method.as_str().to_owned());
    *recorder
        .auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = auth;
    *recorder
        .content_type
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = content_type;
    *recorder
        .path
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some(uri.path().to_owned());
    *recorder
        .body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = body;
    (
        StatusCode::from_u16(recorder.status).unwrap_or(StatusCode::OK),
        Json(recorder.reply.clone()),
    )
}

/// Seal one named secret directly, the way a registration or a broker grant would.
async fn seal(pg: &support::Pg, tenant: TenantId, name: &str, value: &str) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the secret write");
    conveyor_store::secret::create_secret_tx(&mut tx, tenant, name, value.as_bytes(), "tenant")
        .await
        .expect("seal the credential");
    tx.commit().await.expect("commit the secret write");
}

/// A direct engine request. Only the engine may set `credential_alias` (the broker does).
fn request(action: &str, actor: Uuid, input: Value, alias: Option<&str>) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: conveyor_auth::ScopePolicy::default(),
        authority: Authority::Role,
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: alias.map(str::to_owned),
    }
}

/// Store one document through the public `documents.create` path so `fetch_bytes` can verify its
/// bytes from the test object backend.
async fn create_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    content_type: &str,
    bytes: &[u8],
) -> String {
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": format!("Stored {content_type}"),
                "content_type": content_type,
                "content_base64": b64(bytes),
            }),
            None,
        ),
    )
    .await
    .expect("create the stored document");
    assert_eq!(outcome.status, 201, "documents.create: {}", outcome.body);
    outcome.body["output"]["id"]
        .as_str()
        .expect("the created document id")
        .to_owned()
}

/// Register the tenant's destination row for `service` (the test inserts a loopback row; the API
/// boundary enforces https separately).
async fn register(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
    destination: &str,
    settings: Option<Value>,
) {
    support::register_service_endpoint(pg, tenant, service, destination, settings).await;
}

fn vision_reply() -> Value {
    json!({
        "id": "chatcmpl-stub",
        "object": "chat.completion",
        "model": VISION_MODEL,
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "a cat"},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 10, "completion_tokens": 2, "total_tokens": 12}
    })
}

fn ocr_reply() -> Value {
    json!({
        "model": OCR_MODEL,
        "pages": [{
            "index": 0,
            "markdown": "extracted text",
            "images": [],
            "dimensions": {"dpi": 200, "width": 1, "height": 1}
        }],
        "usage_info": {"pages_processed": 1, "doc_size_bytes": PNG_BYTES.len()}
    })
}

fn vision_expected(prompt: &str, content_type: &str, bytes: &[u8], model: &str) -> Value {
    json!({
        "model": model,
        "messages": [{
            "role": "user",
            "content": [
                {"type": "text", "text": prompt},
                {
                    "type": "image_url",
                    "image_url": {
                        "url": format!("data:{content_type};base64,{}", b64(bytes))
                    }
                }
            ]
        }]
    })
}

fn ocr_expected(content_type: &str, bytes: &[u8], model: &str) -> Value {
    let data = format!("data:{content_type};base64,{}", b64(bytes));
    let document = if content_type == "application/pdf" {
        json!({"type": "document_url", "document_url": data})
    } else {
        json!({"type": "image_url", "image_url": data})
    };
    json!({"model": model, "document": document})
}

/// @verify=VLMOCR.P1.1 — a stored PNG becomes an OpenAI chat-completions request with the prompt
/// and the image data URI; the sealed token is the bearer and the answer passes through.
/// @verify=U8.P1.1 — the tenant's vlm receives the call and the bearer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_vlm_receives_the_call_and_the_bearer() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reply = vision_reply();
    let stub = Marker::start(reply.clone()).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &stub.base,
        Some(json!({"model": VISION_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "vlm.token", "vlm-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;
    let prompt = "what is in this image?";

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": prompt}),
            None,
        ),
    )
    .await
    .expect("the tenant's vlm answers");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1, "the tenant's destination received the call");
    assert_eq!(stub.method().as_deref(), Some("POST"));
    assert_eq!(stub.path().as_deref(), Some("/v1/chat/completions"));
    assert_eq!(
        stub.auth().as_deref(),
        Some("Bearer vlm-tenant-token"),
        "the tenant's sealed vlm.token is the bearer"
    );
    assert!(
        stub.content_type()
            .as_deref()
            .is_some_and(|value| value.starts_with("application/json")),
        "the translated request is JSON: {:?}",
        stub.content_type()
    );
    assert_eq!(
        stub.body(),
        vision_expected(prompt, "image/png", PNG_BYTES, VISION_MODEL),
        "the stored document and prompt are translated to chat completions"
    );
    assert_eq!(
        outcome.body["output"], reply,
        "the provider's answer document is returned unchanged"
    );
}

/// @verify=VLMOCR.P1.2 — the registered settings.model selects the vision model.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vision_settings_model_selects_the_model() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reply = vision_reply();
    let stub = Marker::start(reply.clone()).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &stub.base,
        Some(json!({"model": "custom-vision-model"})),
    )
    .await;
    seal(&pg, seeded.tenant, "vlm.token", "vlm-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "describe"}),
            None,
        ),
    )
    .await
    .expect("the configured vision call");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1);
    assert_eq!(
        stub.body(),
        vision_expected("describe", "image/png", PNG_BYTES, "custom-vision-model"),
        "settings.model selects the model in the request body"
    );
}

/// @verify=VLMOCR.P1.3 — an unknown document is a typed 404 before any upstream call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vision_unknown_document_is_refused_before_the_call() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(vision_reply()).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &stub.base,
        Some(json!({"model": VISION_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "vlm.token", "vlm-tenant-token").await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": Uuid::now_v7().to_string(), "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("an unknown document must refuse");

    assert_eq!(error.status, 404, "{}", error.detail);
    assert_eq!(error.code, "not_found");
    assert_eq!(stub.hits(), 0, "refused before the provider call");
}

/// @verify=VLMOCR.P1.4 — a document type the vision provider cannot read is refused before any call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vision_rejects_non_image_document_before_the_call() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(vision_reply()).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &stub.base,
        Some(json!({"model": VISION_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "vlm.token", "vlm-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/svg+xml", SVG_BYTES).await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("an SVG is not a vision chat image");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "action-invalid-input");
    assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
    assert_eq!(error.errors[0].field, "document_id");
    assert_eq!(error.errors[0].code, "unsupported_content_type");
    assert_eq!(stub.hits(), 0, "refused before the provider call");
}

/// @verify=VLMOCR.P1.5 — non-2xx upstream answers map to the engine's typed errors without
/// echoing the upstream body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vision_upstream_failure_is_mapped() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let marker = "upstream-secret-marker";
    let refusing = Marker::start_with_status(422, json!({"detail": marker})).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &refusing.base,
        Some(json!({"model": VISION_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "vlm.token", "vlm-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let refused = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("a 422 from the provider is a refusal");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "action-external-refused");
    assert!(
        !refused.detail.contains(marker),
        "the upstream body is never echoed: {}",
        refused.detail
    );
    assert_eq!(refusing.hits(), 1, "the provider answered the call");

    let failing = Marker::start_with_status(500, json!({"detail": marker})).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &failing.base,
        Some(json!({"model": VISION_MODEL})),
    )
    .await;
    let failed = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("a 500 from the provider is an upstream failure");
    assert_eq!(failed.status, 502, "{}", failed.detail);
    assert_eq!(failed.code, "action-upstream-failed");
    assert!(
        !failed.detail.contains(marker),
        "the upstream body is never echoed: {}",
        failed.detail
    );
    assert_eq!(failing.hits(), 1, "the provider answered the call");
}

/// @verify=VLMOCR.P2.1 — a stored PNG becomes a Mistral OCR image_url request; the sealed token
/// is the bearer and the answer passes through.
/// @verify=U8.P2.1 — the tenant's ocr receives the document and the bearer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_ocr_receives_the_document_and_the_bearer() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reply = ocr_reply();
    let stub = Marker::start(reply.clone()).await;
    register(
        &pg,
        seeded.tenant,
        "ocr",
        &stub.base,
        Some(json!({"model": OCR_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": document_id}),
            None,
        ),
    )
    .await
    .expect("the tenant's ocr answers");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1, "the tenant's destination received the call");
    assert_eq!(stub.method().as_deref(), Some("POST"));
    assert_eq!(stub.path().as_deref(), Some("/v1/ocr"));
    assert_eq!(
        stub.auth().as_deref(),
        Some("Bearer ocr-tenant-token"),
        "the tenant's sealed ocr.token is the bearer"
    );
    assert!(
        stub.content_type()
            .as_deref()
            .is_some_and(|value| value.starts_with("application/json")),
        "the translated request is JSON: {:?}",
        stub.content_type()
    );
    assert_eq!(
        stub.body(),
        ocr_expected("image/png", PNG_BYTES, OCR_MODEL),
        "the stored image is translated to the OCR image_url contract"
    );
    assert_eq!(outcome.body["output"], reply);
}

/// @verify=VLMOCR.P2.2 — a stored PDF becomes an OCR document_url request.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ocr_pdf_request_uses_document_url() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reply = ocr_reply();
    let stub = Marker::start(reply.clone()).await;
    register(
        &pg,
        seeded.tenant,
        "ocr",
        &stub.base,
        Some(json!({"model": OCR_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "application/pdf", PDF_BYTES).await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": document_id}),
            None,
        ),
    )
    .await
    .expect("the tenant's ocr answers");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1);
    assert_eq!(
        stub.body(),
        ocr_expected("application/pdf", PDF_BYTES, OCR_MODEL),
        "a PDF uses document.type document_url with the PDF data URI"
    );
    assert_eq!(stub.body()["document"]["type"], "document_url");
}

/// @verify=VLMOCR.P2.3 — the registered settings.model selects the OCR model.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ocr_settings_model_selects_the_model() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reply = ocr_reply();
    let stub = Marker::start(reply.clone()).await;
    register(
        &pg,
        seeded.tenant,
        "ocr",
        &stub.base,
        Some(json!({"model": "custom-ocr-model"})),
    )
    .await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": document_id}),
            None,
        ),
    )
    .await
    .expect("the configured ocr call");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1);
    assert_eq!(
        stub.body(),
        ocr_expected("image/png", PNG_BYTES, "custom-ocr-model"),
        "settings.model selects the model in the request body"
    );
}

/// @verify=VLMOCR.P2.4 — an unknown document is a typed 404 before any upstream call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ocr_unknown_document_is_refused_before_the_call() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(ocr_reply()).await;
    register(
        &pg,
        seeded.tenant,
        "ocr",
        &stub.base,
        Some(json!({"model": OCR_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": Uuid::now_v7().to_string()}),
            None,
        ),
    )
    .await
    .expect_err("an unknown document must refuse");

    assert_eq!(error.status, 404, "{}", error.detail);
    assert_eq!(error.code, "not_found");
    assert_eq!(stub.hits(), 0, "refused before the provider call");
}

/// @verify=VLMOCR.P2.5 — a document type OCR cannot read is refused before any call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ocr_rejects_non_ocr_document_before_the_call() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(ocr_reply()).await;
    register(
        &pg,
        seeded.tenant,
        "ocr",
        &stub.base,
        Some(json!({"model": OCR_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "text/plain", b"plain text").await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": document_id}),
            None,
        ),
    )
    .await
    .expect_err("a text document is not an OCR input");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "action-invalid-input");
    assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
    assert_eq!(error.errors[0].field, "document_id");
    assert_eq!(error.errors[0].code, "unsupported_content_type");
    assert_eq!(stub.hits(), 0, "refused before the provider call");
}

/// @verify=VLMOCR.P2.6 — non-2xx upstream answers map to the engine's typed errors without
/// echoing the upstream body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ocr_upstream_failure_is_mapped() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let marker = "upstream-secret-marker";
    let refusing = Marker::start_with_status(422, json!({"detail": marker})).await;
    register(
        &pg,
        seeded.tenant,
        "ocr",
        &refusing.base,
        Some(json!({"model": OCR_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let refused = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": document_id}),
            None,
        ),
    )
    .await
    .expect_err("a 422 from the provider is a refusal");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "action-external-refused");
    assert!(
        !refused.detail.contains(marker),
        "the upstream body is never echoed: {}",
        refused.detail
    );
    assert_eq!(refusing.hits(), 1, "the provider answered the call");

    let failing = Marker::start_with_status(503, json!({"detail": marker})).await;
    register(
        &pg,
        seeded.tenant,
        "ocr",
        &failing.base,
        Some(json!({"model": OCR_MODEL})),
    )
    .await;
    let failed = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": document_id}),
            None,
        ),
    )
    .await
    .expect_err("a 503 from the provider is an upstream failure");
    assert_eq!(failed.status, 502, "{}", failed.detail);
    assert_eq!(failed.code, "action-upstream-failed");
    assert!(
        !failed.detail.contains(marker),
        "the upstream body is never echoed: {}",
        failed.detail
    );
    assert_eq!(failing.hits(), 1, "the provider answered the call");
}

/// @verify=VLMOCR.P3.1 — no destination is a typed 503 naming vlm, never a default host.
/// @verify=U8.P1.2 — no destination is a typed unconfigured, never a default host.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_destination_is_a_typed_unconfigured() {
    support::init_s09_env();
    support::unset_env("CONVEYOR_EXTERNAL_VLM_URL");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": "0192f5b0-0000-7000-8000-000000000000", "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("no destination must refuse");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "unconfigured");
    assert!(error.detail.contains("vlm"), "{}", error.detail);
}

/// @verify=VLMOCR.P3.2 — no ocr destination is a typed 503 naming ocr; media.ocr is unchanged.
/// @verify=U8.P2.2 — no ocr destination is a typed unconfigured; media.ocr is unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_ocr_destination_is_a_typed_unconfigured() {
    support::init_s09_env();
    support::unset_env("CONVEYOR_EXTERNAL_OCR_URL");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": "0192f5b0-0000-7000-8000-000000000002"}),
            None,
        ),
    )
    .await
    .expect_err("no destination must refuse");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "unconfigured");
    assert!(error.detail.contains("ocr"), "{}", error.detail);
    assert_eq!(
        conveyor_actions::registry()
            .get("media.ocr")
            .expect("the existing media.ocr executor action is unchanged")
            .name
            .as_ref(),
        "media.ocr"
    );
}

/// @verify=VLMOCR.P3.3 — the run's credential_alias wins over the tenant's vlm.token; the tenant
/// row still supplies the destination.
/// @verify=U8.P3.1 — the alias wins over the tenant token.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_alias_wins_over_the_tenant_token() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reply = vision_reply();
    let stub = Marker::start(reply.clone()).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &stub.base,
        Some(json!({"model": VISION_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "vlm.token", "tenant-token").await;
    seal(&pg, seeded.tenant, "run.alias", "alias-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "hi"}),
            Some("run.alias"),
        ),
    )
    .await
    .expect("the aliased vision call");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1, "the tenant row supplied the destination");
    assert_eq!(
        stub.auth().as_deref(),
        Some("Bearer alias-token"),
        "the alias's token is attached, not the tenant token"
    );
    assert_eq!(
        stub.body(),
        vision_expected("hi", "image/png", PNG_BYTES, VISION_MODEL)
    );
}

/// @verify=VLMOCR.P3.4 — the credential never appears in the response or the audit record.
/// @verify=U8.P3.2 — the credential is never echoed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_credential_is_never_echoed() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reply = vision_reply();
    let stub = Marker::start(reply.clone()).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &stub.base,
        Some(json!({"model": VISION_MODEL})),
    )
    .await;
    seal(&pg, seeded.tenant, "vlm.token", "secret-vlm-token-value").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect("the vision call");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert!(
        !outcome.body.to_string().contains("secret-vlm-token-value"),
        "the response never carries the credential: {}",
        outcome.body
    );

    let invocations: Vec<String> = sqlx::query_scalar(
        "SELECT row_to_json(a)::text FROM action_invocation a
          WHERE tenant_id = $1 AND action = 'analyse.vision'",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the action_invocation rows");
    assert!(!invocations.is_empty(), "the invocation was recorded");
    let audits: Vec<String> =
        sqlx::query_scalar("SELECT row_to_json(e)::text FROM audit_event e WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_all(&pg.super_pool)
            .await
            .expect("the audit rows");
    for record in invocations.iter().chain(audits.iter()) {
        assert!(
            !record.contains("secret-vlm-token-value"),
            "an audit record carries the credential: {record}"
        );
    }
}

/// @verify=VLMOCR.P3.5 — a malformed registered settings.model refuses before any upstream call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn malformed_model_setting_is_refused_before_the_call() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(vision_reply()).await;
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &stub.base,
        Some(json!({"model": 42})),
    )
    .await;
    register(
        &pg,
        seeded.tenant,
        "ocr",
        &stub.base,
        Some(json!({"model": 42})),
    )
    .await;
    seal(&pg, seeded.tenant, "vlm.token", "vlm-tenant-token").await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let vision = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("a malformed vision model setting must refuse");
    assert_eq!(vision.status, 422, "{}", vision.detail);
    assert_eq!(vision.code, "action-invalid-input");
    assert_eq!(vision.errors.len(), 1, "{:?}", vision.errors);
    assert_eq!(vision.errors[0].field, "settings.model");
    assert_eq!(vision.errors[0].code, "invalid_setting");

    let ocr = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": document_id}),
            None,
        ),
    )
    .await
    .expect_err("a malformed OCR model setting must refuse");
    assert_eq!(ocr.status, 422, "{}", ocr.detail);
    assert_eq!(ocr.code, "action-invalid-input");
    assert_eq!(ocr.errors.len(), 1, "{:?}", ocr.errors);
    assert_eq!(ocr.errors[0].field, "settings.model");
    assert_eq!(ocr.errors[0].code, "invalid_setting");

    // A blank model string is refused the same way (the row's JSON shape is object-only).
    register(
        &pg,
        seeded.tenant,
        "vlm",
        &stub.base,
        Some(json!({"model": "   "})),
    )
    .await;
    let blank = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("a blank vision model setting must refuse");
    assert_eq!(blank.status, 422, "{}", blank.detail);
    assert_eq!(blank.errors[0].field, "settings.model");
    assert_eq!(blank.errors[0].code, "invalid_setting");

    assert_eq!(stub.hits(), 0, "refused before any provider call");
}

/// A raw vlm/ocr registration with NULL or missing `settings.model` is refused typed with zero
/// upstream hits — there is no platform default model.
/// @verify=TSVC1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_model_setting_is_refused_before_the_call() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(vision_reply()).await;
    // vlm carries NULL settings (no model at all); ocr carries an empty settings object (no
    // model key).
    register(&pg, seeded.tenant, "vlm", &stub.base, None).await;
    register(&pg, seeded.tenant, "ocr", &stub.base, Some(json!({}))).await;
    seal(&pg, seeded.tenant, "vlm.token", "vlm-tenant-token").await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;
    let document_id = create_document(&pg, &seeded, "image/png", PNG_BYTES).await;

    let vision = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": document_id, "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("a vlm registration without a model must refuse");
    assert_eq!(vision.status, 422, "{}", vision.detail);
    assert_eq!(vision.code, "action-invalid-input");
    assert_eq!(vision.errors.len(), 1, "{:?}", vision.errors);
    assert_eq!(vision.errors[0].field, "settings.model");
    assert_eq!(vision.errors[0].code, "invalid_setting");

    let ocr = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": document_id}),
            None,
        ),
    )
    .await
    .expect_err("an ocr registration without a model must refuse");
    assert_eq!(ocr.status, 422, "{}", ocr.detail);
    assert_eq!(ocr.code, "action-invalid-input");
    assert_eq!(ocr.errors.len(), 1, "{:?}", ocr.errors);
    assert_eq!(ocr.errors[0].field, "settings.model");
    assert_eq!(ocr.errors[0].code, "invalid_setting");

    assert_eq!(stub.hits(), 0, "refused before any provider call");
}
