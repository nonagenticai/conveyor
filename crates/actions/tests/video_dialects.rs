//! conveyor#2110 — `media.generate_video` speaks the tenant registration's provider dialect.
//!
//! The action is one submit/poll/result transport; the registration's `provider` and `model`
//! settings select the mapping-table row (`crates/analysis/src/providers/`) that builds the
//! submit request and names the status route. These tests drive the action through the HTTP
//! invocation door against stateful local provider stubs, so the assertions cover the wire each
//! dialect actually speaks and the document it writes — never the internals of the poll loop.
//!
//! The suite is serial for the same reason `video_contract.rs` is: the poll overrides are
//! process-global (plain `cargo test` shares one process across this binary's tests).
//!
//! The tenant's registration row is inserted directly (`http` is the test stub's origin; the
//! action's write rule keeps a real registration https-only, proved by `service_endpoint_*`).
//! The credential is the tenant's sealed `video_gen.token`; the stub — not a provider — receives
//! it, and no test response may ever carry it.

mod support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the destination and poll variables are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const VIDEO_URL: &str = "CONVEYOR_EXTERNAL_VIDEO_GEN_URL";
const POLL_BUDGET: &str = "CONVEYOR_VIDEO_POLL_BUDGET_MS";
const POLL_INTERVAL: &str = "CONVEYOR_VIDEO_POLL_INTERVAL_MS";
const TOKEN: &str = "video-token";

/// A 16-byte ISO-BMFF header: the `ftyp` box at bytes 4..8 is what a stored `video/mp4` is
/// verified by, so the stub answers footage-shaped bytes rather than arbitrary base64.
fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

/// How the stub answers the job it accepted.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Kling accepts and the first poll succeeds with a same-origin clip.
    Kling,
    /// Runway is pending on the first poll and succeeds on the second.
    RunwayTwoPolls,
    /// The job ends `failed`.
    Failed,
    /// The job succeeds, but the result declares a non-MP4 content type.
    NonMp4,
    /// The job succeeds with a result URL on another origin.
    CrossOrigin,
}

/// What the stub records about one call it received.
#[derive(Clone, Debug)]
struct Call {
    method: String,
    path: String,
    body: Option<Value>,
    auth: Option<String>,
}

struct Recorder {
    mode: Mode,
    base: Mutex<String>,
    foreign: Option<String>,
    calls: Mutex<Vec<Call>>,
    clip: Vec<u8>,
    polls: AtomicUsize,
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

fn json_response(value: Value) -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        value.to_string(),
    )
        .into_response()
}

fn bytes_response(content_type: &'static str, bytes: Vec<u8>) -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, content_type)],
        bytes,
    )
        .into_response()
}

/// The clip locator a succeeded status publish, per mode.
fn result_url(recorder: &Recorder) -> String {
    let base = recorder
        .base
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    match recorder.mode {
        Mode::NonMp4 => format!("{base}/not.mp4"),
        Mode::CrossOrigin => format!(
            "{}/clip.mp4",
            recorder
                .foreign
                .as_deref()
                .expect("the cross-origin mode names its other origin")
        ),
        _ => format!("{base}/clip.mp4"),
    }
}

/// One dispatcher for every dialect route: the paths are the mappings the test proves, and the
/// bodies are the providers' own answer shapes.
async fn dispatch(
    State(recorder): State<Arc<Recorder>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let path = uri.path().to_owned();
    let parsed = if body.is_empty() {
        None
    } else {
        serde_json::from_slice(&body).ok()
    };
    recorder
        .calls
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(Call {
            method: method.as_str().to_owned(),
            path: path.clone(),
            body: parsed,
            auth: bearer(&headers),
        });

    match (method.as_str(), path.as_str()) {
        ("POST", "/videos/text2video") => {
            json_response(json!({"data": {"task_id": "kling-job-1"}}))
        }
        ("GET", "/videos/text2video/kling-job-1") => match recorder.mode {
            Mode::Failed => json_response(json!({
                "data": {
                    "task_status": "failed",
                    "task_status_msg": "content policy refused this prompt",
                },
            })),
            _ => json_response(json!({
                "data": {
                    "task_status": "succeed",
                    "task_result": {"videos": [{"url": result_url(&recorder)}]},
                },
            })),
        },
        ("POST", "/models/veo-3:predictLongRunning") => {
            json_response(json!({"name": "models/veo-3/operations/op-1"}))
        }
        ("GET", "/models/veo-3/operations/op-1") => json_response(json!({
            "done": true,
            "response": {
                "generatedSamples": [{"video": {"uri": result_url(&recorder)}}],
            },
        })),
        ("POST", "/image_to_video") => json_response(json!({"id": "runway-job-1"})),
        ("GET", "/image_to_video/runway-job-1") => {
            let count = recorder.polls.fetch_add(1, Ordering::SeqCst) + 1;
            if count >= 2 {
                json_response(json!({
                    "status": "SUCCEEDED",
                    "output": [result_url(&recorder)],
                }))
            } else {
                json_response(json!({"status": "PENDING"}))
            }
        }
        ("GET", "/clip.mp4") => bytes_response("video/mp4", recorder.clip.clone()),
        ("GET", "/not.mp4") => bytes_response("text/plain", b"not a video".to_vec()),
        _ => (
            StatusCode::NOT_FOUND,
            [(header::CONTENT_TYPE, "application/json")],
            json!({"error": "the stub does not serve this path", "path": path}).to_string(),
        )
            .into_response(),
    }
}

/// The foreign origin the cross-origin mode points at; it must never be called.
struct Foreign {
    base: String,
    hits: Arc<AtomicUsize>,
}

impl Foreign {
    async fn start() -> Foreign {
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        let app = axum::Router::new().fallback(move || {
            let counter = counter.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                (StatusCode::OK, "the transport must never fetch this")
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the foreign stub");
        let base = format!("http://{}", listener.local_addr().expect("foreign addr"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Foreign { base, hits }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

/// A local, stateful provider stub.
struct Stub {
    base: String,
    recorder: Arc<Recorder>,
}

impl Stub {
    async fn start(mode: Mode, foreign: Option<String>) -> Stub {
        let recorder = Arc::new(Recorder {
            mode,
            base: Mutex::new(String::new()),
            foreign,
            calls: Mutex::new(Vec::new()),
            clip: tiny_mp4(),
            polls: AtomicUsize::new(0),
        });
        let app = axum::Router::new()
            .fallback(dispatch)
            .with_state(recorder.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the provider stub");
        let base = format!("http://{}", listener.local_addr().expect("stub addr"));
        *recorder
            .base
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = base.clone();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub { base, recorder }
    }

    fn calls(&self) -> Vec<Call> {
        self.recorder
            .calls
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn calls_for(&self, method: &str, path: &str) -> Vec<Call> {
        self.calls()
            .into_iter()
            .filter(|call| call.method == method && call.path == path)
            .collect()
    }

    fn clip(&self) -> &[u8] {
        &self.recorder.clip
    }
}

/// Register the tenant's canonical video_gen row: destination plus the top-level provider,
/// api_format and model the v2 contract defines.
async fn register(pg: &support::Pg, tenant: Uuid, base: &str, row: Value) {
    let provider = row.get("provider").and_then(Value::as_str);
    let model = row.get("model").and_then(Value::as_str);
    sqlx::query(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, provider, api_format, model)
         VALUES ($1, 'video_gen', $2, $3, '/v1/videos', $4)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                provider = excluded.provider,
                api_format = excluded.api_format,
                model = excluded.model,
                updated_at = now()",
    )
    .bind(tenant)
    .bind(base)
    .bind(provider)
    .bind(model)
    .execute(&pg.super_pool)
    .await
    .expect("register the video_gen destination");
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new(mode: Mode, settings: Value, foreign: Option<String>) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start(mode, foreign).await;
        register(&pg, seeded.tenant_id, &stub.base, settings).await;
        // The registration is the destination; the environment must not mask it.
        support::unset_env(VIDEO_URL);
        support::unset_env(POLL_BUDGET);
        support::set_env(POLL_INTERVAL, "10");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            stub,
            running,
        }
    }

    async fn seal_token(&self) {
        let mut tx = conveyor_store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            self.seeded.tenant,
            conveyor_actions::integrations::video::TOKEN_SECRET,
            TOKEN.as_bytes(),
            "tenant",
        )
        .await
        .expect("seal the video_gen token");
        tx.commit().await.expect("commit the video_gen token");
    }

    async fn invoke(&self, login: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke("media.generate_video", login, input, None, None, None)
            .await
    }
}

async fn document_count(pg: &support::Pg) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the document count")
}

/// @verify=M5A-SV-4.1 — the registration's dialect selects its request shape, not the generic v1
/// wire.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn kling_and_veo_submit_their_own_request_shape() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new(
        Mode::Kling,
        json!({"provider": "kling", "model": "kling-v2"}),
        None,
    )
    .await;
    fixture.seal_token().await;

    let (status, body) = fixture
        .invoke(
            "dev:alice",
            json!({"prompt": "a wave breaking in slow motion", "duration_seconds": 4}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["provider_job_id"], "kling-job-1", "{body}");
    assert_eq!(body["output"]["status"], "succeeded", "{body}");

    // Kling's own submit path and body, built from the registration's model.
    let submits = fixture.stub.calls_for("POST", "/videos/text2video");
    assert_eq!(submits.len(), 1, "{:?}", fixture.stub.calls());
    let submitted = submits[0].body.as_ref().expect("the submit body");
    assert_eq!(submitted["model_name"], "kling-v2", "{submitted}");
    assert_eq!(
        submitted["prompt"], "a wave breaking in slow motion",
        "{submitted}"
    );
    assert_eq!(
        submitted["duration"], "4",
        "Kling's mapping sends the duration as a string: {submitted}"
    );
    assert_eq!(
        submits[0].auth.as_deref(),
        Some("Bearer video-token"),
        "the submit leg carries the tenant's sealed key"
    );
    assert_eq!(
        fixture
            .stub
            .calls_for("GET", "/videos/text2video/kling-job-1")
            .len(),
        1,
        "the poll leg uses Kling's own status path"
    );
    assert!(
        fixture.stub.calls_for("POST", "/v1/videos").is_empty(),
        "a dialected registration must not use the generic v1 shape"
    );
    assert_eq!(
        document_count(&fixture.pg).await,
        1,
        "one clip, one document"
    );
    assert!(
        !body.to_string().contains(TOKEN),
        "the response must never echo the credential: {body}"
    );

    // The same tenant re-registers as Veo; the next invocation changes shape with no code change.
    register(
        &fixture.pg,
        fixture.seeded.tenant_id,
        &fixture.stub.base,
        json!({"provider": "veo", "model": "veo-3"}),
    )
    .await;
    let (status, body) = fixture
        .invoke("dev:alice", json!({"prompt": "a lighthouse in a storm"}))
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["provider_job_id"], "models/veo-3/operations/op-1",
        "{body}"
    );

    let veo = fixture
        .stub
        .calls_for("POST", "/models/veo-3:predictLongRunning");
    assert_eq!(veo.len(), 1, "{:?}", fixture.stub.calls());
    let submitted = veo[0].body.as_ref().expect("the Veo submit body");
    assert_eq!(
        submitted["instances"][0]["prompt"], "a lighthouse in a storm",
        "{submitted}"
    );
    assert_eq!(submitted["parameters"]["sampleCount"], 1, "{submitted}");
    assert_eq!(
        fixture
            .stub
            .calls_for("GET", "/models/veo-3/operations/op-1")
            .len(),
        1,
        "Veo polls its operation by name"
    );
    assert_eq!(
        document_count(&fixture.pg).await,
        2,
        "a second clip, a second document"
    );

    support::unset_env(VIDEO_URL);
    support::unset_env(POLL_INTERVAL);
}

/// @verify=M5A-SV-4.2 — a succeeded poll stores one verified clip and reports the job and polls.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_succeeded_poll_stores_the_clip() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new(
        Mode::RunwayTwoPolls,
        json!({"provider": "runway", "model": "gen-3"}),
        None,
    )
    .await;
    fixture.seal_token().await;

    let (status, body) = fixture
        .invoke(
            "dev:alice",
            json!({"prompt": "a heron over a canal", "duration_seconds": 5}),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["provider_job_id"], "runway-job-1", "{body}");
    assert_eq!(body["output"]["polls"], 2, "{body}");
    assert_eq!(body["output"]["status"], "succeeded", "{body}");
    assert_eq!(body["output"]["content_type"], "video/mp4", "{body}");
    assert_eq!(
        body["output"]["size_bytes"],
        json!(fixture.stub.clip().len() as i64),
        "{body}"
    );

    // The result fetch is same-origin and carries the sealed key like the other legs.
    let fetches = fixture.stub.calls_for("GET", "/clip.mp4");
    assert_eq!(fetches.len(), 1, "{:?}", fixture.stub.calls());
    assert_eq!(fetches[0].auth.as_deref(), Some("Bearer video-token"));

    // The document row: the tenant's active document, the decoded size and the provider job.
    #[derive(sqlx::FromRow)]
    struct Row {
        tenant_id: Uuid,
        kind: String,
        title: String,
        status: String,
        object_key: Option<String>,
        meta: Value,
    }
    let rows: Vec<Row> =
        sqlx::query_as("SELECT tenant_id, kind, title, status, object_key, meta FROM document")
            .fetch_all(&fixture.pg.super_pool)
            .await
            .expect("the document rows");
    assert_eq!(rows.len(), 1, "one generated clip, one document");
    let row = &rows[0];
    assert_eq!(row.tenant_id, fixture.seeded.tenant_id, "the tenant's row");
    assert_eq!(row.kind, "document");
    assert_eq!(row.title, "Generated video");
    assert_eq!(row.status, "active");
    assert_eq!(row.meta["content_type"], "video/mp4");
    assert_eq!(row.meta["provider_job_id"], "runway-job-1");
    assert_eq!(row.meta["dialect"], "runway");
    assert_eq!(
        row.meta["size_bytes"].as_i64(),
        Some(fixture.stub.clip().len() as i64)
    );

    let key = row.object_key.as_deref().expect("the row addresses bytes");
    let objects = conveyor_actions::integrations::objects::Objects::from_env()
        .expect("the test object backend");
    let stored = objects.get(key).await.expect("the stored bytes");
    assert_eq!(
        &stored[..],
        fixture.stub.clip(),
        "the stored bytes are the provider's clip"
    );
    assert!(
        !body.to_string().contains(TOKEN),
        "the response must never echo the credential: {body}"
    );

    support::unset_env(VIDEO_URL);
    support::unset_env(POLL_INTERVAL);
}

/// @verify=M5A-SV-4.3 — a failed job, a non-MP4 type and a cross-origin result are each a typed
/// upstream failure, and nothing is stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_job_and_a_cross_origin_result_are_typed() {
    let _serial = SERIAL.lock().await;

    // (a) the provider ends the job without a result.
    let failed = Fixture::new(
        Mode::Failed,
        json!({"provider": "kling", "model": "kling-v2"}),
        None,
    )
    .await;
    failed.seal_token().await;
    let (status, body) = failed
        .invoke("dev:alice", json!({"prompt": "a wave"}))
        .await;
    assert_eq!(status, 502, "{body}");
    assert_eq!(body["type"], "action-upstream-failed", "{body}");
    assert_eq!(
        document_count(&failed.pg).await,
        0,
        "a failed job stores nothing"
    );
    assert!(
        !body.to_string().contains("content policy"),
        "the provider's error text is not echoed: {body}"
    );
    assert!(!body.to_string().contains(TOKEN), "{body}");

    // (b) the job succeeds but the bytes are declared as another type.
    let non_mp4 = Fixture::new(
        Mode::NonMp4,
        json!({"provider": "kling", "model": "kling-v2"}),
        None,
    )
    .await;
    non_mp4.seal_token().await;
    let (status, body) = non_mp4
        .invoke("dev:alice", json!({"prompt": "a wave"}))
        .await;
    assert_eq!(status, 502, "{body}");
    assert_eq!(body["type"], "action-upstream-failed", "{body}");
    assert_eq!(
        document_count(&non_mp4.pg).await,
        0,
        "a non-MP4 type stores nothing"
    );

    // (c) the locator is on another origin: the transport refuses rather than fetching it.
    let foreign = Foreign::start().await;
    let cross = Fixture::new(
        Mode::CrossOrigin,
        json!({"provider": "kling", "model": "kling-v2"}),
        Some(foreign.base.clone()),
    )
    .await;
    cross.seal_token().await;
    let (status, body) = cross.invoke("dev:alice", json!({"prompt": "a wave"})).await;
    assert_eq!(status, 502, "{body}");
    assert_eq!(body["type"], "action-upstream-failed", "{body}");
    assert_eq!(
        foreign.hits(),
        0,
        "a cross-origin result URL is never fetched"
    );
    assert_eq!(
        document_count(&cross.pg).await,
        0,
        "a cross-origin result stores nothing"
    );

    support::unset_env(VIDEO_URL);
    support::unset_env(POLL_INTERVAL);
}

/// @verify=M5A-SV-4.4 — an unknown dialect is refused before any call, and one tenant's
/// registration and key are never used for another.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_dialect_is_refused_before_the_call() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new(
        Mode::Kling,
        json!({"provider": "midjourney", "model": "v7"}),
        None,
    )
    .await;
    fixture.seal_token().await;

    let (status, body) = fixture
        .invoke("dev:alice", json!({"prompt": "a wave"}))
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors.iter().any(|error| {
            error["field"] == "provider"
                && error["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("midjourney"))
        }),
        "the refusal names the dialect field and the unknown value: {body}"
    );
    assert_eq!(
        fixture.stub.calls().len(),
        0,
        "an unknown dialect sends no request"
    );
    assert_eq!(document_count(&fixture.pg).await, 0, "nothing is stored");

    // Tenant B has no registration and no key. It must not see tenant A's row, and the
    // environment is unset, so the only truthful answer is the typed unconfigured refusal.
    support::seed(&fixture.pg, "dev-b", "bob", "Bob").await;
    let (status, body) = fixture.invoke("dev:bob", json!({"prompt": "a wave"})).await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "action-service-unconfigured", "{body}");
    assert_eq!(
        fixture.stub.calls().len(),
        0,
        "tenant B never used tenant A's destination or key"
    );
    assert!(
        !body.to_string().contains(TOKEN),
        "the refusal must never echo tenant A's credential: {body}"
    );

    support::unset_env(VIDEO_URL);
    support::unset_env(POLL_INTERVAL);
}
