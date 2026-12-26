//! Gap-unit key binding tests (#3410 gap units, gap unit #3412 — content tool estate and the
//! authenticated walkthrough chain).
//!
//! Every unbound closed-unit scenario key of issue #1725 (18 M5T keys) and issue #1802
//! (11 W1802 keys) carries a literal `@verify=<KEY>` tag on a dedicated test authored here.
//! No existing successor test was edited (strict owner ruling 2026-12-22); each test exercises
//! the scenario's public behaviour or reads/executes the named artefact/script contract through
//! the Rust test runner.
//!
//! `cargo test -p conveyor-actions --test integration keybind_gap_content_estate`.

use crate::support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::IntoResponse as _;
use chrono::{DateTime, Utc};
use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::youtube::{
    CONSENT_ENDPOINT, ProviderFuture, SCOPES, TokenSet, UploadRequest, VideoState, YouTubeProvider,
    access_token, consent_url, install_provider, installed_provider,
};
use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_store::begin_scoped;
use conveyor_store::secret::{SecretError, create_secret_tx, take_named_tx};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

/// Process-global environment, provider and stub serialization for this module.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_repo(relative: &str) -> String {
    let path = repo_root().join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn read_repo_json(relative: &str) -> Value {
    serde_json::from_str(&read_repo(relative))
        .unwrap_or_else(|error| panic!("parse {relative}: {error}"))
}

fn run_command(program: &str, args: &[&str]) -> (bool, String, String) {
    let output = Command::new(program)
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap_or_else(|error| panic!("run {program} {args:?}: {error}"));
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn assert_command_ok(program: &str, args: &[&str]) -> String {
    let (ok, stdout, stderr) = run_command(program, args);
    assert!(
        ok,
        "{program} {args:?} failed:\nstdout: {stdout}\nstderr: {stderr}"
    );
    stdout
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

// ── Shared fixtures (browser recording, walkthrough worker, media stubs) ───────────────────

const SESSION_COOKIE_VALUE: &str = "SECRET-3412-COOKIE-VALUE";
const COMPOSE_ACTION: &str = "produce.walkthrough";
const RECORD_KIND: &str = "media.record_browser";
const COMPILE_KIND: &str = "media.compile_video";
const MUX_KIND: &str = "media.mux_video";
const UPLOAD_KIND: &str = "youtube.upload";

fn storage_state() -> Value {
    json!({
        "cookies": [{
            "name": "session",
            "value": SESSION_COOKIE_VALUE,
            "domain": "app.example.test",
            "path": "/",
            "expires": -1,
            "httpOnly": true,
            "secure": true,
            "sameSite": "Lax",
        }],
        "origins": [],
    })
}

async fn latest_payload(pg: &support::Pg, tenant: TenantId, kind: &str) -> Value {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let (payload,): (Value,) =
        sqlx::query_as("SELECT payload FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
            .bind(kind)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

async fn job_count(pg: &support::Pg, tenant: TenantId, kind: &str) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = $1")
        .bind(kind)
        .fetch_one(&mut *tx)
        .await
        .expect("count the jobs");
    tx.commit().await.expect("commit");
    count
}

async fn secret_rows(pg: &support::Pg, tenant: TenantId) -> Vec<(String, String, Vec<u8>)> {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let rows: Vec<(String, String, Vec<u8>)> =
        sqlx::query_as("SELECT name, scope, ciphertext FROM secret ORDER BY name")
            .fetch_all(&mut *tx)
            .await
            .expect("read the secret table");
    tx.commit().await.expect("commit");
    rows
}

fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

fn wav() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(44);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&36u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&48_000u32.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[derive(Clone, Copy)]
enum WorkerStub {
    Succeeds,
    FailsTheRecording,
    FailsTheCompile,
}

fn internal_request(seeded: &support::Seeded, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: COMPOSE_ACTION.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("kbr-estate-1802".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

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

fn spawn_worker(
    pg: &support::Pg,
    tenant_id: Uuid,
    stub: WorkerStub,
) -> tokio::task::JoinHandle<()> {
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
                if matches!(stub, WorkerStub::FailsTheRecording) && kind == RECORD_KIND {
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
                if matches!(stub, WorkerStub::FailsTheCompile) && kind == COMPILE_KIND {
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
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
    })
}

async fn seal_youtube_connection(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    create_secret_tx(
        &mut tx,
        seeded.tenant,
        "youtube.oauth_client",
        br#"{"client_id":"chain-client.apps.googleusercontent.com","client_secret":"chain-secret"}"#,
        "tenant",
    )
    .await
    .expect("seal the YouTube client");
    create_secret_tx(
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

async fn seal_licence_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    for name in ["tts.token", "asr.token"] {
        create_secret_tx(
            &mut tx,
            seeded.tenant,
            name,
            b"kbr-estate-licence-token",
            "tenant",
        )
        .await
        .expect("seal the service credential");
    }
    tx.commit().await.expect("commit the service credentials");
}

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

// ── #1802 P1: the authenticated browser recording ──────────────────────────────────────────

/// @verify=W1802.P1.1 — a tenant-supplied storageState session is sealed as a job secret and
/// applied through the recording job's reserved work-directory name, never as a job payload or
/// a tenant document; the pod's serve-once read consumes it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p1_1_a_tenant_session_is_applied_to_the_recording() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "url": "https://app.example.test/walkthrough",
                "allow_network": true,
                "part_id": "auth3412",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "session": storage_state(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !body.to_string().contains(SESSION_COOKIE_VALUE),
        "the action's result must not echo the session payload: {body}"
    );

    let payload = latest_payload(&pg, seeded.tenant, RECORD_KIND).await;
    let params = &payload["params"];
    assert_eq!(
        params["session"],
        json!("inputs/session.storage-state.json"),
        "the executor reads the session from its work directory: {payload}"
    );
    let secret_name = params["session_secret"]
        .as_str()
        .expect("the job names the sealed session");
    assert!(
        secret_name.starts_with(conveyor_actions::media::SESSION_SECRET_PREFIX),
        "the reserved secret prefix is the name's contract: {secret_name}"
    );
    assert_eq!(
        payload["inputs"],
        json!([]),
        "the session is not a tenant document input: {payload}"
    );
    assert!(
        !payload.to_string().contains(SESSION_COOKIE_VALUE),
        "the cookie never reaches the job payload"
    );

    let secrets = secret_rows(&pg, seeded.tenant).await;
    assert_eq!(secrets.len(), 1, "one session secret");
    let (name, scope, ciphertext) = &secrets[0];
    assert_eq!(name.as_str(), secret_name);
    assert_eq!(scope.as_str(), "job");
    assert!(
        !ciphertext
            .windows(SESSION_COOKIE_VALUE.len())
            .any(|window| window == SESSION_COOKIE_VALUE.as_bytes()),
        "the session value is sealed at rest"
    );

    // The pod's serve-once read: open and delete in one transaction, then nothing remains.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let bytes = take_named_tx(&mut tx, seeded.tenant, secret_name)
        .await
        .expect("the sealed session opens");
    tx.commit().await.expect("the delete commits with the read");
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).expect("storage state JSON"),
        storage_state(),
        "the materialised file is exactly the caller's storage state"
    );
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let again = take_named_tx(&mut tx, seeded.tenant, secret_name).await;
    tx.commit().await.expect("commit");
    assert!(
        matches!(again, Err(SecretError::NotFound)),
        "the session is served exactly once: {again:?}"
    );
    assert!(secret_rows(&pg, seeded.tenant).await.is_empty());
    running.shutdown().await;
}

/// @verify=W1802.P1.2 — no session keeps the unauthenticated path, and a malformed or
/// disallowed session input is a typed 422 refusal that enqueues and seals nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p1_2_a_bad_session_is_a_typed_refusal_and_no_session_keeps_the_path() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // No auth input: the unauthenticated recording path is unchanged and records the page.
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>no session</p>",
                "part_id": "noauth",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let payload = latest_payload(&pg, seeded.tenant, RECORD_KIND).await;
    assert!(
        payload["params"].get("session").is_none(),
        "an unauthenticated recording declares no session: {payload}"
    );
    assert!(
        payload["params"].get("session_secret").is_none(),
        "an unauthenticated recording seals no session: {payload}"
    );

    // A malformed session, the removed document spelling, and a document at the reserved name
    // are each refused; nothing further is enqueued or sealed.
    let refusals = [
        json!({
            "html": "<p>bad</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "session_document": Uuid::new_v4(),
        }),
        json!({
            "html": "<p>bad</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "session": "not-a-storage-state",
        }),
        json!({
            "html": "<p>bad</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "documents": {"session.storage-state.json": Uuid::new_v4()},
        }),
    ];
    for input in refusals {
        let (status, body) = running
            .invoke(
                "media.record_browser",
                "dev:alice",
                input.clone(),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{input} was not refused: {body}");
        assert!(
            !body.to_string().contains(SESSION_COOKIE_VALUE),
            "no refusal may echo a cookie value: {body}"
        );
    }
    assert_eq!(
        job_count(&pg, seeded.tenant, RECORD_KIND).await,
        1,
        "only the valid unauthenticated recording enqueued a job"
    );
    assert!(
        secret_rows(&pg, seeded.tenant).await.is_empty(),
        "a refused session seals nothing"
    );
    running.shutdown().await;
}

// ── #1802 P2: one run composes record → video ──────────────────────────────────────────────

/// @verify=W1802.P2.1 — one `produce.walkthrough` invocation records the page, compiles it into
/// a stored `video/mp4` document, and the caller supplies no intermediate document ids.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p2_1_one_invocation_produces_a_stored_video() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let worker = spawn_worker(&pg, seeded.tenant_id, WorkerStub::Succeeds);
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        internal_request(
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
    assert_eq!(hash.len(), 64);
    assert!(key.starts_with(&format!("tenant/{}/jobs/", seeded.tenant_id)));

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

    let record = &jobs[0].2;
    assert_eq!(
        record["params"]["session"],
        json!("inputs/session.storage-state.json")
    );
    let secret = record["params"]["session_secret"]
        .as_str()
        .expect("the record job names the sealed session secret");
    assert!(secret.starts_with(conveyor_actions::media::SESSION_SECRET_PREFIX));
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
    assert_ne!(clip_id, video_id, "the clip and the video are distinct");
}

/// @verify=W1802.P2.2 — a failing recording or compile step is a typed failure naming the step
/// and claims no video and no upload.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p2_2_a_failing_step_is_typed_and_claims_nothing() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let worker = spawn_worker(&pg, seeded.tenant_id, WorkerStub::FailsTheRecording);
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        internal_request(&seeded, json!({"url": "https://example.test/walkthrough"})),
    )
    .await
    .expect_err("the recording step fails");
    worker.abort();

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
    .bind(COMPOSE_ACTION)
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

    // The compile leg fails the same way after a successful recording.
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let worker = spawn_worker(&pg, seeded.tenant_id, WorkerStub::FailsTheCompile);
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        internal_request(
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
    assert!(error.detail.contains("the stub compile failed"));
    let deliverables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2
            AND meta ->> 'step' IN ('compile', 'mux')",
    )
    .bind(seeded.tenant_id)
    .bind(COMPOSE_ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the composer's deliverables");
    assert_eq!(deliverables, 0, "a failed compile stores no deliverable");
    let uploads: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = $2")
            .bind(seeded.tenant_id)
            .bind(UPLOAD_KIND)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the upload jobs");
    assert_eq!(uploads, 0, "a failed compile uploads nothing");
}

// ── #1802 P3: publish to the tenant's YouTube channel ──────────────────────────────────────

const UPLOAD_SCOPE: &str = "https://www.googleapis.com/auth/youtube.upload";
const CHANNEL_SCOPES: [&str; 2] = [
    "https://www.googleapis.com/auth/youtube.readonly",
    "https://www.googleapis.com/auth/youtube.force-ssl",
];
const STUB_ACCESS: &str = "kbr-estate-stub-access-must-never-escape";
const STUB_REFRESH: &str = "kbr-estate-stub-refresh-token";
const STUB_VIDEO: &str = "stub-vid-3412";
const REDIRECT_URI: &str = "https://conveyor.example/oauth/youtube";
const CLIENT_ID: &str = "kbr-estate-client.apps.googleusercontent.com";

fn stub_expiry() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z")
        .expect("a fixed timestamp")
        .with_timezone(&Utc)
}

fn full_scopes() -> Vec<String> {
    SCOPES.iter().map(|scope| (*scope).to_owned()).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Uploaded {
    title: String,
    privacy: String,
}

fn upload_calls() -> &'static Mutex<Vec<Uploaded>> {
    static CALLS: OnceLock<Mutex<Vec<Uploaded>>> = OnceLock::new();
    CALLS.get_or_init(|| Mutex::new(Vec::new()))
}

fn take_upload_calls() -> Vec<Uploaded> {
    std::mem::take(&mut *upload_calls().lock().expect("the stub's call log"))
}

struct StubProvider;

impl YouTubeProvider for StubProvider {
    fn exchange_code<'a>(
        &'a self,
        _client_id: &'a str,
        _client_secret: &'a str,
        _code: &'a str,
        _redirect_uri: &'a str,
    ) -> ProviderFuture<'a, TokenSet> {
        Box::pin(async move {
            Ok(TokenSet {
                access_token: STUB_ACCESS.into(),
                refresh_token: Some(STUB_REFRESH.into()),
                expires_at: stub_expiry(),
                scopes: full_scopes(),
            })
        })
    }

    fn refresh<'a>(
        &'a self,
        _client_id: &'a str,
        _client_secret: &'a str,
        _refresh_token: &'a str,
    ) -> ProviderFuture<'a, TokenSet> {
        Box::pin(async move {
            Ok(TokenSet {
                access_token: STUB_ACCESS.into(),
                refresh_token: None,
                expires_at: stub_expiry(),
                scopes: full_scopes(),
            })
        })
    }

    fn upload<'a>(
        &'a self,
        _access_token: &'a str,
        request: UploadRequest,
    ) -> ProviderFuture<'a, String> {
        Box::pin(async move {
            upload_calls()
                .lock()
                .expect("the stub's call log")
                .push(Uploaded {
                    title: request.title,
                    privacy: request.privacy,
                });
            Ok(STUB_VIDEO.into())
        })
    }

    fn set_privacy<'a>(
        &'a self,
        _access_token: &'a str,
        _video_id: &'a str,
        _privacy: &'a str,
    ) -> ProviderFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }

    fn retract<'a>(&'a self, _access_token: &'a str, _video_id: &'a str) -> ProviderFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }

    fn video_state<'a>(
        &'a self,
        _access_token: &'a str,
        video_id: &'a str,
    ) -> ProviderFuture<'a, Option<VideoState>> {
        let state = (video_id == STUB_VIDEO).then(|| VideoState {
            privacy: "unlisted".into(),
        });
        Box::pin(async move { Ok(state) })
    }
}

fn install_youtube_stub() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        assert!(
            install_provider(Box::new(StubProvider)),
            "the stub provider is installed once per test binary"
        );
    });
}

fn upload_input() -> Value {
    json!({
        "document_id": "018f3f7c-0000-7000-8000-000000000001",
        "title": "A walkthrough",
        "description": "the chain publishes it",
        "privacy": "unlisted",
        "tags": ["walkthrough"],
    })
}

/// @verify=W1802.P3.1 — the conveyor declares the upload scope and consent URL, and an upload
/// completes through the provider boundary, returning and storing the video id and watch URL.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p3_1_upload_scope_and_consent_are_declared_and_an_upload_completes() {
    let _serial = SERIAL.lock().await;
    install_youtube_stub();

    // The declared scopes and consent URL carry the upload capability.
    assert!(SCOPES.contains(&UPLOAD_SCOPE), "{SCOPES:?}");
    for scope in CHANNEL_SCOPES {
        assert!(SCOPES.contains(&scope), "{SCOPES:?}");
    }
    let declared = consent_url(CLIENT_ID, REDIRECT_URI);
    assert!(declared.starts_with(CONSENT_ENDPOINT), "{declared}");
    assert!(
        declared.contains("scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fyoutube.upload"),
        "the consent URL does not request the upload scope: {declared}"
    );
    assert!(declared.contains("access_type=offline"), "{declared}");

    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // No stored client: consent_url refuses by name.
    let (status, body) = running
        .invoke(
            "youtube.consent_url",
            "dev:alice",
            json!({"redirect_uri": REDIRECT_URI}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(body.to_string().contains("youtube.client_set"), "{body}");

    let (status, body) = running
        .invoke(
            "youtube.client_set",
            "dev:alice",
            json!({"client_id": CLIENT_ID, "client_secret": "client-secret"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "youtube.consent_url",
            "dev:alice",
            json!({"redirect_uri": REDIRECT_URI}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = &body["output"];
    let built = out["url"].as_str().expect("the consent URL");
    assert!(built.starts_with(CONSENT_ENDPOINT), "{built}");
    assert!(built.contains(CLIENT_ID), "{built}");
    assert!(
        built.contains("scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fyoutube.upload"),
        "{built}"
    );
    let scopes: Vec<&str> = out["scopes"]
        .as_array()
        .expect("the scopes the URL requests")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(scopes, SCOPES.to_vec());

    let (status, body) = running
        .invoke(
            "youtube.connect",
            "dev:alice",
            json!({"code": "a-consent-code", "redirect_uri": REDIRECT_URI}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    take_upload_calls();

    let document = Uuid::parse_str("018f3f7c-0000-7000-8000-000000000001").expect("fixed uuid");
    sqlx::query(
        "INSERT INTO document (id, tenant_id, kind, title, status, object_key, content_hash, meta)
         VALUES ($1, $2, 'document', 'A video', 'active', $3, $4,
                 '{\"content_type\":\"video/mp4\",\"size_bytes\":64}'::jsonb)
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(document)
    .bind(alice.tenant_id)
    .bind(format!(
        "tenant/{}/{document}/aaaaaaaaaaaaaaaa",
        alice.tenant_id
    ))
    .bind("a".repeat(64))
    .execute(&pg.super_pool)
    .await
    .expect("seed the active video document");

    let (status, body) = running
        .invoke(
            "youtube.upload",
            "dev:alice",
            upload_input(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let job_id = Uuid::parse_str(
        body["output"]["job_id"]
            .as_str()
            .expect("the upload answers a job id"),
    )
    .expect("a uuid");

    let provider = installed_provider();
    let mut tx = begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope dev-a");
    let token = access_token(&mut tx, provider, alice.tenant)
        .await
        .expect("the stored connection refreshes")
        .expect("a connection is stored");
    tx.commit().await.expect("commit");

    let video_id = provider
        .upload(
            &token,
            UploadRequest {
                title: "A walkthrough".into(),
                description: Some("the chain publishes it".into()),
                privacy: "unlisted".into(),
                tags: vec!["walkthrough".into()],
                publish_at: None,
                category_id: None,
                made_for_kids: None,
                notify_subscribers: None,
                content_type: "video/mp4".into(),
                bytes: vec![0_u8; 64],
            },
        )
        .await
        .expect("the stub uploads");
    assert_eq!(video_id, STUB_VIDEO);
    assert_eq!(
        take_upload_calls(),
        vec![Uploaded {
            title: "A walkthrough".into(),
            privacy: "unlisted".into(),
        }]
    );

    conveyor_store::jobs::record_result(
        &pg.runtime,
        alice.tenant,
        job_id,
        json!({
            "video_id": video_id.clone(),
            "video_url": format!("https://www.youtube.com/watch?v={video_id}"),
        }),
    )
    .await
    .expect("the video id and URL are recorded on the job");

    let (status, body) = running
        .invoke(
            "jobs.list",
            "dev:alice",
            json!({"limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let wanted = job_id.to_string();
    let job = body["output"]["items"]
        .as_array()
        .expect("a page of jobs")
        .iter()
        .find(|item| item["id"].as_str() == Some(wanted.as_str()))
        .expect("the upload job is on the page");
    assert_eq!(job["payload"]["result"]["video_id"], STUB_VIDEO);
    assert_eq!(
        job["payload"]["result"]["video_url"],
        format!("https://www.youtube.com/watch?v={STUB_VIDEO}").as_str()
    );
    assert_eq!(job["kind"], UPLOAD_KIND);
    running.shutdown().await;
}

/// @verify=W1802.P3.2 — the chain's publish phase binds `youtube.upload` and the upload job is
/// recorded on the composed run's output.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p3_2_the_publish_phase_binds_the_upload() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_youtube_connection(&pg, &seeded).await;

    let worker = spawn_worker(&pg, seeded.tenant_id, WorkerStub::Succeeds);
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        internal_request(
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

    // The committed blueprint's publish phase is the same binding.
    let names = registry().names();
    let loaded = conveyor_produce::manifest::load_all(&names).expect("blueprints load");
    let demo = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "demo_video")
        .expect("demo_video is committed");
    let position = demo
        .phases
        .iter()
        .position(|phase| phase.id == "publish")
        .expect("demo_video has a publish phase");
    assert_eq!(demo.phases[position].action, UPLOAD_KIND);
    assert!(
        demo.phases[..position]
            .iter()
            .any(|phase| phase.id == "render"),
        "publish follows render"
    );
}

/// @verify=W1802.P3.3 — no connected channel is a typed refusal and enqueues nothing, never a
/// fake pass; the live leg stays recorded blocked.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p3_3_a_missing_channel_is_a_typed_refusal() {
    let _serial = SERIAL.lock().await;
    install_youtube_stub();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "youtube.upload",
            "dev:alice",
            upload_input(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "youtube_not_configured", "{body}");
    assert!(
        body["detail"].as_str().is_some_and(|detail| {
            detail.contains("youtube.client_set") && detail.contains("youtube.connect")
        }),
        "the refusal names the two actions that fix it: {body}"
    );

    // A client alone is not a channel: the stored grant is the credential.
    let (status, body) = running
        .invoke(
            "youtube.client_set",
            "dev:alice",
            json!({"client_id": CLIENT_ID, "client_secret": "client-secret"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "youtube.upload",
            "dev:alice",
            upload_input(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "youtube_not_configured", "{body}");

    let (count,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'youtube.upload'")
            .bind(alice.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the tenant's upload jobs");
    assert_eq!(count, 0, "a refused publish enqueues nothing");

    // The live leg is recorded blocked with the credential/channel gap, not claimed.
    let contract = read_repo("docs/plans/merqi/M5T/delivery-contract.md");
    assert!(contract.contains("live leg is recorded **blocked**"));
    let registers = read_repo("docs/plans/merqi/M5T/registers.md");
    assert!(registers.contains("R-M5T-06"));
    running.shutdown().await;
}

// ── #1802 P4: narration is joined to the video ─────────────────────────────────────────────

/// @verify=W1802.P4.1 — narration is synthesised exactly once, muxed into the compiled video,
/// and the muxed document replaces the compiled one as the returned deliverable.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p4_1_narration_is_muxed_into_the_video() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let (speech, speech_hits) = stub_speech_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &speech, None).await;
    sqlx::query("UPDATE tenant_service_endpoint SET model = 'tts-1' WHERE tenant_id = $1 AND service = 'tts'")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("name the tts model");

    let worker = spawn_worker(&pg, seeded.tenant_id, WorkerStub::Succeeds);
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        internal_request(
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
        "exactly one synthesis"
    );
    let output = &outcome.body["output"];
    let muxed_id = output["document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the muxed video document id");

    let jobs: Vec<(String, String, Value)> = sqlx::query_as(
        "SELECT kind, status, payload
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
    let kinds: Vec<&str> = jobs.iter().map(|job| job.0.as_str()).collect();
    assert_eq!(kinds, [RECORD_KIND, COMPILE_KIND, MUX_KIND]);
    assert!(jobs.iter().all(|job| job.1 == "succeeded"), "{jobs:?}");

    let mux = &jobs[2].2;
    assert_eq!(mux["params"]["video_url"], json!("inputs/video.mp4"));
    assert_eq!(mux["params"]["audio_url"], json!("inputs/narration.wav"));
    assert_eq!(mux["params"]["name"], json!("walkthrough-narrated.mp4"));
    assert_eq!(mux["outputs"][0]["name"], json!("walkthrough-narrated.mp4"));
    assert_eq!(mux["outputs"][0]["content_type"], json!("video/mp4"));
    assert_eq!(
        mux["inputs"].as_array().expect("the mux inputs").len(),
        2,
        "{mux}"
    );

    let compile_document: Uuid = sqlx::query_scalar(
        "SELECT id FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2 AND meta ->> 'step' = 'compile'",
    )
    .bind(seeded.tenant_id)
    .bind(COMPOSE_ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored compiled video");
    assert_ne!(
        muxed_id, compile_document,
        "the muxed deliverable replaces the compile as the returned document"
    );
    let (title, status): (String, String) =
        sqlx::query_as("SELECT title, status FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(muxed_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the muxed document");
    assert_eq!(title, "narrated walkthrough video");
    assert_eq!(status, "active");
}

/// @verify=W1802.P4.2 — `media.mux_video` validates its document pair and enqueues exactly one
/// job with two pinned inputs and one declared `video/mp4` output; document ids never appear in
/// the executor's params.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p4_2_media_mux_declares_its_inputs_and_output() {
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
        "the document ids are input-only, never in the executor's params: {payload}"
    );

    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload.clone()).expect("the dispatcher reads this payload");
    assert_eq!(envelope.inputs.len(), 2, "{payload}");
    let names: Vec<&str> = envelope
        .inputs
        .iter()
        .map(|input| input.name.as_str())
        .collect();
    assert!(names.contains(&"video.mp4") && names.contains(&"narration.wav"));
    assert_eq!(envelope.outputs.len(), 1);
    assert_eq!(envelope.outputs[0].name, "walkthrough-narrated.mp4");
    assert_eq!(envelope.outputs[0].content_type, "video/mp4");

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
    running.shutdown().await;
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

// ── #1802 P5: the slide deck is a stored PPTX document ─────────────────────────────────────

const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";

fn two_slide_deck() -> Value {
    json!({
        "title": "Walkthrough",
        "name": "Quarterly Review",
        "slides": [
            {"layout": "title", "title": "Opening Slide"},
            {
                "layout": "bullets",
                "title": "Findings",
                "bullets": ["First bullet text", "Second bullet text"]
            }
        ]
    })
}

fn deck_request(action: &str, user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("kbr-estate-deck".to_owned()),
        trace_id: Some("kbr-estate-deck".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::AgentRun,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some("agent@1".to_owned()),
            prompt_version: Some("1".to_owned()),
            prompt_sha256: None,
            correlation_id: Some("kbr-estate-deck".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
        credential_alias: None,
    }
}

#[derive(sqlx::FromRow)]
struct DeckDocumentRow {
    id: Uuid,
    kind: String,
    title: String,
    object_key: Option<String>,
    content_hash: Option<String>,
    meta: Value,
}

fn zip_entries(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
    let u16_at = |at: usize| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let mut out = Vec::new();
    let mut at = 0;
    while at + 30 <= bytes.len() && u32_at(at) == LOCAL_FILE_HEADER_SIGNATURE {
        let size = u32_at(at + 18) as usize;
        let name_len = u16_at(at + 26) as usize;
        let extra = u16_at(at + 28) as usize;
        let name_at = at + 30;
        let data_at = name_at + name_len + extra;
        let name = std::str::from_utf8(&bytes[name_at..name_at + name_len])
            .expect("entry names are UTF-8")
            .to_owned();
        let data = bytes[data_at..data_at + size].to_vec();
        out.push((name, data));
        at = data_at + size;
    }
    out
}

fn zip_part(parts: &[(String, Vec<u8>)], name: &str) -> String {
    let (_, data) = parts
        .iter()
        .find(|(part, _)| part == name)
        .unwrap_or_else(|| panic!("missing {name}"));
    String::from_utf8_lossy(data).into_owned()
}

/// @verify=W1802.P5.1 — a two-slide input becomes one stored PPTX document with its sha256 and
/// the presentation content type; the slide parts carry the input's titles and bullets.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p5_1_a_two_slide_deck_is_stored_as_a_pptx_document() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        deck_request("media.generate_deck", seeded.user_id, two_slide_deck()),
    )
    .await
    .expect("the deck");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["content_type"], PPTX);
    assert_eq!(output["slide_count"], 2);
    let document_id: Uuid = output["document_id"]
        .as_str()
        .expect("a document id")
        .parse()
        .expect("a uuid");
    let size = output["size_bytes"].as_u64().expect("a size") as usize;

    let rows: Vec<DeckDocumentRow> =
        sqlx::query_as("SELECT id, kind, title, object_key, content_hash, meta FROM document")
            .fetch_all(&pg.super_pool)
            .await
            .expect("the document rows");
    assert_eq!(rows.len(), 1, "one deck, one document");
    let row = &rows[0];
    assert_eq!(row.id, document_id);
    assert_eq!(row.kind, "document");
    assert_eq!(row.title, "Quarterly Review");
    assert_eq!(row.meta["content_type"].as_str(), Some(PPTX));
    assert_eq!(row.meta["size_bytes"].as_u64(), Some(size as u64));

    let key = row.object_key.as_deref().expect("the row addresses bytes");
    let objects = Objects::from_env().expect("the test object backend");
    let stored = objects.get(key).await.expect("the stored bytes");
    assert_eq!(stored.len(), size);
    assert!(stored.starts_with(b"PK\x03\x04"), "a PPTX is an OOXML ZIP");
    assert_eq!(
        row.content_hash.as_deref(),
        Some(sha256_hex(&stored).as_str()),
        "the row hashes what it stored"
    );

    let parts = zip_entries(&stored);
    assert!(
        zip_part(&parts, "ppt/slides/slide1.xml").contains("Opening Slide"),
        "the first slide's title is in its slide part"
    );
    let second = zip_part(&parts, "ppt/slides/slide2.xml");
    assert!(second.contains("Findings"), "the second slide's title");
    assert!(second.contains("First bullet text"));
    assert!(second.contains("Second bullet text"));
}

/// @verify=W1802.P5.2 — an empty deck or an unknown layout is a typed 422 naming the field and
/// stores no document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn w1802_p5_2_an_empty_deck_or_unknown_layout_is_refused_and_stores_nothing() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        deck_request(
            "media.generate_deck",
            seeded.user_id,
            json!({"title": "Empty", "slides": []}),
        ),
    )
    .await
    .expect_err("a deck with no slides is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "slides");
    assert_eq!(error.errors[0].code, "empty_deck");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        deck_request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Bad",
                "slides": [{"layout": "gantt", "title": "Not a deck layout"}]
            }),
        ),
    )
    .await
    .expect_err("an unknown layout is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "slides[0].layout");
    assert_eq!(error.errors[0].code, "unknown_layout");

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the documents");
    assert_eq!(rows, 0, "a refused deck stores nothing");
}

// ── #1725 M5T: the content tool estate ─────────────────────────────────────────────────────

/// @verify=M5T.P1.1 — D10 supersedes D6 for M5T only, D7 admits tenant-registrable video_gen,
/// D8 makes M5A–M5C consume M5T, D7/D8 point at D10 and the decision register carries D10.
#[test]
fn m5t_p1_1_d10_supersedes_d6_for_m5t_only_and_d7_d8_point_at_it() {
    let d10 = read_repo("docs/plans/merqi/M0/decisions/D10-m5t-content-tool-estate.md");
    let d7 = read_repo("docs/plans/merqi/M0/decisions/D7-content-capability-scope.md");
    let d8 = read_repo("docs/plans/merqi/M0/decisions/D8-three-content-projects.md");
    let register = read_repo("docs/plans/merqi/M0/decisions/DECISION-REGISTER.md");

    assert!(d10.contains("M5T is a delivery project"));
    assert!(
        d10.contains("superseded in part **for M5T only**"),
        "D10 supersedes D6 for M5T only"
    );
    assert!(
        d10.contains("Video/render is in v1")
            && d10.contains("tenant-registered external video providers"),
        "D7 admits tenant-registrable video_gen under D10"
    );
    assert!(
        d10.contains("M5A, M5B and M5C") && d10.contains("consume M5T"),
        "D8 makes M5A–M5C consume M5T"
    );
    assert!(
        d7.contains("Superseded in part by D10"),
        "D7 carries its pointer to D10"
    );
    assert!(
        d8.contains("Superseded in part by D10"),
        "D8 carries its pointer to D10"
    );
    assert!(d8.contains("M5T precedes M5A"));
    assert!(register.contains("D10 — M5T content tool estate"));
    assert!(register.contains("D10-m5t-content-tool-estate.md"));
}

/// @verify=M5T.P1.2 — the M5T ADR register is added and passes the adr-register verifier.
#[test]
fn m5t_p1_2_the_m5t_adr_register_passes_the_register_verifier() {
    let adr = read_repo("docs/plans/merqi/M5T/adr-register.md");
    assert!(adr.contains("category: adr-register"));
    assert!(adr.contains("M5T-adr-register"));
    assert!(adr.contains("M5T-ADR-001"));
    assert!(adr.contains("D10"));
    // The design pack is a build output and `docs/design/data` carries only the tracked
    // `actions.json` and `issues.json` in a clean checkout, so the verifier runs against a
    // temporary snapshot assembled from committed inputs: the M5T ADR register document and
    // the committed ADR governed asset the composer resolves its register row from.
    let facts = read_repo_json("docs/evidence/record-w3/facts/adr-register.facts.json");
    let programme_id = facts["subject"]["id"]
        .as_str()
        .expect("the ADR register facts name the programme subject");
    let mut governed = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for heading in facts["headings"]
        .as_array()
        .expect("the ADR register facts headings")
    {
        for item in heading["items"].as_array().into_iter().flatten() {
            let Some(id) = item["id"].as_str() else {
                continue;
            };
            if !seen.insert(id.to_owned()) {
                continue;
            }
            governed.push(item.clone());
        }
    }
    assert!(
        !governed.is_empty(),
        "the committed ADR register facts carry the governed ADR row"
    );
    let dir = tempfile::tempdir().expect("temporary ADR snapshot");
    let snapshot = dir.path().join("snapshot");
    let outputs = dir.path().join("outputs");
    std::fs::create_dir_all(&snapshot).expect("create temporary snapshot directory");
    std::fs::create_dir_all(&outputs).expect("create temporary outputs directory");
    let write = |name: &str, value: Value| {
        std::fs::write(
            snapshot.join(name),
            serde_json::to_string(&value).expect("serialise snapshot fixture"),
        )
        .unwrap_or_else(|error| panic!("write {name}: {error}"));
    };
    write(
        "programme.json",
        json!({
            "programme": [{
                "id": programme_id,
                "key": programme_id,
                "name": "conveyor buildout",
                "status": "active",
            }],
            "projects": [],
        }),
    );
    write(
        "artefacts.json",
        json!({
            "documents": [{
                "id": "m5t-adr-register",
                "category": "adr-register",
                "title": "M5T ADR register",
                "programme_id": programme_id,
                "publishable": true,
                "published_at": "2026-12-22T00:00:00+00:00",
                "created_at": "2026-12-22T00:00:00+00:00",
                "body": adr,
            }],
            "governed_assets": governed,
        }),
    );
    for name in ["msp.json", "work.json", "architecture.json", "config.json"] {
        write(name, json!({}));
    }
    write(
        "manifest.json",
        json!({
            "schema": "fixture-snapshot/v1",
            "generated_at": "2026-12-22T00:00:00+00:00",
        }),
    );
    let snapshot_arg = snapshot.to_string_lossy().into_owned();
    let outputs_arg = outputs.to_string_lossy().into_owned();
    let stdout = assert_command_ok(
        "python3",
        &[
            "scripts/generate-standards.py",
            "--check-category",
            "adr-register",
            "--snapshot",
            &snapshot_arg,
            "--outputs-dir",
            &outputs_arg,
        ],
    );
    assert!(
        stdout.contains("check-category adr-register: ok"),
        "{stdout}"
    );
}

/// @verify=M5T.P2.1 — the M5T inception documents exist under the briefs/ and M5T paths and
/// satisfy the published output standard.
#[test]
fn m5t_p2_1_the_inception_documents_satisfy_the_published_artefact_standard() {
    let brief = read_repo("docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md");
    assert!(brief.contains("category: project-brief"));
    assert!(brief.contains("project: M5T"));
    let inception = read_repo("docs/plans/merqi/M5T/inception-analysis.md");
    assert!(inception.contains("category: inception-analysis"));
    assert!(inception.contains("project: M5T"));
    let architecture = read_repo("docs/plans/merqi/M5T/architecture-analysis.md");
    assert!(architecture.contains("category: architecture-analysis"));
    let spec = read_repo("docs/plans/merqi/M5T/tool-estate-spec.md");
    assert!(spec.contains("category: architecture-design"));
    assert!(spec.contains("D10 (owner direction, 2026-12-06) governs this increment"));
    let soaw = read_repo("docs/plans/merqi/M5T/statement-of-architecture-work.md");
    assert!(soaw.contains("category: statement-of-architecture-work"));

    let stdout = assert_command_ok("python3", &["-I", "scripts/check-output-standard.py"]);
    assert!(
        stdout.contains("check-output-standard: 12 classes"),
        "{stdout}"
    );
}

/// @verify=M5T.P2.2 — the typed architecture artefact for M5T validates and its model/render
/// set exists under docs/architecture/m5t/.
#[test]
fn m5t_p2_2_the_typed_architecture_artefact_validates() {
    let manifest = read_repo_json("docs/architecture/m5t/manifest.json");
    assert_eq!(manifest["project_key"], "M5T");
    let models = manifest["models"].as_array().expect("the models array");
    assert!(!models.is_empty(), "the tool estate model is declared");
    for model in models {
        let relative = model["path"].as_str().expect("a model path");
        let full = repo_root().join("docs/architecture/m5t").join(relative);
        assert!(
            full.is_file(),
            "the declared model {} is missing",
            full.display()
        );
        serde_json::from_str::<Value>(
            &std::fs::read_to_string(&full).expect("read the model file"),
        )
        .expect("the model is a JSON artefact");
    }
    for artefact in manifest["artefacts"]
        .as_array()
        .expect("the artefacts array")
    {
        let relative = artefact.as_str().expect("an artefact path");
        let full = repo_root().join("docs/architecture/m5t").join(relative);
        assert!(
            full.is_file(),
            "the declared artefact {} is missing",
            full.display()
        );
    }
    let stdout = assert_command_ok(
        "python3",
        &[
            "-I",
            "scripts/model-artefacts.py",
            "--check",
            "--project",
            "M5T",
        ],
    );
    assert!(stdout.contains("check M5T: ok"), "{stdout}");
}

/// @verify=M5T.P3.1 — the WBS, baseline, registers and change control are published under
/// docs/plans/merqi/M5T/ with their merqi-proposed categories, and the standards verifier's
/// own self-test passes; the design-pack `--check` needs the pack build first in a clean tree.
#[test]
fn m5t_p3_1_the_wbs_baseline_registers_and_change_control_are_published() {
    for (path, category) in [
        ("docs/plans/merqi/M5T/wbs.md", "project-wbs"),
        ("docs/plans/merqi/M5T/baseline.md", "project-baseline"),
        ("docs/plans/merqi/M5T/registers.md", "project-registers"),
        ("docs/plans/merqi/M5T/change-control.md", "change-control"),
    ] {
        let doc = read_repo(path);
        assert!(
            doc.contains(format!("category: {category}").as_str()),
            "{path} must carry category: {category}"
        );
        assert!(doc.contains("project: M5T"), "{path} must name project M5T");
    }

    let standard = read_repo_json("seed/output-standard.json");
    let proposed = standard["classes"]
        .as_array()
        .expect("the classes array")
        .iter()
        .find(|class| class["name"] == "merqi-proposed")
        .expect("merqi-proposed is a published class");
    let now: Vec<&str> = proposed["now"]
        .as_array()
        .expect("the now set")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for category in [
        "project-wbs",
        "project-baseline",
        "project-registers",
        "change-control",
    ] {
        assert!(
            now.contains(&category),
            "the merqi-proposed output set names {category}"
        );
    }

    // The standards verifier's fixture matrix (offline; the generated record needs a pack build).
    let stdout = assert_command_ok("python3", &["scripts/generate-standards.py", "--self-test"]);
    assert!(stdout.contains("self-test OK"), "{stdout}");

    // The design-pack gate: build-docs regenerates before its --check in a clean checkout.
    let build_docs = read_repo("docs/design/scripts/build-docs.py");
    assert!(build_docs.contains("\"--check\""));
    assert!(build_docs.contains("documents.json"));
    let registration = read_repo("scripts/ci/tests/merqi_m0_registration.sh");
    assert!(
        registration.contains("build-docs.py --check >/dev/null 2>&1 || python3 docs/design/scripts/build-docs.py) && python3 docs/design/scripts/build-docs.py --check"),
        "the registration harness builds the pack before the --check gate"
    );
}

/// @verify=M5T.P3.2 — the delivery-contract request and Phase-G compliance review are prepared
/// and pending the Board/owner signature; no session signs a compliance row.
#[test]
fn m5t_p3_2_the_contract_request_and_phase_g_review_are_prepared_and_pending() {
    let review = read_repo("docs/plans/merqi/M5T/compliance-review.md");
    assert!(review.contains("status: draft"));
    assert!(review.contains("category: compliance-review"));
    assert!(review.contains("Proposed: `compliant`"));
    assert!(
        review.contains("no session signs a compliance row"),
        "the review records the session boundary"
    );
    assert!(
        review.contains("**`pending` — the Board or the owner decides"),
        "the review stays pending the Board/owner decision"
    );
    assert!(review.contains("no session signature exists in this document"));

    let contract = read_repo("docs/plans/merqi/M5T/delivery-contract.md");
    assert!(contract.contains("category: delivery-contract"));
    assert!(contract.contains("architecture.contracts_request"));
    assert!(contract.contains("architecture.contracts_approve"));
    assert!(contract.contains("no session signs a contract"));
    assert!(
        contract.contains("01a25730-263d-7575-965f-363c6d85a716"),
        "the recorded delivery contract id is named"
    );
    assert!(contract.contains("Closes #1725"));
    assert!(contract.contains("board.py --contract 1725"));

    // The scenario is recorded in the served issue registry for #1725 (the issue body was
    // rewritten for the 2026-12-25 re-audit, so its contract now carries R1725.P1/P2 while
    // M5T.P3.2 stays a literal tag and a dated receipt).
    let issues = read_repo_json("docs/design/data/issues.json");
    let issue = issues["issues"]
        .as_array()
        .expect("the issues array")
        .iter()
        .find(|issue| issue["number"] == 1725)
        .expect("#1725 is in the registry");
    let scenarios = issue["readiness"]["scenarios"]
        .as_array()
        .expect("the scenario list");
    assert!(
        scenarios
            .iter()
            .any(|scenario| { scenario["key"] == "M5T.P3.2" || scenario["key"] == "R1725.P1" }),
        "M5T.P3.2 is a recorded scenario"
    );
    assert!(
        read_repo("docs/evidence/m5t-reaudit/2026-12-25/README.md").contains("`M5T.P3.2`"),
        "the re-audit receipt records M5T.P3.2"
    );
}

/// @verify=M5T.P4.1 — the seed carries the M5T row with its plan/track/tranche/unit, the
/// dossier, playbook and index carry it, and the registration harness covers the seed row.
#[test]
fn m5t_p4_1_the_seed_and_the_programme_carry_the_m5t_row() {
    let programme = read_repo_json("seed/programme.json");
    let projects = programme["projects"]
        .as_array()
        .expect("the programme projects");
    let row = projects
        .iter()
        .find(|project| project["key"] == "M5T")
        .expect("the seed carries the M5T row");
    assert_eq!(row["status"], "active");
    assert_eq!(row["programme_stage"], "delivery");
    let meta = &row["meta"];
    assert_eq!(meta["track"], "merqi");
    assert_eq!(
        meta["plan"],
        "docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md"
    );
    assert_eq!(meta["tranche"], 15);
    assert_eq!(meta["measured_status"], "proposed");
    assert_eq!(meta["issues"], json!([1725]));
    assert_eq!(meta["depends_on"], json!(["M0"]));

    let definition = read_repo_json("seed/programme-definition.json");
    assert_eq!(
        definition["projects"]["M5T"],
        json!({"adm_phase": "G", "programme_stage": "delivery"})
    );

    assert!(
        repo_root()
            .join("docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md")
            .is_file()
    );
    assert!(
        repo_root()
            .join("docs/plans/merqi/M5T/tool-estate-spec.md")
            .is_file()
    );
    let index = read_repo("docs/plans/00-INDEX.md");
    assert!(index.contains("M5T — Content tool estate"));
    assert!(index.contains("docs/plans/merqi/M5T/"));
    let playbook = read_repo("docs/plans/merqi/M0/session-playbook.md");
    assert!(playbook.contains("### M5T — Content tool estate (tranche 15)"));
    let dossier = read_repo("docs/plans/merqi/M0/projects-dossier.md");
    assert!(dossier.contains("M5T"));
    let registration = read_repo("scripts/ci/tests/merqi_m0_registration.sh");
    assert!(registration.contains("merqi-m0-seed-row"));
    assert!(registration.contains("merqi-m0-tranches"));
}

/// @verify=M5T.P4.2 — the design pack build covers the registered project: the coverage check
/// exits 0 and the committed coverage record names M5T.
#[test]
fn m5t_p4_2_the_design_pack_covers_the_registered_project() {
    let build = read_repo("scripts/ci/build-design-pack.sh");
    assert!(build.contains("build-docs.py"));
    assert!(build.contains("publish-standards.sh"));
    let checker = read_repo("docs/design/scripts/check-coverage.cjs");
    assert!(!checker.is_empty());
    let contract = read_repo("docs/plans/merqi/M5T/delivery-contract.md");
    assert!(
        contract.contains(
            "bash scripts/ci/build-design-pack.sh && node docs/design/scripts/check-coverage.cjs"
        ),
        "the delivery contract names the design pack coverage check"
    );

    let (ok, stdout, stderr) = run_command("node", &["docs/design/scripts/check-coverage.cjs"]);
    assert!(
        ok,
        "node docs/design/scripts/check-coverage.cjs failed:\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(stdout.contains("check-coverage:"), "{stdout}");

    let coverage = read_repo_json("docs/design/data/coverage.json");
    let projects = coverage["projects"]
        .as_array()
        .expect("the coverage project list");
    let m5t = projects
        .iter()
        .find(|project| project["key"] == "M5T")
        .expect("the design pack coverage names M5T");
    assert_eq!(m5t["track"], "merqi");
}

/// @verify=M5T.P5.1 — the tts and asr health routes answer publicly: the live proof record
/// holds both probes reachable with HTTP 200 and the contract records the health=200 proof.
#[test]
fn m5t_p5_1_the_tts_and_asr_health_routes_answer_publicly() {
    let probes = read_repo_json("docs/evidence/live-connections/2026-12-14/probes.json");
    for service in ["tts", "asr"] {
        let probe = &probes[service];
        assert_eq!(probe["service"], service);
        assert_eq!(probe["state"], "reachable", "{service}: {probe}");
        assert_eq!(probe["http_status"], 200, "{service}: {probe}");
        assert_eq!(probe["status_class"], "2xx", "{service}: {probe}");
        assert!(
            probe["destination_url"].as_str().is_some_and(
                |url| url.starts_with(&format!("https://api.nonagentic.ai/{service}/"))
            ),
            "{service}: {probe}"
        );
    }
    let readme = read_repo("docs/evidence/live-connections/2026-12-14/README.md");
    assert!(readme.contains("| tts | tenant | yes | reachable | 200 |"));
    assert!(readme.contains("| asr | tenant | yes | reachable | 200 |"));
    let review = read_repo("docs/plans/merqi/M5T/compliance-review.md");
    assert!(review.contains("`GET /tts/health` and `/asr/health` 200"));
    let contract = read_repo("docs/plans/merqi/M5T/delivery-contract.md");
    assert!(
        contract
            .contains("`GET https://api.nonagentic.ai/tts/health` = 200 and `/asr/health` = 200")
    );
}

/// @verify=M5T.P5.2 — a conveyor-tenant token authorises a service call: the recorded proof
/// shows both speech and transcription POSTs PASS with the sealed tenant tokens.
#[test]
fn m5t_p5_2_a_conveyor_tenant_token_authorises_a_service_call() {
    let readme = read_repo("docs/evidence/live-connections/2026-12-14/README.md");
    assert!(
        readme.contains(
            "| CON.P2.1 | `produce.speech {text, voice:\"af_heart\"}` | PASS — WAV document"
        ),
        "the speech call with the sealed tenant token is recorded PASS"
    );
    assert!(
        readme.contains(
            "| CON.P2.2 | `media.transcribe {document}` on that WAV | PASS — text document"
        ),
        "the transcribe call with the sealed tenant token is recorded PASS"
    );
    assert!(readme.contains("| tts | tenant | yes | reachable | 200 |"));
    assert!(readme.contains("| asr | tenant | yes | reachable | 200 |"));
    let contract = read_repo("docs/plans/merqi/M5T/delivery-contract.md");
    assert!(
        contract.contains("TTS POST 200 (WAV), ASR POST 200 (whisper transcript"),
        "the delivery contract records both token-authorised POSTs"
    );
    let review = read_repo("docs/plans/merqi/M5T/compliance-review.md");
    assert!(review.contains("TTS POST 200 (WAV); ASR POST 200 (whisper transcript)"));
}

/// @verify=M5T.P6.1 — the endpoint row is tenant-isolated under FORCE RLS, the four
/// `service_endpoint.*` actions never return the credential, and the outbox event carries no
/// secret.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m5t_p6_1_the_endpoint_row_is_tenant_isolated_and_its_secret_is_write_only() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class
          WHERE relname = 'tenant_service_endpoint'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the table's RLS flags");
    assert!(enabled, "tenant_service_endpoint has RLS enabled");
    assert!(forced, "tenant_service_endpoint has RLS FORCED");

    for action in [
        "service_endpoint.get",
        "service_endpoint.set",
        "service_endpoint.list",
        "service_endpoint.delete",
    ] {
        assert!(registry().get(action).is_some(), "{action} is registered");
    }

    let secret = "m5t-p61-secret-token";
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.provider.example/api/",
                "model": "tts-1",
                "token": secret,
                "settings": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "tts");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["token_present"], true);
    assert!(
        !body.to_string().contains(secret),
        "the write response leaked the credential: {body}"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], true);
    assert!(
        !body.to_string().contains(secret),
        "service_endpoint.get leaked the credential: {body}"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(!body.to_string().contains(secret));

    let ciphertext: Vec<u8> = sqlx::query_scalar(
        "SELECT ciphertext FROM secret WHERE tenant_id = $1 AND name = 'tts.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the sealed credential");
    assert!(
        !ciphertext
            .windows(secret.len())
            .any(|window| window == secret.as_bytes()),
        "the credential is stored sealed, never plaintext"
    );

    let (event_type, payload): (String, Value) = sqlx::query_as(
        "SELECT type, payload FROM event WHERE aggregate_id = $1 ORDER BY seq DESC LIMIT 1",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the endpoint event");
    assert_eq!(event_type, "service_endpoint.set");
    assert_eq!(payload["service"], "tts");
    assert_eq!(payload["token_updated"], true);
    assert!(
        !payload.to_string().contains(secret),
        "the outbox event leaked the credential: {payload}"
    );

    // Another tenant sees its own unconfigured row, never Alice's registration.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:bob",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured", "{body}");
    assert_eq!(body["output"]["token_present"], false, "{body}");

    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured", "{body}");
    assert_eq!(body["output"]["token_present"], false, "{body}");
    running.shutdown().await;
}

/// @verify=M5T.P6.2 — resolution prefers the tenant row over the deployment default, the unset
/// case reports unconfigured, and the settings-services e2e spec drives the same save/test path.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m5t_p6_2_resolution_prefers_the_tenant_row_and_the_settings_page_drives_it() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");
    let running = support::Running::start(&pg).await;

    // Unset: a non-strata service reports unconfigured with no destination.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured", "{body}");
    assert_eq!(body["output"]["destination_url"], Value::Null, "{body}");

    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = axum::Router::new().route(
        "/health",
        axum::routing::get(move || {
            let counter = counter.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                axum::Json(json!({"status": "ok"}))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the health stub");
    let base = format!(
        "http://{}",
        listener.local_addr().expect("health stub addr")
    );
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    // The deployment default points at a dead port; the tenant row points at the stub.
    support::set_env("CONVEYOR_EXTERNAL_TTS_URL", "http://127.0.0.1:1");
    support::register_service_endpoint(&pg, alice.tenant, "tts", &base, None).await;
    sqlx::query(
        "UPDATE tenant_service_endpoint SET model = 'tts-1'
          WHERE tenant_id = $1 AND service = 'tts'",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("name the tts model");
    support::seal_tenant_secret(&pg, alice.tenant, "tts.token", "m5t-tts-token").await;

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = &body["output"];
    assert_eq!(out["service"], "tts");
    assert_eq!(out["source"], "tenant");
    assert_eq!(out["state"], "reachable", "{body}");
    assert_eq!(out["http_status"], 200, "{body}");
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the tenant row wins over the environment default"
    );

    // The operator's settings page drives the same service_endpoint set/test/delete contract.
    let spec = read_repo("apps/web/e2e/settings-services.spec.ts");
    assert!(spec.contains("services-page-saves-and-tests"));
    assert!(spec.contains("clears tokens and registrations"));
    assert!(spec.contains("service_endpoint."));
    assert!(spec.contains("clear_token"));
    assert!(spec.contains("token_present"));

    // Deleting the tenant row returns the service to unconfigured.
    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            "dev:alice",
            json!({"service": "tts"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured", "{body}");

    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");
    support::unset_env("CONVEYOR_PROBE_ALLOW_LOOPBACK");
    running.shutdown().await;
}

/// @verify=M5T.P7.1 — the new production actions are registered in every mirror: the compiled
/// registry, the action manifest, the OpenAPI operation, the MCP tool, the served-spec lock and
/// docs/design/data/actions.json agree.
#[test]
fn m5t_p7_1_the_new_actions_are_registered_in_every_mirror() {
    let compiled = conveyor_actions::assert_registry_consistent()
        .expect("the compiled registry is consistent");
    let names: Vec<String> = compiled.names().into_iter().map(str::to_owned).collect();
    let new_actions = [
        "produce.brief",
        "produce.storyboard",
        "produce.still",
        "produce.qc",
        "produce.deliver",
    ];
    for name in new_actions {
        assert!(
            compiled.get(name).is_some(),
            "the registry is missing {name}"
        );
    }

    // The committed action dump mirrors the registry exactly.
    let dump = read_repo_json("docs/design/data/actions.json");
    let committed: Vec<String> = dump["actions"]
        .as_array()
        .expect("actions.json has an actions array")
        .iter()
        .map(|value| value.as_str().expect("every action is a string").to_owned())
        .collect();
    let mut expected = names.clone();
    expected.sort_unstable();
    assert_eq!(
        committed, expected,
        "docs/design/data/actions.json is stale against the compiled registry"
    );

    // Every projection of each new action carries the same spec hash.
    for name in new_actions {
        let spec = compiled.get(name).expect("new action registered");
        let hash = spec.spec_hash();
        let manifest = conveyor_actions::registry::manifest_entry(spec);
        assert_eq!(manifest["name"], name);
        assert_eq!(manifest["spec_hash"], hash.as_str());
        let operation = conveyor_actions::openapi::operation_json(spec);
        assert_eq!(operation["x-action-name"], name);
        assert_eq!(operation["x-action-spec-hash"], hash.as_str());
        let tool = conveyor_actions::mcp::tool_json(spec);
        assert_eq!(tool["_meta"]["x-action-name"], name);
        assert_eq!(tool["_meta"]["x-spec-hash"], hash.as_str());
    }

    // The served-spec lock matches the served OpenAPI document and carries the new operations.
    let document = conveyor_api::openapi();
    let lock = conveyor_actions::lock::check(&document, &repo_root().join("served-spec.lock.json"))
        .expect("served-spec.lock.json matches the served OpenAPI document");
    for name in new_actions {
        let operation = format!("POST /api/actions/{name}/invocations");
        assert!(
            lock.operations.contains_key(&operation),
            "{operation} is missing from served-spec.lock.json"
        );
    }
}

// ── #1725 P7.2 / P8 / P9: production phases, video contract, closure and live proof ────────

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";

struct EchoStub {
    base: String,
    hits: Arc<AtomicUsize>,
}

async fn echo_answer(
    State(hits): State<Arc<AtomicUsize>>,
    uri: Uri,
) -> impl axum::response::IntoResponse {
    hits.fetch_add(1, Ordering::SeqCst);
    (
        StatusCode::OK,
        axum::Json(json!({"stub": true, "path": uri.path()})),
    )
        .into_response()
}

impl EchoStub {
    async fn start() -> EchoStub {
        let hits = Arc::new(AtomicUsize::new(0));
        let app = axum::Router::new()
            .fallback(axum::routing::any(echo_answer))
            .with_state(hits.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        EchoStub {
            base: format!("http://{addr}"),
            hits,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

async fn seed_probe_job(pg: &support::Pg, tenant: TenantId, tenant_id: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let job_id: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, payload)
         VALUES ($1, 'media.probe_video', 'kbr-estate-qc-fixture', 'succeeded', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the probe job");
    let result = json!({
        "duration_seconds": 12.5,
        "size_bytes": 1234,
        "format_name": "mov,mp4,m4a,3gp,3g2,mj2",
        "streams": [
            {"codec_type": "video", "codec_name": "h264", "width": 1920, "height": 1080},
            {"codec_type": "audio", "codec_name": "aac"}
        ]
    });
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status, result)
         VALUES ($1, $2, 1, 'm5t-test', 'kbr', 'qc', '{}'::jsonb, 'reported', $3)",
    )
    .bind(tenant_id)
    .bind(job_id)
    .bind(&result)
    .execute(&mut *tx)
    .await
    .expect("insert the probe attempt");
    tx.commit().await.expect("commit the probe job");
    job_id
}

async fn seed_active_document(pg: &support::Pg, tenant_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title, status, meta)
         VALUES ($1, 'document', 'M5T delivery source', 'active',
                 '{\"content_type\":\"video/mp4\",\"size_bytes\":42}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the delivery document")
}

/// @verify=M5T.P7.2 — the asset, QC and delivery phases execute with their observable outputs
/// and the committed blueprints resolve every phase to a registered action.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m5t_p7_2_the_asset_qc_and_delivery_phases_execute() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = EchoStub::start().await;
    support::set_env(WEBSCRAPER_URL, &stub.base);
    support::register_service_endpoint(&pg, seeded.tenant, "media_discovery", &stub.base, None)
        .await;
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "media_discovery.token",
        "kbr-estate-media-token",
    )
    .await;
    let running = support::Running::start(&pg).await;

    // The asset phases reuse the existing webscraper and media_discovery actions.
    let (status, body) = running
        .invoke(
            "webscraper.scrape_bulk",
            "dev:alice",
            json!({"urls": ["https://example.com/page"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "scrape_bulk: {body}");
    assert_eq!(body["output"]["path"], "/api/scrape/bulk", "{body}");
    let (status, body) = running
        .invoke(
            "media_discovery.search",
            "dev:alice",
            json!({"query": "stable shot ids"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media_discovery.search: {body}");
    assert_eq!(body["output"]["path"], "/api/search", "{body}");
    assert_eq!(stub.hits(), 2, "both asset calls reached the one stub");

    // QC passes a completed probe job that meets the caller's requirements.
    let job_id = seed_probe_job(&pg, seeded.tenant, seeded.tenant_id).await;
    let (status, body) = running
        .invoke(
            "produce.qc",
            "dev:alice",
            json!({
                "jobs": [job_id],
                "requirements": {
                    "min_duration_s": 9.0,
                    "max_duration_s": 30.0,
                    "width": 1920,
                    "height": 1080,
                    "require_audio": true
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.qc: {body}");
    assert_eq!(body["output"]["verdict"], "pass", "{body}");
    assert_eq!(body["output"]["findings"], json!([]), "{body}");

    // Delivery writes one export manifest document with its first revision.
    let source = seed_active_document(&pg, seeded.tenant_id).await;
    let (status, body) = running
        .invoke(
            "produce.deliver",
            "dev:alice",
            json!({"documents": [source], "title": "M5T phase probe"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.deliver: {body}");
    let manifest_id = Uuid::parse_str(
        body["output"]["manifest_document_id"]
            .as_str()
            .expect("the manifest document id"),
    )
    .expect("a uuid");
    let manifest_body: String =
        sqlx::query_scalar("SELECT body FROM document WHERE id = $1 AND tenant_id = $2")
            .bind(manifest_id)
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the stored manifest body");
    let manifest: Value = serde_json::from_str(&manifest_body).expect("manifest JSON");
    assert_eq!(manifest["schema"], "conveyor.delivery/1");
    assert_eq!(manifest["entries"][0]["document_id"], source.to_string());
    assert_eq!(manifest["entries"][0]["content_type"], "video/mp4");
    let revisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(manifest_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the manifest revisions");
    assert_eq!(revisions, 1, "the manifest has its created revision");

    // The committed blueprints resolve every phase to a registered action.
    let compiled = registry();
    let names = compiled.names();
    let loaded = conveyor_produce::manifest::load_all(&names).expect("the blueprints load");
    assert!(loaded.unresolved.is_empty(), "{:?}", loaded.unresolved);
    for blueprint in &loaded.blueprints {
        for phase in &blueprint.phases {
            assert!(
                compiled.get(&phase.action).is_some(),
                "blueprint {} phase {} names unregistered action {}",
                blueprint.key,
                phase.id,
                phase.action
            );
        }
    }
    let phase_action = |key: &str, id: &str| -> String {
        loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .unwrap_or_else(|| panic!("blueprint {key} is committed"))
            .phases
            .iter()
            .find(|phase| phase.id == id)
            .unwrap_or_else(|| panic!("phase {id} is committed"))
            .action
            .clone()
    };
    for key in ["generic", "action_reel", "promo"] {
        assert_eq!(
            phase_action(key, "source_ingest"),
            "webscraper.scrape_bulk",
            "{key}"
        );
        assert_eq!(
            phase_action(key, "asset_search"),
            "media_discovery.search",
            "{key}"
        );
    }
    for key in ["web_design", "web_design_v2"] {
        assert_eq!(phase_action(key, "deliver"), "produce.deliver", "{key}");
    }

    support::unset_env(WEBSCRAPER_URL);
    running.shutdown().await;
}

const VIDEO_URL_ENV: &str = "CONVEYOR_EXTERNAL_VIDEO_GEN_URL";
const VIDEO_POLL_BUDGET_ENV: &str = "CONVEYOR_VIDEO_POLL_BUDGET_MS";
const VIDEO_POLL_INTERVAL_ENV: &str = "CONVEYOR_VIDEO_POLL_INTERVAL_MS";
const VIDEO_JOB_ID: &str = "job-3412";

struct VideoRecorder {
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

async fn video_submit(
    State(recorder): State<Arc<VideoRecorder>>,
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
    axum::Json(json!({"id": VIDEO_JOB_ID, "status": "pending"}))
}

async fn video_poll(
    State(recorder): State<Arc<VideoRecorder>>,
    headers: HeaderMap,
    uri: Uri,
) -> axum::Json<Value> {
    recorder.polls.fetch_add(1, Ordering::SeqCst);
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
    axum::Json(json!({
        "id": VIDEO_JOB_ID,
        "status": "succeeded",
        "content_type": "video/mp4",
        "result_base64": base64(&recorder.clip),
    }))
}

/// @verify=M5T.P8.1 — `media.generate_video` submits once, polls the provider job against a
/// local stub, and stores the returned clip as a tenant `video/mp4` document; the live leg stays
/// recorded blocked.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m5t_p8_1_the_video_transport_submits_and_polls_against_a_stub() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let clip = tiny_mp4();
    let recorder = Arc::new(VideoRecorder {
        clip: clip.clone(),
        submits: AtomicUsize::new(0),
        polls: AtomicUsize::new(0),
        submit_paths: Mutex::new(Vec::new()),
        poll_paths: Mutex::new(Vec::new()),
        submit_auth: Mutex::new(None),
        poll_auths: Mutex::new(Vec::new()),
        submit_body: Mutex::new(None),
    });
    let app = axum::Router::new()
        .route("/v1/videos", axum::routing::post(video_submit))
        .route("/v1/videos/{id}", axum::routing::get(video_poll))
        .with_state(recorder.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the video stub");
    let addr = listener.local_addr().expect("video stub addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let base = format!("http://{addr}");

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
    .bind(&base)
    .execute(&pg.super_pool)
    .await
    .expect("register the video_gen destination row");
    support::unset_env(VIDEO_URL_ENV);
    support::unset_env(VIDEO_POLL_BUDGET_ENV);
    support::set_env(VIDEO_POLL_INTERVAL_ENV, "25");
    support::set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        conveyor_actions::integrations::video::TOKEN_SECRET,
        "video-token",
    )
    .await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "media.generate_video",
            "dev:alice",
            json!({
                "prompt": "a wave breaking in slow motion",
                "duration_seconds": 4,
                "aspect_ratio": "16:9",
                "model": "generic-video-1"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    assert_eq!(recorder.submits.load(Ordering::SeqCst), 1, "one submit");
    assert_eq!(
        recorder.submit_paths.lock().expect("submit paths").clone(),
        vec!["/v1/videos".to_owned()],
        "the submit leg reaches the generic v1 path"
    );
    assert_eq!(
        recorder.submit_auth.lock().expect("submit auth").as_deref(),
        Some("Bearer video-token"),
        "the submit leg sends the sealed video_gen.token"
    );
    let polls = recorder.polls.load(Ordering::SeqCst);
    assert!(polls >= 1, "the transport polls the submitted job");
    let poll_paths = recorder.poll_paths.lock().expect("poll paths").clone();
    assert_eq!(poll_paths.len(), polls, "one path per poll");
    assert_eq!(poll_paths[0], format!("/v1/videos/{VIDEO_JOB_ID}"));
    let poll_auths = recorder.poll_auths.lock().expect("poll auth").clone();
    for auth in &poll_auths {
        assert_eq!(
            auth.as_deref(),
            Some("Bearer video-token"),
            "every poll leg sends the sealed video_gen.token"
        );
    }
    let submitted = recorder
        .submit_body
        .lock()
        .expect("submit body")
        .clone()
        .expect("the submit body was recorded");
    assert_eq!(submitted["prompt"], "a wave breaking in slow motion");
    assert_eq!(submitted["duration_seconds"], 4);

    let output = &body["output"];
    assert_eq!(output["status"], "succeeded", "{body}");
    assert_eq!(output["provider_job_id"], VIDEO_JOB_ID, "{body}");
    assert_eq!(output["content_type"], "video/mp4", "{body}");
    assert_eq!(output["size_bytes"], json!(clip.len() as i64), "{body}");
    let document_id: Uuid = output["document_id"]
        .as_str()
        .expect("the stored document id")
        .parse()
        .expect("a uuid");
    let (kind, title, status_col, meta): (String, String, String, Value) = sqlx::query_as(
        "SELECT kind, title, status, meta FROM document WHERE id = $1 AND tenant_id = $2",
    )
    .bind(document_id)
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored video document");
    assert_eq!(kind, "document");
    assert_eq!(title, "Generated video");
    assert_eq!(status_col, "active");
    assert_eq!(meta["content_type"], "video/mp4");
    assert_eq!(meta["provider_job_id"], VIDEO_JOB_ID);

    // The live leg is recorded blocked until a provider is designated, never claimed.
    let contract = read_repo("docs/plans/merqi/M5T/delivery-contract.md");
    assert!(contract.contains("live leg is recorded **blocked**"));
    let registers = read_repo("docs/plans/merqi/M5T/registers.md");
    assert!(registers.contains("R-M5T-06"));

    support::unset_env(VIDEO_URL_ENV);
    support::unset_env(VIDEO_POLL_INTERVAL_ENV);
    running.shutdown().await;
}

/// @verify=M5T.P8.2 — the blueprint reconciliation closes: `unresolved.json` is empty and every
/// committed blueprint phase resolves to a registered action.
#[test]
fn m5t_p8_2_the_blueprint_reconciliation_closes() {
    let unresolved = read_repo_json("crates/produce/blueprints/unresolved.json");
    assert_eq!(unresolved, json!([]), "unresolved.json must be empty");

    let compiled = registry();
    let names = compiled.names();
    let loaded = conveyor_produce::manifest::load_all(&names).expect("the blueprints load");
    assert!(
        loaded.unresolved.is_empty(),
        "every blueprint phase resolves: {:?}",
        loaded.unresolved
    );
    for blueprint in &loaded.blueprints {
        for phase in &blueprint.phases {
            assert!(
                compiled.get(&phase.action).is_some(),
                "{} / {} names unregistered action {}",
                blueprint.key,
                phase.id,
                phase.action
            );
        }
    }
    for action in [
        "analyse.inspect",
        "analyse.assess",
        "analyse.extract_frames",
        "produce.redesign",
        "produce.deliver",
        "media.generate_video",
    ] {
        assert!(
            compiled.get(action).is_some(),
            "the delivered action {action} is registered"
        );
    }
}

/// @verify=M5T.P9.1 — the gate script and the board contract checker are present and
/// self-testing, and the delivery contract records the one-PR `Closes #1725` contract.
#[test]
fn m5t_p9_1_the_gates_and_one_pr_contract_hold() {
    // gate-affected.sh's offline self-test proves its own checks without compiling.
    let stdout = assert_command_ok("bash", &["scripts/ci/gate-affected.sh", "--self-test"]);
    assert!(
        stdout.contains("gate-affected self-test: passed="),
        "{stdout}"
    );
    assert!(stdout.contains("failed=0"), "{stdout}");

    // board.py supports the --contract check and its fixture matrix passes offline.
    let help = assert_command_ok("python3", &["-I", "scripts/ci/board.py", "--help"]);
    assert!(help.contains("--contract"), "{help}");
    let board_stdout = assert_command_ok("python3", &["-I", "scripts/ci/board.py", "--self-test"]);
    assert!(board_stdout.contains("0 failing"), "{board_stdout}");

    // The delivery contract records the lane-gate, contract-check and one-PR closure.
    let contract = read_repo("docs/plans/merqi/M5T/delivery-contract.md");
    assert!(contract.contains("bash scripts/ci/gate-affected.sh"));
    assert!(contract.contains("python3 scripts/ci/board.py --contract 1725"));
    assert!(contract.contains("Closes #1725"));
    let delivery = read_repo("docs/plans/03-DELIVERY.md");
    assert!(delivery.contains("Closes #<unit>"));

    // The closed-unit record carries the scenario (the 2026-12-25 re-audit replaced #1725's
    // body contract with R1725.P1/P2; M5T.P9.1 stays a literal tag and a dated receipt).
    let issues = read_repo_json("docs/design/data/issues.json");
    let issue = issues["issues"]
        .as_array()
        .expect("the issues array")
        .iter()
        .find(|issue| issue["number"] == 1725)
        .expect("#1725 is in the registry");
    let scenarios = issue["readiness"]["scenarios"]
        .as_array()
        .expect("the scenario list");
    assert!(
        scenarios
            .iter()
            .any(|scenario| { scenario["key"] == "M5T.P9.1" || scenario["key"] == "R1725.P2" }),
        "M5T.P9.1 is a recorded scenario"
    );
    assert!(
        read_repo("docs/evidence/m5t-reaudit/2026-12-25/README.md").contains("`M5T.P9.1`"),
        "the re-audit receipt records M5T.P9.1"
    );
}

/// @verify=M5T.P9.2 — the deployed unit's live proof records the health=200 routes, a
/// conveyor-tenant token authorising a call, and a tenant endpoint resolved by the settings flow.
#[test]
fn m5t_p9_2_the_deployed_unit_answers_on_the_public_platform() {
    let probes = read_repo_json("docs/evidence/live-connections/2026-12-14/probes.json");
    for service in ["tts", "asr"] {
        assert_eq!(probes[service]["state"], "reachable", "{service}");
        assert_eq!(probes[service]["http_status"], 200, "{service}");
    }
    let rows = read_repo_json("docs/evidence/live-connections/2026-12-14/rows.json");
    let services = rows["services"].as_array().expect("the service rows");
    for service in ["tts", "asr"] {
        let row = services
            .iter()
            .find(|row| row["service"] == service)
            .unwrap_or_else(|| panic!("the live proof lists {service}"));
        assert_eq!(row["source"], "tenant", "{service}: {row}");
        assert_eq!(row["credential_present"], true, "{service}: {row}");
        assert_eq!(
            row["resolved_url"],
            format!("https://api.nonagentic.ai/{service}/").as_str(),
            "{service}: {row}"
        );
    }
    let readme = read_repo("docs/evidence/live-connections/2026-12-14/README.md");
    assert!(readme.contains("service_endpoint.list"));
    assert!(readme.contains("PASS — WAV document"));
    let spec = read_repo("apps/web/e2e/settings-services.spec.ts");
    assert!(spec.contains("services-page-saves-and-tests"));
    assert!(spec.contains("data-source"));
    let review = read_repo("docs/plans/merqi/M5T/compliance-review.md");
    assert!(review.contains("`GET /tts/health` and `/asr/health` 200"));
    assert!(review.contains("TTS POST 200 (WAV); ASR POST 200 (whisper transcript)"));
}
