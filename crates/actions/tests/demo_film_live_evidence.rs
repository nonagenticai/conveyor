//! #3286 (DFLIVE-2.1 / DFLIVE-2.2 / DFLIVE-2.3) — the committed live demo-film evidence bundle
//! recorded on the deployed conveyor (`scripts/ci/tests/demo_film_live_proof.py`).
//!
//! The live run executed the operator action path: `produce.vo_pack` (supplied narration WAVs)
//! -> `produce.film_timeline` (`voice_over_document`) -> `produce.demo_film` (1920x1080 30 fps,
//! soft captions) -> `media.verify_recording` -> `decks.render`. These tests assert the committed
//! record carries the stored documents, the verification shape and the chapter narration, marks
//! and captions — no live transport.

use std::path::{Path, PathBuf};

use serde_json::Value;
use uuid::Uuid;

const EVIDENCE: &str = "docs/evidence/demo-film/2026-12-21/live-proof.json";

fn evidence_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(EVIDENCE)
}

fn load() -> Value {
    let path = evidence_path();
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

fn is_uuid(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| Uuid::parse_str(text).is_ok())
}

fn is_sha256(value: &Value) -> bool {
    value.as_str().is_some_and(|text| {
        text.len() == 64
            && text
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    })
}

fn chapter<'a>(doc: &'a Value, key: &str) -> &'a Value {
    doc["timeline"]["chapters"]
        .as_array()
        .expect("timeline chapters")
        .iter()
        .find(|row| row["key"].as_str() == Some(key))
        .unwrap_or_else(|| panic!("timeline chapter {key}: {doc}"))
}

/// @verify=DFLIVE-2.1
#[test]
fn live_demo_film_evidence_records_a_verified_film() {
    let doc = load();
    assert_eq!(doc["unit"], "conveyor#3286", "{doc}");
    assert_eq!(doc["verify"], "DFLIVE-2", "{doc}");
    assert_eq!(doc["tenant"], "nonagentic", "{doc}");
    assert_eq!(doc["passed"], true, "{doc}");

    let film = &doc["film"];
    assert!(is_uuid(&film["document_id"]), "film document id: {film}");
    assert!(is_sha256(&film["content_hash"]), "film hash: {film}");
    assert!(
        film["byte_len"].as_u64().is_some_and(|bytes| bytes > 0),
        "film bytes: {film}"
    );
    let expected = film["expected_duration_s"]
        .as_f64()
        .expect("expected duration");
    assert!((expected - 4.0).abs() < 0.01, "chapter sum 4.0 s: {film}");
    let duration = film["local_ffprobe"]["duration_seconds"]
        .as_f64()
        .expect("local probe duration");
    assert!(
        (duration - expected).abs() <= 1.0 / 30.0 + 1e-6,
        "film duration {duration} vs expected {expected} ±1 frame: {film}"
    );

    let probe = &film["local_ffprobe"];
    assert_eq!(probe["video_codec"], "h264", "{probe}");
    assert_eq!(probe["video_profile"], "High", "{probe}");
    assert_eq!(probe["pix_fmt"], "yuv420p", "{probe}");
    assert_eq!(probe["width"], 1920, "{probe}");
    assert_eq!(probe["height"], 1080, "{probe}");
    assert_eq!(probe["display_aspect_ratio"], "16:9", "{probe}");
    let fps = probe["fps"].as_f64().expect("local probe fps");
    assert!((fps - 30.0).abs() < 0.01, "30 fps: {probe}");
    assert_eq!(probe["audio_codec"], "aac", "{probe}");
    assert_eq!(probe["audio_sample_rate"], 48000, "{probe}");
    assert_eq!(probe["audio_channels"], 2, "{probe}");
    assert_eq!(probe["subtitle_codec"], "mov_text", "{probe}");

    // The deployed verifier stored a passing report with zero findings and the same shape.
    let report = &doc["verification_report"];
    assert!(
        is_uuid(&report["document_id"]),
        "report document id: {report}"
    );
    assert!(is_sha256(&report["content_hash"]), "report hash: {report}");
    assert_eq!(report["verdict"], "pass", "{report}");
    assert_eq!(report["findings"], serde_json::json!([]), "{report}");
    assert_eq!(report["scan_findings"], 0, "{report}");
    assert!(
        matches!(
            report["probe_source"].as_str(),
            Some("ffprobe" | "supplied")
        ),
        "the report names its probe source: {report}"
    );
    let shape = &report["shape"];
    assert_eq!(shape["width"], 1920, "{shape}");
    assert_eq!(shape["height"], 1080, "{shape}");
    assert_eq!(shape["aspect"], "16:9", "{shape}");
    assert_eq!(shape["video_codec"], "h264", "{shape}");
    assert_eq!(shape["video_profile"], "High", "{shape}");
    assert_eq!(shape["pix_fmt"], "yuv420p", "{shape}");
    assert_eq!(shape["audio_codec"], "aac", "{shape}");
    assert_eq!(shape["audio_sample_rate"], 48000, "{shape}");
    assert_eq!(shape["audio_channels"], 2, "{shape}");
    assert_eq!(shape["subtitle_codec"], "mov_text", "{shape}");

    // The film document the verifier probed is the film the composer stored.
    assert_eq!(
        report["checked_documents"]
            .as_array()
            .map(|rows| rows.len()),
        Some(4),
        "the verifier checked film, captions, marks and deck: {report}"
    );
    assert_eq!(
        doc["steps"]["produce_demo_film"]["output"]["film_document_id"], film["document_id"],
        "the evidence film is the composer's stored document"
    );
    assert_eq!(
        doc["steps"]["media_verify_recording"]["output"]["report_document_id"],
        report["document_id"],
        "the evidence report is the verifier's stored document"
    );
}

/// @verify=DFLIVE-2.2
#[test]
fn live_demo_film_evidence_threads_narration_marks_and_captions() {
    let doc = load();
    assert!(
        is_uuid(&doc["timeline"]["document_id"]),
        "timeline document id"
    );
    assert!(
        is_sha256(&doc["timeline"]["content_hash"]),
        "timeline content hash"
    );
    assert_eq!(
        doc["steps"]["produce_film_timeline"]["output"]["document_id"],
        doc["timeline"]["document_id"],
        "the stored timeline is the timeline action's document"
    );

    let narrations = doc["fixture"]["narrations"]
        .as_array()
        .expect("fixture narrations");
    assert_eq!(narrations.len(), 2, "two supplied narration WAVs");
    assert!(narrations.iter().all(|row| is_uuid(&row["document_id"])));
    assert!(
        doc["steps"]["produce_vo_pack"]["output"]["timing_document_id"]
            .as_str()
            .is_some_and(|id| Uuid::parse_str(id).is_ok()),
        "the voice-over pack stored its timing manifest"
    );

    let s01 = chapter(&doc, "S01");
    let s02 = chapter(&doc, "S02");
    assert_eq!(s01["narration_document"], narrations[0]["document_id"]);
    assert_eq!(s02["narration_document"], narrations[1]["document_id"]);
    assert_eq!(s01["kind"], "slide", "{s01}");
    assert_eq!(s02["kind"], "still", "{s02}");
    assert_eq!(s01["marks"][0]["key"], "intro", "{s01}");
    assert_eq!(s01["marks"][0]["at_seconds"], 1.0, "{s01}");
    assert_eq!(s02["marks"][0]["key"], "outro", "{s02}");
    assert_eq!(s02["marks"][0]["at_seconds"], 0.5, "{s02}");
    assert_eq!(s01["captions"], "Opening caption", "{s01}");
    assert_eq!(s02["captions"], "Closing caption", "{s02}");

    // The composer consumed the stored timeline (the timeline document id is its input).
    let timeline_output = &doc["steps"]["produce_demo_film"]["output"];
    assert!(
        timeline_output.is_object(),
        "the composer output is an object: {timeline_output}"
    );
}

/// @verify=DFLIVE-2.3
#[test]
fn live_demo_film_evidence_records_the_rendered_deck() {
    let doc = load();
    let deck = &doc["deck"];
    assert!(is_uuid(&deck["document_id"]), "deck document id: {deck}");
    assert!(is_sha256(&deck["content_hash"]), "deck hash: {deck}");
    assert!(
        deck["byte_len"].as_u64().is_some_and(|bytes| bytes > 0),
        "deck bytes: {deck}"
    );
    assert_eq!(deck["format"], "pdf", "{deck}");
    assert_eq!(deck["media_type"], "application/pdf", "{deck}");
    assert!(
        deck["pages"].as_u64().is_some_and(|pages| pages >= 1),
        "the rendered deck has at least one page: {deck}"
    );
    assert_eq!(deck["content_hash"], deck["sha256"], "{deck}");
    assert_eq!(
        doc["steps"]["decks_render"]["output"]["document_id"], deck["document_id"],
        "the stored deck is the render action's document"
    );
    assert_eq!(
        doc["steps"]["decks_render"]["output"]["sha256"], deck["sha256"],
        "the deck render's own sha256 is the stored document hash"
    );
}
