//! #173 — `produce.speech` and `media.transcribe` over the estate's model hosts.
//!
//! Four properties, one per acceptance criterion on the issue: a synthesis stores one WAV document
//! and one ledger row; an unconfigured endpoint refuses before any call; a transcription uploads the
//! document's bytes as one multipart part and stores the text as a second document; and an unknown
//! document is refused before anything leaves the process.
//!
//! #410 adds the licence credential both hosts' gates now require: the licensed path must present
//! the tenant's sealed canonical `tts.token` / `asr.token`, and a gate refusal must be a typed
//! conveyor refusal rather than a passthrough 503/401.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::Bytes;
use axum::http::HeaderMap;
use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use uuid::Uuid;

/// A 44-byte WAV header with no samples. The object store's content-type check only reads the
/// `RIFF`/`WAVE` magic, but a header-shaped fixture is what the route actually answers.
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

/// The speech host's stub: answers the JSON envelope the narration route produces when the request
/// asks for JSON, records how often it was called, the `Accept` it was sent and every header (the
/// licence credential travels in `Authorization` and `X-Tenant-Id`).
async fn stub_speech_host() -> (
    String,
    Arc<AtomicUsize>,
    Arc<std::sync::Mutex<String>>,
    Arc<std::sync::Mutex<HeaderMap>>,
) {
    let hits = Arc::new(AtomicUsize::new(0));
    let accept = Arc::new(std::sync::Mutex::new(String::new()));
    let headers_seen = Arc::new(std::sync::Mutex::new(HeaderMap::new()));
    let counter = hits.clone();
    let seen = accept.clone();
    let sent = headers_seen.clone();
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
        axum::routing::post(
            move |headers: HeaderMap, axum::Json(body): axum::Json<Value>| {
                let counter = counter.clone();
                let seen = seen.clone();
                let sent = sent.clone();
                async move {
                    counter.fetch_add(1, Ordering::SeqCst);
                    *seen.lock().expect("the accept lock") = headers
                        .get(axum::http::header::ACCEPT)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or_default()
                        .to_owned();
                    *sent.lock().expect("the headers lock") = headers;
                    axum::Json(json!({
                        "audio_base64": base64(&wav()),
                        "sample_rate": 24_000,
                        "duration_sec": 0.0,
                        "provider": "kokoro",
                        "voice": body.get("voice").and_then(Value::as_str).unwrap_or("af_heart"),
                        "format": "wav",
                        "speech_seconds": 0.0,
                        "pause_seconds": 0.0,
                    }))
                }
            },
        ),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the speech stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits, accept, headers_seen)
}

/// A licence-gated host that refuses: the speech gate's `503 license_unavailable` and the
/// transcription gate's `401 INVALID_TOKEN` are the two shapes measured on 2026-11-19 (#410).
async fn stub_refusing_host(
    path: &'static str,
    status: u16,
    body: Value,
) -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = axum::Router::new().route(
        path,
        axum::routing::post(move || {
            let counter = counter.clone();
            let body = body.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                (
                    axum::http::StatusCode::from_u16(status).expect("a valid fixture status"),
                    axum::Json(body),
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the refusing stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// The transcription host's stub: returns OpenAI's `{"text": …}` body, keeps the uploaded bytes
/// and records the headers the licence gate reads.
async fn stub_transcription_host() -> (
    String,
    Arc<AtomicUsize>,
    Arc<std::sync::Mutex<Vec<u8>>>,
    Arc<std::sync::Mutex<HeaderMap>>,
) {
    let hits = Arc::new(AtomicUsize::new(0));
    let body = Arc::new(std::sync::Mutex::new(Vec::new()));
    let headers_seen = Arc::new(std::sync::Mutex::new(HeaderMap::new()));
    let counter = hits.clone();
    let seen = body.clone();
    let sent = headers_seen.clone();
    let app = axum::Router::new().route(
        "/v1/audio/transcriptions",
        axum::routing::post(move |headers: HeaderMap, bytes: Bytes| {
            let counter = counter.clone();
            let seen = seen.clone();
            let sent = sent.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                *seen.lock().expect("the body lock") = bytes.to_vec();
                *sent.lock().expect("the headers lock") = headers;
                axum::Json(json!({"text": "hello from the transcript"}))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the transcription stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits, body, headers_seen)
}

/// Seal the tenant's canonical `tts.token` and `asr.token`, the credentials both audio hosts' gates introspect.
async fn seal_licence_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    for name in ["tts.token", "asr.token"] {
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            seeded.tenant,
            name,
            b"test-licence-token",
            "tenant",
        )
        .await
        .expect("seal the canonical audio credential");
    }
    tx.commit().await.expect("commit the audio credentials");
}

/// The bearer the engine presented, if any.
fn presented_bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
}

/// The licence-gated hosts read the credential first from `X-Tenant-Id: Bearer <token>`.
fn presented_tenant_credential(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("x-tenant-id")
        .and_then(|value| value.to_str().ok())
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn request(action: &str, user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-audio".to_owned()),
        trace_id: Some("trace-audio".to_owned()),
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
            correlation_id: Some("corr-audio".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}

/// P1.1 — one synthesis produces one object, one document row and one `inference_call`, and the
/// request asked the narration route for its JSON envelope.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn speech_writes_one_object() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let (base, hits, accept, headers_seen) = stub_speech_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &base, None).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "produce.speech",
            seeded.user_id,
            json!({"text": "a short line", "voice": "af_heart", "speed": 1.0}),
        ),
    )
    .await
    .expect("the synthesis");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(hits.load(Ordering::SeqCst), 1, "exactly one synthesis");
    assert_eq!(
        *accept.lock().expect("the accept lock"),
        "application/json",
        "the envelope is only returned when JSON is asked for"
    );
    {
        let sent = headers_seen.lock().expect("the headers lock");
        assert_eq!(
            presented_bearer(&sent),
            Some("Bearer test-licence-token"),
            "the tenant's sealed licence is presented (#410)"
        );
        assert_eq!(
            presented_tenant_credential(&sent),
            Some("Bearer test-licence-token"),
            "the licence gate reads the token from X-Tenant-Id first"
        );
    }

    #[derive(sqlx::FromRow)]
    struct Row {
        id: Uuid,
        title: String,
        status: String,
        content_hash: Option<String>,
        meta: Value,
    }
    let rows: Vec<Row> =
        sqlx::query_as("SELECT id, title, status, content_hash, meta FROM document ORDER BY id")
            .fetch_all(&pg.super_pool)
            .await
            .expect("the document rows");
    assert_eq!(rows.len(), 1, "one synthesis, one document");
    let row = &rows[0];
    assert_eq!(row.title, "Narration");
    assert_eq!(row.status, "active");
    assert_eq!(row.meta["content_type"], "audio/wav");
    assert_eq!(
        outcome.body["output"]["document"]["id"].as_str(),
        Some(row.id.to_string().as_str()),
        "the caller is given the document, not the base64"
    );

    let objects = Objects::from_env().expect("the test object backend");
    let stored = objects
        .get(&conveyor_actions::integrations::objects::key_for(
            seeded.tenant_id,
            row.id,
            row.content_hash.as_deref().expect("a hash"),
        ))
        .await
        .expect("the stored bytes");
    assert!(stored.starts_with(b"RIFF"), "the WAV the host returned");

    let call: (String, Option<String>, Option<f64>) =
        sqlx::query_as("SELECT model, usage_unit, usage_units::float8 FROM inference_call")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the ledger");
    assert_eq!(call.0, "tts", "the surface is the pricing identity");
    assert_eq!(call.1.as_deref(), Some("character"));
    assert_eq!(
        call.2,
        Some("a short line".chars().count() as f64),
        "the commercial TTS unit is the input text"
    );
}

/// P1.2 — no configured endpoint is a visible refusal, before any call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn speech_without_an_endpoint_refuses() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, hits, _, _) = stub_speech_host().await;
    // A reachable stub, but the action is pointed nowhere: the engine must refuse rather than
    // guess the host the stub is running on.
    let _ = base;
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("produce.speech", seeded.user_id, json!({"text": "hi"})),
    )
    .await
    .expect_err("no endpoint must refuse");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(hits.load(Ordering::SeqCst), 0, "refused before the call");
}

/// P2.1 — the document is uploaded as one multipart part and its text becomes a second document.
// @verify=ANA.P2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn transcribe_stores_a_transcript() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;

    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "narration take one",
                "content_type": "audio/wav",
                "content_base64": base64(&wav()),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document = created["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned();

    let (base, hits, uploaded, headers_seen) = stub_transcription_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "asr", &base, None).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.transcribe",
            seeded.user_id,
            json!({"document": document}),
        ),
    )
    .await
    .expect("the transcription");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(hits.load(Ordering::SeqCst), 1, "exactly one transcription");
    {
        let sent = headers_seen.lock().expect("the headers lock");
        assert_eq!(
            presented_bearer(&sent),
            Some("Bearer test-licence-token"),
            "the tenant's sealed licence is presented (#410)"
        );
        assert_eq!(
            presented_tenant_credential(&sent),
            Some("Bearer test-licence-token"),
            "the transcription gate reads X-Tenant-Id before Authorization; a bare tenant id \
             there is introspected as a token and answers token_not_found"
        );
    }
    let body = uploaded.lock().expect("the body lock").clone();
    assert!(
        body.windows(4).any(|window| window == b"RIFF"),
        "the uploaded part carries the document's bytes"
    );
    let disposition = b"name=\"file\"";
    assert!(
        body.windows(disposition.len())
            .any(|window| window == disposition),
        "the part is named as the service expects"
    );

    let rows: Vec<(String, Value)> =
        sqlx::query_as("SELECT title, meta FROM document WHERE title = 'Transcript'")
            .fetch_all(&pg.super_pool)
            .await
            .expect("the transcript row");
    assert_eq!(rows.len(), 1, "one transcription, one transcript document");
    assert_eq!(rows[0].1["content_type"], "text/plain");

    let transcript = outcome.body["output"]["document"]["id"]
        .as_str()
        .expect("the stored transcript id");
    let objects = Objects::from_env().expect("the test object backend");
    let key: (String,) = sqlx::query_as("SELECT object_key FROM document WHERE id = $1::uuid")
        .bind(transcript)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the transcript's key");
    let bytes = objects.get(&key.0).await.expect("the stored transcript");
    assert_eq!(
        String::from_utf8(bytes.to_vec()).expect("the transcript is text"),
        "hello from the transcript"
    );

    let call: (String, Option<String>, Option<f64>) =
        sqlx::query_as("SELECT model, usage_unit, usage_units::float8 FROM inference_call")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the ledger");
    assert_eq!(call.0, "asr", "the surface is the pricing identity");
    assert_eq!(call.1.as_deref(), Some("second"));
    assert_eq!(
        call.2,
        Some(0.0),
        "the 44-byte fixture has an empty data chunk, so its WAV duration is zero"
    );
}

/// P2.2 — an unknown document is refused before the service is called.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_document_refuses() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let (base, hits, _, _) = stub_transcription_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "asr", &base, None).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.transcribe",
            seeded.user_id,
            json!({"document": Uuid::now_v7().to_string()}),
        ),
    )
    .await
    .expect_err("an unknown document must refuse");

    assert_eq!(error.status, 404, "{}", error.detail);
    assert_eq!(hits.load(Ordering::SeqCst), 0, "refused before the call");
}

/// #410 P2 — an unsealed tenant is refused before anything leaves the process, and the refusal
/// names the credential the tenant must seal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsealed_tenant_is_refused_before_the_call() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, hits, _, _) = stub_speech_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &base, None).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("produce.speech", seeded.user_id, json!({"text": "hi"})),
    )
    .await
    .expect_err("an unsealed licence must refuse");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "unconfigured");
    assert!(
        error.detail.contains("tts.token"),
        "the refusal names the canonical credential: {}",
        error.detail
    );
    assert!(
        error.detail.contains(&seeded.tenant_id.to_string()),
        "the refusal names the tenant: {}",
        error.detail
    );
    assert_eq!(hits.load(Ordering::SeqCst), 0, "refused before the call");
}

/// #410 P2.1 — the speech host's `503 license_unavailable` becomes a typed conveyor refusal naming
/// the licence and the tenant, never a passthrough `502 action-upstream-failed`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_speech_licence_refusal_is_typed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let (base, hits) = stub_refusing_host(
        "/api/tts/synthesize",
        503,
        json!({
            "detail": "Could not verify this tenant's Studio license. This is not a statement \
                       about your entitlement — retry shortly.",
            "error": {"code": "license_unavailable"}
        }),
    )
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &base, None).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "produce.speech",
            seeded.user_id,
            json!({"text": "a short line"}),
        ),
    )
    .await
    .expect_err("a licence refusal must not be an ok call");

    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the refusal is the destination's, not a pre-call refusal"
    );
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-licence-refused");
    assert!(
        error.detail.contains("tts.token"),
        "the refusal names the canonical credential: {}",
        error.detail
    );
    assert!(
        error.detail.contains(&seeded.tenant_id.to_string()),
        "the refusal names the tenant: {}",
        error.detail
    );
    assert!(
        error.detail.contains("license_unavailable"),
        "the destination's marker is preserved: {}",
        error.detail
    );
}

/// #410 P2.1 for the transcription host: its measured refusal is `401 INVALID_TOKEN
/// token_not_found`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_transcription_licence_refusal_is_typed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "narration take one",
                "content_type": "audio/wav",
                "content_base64": base64(&wav()),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document = created["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned();

    let (base, hits) = stub_refusing_host(
        "/v1/audio/transcriptions",
        401,
        json!({
            "error": {
                "code": "INVALID_TOKEN",
                "message": "Invalid or expired license token: token_not_found"
            }
        }),
    )
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "asr", &base, None).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.transcribe",
            seeded.user_id,
            json!({"document": document}),
        ),
    )
    .await
    .expect_err("a rejected licence token must not be an ok call");

    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the refusal is the destination's, not a pre-call refusal"
    );
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-licence-refused");
    assert!(
        error.detail.contains("asr.token"),
        "the refusal names the canonical credential: {}",
        error.detail
    );
    assert!(
        error.detail.contains(&seeded.tenant_id.to_string()),
        "the refusal names the tenant: {}",
        error.detail
    );
    assert!(
        error.detail.contains("token_not_found"),
        "the destination's marker is preserved: {}",
        error.detail
    );
}

/// The async job dialect: a host that mounts `POST/GET /v1/jobs` is driven through the job
/// surface and never through the sync route. A `succeeded` job stores the sync answer, which the
/// engine reads exactly as the sync body (here the legacy narration envelope).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn produce_speech_runs_as_an_async_job_when_the_host_offers_one() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;

    let envelope = json!({
        "audio_base64": base64(&wav()),
        "sample_rate": 24_000,
        "duration_sec": 0.0,
        "provider": "qwen3",
        "voice": "af_heart",
        "format": "wav",
        "speech_seconds": 0.0,
        "pause_seconds": 0.0,
    });
    let stored = json!({
        "status": 200,
        "content_type": "application/json",
        "body_base64": base64(envelope.to_string().as_bytes()),
    });
    let paths = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let submitted = Arc::new(std::sync::Mutex::new(Value::Null));
    let seen_headers = Arc::new(std::sync::Mutex::new(HeaderMap::new()));

    let paths_post = paths.clone();
    let submitted_post = submitted.clone();
    let headers_post = seen_headers.clone();
    let paths_get = paths.clone();
    let stored_get = stored.clone();
    let app = axum::Router::new()
        .route(
            "/v1/jobs",
            axum::routing::post(
                move |headers: HeaderMap, axum::Json(body): axum::Json<Value>| {
                    let paths = paths_post.clone();
                    let submitted = submitted_post.clone();
                    let seen = headers_post.clone();
                    async move {
                        paths
                            .lock()
                            .unwrap_or_else(|poison| poison.into_inner())
                            .push("POST /v1/jobs".to_owned());
                        *submitted
                            .lock()
                            .unwrap_or_else(|poison| poison.into_inner()) = body;
                        *seen.lock().unwrap_or_else(|poison| poison.into_inner()) = headers;
                        (
                            axum::http::StatusCode::ACCEPTED,
                            axum::Json(
                                json!({"id": "job-1", "kind": "speech", "status": "queued"}),
                            ),
                        )
                    }
                },
            ),
        )
        .route(
            "/v1/jobs/{id}",
            axum::routing::get(
                move |axum::extract::Path(id): axum::extract::Path<String>| {
                    let paths = paths_get.clone();
                    let stored = stored_get.clone();
                    async move {
                        paths
                            .lock()
                            .unwrap_or_else(|poison| poison.into_inner())
                            .push(format!("GET /v1/jobs/{id}"));
                        axum::Json(json!({
                            "id": id,
                            "kind": "speech",
                            "status": "succeeded",
                            "result": stored,
                        }))
                    }
                },
            ),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the job stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &base, None).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "produce.speech",
            seeded.user_id,
            json!({"text": "a short line", "voice": "af_heart"}),
        ),
    )
    .await
    .expect("the job synthesis");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        *paths.lock().unwrap_or_else(|poison| poison.into_inner()),
        vec!["POST /v1/jobs".to_owned(), "GET /v1/jobs/job-1".to_owned()],
        "the sync route is never called when the job surface answers"
    );
    {
        let sent = submitted
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        assert_eq!(sent["kind"], "speech", "{sent}");
        assert_eq!(sent["input"]["text"], "a short line", "{sent}");
        assert_eq!(sent["input"]["voice"], "af_heart", "{sent}");
        assert!(
            sent["input"].get("input").is_none(),
            "the narration body is the legacy dialect: {sent}"
        );
    }
    {
        let sent = seen_headers
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        assert_eq!(presented_bearer(&sent), Some("Bearer test-licence-token"));
        assert_eq!(
            presented_tenant_credential(&sent),
            Some("Bearer test-licence-token")
        );
    }
    assert!(
        outcome.body["output"]["document"]["id"].is_string(),
        "the job's WAV is stored as a document: {}",
        outcome.body
    );
}

/// `media.transcribe` over the job dialect: the upload bytes travel as `audio_base64` and the
/// stored TranscriptionResponse's `text` becomes the transcript document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn transcribe_runs_as_an_async_job_when_the_host_offers_one() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "narration take two",
                "content_type": "audio/wav",
                "content_base64": base64(&wav()),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let document = created["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned();

    let transcript = json!({
        "backend": "whisper-rs",
        "model": "ggml-large-v3-turbo-q5_0",
        "language": "en",
        "duration": 1.5,
        "text": "hello from the transcript",
        "segments": [{
            "id": 0,
            "start": 0.0,
            "end": 1.5,
            "text": "hello from the transcript",
            "words": []
        }],
        "usage": {"type": "duration", "seconds": 1.5}
    });
    let stored = json!({
        "status": 200,
        "content_type": "application/json",
        "body_base64": base64(transcript.to_string().as_bytes()),
    });
    let paths = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let submitted = Arc::new(std::sync::Mutex::new(Value::Null));
    let paths_post = paths.clone();
    let submitted_post = submitted.clone();
    let paths_get = paths.clone();
    let stored_get = stored.clone();
    let app = axum::Router::new()
        .route(
            "/v1/jobs",
            axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
                let paths = paths_post.clone();
                let submitted = submitted_post.clone();
                async move {
                    paths
                        .lock()
                        .unwrap_or_else(|poison| poison.into_inner())
                        .push("POST /v1/jobs".to_owned());
                    *submitted
                        .lock()
                        .unwrap_or_else(|poison| poison.into_inner()) = body;
                    (
                        axum::http::StatusCode::ACCEPTED,
                        axum::Json(
                            json!({"id": "job-2", "kind": "transcription", "status": "queued"}),
                        ),
                    )
                }
            }),
        )
        .route(
            "/v1/jobs/{id}",
            axum::routing::get(
                move |axum::extract::Path(id): axum::extract::Path<String>| {
                    let paths = paths_get.clone();
                    let stored = stored_get.clone();
                    async move {
                        paths
                            .lock()
                            .unwrap_or_else(|poison| poison.into_inner())
                            .push(format!("GET /v1/jobs/{id}"));
                        axum::Json(json!({
                            "id": id,
                            "kind": "transcription",
                            "status": "succeeded",
                            "result": stored,
                        }))
                    }
                },
            ),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the job stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::register_service_endpoint(&pg, seeded.tenant, "asr", &base, None).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.transcribe",
            seeded.user_id,
            json!({"document": document}),
        ),
    )
    .await
    .expect("the job transcription");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    {
        // The job stores the rich `/api/transcribe` body; `media.transcribe` speaks the OpenAI
        // dialect, whose default answer is `{text, usage}` — the same shape the sync route gives.
        let output = &outcome.body["output"];
        assert_eq!(output["text"], "hello from the transcript", "{output}");
        assert_eq!(
            output["usage"],
            json!({"type": "duration", "seconds": 1.5}),
            "{output}"
        );
        for dropped in [
            "backend", "model", "language", "duration", "segments", "srt",
        ] {
            assert!(
                output.get(dropped).is_none(),
                "the job answer must be the minimal OpenAI json shape, not the rich response: {output}"
            );
        }
    }
    assert_eq!(
        *paths.lock().unwrap_or_else(|poison| poison.into_inner()),
        vec!["POST /v1/jobs".to_owned(), "GET /v1/jobs/job-2".to_owned()],
        "the sync route is never called when the job surface answers"
    );
    {
        use base64::Engine as _;
        let sent = submitted
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        assert_eq!(sent["kind"], "transcription", "{sent}");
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
        assert_eq!(sent["input"]["filename"], "upload.wav", "{sent}");
    }
    let rows: Vec<(String, Value)> =
        sqlx::query_as("SELECT title, meta FROM document WHERE title = 'Transcript'")
            .fetch_all(&pg.super_pool)
            .await
            .expect("the transcript row");
    assert_eq!(rows.len(), 1, "one transcription, one transcript document");
    assert_eq!(rows[0].1["content_type"], "text/plain");
}

/// The outcomes recorded for `produce.speech`: of the call itself, and of its metered work.
async fn speech_outcomes(pg: &support::Pg) -> (Vec<String>, Vec<String>) {
    let calls = sqlx::query_scalar(
        "SELECT outcome FROM action_invocation WHERE action = 'produce.speech' ORDER BY created_at",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("the recorded calls");
    let metered = sqlx::query_scalar("SELECT outcome FROM inference_call ORDER BY created_at")
        .fetch_all(&pg.super_pool)
        .await
        .expect("the metered calls");
    (calls, metered)
}

/// A speech host that answers the submission of a job with `submit`, and every question about the
/// job with 403.
async fn stub_job_host_refusing_the_poll(submit: axum::http::StatusCode) -> String {
    let app = axum::Router::new()
        .route(
            "/v1/jobs",
            axum::routing::post(move || async move {
                (
                    submit,
                    axum::Json(json!({"id": "job-1", "status": "queued"})),
                )
            }),
        )
        .route(
            "/v1/jobs/{id}",
            axum::routing::get(|| async {
                (
                    axum::http::StatusCode::FORBIDDEN,
                    axum::Json(json!({"detail": "no"})),
                )
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the job stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// #4594 — `refused` says that the host did nothing. A 4xx to a question about a job it had
/// already taken does not say that; the same 4xx to the submission does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refusal_after_the_job_was_taken_is_recorded_as_an_error() {
    for (submit, outcome) in [
        (axum::http::StatusCode::ACCEPTED, "error"),
        (axum::http::StatusCode::FORBIDDEN, "refused"),
    ] {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        seal_licence_token(&pg, &seeded).await;
        let base = stub_job_host_refusing_the_poll(submit).await;
        support::register_service_endpoint(&pg, seeded.tenant, "tts", &base, None).await;

        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                "produce.speech",
                seeded.user_id,
                json!({"text": "a short line", "voice": "af_heart"}),
            ),
        )
        .await
        .expect_err("the host refused");

        assert!(
            (400..=499).contains(&error.status),
            "{submit}: the caller still gets the refusal: {error:?}"
        );
        let outcome = vec![outcome.to_owned()];
        assert_eq!(
            speech_outcomes(&pg).await,
            (outcome.clone(), outcome),
            "{submit}"
        );
    }
}

/// #4594 — the host did the work and its result could not be stored: the call is still recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_call_whose_result_could_not_be_stored_is_recorded_as_an_error() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let (base, hits) = stub_refusing_host(
        "/api/tts/synthesize",
        200,
        json!({
            "audio_base64": "this is not base64",
            "sample_rate": 24_000,
            "duration_sec": 0.0,
            "provider": "kokoro",
            "voice": "af_heart",
            "format": "wav",
            "speech_seconds": 0.0,
            "pause_seconds": 0.0,
        }),
    )
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &base, None).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "produce.speech",
            seeded.user_id,
            json!({"text": "a short line", "voice": "af_heart"}),
        ),
    )
    .await
    .expect_err("the audio cannot be stored");

    assert_eq!(error.code, "artefact_invalid", "{error:?}");
    assert_eq!(hits.load(Ordering::SeqCst), 1, "the host did the work");
    assert_eq!(speech_outcomes(&pg).await.0, ["error"]);
}
