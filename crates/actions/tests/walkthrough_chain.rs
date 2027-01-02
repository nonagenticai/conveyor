//! #1802 P2 — one `produce.walkthrough` invocation records a page, compiles the recording into a
//! stored video and (when asked) hands that video to the upload action.
//!
//! The composer is a detached handler: it holds the pool, never the invocation transaction, so
//! it can enqueue runner jobs and read their completion back while a worker finishes each one.
//! The stub below is that worker's minimum: it turns every composed job into a succeeded attempt
//! carrying the job's declared `video/mp4` artefact, and — in the failure test — fails the
//! recording job outright.
//!
//! Invocations go through `conveyor_actions::invoke` with `Authority::Internal`, the detached
//! arm's only door, exactly as the workflow engine dispatches a step.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use conveyor_actions::invoke::{Authority, InvokeRequest};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// The fixture's environment is process-global; the tests run one at a time, as the sibling
/// media suites do.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const ACTION: &str = "produce.walkthrough";
const RECORD_KIND: &str = "media.record_browser";
const COMPILE_KIND: &str = "media.compile_video";
const MUX_KIND: &str = "media.mux_video";
const UPLOAD_KIND: &str = "youtube.upload";
/// The gate name the composer opens for a one-time-code challenge.
const OTP_GATE: &str = "media.record_browser";

/// How the stub worker treats the composed jobs it finds.
#[derive(Clone, Copy)]
enum Stub {
    /// Every composed job succeeds with its declared `video/mp4` artefact.
    Succeeds,
    /// The recording job fails; nothing downstream may be enqueued.
    FailsTheRecording,
    /// The recording succeeds and the compile job fails; no document or upload may be claimed.
    FailsTheCompile,
}

fn request(seeded: &support::Seeded, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: ACTION.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("walkthrough-chain".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

/// A minimal runner worker: every composed job becomes a succeeded attempt whose single
/// `runner_artefact` is the `video/mp4` file the job's instruction declared, or — in the failure
/// mode — the recording job becomes `failed` with a recorded error.
///
/// It reads and writes through the superuser pool, so the rows it writes are exactly the ones
/// the composer's own tenant-scoped reads (`store::jobs::get`, `store::runner::*`) must find.
fn spawn_worker(pg: &support::Pg, tenant_id: Uuid, stub: Stub) -> tokio::task::JoinHandle<()> {
    let pool = pg.super_pool.clone();
    tokio::spawn(async move {
        loop {
            let jobs: Vec<(Uuid, String, String)> = sqlx::query_as(
                "SELECT id, kind,
                        coalesce(payload -> 'outputs' -> 0 ->> 'name', 'walkthrough.mp4')
                   FROM job
                  WHERE tenant_id = $1
                    AND status IN ('pending', 'running')
                    AND kind IN ($2, $3, $4)
                  ORDER BY created_at, id",
            )
            .bind(tenant_id)
            .bind(RECORD_KIND)
            .bind(COMPILE_KIND)
            .bind(MUX_KIND)
            .fetch_all(&pool)
            .await
            .expect("the stub reads the composed jobs");
            for (job_id, kind, name) in jobs {
                if matches!(stub, Stub::FailsTheRecording) && kind == RECORD_KIND {
                    sqlx::query(
                        "UPDATE job
                            SET status = 'failed',
                                last_error = 'the stub recording failed',
                                updated_at = now()
                          WHERE id = $1",
                    )
                    .bind(job_id)
                    .execute(&pool)
                    .await
                    .expect("the stub fails the recording job");
                    continue;
                }
                if matches!(stub, Stub::FailsTheCompile) && kind == COMPILE_KIND {
                    sqlx::query(
                        "UPDATE job
                            SET status = 'failed',
                                last_error = 'the stub compile failed',
                                updated_at = now()
                          WHERE id = $1",
                    )
                    .bind(job_id)
                    .execute(&pool)
                    .await
                    .expect("the stub fails the compile job");
                    continue;
                }
                finish_with_artefact(&pool, tenant_id, job_id, &name).await;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
}

/// Mark one job succeeded with a stored `video/mp4` artefact, in one transaction: the composer
/// reads the job, then the attempt, then the artefact, so all three land together.
async fn finish_with_artefact(pool: &PgPool, tenant_id: Uuid, job_id: Uuid, name: &str) {
    let mut tx = pool.begin().await.expect("the stub's transaction");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status)
         VALUES ($1, $2, 1, 'stub-media', 'stub', 'stub-job', '{}'::jsonb, 'succeeded')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(job_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the stub's succeeded attempt");
    sqlx::query(
        "INSERT INTO runner_artefact
             (tenant_id, run_id, name, sha256, bytes, content_type, object_key)
         VALUES ($1, $2, $3, $4, 4096, 'video/mp4', $5)",
    )
    .bind(tenant_id)
    .bind(run_id)
    .bind(name)
    // The schema's own shape: 64 lowercase hex characters.
    .bind("ab".repeat(32))
    .bind(format!("tenant/{tenant_id}/jobs/{job_id}/1/{name}"))
    .execute(&mut *tx)
    .await
    .expect("the stub's stored artefact");
    sqlx::query(
        "UPDATE job SET status = 'succeeded', last_error = NULL, updated_at = now() WHERE id = $1",
    )
    .bind(job_id)
    .execute(&mut *tx)
    .await
    .expect("the stub finishes the job");
    tx.commit().await.expect("the stub commits the finish");
}

/// A 44-byte WAV header with no samples: the shape the speech host answers and the document
/// store's content-type check accepts.
fn wav() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(44);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&36u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&48_000u32.to_le_bytes()); // byte rate
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes
}

/// A 16-byte ISO-BMFF header: the `ftyp` box is what `video/mp4` is verified by.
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

/// The narration host's stub: answers the speech route's JSON envelope (the WAV rides
/// `audio_base64`) and counts the calls, so the chain proves exactly one synthesis.
async fn stub_speech_host() -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
        axum::routing::post(move || {
            let counter = counter.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                axum::Json(json!({
                    "audio_base64": base64(&wav()),
                    "sample_rate": 24_000,
                    "duration_sec": 0.0,
                    "format": "wav",
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the speech stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// A speech host that refuses every synthesis: the narration leg's failure mode.
async fn stub_failing_speech_host() -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
        axum::routing::post(move || {
            let counter = counter.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                (
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    axum::Json(json!({"detail": "the speech host is down"})),
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the failing speech stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// Seal the tenant's YouTube client and refresh-token envelopes, exactly as `youtube.client_set`
/// and a completed `youtube.connect` store them. The composer's publish leg runs the upload
/// action for real; only the Google boundary is out of scope here, and the action checks the
/// connection before it enqueues.
async fn seal_youtube_connection(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "youtube.oauth_client",
        br#"{"client_id":"chain-client.apps.googleusercontent.com","client_secret":"chain-secret"}"#,
        "tenant",
    )
    .await
    .expect("seal the YouTube client");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "youtube.refresh_token",
        br#"{"refresh_token":"chain-refresh-token","expires_at":"2027-01-01T00:00:00Z"}"#,
        "tenant",
    )
    .await
    .expect("seal the YouTube grant");
    tx.commit().await.expect("commit the YouTube connection");
}

/// Seal the tenant's `licence.token`, the credential the speech host's gate introspects.
async fn seal_licence_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "tts.token",
        b"test-licence-token",
        "tenant",
    )
    .await
    .expect("seal the licence token");
    tx.commit().await.expect("commit the licence token");
}

/// @verify=M5A-BC-5.2 — a sealed tenant session records one page, the recording compiles into a
/// stored `video/mp4` document, and the cookie value appears in no job payload or document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn composes_recording_to_video() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The declaration the issue fixes: an internal, spending, tenant-scoped action whose budget
    // covers the whole chain.
    let spec = conveyor_actions::registry()
        .get(ACTION)
        .expect("produce.walkthrough is registered");
    assert_eq!(spec.kind, conveyor_actions::ActionKind::Internal);
    assert_eq!(spec.effect.as_str(), "spend");
    assert_eq!(spec.timeout_ms, 900_000);
    assert!(
        matches!(spec.handler, conveyor_actions::HandlerRef::Detached(_)),
        "the composer must hold the pool, not an invocation transaction"
    );

    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::Succeeds);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "html": "<html><body>a walkthrough</body></html>",
                "session": {
                    "cookies": [{"name": "walker-session", "value": "cookie-secret"}],
                    "origins": []
                },
                "record": {"duration_ms": 2500},
            }),
        ),
    )
    .await
    .expect("the composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    let video_id = output["document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the compiled video document id");
    assert!(
        output.get("upload_job_id").is_none() || output["upload_job_id"].is_null(),
        "no upload was asked for: {}",
        outcome.body
    );

    // The returned id is the compiled video, stored as an active document whose bytes are the
    // attempt's own object.
    let (kind, status, hash, key): (String, String, String, String) = sqlx::query_as(
        "SELECT kind, status, content_hash, object_key
           FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(video_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored video document");
    assert_eq!((kind.as_str(), status.as_str()), ("document", "active"));
    assert_eq!(hash.len(), 64, "a document carries its bytes' sha256");
    assert!(
        key.starts_with(&format!("tenant/{}/jobs/", seeded.tenant_id)),
        "the document names the object the runner stored: {key}"
    );

    // Exactly the two composed jobs, in order, both finished; the compile job consumes the
    // recording's stored document as its one input.
    let jobs: Vec<(String, String, Value)> = sqlx::query_as(
        "SELECT kind, status, payload
           FROM job
          WHERE tenant_id = $1 AND kind IN ($2, $3)
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(RECORD_KIND)
    .bind(COMPILE_KIND)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the composed jobs");
    assert_eq!(jobs.len(), 2, "{jobs:?}");
    assert_eq!(
        (jobs[0].0.as_str(), jobs[0].1.as_str()),
        (RECORD_KIND, "succeeded")
    );
    assert_eq!(
        (jobs[1].0.as_str(), jobs[1].1.as_str()),
        (COMPILE_KIND, "succeeded")
    );

    // The session hand-off is media.rs's contract: the storageState object is write-only —
    // sealed in the tenant secret store — and the job carries only the secret's name plus the
    // work-directory path the pod materialises.
    let record = &jobs[0].2;
    let session_name = conveyor_actions::media::SESSION_DOCUMENT;
    assert_eq!(
        record["params"]["session"],
        json!(format!("inputs/{session_name}")),
        "the executor reads the session from its work directory"
    );
    let secret = record["params"]["session_secret"]
        .as_str()
        .expect("the record job names the sealed session secret");
    assert!(
        secret.starts_with(conveyor_actions::media::SESSION_SECRET_PREFIX),
        "the job carries the secret's name, not the payload: {secret}"
    );
    assert_eq!(record["params"]["duration_ms"], json!(2500));
    assert_eq!(
        record["inputs"].as_array().map(Vec::len),
        Some(0),
        "the session is not a document input: {record}"
    );
    assert!(
        !record.to_string().contains("walker-session"),
        "the session payload never reaches the job: {record}"
    );

    let inputs = jobs[1].2["inputs"]
        .as_array()
        .expect("the compile job's declared inputs");
    assert_eq!(inputs.len(), 1, "the clip is the compile's one input");
    assert_eq!(inputs[0]["name"], "walkthrough.mp4");
    let clip_id = inputs[0]["document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the recorded clip's document id");
    assert_ne!(
        clip_id, video_id,
        "the clip and the video are different documents"
    );

    let clip: (String, String) =
        sqlx::query_as("SELECT kind, object_key FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(clip_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the recorded clip document");
    assert_eq!(clip.0, "document");
    assert!(!clip.1.is_empty(), "the clip document names stored bytes");

    let seconds = jobs[1].2["params"]["shots"][0]["seconds"]
        .as_f64()
        .expect("the compile shot's length");
    assert_eq!(
        seconds, 2.5,
        "the compile shot covers the caller's requested clip"
    );
}

/// #1802 P4: the narration is spoken once, muxed onto the compiled video, and the muxed document
/// — not the silent compile — is what the composer returns (and would publish).
/// The publish leg runs the registered upload action against the compiled deliverable and hands
/// its job back on the composer's output — the caller supplies no document id and no OAuth
/// plumbing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_publish_segment_enqueues_the_upload() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_youtube_connection(&pg, &seeded).await;

    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::Succeeds);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "html": "<html><body>a published walkthrough</body></html>",
                "record": {"duration_ms": 2500},
                "publish": {
                    "title": "A walkthrough",
                    "description": "the chain publishes it",
                    "privacy": "unlisted",
                },
            }),
        ),
    )
    .await
    .expect("the composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    let video_id = output["document_id"]
        .as_str()
        .expect("the video document id");
    let upload_job_id = output["upload_job_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the publish leg returns the upload job it enqueued");

    // The upload job exists, pending (the stub worker runs media jobs, not the server's YouTube
    // worker), and it carries the compiled document as its input — not a caller-supplied id.
    let (kind, status, payload): (String, String, Value) =
        sqlx::query_as("SELECT kind, status, payload FROM job WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(upload_job_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the upload job the publish leg enqueued");
    assert_eq!(kind, UPLOAD_KIND);
    assert_eq!(status, "pending", "the upload runs on the server worker");
    assert!(
        payload.to_string().contains(video_id),
        "the upload job binds the compiled deliverable {video_id}: {payload}"
    );
    assert_eq!(payload["params"]["title"], json!("A walkthrough"));
    assert_eq!(payload["params"]["privacy"], json!("unlisted"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn narration_is_muxed_into_the_video() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let (speech, speech_hits) = stub_speech_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &speech, None).await;

    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::Succeeds);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "html": "<html><body>a narrated walkthrough</body></html>",
                "record": {"duration_ms": 2500},
                "narration": {
                    "text": "  Welcome to the walkthrough.  ",
                    "voice": "af_heart",
                    "speed": 1.0
                },
            }),
        ),
    )
    .await
    .expect("the narrated composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        speech_hits.load(Ordering::SeqCst),
        1,
        "exactly one synthesis, whatever the mux does"
    );
    let output = &outcome.body["output"];
    let muxed_id = output["document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the muxed video document id");
    assert!(
        output.get("upload_job_id").is_none() || output["upload_job_id"].is_null(),
        "no upload was asked for: {}",
        outcome.body
    );

    // The chain gains one leg, in order: record → compile → mux, all finished.
    let jobs: Vec<(Uuid, String, String, Value)> = sqlx::query_as(
        "SELECT id, kind, status, payload
           FROM job
          WHERE tenant_id = $1 AND kind IN ($2, $3, $4)
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(RECORD_KIND)
    .bind(COMPILE_KIND)
    .bind(MUX_KIND)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the composed jobs");
    let kinds: Vec<&str> = jobs.iter().map(|job| job.1.as_str()).collect();
    assert_eq!(
        kinds,
        [RECORD_KIND, COMPILE_KIND, MUX_KIND],
        "the narration is a leg after the compile"
    );
    assert!(jobs.iter().all(|job| job.2 == "succeeded"), "{jobs:?}");

    // The mux job's declared shape: the compiled video and the spoken WAV as its two inputs,
    // resolved inside the executor's work directory, and one declared `video/mp4` output.
    let mux = &jobs[2].3;
    assert_eq!(mux["params"]["video_url"], json!("inputs/video.mp4"));
    assert_eq!(mux["params"]["audio_url"], json!("inputs/narration.wav"));
    assert_eq!(
        mux["params"]["name"],
        json!("walkthrough-narrated.mp4"),
        "the composer names the narrated deliverable"
    );
    assert_eq!(mux["outputs"][0]["name"], json!("walkthrough-narrated.mp4"));
    assert_eq!(mux["outputs"][0]["content_type"], json!("video/mp4"));

    let inputs = mux["inputs"].as_array().expect("the mux job's inputs");
    assert_eq!(inputs.len(), 2, "{mux}");
    let input = |name: &str| {
        inputs
            .iter()
            .find(|input| input["name"] == json!(name))
            .unwrap_or_else(|| panic!("no {name} input in {mux}"))
    };

    // Both inputs are real stored documents the composer's earlier legs produced: the compiled
    // video (derived from the compile job's artefact) and the speech action's stored WAV.
    let compile_document: Uuid = sqlx::query_scalar(
        "SELECT id FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2 AND meta ->> 'step' = 'compile'",
    )
    .bind(seeded.tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored compiled video");
    assert_eq!(
        input("video.mp4")["document_id"],
        json!(compile_document.to_string())
    );

    let narration_document: Uuid = sqlx::query_scalar(
        "SELECT id FROM document
          WHERE tenant_id = $1 AND meta ->> 'content_type' = 'audio/wav'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored narration");
    assert_eq!(
        input("narration.wav")["document_id"],
        json!(narration_document.to_string())
    );

    // The returned id is the mux job's stored artefact — a third, distinct document — titled for
    // the narrated deliverable and backed by the runner's own object.
    assert_ne!(
        muxed_id, compile_document,
        "the mux stores its own document"
    );
    let (title, status, hash, key): (String, String, String, String) = sqlx::query_as(
        "SELECT title, status, content_hash, object_key
           FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(muxed_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the muxed document");
    assert_eq!(title, "narrated walkthrough video");
    assert_eq!(status, "active");
    assert_eq!(hash.len(), 64);
    assert!(
        key.contains("/walkthrough-narrated.mp4"),
        "the document names the mux artefact: {key}"
    );
}

/// The narration leg fails after a successful record and compile: the refusal is typed and names
/// its step, and the chain claims no muxed deliverable and no upload.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_narration_is_typed() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let (speech, speech_hits) = stub_failing_speech_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &speech, None).await;

    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::Succeeds);
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "html": "<html><body>narration fails</body></html>",
                "narration": {"text": "This synthesis is refused.", "speed": 1.0},
            }),
        ),
    )
    .await
    .expect_err("the narration leg fails");
    worker.abort();

    assert_eq!(
        speech_hits.load(Ordering::SeqCst),
        1,
        "one synthesis attempt"
    );
    assert!(
        error.detail.starts_with("narration:"),
        "the failure names its step: {}",
        error.detail
    );
    assert!(
        error.status >= 500,
        "the speech host's failure keeps its status: {error:?}"
    );

    let mux_jobs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = $2")
            .bind(seeded.tenant_id)
            .bind(MUX_KIND)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the mux jobs");
    assert_eq!(mux_jobs, 0, "a failed narration muxes nothing");
    let uploads: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = $2")
            .bind(seeded.tenant_id)
            .bind(UPLOAD_KIND)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the upload jobs");
    assert_eq!(uploads, 0, "a failed narration uploads nothing");
    // The record and compile legs succeeded, so the compiled video may remain as a stored
    // intermediate (tagged `step: compile`). What a failed narration must not have is a MUXED
    // deliverable: the mux never ran.
    let muxed_documents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2 AND meta ->> 'step' = 'mux'",
    )
    .bind(seeded.tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the composer's muxed documents");
    assert_eq!(
        muxed_documents, 0,
        "a failed narration claims no muxed deliverable"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_step_is_typed() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::FailsTheRecording);
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(&seeded, json!({"url": "https://example.test/walkthrough"})),
    )
    .await
    .expect_err("the recording step fails");
    worker.abort();

    // Typed, and it names the step that failed.
    assert_eq!(error.status, 502, "{error:?}");
    assert_eq!(error.code, "walkthrough-record-failed");
    assert!(
        error.detail.starts_with("record:"),
        "the failure names its step: {}",
        error.detail
    );
    assert!(
        error.detail.contains("the stub recording failed"),
        "the executor's own error survives: {}",
        error.detail
    );

    // An http(s) URL is passed with the network grant the recording action requires.
    let record_payload: Value =
        sqlx::query_scalar("SELECT payload FROM job WHERE tenant_id = $1 AND kind = $2")
            .bind(seeded.tenant_id)
            .bind(RECORD_KIND)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the recording job");
    assert_eq!(
        record_payload["params"]["url"],
        json!("https://example.test/walkthrough")
    );
    assert_eq!(record_payload["params"]["allow_network"], json!(true));

    // It claims no video and no upload: no compile was enqueued, no composed document exists,
    // and nothing reached the upload path.
    let compile_jobs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = $2")
            .bind(seeded.tenant_id)
            .bind(COMPILE_KIND)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the compile jobs");
    assert_eq!(compile_jobs, 0, "a failed record must not compile");

    let documents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND meta ->> 'action' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the composer's documents");
    assert_eq!(documents, 0, "a failed record stores no document");

    let uploads: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = $2")
            .bind(seeded.tenant_id)
            .bind(UPLOAD_KIND)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the upload jobs");
    assert_eq!(uploads, 0, "a failed record uploads nothing");

    // The compile leg fails the same way after a successful recording: typed, naming its step,
    // with no composed document and no upload claimed.
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::FailsTheCompile);
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({"html": "<html><body>compile fails</body></html>"}),
        ),
    )
    .await
    .expect_err("the compile step fails");
    worker.abort();

    assert_eq!(error.status, 502, "{error:?}");
    assert_eq!(error.code, "walkthrough-compile-failed");
    assert!(
        error.detail.starts_with("compile:"),
        "the failure names its step: {}",
        error.detail
    );
    assert!(
        error.detail.contains("the stub compile failed"),
        "the executor's own error survives: {}",
        error.detail
    );
    // The recording leg succeeded, so its clip may remain as a stored intermediate (it is a real
    // artefact of a completed step, tagged `step: record`). What a failed chain must not have is a
    // DELIVERABLE: no compiled or muxed document, and no upload.
    let documents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2
            AND meta ->> 'step' IN ('compile', 'mux')",
    )
    .bind(seeded.tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the composer's deliverables");
    assert_eq!(documents, 0, "a failed compile stores no deliverable");
    let uploads: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = $2")
            .bind(seeded.tenant_id)
            .bind(UPLOAD_KIND)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the upload jobs");
    assert_eq!(uploads, 0, "a failed compile uploads nothing");
}

// ── media.mux_video: the narration mux as its own action ──────────────────────────────────

/// The one-time code of the fixture. It is no run of hex digits: a payload holds random row ids, and
/// `123456` stood inside one of them (measured 2027-01-02: document `…-94123456dc64`), so the check
/// that no payload carries the code failed without a leak.
const OTP_CODE: &str = "493-KQX";

/// Store one document through the ordinary document writer, so the bytes and hash are real.
/// The OTP worker: it announces the pause the executor would report, answers the gate as the
/// fixture's reviewer, consumes the sealed answer exactly as the pod's byte route does, and then
/// finishes the record job. Every other composed job succeeds normally.
fn spawn_otp_worker(
    pg: &support::Pg,
    tenant_id: Uuid,
    otp_name: String,
    reviewer: Uuid,
) -> tokio::task::JoinHandle<()> {
    let pool = pg.super_pool.clone();
    tokio::spawn(async move {
        let tenant = conveyor_domain::TenantId::from_uuid(tenant_id).expect("non-nil tenant");
        let mut announced = false;
        let mut decided = false;
        loop {
            // The compile leg is the ordinary finished-with-an-artefact case.
            let compile_jobs: Vec<(Uuid, String)> = sqlx::query_as(
                "SELECT id,
                        coalesce(payload -> 'outputs' -> 0 ->> 'name', 'walkthrough-video.mp4')
                   FROM job
                  WHERE tenant_id = $1
                    AND kind = $2
                    AND status IN ('pending', 'running')
                  ORDER BY created_at, id",
            )
            .bind(tenant_id)
            .bind(COMPILE_KIND)
            .fetch_all(&pool)
            .await
            .expect("the OTP stub reads the compile jobs");
            for (job_id, name) in compile_jobs {
                finish_with_artefact(&pool, tenant_id, job_id, &name).await;
            }

            let record: Option<(Uuid,)> = sqlx::query_as(
                "SELECT id
                   FROM job
                  WHERE tenant_id = $1
                    AND kind = $2
                    AND status IN ('pending', 'running')
                  ORDER BY created_at, id
                  LIMIT 1",
            )
            .bind(tenant_id)
            .bind(RECORD_KIND)
            .fetch_optional(&pool)
            .await
            .expect("the OTP stub reads the record job");
            if let Some((job_id,)) = record {
                if !announced {
                    sqlx::query(
                        "INSERT INTO runner_run
                             (tenant_id, job_id, attempt, image, namespace, job_name, instruction,
                              status, progress)
                         VALUES ($1, $2, 1, 'stub-media', 'stub', 'stub-job', $3, 'running', $4)",
                    )
                    .bind(tenant_id)
                    .bind(job_id)
                    .bind(json!({"params": {"otp_secret": otp_name}}))
                    .bind(json!({"capability": "awaiting_otp"}))
                    .execute(&pool)
                    .await
                    .expect("the stub reports the one-time-code pause");
                    announced = true;
                }
                if !decided {
                    let gate: Option<(Uuid, String)> = sqlx::query_as(
                        "SELECT id, status
                           FROM approval
                          WHERE tenant_id = $1 AND gate = $2 AND kind = 'otp'
                          ORDER BY created_at DESC, id DESC
                          LIMIT 1",
                    )
                    .bind(tenant_id)
                    .bind(OTP_GATE)
                    .fetch_optional(&pool)
                    .await
                    .expect("the stub reads the gate");
                    let Some((approval_id, status)) = gate else {
                        // The composer has not opened the gate yet; a pod must not finish the
                        // recording before the challenge is answered.
                        tokio::time::sleep(Duration::from_millis(25)).await;
                        continue;
                    };
                    assert_eq!(
                        status, "pending",
                        "the gate must be open when it is answered"
                    );
                    let decision = conveyor_domain::Decision {
                        approver_id: reviewer,
                        kind: conveyor_domain::DecisionKind::Approve,
                        note: OTP_CODE.to_owned(),
                        decided_by_kind: conveyor_domain::DeciderKind::Human,
                        via: None,
                        item_decisions: None,
                    };
                    let mut tx = conveyor_store::begin_scoped(&pool, tenant)
                        .await
                        .expect("scope the decision");
                    conveyor_store::approval::record_decision_tx(
                        &mut tx,
                        tenant,
                        approval_id,
                        &decision,
                        false,
                    )
                    .await
                    .expect("the reviewer answers the one-time-code gate");
                    tx.commit().await.expect("commit the answer");
                    decided = true;
                }
                if decided {
                    // The pod's own read: serve and delete in one transaction.
                    let mut tx = conveyor_store::begin_scoped(&pool, tenant)
                        .await
                        .expect("scope the answer read");
                    match conveyor_store::secret::take_named_tx(&mut tx, tenant, &otp_name).await {
                        Ok(bytes) => {
                            let document: Value =
                                serde_json::from_slice(&bytes).expect("the answer document");
                            assert_eq!(document["code"], json!(OTP_CODE));
                            tx.commit().await.expect("consume the answer");
                        }
                        Err(conveyor_store::secret::SecretError::NotFound) => {
                            let _ = tx.rollback().await;
                            tokio::time::sleep(Duration::from_millis(25)).await;
                            continue;
                        }
                        Err(error) => panic!("the stub pod could not read the answer: {error}"),
                    }
                }

                // The pod succeeds: the announced attempt becomes succeeded with its artefact and
                // the record job finishes.
                let mut tx = pool.begin().await.expect("the stub's finish");
                let run_id: Uuid = sqlx::query_scalar(
                    "UPDATE runner_run
                        SET status = 'succeeded', finished_at = now()
                      WHERE tenant_id = $1 AND job_id = $2 AND attempt = 1
                      RETURNING id",
                )
                .bind(tenant_id)
                .bind(job_id)
                .fetch_one(&mut *tx)
                .await
                .expect("the announced attempt succeeds");
                sqlx::query(
                    "INSERT INTO runner_artefact
                         (tenant_id, run_id, name, sha256, bytes, content_type, object_key)
                     VALUES ($1, $2, 'walkthrough.mp4', $3, 4096, 'video/mp4', $4)",
                )
                .bind(tenant_id)
                .bind(run_id)
                .bind("ab".repeat(32))
                .bind(format!(
                    "tenant/{tenant_id}/jobs/{job_id}/1/walkthrough.mp4"
                ))
                .execute(&mut *tx)
                .await
                .expect("the recording artefact");
                sqlx::query(
                    "UPDATE job
                        SET status = 'succeeded', last_error = NULL, updated_at = now()
                      WHERE id = $1",
                )
                .bind(job_id)
                .execute(&mut *tx)
                .await
                .expect("the stub finishes the record job");
                tx.commit().await.expect("commit the record finish");
                announced = false;
                decided = false;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
}

/// @verify=M5A-BC-7.3 — the chain pauses once on a one-time-code challenge, a person answers the
/// approval gate, the recording resumes, and the answer is served exactly once with no credential
/// or code in the job payload or the result.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_otp_login_pauses_and_the_answer_is_sealed_once() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, meta)
         VALUES ($1, $2, 'OTP walkthrough', '{}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("OTP-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the gate's project");

    let otp_name = format!("media.otp.{}", Uuid::now_v7());
    let worker = spawn_otp_worker(&pg, seeded.tenant_id, otp_name.clone(), reviewer);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "url": "https://app.example.test/app",
                "login": {
                    "url": "https://app.example.test/login",
                    "username": "alice",
                    "password": "SECRET-LOGIN-PASSWORD",
                    "username_selector": "#email",
                    "password_selector": "#password",
                    "submit_selector": "#submit",
                    "otp": {
                        "otp_selector": "#code",
                        "submit_selector": "#verify",
                        "wait_ms": 60000
                    }
                },
                "gate": {"project_id": project_id},
                "record": {"duration_ms": 500},
            }),
        ),
    )
    .await
    .expect("the composer succeeds once the code is answered");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert!(
        outcome.body["output"]["document_id"].as_str().is_some(),
        "the walkthrough stored its video: {}",
        outcome.body
    );

    // One gate, bound to the project, marked as requiring the person's answer; its description
    // names the site host only.
    let (gate, status, kind, meta): (String, String, String, Value) = sqlx::query_as(
        "SELECT gate, status, kind, meta
           FROM approval
          WHERE tenant_id = $1
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("exactly one gate");
    assert_eq!(
        (gate.as_str(), status.as_str(), kind.as_str()),
        ("media.record_browser", "approved", "otp")
    );
    assert_eq!(meta["requires_answer"], json!(true), "{meta}");
    let description = meta["description"].as_str().expect("a description");
    assert!(description.contains("app.example.test"), "{description}");
    assert!(!description.contains("alice"), "{description}");
    assert!(
        !description.contains("SECRET-LOGIN-PASSWORD"),
        "{description}"
    );

    // The person's answer is the decision note, recorded once.
    let decisions: Vec<(String, String)> = sqlx::query_as(
        "SELECT decision, note FROM approval_decision WHERE tenant_id = $1 ORDER BY created_at",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the recorded decisions");
    assert_eq!(decisions.len(), 1, "{decisions:?}");
    assert_eq!(decisions[0].0, "approve");
    assert_eq!(decisions[0].1, OTP_CODE);

    // The pod consumed the sealed answer; the one-shot row is gone.
    let remaining: i64 =
        sqlx::query_scalar("SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = $2")
            .bind(seeded.tenant_id)
            .bind(&otp_name)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the secret count");
    assert_eq!(remaining, 0, "the answer is served once and deleted");

    // No job payload carries the code, the password or the login object.
    let payloads: Vec<Value> = sqlx::query_scalar("SELECT payload FROM job WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_all(&pg.super_pool)
        .await
        .expect("the composed job payloads");
    assert!(!payloads.is_empty());
    for payload in payloads {
        let rendered = payload.to_string();
        for secret in [OTP_CODE, "SECRET-LOGIN-PASSWORD"] {
            assert!(
                !rendered.contains(secret),
                "a job payload carries {secret:?}: {rendered}"
            );
        }
    }
    let rendered_outcome = outcome.body.to_string();
    assert!(!rendered_outcome.contains(OTP_CODE), "{rendered_outcome}");
    assert!(
        !rendered_outcome.contains("SECRET-LOGIN-PASSWORD"),
        "{rendered_outcome}"
    );
}

async fn create_document(
    running: &support::Running,
    title: &str,
    content_type: &str,
    bytes: &[u8],
) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": base64(bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    body["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned()
}

/// The mux action validates its document pair and output name, and enqueues exactly one ffmpeg
/// job whose payload the dispatcher can read: two pinned inputs and one declared `video/mp4`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn media_mux_declares_its_inputs_and_output() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let video = create_document(&running, "compiled video", "video/mp4", &tiny_mp4()).await;
    let audio = create_document(&running, "narration", "audio/wav", &wav()).await;

    let (status, body) = running
        .invoke(
            "media.mux_video",
            "dev:alice",
            json!({
                "video_document": video,
                "audio_document": audio,
                "output_name": "walkthrough-narrated.mp4",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["kind"], json!(MUX_KIND));
    let job_id = body["output"]["job_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the mux job id");

    let payload: Value =
        sqlx::query_scalar("SELECT payload FROM job WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(job_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the mux job payload");
    assert_eq!(payload["params"]["video_url"], json!("inputs/video.mp4"));
    assert_eq!(
        payload["params"]["audio_url"],
        json!("inputs/narration.wav")
    );
    assert_eq!(payload["params"]["name"], json!("walkthrough-narrated.mp4"));
    assert!(
        payload["params"].get("video_document").is_none()
            && payload["params"].get("audio_document").is_none(),
        "the document ids are input-only, never echoed into the executor's params: {payload}"
    );

    // The payload is the dispatcher's own type, with two pinned inputs and one closed output.
    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload.clone()).expect("the dispatcher reads this payload");
    assert_eq!(envelope.inputs.len(), 2, "{payload}");
    let names: Vec<&str> = envelope
        .inputs
        .iter()
        .map(|input| input.name.as_str())
        .collect();
    assert!(
        names.contains(&"video.mp4") && names.contains(&"narration.wav"),
        "{payload}"
    );
    assert_eq!(envelope.outputs.len(), 1);
    assert_eq!(envelope.outputs[0].name, "walkthrough-narrated.mp4");
    assert_eq!(envelope.outputs[0].content_type, "video/mp4");
    assert_eq!(envelope.outputs[0].max_bytes, 256 * 1024 * 1024);

    // The declared hash is the document's own, so the pod re-checks its download.
    let video_hash: Option<String> =
        sqlx::query_scalar("SELECT content_hash FROM document WHERE id = $1")
            .bind(Uuid::parse_str(&video).expect("video id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the video document hash");
    let video_input = envelope
        .inputs
        .iter()
        .find(|input| input.name == "video.mp4")
        .expect("the video input");
    assert_eq!(video_input.sha256, video_hash.expect("a stored hash"));
    assert_eq!(video_input.content_type, "video/mp4");

    // Validation is field-scoped and enqueues nothing: a path is not a bare name, an unknown
    // member is refused, and a document this tenant does not have is refused.
    let refusals = [
        json!({
            "video_document": video,
            "audio_document": audio,
            "output_name": "../escape.mp4",
        }),
        json!({
            "video_document": video,
            "audio_document": audio,
            "music": "bed.mp3",
        }),
        json!({
            "video_document": video,
            "audio_document": Uuid::new_v4().to_string(),
        }),
    ];
    for input in refusals {
        let (status, body) = running
            .invoke(
                "media.mux_video",
                "dev:alice",
                input.clone(),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{input} was not refused: {body}");
    }
    let jobs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = $2")
            .bind(seeded.tenant_id)
            .bind(MUX_KIND)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the mux jobs");
    assert_eq!(jobs, 1, "a refused input enqueues nothing");
}

/// DF-U4.2 — a narration naming a stored `audio/wav` document instead of text skips
/// `produce.speech` (no synthesis call) and muxes that supplied document as the narration input;
/// the mux leg encodes AAC at 48 kHz stereo.
/// @verify=DF-U4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn supplied_audio_document_is_muxed() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let audio = create_document(&running, "supplied narration", "audio/wav", &wav()).await;
    let audio_id = Uuid::parse_str(&audio).expect("the supplied audio document id");

    // A speech stub that would answer 200 if the narration leg wrongly synthesised, plus the
    // licence credential so a stray synthesis would succeed and show up as a hit.
    let (speech, speech_hits) = stub_speech_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &speech, None).await;
    seal_licence_token(&pg, &seeded).await;

    // Narration validation: exactly one of text and audio_document.
    for invalid in [
        json!({"text": "spoken", "audio_document": audio_id.to_string()}),
        json!({}),
    ] {
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(
                &seeded,
                json!({
                    "html": "<html><body>invalid narration</body></html>",
                    "narration": invalid,
                }),
            ),
        )
        .await
        .expect_err("a narration must name exactly one of text and audio_document");
        assert_eq!(error.status, 422, "{error:?}");
    }

    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::Succeeds);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "html": "<html><body>supplied audio narration</body></html>",
                "record": {"duration_ms": 2500},
                "narration": {"audio_document": audio_id.to_string()},
            }),
        ),
    )
    .await
    .expect("the supplied-audio composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        speech_hits.load(Ordering::SeqCst),
        0,
        "a supplied audio document skips produce.speech entirely"
    );
    let muxed_id = outcome.body["output"]["document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the muxed video document id");
    assert_ne!(
        muxed_id, audio_id,
        "the muxed deliverable is its own document, not the supplied audio"
    );

    // The chain is record → compile → mux (no speech leg); the mux job consumes the supplied
    // document as its narration input.
    let jobs: Vec<(String, String, Value)> = sqlx::query_as(
        "SELECT kind, status, payload
           FROM job
          WHERE tenant_id = $1 AND kind IN ($2, $3)
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(COMPILE_KIND)
    .bind(MUX_KIND)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the composed media jobs");
    let mux_jobs: Vec<&(String, String, Value)> = jobs
        .iter()
        .filter(|(kind, _, _)| kind.as_str() == MUX_KIND)
        .collect();
    assert_eq!(mux_jobs.len(), 1, "one mux leg: {jobs:?}");
    let (_, mux_status, mux) = mux_jobs[0];
    assert_eq!(mux_status.as_str(), "succeeded", "{mux}");
    assert_eq!(mux["params"]["audio_url"], json!("inputs/narration.wav"));
    assert_eq!(
        mux["params"]["name"],
        json!("walkthrough-narrated.mp4"),
        "the composer names the narrated deliverable"
    );
    let inputs = mux["inputs"].as_array().expect("the mux job's inputs");
    let audio_input = inputs
        .iter()
        .find(|input| input["name"] == json!("narration.wav"))
        .unwrap_or_else(|| panic!("no narration.wav input in {mux}"));
    assert_eq!(
        audio_input["document_id"],
        json!(audio_id.to_string()),
        "the supplied WAV document is the mux audio input, not a synthesis output"
    );

    // No synthesis document or narration step was stored.
    let narration_docs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2 AND meta ->> 'step' = 'narration'",
    )
    .bind(seeded.tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the composer's narration documents");
    assert_eq!(narration_docs, 0, "no synthesis narration document exists");

    // The mux leg encodes the narration as AAC at 48 kHz stereo (apps/media/src/ffmpeg/mux.rs).
    let mux_source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("crates")
            .parent()
            .expect("repo root")
            .join("apps/media/src/ffmpeg/mux.rs"),
    )
    .expect("the media mux leg is in the tree");
    assert!(
        mux_source.contains("\"-c:a\",\n        \"aac\""),
        "the mux leg encodes AAC"
    );
    assert!(
        mux_source.contains("\"-ar\",\n        \"48000\""),
        "the mux leg resamples the narration to 48 kHz"
    );
    assert!(
        mux_source.contains("\"-ac\",\n        \"2\""),
        "the mux leg writes stereo audio"
    );
}
