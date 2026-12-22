//! #1804 — voice-over lines: verbatim text, bounded speed, exact duration, and the ephemeral
//! audition.
//!
//! The review screen saves lines through `vo_lines.set` and auditions a saved line by reusing
//! `produce.speech`; there is deliberately no `vo_lines.audition` action, so an audition never
//! writes a row. This file pins both: the stored line is byte-for-byte what the reviewer typed,
//! and a synthesis of a saved line changes nothing in `storyboard_vo_line`.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::http::HeaderMap;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn key(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::now_v7().simple())
}

/// Create a board with one panel of `duration_seconds`, returning `(board_id, panel_id)`.
async fn board_with_panel(
    running: &support::Running,
    key: &str,
    duration_seconds: f64,
    verbatim_items: Value,
) -> (String, String) {
    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({
                "key": key,
                "title": "Voice-over board",
                "verbatim_items": verbatim_items,
                "scenes": [{
                    "title": "Rooftop",
                    "panels": [{
                        "action_description": "Ada speaks",
                        "duration_seconds": duration_seconds
                    }]
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let output = &body["output"];
    let board_id = output["id"].as_str().expect("board id").to_owned();
    let panel_id = output["scenes"][0]["panels"][0]["id"]
        .as_str()
        .expect("panel id")
        .to_owned();
    (board_id, panel_id)
}

async fn set_lines(running: &support::Running, panel_id: &str, lines: Value) -> (u16, Value) {
    running
        .invoke(
            "vo_lines.set",
            TOKEN,
            json!({"panel_id": panel_id, "lines": lines}),
            None,
            None,
            None,
        )
        .await
}

/// The stored lines' texts and their seconds, read from the database (bypassing the action).
async fn stored_lines(pg: &support::Pg, panel_id: &str) -> Vec<(String, f64, String, f64)> {
    let panel = Uuid::parse_str(panel_id).expect("a uuid panel id");
    sqlx::query_as(
        "SELECT text, seconds::float8, voice_pack, speed::float8
           FROM storyboard_vo_line WHERE panel_id = $1 ORDER BY position",
    )
    .bind(panel)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the stored voice-over lines")
}

/// The reviewer's text survives byte-for-byte; `0.5` and `2.0` are accepted, `0.49` and `2.01`
/// are refused; the lines may not overrun the panel; and a configured verbatim item must appear.
// @verify=t15-vo-text-verbatim-bounds
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn line_text_is_verbatim_and_speed_is_bounded() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let phrase = "must say this exact phrase";
    let (_board_id, panel_id) = board_with_panel(&running, &key("vo"), 10.0, json!([phrase])).await;

    // Spaces, a tab, a newline and non-ASCII: every byte must come back unchanged. The line also
    // carries the configured verbatim item, which every accepted set must include.
    let exact = "  spaced\tline\nwith unicode — café; must say this exact phrase  ";
    let (status, body) = set_lines(
        &running,
        &panel_id,
        json!([{"text": exact, "seconds": 2.5, "voice_pack": "af_heart", "speed": 0.5}]),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"][0]["text"], exact, "{body}");
    assert_eq!(body["output"][0]["seconds"], 2.5);
    assert_eq!(body["output"][0]["speed"], 0.5);

    // The database holds the same bytes, and the lines sum exactly and fit the panel.
    let stored = stored_lines(&pg, &panel_id).await;
    assert_eq!(stored.len(), 1, "{stored:?}");
    assert_eq!(stored[0].0, exact, "the stored text is byte-for-byte");
    let total: f64 = stored.iter().map(|line| line.1).sum();
    assert!((total - 2.5).abs() < 1e-9, "the lines sum to 2.5: {total}");
    assert!(total <= 10.0, "the lines fit the panel's 10 s: {total}");

    // The upper bound is accepted.
    let (status, body) = set_lines(
        &running,
        &panel_id,
        json!([{"text": phrase, "seconds": 1.0, "speed": 2.0}]),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"][0]["speed"], 2.0);

    // One step outside either bound is a typed 422 naming the field.
    for speed in [2.01_f64, 0.49] {
        let (status, body) = set_lines(
            &running,
            &panel_id,
            json!([{"text": phrase, "seconds": 1.0, "speed": speed}]),
        )
        .await;
        assert_eq!(status, 422, "speed {speed}: {body}");
        assert_eq!(body["errors"][0]["field"], "speed", "{body}");
        assert_eq!(body["errors"][0]["code"], "speed_out_of_range", "{body}");
    }

    // Lines longer than the panel are refused.
    let (status, body) = set_lines(
        &running,
        &panel_id,
        json!([{"text": phrase, "seconds": 11.0, "speed": 1.0}]),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "seconds", "{body}");

    // A configured verbatim item that does not appear is refused.
    let (status, body) = set_lines(
        &running,
        &panel_id,
        json!([{"text": "something else entirely", "seconds": 1.0, "speed": 1.0}]),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "missing_verbatim", "{body}");

    // Refused BEFORE any write: the stored rows are exactly the last accepted set.
    let stored_after = stored_lines(&pg, &panel_id).await;
    assert_eq!(
        stored_after.len(),
        1,
        "no row was written: {stored_after:?}"
    );
    assert_eq!(stored_after[0].0, phrase, "{stored_after:?}");

    running.shutdown().await;
}

/// A 44-byte WAV header with no samples; the object store's content-type check reads the magic.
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

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The speech host's stub: records each request body and answers the narration JSON envelope.
async fn stub_speech_host() -> (String, Arc<AtomicUsize>, Arc<std::sync::Mutex<Value>>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let bodies = Arc::new(std::sync::Mutex::new(Value::Null));
    let counter = hits.clone();
    let seen = bodies.clone();
    let audio = base64(&wav());
    let app = axum::Router::new().route(
        "/api/tts/synthesize",
        axum::routing::post(
            move |_headers: HeaderMap, axum::Json(body): axum::Json<Value>| {
                let counter = counter.clone();
                let seen = seen.clone();
                let audio = audio.clone();
                async move {
                    counter.fetch_add(1, Ordering::SeqCst);
                    *seen.lock().expect("the body lock") = body;
                    axum::Json(json!({
                        "audio_base64": audio,
                        "sample_rate": 24_000,
                        "duration_sec": 0.0,
                        "provider": "kokoro",
                        "voice": "af_heart",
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
    (base, hits, bodies)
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

/// An audition reuses `produce.speech` on the saved line: the call carries the saved text, voice
/// and speed, and no `storyboard_vo_line` row changes. An unconfigured host is a typed `503`.
// @verify=t15-vo-audition-ephemeral
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn audition_is_ephemeral_and_unconfigured_is_typed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    seal_licence_token(&pg, &seeded).await;

    let (_board_id, panel_id) = board_with_panel(&running, &key("audition"), 5.0, json!([])).await;
    let saved = "The audition line — exact";
    let (status, body) = set_lines(
        &running,
        &panel_id,
        json!([{"text": saved, "seconds": 1.25, "voice_pack": "af_heart", "speed": 1.5}]),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    // The rows an audition must not touch.
    let before = stored_lines(&pg, &panel_id).await;
    assert_eq!(before.len(), 1, "{before:?}");
    assert_eq!(before[0].0, saved);
    assert!((before[0].1 - 1.25).abs() < 1e-9, "{before:?}");

    let (base, hits, bodies) = stub_speech_host().await;
    support::register_service_endpoint(&pg, seeded.tenant, "tts", &base, None).await;

    // The screen's audition: the saved line's own text, voice and speed.
    let (status, body) = running
        .invoke(
            "produce.speech",
            TOKEN,
            json!({"text": saved, "voice": "af_heart", "speed": 1.5}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(hits.load(Ordering::SeqCst), 1, "exactly one synthesis");
    {
        let sent = bodies.lock().expect("the body lock").clone();
        assert_eq!(sent["text"], saved, "the saved text is what is spoken");
        assert_eq!(sent["voice"], "af_heart", "{sent}");
        assert_eq!(sent["speed"], 1.5, "{sent}");
    }

    // Ephemeral: the stored lines are byte-for-byte what they were before the audition.
    let after = stored_lines(&pg, &panel_id).await;
    assert_eq!(after, before, "an audition writes no voice-over row");

    // A BOUNDED preview: the review screen synthesises only the first 240 characters of a
    // saved line (issue #1804 P2.2), leaving the rest to the production run.
    const AUDITION_PREVIEW_CHARS: usize = 240;
    let long = format!("{}END-OF-THE-LINE", "a".repeat(300));
    let (status, body) = set_lines(
        &running,
        &panel_id,
        json!([{"text": long, "seconds": 1.0, "speed": 1.0}]),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let before_long = stored_lines(&pg, &panel_id).await;
    let preview: String = long.chars().take(AUDITION_PREVIEW_CHARS).collect();
    assert_eq!(
        preview.chars().count(),
        AUDITION_PREVIEW_CHARS,
        "the preview is exactly the bound"
    );
    let hits_before = hits.load(Ordering::SeqCst);
    let (status, body) = running
        .invoke(
            "produce.speech",
            TOKEN,
            json!({"text": preview}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    {
        let sent = bodies.lock().expect("the body lock").clone();
        assert_eq!(
            sent["text"], preview,
            "the audition speaks only the bounded preview: {sent}"
        );
        assert_eq!(
            sent["text"].as_str().map(|text| text.chars().count()),
            Some(AUDITION_PREVIEW_CHARS),
            "{sent}"
        );
    }
    assert_eq!(
        stored_lines(&pg, &panel_id).await,
        before_long,
        "a bounded audition writes no voice-over row"
    );
    assert_eq!(hits.load(Ordering::SeqCst), hits_before + 1);

    // An unconfigured host is a typed refusal, before any call. The canonical row is the only
    // destination, so removing it is what makes the host unconfigured.
    sqlx::query("DELETE FROM tenant_service_endpoint WHERE tenant_id = $1 AND service = 'tts'")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("remove the tenant tts row");
    let (status, body) = running
        .invoke(
            "produce.speech",
            TOKEN,
            json!({"text": saved, "voice": "af_heart", "speed": 1.5}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["status"], 503, "{body}");
    assert_eq!(
        hits.load(Ordering::SeqCst),
        hits_before + 1,
        "the unconfigured host is refused before the call (no third synthesis)"
    );

    running.shutdown().await;
}
