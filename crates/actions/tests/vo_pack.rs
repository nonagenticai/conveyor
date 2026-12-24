//! #2739 — `produce.vo_pack` over a stub speech host and the documents store.
//!
//! The action is a detached handler (`Authority::Internal`): it invokes `produce.speech` once per
//! scene without a supplied audio document, measures every scene WAV's header, checks the scene
//! budgets by key, and stores the measured timing manifest as an `application/json` document.
//!
//! `cargo test -p conveyor-actions --test vo_pack`.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_actions::invoke::{Authority, InvokeRequest};
use serde_json::{Value, json};
use uuid::Uuid;

/// The fixture's environment is process-global; the tests run one at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const ACTION: &str = "produce.vo_pack";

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
        request_id: Some("vo-pack".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// A complete RIFF/WAVE file declaring exactly `seconds` at 8 kHz 8-bit mono.
fn wav_seconds(seconds: f64) -> Vec<u8> {
    let data_len = (seconds * 8000.0).round() as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&8000u32.to_le_bytes()); // sample rate
    bytes.extend_from_slice(&8000u32.to_le_bytes()); // byte rate
    bytes.extend_from_slice(&1u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&8u16.to_le_bytes()); // bits
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    bytes.resize(bytes.len() + data_len as usize, 0);
    bytes
}

struct SpeechStub {
    base: String,
    hits: Arc<AtomicUsize>,
    bodies: Arc<std::sync::Mutex<Vec<Value>>>,
}

/// The narration host's stub: the `n`-th synthesis answers a WAV of `durations[n]` (the last
/// value repeats) in the speech route's JSON envelope, and every request body is recorded.
async fn stub_speech_host(durations: Vec<f64>) -> SpeechStub {
    let hits = Arc::new(AtomicUsize::new(0));
    let bodies = Arc::new(std::sync::Mutex::new(Vec::new()));
    let counter = hits.clone();
    let seen = bodies.clone();
    let durations = Arc::new(durations);
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let counter = counter.clone();
            let seen = seen.clone();
            let durations = durations.clone();
            async move {
                let index = counter.fetch_add(1, Ordering::SeqCst);
                seen.lock().expect("the bodies lock").push(body);
                let seconds = durations
                    .get(index)
                    .copied()
                    .or_else(|| durations.last().copied())
                    .unwrap_or(1.0);
                axum::Json(json!({
                    "audio_base64": base64(&wav_seconds(seconds)),
                    "sample_rate": 8000,
                    "duration_sec": seconds,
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
    SpeechStub { base, hits, bodies }
}

/// Seal the tenant's `licence.token`, the credential the speech host's gate introspects.
async fn seal_licence_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "licence.token",
        b"test-licence-token",
        "tenant",
    )
    .await
    .expect("seal the licence token");
    tx.commit().await.expect("commit the licence token");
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

async fn document_bytes(pg: &support::Pg, tenant: conveyor_domain::TenantId, id: Uuid) -> Vec<u8> {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the document read");
    let loaded =
        conveyor_actions::documents::actions::fetch_bytes(&mut tx, tenant, id, "vo_pack_test")
            .await
            .expect("fetch the stored document bytes");
    tx.commit().await.expect("commit the document read");
    loaded.bytes
}

async fn timing_document_count(pg: &support::Pg, tenant_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2 AND meta ->> 'step' = 'timing'",
    )
    .bind(tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the timing documents")
}

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{what}: expected {expected}, found {actual}"
    );
}

/// VOP-1.1 — one WAV document per scene key is synthesised, stored and returned keyed by scene.
/// @verify=VOP-1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_wav_per_scene_key_is_synthesised() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let stub = stub_speech_host(vec![2.0, 2.0, 2.0]).await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;

    let texts = [
        "Welkom bij de demo van vandaag",
        "De planner ziet alle aanvragen van de groep",
        "Tot ziens bij de volgende stap",
    ];
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "film": "demo-film",
                "scenes": [
                    {"key": "B1", "text": texts[0], "seconds": 2.0},
                    {
                        "key": "B2",
                        "text": texts[1],
                        "seconds": 2.0,
                        "voice": "aiden",
                        "speed": 1.0,
                        "language": "en-US",
                    },
                    {"key": "B3", "text": texts[2], "seconds": 2.0},
                ],
            }),
        ),
    )
    .await
    .expect("the voice-over pack succeeds");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        3,
        "one synthesis request per scene without supplied audio"
    );

    let bodies = stub.bodies.lock().expect("the bodies lock").clone();
    assert_eq!(bodies.len(), 3);
    for (index, text) in texts.iter().enumerate() {
        assert_eq!(
            bodies[index]["text"],
            json!(text),
            "request {index} carries the scene text"
        );
    }
    assert_eq!(bodies[1]["voice"], json!("aiden"));
    assert_eq!(bodies[1]["speed"], json!(1.0));
    assert_eq!(bodies[1]["language"], json!("en-US"));

    let documents = outcome.body["output"]["documents"]
        .as_object()
        .expect("the returned documents map");
    assert_eq!(documents.len(), 3);
    for key in ["B1", "B2", "B3"] {
        let id = Uuid::parse_str(
            documents
                .get(key)
                .and_then(Value::as_str)
                .expect("the document id"),
        )
        .expect("a document UUID");
        let (status, meta): (String, Value) =
            sqlx::query_as("SELECT status, meta FROM document WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant_id)
                .bind(id)
                .fetch_one(&pg.super_pool)
                .await
                .expect("the stored WAV document row");
        assert_eq!(status, "active");
        assert_eq!(meta["content_type"], json!("audio/wav"));
    }
    assert_eq!(
        timing_document_count(&pg, seeded.tenant_id).await,
        1,
        "one timing manifest document is stored"
    );
}

/// VOP-1.2 — a scene with a supplied active WAV document is not synthesised and its document id
/// is returned unchanged.
/// @verify=VOP-1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn supplied_audio_document_skips_synthesis() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let supplied = create_document(
        &running,
        "supplied scene wav",
        "audio/wav",
        &wav_seconds(2.0),
    )
    .await;
    let supplied_id = Uuid::parse_str(&supplied).expect("the supplied document id");
    seal_licence_token(&pg, &seeded).await;
    let stub = stub_speech_host(vec![2.0]).await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "film": "demo-film",
                "scenes": [{
                    "key": "B1",
                    "text": "Een ingesproken regel",
                    "seconds": 2.0,
                    "audio_document": supplied,
                }],
            }),
        ),
    )
    .await
    .expect("the supplied-audio pack succeeds");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        0,
        "a supplied audio document makes no synthesis request"
    );
    let output = &outcome.body["output"];
    assert_eq!(
        output["documents"]["B1"],
        json!(supplied_id.to_string()),
        "the supplied document id is returned unchanged"
    );
    let scenes = output["scenes"].as_array().expect("the measured scenes");
    assert_eq!(scenes.len(), 1);
    assert_eq!(scenes[0]["wav_document_id"], json!(supplied_id.to_string()));
    assert_close(
        scenes[0]["duration_seconds"].as_f64().expect("duration"),
        2.0,
        "the supplied WAV's measured duration",
    );

    let audio_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'content_type' = 'audio/wav'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the audio documents");
    assert_eq!(audio_rows, 1, "no synthesis document was stored");
}

/// VOP-2.1 — the stored timing document records each scene's measured duration, words and
/// words/sec plus the film totals.
/// @verify=VOP-2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn timing_manifest_records_durations_and_word_rates() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seal_licence_token(&pg, &seeded).await;
    let stub = stub_speech_host(vec![6.0, 4.5]).await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;

    let b1 = "Welkom bij de demo van vandaag Met drie schermen en een korte uitleg";
    let b2 = "De planner opent het overzicht en ziet alle aanvragen van de groep in een oogopslag";
    assert_eq!(b1.split_whitespace().count(), 13, "B1 has 13 words");
    assert_eq!(b2.split_whitespace().count(), 15, "B2 has 15 words");

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "film": "burger",
                "tolerance_seconds": 2.0,
                "scenes": [
                    {"key": "B1", "text": b1, "seconds": 6.0},
                    {"key": "B2", "text": b2, "seconds": 4.5},
                ],
            }),
        ),
    )
    .await
    .expect("the timing pack succeeds");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits.load(Ordering::SeqCst), 2);

    let output = &outcome.body["output"];
    let timing_id = Uuid::parse_str(
        output["timing_document_id"]
            .as_str()
            .expect("the timing document id"),
    )
    .expect("a timing document UUID");
    let bytes = document_bytes(&pg, seeded.tenant, timing_id).await;
    let timing: Value = serde_json::from_slice(&bytes).expect("the timing document is JSON");

    let scenes = timing["scenes"].as_array().expect("the manifest scenes");
    assert_eq!(scenes.len(), 2);
    assert_eq!(scenes[0]["key"], json!("B1"));
    assert_close(
        scenes[0]["duration_seconds"].as_f64().expect("B1 duration"),
        6.0,
        "B1 duration_seconds",
    );
    assert_eq!(scenes[0]["words"], json!(13));
    assert_close(
        scenes[0]["words_per_second"]
            .as_f64()
            .expect("B1 words/sec"),
        2.17,
        "B1 words_per_second",
    );
    assert_eq!(scenes[0]["text"], json!(b1));
    assert_eq!(scenes[0]["seconds"], json!(6.0));
    assert_eq!(
        scenes[0]["wav_document_id"], output["documents"]["B1"],
        "the manifest names the stored WAV document"
    );

    assert_eq!(scenes[1]["key"], json!("B2"));
    assert_close(
        scenes[1]["duration_seconds"].as_f64().expect("B2 duration"),
        4.5,
        "B2 duration_seconds",
    );
    assert_eq!(scenes[1]["words"], json!(15));
    assert_close(
        scenes[1]["words_per_second"]
            .as_f64()
            .expect("B2 words/sec"),
        3.33,
        "B2 words_per_second",
    );

    let totals = &timing["totals"];
    assert_eq!(totals["scene_count"], json!(2));
    assert_close(
        totals["seconds"].as_f64().expect("total seconds"),
        10.5,
        "totals.seconds",
    );
    assert_close(
        totals["duration_seconds"].as_f64().expect("total duration"),
        10.5,
        "totals.duration_seconds",
    );
    assert_eq!(totals["words"], json!(28));
    assert_close(
        totals["words_per_second"]
            .as_f64()
            .expect("total words/sec"),
        2.67,
        "totals.words_per_second",
    );
    assert_close(
        totals["max_scene_words_per_second"]
            .as_f64()
            .expect("max scene words/sec"),
        3.33,
        "totals.max_scene_words_per_second",
    );

    let (status, meta): (String, Value) =
        sqlx::query_as("SELECT status, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(timing_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the timing document row");
    assert_eq!(status, "active");
    assert_eq!(meta["content_type"], json!("application/json"));
}

/// VOP-3.3 — storyboard alignment accepts a stored `produce.film_storyboard` document
/// (`scenes[].id` + `duration_ms`) and a stored `produce.film_timeline` document
/// (`chapters[].key` + `start_seconds`/`end_seconds` for clips, authored `seconds` for slides),
/// ordering the scenes by the aligned document.
/// @verify=VOP-3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn storyboard_alignment_accepts_film_storyboard_and_timeline_documents() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    seal_licence_token(&pg, &seeded).await;
    let stub = stub_speech_host(vec![2.0, 3.0]).await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;

    // A stored `produce.film_storyboard` document: scenes keyed by `id`, timed in `duration_ms`.
    let storyboard_bytes = serde_json::to_vec(&json!({
        "schema": "conveyor.film_storyboard/1",
        "brief": "Een korte demo over de planner",
        "target_duration_ms": 5000,
        "total_duration_ms": 5000,
        "scenes": [
            {"id": "B1", "index": 0, "duration_ms": 2000, "kind": "clip"},
            {"id": "B2", "index": 1, "duration_ms": 3000, "kind": "slide"},
        ],
    }))
    .expect("storyboard JSON");
    let storyboard_id = create_document(
        &running,
        "storyboard",
        "application/json",
        &storyboard_bytes,
    )
    .await;

    // Narration arrives in reverse order; alignment follows the storyboard's order.
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "film": "demo-film",
                "storyboard": storyboard_id.clone(),
                "scenes": [
                    {"key": "B2", "text": "De tweede scène", "seconds": 3.0},
                    {"key": "B1", "text": "De eerste scène", "seconds": 2.0},
                ],
            }),
        ),
    )
    .await
    .expect("alignment against a film_storyboard document succeeds");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let keys: Vec<&str> = outcome.body["output"]["scenes"]
        .as_array()
        .expect("the measured scenes")
        .iter()
        .map(|scene| scene["key"].as_str().expect("a scene key"))
        .collect();
    assert_eq!(keys, ["B1", "B2"], "alignment uses the storyboard order");
    assert_eq!(stub.hits.load(Ordering::SeqCst), 2);

    // A stored `produce.film_timeline` document: chapters keyed by `key`, timed by the clip
    // range `start_seconds`..`end_seconds`.
    let timeline_bytes = serde_json::to_vec(&json!({
        "schema": "conveyor.film_timeline/1",
        "storyboard_document": storyboard_id,
        "chapters": [
            {
                "kind": "clip",
                "key": "B1",
                "source": "take-1",
                "start_seconds": 0.0,
                "end_seconds": 2.0,
            },
            {
                "kind": "clip",
                "key": "B2",
                "source": "take-1",
                "start_seconds": 2.0,
                "end_seconds": 5.0,
            },
            {
                "kind": "slide",
                "key": "B3",
                "slide": "S03",
                "seconds": 4.0,
            },
        ],
    }))
    .expect("timeline JSON");
    let timeline_id =
        create_document(&running, "timeline", "application/json", &timeline_bytes).await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "film": "demo-film",
                "storyboard": timeline_id,
                "scenes": [
                    {"key": "B3", "text": "De derde scène", "seconds": 4.0},
                    {"key": "B2", "text": "De tweede scène", "seconds": 3.0},
                    {"key": "B1", "text": "De eerste scène", "seconds": 2.0},
                ],
            }),
        ),
    )
    .await
    .expect("alignment against a film_timeline document succeeds");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let scenes = outcome.body["output"]["scenes"]
        .as_array()
        .expect("the measured scenes");
    let keys: Vec<&str> = scenes
        .iter()
        .map(|scene| scene["key"].as_str().expect("a scene key"))
        .collect();
    assert_eq!(
        keys,
        ["B1", "B2", "B3"],
        "alignment uses the timeline order"
    );
    assert_eq!(
        scenes[2]["seconds"].as_f64().expect("B3 seconds"),
        4.0,
        "the slide chapter's authored seconds align the scene"
    );
    assert_eq!(stub.hits.load(Ordering::SeqCst), 5);
}

/// A tenant-configured speech provider makes its language usable in `produce.vo_pack`: the
/// preflight plans against the provider (accepting `nl-NL`, selecting its voice) and refuses a
/// language the provider does not speak before any synthesis call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn provider_supported_language_is_accepted_and_refused() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    seal_licence_token(&pg, &seeded).await;
    let stub = stub_speech_host(vec![2.0]).await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;

    // Register the tenant's Dutch provider through service_endpoint.set. The action keeps the
    // destination https-only; the test then points the stored loopback row at the stub.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.stub.example/",
                "model": "qwen3-tts-test",
                "token": "test-tts-token",
                "settings": {"language": "nl-NL", "voice": "nl_NL-xander"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&pg.super_pool)
    .await
    .expect("drop the https-only shape for the loopback stub row");
    sqlx::query(
        "UPDATE tenant_service_endpoint SET destination_url = $1
          WHERE tenant_id = $2 AND service = 'tts'",
    )
    .bind(&stub.base)
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("point the tenant tts endpoint at the loopback stub");

    // nl-NL is accepted against the configured provider, and the composed speech request carries
    // the provider's selected voice and canonical language.
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "film": "demo-film",
                "scenes": [{
                    "key": "B1",
                    "text": "Goedemorgen",
                    "seconds": 2.0,
                    "language": "nl-NL",
                }],
            }),
        ),
    )
    .await
    .expect("the Dutch provider speaks nl-NL");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits.load(Ordering::SeqCst), 1);
    let bodies = stub.bodies.lock().expect("the bodies lock").clone();
    assert_eq!(bodies[0]["voice"], json!("nl_NL-xander"));
    assert_eq!(bodies[0]["language"], json!("nl-NL"));
    assert_eq!(bodies[0]["text"], json!("Goedemorgen"));

    // A language the provider does not speak is refused by field before any synthesis call.
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "film": "demo-film",
                "scenes": [{
                    "key": "B1",
                    "text": "Guten Morgen",
                    "seconds": 2.0,
                    "language": "de-DE",
                }],
            }),
        ),
    )
    .await
    .expect_err("the Dutch provider speaks no German");
    assert_eq!(error.status, 422, "{error:?}");
    assert!(
        error.errors.iter().any(|field| {
            field.field == "scenes.0.language" && field.code == "voice_language_unsupported"
        }),
        "the refusal is field-scoped on the scene language: {:?}",
        error.errors
    );
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        1,
        "refused before any synthesis call"
    );
}

/// VOP-2.3 — a supplied document that is not a valid WAV is refused by scene key and no timing
/// document is stored.
/// @verify=VOP-2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_wav_supplied_document_is_refused() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let text_document =
        create_document(&running, "not audio", "text/plain", b"not a wav file").await;
    seal_licence_token(&pg, &seeded).await;
    let stub = stub_speech_host(vec![2.0]).await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &stub.base, None).await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "film": "demo-film",
                "scenes": [{
                    "key": "B1",
                    "text": "Een regel met tekst",
                    "seconds": 2.0,
                    "audio_document": text_document,
                }],
            }),
        ),
    )
    .await
    .expect_err("a supplied text/plain document is refused as not a WAV");
    assert_eq!(error.status, 422, "{error:?}");
    assert!(
        error
            .errors
            .iter()
            .any(|field| field.field == "scenes.0.audio_document" && field.detail.contains("B1")),
        "the refusal is field-scoped and names the scene key: {:?}",
        error.errors
    );
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        0,
        "no synthesis is spent on a refused supplied document"
    );
    assert_eq!(
        timing_document_count(&pg, seeded.tenant_id).await,
        0,
        "no timing document is stored"
    );
}
