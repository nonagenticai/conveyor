//! #2107 P2 — a stored video is measured by `media.analyze_video` / `media.analyze_audio`, the
//! measurements feed `analyse.video`, and the job carries the document **name**, never a URL.
//!
//! The two measurement actions only enqueue: they resolve the named stored document to an
//! `runner/v1` input (name, hash, content type) and write the job. The measurement itself is the
//! executor's, so the test completes it the way the harness completes any in-process job — with
//! `store::jobs::record_result`, the store's own result-document writer (`publish.design` uses
//! the same path) and the finish the runner's poll performs. No executor and no ffmpeg run is
//! invented; the recorded result carries the measured container/scenes/audio facts, which is the
//! evidence `analyse.video` scores.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use conveyor_store::jobs;
use serde_json::{Value, json};

/// A minimal ISO-BMFF-shaped mp4 the documents allowlist accepts (`ftyp` at bytes 4..8).
fn mp4_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 32];
    bytes[4..8].copy_from_slice(b"ftyp");
    bytes[8..12].copy_from_slice(b"isom");
    bytes
}

/// A minimal RIFF/WAVE header the documents allowlist accepts (`RIFF` at 0, `WAVE` at 8).
fn wav_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 44];
    bytes[0..4].copy_from_slice(b"RIFF");
    bytes[4..8].copy_from_slice(&36u32.to_le_bytes());
    bytes[8..12].copy_from_slice(b"WAVE");
    bytes[12..16].copy_from_slice(b"fmt ");
    bytes[16..20].copy_from_slice(&16u32.to_le_bytes());
    bytes[20..22].copy_from_slice(&1u16.to_le_bytes());
    bytes[22..24].copy_from_slice(&1u16.to_le_bytes());
    bytes[24..28].copy_from_slice(&8_000u32.to_le_bytes());
    bytes
}

/// Store one document with bytes through the public `documents.create` path.
async fn create_document(running: &support::Running, content_type: &str, bytes: &[u8]) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": format!("P2 evidence ({content_type})"),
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

/// The payload the dispatcher will read for one enqueued job.
async fn job_payload(pg: &support::Pg, job_id: &str) -> Value {
    sqlx::query_scalar("SELECT payload FROM job WHERE id = $1::uuid")
        .bind(job_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the enqueued job payload")
}

/// Record the executor's measurement on the job row and perform the finish the runner's poll
/// performs. This is the store's own result path, not a test-only executor.
async fn complete_measurement(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    job_id: &str,
    measurement: Value,
) {
    let job_id = job_id.parse::<uuid::Uuid>().expect("the job id is a uuid");
    jobs::record_result(&pg.runtime, tenant, job_id, measurement)
        .await
        .expect("the measurement is recorded on the job");
    sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
        .bind(job_id)
        .execute(&pg.super_pool)
        .await
        .expect("the job is finished");
}

/// The recorded measurement, as a caller would read it off the completed job.
async fn recorded_result(pg: &support::Pg, job_id: &str) -> Value {
    sqlx::query_scalar("SELECT payload -> 'result' FROM job WHERE id = $1::uuid")
        .bind(job_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the recorded measurement")
}

// @verify=ANA.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stored_video_is_measured_and_scored() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // ── two stored documents, addressed by the names the workload uses ────────────────────
    let video = create_document(&running, "video/mp4", &mp4_bytes()).await;
    let audio = create_document(&running, "audio/wav", &wav_bytes()).await;

    // ── the video is measured by a job that names the document, never a URL ───────────────
    let (status, body) = running
        .invoke(
            "media.analyze_video",
            "dev:alice",
            json!({
                "documents": {"clip.mp4": video},
                "input": "clip.mp4",
                "frame_interval_seconds": 1.0
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.analyze_video: {body}");
    assert_eq!(body["output"]["kind"], "media.analyze_video", "{body}");
    let video_job = body["output"]["job_id"]
        .as_str()
        .expect("the video job id")
        .to_owned();

    let payload = job_payload(&pg, &video_job).await;
    assert_eq!(payload["params"]["input"], "clip.mp4", "{payload}");
    assert!(
        payload["params"].get("documents").is_none(),
        "the document map never reaches the dispatcher: {payload}"
    );
    assert_eq!(payload["inputs"][0]["name"], "clip.mp4", "{payload}");
    // The scenario's claim is the contract the dispatcher honours: the document NAME, never a
    // URL. The document id is the job's own key for the stored bytes, so it may appear — only a
    // locator (a URL) is forbidden.
    assert!(
        !payload.to_string().contains("://") && !payload.to_string().contains("http"),
        "the job payload carries no URL: {payload}"
    );

    // ── the audio track is measured the same way ──────────────────────────────────────────
    let (status, body) = running
        .invoke(
            "media.analyze_audio",
            "dev:alice",
            json!({
                "documents": {"track.wav": audio},
                "input": "track.wav"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.analyze_audio: {body}");
    assert_eq!(body["output"]["kind"], "media.analyze_audio", "{body}");
    let audio_job = body["output"]["job_id"]
        .as_str()
        .expect("the audio job id")
        .to_owned();

    let payload = job_payload(&pg, &audio_job).await;
    assert_eq!(payload["params"]["input"], "track.wav", "{payload}");
    assert!(
        payload["params"].get("documents").is_none(),
        "the document map never reaches the dispatcher: {payload}"
    );
    assert_eq!(payload["inputs"][0]["name"], "track.wav", "{payload}");
    // As with the video above: the scenario's claim is the document NAME, never a URL, and the
    // document id is the job's own key for the stored bytes — so it appears as `document_id`
    // (the route `GET /api/jobs/{job_id}/inputs/{name}` resolves it); only a locator is forbidden.
    assert_eq!(
        payload["inputs"][0]["document_id"],
        audio.as_str(),
        "{payload}"
    );
    assert!(
        !payload.to_string().contains("://") && !payload.to_string().contains("http"),
        "the job payload carries no URL: {payload}"
    );

    // ── the measurements are completed on the job rows ────────────────────────────────────
    // The values are deliberately below the rubric's floors, so the report below can only carry
    // them by having scored these exact measurements.
    complete_measurement(
        &pg,
        seeded.tenant,
        &video_job,
        json!({
            "input": "clip.mp4",
            "container": {
                "duration_s": 4.0,
                "width": 640,
                "height": 360,
                "fps": 20.0,
                "video_bitrate_kbps": 300.0
            },
            "scenes": [{"start_s": 0.0, "end_s": 4.0, "mean_motion": 0.2}]
        }),
    )
    .await;
    complete_measurement(
        &pg,
        seeded.tenant,
        &audio_job,
        json!({
            "input": "track.wav",
            "audio": {"loudness_lufs": -30.0, "beat_count": 8}
        }),
    )
    .await;

    let measured_video = recorded_result(&pg, &video_job).await;
    let measured_audio = recorded_result(&pg, &audio_job).await;
    assert_eq!(measured_video["input"], "clip.mp4", "{measured_video}");
    assert_eq!(measured_audio["input"], "track.wav", "{measured_audio}");

    // ── the measurements feed `analyse.video` and the report carries them ─────────────────
    // `analyse.video` takes the executor's evidence in its input and reads nothing else.
    let (status, body) = running
        .invoke(
            "analyse.video",
            "dev:alice",
            json!({
                "container": measured_video["container"],
                "scenes": measured_video["scenes"],
                "audio": measured_audio["audio"]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "analyse.video: {body}");

    let report = &body["output"];
    assert_eq!(
        report["url"], "",
        "the report carries no URL — the evidence was addressed by name: {body}"
    );
    let findings = report["findings"]
        .as_array()
        .expect("a typed findings list");
    let descriptions = findings
        .iter()
        .map(|finding| finding["description"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");

    // The container facts the measurement produced are the facts the report states.
    assert!(descriptions.contains("640×360"), "{body}");
    assert!(descriptions.contains("20.00 fps"), "{body}");
    assert!(descriptions.contains("300 kbps at 360p"), "{body}");
    assert!(descriptions.contains("runs 4.0s"), "{body}");
    // …the scene facts…
    assert!(
        descriptions.contains("All 1 measured scenes average under 0.5 motion"),
        "{body}"
    );
    // …and the audio facts, which came from the second measurement job.
    assert!(descriptions.contains("-30.0 LUFS"), "{body}");

    // Each measured group is scored, so the overall score is the mean of the present groups.
    let buckets = report["scorecard"]["buckets"]
        .as_object()
        .expect("per-group buckets");
    for group in ["quality", "duration", "motion", "audio"] {
        assert!(
            buckets.get(group).is_some_and(Value::is_number),
            "the {group} group is scored: {body}"
        );
    }
    assert!(
        report["scorecard"]["overall_score"]
            .as_f64()
            .is_some_and(|score| score < 100.0),
        "a clip below every floor does not score 100: {body}"
    );
}
