//! S10 (#1725) — `media.generate_video` over the generic v1 video-provider contract.
//!
//! The action is a transport, not a declared external action: it submits a job, polls it under a
//! bounded budget and stores the clip. These tests drive it through the HTTP invocation door
//! against a stateful local provider stub, so the assertions cover the wire the transport speaks
//! and the document it writes, not the internals of the poll loop.
//!
//! The suite is serial for the same reason `media_discovery_tools.rs` is:
//! `CONVEYOR_EXTERNAL_VIDEO_GEN_URL` and the two poll overrides are process-global (plain
//! `cargo test` shares one process across this binary's tests).
//!
//! The credential: the tenant seals `video_gen.token`; the transport sends it as the bearer on
//! both legs, and the stub — not a provider — is what receives it here.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use axum::http::{HeaderMap, Uri};
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the destination and poll variables are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const VIDEO_URL: &str = "CONVEYOR_EXTERNAL_VIDEO_GEN_URL";
const POLL_BUDGET: &str = "CONVEYOR_VIDEO_POLL_BUDGET_MS";
const POLL_INTERVAL: &str = "CONVEYOR_VIDEO_POLL_INTERVAL_MS";
const JOB_ID: &str = "job-1";

/// A 16-byte ISO-BMFF header: the `ftyp` box at bytes 4..8 is what a stored `video/mp4` is
/// verified by, so the stub has to answer footage-shaped bytes rather than arbitrary base64.
fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// How the stub answers polls.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The first poll answers pending; the second answers succeeded with the clip.
    SucceedOnSecondPoll,
    /// Every poll answers pending, so the action's own budget is the only way out.
    AlwaysPending,
}

/// What the stub records about the calls it received.
struct Recorder {
    mode: Mode,
    clip: Vec<u8>,
    submits: AtomicUsize,
    polls: AtomicUsize,
    submit_paths: Mutex<Vec<String>>,
    poll_paths: Mutex<Vec<String>>,
    submit_auth: Mutex<Option<String>>,
    poll_auths: Mutex<Vec<Option<String>>>,
    submit_body: Mutex<Option<Value>>,
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// `POST /v1/videos` — accept the job and answer the provider's `{id, status}`.
async fn submit(
    State(recorder): State<Arc<Recorder>>,
    headers: HeaderMap,
    uri: Uri,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    recorder.submits.fetch_add(1, Ordering::SeqCst);
    recorder
        .submit_paths
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(uri.path().to_owned());
    *recorder
        .submit_auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = bearer(&headers);
    *recorder
        .submit_body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some(body);
    axum::Json(json!({"id": JOB_ID, "status": "pending"}))
}

/// `GET /v1/videos/{id}` — pending, then the clip (or pending forever in `AlwaysPending`).
async fn poll(
    State(recorder): State<Arc<Recorder>>,
    headers: HeaderMap,
    uri: Uri,
) -> axum::Json<Value> {
    let count = recorder.polls.fetch_add(1, Ordering::SeqCst) + 1;
    recorder
        .poll_paths
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(uri.path().to_owned());
    recorder
        .poll_auths
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(bearer(&headers));
    match recorder.mode {
        Mode::SucceedOnSecondPoll if count >= 2 => axum::Json(json!({
            "id": JOB_ID,
            "status": "succeeded",
            "content_type": "video/mp4",
            "result_base64": base64(&recorder.clip),
        })),
        _ => axum::Json(json!({"id": JOB_ID, "status": "pending"})),
    }
}

/// A local, stateful video-provider stub.
struct Stub {
    base: String,
    recorder: Arc<Recorder>,
}

impl Stub {
    async fn start(mode: Mode) -> Stub {
        let recorder = Arc::new(Recorder {
            mode,
            clip: tiny_mp4(),
            submits: AtomicUsize::new(0),
            polls: AtomicUsize::new(0),
            submit_paths: Mutex::new(Vec::new()),
            poll_paths: Mutex::new(Vec::new()),
            submit_auth: Mutex::new(None),
            poll_auths: Mutex::new(Vec::new()),
            submit_body: Mutex::new(None),
        });
        let app = axum::Router::new()
            .route("/v1/videos", axum::routing::post(submit))
            .route("/v1/videos/{id}", axum::routing::get(poll))
            .with_state(recorder.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the video stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            recorder,
        }
    }

    fn clip(&self) -> &[u8] {
        &self.recorder.clip
    }

    fn submit_paths(&self) -> Vec<String> {
        self.recorder
            .submit_paths
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn poll_paths(&self) -> Vec<String> {
        self.recorder
            .poll_paths
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn submit_auth(&self) -> Option<String> {
        self.recorder
            .submit_auth
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn poll_auths(&self) -> Vec<Option<String>> {
        self.recorder
            .poll_auths
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn submit_body(&self) -> Value {
        self.recorder
            .submit_body
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
            .unwrap_or(Value::Null)
    }

    fn submits(&self) -> usize {
        self.recorder.submits.load(Ordering::SeqCst)
    }

    fn polls(&self) -> usize {
        self.recorder.polls.load(Ordering::SeqCst)
    }
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new(mode: Mode) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start(mode).await;
        // The canonical tenant row is the only destination; the deployment environment has no
        // leg for video_gen.
        sqlx::query(
            "INSERT INTO tenant_service_endpoint
                (tenant_id, service, destination_url, api_format)
             VALUES ($1, 'video_gen', $2, '/v1/videos')
             ON CONFLICT (tenant_id, service) DO UPDATE
                SET destination_url = excluded.destination_url,
                    provider = NULL,
                    api_format = excluded.api_format,
                    model = NULL",
        )
        .bind(seeded.tenant_id)
        .bind(&stub.base)
        .execute(&pg.super_pool)
        .await
        .expect("register the video_gen destination row");
        support::unset_env(VIDEO_URL);
        // The happy path uses the default budget at a fast test cadence; the timeout test
        // lowers the budget itself.
        support::unset_env(POLL_BUDGET);
        support::set_env(POLL_INTERVAL, "25");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            stub,
            running,
        }
    }

    async fn invoke(&self, input: Value) -> (u16, Value) {
        self.running
            .invoke("media.generate_video", "dev:alice", input, None, None, None)
            .await
    }

    /// Seal the tenant's `video_gen.token` — the bearer both legs must carry.
    async fn seal_token(&self) {
        let mut tx = conveyor_store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            self.seeded.tenant,
            conveyor_actions::integrations::video::TOKEN_SECRET,
            b"video-token",
            "tenant",
        )
        .await
        .expect("seal the video_gen token");
        tx.commit().await.expect("commit the video_gen token");
    }
}

/// The submit leg and the poll leg reach the generic v1 paths, both carry the sealed bearer, and
/// the succeeded clip is stored as the tenant's `video/mp4` document.
/// @verify=M5A-SV-5.2 — the generic stub contract is the only verdict; the live leg is blocked
/// with the tool-estate spec §8 measurement (no local video service, no provider designated).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_submit_and_two_polls_store_the_clip() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new(Mode::SucceedOnSecondPoll).await;
    fixture.seal_token().await;

    let (status, body) = fixture
        .invoke(json!({
            "prompt": "a wave breaking in slow motion",
            "duration_seconds": 4,
            "aspect_ratio": "16:9",
            "model": "generic-video-1"
        }))
        .await;
    assert_eq!(status, 200, "{body}");

    // The wire: one submit, then two polls of the job the submit named.
    assert_eq!(
        fixture.stub.submit_paths(),
        vec!["/v1/videos".to_owned()],
        "the submit leg reaches the generic v1 path"
    );
    let poll_path = format!("/v1/videos/{JOB_ID}");
    assert_eq!(
        fixture.stub.poll_paths(),
        vec![poll_path.clone(), poll_path],
        "each poll addresses the submitted job"
    );

    // The submit body carries only what the caller supplied.
    let submitted = fixture.stub.submit_body();
    assert_eq!(
        submitted["prompt"], "a wave breaking in slow motion",
        "{submitted}"
    );
    assert_eq!(submitted["duration_seconds"], 4, "{submitted}");
    assert_eq!(submitted["aspect_ratio"], "16:9", "{submitted}");
    assert_eq!(submitted["model"], "generic-video-1", "{submitted}");
    assert!(
        submitted.get("source_document_id").is_none(),
        "an absent source document is not sent as null: {submitted}"
    );

    // Both legs carry the tenant's sealed bearer.
    assert_eq!(
        fixture.stub.submit_auth().as_deref(),
        Some("Bearer video-token"),
        "the submit leg sends the sealed video_gen.token"
    );
    let poll_auths = fixture.stub.poll_auths();
    assert_eq!(poll_auths.len(), 2, "two polls");
    for auth in &poll_auths {
        assert_eq!(
            auth.as_deref(),
            Some("Bearer video-token"),
            "every poll leg sends the sealed video_gen.token"
        );
    }

    // The action's answer describes the stored document and the job it came from.
    assert_eq!(body["output"]["status"], "succeeded", "{body}");
    assert_eq!(body["output"]["provider_job_id"], JOB_ID, "{body}");
    assert_eq!(body["output"]["polls"], 2, "{body}");
    assert_eq!(body["output"]["content_type"], "video/mp4", "{body}");
    assert_eq!(
        body["output"]["size_bytes"],
        json!(fixture.stub.clip().len() as i64),
        "{body}"
    );

    // The document row: the tenant's, an active `document`, with the decoded size and the job.
    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        tenant_id: Uuid,
        kind: String,
        title: String,
        status: String,
        object_key: Option<String>,
        meta: Value,
    }
    let rows: Vec<Row> =
        sqlx::query_as("SELECT id, tenant_id, kind, title, status, object_key, meta FROM document")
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
    assert_eq!(
        row.meta["size_bytes"].as_i64(),
        Some(fixture.stub.clip().len() as i64),
        "the meta records the decoded length, not the base64 length"
    );
    assert_eq!(row.meta["provider_job_id"], JOB_ID);
    assert_eq!(row.meta["category"], "generated-video");
    assert_eq!(
        body["output"]["document_id"].as_str(),
        Some(row.id.to_string().as_str()),
        "the caller is given the document, not the base64"
    );

    let key = row.object_key.as_deref().expect("the row addresses bytes");
    let objects = conveyor_actions::integrations::objects::Objects::from_env()
        .expect("the test object backend");
    let stored = objects.get(key).await.expect("the stored bytes");
    assert_eq!(
        &stored[..],
        fixture.stub.clip(),
        "the bytes the row addresses are the provider's clip"
    );
}

/// An always-pending provider is bounded by the action's own poll budget: the typed 504 timeout,
/// and nothing stored (the transaction rolls back).
// The 200 ms budget was consumed by `submit` before the first poll under load (measured
// 2026-12-10, main 75fd451e); the timeout invariant is asserted here, and the poll-provenance
// claim is its own test so neither depends on wall-clock headroom.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_exhausted_poll_budget_is_the_typed_timeout() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new(Mode::AlwaysPending).await;
    fixture.seal_token().await;
    support::set_env(POLL_BUDGET, "1000");
    support::set_env(POLL_INTERVAL, "10");

    let (status, body) = fixture.invoke(json!({"prompt": "an endless wave"})).await;
    assert_eq!(status, 504, "{body}");
    assert_eq!(body["type"], "action-timeout", "{body}");
    assert_eq!(fixture.stub.submits(), 1, "the job was submitted once");

    let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("the document count");
    assert_eq!(documents, 0, "a timeout stores nothing");

    support::unset_env(POLL_BUDGET);
    support::unset_env(POLL_INTERVAL);
    support::unset_env(VIDEO_URL);
}

/// An always-pending provider is polled before the budget expires: the timeout is budget
/// exhaustion, not a refusal before the backend is ever contacted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_always_pending_provider_is_polled_before_the_budget_expires() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new(Mode::AlwaysPending).await;
    fixture.seal_token().await;
    support::set_env(POLL_BUDGET, "1000");
    support::set_env(POLL_INTERVAL, "10");

    let (status, body) = fixture.invoke(json!({"prompt": "an endless wave"})).await;
    assert_eq!(status, 504, "{body}");
    assert_eq!(body["type"], "action-timeout", "{body}");
    assert_eq!(fixture.stub.submits(), 1, "the job was submitted once");
    assert!(
        fixture.stub.polls() >= 1,
        "the budget was spent polling, not refused before the backend"
    );

    let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("the document count");
    assert_eq!(documents, 0, "a timeout stores nothing");

    support::unset_env(POLL_BUDGET);
    support::unset_env(POLL_INTERVAL);
    support::unset_env(VIDEO_URL);
}
