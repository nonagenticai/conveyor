//! #2711 U2 (P2) — `produce.demo_film` composes ordered chapters (animated slides, recorded
//! clips and stills), per-chapter narration, captions, aligned marks and a standalone deck into
//! one film.
//!
//! The composer is a detached handler: it holds the pool, never the invocation transaction, so
//! it can enqueue media jobs and read their completion back while the stub worker below finishes
//! each one. The stub marks every composed media job succeeded with an artefact carrying the
//! job's own declared output name and content type — the same minimum the sibling
//! `walkthrough_chain.rs` and `deck_animate.rs` suites use.
//!
//! Invocations go through `conveyor_actions::invoke` with `Authority::Internal`, the detached
//! arm's only door.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use conveyor_actions::invoke::{Authority, InvokeRequest};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// The fixture's environment is process-global; the tests run one at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const ACTION: &str = "produce.demo_film";
const PRODUCE_VIDEO_KIND: &str = "media.produce_video";
const COMPILE_KIND: &str = "media.compile_video";
const RENDER_KIND: &str = "media.render_timeline";
const CAPTIONS_KIND: &str = "media.export_captions";
const MUX_KIND: &str = "media.mux_video";

const PNG_1X1: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";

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
        request_id: Some("demo-film".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

/// A minimal runner worker: every composed media job becomes a succeeded attempt whose single
/// `runner_artefact` is the file the job's instruction declared, with the declared content type.
fn spawn_worker(pg: &support::Pg, tenant_id: Uuid) -> tokio::task::JoinHandle<()> {
    let pool = pg.super_pool.clone();
    tokio::spawn(async move {
        loop {
            let jobs: Vec<(Uuid, String, String, String)> = sqlx::query_as(
                "SELECT id, kind,
                        coalesce(payload -> 'outputs' -> 0 ->> 'name', 'out.bin'),
                        coalesce(payload -> 'outputs' -> 0 ->> 'content_type', 'video/mp4')
                   FROM job
                  WHERE tenant_id = $1
                    AND status IN ('pending', 'running')
                    AND kind IN ($2, $3, $4, $5, $6)
                  ORDER BY created_at, id",
            )
            .bind(tenant_id)
            .bind(PRODUCE_VIDEO_KIND)
            .bind(COMPILE_KIND)
            .bind(RENDER_KIND)
            .bind(CAPTIONS_KIND)
            .bind(MUX_KIND)
            .fetch_all(&pool)
            .await
            .expect("the stub reads the composed jobs");
            for (job_id, _kind, name, content_type) in jobs {
                finish_with_artefact(&pool, tenant_id, job_id, &name, &content_type).await;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
}

/// Mark one job succeeded with a stored artefact, in one transaction.
async fn finish_with_artefact(
    pool: &PgPool,
    tenant_id: Uuid,
    job_id: Uuid,
    name: &str,
    content_type: &str,
) {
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
         VALUES ($1, $2, $3, $4, 4096, $5, $6)",
    )
    .bind(tenant_id)
    .bind(run_id)
    .bind(name)
    .bind("ab".repeat(32))
    .bind(content_type)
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

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn png_bytes() -> Vec<u8> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(PNG_1X1)
        .expect("the 1x1 PNG fixture decodes")
}

/// A real, ffprobe-readable H.264 MP4: 16x16, 1 fps, 11 seconds, a single solid colour. The
/// composer probes every clip chapter's decoded duration, so the fixture must be a decodable
/// container rather than a bare `ftyp` header; 11 s clears the 10 s mark-trim fixture.
const TINY_MP4_BASE64: &str = concat!(
    "AAAAIGZ0eXBpc29tAAACAGlzb21pc28yYXZjMW1wNDEAAANObW9vdgAAAGxtdmhkAAAAAAAAAAAAAAAAAAAD6AAAKvgAAQAAAQAA",
    "AAAAAAAAAAAAAAEAAAAAAAAAAAAAAAAAAAABAAAAAAAAAAAAAAAAAABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAA",
    "Anh0cmFrAAAAXHRraGQAAAADAAAAAAAAAAAAAAABAAAAAAAAKvgAAAAAAAAAAAAAAAAAAAAAAAEAAAAAAAAAAAAAAAAAAAABAAAA",
    "AAAAAAAAAAAAAABAAAAAABAAAAAQAAAAAAAkZWR0cwAAABxlbHN0AAAAAAAAAAEAACr4AAAAAAABAAAAAAHwbWRpYQAAACBtZGhk",
    "AAAAAAAAAAAAAAAAAABAAAACwABVxAAAAAAALWhkbHIAAAAAAAAAAHZpZGUAAAAAAAAAAAAAAABWaWRlb0hhbmRsZXIAAAABm21p",
    "bmYAAAAUdm1oZAAAAAEAAAAAAAAAAAAAACRkaW5mAAAAHGRyZWYAAAAAAAAAAQAAAAx1cmwgAAAAAQAAAVtzdGJsAAAAt3N0c2QA",
    "AAAAAAAAAQAAAKdhdmMxAAAAAAAAAAEAAAAAAAAAAAAAAAAAAAAAABAAEABIAAAASAAAAAAAAAABFUxhdmM2My4yNC4xMDAgbGli",
    "eDI2NAAAAAAAAAAAAAAAGP//AAAALWF2Y0MBQsAK/+EAFWdCwAraewEQAAADABAAAAMAIPEiagEABWjOAZcgAAAAEHBhc3AAAAAB",
    "AAAAAQAAABRidHJ0AAAAAAAAAgoAAAAAAAAAGHN0dHMAAAAAAAAAAQAAAAsAAEAAAAAAFHN0c3MAAAAAAAAAAQAAAAEAAAAcc3Rz",
    "YwAAAAAAAAABAAAAAQAAAAsAAAABAAAAQHN0c3oAAAAAAAAAAAAAAAsAAAJoAAAAEwAAAAsAAAAJAAAACQAAAAkAAAAJAAAAJAAA",
    "AAkAAAAJAAAACQAAABRzdGNvAAAAAAAAAAEAAAN+AAAAYnVkdGEAAABabWV0YQAAAAAAAAAhaGRscgAAAAAAAAAAbWRpcmFwcGwA",
    "AAAAAAAAAAAAAAAtaWxzdAAAACWpdG9vAAAAHWRhdGEAAAABAAAAAExhdmY2My4xNi4xMDAAAAAIZnJlZQAAAtZtZGF0AAACUwYF",
    "//9P3EXpvebZSLeWLNgg2SPu73gyNjQgLSBjb3JlIDE2NSByMzIyMiBiMzU2MDVhIC0gSC4yNjQvTVBFRy00IEFWQyBjb2RlYyAt",
    "IENvcHlsZWZ0IDIwMDMtMjAyNSAtIGh0dHA6Ly93d3cudmlkZW9sYW4ub3JnL3gyNjQuaHRtbCAtIG9wdGlvbnM6IGNhYmFjPTAg",
    "cmVmPTEgZGVibG9jaz0wOjA6MCBhbmFseXNlPTA6MCBtZT1kaWEgc3VibWU9MCBwc3k9MSBwc3lfcmQ9MS4wMDowLjAwIG1peGVk",
    "X3JlZj0wIG1lX3JhbmdlPTE2IGNocm9tYV9tZT0xIHRyZWxsaXM9MCA4eDhkY3Q9MCBjcW09MCBkZWFkem9uZT0yMSwxMSBmYXN0",
    "X3Bza2lwPTEgY2hyb21hX3FwX29mZnNldD0wIHRocmVhZHM9MSBsb29rYWhlYWRfdGhyZWFkcz0xIHNsaWNlZF90aHJlYWRzPTAg",
    "bnI9MCBkZWNpbWF0ZT0xIGludGVybGFjZWQ9MCBibHVyYXlfY29tcGF0PTAgY29uc3RyYWluZWRfaW50cmE9MCBiZnJhbWVzPTAg",
    "d2VpZ2h0cD0wIGtleWludD0yNTAga2V5aW50X21pbj0xIHNjZW5lY3V0PTAgaW50cmFfcmVmcmVzaD0wIHJjPWNyZiBtYnRyZWU9",
    "MCBjcmY9NTEuMCBxY29tcD0wLjYwIHFwbWluPTAgcXBtYXg9NjkgcXBzdGVwPTQgaXBfcmF0aW89MS40MCBhcT0wAIAAAAANZYiE",
    "OhGKAAxwAD0dwAAAAA9BmiAUrwpd3d3d3d3d3d8AAAAHQZpAFa9XwAAAAAVBmmAVpQAAAAVBmoAVpQAAAAVBmqAVpQAAAAVBmsAV",
    "pQAAAAVBmuAWpQAAAAVBmwAWpQAAAAVBmyAWpQAAAAVBm0AWpQ=="
);

fn tiny_mp4() -> Vec<u8> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(TINY_MP4_BASE64)
        .expect("the tiny MP4 fixture decodes")
}

/// A complete RIFF/WAVE file declaring exactly `seconds` at 8 kHz 8-bit mono. The action's WAV
/// duration reader measures the data chunk against the fmt byte rate, so the declared length is
/// what aligns the chapter.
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

/// The narration host's stub: answers the speech route with a WAV of `seconds` and counts calls.
async fn stub_speech_host(seconds: f64) -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let encoded = base64(&wav_seconds(seconds));
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
        axum::routing::post(move || {
            let counter = counter.clone();
            let encoded = encoded.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                axum::Json(json!({
                    "audio_base64": encoded,
                    "sample_rate": 8000,
                    "duration_sec": 3.0,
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

/// Seal the tenant's canonical `tts.token`, the credential the speech host's gate introspects.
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
        conveyor_actions::documents::actions::fetch_bytes(&mut tx, tenant, id, "demo_film_test")
            .await
            .expect("fetch the stored document bytes");
    tx.commit().await.expect("commit the document read");
    loaded.bytes
}

async fn document_row(pg: &support::Pg, tenant_id: Uuid, id: Uuid) -> (String, String, Value) {
    sqlx::query_as("SELECT kind, status, meta FROM document WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the stored document row")
}

/// Every composed media job, in creation order, with its payload.
async fn composed_jobs(pool: &PgPool, tenant_id: Uuid) -> Vec<(String, String, Value)> {
    sqlx::query_as(
        "SELECT kind, status, payload
           FROM job
          WHERE tenant_id = $1 AND kind IN ($2, $3, $4, $5, $6)
          ORDER BY created_at, id",
    )
    .bind(tenant_id)
    .bind(PRODUCE_VIDEO_KIND)
    .bind(COMPILE_KIND)
    .bind(RENDER_KIND)
    .bind(CAPTIONS_KIND)
    .bind(MUX_KIND)
    .fetch_all(pool)
    .await
    .expect("the composed media jobs")
}

async fn plan_document(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    let plan_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM document
          WHERE tenant_id = $1
            AND meta ->> 'action' = $2
            AND meta ->> 'step' = 'plan'",
    )
    .bind(seeded.tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored render plan document");
    let bytes = document_bytes(pg, seeded.tenant, plan_id).await;
    serde_json::from_slice(&bytes).expect("the plan document is JSON")
}

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{what}: expected {expected}, found {actual}"
    );
}

/// DF-U2.1 — animated slides and a recorded clip interleave into one film at the requested
/// geometry and cadence; the plan's segments are the chapters in order.
// @verify=DF-U2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slides_and_clips_compose_one_film() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;

    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [
                    {"kind": "slide", "source": "0", "seconds": 2.0},
                    {"kind": "clip", "source": clip_id, "seconds": 3.0},
                    {"kind": "slide", "source": "1", "seconds": 2.5},
                    {"kind": "slide", "source": "Closing", "seconds": 2.0},
                ],
                "deck": {
                    "title": "Demo deck",
                    "theme": "conveyor",
                    "slides": [
                        {"layout": "title", "title": "Demo title"},
                        {"layout": "bullets", "title": "Section", "bullets": ["one", "two"]},
                        {"layout": "title", "title": "Closing"},
                    ],
                },
                "output": {"width": 1280, "height": 720, "fps": 24},
            }),
        ),
    )
    .await
    .expect("the composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    let film_id = output["film_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the film document id");
    assert_close(
        output["duration_s"].as_f64().expect("duration_s"),
        9.5,
        "the chapter sum",
    );
    assert!(
        output
            .get("captions_srt_document_id")
            .is_none_or(Value::is_null)
    );
    assert_eq!(
        output["chapters"].as_array().map(|chapters| chapters.len()),
        Some(4)
    );

    // The film is the render job's stored `video/mp4` artefact.
    let (kind, status, meta) = document_row(&pg, seeded.tenant_id, film_id).await;
    assert_eq!((kind.as_str(), status.as_str()), ("document", "active"));
    assert_eq!(meta["content_type"], json!("video/mp4"));
    assert_eq!(meta["action"], json!(ACTION));
    assert_eq!(meta["step"], json!("render"));

    // The plan's segments are the four chapters in order, at 1280x720 24 fps.
    let plan = plan_document(&pg, &seeded).await;
    assert_eq!(plan["schema"], json!("studio.render-plan/1"));
    assert_eq!(plan["settings"]["width"], json!(1280));
    assert_eq!(plan["settings"]["height"], json!(720));
    assert_eq!(plan["settings"]["fps"], json!(24));
    assert_eq!(plan["settings"]["sample_rate"], json!(48000));
    let segments = plan["segments"].as_array().expect("plan segments");
    assert_eq!(segments.len(), 4, "{plan}");
    let expected = [
        ("inputs/chapter-0001.mp4", 0_u64, 180_000_u64),
        ("inputs/chapter-0002.mp4", 180_000, 450_000),
        ("inputs/chapter-0003.mp4", 450_000, 675_000),
        ("inputs/chapter-0004.mp4", 675_000, 855_000),
    ];
    for (index, (source, start, end)) in expected.iter().enumerate() {
        let segment = &segments[index];
        assert_eq!(segment["index"], json!(index as u32));
        assert_eq!(segment["start_ticks"], json!(start));
        assert_eq!(segment["end_ticks"], json!(end));
        assert_eq!(
            segment["key"].as_str().map(str::len),
            Some(64),
            "a segment key is a sha256"
        );
        let video = &segment["edl"]["tracks"][0];
        assert_eq!(video["kind"], json!("video"));
        assert_eq!(video["clips"][0]["source"], json!(source));
    }
    // The clip chapter's plan source is the caller's document; the slide chapters are the clips
    // `decks.animate` stored.
    let sources = plan["sources"].as_array().expect("plan sources");
    let clip_source = sources
        .iter()
        .find(|source| source["name"] == json!("inputs/chapter-0002.mp4"))
        .expect("the clip chapter's source");
    assert_eq!(clip_source["document_id"], json!(clip_id));

    // Three slide chapters render through `decks.animate` (one `media.produce_video` each), then
    // the timeline render joins all four chapters.
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let kinds: Vec<&str> = jobs.iter().map(|job| job.0.as_str()).collect();
    let expected_kinds = vec![
        PRODUCE_VIDEO_KIND,
        PRODUCE_VIDEO_KIND,
        PRODUCE_VIDEO_KIND,
        RENDER_KIND,
    ];
    assert_eq!(kinds, expected_kinds, "{jobs:?}");
    assert!(jobs.iter().all(|job| job.1 == "succeeded"), "{jobs:?}");
    for (index, duration_ms) in [2000_u64, 2500, 2000].iter().enumerate() {
        let params = &jobs[index].2["params"];
        assert_eq!(params["duration_ms"], json!(duration_ms));
        assert_eq!(params["fps"], json!(24));
        assert_eq!(params["width"], json!(1280));
        assert_eq!(params["height"], json!(720));
    }
    let render = &jobs[3].2;
    assert_eq!(render["params"]["quality"], json!("final"));
    assert_eq!(render["params"]["settings"]["width"], json!(1280));
    assert_eq!(render["params"]["settings"]["height"], json!(720));
    assert_eq!(render["params"]["settings"]["fps"], json!(24));
    let input_names: Vec<&str> = render["inputs"]
        .as_array()
        .expect("the render job's inputs")
        .iter()
        .map(|input| input["name"].as_str().expect("an input name"))
        .collect();
    for name in [
        "plan",
        "chapter-0001.mp4",
        "chapter-0002.mp4",
        "chapter-0003.mp4",
        "chapter-0004.mp4",
    ] {
        assert!(input_names.contains(&name), "no {name} input in {render}");
    }
    assert_eq!(input_names.len(), 5, "{render}");

    // No captions were requested: neither caption export nor the subtitle-only mux ran.
    assert!(
        !kinds_contains(&jobs, CAPTIONS_KIND) && !kinds_contains(&jobs, MUX_KIND),
        "{jobs:?}"
    );
}

fn kinds_contains(jobs: &[(String, String, Value)], kind: &str) -> bool {
    jobs.iter().any(|job| job.0.as_str() == kind)
}

/// DF-U2.2 — text and supplied-WAV narration are muxed per chapter, captions export as srt/vtt
/// sidecars with a soft subtitle stream, a longer narration stretches its chapter, and marks are
/// aligned to the final timeline.
// @verify=DF-U2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn narration_subtitles_and_marks_align() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    seal_licence_token(&pg, &seeded).await;
    let (speech, speech_hits) = stub_speech_host(3.0).await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &speech, None).await;

    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;
    let audio_id = create_document(
        &running,
        "supplied narration",
        "audio/wav",
        &wav_seconds(2.5),
    )
    .await;
    let png_id = create_document(&running, "still image", "image/png", &png_bytes()).await;

    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [
                    {
                        "kind": "slide",
                        "source": "0",
                        "seconds": 2.0,
                        "narration": {"text": "Welkom bij de demo", "language": "en-US"},
                        "captions": "Welkom bij de demo",
                        "marks": [{"key": "intro", "at_seconds": 1.0}],
                    },
                    {
                        "kind": "clip",
                        "source": clip_id,
                        "seconds": 2.5,
                        "narration": {"audio_document": audio_id},
                        "captions": "Het scherm",
                        "marks": [{"key": "screen", "at_seconds": 0.5}],
                    },
                    {
                        "kind": "still",
                        "source": png_id,
                        "seconds": 1.0,
                        "captions": "Het slot",
                        "marks": [{"key": "end", "at_seconds": 0.2}],
                    },
                ],
                "deck": {
                    "title": "Narration deck",
                    "slides": [{"layout": "title", "title": "Welcome"}],
                },
                "output": {
                    "width": 1280,
                    "height": 720,
                    "fps": 30,
                    "subtitle_language": "nld",
                },
            }),
        ),
    )
    .await
    .expect("the narration composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        speech_hits.load(Ordering::SeqCst),
        1,
        "one synthesis for the one text narration; the supplied WAV skips synthesis"
    );
    let output = &outcome.body["output"];
    assert_close(
        output["duration_s"].as_f64().expect("duration_s"),
        6.5,
        "the stretched chapter sum",
    );
    let chapters = output["chapters"].as_array().expect("chapters");
    assert_eq!(chapters.len(), 3);
    assert_close(
        chapters[0]["duration_s"].as_f64().unwrap(),
        3.0,
        "chapter 0 stretch",
    );
    assert_eq!(chapters[0]["stretched"], json!(true));
    assert_close(
        chapters[1]["duration_s"].as_f64().unwrap(),
        2.5,
        "chapter 1",
    );
    assert_eq!(chapters[1]["stretched"], json!(false));
    assert_close(
        chapters[2]["duration_s"].as_f64().unwrap(),
        1.0,
        "chapter 2 still",
    );
    assert_eq!(chapters[2]["stretched"], json!(false));

    // Marks align to the final timeline: chapter 0's 1.0s mark stretches with the 2s→3s chapter
    // (1.5s); chapter 1 starts at 3.0s and marks at +0.5s; chapter 2 starts at 5.5s and marks at
    // +0.2s.
    let expected_marks = [
        (0_u64, "intro", 1.5_f64),
        (1, "screen", 3.5),
        (2, "end", 5.7),
    ];
    let marks = output["marks"].as_array().expect("output marks");
    assert_eq!(marks.len(), 3, "{marks:?}");
    for (index, (chapter, key, at)) in expected_marks.iter().enumerate() {
        assert_eq!(marks[index]["chapter"], json!(chapter));
        assert_eq!(marks[index]["key"], json!(*key));
        assert_close(marks[index]["at_seconds"].as_f64().unwrap(), *at, key);
    }
    let marks_document_id = output["marks_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the marks document id");
    let stored_marks: Value =
        serde_json::from_slice(&document_bytes(&pg, seeded.tenant, marks_document_id).await)
            .expect("the stored marks JSON");
    assert_eq!(
        stored_marks, output["marks"],
        "the marks document holds the aligned marks"
    );

    // The plan stretches chapter 0 and puts each narration on its own segment's audio track.
    let plan = plan_document(&pg, &seeded).await;
    let segments = plan["segments"].as_array().expect("segments");
    assert_eq!(segments.len(), 3);
    let bounds = [(0_u64, 270_000_u64), (270_000, 495_000), (495_000, 585_000)];
    for (index, (start, end)) in bounds.iter().enumerate() {
        assert_eq!(segments[index]["start_ticks"], json!(start));
        assert_eq!(segments[index]["end_ticks"], json!(end));
    }
    let segment0_tracks = segments[0]["edl"]["tracks"].as_array().expect("tracks");
    assert_eq!(
        segment0_tracks.len(),
        2,
        "picture + narration: {:?}",
        segment0_tracks
    );
    assert_eq!(segment0_tracks[1]["kind"], json!("audio"));
    assert_eq!(
        segment0_tracks[1]["clips"][0]["source"],
        json!("inputs/narration-0001.wav")
    );
    let segment1_tracks = segments[1]["edl"]["tracks"].as_array().expect("tracks");
    assert_eq!(
        segment1_tracks[1]["clips"][0]["source"],
        json!("inputs/narration-0002.wav")
    );
    let segment2_tracks = segments[2]["edl"]["tracks"].as_array().expect("tracks");
    assert_eq!(segment2_tracks.len(), 1, "the still has no narration");

    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    // The supplied WAV is the second chapter's narration input, not a synthesis output.
    let render_job = jobs
        .iter()
        .find(|job| job.0.as_str() == RENDER_KIND)
        .expect("the timeline render job");
    let narration_input = render_job.2["inputs"]
        .as_array()
        .expect("render inputs")
        .iter()
        .find(|input| input["name"] == json!("narration-0002.wav"))
        .expect("the narration-0002 input");
    assert_eq!(narration_input["document_id"], json!(audio_id));

    // Caption sidecars: one srt and one vtt job with the stretched chapter cues.
    let caption_jobs: Vec<&(String, String, Value)> = jobs
        .iter()
        .filter(|job| job.0.as_str() == CAPTIONS_KIND)
        .collect();
    assert_eq!(caption_jobs.len(), 2, "{jobs:?}");
    let formats: Vec<&str> = caption_jobs
        .iter()
        .map(|job| job.2["params"]["format"].as_str().expect("caption format"))
        .collect();
    assert!(
        formats.contains(&"srt") && formats.contains(&"vtt"),
        "{formats:?}"
    );
    for job in &caption_jobs {
        assert_eq!(job.1, "succeeded", "{job:?}");
        let cues = job.2["params"]["cues"].as_array().expect("caption cues");
        assert_eq!(cues.len(), 3, "{cues:?}");
        let expected_cues = [
            (0_u64, 270_000_u64, "Welkom bij de demo"),
            (270_000, 495_000, "Het scherm"),
            (495_000, 585_000, "Het slot"),
        ];
        for (index, (start, end, text)) in expected_cues.iter().enumerate() {
            assert_eq!(cues[index]["start_ticks"], json!(start));
            assert_eq!(cues[index]["end_ticks"], json!(end));
            assert_eq!(cues[index]["text"], json!(text));
        }
    }

    // The caption documents exist as active sidecars with their declared MIME types.
    let srt_id = output["captions_srt_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the srt document id");
    let vtt_id = output["captions_vtt_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the vtt document id");
    let (_, srt_status, srt_meta) = document_row(&pg, seeded.tenant_id, srt_id).await;
    assert_eq!(srt_status, "active");
    assert_eq!(srt_meta["content_type"], json!("application/x-subrip"));
    assert_eq!(srt_meta["step"], json!("captions-srt"));
    let (_, vtt_status, vtt_meta) = document_row(&pg, seeded.tenant_id, vtt_id).await;
    assert_eq!(vtt_status, "active");
    assert_eq!(vtt_meta["content_type"], json!("text/vtt"));
    assert_eq!(vtt_meta["step"], json!("captions-vtt"));

    // The subtitle-only mux joins the rendered film and the SRT with no narration audio input;
    // its artefact is the returned film document.
    let mux_job = jobs
        .iter()
        .find(|job| job.0.as_str() == MUX_KIND)
        .expect("the subtitle mux job");
    assert_eq!(mux_job.1, "succeeded", "{mux_job:?}");
    assert_eq!(mux_job.2["params"]["video_url"], json!("inputs/video.mp4"));
    assert_eq!(
        mux_job.2["params"]["subtitle_url"],
        json!("inputs/subtitles.srt")
    );
    assert_eq!(mux_job.2["params"]["name"], json!("demo-film.mp4"));
    assert_eq!(
        mux_job.2["params"]["subtitle_language"],
        json!("nld"),
        "{mux_job:?}"
    );
    assert!(
        mux_job.2["params"].get("audio_url").is_none(),
        "the rendered film's audio track is kept: {}",
        mux_job.2
    );
    let mux_inputs = mux_job.2["inputs"].as_array().expect("mux inputs");
    assert_eq!(mux_inputs.len(), 2, "{mux_job:?}");
    let subtitle_input = mux_inputs
        .iter()
        .find(|input| input["name"] == json!("subtitles.srt"))
        .expect("the subtitle input");
    assert_eq!(subtitle_input["document_id"], json!(srt_id.to_string()));
    let film_id = output["film_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the film document id");
    let (_, film_status, film_meta) = document_row(&pg, seeded.tenant_id, film_id).await;
    assert_eq!(film_status, "active");
    assert_eq!(film_meta["content_type"], json!("video/mp4"));
    assert_eq!(film_meta["step"], json!("mux"));
}

/// Hard-fail when a required media fixture tool is missing. Owner decision 2026-12-17 (D8):
/// a silent `return` made a missing prerequisite look like a passing test (#3437).
fn require_ffmpeg_tools() {
    let mut missing = Vec::new();
    for tool in ["ffmpeg", "ffprobe"] {
        if !conveyor_media::common::process::available(tool) {
            missing.push(tool);
        }
    }
    assert!(
        missing.is_empty(),
        "precondition failed: missing required tool(s): {}",
        missing.join(", ")
    );
}

/// Non-WAV narration formats accepted by the document store (MP3, OGG, FLAC) are measured with
/// ffprobe, named with their own extension in the plan, and stretch their chapter to the
/// narration duration exactly as WAV does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_wav_narration_formats_are_measured_and_stretched() {
    use conveyor_media::common::process;
    require_ffmpeg_tools();
    let _serial = SERIAL.lock().await;
    let dir = std::env::temp_dir().join(format!("conveyor-demo-film-nonwav-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).expect("create the audio fixture dir");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let formats = [
        ("mp3", "audio/mpeg"),
        ("ogg", "audio/ogg"),
        ("flac", "audio/flac"),
    ];
    let mut audio_ids = Vec::new();
    for (extension, content_type) in formats {
        let path = dir.join(format!("voice.{extension}"));
        let args: Vec<String> = [
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=2.5:sample_rate=48000",
            "-ac",
            "2",
            &path.display().to_string(),
        ]
        .iter()
        .map(|value| (*value).to_owned())
        .collect();
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generate {extension}: {}", finished.tail());
        let bytes = std::fs::read(&path).expect("read the generated narration");
        let id = create_document(&running, extension, content_type, &bytes).await;
        audio_ids.push((extension, id));
    }
    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;
    let chapters: Vec<Value> = audio_ids
        .iter()
        .map(|(extension, id)| {
            json!({
                "kind": "clip",
                "source": clip_id.clone(),
                "seconds": 1.0,
                "narration": {"audio_document": id},
                "captions": format!("Chapter {extension}"),
            })
        })
        .collect();
    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(&seeded, json!({"chapters": chapters})),
    )
    .await
    .expect("the non-WAV narration composer succeeds");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    let chapters_out = output["chapters"].as_array().expect("chapters");
    assert_eq!(chapters_out.len(), 3);
    let mut total = 0.0;
    for chapter in chapters_out {
        let duration = chapter["duration_s"].as_f64().unwrap();
        assert!(
            (duration - 2.5).abs() < 0.3,
            "the 1 s chapter stretches to the ~2.5 s narration, got {duration}: {}",
            outcome.body
        );
        assert_eq!(chapter["stretched"], json!(true));
        total += duration;
    }
    assert!(
        total > 7.0,
        "three stretched chapters last ~7.5 s, got {total}: {}",
        outcome.body
    );
    let film_duration = output["duration_s"].as_f64().expect("duration_s");
    assert!(
        (film_duration - total).abs() < 0.01,
        "the film duration {film_duration} is the sum of the chapter durations {total}"
    );

    let plan = plan_document(&pg, &seeded).await;
    let segments = plan["segments"].as_array().expect("plan segments");
    assert_eq!(segments.len(), 3, "{plan}");
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let render_job = jobs
        .iter()
        .find(|job| job.0.as_str() == RENDER_KIND)
        .expect("the timeline render job");
    for (index, (extension, id)) in audio_ids.iter().enumerate() {
        let name = format!("narration-{:04}.{extension}", index + 1);
        let expected_input = format!("inputs/{name}");
        let audio_track = segments[index]["edl"]["tracks"][1]
            .as_object()
            .unwrap_or_else(|| panic!("chapter {index} audio track: {plan}"));
        assert_eq!(audio_track["kind"], json!("audio"));
        assert_eq!(audio_track["clips"][0]["source"], json!(expected_input));
        let input = render_job.2["inputs"]
            .as_array()
            .expect("render inputs")
            .iter()
            .find(|input| input["name"] == json!(name))
            .unwrap_or_else(|| panic!("render input {name}: {}", render_job.2));
        assert_eq!(input["document_id"], json!(id));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// DF-U2.3 — the standalone deck is emitted as `.pptx` and `.pdf` documents beside the film, the
/// output names the film, captions, marks and deck documents, and the action is advertised.
// @verify=DF-U2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_deck_is_emitted_and_capabilities_advertise() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The action is registered as a detached, spending, tenant-scoped internal action.
    let spec = conveyor_actions::registry()
        .get(ACTION)
        .expect("produce.demo_film is registered");
    assert_eq!(spec.kind, conveyor_actions::ActionKind::Internal);
    assert_eq!(spec.effect.as_str(), "spend");
    assert_eq!(spec.timeout_ms, 6_000_000);
    assert!(
        matches!(spec.handler, conveyor_actions::HandlerRef::Detached(_)),
        "the composer must hold the pool, not an invocation transaction"
    );

    let png_id = create_document(&running, "screenshot", "image/png", &png_bytes()).await;

    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [{
                    "kind": "slide",
                    "source": "0",
                    "seconds": 2.0,
                    "captions": "Opening",
                    "marks": [{"key": "open", "at_seconds": 0.0}],
                }],
                "deck": {
                    "title": "Demo deck",
                    "theme": "conveyor",
                    "animation": {
                        "animations": {
                            "slide_3": [{
                                "shape": "body",
                                "type": "fade",
                                "trigger": "on_click",
                                "duration_ms": 400,
                                "order": 1,
                            }],
                        },
                        "transitions": {
                            "slide_1": {"type": "fade", "duration_ms": 500},
                        },
                    },
                    "slides": [
                        {"layout": "title", "title": "Opening"},
                        {
                            "layout": "image",
                            "title": "Screen",
                            "image_document": png_id,
                            "caption": "Main screen",
                            "notes": "Point at the chart\nSay the metric",
                        },
                        {"layout": "bullets", "title": "Agenda", "bullets": ["one", "two"]},
                    ],
                },
                "output": {"width": 1920, "height": 1080, "fps": 30},
            }),
        ),
    )
    .await
    .expect("the deck composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert!(
        output["film_document_id"].as_str().is_some(),
        "the output names the film: {}",
        outcome.body
    );
    assert!(
        output["captions_srt_document_id"].as_str().is_some()
            && output["captions_vtt_document_id"].as_str().is_some(),
        "the output names both caption sidecars: {}",
        outcome.body
    );
    assert!(
        output["marks_document_id"].as_str().is_some(),
        "the output names the marks document: {}",
        outcome.body
    );
    let pptx_id = output["deck_pptx_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the deck pptx document id");
    let pdf_id = output["deck_pdf_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the deck pdf document id");

    // The deck documents are active, carry the declared MIME types and real package bytes.
    let (_, pptx_status, pptx_meta) = document_row(&pg, seeded.tenant_id, pptx_id).await;
    assert_eq!(pptx_status, "active");
    assert_eq!(pptx_meta["content_type"], json!(PPTX));
    let (_, pdf_status, pdf_meta) = document_row(&pg, seeded.tenant_id, pdf_id).await;
    assert_eq!(pdf_status, "active");
    assert_eq!(pdf_meta["content_type"], json!("application/pdf"));
    let pptx = document_bytes(&pg, seeded.tenant, pptx_id).await;
    assert!(pptx.starts_with(b"PK\x03\x04"), "a pptx is a ZIP package");
    let pdf = document_bytes(&pg, seeded.tenant, pdf_id).await;
    assert!(pdf.starts_with(b"%PDF-"), "a pdf starts with %PDF-");

    // The registry exposes the action; `media.capabilities` reads the registry catalogue.
    assert!(
        conveyor_actions::registry().names().contains(&ACTION),
        "the registry names produce.demo_film"
    );
    let capabilities = conveyor_actions::media::capabilities();
    let advertised: Vec<&str> = capabilities
        .kinds
        .iter()
        .map(|view| view.kind.as_str())
        .collect();
    assert!(
        advertised.contains(&ACTION),
        "media.capabilities must advertise produce.demo_film; `capabilities()` in \
         crates/actions/src/media.rs filters to `media.*` and needs produce.demo_film added \
         (owned by the media.rs slice): {advertised:?}"
    );
}

/// DF-U6.2 — a chapter trimming from the pre-wait mark to the post-wait mark removes the idle
/// span from the rendered plan, shortens the chapter, and shifts later marks and captions on the
/// final timeline by the removed duration.
// @verify=DF-U6.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn trim_between_marks_removes_the_idle_span() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;

    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [
                    {
                        "kind": "clip",
                        "source": clip_id.clone(),
                        "seconds": 10.0,
                        "captions": "Before the login wait",
                        "marks": [
                            {"key": "login_wait_start", "at_seconds": 2.0},
                            {"key": "login_wait_mid", "at_seconds": 4.5},
                            {"key": "login_wait_end", "at_seconds": 7.0},
                            {"key": "after_wait", "at_seconds": 8.5},
                        ],
                        "trim": {
                            "from_mark": "login_wait_start",
                            "to_mark": "login_wait_end",
                        },
                    },
                    {
                        "kind": "clip",
                        "source": clip_id,
                        "seconds": 2.0,
                        "captions": "After the login wait",
                        "marks": [{"key": "next_chapter_mark", "at_seconds": 1.0}],
                    },
                ],
                "output": {"width": 1280, "height": 720, "fps": 30},
            }),
        ),
    )
    .await
    .expect("the trimmed composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    // Chapter 0 was declared 10 s with a 5 s idle span removed: 5 s, then + 2 s chapter 1.
    assert_close(
        output["duration_s"].as_f64().expect("duration_s"),
        7.0,
        "the trimmed chapter sum",
    );
    let chapters = output["chapters"].as_array().expect("chapters");
    assert_eq!(chapters.len(), 2);
    assert_close(
        chapters[0]["start_s"].as_f64().unwrap(),
        0.0,
        "chapter 0 start",
    );
    assert_close(
        chapters[0]["duration_s"].as_f64().unwrap(),
        5.0,
        "chapter 0 trimmed duration",
    );
    assert_close(
        chapters[1]["start_s"].as_f64().unwrap(),
        5.0,
        "chapter 1 start",
    );
    assert_close(
        chapters[1]["duration_s"].as_f64().unwrap(),
        2.0,
        "chapter 1 duration",
    );

    // The marks inside the removed span are dropped and the marks after it shift earlier by the
    // removed 5 s: wait_start stays at 2.0, wait_end lands at 2.0, after_wait at 3.5, and chapter
    // 1's mark at 5.0 + 1.0 = 6.0.
    let marks = output["marks"].as_array().expect("output marks");
    let expected_marks = [
        (0_u64, "login_wait_start", 2.0_f64),
        (0, "login_wait_end", 2.0),
        (0, "after_wait", 3.5),
        (1, "next_chapter_mark", 6.0),
    ];
    assert_eq!(marks.len(), expected_marks.len(), "{marks:?}");
    for (index, (chapter, key, at)) in expected_marks.iter().enumerate() {
        assert_eq!(marks[index]["chapter"], json!(chapter));
        assert_eq!(marks[index]["key"], json!(*key));
        assert_close(marks[index]["at_seconds"].as_f64().unwrap(), *at, key);
    }
    let marks_document_id = output["marks_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the marks document id");
    let stored_marks: Value =
        serde_json::from_slice(&document_bytes(&pg, seeded.tenant, marks_document_id).await)
            .expect("the stored marks JSON");
    assert_eq!(stored_marks, output["marks"]);

    // The plan splits chapter 0's clip around the removed span: [0, 2s] then [7s, 10s], with the
    // segment covering the shortened 5 s; chapter 1 starts at 5 s (450 000 ticks).
    let plan = plan_document(&pg, &seeded).await;
    let segments = plan["segments"].as_array().expect("segments");
    assert_eq!(segments.len(), 2, "{plan}");
    assert_eq!(segments[0]["start_ticks"], json!(0_u64));
    assert_eq!(segments[0]["end_ticks"], json!(450_000_u64));
    assert_eq!(segments[1]["start_ticks"], json!(450_000_u64));
    assert_eq!(segments[1]["end_ticks"], json!(630_000_u64));
    let clips = segments[0]["edl"]["tracks"][0]["clips"]
        .as_array()
        .expect("the trimmed chapter's video clips");
    assert_eq!(
        clips.len(),
        2,
        "the idle span splits the clip in two: {clips:?}"
    );
    assert_eq!(clips[0]["source"], json!("inputs/chapter-0001.mp4"));
    assert_eq!(clips[0]["source_in_ticks"], json!(0_u64));
    assert_eq!(clips[0]["source_out_ticks"], json!(180_000_u64));
    assert_eq!(clips[0]["start_ticks"], json!(0_u64));
    assert_eq!(clips[1]["source"], json!("inputs/chapter-0001.mp4"));
    assert_eq!(clips[1]["source_in_ticks"], json!(630_000_u64));
    assert_eq!(clips[1]["source_out_ticks"], json!(900_000_u64));
    assert_eq!(clips[1]["start_ticks"], json!(180_000_u64));
    let chapter1_clips = segments[1]["edl"]["tracks"][0]["clips"]
        .as_array()
        .expect("chapter 1's video clips");
    assert_eq!(chapter1_clips.len(), 1);
    assert_eq!(
        chapter1_clips[0]["source"],
        json!("inputs/chapter-0002.mp4")
    );
    assert_eq!(chapter1_clips[0]["source_out_ticks"], json!(180_000_u64));

    // Caption cues shift with the chapter bounds: the second cue now begins at 5 s, not 10 s.
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let caption_job = jobs
        .iter()
        .find(|job| job.0.as_str() == CAPTIONS_KIND)
        .expect("the caption export job");
    let cues = caption_job.2["params"]["cues"]
        .as_array()
        .expect("caption cues");
    assert_eq!(cues.len(), 2, "{cues:?}");
    assert_eq!(cues[0]["start_ticks"], json!(0_u64));
    assert_eq!(cues[0]["end_ticks"], json!(450_000_u64));
    assert_eq!(cues[0]["text"], json!("Before the login wait"));
    assert_eq!(cues[1]["start_ticks"], json!(450_000_u64));
    assert_eq!(cues[1]["end_ticks"], json!(630_000_u64));
    assert_eq!(cues[1]["text"], json!("After the login wait"));
}

/// Field-scoped refusals with no side effects: empty chapters, an unknown kind, a missing source,
/// invalid seconds, both/neither narration fields, and an unknown output field.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refusals_are_field_scoped_with_no_side_effects() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let some_uuid = Uuid::now_v7();

    let cases: Vec<(Value, &str, &str)> = vec![
        (json!({"chapters": []}), "chapters", "empty"),
        (json!({}), "chapters", "empty"),
        (
            json!({
                "chapters": [{"kind": "clip", "source": some_uuid}],
                "timeline_document": some_uuid,
            }),
            "timeline_document",
            "one_of",
        ),
        (
            json!({"chapters": [{"kind": "video", "source": "x"}]}),
            "chapters.0.kind",
            "invalid_value",
        ),
        (
            json!({"chapters": [{"kind": "clip", "source": "  "}]}),
            "chapters.0.source",
            "missing",
        ),
        (
            json!({"chapters": [{"kind": "clip", "source": some_uuid, "seconds": 0.0}]}),
            "chapters.0.seconds",
            "invalid_value",
        ),
        (
            json!({"chapters": [{
                "kind": "clip",
                "source": some_uuid,
                "narration": {"text": "a", "audio_document": some_uuid},
            }]}),
            "chapters.0.narration.audio_document",
            "one_of",
        ),
        (
            json!({"chapters": [{
                "kind": "clip",
                "source": some_uuid,
                "narration": {},
            }]}),
            "chapters.0.narration.text",
            "one_of",
        ),
        (
            json!({
                "chapters": [{"kind": "clip", "source": some_uuid}],
                "output": {"bogus": 1},
            }),
            "output.bogus",
            "unknown_field",
        ),
    ];
    for (input, field, code) in cases {
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(&seeded, input.clone()),
        )
        .await
        .expect_err("the input is refused");
        assert_eq!(error.status, 422, "{input}: {error:?}");
        let first = error
            .errors
            .first()
            .unwrap_or_else(|| panic!("the refusal is field-scoped: {input}: {error:?}"));
        assert_eq!(
            (first.field.as_str(), first.code.as_str()),
            (field, code),
            "{input}: {error:?}"
        );
    }
    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the jobs");
    assert_eq!(jobs, 0, "a refused input enqueues no job");
    let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the documents");
    assert_eq!(documents, 0, "a refused input stores no document");
}

/// `produce.demo_film` consumes a stored `film.timeline/1` document: a slide (authored seconds),
/// a clip (`clip_document` + resolved range) and a still (`image` + seconds) map to the film's
/// chapters and compose; a clip without `clip_document` is refused naming its chapter key.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn timeline_document_chapters_compose() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;
    let png_id = create_document(&running, "still image", "image/png", &png_bytes()).await;
    let timeline = json!({
        "schema": "film.timeline/1",
        "storyboard_document": Uuid::now_v7().to_string(),
        "chapters": [
            {
                "kind": "slide",
                "key": "S01",
                "slide": "0",
                "seconds": 2.0,
                "narration_key": "S01",
            },
            {
                "kind": "clip",
                "key": "B1",
                "source": "part-a",
                "start": 0.0,
                "end": 3.0,
                "start_seconds": 1.0,
                "end_seconds": 4.0,
                "seconds": 3.0,
                "clip_document": clip_id,
            },
            {
                "kind": "still",
                "key": "B6",
                "image": png_id,
                "seconds": 1.5,
                "narration_key": "B6",
            },
        ],
    });
    let timeline_id = create_document(
        &running,
        "film timeline",
        "application/json",
        timeline.to_string().as_bytes(),
    )
    .await;

    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "timeline_document": timeline_id,
                "deck": {
                    "title": "Timeline deck",
                    "slides": [{"layout": "title", "title": "Opening"}],
                },
                "output": {"width": 1280, "height": 720, "fps": 24},
            }),
        ),
    )
    .await
    .expect("the composer consumes the timeline document");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_close(
        output["duration_s"].as_f64().expect("duration_s"),
        6.5,
        "the timeline chapter sum (2 + 3 + 1.5)",
    );
    let chapters = output["chapters"].as_array().expect("chapters");
    assert_eq!(chapters.len(), 3);
    assert_eq!(chapters[0]["kind"], json!("slide"));
    assert_eq!(chapters[0]["source"], json!("0"));
    assert_close(chapters[0]["duration_s"].as_f64().unwrap(), 2.0, "slide");
    assert_eq!(chapters[1]["kind"], json!("clip"));
    assert_eq!(chapters[1]["source"], json!(clip_id));
    assert_close(chapters[1]["duration_s"].as_f64().unwrap(), 3.0, "clip");
    assert_eq!(chapters[2]["kind"], json!("still"));
    assert_eq!(chapters[2]["source"], json!(png_id));
    assert_close(chapters[2]["duration_s"].as_f64().unwrap(), 1.5, "still");

    // The clip chapter's source window is the timeline's [start_seconds, end_seconds) range and
    // its segment duration matches the range length.
    let plan = plan_document(&pg, &seeded).await;
    let segments = plan["segments"].as_array().expect("segments");
    assert_eq!(segments.len(), 3, "{plan}");
    assert_eq!(segments[1]["start_ticks"], json!(180_000_u64));
    assert_eq!(segments[1]["end_ticks"], json!(450_000_u64));
    let clip = &segments[1]["edl"]["tracks"][0]["clips"][0];
    assert_eq!(
        clip["source_in_ticks"],
        json!(90_000_u64),
        "trim start 1.0s"
    );
    assert_eq!(
        clip["source_out_ticks"],
        json!(360_000_u64),
        "trim end 4.0s"
    );

    // A timeline clip chapter without `clip_document` is refused naming the chapter key.
    let bad_timeline = json!({
        "chapters": [{
            "kind": "clip",
            "key": "B1",
            "source": "part-a",
            "start_seconds": 0.0,
            "end_seconds": 2.0,
            "seconds": 2.0,
        }],
    });
    let bad_id = create_document(
        &running,
        "timeline without clip document",
        "application/json",
        bad_timeline.to_string().as_bytes(),
    )
    .await;
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(&seeded, json!({"timeline_document": bad_id})),
    )
    .await
    .expect_err("a clip timeline chapter without clip_document is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let first = error.errors.first().expect("a field-scoped refusal");
    assert_eq!(
        first.field.as_str(),
        "timeline_document.chapters[0].clip_document"
    );
    assert!(first.detail.contains("B1"), "{first:?}");
}

/// DI-2.2 — `produce.demo_film` consumes a stored timeline document produced from a voice-over
/// pack and maps each chapter's resolved narration document, marks and captions onto the matching
/// film chapter; the narration audio, caption cues and aligned marks arrive on the right chapters.
// @verify=DI-2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn timeline_narration_marks_and_captions_arrive_on_chapters() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;
    let png_id = create_document(&running, "still image", "image/png", &png_bytes()).await;
    let wav_s01 = create_document(&running, "narration S01", "audio/wav", &wav_seconds(1.5)).await;
    let wav_b1 = create_document(&running, "narration B1", "audio/wav", &wav_seconds(2.0)).await;
    let wav_b6 = create_document(&running, "narration B6", "audio/wav", &wav_seconds(1.0)).await;

    let storyboard = json!({
        "schema": "film.storyboard/1",
        "brief": "timeline narration film",
        "target_duration_ms": 6500,
        "total_duration_ms": 6500,
        "scenes": [
            {"id": "S01", "index": 0, "seconds": 2.0, "kind": "slide", "visual": "v", "on_screen_text": "", "narration": "one"},
            {"id": "B1", "index": 1, "seconds": 3.0, "kind": "clip", "visual": "v", "on_screen_text": "", "narration": "two"},
            {"id": "B6", "index": 2, "seconds": 1.5, "kind": "still", "visual": "v", "on_screen_text": "", "narration": "three"}
        ]
    });
    let storyboard_id = create_document(
        &running,
        "Film storyboard",
        "application/json",
        storyboard.to_string().as_bytes(),
    )
    .await;
    let timing = json!({
        "schema": "conveyor.vo_timing/1",
        "film": "timeline narration film",
        "scenes": [
            {"key": "S01", "seconds": 2.0, "duration_seconds": 1.5, "text": "one", "words": 1, "words_per_second": 0.67, "wav_document_id": wav_s01},
            {"key": "B1", "seconds": 3.0, "duration_seconds": 2.0, "text": "two", "words": 1, "words_per_second": 0.5, "wav_document_id": wav_b1},
            {"key": "B6", "seconds": 1.5, "duration_seconds": 1.0, "text": "three", "words": 1, "words_per_second": 1.0, "wav_document_id": wav_b6}
        ],
        "totals": {
            "scene_count": 3,
            "seconds": 6.5,
            "duration_seconds": 4.5,
            "words": 3,
            "words_per_second": 0.67,
            "max_scene_words_per_second": 1.0
        }
    });
    let timing_id = create_document(
        &running,
        "Voice-over timing",
        "application/json",
        timing.to_string().as_bytes(),
    )
    .await;
    let marks = json!({
        "marks": [
            {"key": "B1", "at_seconds": 0.0},
            {"key": "B2", "at_seconds": 3.0}
        ],
        "end_seconds": 3.0
    });
    let marks_id = create_document(
        &running,
        "part-a marks",
        "application/json",
        marks.to_string().as_bytes(),
    )
    .await;

    // First produce the stored timeline through the real `produce.film_timeline` action with the
    // voice-over timing manifest and per-chapter marks and captions.
    let (status, timeline_body) = running
        .invoke(
            "produce.film_timeline",
            "dev:alice",
            json!({
                "storyboard_document": storyboard_id,
                "voice_over_document": timing_id,
                "slides": ["0"],
                "takes": [{"name": "part-a", "marks_document": marks_id, "document": clip_id}],
                "stills": [{"key": "B6", "document": png_id}],
                "chapters": [
                    {
                        "key": "S01",
                        "kind": "slide",
                        "slide": "0",
                        "narration_key": "S01",
                        "seconds": 2.0,
                        "marks": [{"key": "intro", "at_seconds": 1.0}],
                        "captions": "Opening caption"
                    },
                    {
                        "key": "B1",
                        "kind": "clip",
                        "source": "part-a",
                        "start": "mark:B1",
                        "end": "mark:B2",
                        "narration_key": "B1",
                        "marks": [{"key": "screen", "at_seconds": 0.5}],
                        "captions": "Clip caption"
                    },
                    {
                        "key": "B6",
                        "kind": "still",
                        "image": "B6",
                        "narration_key": "B6",
                        "seconds": 1.5,
                        "marks": [{"key": "end", "at_seconds": 0.2}],
                        "captions": "Closing caption"
                    }
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.film_timeline: {timeline_body}");
    let timeline_id = timeline_body["output"]["document_id"]
        .as_str()
        .expect("the stored timeline document id")
        .to_owned();
    let stored_timeline: Value = serde_json::from_slice(
        &document_bytes(
            &pg,
            seeded.tenant,
            Uuid::parse_str(&timeline_id).expect("timeline uuid"),
        )
        .await,
    )
    .expect("the timeline document is JSON");
    let stored_chapters = stored_timeline["chapters"].as_array().expect("chapters");
    assert_eq!(stored_chapters[0]["narration_document"], json!(wav_s01));
    assert_eq!(stored_chapters[1]["narration_document"], json!(wav_b1));
    assert_eq!(stored_chapters[2]["narration_document"], json!(wav_b6));
    assert_eq!(stored_chapters[0]["marks"][0]["key"], "intro");
    assert_eq!(stored_chapters[1]["marks"][0]["key"], "screen");
    assert_eq!(stored_chapters[2]["marks"][0]["key"], "end");
    assert_eq!(stored_chapters[0]["captions"], "Opening caption");
    assert_eq!(stored_chapters[1]["captions"], "Clip caption");
    assert_eq!(stored_chapters[2]["captions"], "Closing caption");

    // Consume the stored timeline with `produce.demo_film`.
    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "timeline_document": timeline_id,
                "deck": {
                    "title": "Timeline deck",
                    "slides": [{"layout": "title", "title": "Opening"}],
                },
                "output": {"width": 1280, "height": 720, "fps": 24},
            }),
        ),
    )
    .await
    .expect("the composer consumes the timeline document");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    let chapters = output["chapters"].as_array().expect("chapters");
    assert_eq!(chapters.len(), 3);
    assert_eq!(chapters[0]["narration_document"], json!(wav_s01));
    assert_eq!(chapters[1]["narration_document"], json!(wav_b1));
    assert_eq!(chapters[2]["narration_document"], json!(wav_b6));
    assert_close(chapters[0]["duration_s"].as_f64().unwrap(), 2.0, "slide");
    assert_close(chapters[1]["duration_s"].as_f64().unwrap(), 3.0, "clip");
    assert_close(chapters[2]["duration_s"].as_f64().unwrap(), 1.5, "still");

    // Marks align to the final timeline: chapter 0 starts at 0s, chapter 1 at 2s and chapter 2
    // at 5s.
    let expected_marks = [
        (0_u64, "intro", 1.0_f64),
        (1, "screen", 2.5),
        (2, "end", 5.2),
    ];
    let marks = output["marks"].as_array().expect("output marks");
    assert_eq!(marks.len(), 3, "{marks:?}");
    for (index, (chapter, key, at)) in expected_marks.iter().enumerate() {
        assert_eq!(marks[index]["chapter"], json!(chapter));
        assert_eq!(marks[index]["key"], json!(*key));
        assert_close(marks[index]["at_seconds"].as_f64().unwrap(), *at, key);
    }
    let marks_document_id = output["marks_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the marks document id");
    let stored_marks: Value =
        serde_json::from_slice(&document_bytes(&pg, seeded.tenant, marks_document_id).await)
            .expect("the stored marks JSON");
    assert_eq!(stored_marks, output["marks"]);

    // Each chapter's narration document reaches the segment's audio track and the render inputs.
    let plan = plan_document(&pg, &seeded).await;
    let segments = plan["segments"].as_array().expect("segments");
    assert_eq!(segments.len(), 3, "{plan}");
    for (index, expected_source) in [
        "inputs/narration-0001.wav",
        "inputs/narration-0002.wav",
        "inputs/narration-0003.wav",
    ]
    .iter()
    .enumerate()
    {
        let tracks = segments[index]["edl"]["tracks"].as_array().expect("tracks");
        assert_eq!(tracks.len(), 2, "picture + narration: {tracks:?}");
        assert_eq!(tracks[1]["kind"], json!("audio"));
        assert_eq!(tracks[1]["clips"][0]["source"], json!(expected_source));
    }
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let render_job = jobs
        .iter()
        .find(|job| job.0.as_str() == RENDER_KIND)
        .expect("the timeline render job");
    let render_inputs = render_job.2["inputs"].as_array().expect("render inputs");
    for (name, expected_document) in [
        ("narration-0001.wav", &wav_s01),
        ("narration-0002.wav", &wav_b1),
        ("narration-0003.wav", &wav_b6),
    ] {
        let input = render_inputs
            .iter()
            .find(|input| input["name"] == json!(name))
            .unwrap_or_else(|| panic!("no {name} input in {render_job:?}"));
        assert_eq!(
            input["document_id"],
            json!(expected_document.as_str()),
            "the {name} input is the resolved narration WAV"
        );
    }

    // The caption cues arrive on the right chapters with their stretched chapter windows.
    let caption_job = jobs
        .iter()
        .find(|job| job.0.as_str() == CAPTIONS_KIND)
        .expect("the caption export job");
    let cues = caption_job.2["params"]["cues"]
        .as_array()
        .expect("caption cues");
    assert_eq!(cues.len(), 3, "{cues:?}");
    let expected_cues = [
        (0_u64, 180_000_u64, "Opening caption"),
        (180_000, 450_000, "Clip caption"),
        (450_000, 585_000, "Closing caption"),
    ];
    for (index, (start, end, text)) in expected_cues.iter().enumerate() {
        assert_eq!(cues[index]["start_ticks"], json!(start));
        assert_eq!(cues[index]["end_ticks"], json!(end));
        assert_eq!(cues[index]["text"], json!(text));
    }
}

/// DI-5.4 — `produce.demo_film` supports soft and burn-in caption modes and a loudness target:
/// soft captions mux as a `mov_text` subtitle stream, burn-in captions ride in the segment EDL so
/// the timeline render burns them into the picture, and the render/mux settings carry the loudness
/// target the timeline audio master normalises to.
// @verify=DI-5.4
// @verify=DF-CUE.1 — the burn-in caption cue carries the plan Cue's serialised empty words list so the segment key matches.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn caption_mode_and_loudness_contract() {
    let _serial = SERIAL.lock().await;

    // The action schema and capabilities advertise the caption-mode and loudness contract.
    let schema = conveyor_actions::registry()
        .get(ACTION)
        .expect("produce.demo_film is registered")
        .input_schema();
    let schema_text = schema.to_string();
    for member in ["caption_mode", "loudness_lufs", "true_peak_db", "burn_in"] {
        assert!(
            schema_text.contains(member),
            "produce.demo_film's input schema must name {member}: {schema_text}"
        );
    }
    let capabilities = conveyor_actions::media::capabilities();
    let view = capabilities
        .kinds
        .iter()
        .find(|view| view.kind == ACTION)
        .expect("media.capabilities advertises produce.demo_film");
    for field in ["caption_mode", "loudness_lufs", "true_peak_db"] {
        assert!(
            view.inputs.iter().any(|input| input.as_str() == field),
            "media.capabilities must advertise {field} on produce.demo_film: {:?}",
            view.inputs
        );
    }

    // ── soft mode: captions mux as a mov_text subtitle stream ───────────────────────────────
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;
    let audio_id = create_document(&running, "narration", "audio/wav", &wav_seconds(1.0)).await;
    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [{
                    "kind": "clip",
                    "source": clip_id,
                    "seconds": 1.0,
                    "narration": {"audio_document": audio_id},
                    "captions": "Soft caption",
                }],
                "output": {
                    "width": 1280,
                    "height": 720,
                    "fps": 30,
                    "subtitle_language": "nld",
                    "caption_mode": "soft",
                    "loudness_lufs": -16.0,
                    "true_peak_db": -2.0,
                },
            }),
        ),
    )
    .await
    .expect("the soft-caption composer succeeds");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert!(output["captions_srt_document_id"].as_str().is_some());
    assert!(output["captions_vtt_document_id"].as_str().is_some());
    let film_id = output["film_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the film document id");
    let (_, film_status, film_meta) = document_row(&pg, seeded.tenant_id, film_id).await;
    assert_eq!(film_status, "active");
    assert_eq!(
        film_meta["step"],
        json!("mux"),
        "soft captions deliver the muxed film: {film_meta}"
    );

    let plan = plan_document(&pg, &seeded).await;
    assert_eq!(plan["settings"]["master_lufs"], json!(-16.0), "{plan}");
    assert_eq!(plan["settings"]["true_peak_db"], json!(-2.0), "{plan}");
    let segments = plan["segments"].as_array().expect("segments");
    assert_eq!(segments.len(), 1, "{plan}");
    assert_eq!(
        segments[0]["edl"]["captions"],
        json!([]),
        "soft captions stay out of the rendered picture: {plan}"
    );

    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let render_job = jobs
        .iter()
        .find(|job| job.0.as_str() == RENDER_KIND)
        .expect("the timeline render job");
    assert_eq!(
        render_job.2["params"]["settings"]["master_lufs"],
        json!(-16.0),
        "the render request carries the loudness target: {}",
        render_job.2
    );
    assert_eq!(
        render_job.2["params"]["settings"]["true_peak_db"],
        json!(-2.0),
        "the render request carries the true-peak ceiling: {}",
        render_job.2
    );
    let mux_job = jobs
        .iter()
        .find(|job| job.0.as_str() == MUX_KIND)
        .expect("the soft-caption mux job");
    assert_eq!(
        mux_job.2["params"]["subtitle_url"],
        json!("inputs/subtitles.srt"),
        "soft captions mux as a mov_text subtitle stream: {}",
        mux_job.2
    );
    assert_eq!(
        mux_job.2["params"]["subtitle_language"],
        json!("nld"),
        "{}",
        mux_job.2
    );
    assert_eq!(
        mux_job.2["params"]["loudness_lufs"],
        json!(-16.0),
        "the mux leg carries the loudness contract: {}",
        mux_job.2
    );
    assert_eq!(
        mux_job.2["params"]["true_peak_db"],
        json!(-2.0),
        "{}",
        mux_job.2
    );

    // The loudness and true-peak bounds match the ffmpeg loudnorm/alimiter ranges the executors
    // emit: values outside them are refused at the action, never enqueued to fail in ffmpeg.
    for (overrides, field) in [
        (json!({"loudness_lufs": -3.0}), "output.loudness_lufs"),
        (json!({"true_peak_db": -10.0}), "output.true_peak_db"),
    ] {
        let mut output = json!({"width": 1280, "height": 720, "fps": 30});
        for (key, value) in overrides.as_object().expect("output overrides") {
            output[key] = value.clone();
        }
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(
                &seeded,
                json!({
                    "chapters": [{
                        "kind": "clip",
                        "source": clip_id,
                        "seconds": 1.0,
                        "narration": {"audio_document": audio_id},
                        "captions": "Soft caption",
                    }],
                    "output": output,
                }),
            ),
        )
        .await
        .expect_err("an executor-unsupported loudness range is refused at the action");
        assert_eq!(error.status, 422, "{overrides}: {error:?}");
        assert_eq!(error.errors[0].field, field, "{overrides}: {error:?}");
        assert_eq!(
            error.errors[0].code, "out_of_range",
            "{overrides}: {error:?}"
        );
    }

    // ── burn-in mode: captions ride on the segment EDL and render into the picture ──────────
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;
    let audio_id = create_document(&running, "narration", "audio/wav", &wav_seconds(1.0)).await;
    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [{
                    "kind": "clip",
                    "source": clip_id,
                    "seconds": 1.0,
                    "narration": {"audio_document": audio_id},
                    "captions": "Burned caption",
                }],
                "output": {
                    "width": 1280,
                    "height": 720,
                    "fps": 30,
                    "caption_mode": "burn_in",
                    "loudness_lufs": -15.0,
                    "true_peak_db": -1.5,
                },
            }),
        ),
    )
    .await
    .expect("the burn-in composer succeeds");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert!(output["captions_srt_document_id"].as_str().is_some());
    assert!(output["captions_vtt_document_id"].as_str().is_some());
    let film_id = output["film_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the film document id");
    let (_, film_status, film_meta) = document_row(&pg, seeded.tenant_id, film_id).await;
    assert_eq!(film_status, "active");
    assert_eq!(
        film_meta["step"],
        json!("render"),
        "burn-in captions are rendered into the film, not muxed: {film_meta}"
    );

    let plan = plan_document(&pg, &seeded).await;
    assert_eq!(plan["settings"]["master_lufs"], json!(-15.0), "{plan}");
    assert_eq!(plan["settings"]["true_peak_db"], json!(-1.5), "{plan}");
    let segments = plan["segments"].as_array().expect("segments");
    assert_eq!(segments.len(), 1, "{plan}");
    let burned = segments[0]["edl"]["captions"]
        .as_array()
        .expect("the segment's burn-in cues");
    assert_eq!(burned.len(), 1, "{plan}");
    assert_eq!(burned[0]["text"], json!("Burned caption"));
    assert_eq!(burned[0]["start_ticks"], json!(0_u64));
    assert_eq!(burned[0]["end_ticks"], json!(90_000_u64));
    assert_eq!(
        burned[0]["words"],
        json!([]),
        "the cue carries the plan Cue's serialised empty words so the segment key matches: {plan}"
    );

    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    assert!(
        !kinds_contains(&jobs, MUX_KIND),
        "burn-in captions are rendered into the video, not muxed as mov_text: {jobs:?}"
    );
    let render_job = jobs
        .iter()
        .find(|job| job.0.as_str() == RENDER_KIND)
        .expect("the timeline render job");
    assert_eq!(
        render_job.2["params"]["settings"]["master_lufs"],
        json!(-15.0),
        "{}",
        render_job.2
    );
    assert_eq!(
        render_job.2["params"]["settings"]["true_peak_db"],
        json!(-1.5),
        "{}",
        render_job.2
    );
}

/// The deck theme accepts an inline profile or a stored design-theme document: the profile is
/// validated, passed to `media.generate_deck`, and its four colour slots map to the animated
/// slide brand. Unknown names and malformed themes are refused by field.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn deck_theme_accepts_documents_and_inline_profiles() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let theme_profile = json!({
        "name": "Brand",
        "palette": {
            "background": "#101418",
            "surface": "#1A2026",
            "border": "#2D3640",
            "text": "#F2F6FB",
            "muted": "#8FA3B8",
            "accent": "#01689B",
            "accent_strong": "#004F78",
            "accent_soft": "#E5F0F6"
        },
        "font_family": "IBM Plex Sans",
        "radius": 8
    });

    // An inline theme profile: accepted, its palette mapped to motion.brand, deck emitted.
    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [{"kind": "slide", "source": "0", "seconds": 2.0}],
                "deck": {
                    "title": "Inline theme deck",
                    "theme": theme_profile,
                    "slides": [{"layout": "title", "title": "Opening"}],
                },
                "output": {"width": 1280, "height": 720, "fps": 24},
            }),
        ),
    )
    .await
    .expect("the inline theme composes");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert!(
        outcome.body["output"]["deck_pptx_document_id"]
            .as_str()
            .is_some(),
        "the deck is emitted with the inline theme: {}",
        outcome.body
    );
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let slide_job = jobs
        .iter()
        .find(|job| job.0.as_str() == PRODUCE_VIDEO_KIND)
        .expect("the animated slide's video job");
    let payload = slide_job.2.to_string();
    for needle in [
        "#101418",
        "#01689B",
        "#1A2026",
        "#2D3640",
        "#E5F0F6",
        "IBM Plex Sans",
        "border-radius:8px",
    ] {
        assert!(
            payload.contains(needle),
            "the full theme profile reaches the animated page ({needle}): {payload}"
        );
    }

    // A stored design-theme document: accepted through validation and media.generate_deck.
    let theme_id = create_document(
        &running,
        "design theme",
        "application/json",
        theme_profile.to_string().as_bytes(),
    )
    .await;
    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [{"kind": "slide", "source": "0", "seconds": 2.0}],
                "deck": {
                    "title": "Stored theme deck",
                    "theme": {"document_id": theme_id},
                    "slides": [{"layout": "title", "title": "Opening"}],
                },
                "output": {"width": 1280, "height": 720, "fps": 24},
            }),
        ),
    )
    .await
    .expect("the stored theme document composes");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert!(
        outcome.body["output"]["deck_pptx_document_id"]
            .as_str()
            .is_some(),
        "the deck is emitted with the stored theme: {}",
        outcome.body
    );

    // An unknown name, a malformed inline profile, and a non-theme stored document are refused.
    let bad_document = create_document(
        &running,
        "not a theme",
        "application/json",
        br#"{"nonsense": true}"#,
    )
    .await;
    let cases = vec![
        (json!("neon"), "unsupported"),
        (
            json!({"palette": {"background": "#101418"}}),
            "invalid_theme",
        ),
        (json!({"document_id": bad_document}), "not_a_theme"),
    ];
    for (theme, code) in cases {
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(
                &seeded,
                json!({
                    "chapters": [{"kind": "slide", "source": "0", "seconds": 2.0}],
                    "deck": {
                        "title": "Bad theme deck",
                        "theme": theme,
                        "slides": [{"layout": "title", "title": "Opening"}],
                    },
                }),
            ),
        )
        .await
        .expect_err("the theme is refused");
        assert_eq!(error.status, 422, "{theme}: {error:?}");
        assert_eq!(
            error.errors[0].field.as_str(),
            "deck.theme",
            "{theme}: {error:?}"
        );
        assert_eq!(error.errors[0].code.as_str(), code, "{theme}: {error:?}");
    }
}

/// Chapter animation and transition metadata reach the animated slide page, and the standalone
/// deck carries the same metadata re-keyed onto the chapter's slide. A conflict between
/// deck-level and chapter animation for the same slide is refused by field before any job.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn chapter_animation_and_transition_reach_the_motion_page_and_standalone_deck() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [
                    {"kind": "slide", "source": "0", "seconds": 2.0},
                    {
                        "kind": "slide",
                        "source": "1",
                        "seconds": 2.0,
                        "transition": "fade",
                        "animation": {
                            "animations": {
                                "slide_1": [{
                                    "shape": "body",
                                    "type": "wipe",
                                    "trigger": "on_click",
                                    "duration_ms": 350,
                                    "delay_ms": 40,
                                    "order": 1,
                                    "direction": "right"
                                }]
                            }
                        }
                    }
                ],
                "deck": {
                    "title": "Animated deck",
                    "slides": [
                        {"layout": "title", "title": "Opening"},
                        {"layout": "bullets", "title": "Agenda", "bullets": ["one", "two"]}
                    ]
                },
                "output": {"width": 1280, "height": 720, "fps": 24}
            }),
        ),
    )
    .await
    .expect("the animated film composes");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let pages: Vec<String> = jobs
        .iter()
        .filter(|job| job.0.as_str() == PRODUCE_VIDEO_KIND)
        .filter_map(|job| job.2["params"]["html"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(pages.len(), 2, "{jobs:?}");
    let second = &pages[1];
    assert!(
        second.contains("data-role=\"bullet\" data-mark=\"40\""),
        "{second}"
    );
    assert!(second.contains("data-dur=\"350\""), "{second}");
    assert!(second.contains("data-effect=\"wipe\""), "{second}");
    assert!(second.contains("data-direction=\"right\""), "{second}");
    assert!(
        second.contains("\"transition\": {\"kind\":\"fade\",\"duration_ms\":500}"),
        "{second}"
    );

    let pptx_id = outcome.body["output"]["deck_pptx_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the deck pptx document id");
    let pptx = document_bytes(&pg, seeded.tenant, pptx_id).await;
    assert!(
        pptx.windows(b"<p:timing".len())
            .any(|window| window == b"<p:timing".as_slice()),
        "the standalone deck carries the chapter's timing on its slide"
    );
    assert!(
        pptx.windows(b"<p:transition".len())
            .any(|window| window == b"<p:transition".as_slice()),
        "the standalone deck carries the chapter's transition on its slide"
    );

    let conflict = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [
                    {"kind": "slide", "source": "0", "seconds": 2.0},
                    {
                        "kind": "slide",
                        "source": "1",
                        "seconds": 2.0,
                        "animation": {
                            "animations": {
                                "slide_1": [{
                                    "shape": "body",
                                    "type": "fade",
                                    "trigger": "on_click",
                                    "duration_ms": 200,
                                    "order": 1
                                }]
                            }
                        }
                    }
                ],
                "deck": {
                    "title": "Conflict deck",
                    "animation": {
                        "animations": {
                            "slide_2": [{
                                "shape": "body",
                                "type": "fade",
                                "trigger": "on_click",
                                "duration_ms": 200,
                                "order": 1
                            }]
                        }
                    },
                    "slides": [
                        {"layout": "title", "title": "Opening"},
                        {"layout": "bullets", "title": "Agenda", "bullets": ["one"]}
                    ]
                }
            }),
        ),
    )
    .await
    .expect_err("a chapter animation conflicting with deck.animation is refused");
    assert_eq!(conflict.status, 422, "{conflict:?}");
    assert_eq!(
        conflict.errors[0].field, "chapters.1.animation",
        "{conflict:?}"
    );
    assert_eq!(
        conflict.errors[0].code, "animation_conflict",
        "{conflict:?}"
    );
}

/// DV2-2.2 — a deck title subtitle and speaker notes reach the animated single-slide model and
/// the emitted standalone deck; the animation targeting the subtitle shape validates.
/// @verify=DV2-2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn deck_slide_subtitles_and_notes_reach_emitted_deck_and_animation() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [
                    {
                        "kind": "slide",
                        "source": "0",
                        "seconds": 2.0,
                        "animation": {
                            "animations": {
                                "slide_1": [{
                                    "shape": "subtitle",
                                    "type": "fade",
                                    "trigger": "on_click",
                                    "duration_ms": 400,
                                    "order": 1
                                }]
                            }
                        }
                    },
                    {"kind": "slide", "source": "1", "seconds": 2.0}
                ],
                "deck": {
                    "title": "Animated deck",
                    "slides": [
                        {
                            "layout": "title",
                            "title": "Opening",
                            "subtitle": "Demo voor Belastingdienst",
                            "notes": "Title note"
                        },
                        {
                            "layout": "bullets",
                            "title": "Agenda",
                            "bullets": ["one"],
                            "notes": "Bullets note"
                        }
                    ]
                },
                "output": {"width": 1280, "height": 720, "fps": 24}
            }),
        ),
    )
    .await
    .expect("the film with a titled deck composes");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let pages: Vec<String> = jobs
        .iter()
        .filter(|job| job.0.as_str() == PRODUCE_VIDEO_KIND)
        .filter_map(|job| job.2["params"]["html"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(pages.len(), 2, "{jobs:?}");
    let first = &pages[0];
    assert!(
        first.contains("data-role=\"subtitle\""),
        "the title subtitle is a motion layer: {first}"
    );
    assert!(
        first.contains("Demo voor Belastingdienst"),
        "the subtitle text reaches the motion page: {first}"
    );
    assert!(first.contains("data-dur=\"400\""), "{first}");

    let pptx_id = outcome.body["output"]["deck_pptx_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the deck pptx document id");
    let pptx = document_bytes(&pg, seeded.tenant, pptx_id).await;
    let contains = |needle: &str| {
        pptx.windows(needle.len())
            .any(|window| window == needle.as_bytes())
    };
    assert!(
        contains("Demo voor Belastingdienst"),
        "subtitle in the deck"
    );
    assert!(contains("Title note"), "title speaker notes in the deck");
    assert!(
        contains("Bullets note"),
        "bullets speaker notes in the deck"
    );
}

/// FILM-X.1 — cross-segment transitions overlap consecutive chapters in the stored render plan:
/// fade and wipe emit `transition_in` with 45 000 ticks (500 ms), cut starts at the previous end,
/// the film duration shrinks by the overlaps, marks follow the shifted chapter starts and a
/// caption cue ends where the next transition begins.
// @verify=FILM-X.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn transitions_emit_segment_overlaps_in_the_plan() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let clip_id = create_document(&running, "recorded clip", "video/mp4", &tiny_mp4()).await;
    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [
                    {
                        "kind": "clip",
                        "source": clip_id.clone(),
                        "seconds": 2.0,
                        "captions": "First chapter",
                        "marks": [{"key": "first", "at_seconds": 1.0}],
                    },
                    {
                        "kind": "clip",
                        "source": clip_id.clone(),
                        "seconds": 2.0,
                        "transition": "fade",
                        "captions": "Second chapter",
                        "marks": [{"key": "second", "at_seconds": 0.5}],
                    },
                    {
                        "kind": "clip",
                        "source": clip_id.clone(),
                        "seconds": 2.0,
                        "transition": "wipe",
                        "captions": "Third chapter",
                        "marks": [{"key": "third", "at_seconds": 1.0}],
                    },
                    {
                        "kind": "clip",
                        "source": clip_id.clone(),
                        "seconds": 2.0,
                        "transition": "dissolve",
                        "captions": "Fourth chapter",
                        "marks": [{"key": "fourth", "at_seconds": 1.0}],
                    },
                    {
                        "kind": "clip",
                        "source": clip_id,
                        "seconds": 2.0,
                        "transition": "cut",
                        "captions": "Fifth chapter",
                        "marks": [{"key": "fifth", "at_seconds": 0.5}],
                    },
                ],
                "output": {"width": 1280, "height": 720, "fps": 30},
            }),
        ),
    )
    .await
    .expect("the transitioned composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    // Five 2.0 s chapters with three 0.5 s overlaps: 10.0 - 1.5 = 8.5 s.
    assert_close(
        output["duration_s"].as_f64().expect("duration_s"),
        8.5,
        "total duration",
    );

    let plan = plan_document(&pg, &seeded).await;
    let segments = plan["segments"].as_array().expect("segments");
    assert_eq!(segments.len(), 5, "{plan}");
    let expected_bounds = [
        (0_u64, 180_000_u64),
        (135_000, 315_000),
        (270_000, 450_000),
        (405_000, 585_000),
        (585_000, 765_000),
    ];
    for (index, (start, end)) in expected_bounds.iter().enumerate() {
        assert_eq!(segments[index]["start_ticks"], json!(start), "{plan}");
        assert_eq!(segments[index]["end_ticks"], json!(end), "{plan}");
    }
    assert!(segments[0].get("transition_in").is_none(), "{plan}");
    assert_eq!(
        segments[1]["transition_in"],
        json!({"kind": "fade", "duration_ticks": 45_000}),
        "{plan}"
    );
    assert_eq!(
        segments[2]["transition_in"],
        json!({"kind": "wipeleft", "duration_ticks": 45_000}),
        "{plan}"
    );
    assert_eq!(
        segments[3]["transition_in"],
        json!({"kind": "dissolve", "duration_ticks": 45_000}),
        "{plan}"
    );
    assert!(
        segments[4].get("transition_in").is_none(),
        "a cut is not emitted as a transition_in: {plan}"
    );

    let chapters = output["chapters"].as_array().expect("chapters");
    let expected_starts = [0.0_f64, 1.5, 3.0, 4.5, 6.5];
    for (index, expected_start) in expected_starts.iter().enumerate() {
        assert_close(
            chapters[index]["start_s"].as_f64().unwrap(),
            *expected_start,
            "chapter start",
        );
        assert_close(
            chapters[index]["duration_s"].as_f64().unwrap(),
            2.0,
            "chapter own duration",
        );
    }

    // Marks follow their chapter's overlapped start: chapter 1 starts at 1.5 s, so its +0.5 s
    // mark lands at 2.0 s instead of 2.5 s.
    let marks = output["marks"].as_array().expect("marks");
    let expected_marks = [
        (0_u64, "first", 1.0_f64),
        (1, "second", 2.0),
        (2, "third", 4.0),
        (3, "fourth", 5.5),
        (4, "fifth", 7.0),
    ];
    assert_eq!(marks.len(), expected_marks.len(), "{marks:?}");
    for (index, (chapter, key, at)) in expected_marks.iter().enumerate() {
        assert_eq!(marks[index]["chapter"], json!(chapter));
        assert_eq!(marks[index]["key"], json!(*key));
        assert_close(marks[index]["at_seconds"].as_f64().unwrap(), *at, key);
    }

    // Caption cue 1 ends where chapter 1's fade transition begins (135 000 ticks = 1.5 s).
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let caption_job = jobs
        .iter()
        .find(|job| job.0.as_str() == CAPTIONS_KIND)
        .expect("the caption export job");
    let cues = caption_job.2["params"]["cues"]
        .as_array()
        .expect("caption cues");
    let expected_cues = [
        (0_u64, 135_000_u64, "First chapter"),
        (135_000, 270_000, "Second chapter"),
        (270_000, 405_000, "Third chapter"),
        (405_000, 585_000, "Fourth chapter"),
        (585_000, 765_000, "Fifth chapter"),
    ];
    assert_eq!(cues.len(), expected_cues.len(), "{cues:?}");
    for (index, (start, end, text)) in expected_cues.iter().enumerate() {
        assert_eq!(cues[index]["start_ticks"], json!(start));
        assert_eq!(cues[index]["end_ticks"], json!(end));
        assert_eq!(cues[index]["text"], json!(text));
    }
}

/// FILM-X.2 — unsupported transition vocabulary, a transition on chapter 0 and adjacent chapters
/// shorter than 1.0 s are field-scoped 422 refusals with no side effects; dissolve is accepted
/// and emitted as `transition_in.kind = "dissolve"`.
// @verify=FILM-X.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unsupported_transitions_are_field_scoped_refusals() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let some_uuid = Uuid::now_v7();

    let clip_pair = |transition: &str| {
        json!({
            "chapters": [
                {"kind": "clip", "source": some_uuid, "seconds": 2.0},
                {
                    "kind": "clip",
                    "source": some_uuid,
                    "seconds": 2.0,
                    "transition": transition,
                },
            ],
        })
    };
    let unsupported =
        "not supported as a cross-segment video transition; supported: cut, fade, wipe, dissolve";
    let cases: Vec<(Value, &str, &str)> = vec![
        (clip_pair("push"), "chapters.1.transition", unsupported),
        (clip_pair("cover"), "chapters.1.transition", unsupported),
        (clip_pair("uncover"), "chapters.1.transition", unsupported),
        (
            clip_pair("zoom"),
            "chapters.1.transition",
            "must be one of cut, fade, wipe, push, cover, uncover, dissolve",
        ),
        (
            json!({
                "chapters": [
                    {
                        "kind": "clip",
                        "source": some_uuid,
                        "seconds": 2.0,
                        "transition": "fade",
                    },
                    {"kind": "clip", "source": some_uuid, "seconds": 2.0},
                ],
            }),
            "chapters.0.transition",
            "no previous chapter",
        ),
        (
            json!({
                "chapters": [
                    {"kind": "slide", "source": "0", "seconds": 0.4},
                    {
                        "kind": "slide",
                        "source": "1",
                        "seconds": 2.0,
                        "transition": "fade",
                    },
                ],
                "deck": {
                    "title": "Short chapters",
                    "slides": [
                        {"layout": "title", "title": "A"},
                        {"layout": "title", "title": "B"},
                    ],
                },
            }),
            "chapters.1.transition",
            "1.0 s",
        ),
        (
            json!({
                "chapters": [
                    {
                        "kind": "slide",
                        "source": "0",
                        "seconds": 0.4,
                        "narration": {"text": "hi"},
                    },
                    {
                        "kind": "slide",
                        "source": "1",
                        "seconds": 2.0,
                        "transition": "fade",
                        "narration": {"text": "hi"},
                    },
                ],
                "deck": {
                    "title": "Short narrated chapters",
                    "slides": [
                        {"layout": "title", "title": "A"},
                        {"layout": "title", "title": "B"},
                    ],
                },
            }),
            "chapters.1.transition",
            "1.0 s",
        ),
    ];
    for (input, field, detail_fragment) in cases {
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(&seeded, input.clone()),
        )
        .await
        .expect_err("the transition input is refused");
        assert_eq!(error.status, 422, "{input}: {error:?}");
        let first = error
            .errors
            .first()
            .unwrap_or_else(|| panic!("the refusal is field-scoped: {input}: {error:?}"));
        assert_eq!(first.field.as_str(), field, "{input}: {error:?}");
        assert_eq!(first.code.as_str(), "invalid_value", "{input}: {error:?}");
        assert!(
            first.detail.contains(detail_fragment),
            "{input}: expected {detail_fragment:?} in {error:?}"
        );
    }
    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the jobs");
    assert_eq!(jobs, 0, "a refused input enqueues no job");
    let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the documents");
    assert_eq!(documents, 0, "a refused input stores no document");

    // Dissolve is accepted and overlaps the two slide chapters by 500 ms.
    let worker = spawn_worker(&pg, seeded.tenant_id);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "chapters": [
                    {"kind": "slide", "source": "0", "seconds": 2.0},
                    {
                        "kind": "slide",
                        "source": "1",
                        "seconds": 2.0,
                        "transition": "dissolve",
                    },
                ],
                "deck": {
                    "title": "Dissolve deck",
                    "slides": [
                        {"layout": "title", "title": "Opening"},
                        {"layout": "title", "title": "Closing"},
                    ],
                },
                "output": {"width": 1280, "height": 720, "fps": 24},
            }),
        ),
    )
    .await
    .expect("the dissolve composer succeeds");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_close(
        outcome.body["output"]["duration_s"]
            .as_f64()
            .expect("duration_s"),
        3.5,
        "dissolve shortens the film by the overlap",
    );
    let plan = plan_document(&pg, &seeded).await;
    let segments = plan["segments"].as_array().expect("segments");
    assert_eq!(segments.len(), 2, "{plan}");
    assert_eq!(
        segments[1]["transition_in"],
        json!({"kind": "dissolve", "duration_ticks": 45_000}),
        "{plan}"
    );
    assert_eq!(segments[1]["start_ticks"], json!(135_000_u64), "{plan}");
    assert_eq!(segments[1]["end_ticks"], json!(315_000_u64), "{plan}");
}

/// #3554 — the real 77-chapter v2 film needs roughly 43 minutes of animated-slide frames plus
/// its render, captions and mux legs; the chain and per-leg ceilings must cover that with margin.
// @verify=DFB-1.1
#[test]
fn the_budget_covers_the_real_animated_slides_and_render() {
    let [chain, speech, slide, render, captions, mux] =
        conveyor_actions::produce::chain_budgets_ms();
    assert!(
        chain >= 6_000_000,
        "chain budget {chain} ms is below 6,000,000 ms"
    );
    assert!(
        speech >= 600_000,
        "speech budget {speech} ms is below 600,000 ms"
    );
    assert!(
        slide >= 900_000,
        "slide budget {slide} ms is below 900,000 ms"
    );
    assert!(
        render >= 2_400_000,
        "render budget {render} ms is below 2,400,000 ms"
    );
    assert!(
        captions >= 600_000,
        "captions budget {captions} ms is below 600,000 ms"
    );
    assert!(
        mux >= 1_200_000,
        "mux budget {mux} ms is below 1,200,000 ms"
    );
    let spec = conveyor_actions::registry()
        .get("produce.demo_film")
        .expect("produce.demo_film is registered");
    assert_eq!(
        spec.timeout_ms,
        u32::try_from(chain).expect("chain fits in u32")
    );
}
