//! #2738 F1 (P2) — `produce.film_timeline`: slide, clip and still chapters keep their order,
//! clip mark ranges resolve against the named take's marks, and the stored timeline document
//! carries the resolved chapters.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use serde_json::{Value, json};
use uuid::Uuid;

const PNG_1X1: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

/// A 16-byte ISO-BMFF header: the `ftyp` box is what `video/mp4` is verified by.
fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

/// A complete RIFF/WAVE file declaring `seconds` at 8 kHz 8-bit mono.
fn wav_seconds(seconds: f64) -> Vec<u8> {
    let data_len = (seconds * 8000.0).round() as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&8000u32.to_le_bytes());
    bytes.extend_from_slice(&8000u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&8u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    bytes.resize(bytes.len() + data_len as usize, 0);
    bytes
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
                "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create: {body}");
    body["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned()
}

async fn document_bytes(pg: &support::Pg, tenant: conveyor_domain::TenantId, id: Uuid) -> Vec<u8> {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the document read");
    let loaded = conveyor_actions::documents::actions::fetch_bytes(
        &mut tx,
        tenant,
        id,
        "film_timeline_test",
    )
    .await
    .expect("fetch the stored document bytes");
    tx.commit().await.expect("commit the document read");
    loaded.bytes
}

// @verify=FST-2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn marks_resolve_into_stored_chapter_timeline() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let storyboard = json!({
        "schema": "film.storyboard/1",
        "brief": "the burger persona demo film",
        "target_duration_ms": 75000,
        "total_duration_ms": 75000,
        "scenes": [
            {"id": "B1", "index": 0, "seconds": 8.0, "kind": "clip", "visual": "v", "on_screen_text": "", "narration": "n"},
            {"id": "B2", "index": 1, "seconds": 10.0, "kind": "slide", "visual": "v", "on_screen_text": "", "narration": "n"},
            {"id": "B3", "index": 2, "seconds": 8.0, "kind": "clip", "visual": "v", "on_screen_text": "", "narration": "n"},
            {"id": "B4", "index": 3, "seconds": 16.0, "kind": "clip", "visual": "v", "on_screen_text": "", "narration": "n"},
            {"id": "B5", "index": 4, "seconds": 8.0, "kind": "clip", "visual": "v", "on_screen_text": "", "narration": "n"},
            {"id": "B6", "index": 5, "seconds": 9.0, "kind": "still", "visual": "v", "on_screen_text": "", "narration": "n"},
            {"id": "B7", "index": 6, "seconds": 8.0, "kind": "clip", "visual": "v", "on_screen_text": "", "narration": "n"},
            {"id": "B8", "index": 7, "seconds": 8.0, "kind": "clip", "visual": "v", "on_screen_text": "", "narration": "n"}
        ]
    });
    let storyboard_id = create_document(
        &running,
        "Film storyboard",
        "application/json",
        storyboard.to_string().as_bytes(),
    )
    .await;

    let part_a_marks = json!({
        "marks": [
            {"key": "B1", "at_seconds": 0.0},
            {"key": "B2", "at_seconds": 8.0},
            {"key": "B3", "at_seconds": 18.0},
            {"key": "B4", "at_seconds": 26.0},
            {"key": "B5", "at_seconds": 42.0},
            {"key": "B6", "at_seconds": 50.0},
            {"key": "B7", "at_seconds": 59.0},
            {"key": "B8", "at_seconds": 67.0}
        ],
        "end_seconds": 75.0
    });
    let part_a_id = create_document(
        &running,
        "part-a marks",
        "application/json",
        part_a_marks.to_string().as_bytes(),
    )
    .await;

    let part_p_marks = json!({
        "marks": [
            {"key": "P0", "at_seconds": 0.0},
            {"key": "P0b", "at_seconds": 0.5},
            {"key": "P1", "at_seconds": 1.0},
            {"key": "P2", "at_seconds": 2.0},
            {"key": "P3", "at_seconds": 3.0},
            {"key": "P4", "at_seconds": 4.0},
            {"key": "P5", "at_seconds": 5.0},
            {"key": "P6", "at_seconds": 6.0}
        ],
        "end_seconds": 7.0
    });
    let part_p_id = create_document(
        &running,
        "part-p marks",
        "application/json",
        part_p_marks.to_string().as_bytes(),
    )
    .await;

    let png = base64::engine::general_purpose::STANDARD
        .decode(PNG_1X1)
        .expect("the 1x1 PNG fixture decodes");
    let png_id = create_document(&running, "still B6", "image/png", &png).await;
    let clip_id = create_document(&running, "part-a clip", "video/mp4", &tiny_mp4()).await;

    let (status, body) = running
        .invoke(
            "produce.film_timeline",
            "dev:alice",
            json!({
                "storyboard_document": storyboard_id,
                "slides": ["S01", "S02"],
                "takes": [
                    {"name": "part-a", "marks_document": part_a_id, "document": clip_id},
                    {"name": "part-p", "marks_document": part_p_id}
                ],
                "stills": [{"key": "B6", "document": png_id}],
                "chapters": [
                    {"key": "S01", "kind": "slide", "slide": "S01", "narration_key": "S01", "seconds": 10.0},
                    {"key": "B1", "kind": "clip", "source": "part-a", "start": "mark:B1", "end": "mark:B2", "narration_key": "B1"},
                    {"key": "B6", "kind": "still", "image": "B6", "narration_key": "B6", "seconds": 9.0}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.film_timeline: {body}");
    assert_eq!(body["output"]["chapter_count"], json!(3));
    let document_id = Uuid::parse_str(
        body["output"]["document_id"]
            .as_str()
            .expect("the stored timeline document id"),
    )
    .expect("the document id is a uuid");

    let stored: Value =
        serde_json::from_slice(&document_bytes(&pg, seeded.tenant, document_id).await)
            .expect("the timeline document is JSON");
    assert_eq!(stored["schema"], "film.timeline/1");
    assert_eq!(stored["storyboard_document"], json!(storyboard_id));
    let chapters = stored["chapters"]
        .as_array()
        .expect("the stored chapters array");
    assert_eq!(chapters.len(), 3, "{stored}");
    let keys: Vec<&str> = chapters
        .iter()
        .map(|chapter| chapter["key"].as_str().expect("a chapter key"))
        .collect();
    assert_eq!(keys, vec!["S01", "B1", "B6"], "chapters keep order");

    // Slide chapter: its authored duration is carried on the resolved row.
    assert_eq!(chapters[0]["kind"], "slide");
    assert_eq!(chapters[0]["slide"], "S01");
    assert_eq!(chapters[0]["narration_key"], "S01");
    assert_eq!(
        chapters[0]["seconds"].as_f64().expect("slide seconds"),
        10.0
    );

    // Clip chapter: the mark references resolve to the named take's marks; the resolved range
    // length and the take's clip document ride on the chapter.
    let clip = &chapters[1];
    assert_eq!(clip["kind"], "clip");
    assert_eq!(clip["key"], "B1");
    assert_eq!(clip["source"], "part-a");
    assert_eq!(clip["start"], "mark:B1");
    assert_eq!(clip["end"], "mark:B2");
    let start_seconds = clip["start_seconds"].as_f64().expect("start_seconds");
    let end_seconds = clip["end_seconds"].as_f64().expect("end_seconds");
    assert!(
        (start_seconds - 0.0).abs() < 1e-9,
        "mark:B1 resolves to 0s: {clip}"
    );
    assert!(
        (end_seconds - 8.0).abs() < 1e-9,
        "mark:B2 resolves to 8s: {clip}"
    );
    assert_eq!(clip["seconds"].as_f64().expect("clip seconds"), 8.0);
    assert_eq!(clip["clip_document"], json!(clip_id));
    assert_eq!(clip["narration_key"], "B1");

    // Still chapter: the still key resolves to the stored image document id and its duration.
    assert_eq!(chapters[2]["kind"], "still");
    assert_eq!(chapters[2]["key"], "B6");
    assert_eq!(chapters[2]["image"], json!(png_id));
    assert_eq!(chapters[2]["seconds"].as_f64().expect("still seconds"), 9.0);
    assert_eq!(chapters[2]["narration_key"], "B6");
}

/// DI-2.1 — `produce.film_timeline` accepts a stored `produce.vo_pack` timing manifest as
/// `voice_over_document` and resolves each chapter's `narration_key` to its stored WAV document
/// id; the stored timeline carries the resolved narration document to `produce.demo_film`.
// @verify=DI-2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn voice_over_document_resolves_narration_keys() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let storyboard = json!({
        "schema": "film.storyboard/1",
        "brief": "voice-over wiring film",
        "target_duration_ms": 8000,
        "total_duration_ms": 8000,
        "scenes": [
            {"id": "S01", "index": 0, "seconds": 4.0, "kind": "slide", "visual": "v", "on_screen_text": "", "narration": "narration one"},
            {"id": "B1", "index": 1, "seconds": 4.0, "kind": "clip", "visual": "v", "on_screen_text": "", "narration": "narration two"}
        ]
    });
    let storyboard_id = create_document(
        &running,
        "Film storyboard",
        "application/json",
        storyboard.to_string().as_bytes(),
    )
    .await;

    let wav_s01 = create_document(&running, "narration S01", "audio/wav", &wav_seconds(1.5)).await;
    let wav_b1 = create_document(&running, "narration B1", "audio/wav", &wav_seconds(2.0)).await;

    let timing = json!({
        "schema": "conveyor.vo_timing/1",
        "film": "voice-over wiring film",
        "scenes": [
            {
                "key": "S01",
                "seconds": 4.0,
                "duration_seconds": 1.5,
                "text": "narration one",
                "words": 2,
                "words_per_second": 1.33,
                "wav_document_id": wav_s01
            },
            {
                "key": "B1",
                "seconds": 4.0,
                "duration_seconds": 2.0,
                "text": "narration two",
                "words": 2,
                "words_per_second": 1.0,
                "wav_document_id": wav_b1
            }
        ],
        "totals": {
            "scene_count": 2,
            "seconds": 8.0,
            "duration_seconds": 3.5,
            "words": 4,
            "words_per_second": 1.14,
            "max_scene_words_per_second": 1.33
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
            {"key": "B2", "at_seconds": 4.0}
        ],
        "end_seconds": 4.0
    });
    let marks_id = create_document(
        &running,
        "part-a marks",
        "application/json",
        marks.to_string().as_bytes(),
    )
    .await;

    let (status, body) = running
        .invoke(
            "produce.film_timeline",
            "dev:alice",
            json!({
                "storyboard_document": storyboard_id,
                "voice_over_document": timing_id,
                "slides": ["S01"],
                "takes": [{"name": "part-a", "marks_document": marks_id}],
                "chapters": [
                    {
                        "key": "S01",
                        "kind": "slide",
                        "slide": "S01",
                        "narration_key": "S01",
                        "seconds": 4.0,
                        "marks": [{"key": "intro", "at_seconds": 1.0}],
                        "captions": "Opening caption"
                    },
                    {
                        "key": "B1",
                        "kind": "clip",
                        "source": "part-a",
                        "start": "mark:B1",
                        "end": "mark:B2",
                        "narration_key": "B1"
                    }
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.film_timeline: {body}");
    assert_eq!(body["output"]["chapter_count"], json!(2));
    let document_id = Uuid::parse_str(
        body["output"]["document_id"]
            .as_str()
            .expect("the stored timeline document id"),
    )
    .expect("the document id is a uuid");

    let stored: Value =
        serde_json::from_slice(&document_bytes(&pg, seeded.tenant, document_id).await)
            .expect("the timeline document is JSON");
    let chapters = stored["chapters"]
        .as_array()
        .expect("the stored chapters array");
    assert_eq!(chapters.len(), 2, "{stored}");
    assert_eq!(chapters[0]["key"], "S01");
    assert_eq!(chapters[0]["narration_key"], "S01");
    assert_eq!(
        chapters[0]["narration_document"],
        json!(wav_s01),
        "slide narration_key resolves to its stored WAV document id: {stored}"
    );
    assert_eq!(chapters[0]["marks"][0]["key"], "intro");
    assert_eq!(chapters[0]["marks"][0]["at_seconds"].as_f64().unwrap(), 1.0);
    assert_eq!(chapters[0]["captions"], "Opening caption");
    assert_eq!(chapters[1]["key"], "B1");
    assert_eq!(chapters[1]["narration_key"], "B1");
    assert_eq!(
        chapters[1]["narration_document"],
        json!(wav_b1),
        "clip narration_key resolves to its stored WAV document id: {stored}"
    );

    // A narration_key with no matching voice-over scene is refused by field, and nothing stores.
    let (status, error) = running
        .invoke(
            "produce.film_timeline",
            "dev:alice",
            json!({
                "storyboard_document": storyboard_id,
                "voice_over_document": timing_id,
                "slides": ["S01"],
                "takes": [{"name": "part-a", "marks_document": marks_id}],
                "chapters": [
                    {
                        "key": "S01",
                        "kind": "slide",
                        "slide": "S01",
                        "narration_key": "MISSING",
                        "seconds": 4.0
                    }
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{error}");
    assert_eq!(
        error["errors"][0]["field"], "chapters[0].narration_key",
        "{error}"
    );
    assert_eq!(
        error["errors"][0]["code"], "unknown_narration_key",
        "{error}"
    );
}
