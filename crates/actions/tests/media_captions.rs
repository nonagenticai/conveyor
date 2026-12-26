//! #1819 U1 — `media.captions`: a stored audio document's transcript mapped to per-shot cues and
//! stored as an SRT/VTT export.
//!
//! Four properties, one per acceptance criterion: the ASR segments become shot-local cues; an
//! answer with no segment text is a typed 422 refusal that writes no document; the SRT export
//! carries absolute comma-separated timestamps; the VTT export starts with the `WEBVTT` header
//! and carries dot-separated timestamps.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::Bytes;
use axum::response::IntoResponse;
use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use uuid::Uuid;

/// A 44-byte WAV header with no samples. The document store's content-type check only reads the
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

/// The ASR host's stub: `verbose_json` segments at the transcription route, a hit counter and the
/// raw multipart body the action uploaded.
async fn stub_asr_host(
    segments: Value,
) -> (
    String,
    Arc<AtomicUsize>,
    Arc<std::sync::Mutex<Vec<u8>>>,
    Arc<std::sync::Mutex<axum::http::HeaderMap>>,
) {
    let hits = Arc::new(AtomicUsize::new(0));
    let body = Arc::new(std::sync::Mutex::new(Vec::new()));
    let headers_seen = Arc::new(std::sync::Mutex::new(axum::http::HeaderMap::new()));
    let counter = hits.clone();
    let seen = body.clone();
    let sent = headers_seen.clone();
    let app = axum::Router::new().route(
        "/v1/audio/transcriptions",
        axum::routing::post(move |headers: axum::http::HeaderMap, bytes: Bytes| {
            let counter = counter.clone();
            let seen = seen.clone();
            let sent = sent.clone();
            let segments = segments.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                *seen.lock().expect("the body lock") = bytes.to_vec();
                *sent.lock().expect("the headers lock") = headers;
                axum::Json(json!({
                    "language": "en",
                    "duration": 5.0,
                    "segments": segments,
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the ASR stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits, body, headers_seen)
}

/// An ASR host that refuses with the licence gate's shape: the status and body the gate returns
/// when the tenant's credential is not admitted.
async fn stub_asr_refusing(status: u16, body: Value) -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = axum::Router::new().route(
        "/v1/audio/transcriptions",
        axum::routing::post(move |headers: axum::http::HeaderMap| {
            let counter = counter.clone();
            let body = body.clone();
            let presented = |name: &str| {
                headers
                    .get(name)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned)
            };
            let authorization = presented("authorization");
            let tenant = presented("x-tenant-id");
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                let bearer = Some("Bearer test-licence-token".to_owned());
                if authorization != bearer || tenant != bearer {
                    return (
                        axum::http::StatusCode::UNAUTHORIZED,
                        axum::Json(json!({"detail": "INVALID_TOKEN missing_credential"})),
                    );
                }
                (
                    axum::http::StatusCode::from_u16(status).expect("a valid fixture status"),
                    axum::Json(body),
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the refusing ASR stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// A speech host that refuses with the licence gate's shape: the status and body an app-scope
/// refusal returns when the tenant's credential is not licensed for `speech`.
async fn stub_speech_refusing(status: u16, body: Value) -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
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
        .expect("bind the refusing speech stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// Seal the tenant's canonical `tts.token` / `asr.token`, the credentials the audio hosts' gates introspect.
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

/// Register the tenant's canonical v2 `asr` destination row (the loopback stub requires the
/// https-only shape check to be dropped for the disposable test database).
async fn register_asr(pg: &support::Pg, seeded: &support::Seeded, destination: &str) {
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&pg.super_pool)
    .await
    .expect("drop the https-only shape for the loopback stub row");
    sqlx::query(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, api_format, model)
         VALUES ($1, 'asr', $2, '/v1/audio/transcriptions', 'whisper-test')
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                api_format = excluded.api_format,
                model = excluded.model",
    )
    .bind(seeded.tenant_id)
    .bind(destination)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant asr destination");
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Create the audio document the action uploads, through the real documents action.
async fn audio_document(running: &support::Running) -> String {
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
    created["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned()
}

/// Two shots, two seconds then three: the timeline every test maps against.
fn shots() -> Value {
    json!([
        {"index": 0, "duration_ms": 2000},
        {"index": 1, "duration_ms": 3000},
    ])
}

/// The host's answer: "first" 0.5–1.5s into shot 0, "second" 0.5–2.0s into shot 1. The first
/// segment also carries the host's optional word timings, so the "words never reach the output"
/// assertion is not vacuous: a variant that passed segments through would leak them.
fn two_segments() -> Value {
    json!([
        {"start": 0.5, "end": 1.5, "text": "first",
         "words": [{"start": 0.5, "end": 0.9, "text": "first"}]},
        {"start": 2.5, "end": 4.0, "text": "second"},
    ])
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
        request_id: Some("rid-captions".to_owned()),
        trace_id: Some("trace-captions".to_owned()),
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
            correlation_id: Some("corr-captions".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}

/// captions-1 — segments land in the shot whose window contains their start, timed from that
/// shot's beginning; the host's word timings never reach the output.
// @verify=captions-1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn segments_become_shot_local_cues() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    let (base, hits, uploaded, headers_seen) = stub_asr_host(two_segments()).await;
    register_asr(&pg, &seeded, &base).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect("the captions");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(hits.load(Ordering::SeqCst), 1, "exactly one transcription");
    let uploaded = uploaded.lock().expect("the body lock").clone();
    assert!(
        uploaded.windows(4).any(|window| window == b"RIFF"),
        "the uploaded part carries the document's bytes"
    );
    assert!(
        uploaded
            .windows(b"verbose_json".len())
            .any(|window| window == b"verbose_json"),
        "the request asks the host for verbose_json"
    );
    {
        let sent = headers_seen.lock().expect("the headers lock");
        assert_eq!(
            sent.get(axum::http::header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok()),
            Some("Bearer test-licence-token"),
            "the tenant's sealed licence is presented (#410)"
        );
        assert_eq!(
            sent.get("x-tenant-id")
                .and_then(|value| value.to_str().ok()),
            Some("Bearer test-licence-token"),
            "the licence gate reads the token from X-Tenant-Id first"
        );
    }

    let captions = outcome.body["output"]["captions"]
        .as_array()
        .expect("the captions array");
    assert_eq!(captions.len(), 2, "one entry per shot carrying cues");
    assert_eq!(captions[0]["shot_index"], json!(0));
    assert_eq!(captions[0]["cues"][0]["start"].as_f64(), Some(0.5));
    assert_eq!(captions[0]["cues"][0]["end"].as_f64(), Some(1.5));
    assert_eq!(captions[0]["cues"][0]["text"], json!("first"));
    assert_eq!(captions[1]["shot_index"], json!(1));
    assert_eq!(captions[1]["cues"][0]["start"].as_f64(), Some(0.5));
    assert_eq!(captions[1]["cues"][0]["end"].as_f64(), Some(2.0));
    assert_eq!(captions[1]["cues"][0]["text"], json!("second"));
    // The whole serialised output, not just a top-level member: a nested segment leak would
    // otherwise pass.
    let serialised = serde_json::to_string(&outcome.body["output"]).expect("the output serialises");
    assert!(
        !serialised.contains("\"words\""),
        "the host's word timings never leak anywhere in the output: {serialised}"
    );
}

/// captions-2 — a transcript with no segment text is a typed 422 refusal, and no document is
/// written.
// @verify=captions-2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_segments_is_a_typed_refusal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    let (base, hits, _, _) = stub_asr_host(json!([])).await;
    register_asr(&pg, &seeded, &base).await;

    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the document rows before the call");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect_err("an empty transcript must refuse");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "no-speech-text");
    assert!(
        error.detail.contains("speech text"),
        "the refusal names the missing text source: {}",
        error.detail
    );
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the host was asked; the refusal is its answer, not a pre-call refusal"
    );
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the document rows after the call");
    assert_eq!(after, before, "a refused transcription writes no document");
}

/// captions-3 — the SRT export is stored as `application/x-subrip`, and its cues carry the
/// absolute timecodes.
// @verify=captions-3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn srt_export_matches_cues() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    let (base, _, _, _) = stub_asr_host(two_segments()).await;
    register_asr(&pg, &seeded, &base).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect("the captions");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let export = outcome.body["output"]["document"]["id"]
        .as_str()
        .expect("the stored export id")
        .to_owned();
    let meta: Value = sqlx::query_scalar("SELECT meta FROM document WHERE id = $1::uuid")
        .bind(&export)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the export row");
    assert_eq!(meta["content_type"], json!("application/x-subrip"));
    let body = stored_text(&pg, &export).await;
    assert!(
        body.contains("00:00:00,500 --> 00:00:01,500\nfirst"),
        "the first cue carries its absolute timecode and text: {body}"
    );
    assert!(
        body.contains("00:00:02,500 --> 00:00:04,000\nsecond"),
        "the second cue's timecodes include the second shot's window start: {body}"
    );
}

/// captions-4 — the VTT export is stored as `text/vtt`, starts with the `WEBVTT` header and its
/// timestamps use the dot separator.
// @verify=captions-4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vtt_export_header_and_timestamps() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    let (base, _, _, _) = stub_asr_host(two_segments()).await;
    register_asr(&pg, &seeded, &base).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "vtt"}),
        ),
    )
    .await
    .expect("the captions");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let export = outcome.body["output"]["document"]["id"]
        .as_str()
        .expect("the stored export id")
        .to_owned();
    let meta: Value = sqlx::query_scalar("SELECT meta FROM document WHERE id = $1::uuid")
        .bind(&export)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the export row");
    assert_eq!(meta["content_type"], json!("text/vtt"));
    let body = stored_text(&pg, &export).await;
    assert!(body.starts_with("WEBVTT"), "{body}");
    assert!(
        body.contains("00:00:00.500 --> 00:00:01.500"),
        "the timestamp uses the WebVTT dot separator: {body}"
    );
}

/// A transcript segment starting beyond the declared shot plan is refused rather than dropped:
/// the export would otherwise be missing words the audio says.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_segment_outside_the_shots_is_a_typed_refusal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    // The plan covers 5s (2 + 3); this segment starts at 6s.
    let (base, hits, _, _) = stub_asr_host(json!([
        {"start": 6.0, "end": 7.0, "text": "beyond"}
    ]))
    .await;
    register_asr(&pg, &seeded, &base).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect_err("a segment outside every shot must refuse");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "segment-outside-shots");
    assert_eq!(hits.load(Ordering::SeqCst), 1, "the host was called once");
}

/// An unsealed licence is a typed 503 before any call: the host resolves the tenant from the
/// token itself, so there is nothing to send.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsealed_licence_refuses_before_the_call() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    let (base, hits, _, _) = stub_asr_host(two_segments()).await;
    register_asr(&pg, &seeded, &base).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect_err("an unsealed licence must refuse");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(hits.load(Ordering::SeqCst), 0, "refused before the call");
}

/// A gate refusal is the tenant's licence being unusable — a typed 403, never a passthrough 401.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_refusal_is_a_typed_licence_refusal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    let (base, hits) =
        stub_asr_refusing(401, json!({"detail": "INVALID_TOKEN token_not_found"})).await;
    register_asr(&pg, &seeded, &base).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect_err("the gate refusal must surface");

    assert_eq!(error.status, 403, "{}", error.detail);
    assert!(
        error.code.contains("licence"),
        "the refusal names the licence, not a generic upstream error: {}",
        error.code
    );
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the call reached the gate once"
    );
}

/// PRB.2.2 — no destination in either leg is a typed 503 naming `asr`, before any call. The
/// licence is sealed, so the refusal is the missing service, not the credential.
// @verify=PRB.2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unconfigured_asr_endpoint_refuses_before_the_call() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    support::unset_env("CONVEYOR_EXTERNAL_ASR_URL");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect_err("no endpoint must refuse");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert!(
        error.detail.contains("asr"),
        "the refusal names the service: {}",
        error.detail
    );
    assert_eq!(
        error.code, "unconfigured",
        "the refusal is typed: {}",
        error.detail
    );
}

/// PRB.2.1 — the tenant's registered `asr` destination wins over the deployment default: with
/// the env var pointing at a live stub and a tenant row pointing at an unreachable https host,
/// the call goes to the tenant's host (a transport failure) and the deployment stub is never hit.
// @verify=PRB.2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_destination_wins_over_the_deployment_default() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;
    let (_base, hits, _, _) = stub_asr_host(two_segments()).await;

    let registered = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "service_endpoint.set",
            seeded.user_id,
            json!({
                "service": "asr",
                "destination_url": "https://tenant.invalid/",
                "model": "whisper-test",
                "token": "tenant-asr-token",
            }),
        ),
    )
    .await
    .expect("service_endpoint.set");
    assert_eq!(registered.status, 200, "{}", registered.body);
    assert_eq!(registered.body["output"]["source"], json!("tenant"));

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect_err("the tenant's unreachable host must refuse");

    assert_eq!(error.status, 502, "{}", error.detail);
    assert_eq!(
        hits.load(Ordering::SeqCst),
        0,
        "the deployment stub is not used"
    );
}

/// The direct caption transport uses the shared destination guard: a metadata destination is
/// refused before any socket and a 3xx answer is a policy refusal that is never followed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_asr_destination_that_redirects_or_is_metadata_is_a_policy_refusal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    let audio = audio_document(&running).await;

    register_asr(&pg, &seeded, "https://169.254.169.254/").await;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect_err("a metadata destination must be refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "destination_not_allowed");
    assert!(error.detail.contains("link_local"), "{}", error.detail);

    let target_hits = Arc::new(AtomicUsize::new(0));
    let target_counter = target_hits.clone();
    let target_app = axum::Router::new().fallback(move || {
        let target_counter = target_counter.clone();
        async move {
            target_counter.fetch_add(1, Ordering::SeqCst);
            axum::Json(json!({"segments": []}))
        }
    });
    let target_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind redirect target");
    let target_base = format!(
        "http://{}/v1/audio/transcriptions",
        target_listener.local_addr().expect("target addr")
    );
    tokio::spawn(async move {
        let _ = axum::serve(target_listener, target_app).await;
    });

    let redirect_app = axum::Router::new().fallback(move || {
        let target_base = target_base.clone();
        async move {
            (
                axum::http::StatusCode::FOUND,
                [(axum::http::header::LOCATION, target_base)],
            )
                .into_response()
        }
    });
    let redirect_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind redirect stub");
    let redirect_base = format!("http://{}", redirect_listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(redirect_listener, redirect_app).await;
    });
    register_asr(&pg, &seeded, &redirect_base).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.captions",
            seeded.user_id,
            json!({"document": audio, "shots": shots(), "format": "srt"}),
        ),
    )
    .await
    .expect_err("a redirect must be a policy refusal");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "destination_not_allowed");
    assert!(
        error.detail.contains("redirect_not_allowed"),
        "{}",
        error.detail
    );
    assert_eq!(
        target_hits.load(Ordering::SeqCst),
        0,
        "the redirect target must never be requested"
    );
}

/// DF-U8.2 — a licence refusal for the speech host names the app key the operator must mint
/// the tenant's canonical `tts.token` for (`speech`), so the error body says which token to provision.
// @verify=DF-U8.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn licence_refusal_names_the_app_key() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let (base, hits) = stub_speech_refusing(
        402,
        json!({
            "detail": "license_none: the token is not licensed for app speech",
            "error": {"code": "license_none"}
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
        "the refusal names the credential: {}",
        error.detail
    );
    assert!(
        error.detail.contains("needs licence app `speech`"),
        "the refusal names the required licence app key: {}",
        error.detail
    );
    assert!(
        error.detail.contains("license_none"),
        "the destination's marker is preserved: {}",
        error.detail
    );
}

/// Read one stored document's bytes from the test object backend.
async fn stored_text(pg: &support::Pg, id: &str) -> String {
    let object_key: String =
        sqlx::query_scalar("SELECT object_key FROM document WHERE id = $1::uuid")
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the export's object key");
    let objects = Objects::from_env().expect("the test object backend");
    let bytes = objects.get(&object_key).await.expect("the stored export");
    String::from_utf8(bytes.to_vec()).expect("the export is UTF-8")
}
