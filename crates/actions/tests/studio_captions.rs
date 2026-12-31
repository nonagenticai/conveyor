//! #1749 M5V — the CaptionEditor's two actions (`docs/plans/merqi/M5V/video-editor-design.md`
//! §5.2 rows 16–17; both were the named limitation on PR #2155).
//!
//! `studio.caption_transcribe` uploads one media-bin document to the tenant's registered ASR
//! destination, carrying the tenant's sealed `asr.token`, and stores the host's timestamped
//! segments (words included) as one `category = 'caption'` document; no credential reaches a
//! response, an event or a recorded response. `studio.caption_update` replaces one caption
//! track's cue list as exactly one ordinary timeline revision with the apply path's derived
//! duration floor; a stale `expected_version` is the same `409 version_mismatch` with a
//! `studio.conflict/1` body that `studio.timeline_apply` answers, and a malformed cue or an
//! unknown track is a typed 422 that writes nothing.
//!
//! `cargo test -p conveyor-actions --test studio_captions -- --nocapture`.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::{begin_scoped, secret};
use serde_json::{Value, json};
use uuid::Uuid;

/// The credential the tenant seals under `asr.token`; long enough to be found in any leak.
const ASR_TOKEN: &str = "asr-token-c4a9e17b";

/// A two-second silent WAV (the store's `audio/wav` check reads RIFF/WAVE).
fn wav() -> Vec<u8> {
    // Two seconds of silence at the byte rate below.
    const DATA: u32 = 96_000;
    let mut bytes = Vec::with_capacity(44 + DATA as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + DATA).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&48_000u32.to_le_bytes()); // byte rate
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&DATA.to_le_bytes());
    bytes.resize(44 + DATA as usize, 0);
    bytes
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

fn tenant_header(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-tenant-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// What the ASR stub recorded.
#[derive(Default)]
struct Recorder {
    hits: AtomicUsize,
    auth: Mutex<Option<String>>,
    tenant: Mutex<Option<String>>,
    body: Mutex<Vec<u8>>,
    /// Every route the stub saw, in order (`POST /api/transcribe`, `POST /v1/jobs`, …).
    paths: Mutex<Vec<String>>,
    /// The JSON body of the last job submission.
    job_input: Mutex<Value>,
    /// The auth header on the job legs.
    job_auth: Mutex<Option<String>>,
    /// The `X-Tenant-Id` header on the job legs.
    job_tenant: Mutex<Option<String>>,
}

impl Recorder {
    fn lock_auth(&self) -> Option<String> {
        self.auth
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn lock_job_auth(&self) -> Option<String> {
        self.job_auth
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn lock_job_tenant(&self) -> Option<String> {
        self.job_tenant
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn lock_job_input(&self) -> Value {
        self.job_input
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn paths(&self) -> Vec<String> {
        self.paths
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

/// Which surface the ASR stub mounts: the word-timing sync route alone (a BYO vendor / no job
/// surface), the async job surface beside it, or the job surface answering its unconfigured
/// refusal (`503 jobs_not_configured`).
enum Surface {
    SyncOnly,
    Jobs,
    JobsDisabled,
}

/// The ASR host's `/api/transcribe` route and optional `/v1/jobs` surface behind one local stub.
struct Asr {
    base: String,
    recorder: Arc<Recorder>,
    task: tokio::task::JoinHandle<()>,
}

impl Asr {
    async fn start() -> Asr {
        Self::start_with(Surface::SyncOnly).await
    }

    async fn start_with_jobs() -> Asr {
        Self::start_with(Surface::Jobs).await
    }

    async fn start_jobs_disabled() -> Asr {
        Self::start_with(Surface::JobsDisabled).await
    }

    async fn start_with(surface: Surface) -> Asr {
        let recorder = Arc::new(Recorder::default());
        let app = axum::Router::new().route("/api/transcribe", axum::routing::post(transcribe));
        let app = match surface {
            Surface::SyncOnly => app,
            Surface::Jobs => app
                .route("/v1/jobs", axum::routing::post(job_create))
                .route("/v1/jobs/{id}", axum::routing::get(job_get)),
            Surface::JobsDisabled => app.route("/v1/jobs", axum::routing::post(job_disabled)),
        }
        .with_state(recorder.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the ASR stub");
        let addr = listener.local_addr().expect("ASR stub address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Asr {
            base: format!("http://{addr}"),
            recorder,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.recorder.hits.load(Ordering::SeqCst)
    }
}

impl Drop for Asr {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// The estate host's `TranscriptionResponse`, segments and words, as the sync route answers and
/// as an async transcription job stores it.
fn rich_transcript() -> Value {
    json!({
        "backend": "whisper-rs",
        "model": "large-v3",
        "language": "en",
        "duration": 2.0,
        "text": " Hello world.",
        "segments": [{
            "id": 0,
            "start": 0.0,
            "end": 1.5,
            "text": " Hello world.",
            "words": [
                {"start": 0.0, "end": 0.4, "word": " Hello", "probability": 0.9},
                {"start": 0.4, "end": 1.5, "word": " world.", "probability": 0.9},
            ],
        }],
    })
}

/// `POST /api/transcribe` — the estate host's `TranscriptionResponse`, segments and words.
async fn transcribe(
    State(recorder): State<Arc<Recorder>>,
    headers: HeaderMap,
    bytes: Bytes,
) -> axum::Json<Value> {
    recorder
        .paths
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push("POST /api/transcribe".to_owned());
    recorder.hits.fetch_add(1, Ordering::SeqCst);
    *recorder
        .auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = bearer(&headers);
    *recorder
        .tenant
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = tenant_header(&headers);
    *recorder
        .body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = bytes.to_vec();
    axum::Json(rich_transcript())
}

/// `POST /v1/jobs` — the host queues a transcription job and answers `202 {id, kind, status}`.
async fn job_create(
    State(recorder): State<Arc<Recorder>>,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> impl axum::response::IntoResponse {
    recorder
        .paths
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push("POST /v1/jobs".to_owned());
    *recorder
        .job_input
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = body;
    *recorder
        .job_auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = bearer(&headers);
    *recorder
        .job_tenant
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = tenant_header(&headers);
    (
        axum::http::StatusCode::ACCEPTED,
        axum::Json(json!({
            "id": "job-caption-1",
            "kind": "transcription",
            "status": "queued",
        })),
    )
}

/// `GET /v1/jobs/{id}` — a terminal row whose stored answer is the rich `TranscriptionResponse`.
async fn job_get(
    State(recorder): State<Arc<Recorder>>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> axum::Json<Value> {
    recorder
        .paths
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(format!("GET /v1/jobs/{id}"));
    let stored = json!({
        "status": 200,
        "content_type": "application/json",
        "body_base64": base64(rich_transcript().to_string().as_bytes()),
    });
    axum::Json(json!({
        "id": id,
        "kind": "transcription",
        "status": "succeeded",
        "result": stored,
    }))
}

/// `POST /v1/jobs` on a host with the job surface disabled (`JOBS_DATABASE_URL` unset).
async fn job_disabled(
    State(recorder): State<Arc<Recorder>>,
    headers: HeaderMap,
) -> impl axum::response::IntoResponse {
    recorder
        .paths
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push("POST /v1/jobs".to_owned());
    *recorder
        .job_auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = bearer(&headers);
    *recorder
        .job_tenant
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = tenant_header(&headers);
    (
        axum::http::StatusCode::SERVICE_UNAVAILABLE,
        axum::Json(json!({
            "error": {"code": "jobs_not_configured", "message": "async jobs are disabled"},
        })),
    )
}

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    bob: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
    asr: Asr,
}

async fn fixture() -> Fixture {
    fixture_with(Asr::start().await).await
}

async fn fixture_with(asr: Asr) -> Fixture {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'M5V', 'M5V') RETURNING id",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let board_id: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    let list_id: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(board_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the lane");
    Fixture {
        pg,
        alice,
        bob,
        board_id,
        list_id,
        asr,
    }
}

impl Fixture {
    /// Register the tenant's `asr` destination at the stub. The registry's `https` invariant is
    /// dropped for the loopback row only, exactly as `studio_generate.rs` does: the property
    /// under test is that the tenant's registered row (and only it) is the destination dialled.
    async fn register_asr(&self) {
        sqlx::query(
            "ALTER TABLE tenant_service_endpoint
             DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
        )
        .execute(&self.pg.super_pool)
        .await
        .expect("drop the https-only shape for the loopback stub row");
        sqlx::query(
            "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
             VALUES ($1, 'asr', $2)
             ON CONFLICT (tenant_id, service) DO UPDATE
                SET destination_url = excluded.destination_url",
        )
        .bind(self.alice.tenant_id)
        .bind(&self.asr.base)
        .execute(&self.pg.super_pool)
        .await
        .expect("register the tenant's asr destination");
    }

    /// Seal the tenant's `asr.token`.
    async fn seal_asr_token(&self) {
        let mut tx = begin_scoped(&self.pg.runtime, self.alice.tenant)
            .await
            .expect("scope the secret write");
        secret::create_secret_tx(
            &mut tx,
            self.alice.tenant,
            "asr.token",
            ASR_TOKEN.as_bytes(),
            "tenant",
        )
        .await
        .expect("seal the credential");
        tx.commit().await.expect("commit the credential");
    }

    async fn invoke(
        &self,
        actor: &support::Seeded,
        action: &str,
        input: Value,
    ) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            actor.tenant,
            InvokeRequest {
                credential_alias: None,
                action: action.to_owned(),
                input,
                precondition: None,
                idempotency_key: None,
                approval_id: None,
                actor_id: actor.user_id,
                actor_kind: "user".to_owned(),
                role: Role::Admin,
                policy: Default::default(),
                authority: Authority::Role,
                request_id: Some(format!("rid-{action}")),
                trace_id: Some(format!("trace-{action}")),
                depth: 0,
                app_key: "conveyor-test".to_owned(),
                usage: None,
            },
        )
        .await
    }
}

/// Every recorded response and every emitted event, as text.
async fn recorded_text(pg: &support::Pg, tenant: conveyor_domain::TenantId) -> String {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the records");
    let responses: Vec<(Option<Value>,)> =
        sqlx::query_as("SELECT response FROM idempotency_key WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_all(&mut *tx)
            .await
            .expect("read the recorded responses");
    let events: Vec<(Value,)> = sqlx::query_as("SELECT payload FROM event WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_all(&mut *tx)
        .await
        .expect("read the events");
    tx.commit().await.expect("commit the record read");
    let mut text = String::new();
    for (response,) in responses {
        text.push_str(&response.map(|value| value.to_string()).unwrap_or_default());
    }
    for (payload,) in events {
        text.push_str(&payload.to_string());
    }
    text
}

/// The revision rows for one document: `(seq, label)`, ascending.
async fn revision_rows(fx: &Fixture, document_id: Uuid) -> Vec<(i32, String)> {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision read");
    let rows: Vec<(i32, String)> = sqlx::query_as(
        "SELECT seq, label FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2
          ORDER BY seq",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the revisions");
    tx.commit().await.expect("commit the revision read");
    rows
}

/// A valid cue as the timeline declares it (§4.4).
fn cue(id: &str, start: u64, end: u64) -> Value {
    json!({
        "id": id,
        "start_ticks": start,
        "end_ticks": end,
        "text": "A finished cut needs one record.",
        "words": [
            {"text": "A", "start_ticks": start, "end_ticks": start + 9_000},
            {"text": "record.", "start_ticks": start + 9_000, "end_ticks": end},
        ],
        "style": {
            "font": "Inter",
            "size_pt": 48.0,
            "color": "#FFFFFF",
            "background": "#00000099",
            "position": "bottom",
            "max_chars_per_line": 42,
        },
    })
}

/// The tenant-service half of the M5V.8 scenario (the id binds `studio_generate.rs`): the
/// transcription dials the tenant's registered
/// `asr` destination with the sealed `asr.token`, stores the cues as a caption document, and
/// leaves the credential in no response, event or recorded response.
// @verify=CAPTION-ASYNC.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn transcription_uses_the_tenants_asr_destination_and_stores_the_cues() {
    // The tenant row is the only destination: the environment fallback must not win.
    support::unset_env("CONVEYOR_EXTERNAL_ASR_URL");
    let fx = fixture().await;
    fx.register_asr().await;
    fx.seal_asr_token().await;

    let source = fx
        .invoke(
            &fx.alice,
            "documents.create",
            json!({
                "title": "Narration take one",
                "content_type": "audio/wav",
                "content_base64": base64(&wav()),
            }),
        )
        .await
        .expect("documents.create succeeds");
    assert_eq!(source.status, 201, "{:?}", source.body);
    let media_id = source.body["output"]["id"]
        .as_str()
        .expect("the media document id")
        .parse::<Uuid>()
        .expect("a uuid");

    let transcribed = fx
        .invoke(
            &fx.alice,
            "studio.caption_transcribe",
            json!({
                "media_document_id": media_id,
                "language": "en",
                "word_timing": true,
            }),
        )
        .await
        .expect("studio.caption_transcribe succeeds");
    assert_eq!(transcribed.status, 201, "{:?}", transcribed.body);
    assert_eq!(fx.asr.hits(), 1, "exactly one transcription");
    assert_eq!(
        crate::studio_ledger::media_purchases(&fx.pg, fx.alice.tenant_id).await,
        [("asr".to_owned(), "second".to_owned(), Some(2.0))],
        "the transcription is ledgered by the media's length"
    );
    assert_eq!(
        fx.asr.recorder.paths(),
        vec!["POST /api/transcribe".to_owned()],
        "a destination with no /v1/jobs route (404) falls back to the word-timing sync route"
    );

    // The tenant's sealed credential, in both headers the licence gate reads.
    assert_eq!(
        fx.asr.recorder.lock_auth(),
        Some(format!("Bearer {ASR_TOKEN}")),
        "the transcription carries the tenant's sealed asr.token"
    );
    assert_eq!(
        fx.asr
            .recorder
            .tenant
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone(),
        Some(format!("Bearer {ASR_TOKEN}")),
        "the licence gate reads X-Tenant-Id first"
    );
    // The document's bytes and the closed form fields are the multipart the host mounts.
    let sent = fx
        .asr
        .recorder
        .body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    for expected in [
        b"name=\"file\"".as_slice(),
        b"RIFF".as_slice(),
        b"name=\"language\"".as_slice(),
        b"name=\"word_timestamps\"".as_slice(),
        b"true".as_slice(),
    ] {
        assert!(
            sent.windows(expected.len())
                .any(|window| window == expected),
            "the multipart body lacks {:?}: {}",
            String::from_utf8_lossy(expected),
            String::from_utf8_lossy(&sent)
        );
    }

    // The cues: seconds mapped to 90 kHz ticks, words trimmed and timed inside the cue.
    let cues = transcribed.body["output"]["cues"]
        .as_array()
        .expect("the cue array");
    assert_eq!(cues.len(), 1, "{:?}", transcribed.body);
    assert_eq!(cues[0]["start_ticks"], json!(0));
    assert_eq!(cues[0]["end_ticks"], json!(135_000));
    assert_eq!(cues[0]["text"], json!("Hello world."));
    assert_eq!(cues[0]["words"][0]["text"], json!("Hello"));
    assert_eq!(cues[0]["words"][0]["start_ticks"], json!(0));
    assert_eq!(cues[0]["words"][0]["end_ticks"], json!(36_000));
    assert_eq!(cues[0]["words"][1]["text"], json!("world."));
    assert_eq!(cues[0]["words"][1]["end_ticks"], json!(135_000));

    // The cues are stored as one caption document beside the media they came from.
    let document_id = transcribed.body["output"]["document_id"]
        .as_str()
        .expect("the caption document id")
        .parse::<Uuid>()
        .expect("a uuid");
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the caption row");
    let (category, kind, status, card_id, body_text, hash, meta): (
        String,
        String,
        String,
        Option<Uuid>,
        String,
        String,
        Value,
    ) = sqlx::query_as(
        "SELECT category, kind, status, card_id, body, content_hash, meta
           FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the caption document");
    tx.commit().await.expect("commit the caption row read");
    assert_eq!(category, "caption");
    assert_eq!(kind, "document");
    assert_eq!(status, "active");
    assert_eq!(card_id, None, "documents.create keeps no card");
    assert_eq!(meta["studio"]["role"], json!("transcript"));
    assert_eq!(meta["studio"]["source"], json!("asr"));
    let body: Value = serde_json::from_str(&body_text).expect("the stored body parses");
    assert_eq!(body["schema"], json!("studio.caption-transcript/1"));
    assert_eq!(body["language"], json!("en"));
    assert_eq!(body["word_timing"], json!(true));
    assert_eq!(
        body["cues"], transcribed.body["output"]["cues"],
        "the stored body is the output the caller received"
    );
    assert_eq!(
        body_text,
        conveyor_domain::compare::canonical_json(&body),
        "the body is stored as canonical JSON"
    );
    assert_eq!(
        hash,
        conveyor_domain::compare::content_hash(&body),
        "the content hash is the canonical body's"
    );

    // No credential in the response, an event or a recorded response.
    assert!(
        !transcribed.body.to_string().contains(ASR_TOKEN),
        "a credential reached the response"
    );
    let recorded = recorded_text(&fx.pg, fx.alice.tenant).await;
    assert!(
        !recorded.contains(ASR_TOKEN),
        "a credential reached an event or a recorded response"
    );
}

/// The async job dialect: a host that mounts `POST/GET /v1/jobs` is driven through the job
/// surface — kind `transcription`, the upload as `audio_base64`, the word-timing flags — and the
/// stored rich `/api/transcribe` `TranscriptionResponse` (segments + words) becomes the same
/// cues the sync path mints. The synchronous `/api/transcribe` route is never called.
// @verify=CAPTION-ASYNC.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn caption_transcription_runs_as_an_async_job_when_the_host_offers_one() {
    support::unset_env("CONVEYOR_EXTERNAL_ASR_URL");
    let fx = fixture_with(Asr::start_with_jobs().await).await;
    fx.register_asr().await;
    fx.seal_asr_token().await;

    let source = fx
        .invoke(
            &fx.alice,
            "documents.create",
            json!({
                "title": "Narration take two",
                "content_type": "audio/wav",
                "content_base64": base64(&wav()),
            }),
        )
        .await
        .expect("documents.create succeeds");
    assert_eq!(source.status, 201, "{:?}", source.body);
    let media_id = source.body["output"]["id"]
        .as_str()
        .expect("the media document id")
        .parse::<Uuid>()
        .expect("a uuid");

    let transcribed = fx
        .invoke(
            &fx.alice,
            "studio.caption_transcribe",
            json!({
                "media_document_id": media_id,
                "language": "en",
                "word_timing": true,
            }),
        )
        .await
        .expect("studio.caption_transcribe succeeds");
    assert_eq!(transcribed.status, 201, "{:?}", transcribed.body);
    assert_eq!(
        fx.asr.hits(),
        0,
        "the sync /api/transcribe route is never called when the job surface answers"
    );
    assert_eq!(
        fx.asr.recorder.paths(),
        vec![
            "POST /v1/jobs".to_owned(),
            "GET /v1/jobs/job-caption-1".to_owned(),
        ],
        "the job surface drives submit and poll"
    );

    // The job submission: kind transcription, the audio bytes as base64 and the closed input.
    let sent = fx.asr.recorder.lock_job_input();
    assert_eq!(sent["kind"], "transcription", "{sent}");
    assert_eq!(sent["input"]["filename"], "upload.wav", "{sent}");
    assert_eq!(sent["input"]["language"], "en", "{sent}");
    assert_eq!(sent["input"]["word_timestamps"], true, "{sent}");
    assert_eq!(sent["input"]["return_srt"], false, "{sent}");
    use base64::Engine as _;
    let encoded = sent["input"]["audio_base64"]
        .as_str()
        .expect("audio_base64 is sent");
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .expect("audio_base64 decodes");
    assert!(
        decoded.windows(4).any(|window| window == b"RIFF"),
        "the job input carries the uploaded WAV bytes"
    );

    // Both headers the licence gate reads travel on the job legs.
    assert_eq!(
        fx.asr.recorder.lock_job_auth(),
        Some(format!("Bearer {ASR_TOKEN}")),
        "the job carries the tenant's sealed asr.token"
    );
    assert_eq!(
        fx.asr.recorder.lock_job_tenant(),
        Some(format!("Bearer {ASR_TOKEN}")),
        "the licence gate reads X-Tenant-Id first"
    );

    // The stored rich response's segments and words become the same cues as the sync path's.
    let cues = transcribed.body["output"]["cues"]
        .as_array()
        .expect("the cue array");
    assert_eq!(cues.len(), 1, "{:?}", transcribed.body);
    assert_eq!(cues[0]["start_ticks"], json!(0));
    assert_eq!(cues[0]["end_ticks"], json!(135_000));
    assert_eq!(cues[0]["text"], json!("Hello world."));
    assert_eq!(cues[0]["words"][0]["text"], json!("Hello"));
    assert_eq!(cues[0]["words"][0]["start_ticks"], json!(0));
    assert_eq!(cues[0]["words"][0]["end_ticks"], json!(36_000));
    assert_eq!(cues[0]["words"][1]["text"], json!("world."));
    assert_eq!(cues[0]["words"][1]["end_ticks"], json!(135_000));

    // The cues are stored as one caption document, exactly as the sync path stores them.
    let document_id = transcribed.body["output"]["document_id"]
        .as_str()
        .expect("the caption document id")
        .parse::<Uuid>()
        .expect("a uuid");
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the caption row");
    let (category, body_text, hash): (String, String, String) = sqlx::query_as(
        "SELECT category, body, content_hash FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the caption document");
    tx.commit().await.expect("commit the caption row read");
    assert_eq!(category, "caption");
    let body: Value = serde_json::from_str(&body_text).expect("the stored body parses");
    assert_eq!(body["schema"], json!("studio.caption-transcript/1"));
    assert_eq!(body["word_timing"], json!(true));
    assert_eq!(body["cues"], transcribed.body["output"]["cues"]);
    assert_eq!(body_text, conveyor_domain::compare::canonical_json(&body));
    assert_eq!(hash, conveyor_domain::compare::content_hash(&body));

    // No credential in the response, an event or a recorded response.
    assert!(
        !transcribed.body.to_string().contains(ASR_TOKEN),
        "a credential reached the response"
    );
    let recorded = recorded_text(&fx.pg, fx.alice.tenant).await;
    assert!(
        !recorded.contains(ASR_TOKEN),
        "a credential reached an event or a recorded response"
    );
}

/// A host whose job surface answers `503 jobs_not_configured` (the ASR host's refusal when
/// `JOBS_DATABASE_URL` is unset) falls back to the word-timing sync route `/api/transcribe` with
/// `word_timestamps` — the existing provider contract keeps working.
// @verify=CAPTION-ASYNC.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn caption_transcription_falls_back_to_the_sync_route_when_jobs_are_disabled() {
    support::unset_env("CONVEYOR_EXTERNAL_ASR_URL");
    let fx = fixture_with(Asr::start_jobs_disabled().await).await;
    fx.register_asr().await;
    fx.seal_asr_token().await;

    let source = fx
        .invoke(
            &fx.alice,
            "documents.create",
            json!({
                "title": "Narration take three",
                "content_type": "audio/wav",
                "content_base64": base64(&wav()),
            }),
        )
        .await
        .expect("documents.create succeeds");
    assert_eq!(source.status, 201, "{:?}", source.body);
    let media_id = source.body["output"]["id"]
        .as_str()
        .expect("the media document id")
        .parse::<Uuid>()
        .expect("a uuid");

    let transcribed = fx
        .invoke(
            &fx.alice,
            "studio.caption_transcribe",
            json!({
                "media_document_id": media_id,
                "language": "en",
                "word_timing": true,
            }),
        )
        .await
        .expect("studio.caption_transcribe succeeds");
    assert_eq!(transcribed.status, 201, "{:?}", transcribed.body);
    assert_eq!(
        fx.asr.hits(),
        1,
        "the sync word-timing route serves the transcription"
    );
    assert_eq!(
        fx.asr.recorder.paths(),
        vec![
            "POST /v1/jobs".to_owned(),
            "POST /api/transcribe".to_owned(),
        ],
        "a 503 jobs_not_configured answer falls back to the sync route"
    );
    assert_eq!(
        fx.asr.recorder.lock_auth(),
        Some(format!("Bearer {ASR_TOKEN}")),
        "the sync fallback carries the tenant's sealed asr.token"
    );
    assert_eq!(
        fx.asr
            .recorder
            .tenant
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone(),
        Some(format!("Bearer {ASR_TOKEN}")),
        "the licence gate reads X-Tenant-Id first"
    );
    let sent = fx
        .asr
        .recorder
        .body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    for expected in [
        b"name=\"file\"".as_slice(),
        b"RIFF".as_slice(),
        b"name=\"language\"".as_slice(),
        b"name=\"word_timestamps\"".as_slice(),
        b"true".as_slice(),
    ] {
        assert!(
            sent.windows(expected.len())
                .any(|window| window == expected),
            "the multipart body lacks {:?}: {}",
            String::from_utf8_lossy(expected),
            String::from_utf8_lossy(&sent)
        );
    }

    let cues = transcribed.body["output"]["cues"]
        .as_array()
        .expect("the cue array");
    assert_eq!(cues.len(), 1, "{:?}", transcribed.body);
    assert_eq!(cues[0]["start_ticks"], json!(0));
    assert_eq!(cues[0]["end_ticks"], json!(135_000));
    assert_eq!(cues[0]["text"], json!("Hello world."));
    assert_eq!(cues[0]["words"][0]["text"], json!("Hello"));
    assert_eq!(cues[0]["words"][0]["end_ticks"], json!(36_000));
    assert_eq!(cues[0]["words"][1]["text"], json!("world."));
    assert_eq!(cues[0]["words"][1]["end_ticks"], json!(135_000));
}

/// An unknown media document is the typed 404 before anything leaves the process.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_media_document_is_refused_before_the_call() {
    support::unset_env("CONVEYOR_EXTERNAL_ASR_URL");
    let fx = fixture().await;
    fx.register_asr().await;
    fx.seal_asr_token().await;
    let refused = fx
        .invoke(
            &fx.alice,
            "studio.caption_transcribe",
            json!({
                "media_document_id": Uuid::now_v7(),
                "language": "en",
                "word_timing": false,
            }),
        )
        .await
        .expect_err("an unknown document is refused");
    assert_eq!(refused.status, 404, "{refused:?}");
    assert_eq!(fx.asr.hits(), 0, "the refusal reached no ASR host");
}

/// `studio.caption_update`: one valid call writes exactly one ordinary revision whose body is
/// the submitted cue list over the apply path's derived duration; a stale version is the apply
/// path's `409`; a malformed cue and an unknown track are typed 422s that write nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn caption_update_writes_one_revision_and_refuses_stale_or_malformed_input() {
    let fx = fixture().await;
    let created = fx
        .invoke(
            &fx.alice,
            "studio.project_create",
            json!({"board_id": fx.board_id, "list_id": fx.list_id, "name": "Captioned"}),
        )
        .await
        .expect("studio.project_create succeeds");
    let timeline_id = created.body["output"]["timeline_document_id"]
        .as_str()
        .expect("the timeline id")
        .parse::<Uuid>()
        .expect("a uuid");
    let head = fx
        .invoke(
            &fx.alice,
            "studio.timeline_get",
            json!({"document_id": timeline_id}),
        )
        .await
        .expect("studio.timeline_get succeeds");
    assert_eq!(head.body["output"]["version"], 1);
    let caption_track = head.body["output"]["body"]["tracks"]
        .as_array()
        .expect("the track array")
        .iter()
        .find(|track| track["kind"] == json!("caption"))
        .expect("the standard preset's caption track");
    let track_id = caption_track["id"]
        .as_str()
        .expect("the caption track id")
        .to_owned();
    let cues = vec![cue("cue_a", 0, 90_000), cue("cue_b", 90_000, 180_000)];

    let updated = fx
        .invoke(
            &fx.alice,
            "studio.caption_update",
            json!({
                "document_id": timeline_id,
                "expected_version": 1,
                "track_id": track_id,
                "cues": cues,
            }),
        )
        .await
        .expect("studio.caption_update succeeds");
    assert_eq!(updated.status, 200, "{:?}", updated.body);
    assert_eq!(updated.body["output"]["version"], json!(2));
    assert_eq!(updated.body["output"]["revision_seq"], json!(2));

    // The post-image: the caption track carries the submitted cues, the other tracks are
    // untouched, and the duration is the derived floor rounded up to a frame
    // (180_000 ticks → 60 × 3003 = 180_180 at 30000/1001).
    let after = fx
        .invoke(
            &fx.alice,
            "studio.timeline_get",
            json!({"document_id": timeline_id}),
        )
        .await
        .expect("studio.timeline_get succeeds");
    assert_eq!(after.body["output"]["version"], 2);
    let tracks = after.body["output"]["body"]["tracks"]
        .as_array()
        .expect("the track array");
    let track = tracks
        .iter()
        .find(|track| track["id"] == json!(track_id))
        .expect("the caption track survives");
    assert_eq!(track["captions"], json!(cues));
    assert_eq!(
        after.body["output"]["body"]["duration_ticks"],
        json!(180_180),
        "the caption end raised the derived duration to a whole frame"
    );
    for other in tracks.iter().filter(|track| track["id"] != json!(track_id)) {
        assert!(
            other.get("captions").is_none(),
            "only the named track changed: {other}"
        );
    }
    let revisions = revision_rows(&fx, timeline_id).await;
    assert_eq!(
        revisions,
        vec![(1, "created".to_owned()), (2, "updated".to_owned())],
        "one ordinary revision, the same writer an apply uses"
    );
    let stored: Value = sqlx::query_scalar(
        "SELECT content FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2 AND seq = 2",
    )
    .bind(fx.alice.tenant_id)
    .bind(timeline_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the applied revision");
    let stored_body: Value =
        serde_json::from_str(stored["body"].as_str().expect("the revision's body text"))
            .expect("the revision body parses");
    assert_eq!(
        stored["meta"]["studio"]["last_operation"]["kind"],
        json!("caption_update")
    );
    assert_eq!(
        stored["meta"]["studio"]["last_operation"]["track_id"],
        json!(track_id)
    );
    assert_eq!(
        stored_body["tracks"]
            .as_array()
            .expect("the track array")
            .iter()
            .find(|track| track["id"] == json!(track_id))
            .expect("the caption track")["captions"],
        json!(cues)
    );

    // A stale base is the apply path's conflict: 409 version_mismatch with studio.conflict/1.
    let stale = fx
        .invoke(
            &fx.alice,
            "studio.caption_update",
            json!({
                "document_id": timeline_id,
                "expected_version": 1,
                "track_id": track_id,
                "cues": cues,
            }),
        )
        .await
        .expect_err("the stale save is refused");
    assert_eq!(stale.status, 409, "{stale:?}");
    assert_eq!(stale.code, "version_mismatch");
    let conflict = stale
        .current
        .as_ref()
        .expect("the conflict body rides the current member");
    assert_eq!(conflict["schema"], json!("studio.conflict/1"));
    assert_eq!(conflict["base_version"], json!(1));
    assert_eq!(conflict["head_version"], json!(2));

    // A malformed cue is a typed 422 naming the cue, and no revision is written.
    let malformed = fx
        .invoke(
            &fx.alice,
            "studio.caption_update",
            json!({
                "document_id": timeline_id,
                "expected_version": 2,
                "track_id": track_id,
                "cues": [cue("cue_a", 90_000, 90_000)],
            }),
        )
        .await
        .expect_err("an empty cue range is refused");
    assert_eq!(malformed.status, 422, "{malformed:?}");
    assert_eq!(malformed.errors[0].field, "cues[0].end_ticks");
    assert_eq!(malformed.errors[0].code, "invalid_value");

    // An unknown track is a typed 422, not a silent no-op.
    let unknown = fx
        .invoke(
            &fx.alice,
            "studio.caption_update",
            json!({
                "document_id": timeline_id,
                "expected_version": 2,
                "track_id": "trk_missing",
                "cues": cues,
            }),
        )
        .await
        .expect_err("an unknown track is refused");
    assert_eq!(unknown.status, 422, "{unknown:?}");
    assert_eq!(unknown.errors[0].field, "track_id");
    assert_eq!(unknown.errors[0].code, "track_not_found");

    // Neither refusal wrote a revision.
    assert_eq!(
        revision_rows(&fx, timeline_id).await.len(),
        2,
        "the refusals left the history alone"
    );

    // Another tenant cannot reach the timeline at all; bob's id answers the same typed 404.
    let foreign = fx
        .invoke(
            &fx.bob,
            "studio.caption_update",
            json!({
                "document_id": timeline_id,
                "expected_version": 2,
                "track_id": track_id,
                "cues": cues,
            }),
        )
        .await
        .expect_err("another tenant cannot write the timeline");
    assert_eq!(foreign.status, 404, "{foreign:?}");
}
