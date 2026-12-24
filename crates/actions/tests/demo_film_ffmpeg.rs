//! #2935 P4 (DI-4.2) — the real ffmpeg end-to-end `produce.demo_film` fixture: a slide chapter,
//! a recorded clip chapter, supplied narration WAVs and caption cues compose through the film
//! composer and the real media executors (timeline render + loudness master, caption export and
//! `mov_text` mux), and the resulting film is asserted through ffprobe against the acceptance
//! shape and passes `media.verify_recording`.
//!
//! `cargo test -p conveyor-actions --test demo_film_ffmpeg`.

use crate::support;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use conveyor_actions::invoke::{Authority, InvokeRequest};
use conveyor_media::common::Config as MediaConfig;
use conveyor_media::common::process;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const ACTION: &str = "produce.demo_film";
const VERIFY_ACTION: &str = "media.verify_recording";
const TOKEN: &str = "dev:alice";

/// The fixture's environment is process-global; the tests run one at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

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
        request_id: Some("demo-film-ffmpeg".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

fn encode(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

async fn upload(
    running: &support::Running,
    title: &str,
    content_type: &str,
    bytes: &[u8],
) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": encode(bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create {title}: {body}");
    body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("document id in {body}"))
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
        "demo_film_ffmpeg_test",
    )
    .await
    .expect("fetch the stored document bytes");
    tx.commit().await.expect("commit the document read");
    loaded.bytes
}

/// Resolve a media tool on this box: explicit override, the standard prefixes (including the
/// Homebrew full ffmpeg build) and PATH. Absence is a hard failure, never a skip: this test is
/// the real ffmpeg composition proof.
fn tool_binary(tool: &str) -> String {
    let env_key = format!("CONVEYOR_{}_BIN", tool.to_ascii_uppercase());
    if let Ok(configured) = std::env::var(&env_key) {
        let trimmed = configured.trim();
        if !trimmed.is_empty() && Path::new(trimmed).is_file() {
            return trimmed.to_owned();
        }
    }
    for candidate in [
        format!("/usr/bin/{tool}"),
        format!("/usr/local/bin/{tool}"),
        format!("/opt/homebrew/bin/{tool}"),
        format!("/opt/homebrew/opt/ffmpeg-full/bin/{tool}"),
    ] {
        if Path::new(&candidate).is_file() {
            return candidate;
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&paths) {
            let candidate = directory.join(tool);
            if candidate.is_file() {
                return candidate.display().to_string();
            }
        }
    }
    panic!("{tool} is required for the real ffmpeg demo-film fixture but was not found");
}

fn scratch(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-demo-film-ffmpeg-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&base).expect("create the fixture directory");
    base
}

async fn run_ffmpeg(args: &[String]) {
    let tool = tool_binary("ffmpeg");
    let finished = process::run(&tool, args).await.expect("ffmpeg runs");
    assert!(finished.ok(), "ffmpeg: {}", finished.tail());
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// A 1920x1080 30 fps H.264 High yuv420p clip, two seconds long.
async fn make_clip(path: &Path) {
    run_ffmpeg(&[
        "-y".to_owned(),
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-i".to_owned(),
        "color=c=0x1e6fd9:s=1920x1080:d=2.0:r=30".to_owned(),
        "-c:v".to_owned(),
        "libx264".to_owned(),
        "-preset".to_owned(),
        "veryfast".to_owned(),
        "-crf".to_owned(),
        "23".to_owned(),
        "-pix_fmt".to_owned(),
        "yuv420p".to_owned(),
        "-profile:v".to_owned(),
        "high".to_owned(),
        "-frames:v".to_owned(),
        "60".to_owned(),
        path.display().to_string(),
    ])
    .await;
}

/// A solid-colour H.264 yuv420p clip, two seconds long at the given shape.
async fn make_solid_clip(path: &Path, colour: &str, width: u32, height: u32) {
    run_ffmpeg(&[
        "-y".to_owned(),
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-i".to_owned(),
        format!("color=c={colour}:s={width}x{height}:d=2.0:r=30"),
        "-c:v".to_owned(),
        "libx264".to_owned(),
        "-preset".to_owned(),
        "veryfast".to_owned(),
        "-crf".to_owned(),
        "23".to_owned(),
        "-pix_fmt".to_owned(),
        "yuv420p".to_owned(),
        "-frames:v".to_owned(),
        "60".to_owned(),
        path.display().to_string(),
    ])
    .await;
}

/// A two-second 440 Hz narration WAV, 48 kHz stereo 16-bit PCM.
async fn make_narration(path: &Path) {
    run_ffmpeg(&[
        "-y".to_owned(),
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-i".to_owned(),
        "sine=frequency=440:duration=2:sample_rate=48000".to_owned(),
        "-af".to_owned(),
        "volume=0.25".to_owned(),
        "-ac".to_owned(),
        "2".to_owned(),
        "-ar".to_owned(),
        "48000".to_owned(),
        "-c:a".to_owned(),
        "pcm_s16le".to_owned(),
        path.display().to_string(),
    ])
    .await;
}

fn sha256_hex(bytes: &[u8]) -> String {
    conveyor_actions::spec::sha256_hex(bytes)
}

/// The slide leg's `media.produce_video` job: a real ffmpeg colour clip at the job's declared
/// geometry, cadence and duration. The demo-film chain around it — `decks.animate`'s enqueue and
/// poll, the render plan, the timeline composition and master, captions and the mux — runs
/// through the real executors.
async fn render_slide_clip(params: &Value, out_dir: &Path) -> Result<(), String> {
    let width = params.get("width").and_then(Value::as_u64).unwrap_or(1920);
    let height = params.get("height").and_then(Value::as_u64).unwrap_or(1080);
    let fps = params.get("fps").and_then(Value::as_u64).unwrap_or(30);
    let duration_ms = params
        .get("duration_ms")
        .and_then(Value::as_u64)
        .unwrap_or(1000);
    let frames = ((duration_ms as f64 * fps as f64 / 1000.0).round() as u64).max(1);
    let seconds = frames as f64 / fps as f64;
    let output = out_dir.join("produce.mp4");
    let tool = tool_binary("ffmpeg");
    let finished = process::run(
        &tool,
        &[
            "-y".to_owned(),
            "-hide_banner".to_owned(),
            "-loglevel".to_owned(),
            "error".to_owned(),
            "-f".to_owned(),
            "lavfi".to_owned(),
            "-i".to_owned(),
            format!("color=c=0x14324f:s={width}x{height}:d={seconds:.6}:r={fps}"),
            "-c:v".to_owned(),
            "libx264".to_owned(),
            "-preset".to_owned(),
            "veryfast".to_owned(),
            "-crf".to_owned(),
            "20".to_owned(),
            "-pix_fmt".to_owned(),
            "yuv420p".to_owned(),
            "-profile:v".to_owned(),
            "high".to_owned(),
            "-frames:v".to_owned(),
            frames.to_string(),
            "-movflags".to_owned(),
            "+faststart".to_owned(),
            output.display().to_string(),
        ],
    )
    .await
    .map_err(|error| error.to_string())?;
    if !finished.ok() {
        return Err(format!("slide ffmpeg: {}", finished.tail()));
    }
    Ok(())
}

/// Run one queued media job through the real executor in `conveyor-media` and store its declared
/// outputs as runner artefacts.
async fn execute_media_job(
    runtime: &PgPool,
    super_pool: &PgPool,
    tenant: conveyor_domain::TenantId,
    tenant_id: Uuid,
    job_id: Uuid,
    kind: &str,
    payload: &Value,
) -> Result<(), String> {
    let work_root = std::env::temp_dir().join(format!("conveyor-demo-film-job-{job_id}"));
    let work_dir = work_root.join("work");
    let out_dir = work_root.join("out");
    std::fs::create_dir_all(work_dir.join("inputs")).map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&out_dir).map_err(|error| error.to_string())?;

    if let Some(inputs) = payload.get("inputs").and_then(Value::as_array) {
        for input in inputs {
            let name = input
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| "an input has no name".to_owned())?;
            let document_id = input
                .get("document_id")
                .and_then(Value::as_str)
                .and_then(|id| Uuid::parse_str(id).ok())
                .ok_or_else(|| format!("input {name} has no document id"))?;
            let mut tx = conveyor_store::begin_scoped(runtime, tenant)
                .await
                .map_err(|error| error.to_string())?;
            let loaded = conveyor_actions::documents::actions::fetch_bytes(
                &mut tx,
                tenant,
                document_id,
                "demo-film-test-worker",
            )
            .await
            .map_err(|error| format!("input {name}: {}", error.detail))?;
            let _ = tx.rollback().await;
            let leaf = name.strip_prefix("inputs/").unwrap_or(name);
            std::fs::write(work_dir.join("inputs").join(leaf), &loaded.bytes)
                .map_err(|error| format!("write input {name}: {error}"))?;
        }
    }

    let config = MediaConfig {
        service: "conveyor-demo-film-test".to_owned(),
        work_dir: work_dir.clone(),
        out_dir: out_dir.clone(),
    };
    let params = payload.get("params").cloned().unwrap_or(Value::Null);
    match kind {
        "media.render_timeline" => {
            conveyor_media::timeline::render_timeline(&params, &config)
                .await
                .map_err(|error| error.to_string())?;
        }
        "media.export_captions" => {
            conveyor_media::timeline::export_captions(&params, &config)
                .await
                .map_err(|error| error.to_string())?;
        }
        "media.mux_video" => {
            conveyor_media::ffmpeg::mux::mux(&params, &config)
                .await
                .map_err(|error| error.to_string())?;
        }
        "media.produce_video" => render_slide_clip(&params, &out_dir).await?,
        other => return Err(format!("unsupported media job kind {other}")),
    }

    let outputs = payload
        .get("outputs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let objects = conveyor_actions::integrations::objects::Objects::from_env()
        .ok_or_else(|| "the object store is unavailable".to_owned())?;
    let mut artefacts = Vec::new();
    for output in &outputs {
        let name = output
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| "a declared output has no name".to_owned())?;
        let content_type = output
            .get("content_type")
            .and_then(Value::as_str)
            .unwrap_or("application/octet-stream");
        let path = out_dir.join(name);
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("declared output {name} missing: {error}"))?;
        let sha256 = sha256_hex(&bytes);
        let key = format!("tenant/{tenant_id}/jobs/{job_id}/1/{name}");
        objects
            .put(&key, bytes.clone().into())
            .await
            .map_err(|error| format!("store output {name}: {error}"))?;
        artefacts.push((
            name.to_owned(),
            content_type.to_owned(),
            bytes.len() as i64,
            sha256,
            key,
        ));
    }

    let mut tx = super_pool
        .begin()
        .await
        .map_err(|error| error.to_string())?;
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status)
         VALUES ($1, $2, 1, 'media-test', 'test', 'test-job', '{}'::jsonb, 'succeeded')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(job_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| error.to_string())?;
    for (name, content_type, bytes, sha256, key) in artefacts {
        sqlx::query(
            "INSERT INTO runner_artefact
                 (tenant_id, run_id, name, sha256, bytes, content_type, object_key)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(tenant_id)
        .bind(run_id)
        .bind(&name)
        .bind(&sha256)
        .bind(bytes)
        .bind(&content_type)
        .bind(&key)
        .execute(&mut *tx)
        .await
        .map_err(|error| format!("store artefact row {name}: {error}"))?;
    }
    tx.commit().await.map_err(|error| error.to_string())?;
    let _ = std::fs::remove_dir_all(&work_root);
    Ok(())
}

/// A minimal media worker: every pending composed media job runs through the real executor and
/// finishes succeeded, or fails with the executor's own error text.
fn spawn_media_worker(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
) -> tokio::task::JoinHandle<()> {
    let super_pool = pg.super_pool.clone();
    let runtime = pg.runtime.clone();
    let tenant_id = tenant.as_uuid();
    tokio::spawn(async move {
        loop {
            let jobs: Vec<(Uuid, String, Value)> = match sqlx::query_as(
                "SELECT id, kind, payload
                   FROM job
                  WHERE tenant_id = $1
                    AND status = 'pending'
                    AND kind IN ('media.produce_video', 'media.render_timeline',
                                 'media.export_captions', 'media.mux_video')
                  ORDER BY created_at, id",
            )
            .bind(tenant_id)
            .fetch_all(&super_pool)
            .await
            {
                Ok(jobs) => jobs,
                Err(error) => {
                    eprintln!("demo-film worker: job read failed: {error}");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                }
            };
            for (job_id, kind, payload) in jobs {
                let outcome = execute_media_job(
                    &runtime,
                    &super_pool,
                    tenant,
                    tenant_id,
                    job_id,
                    &kind,
                    &payload,
                )
                .await;
                match outcome {
                    Ok(()) => {
                        let _ = sqlx::query(
                            "UPDATE job SET status = 'succeeded', last_error = NULL, updated_at = now()
                              WHERE id = $1",
                        )
                        .bind(job_id)
                        .execute(&super_pool)
                        .await;
                    }
                    Err(error) => {
                        let _ = sqlx::query(
                            "UPDATE job SET status = 'failed', last_error = $2, updated_at = now()
                              WHERE id = $1",
                        )
                        .bind(job_id)
                        .bind(&error)
                        .execute(&super_pool)
                        .await;
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
}

fn parse_rate(value: Option<&Value>) -> Option<f64> {
    let raw = match value? {
        Value::String(raw) => raw.as_str(),
        Value::Number(number) => return number.as_f64(),
        _ => return None,
    };
    match raw.trim().split_once('/') {
        Some((numerator, denominator)) => {
            let numerator: f64 = numerator.trim().parse().ok()?;
            let denominator: f64 = denominator.trim().parse().ok()?;
            if denominator == 0.0 {
                return None;
            }
            Some(numerator / denominator)
        }
        None => raw.trim().parse().ok(),
    }
}

async fn probe_bytes(dir: &Path, tag: &str, bytes: &[u8]) -> Value {
    let path = dir.join(format!("{tag}-probe.mp4"));
    std::fs::write(&path, bytes).expect("write the probed film");
    let path_text = path.display().to_string();
    let args = strings(&[
        "-v",
        "error",
        "-print_format",
        "json",
        "-show_format",
        "-show_streams",
        &path_text,
    ]);
    let tool = tool_binary("ffprobe");
    let finished = process::run(&tool, &args).await.expect("ffprobe runs");
    assert!(finished.ok(), "ffprobe: {}", finished.tail());
    serde_json::from_slice(&finished.stdout).expect("ffprobe emits JSON")
}

/// Measure a film's integrated loudness and true peak through ffmpeg's loudnorm meter.
async fn measure_loudness(film: &Path) -> (f64, f64) {
    let tool = tool_binary("ffmpeg");
    let args = strings(&[
        "-hide_banner",
        "-nostats",
        "-i",
        &film.display().to_string(),
        "-map",
        "0:a:0",
        "-af",
        "loudnorm=I=-14:TP=-1:LRA=11:print_format=json",
        "-f",
        "null",
        "-",
    ]);
    let finished = process::run(&tool, &args)
        .await
        .expect("ffmpeg loudness runs");
    assert!(finished.ok(), "ffmpeg loudness: {}", finished.tail());
    let stderr = finished.stderr.as_str();
    let start = stderr.rfind('{').expect("loudnorm JSON block");
    let end = stderr.rfind('}').expect("loudnorm JSON close");
    let value: Value = serde_json::from_str(&stderr[start..=end]).expect("loudnorm JSON");
    let number = |key: &str| -> f64 {
        value
            .get(key)
            .and_then(|value| {
                value
                    .as_f64()
                    .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
            })
            .unwrap_or_else(|| panic!("{key} in {value}"))
    };
    (number("input_i"), number("input_tp"))
}

/// Decode one RGB frame at `at_seconds`.
async fn frame_rgb(film: &Path, at_seconds: f64) -> Vec<u8> {
    let tool = tool_binary("ffmpeg");
    let at = format!("{at_seconds}");
    let film_text = film.display().to_string();
    let args = strings(&[
        "-hide_banner",
        "-loglevel",
        "error",
        "-ss",
        &at,
        "-i",
        &film_text,
        "-frames:v",
        "1",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-",
    ]);
    let finished = process::run(&tool, &args)
        .await
        .expect("ffmpeg frame extraction runs");
    assert!(
        finished.ok(),
        "ffmpeg frame extraction: {}",
        finished.tail()
    );
    finished.stdout
}

/// The pixels of a frame that differ from its top-left background pixel by more than a
/// compression-noise threshold — the burned-in caption's pixels on a solid-colour fixture.
fn non_background_pixels(rgb: &[u8]) -> usize {
    let Some(background) = rgb.get(..3) else {
        return 0;
    };
    rgb.as_chunks::<3>()
        .0
        .iter()
        .filter(|pixel| {
            pixel
                .iter()
                .zip(background.iter())
                .any(|(channel, base)| channel.abs_diff(*base) > 30)
        })
        .count()
}

// @verify=DI-4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_ffmpeg_demo_film_matches_acceptance_shape() {
    let _serial = SERIAL.lock().await;
    let dir = scratch("e2e");
    let clip_path = dir.join("clip.mp4");
    let narration_path = dir.join("narration.wav");
    make_clip(&clip_path).await;
    make_narration(&narration_path).await;
    let clip_bytes = std::fs::read(&clip_path).expect("read the clip fixture");
    let narration_bytes = std::fs::read(&narration_path).expect("read the narration fixture");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let clip_id = upload(&running, "recorded clip", "video/mp4", &clip_bytes).await;
    let narration_id = upload(&running, "narration", "audio/wav", &narration_bytes).await;

    let worker = spawn_media_worker(&pg, seeded.tenant);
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
                        "narration": {"audio_document": narration_id},
                        "captions": "Welcome to the demo",
                        "marks": [{"key": "intro", "at_seconds": 1.0}],
                    },
                    {
                        "kind": "clip",
                        "source": clip_id,
                        "seconds": 2.0,
                        "narration": {"audio_document": narration_id},
                        "captions": "The screen walkthrough",
                        "marks": [{"key": "screen", "at_seconds": 1.0}],
                    },
                ],
                "deck": {
                    "title": "Demo film deck",
                    "slides": [{"layout": "title", "title": "Demo film"}],
                },
                "output": {
                    "width": 1920,
                    "height": 1080,
                    "fps": 30,
                    "subtitle_language": "nld",
                },
            }),
        ),
    )
    .await;
    worker.abort();
    let outcome = outcome.expect("produce.demo_film completes");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let output = &outcome.body["output"];
    let film_id = output["film_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or_else(|| panic!("the film document id: {}", outcome.body));
    let expected_duration = output["duration_s"]
        .as_f64()
        .unwrap_or_else(|| panic!("the film duration: {}", outcome.body));
    assert!(
        (expected_duration - 4.0).abs() < 0.01,
        "the chapter sum is 4.0 s, got {expected_duration}: {}",
        outcome.body
    );

    // The film is asserted directly through ffprobe against the acceptance shape.
    let film_bytes = document_bytes(&pg, seeded.tenant, film_id).await;
    let probe = probe_bytes(&dir, "film", &film_bytes).await;
    let streams = probe["streams"].as_array().expect("ffprobe streams");
    let video = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("video"))
        .unwrap_or_else(|| panic!("a video stream: {probe}"));
    assert_eq!(video["codec_name"], json!("h264"), "{probe}");
    assert_eq!(video["profile"], json!("High"), "{probe}");
    assert_eq!(video["pix_fmt"], json!("yuv420p"), "{probe}");
    let width = video["width"].as_u64().expect("video width");
    let height = video["height"].as_u64().expect("video height");
    assert_eq!((width, height), (1920, 1080), "{probe}");
    assert_eq!(width * 9, height * 16, "the picture is 16:9: {probe}");
    if let Some(display) = video.get("display_aspect_ratio").and_then(Value::as_str) {
        assert_eq!(display, "16:9", "{probe}");
    }
    let fps = parse_rate(video.get("avg_frame_rate"))
        .or_else(|| parse_rate(video.get("r_frame_rate")))
        .unwrap_or_else(|| panic!("a frame rate: {probe}"));
    assert!((fps - 30.0).abs() < 0.01, "30 fps, got {fps}: {probe}");

    let audio = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("audio"))
        .unwrap_or_else(|| panic!("an audio stream: {probe}"));
    assert_eq!(audio["codec_name"], json!("aac"), "{probe}");
    assert_eq!(audio["sample_rate"], json!("48000"), "{probe}");
    assert_eq!(audio["channels"], json!(2), "{probe}");

    let subtitle = streams
        .iter()
        .find(|stream| {
            stream["codec_type"] == json!("subtitle") && stream["codec_name"] == json!("mov_text")
        })
        .unwrap_or_else(|| panic!("a mov_text subtitle stream: {probe}"));
    assert_eq!(subtitle["codec_name"], json!("mov_text"));

    let actual_duration: f64 = probe["format"]["duration"]
        .as_str()
        .expect("the container duration")
        .parse()
        .expect("a numeric duration");
    assert!(
        (actual_duration - expected_duration).abs() <= 1.0 / 30.0 + 1e-6,
        "the film lasts {actual_duration} s, expected {expected_duration} s ±1 frame: {probe}"
    );

    // The verify-recording action probes the stored film itself and stores a passing report.
    let captions_document_id = output["captions_srt_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("the srt caption document id: {}", outcome.body))
        .to_owned();
    let marks_document_id = output["marks_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("the marks document id: {}", outcome.body))
        .to_owned();
    let deck_document_id = output["deck_pptx_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("the deck pptx document id: {}", outcome.body))
        .to_owned();
    let verify_input = json!({
        "film_document": film_id.to_string(),
        "captions_document": captions_document_id,
        "marks_document": marks_document_id,
        "deck_document": deck_document_id,
        "expected_marks": [
            {"key": "intro", "at_seconds": 1.0},
            {"key": "screen", "at_seconds": 3.0}
        ],
        "expected_duration_seconds": expected_duration
    });
    let (status, body) = running
        .invoke(VERIFY_ACTION, TOKEN, verify_input, None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["verdict"], json!("pass"), "{body}");
    assert_eq!(body["output"]["findings"], json!([]), "{body}");
    assert_eq!(body["output"]["probe_source"], json!("ffprobe"), "{body}");
    let report_id = body["output"]["report_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or_else(|| panic!("report document id in {body}"));
    let report_bytes = document_bytes(&pg, seeded.tenant, report_id).await;
    let report: Value = serde_json::from_slice(&report_bytes).expect("the report is JSON");
    assert_eq!(report["verdict"], json!("pass"), "{report}");
    assert_eq!(report["findings"], json!([]), "{report}");
    assert_eq!(report["probe_source"], json!("ffprobe"), "{report}");
    assert_eq!(report["shape"]["width"], json!(1920), "{report}");
    assert_eq!(report["shape"]["height"], json!(1080), "{report}");
    assert_eq!(report["shape"]["video_profile"], json!("High"), "{report}");
    assert_eq!(
        report["shape"]["subtitle_codec"],
        json!("mov_text"),
        "{report}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// DI-5.4 real ffmpeg leg: `produce.demo_film` with burn-in captions and a custom loudness target
/// renders captions into the picture through the timeline executor, produces no separate
/// subtitle stream, and masters the audio to the requested contract. The tagged payload/plan
/// test for DI-5.4 is `crates/actions/tests/demo_film.rs::caption_mode_and_loudness_contract`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_ffmpeg_demo_film_burn_in_and_custom_loudness() {
    let _serial = SERIAL.lock().await;
    let dir = scratch("burnin");
    let clip_path = dir.join("clip.mp4");
    let narration_path = dir.join("narration.wav");
    make_clip(&clip_path).await;
    make_narration(&narration_path).await;
    let clip_bytes = std::fs::read(&clip_path).expect("read the clip fixture");
    let narration_bytes = std::fs::read(&narration_path).expect("read the narration fixture");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let clip_id = upload(&running, "recorded clip", "video/mp4", &clip_bytes).await;
    let narration_id = upload(&running, "narration", "audio/wav", &narration_bytes).await;

    let worker = spawn_media_worker(&pg, seeded.tenant);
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
                        "narration": {"audio_document": narration_id},
                        "captions": "Burned caption",
                        "marks": [{"key": "intro", "at_seconds": 1.0}],
                    },
                    {
                        "kind": "clip",
                        "source": clip_id,
                        "seconds": 2.0,
                        "narration": {"audio_document": narration_id},
                        "captions": "Second caption",
                        "marks": [{"key": "screen", "at_seconds": 1.0}],
                    },
                ],
                "deck": {
                    "title": "Burn-in deck",
                    "slides": [{"layout": "title", "title": "Burn-in"}],
                },
                "output": {
                    "width": 1920,
                    "height": 1080,
                    "fps": 30,
                    "caption_mode": "burn_in",
                    "loudness_lufs": -16.0,
                    "true_peak_db": -2.0,
                },
            }),
        ),
    )
    .await;
    worker.abort();
    let outcome = outcome.expect("produce.demo_film completes with burn-in captions");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let output = &outcome.body["output"];
    let film_id = output["film_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or_else(|| panic!("the film document id: {}", outcome.body));
    let expected_duration = output["duration_s"]
        .as_f64()
        .unwrap_or_else(|| panic!("the film duration: {}", outcome.body));
    assert!(
        (expected_duration - 4.0).abs() < 0.01,
        "the chapter sum is 4.0 s, got {expected_duration}: {}",
        outcome.body
    );
    let film_bytes = document_bytes(&pg, seeded.tenant, film_id).await;
    let probe = probe_bytes(&dir, "burnin", &film_bytes).await;
    let streams = probe["streams"].as_array().expect("ffprobe streams");
    let video = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("video"))
        .unwrap_or_else(|| panic!("a video stream: {probe}"));
    assert_eq!(video["codec_name"], json!("h264"), "{probe}");
    assert_eq!(video["profile"], json!("High"), "{probe}");
    assert_eq!(video["pix_fmt"], json!("yuv420p"), "{probe}");
    assert_eq!(
        (video["width"].as_u64(), video["height"].as_u64()),
        (Some(1920), Some(1080)),
        "{probe}"
    );
    let audio = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("audio"))
        .unwrap_or_else(|| panic!("an audio stream: {probe}"));
    assert_eq!(audio["codec_name"], json!("aac"), "{probe}");
    assert_eq!(audio["sample_rate"], json!("48000"), "{probe}");
    assert_eq!(audio["channels"], json!(2), "{probe}");
    assert!(
        !streams
            .iter()
            .any(|stream| stream["codec_type"] == json!("subtitle")),
        "burn-in captions leave no separate subtitle stream: {probe}"
    );

    let film_path = dir.join("burnin-film.mp4");
    std::fs::write(&film_path, &film_bytes).expect("write the film for frame decode");
    let frame = frame_rgb(&film_path, 1.0).await;
    assert_eq!(frame.len(), 1920 * 1080 * 3, "one full RGB frame");
    let caption_pixels = non_background_pixels(&frame);
    assert!(
        caption_pixels > 500,
        "burn-in captions draw text pixels into the picture: {caption_pixels} differing pixels"
    );

    let (integrated, true_peak) = measure_loudness(&film_path).await;
    assert!(
        (integrated - (-16.0)).abs() <= 0.5,
        "the master measures {integrated} LUFS against the -16.0 LUFS target ±0.5"
    );
    assert!(
        true_peak <= -2.0,
        "the master's true peak {true_peak} dBTP stays at or below the -2.0 dBTP ceiling"
    );

    // The verifier accepts the burn-in film: `caption_mode: "burn_in"` does not require a
    // subtitle stream, and with no supplied probe_evidence the action probes the stored film.
    let verify_input = json!({
        "film_document": film_id.to_string(),
        "expected_duration_seconds": expected_duration,
        "caption_mode": "burn_in"
    });
    let (status, body) = running
        .invoke(VERIFY_ACTION, TOKEN, verify_input, None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["verdict"], json!("pass"), "{body}");
    assert_eq!(body["output"]["findings"], json!([]), "{body}");
    assert_eq!(body["output"]["probe_source"], json!("ffprobe"), "{body}");
    assert_eq!(
        body["output"]["shape"]["subtitle_codec"],
        Value::Null,
        "the burn-in film has no subtitle stream: {body}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// FILM-X.3 — a real ffmpeg demo film fading from a blue chapter to a red chapter lasts
/// d1 + d2 - 0.5 s, blends the transition's midpoint frame, keeps H.264 + AAC streams, and shifts
/// marks and captions onto the overlapped timeline.
// @verify=FILM-X.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_ffmpeg_demo_film_transition_shortens_duration_and_blends() {
    let _serial = SERIAL.lock().await;
    let dir = scratch("transition");
    let blue_path = dir.join("blue.mp4");
    let red_path = dir.join("red.mp4");
    let narration_path = dir.join("narration.wav");
    make_solid_clip(&blue_path, "0x1e6fd9", 640, 360).await;
    make_solid_clip(&red_path, "0xd94a1e", 640, 360).await;
    make_narration(&narration_path).await;
    let blue_bytes = std::fs::read(&blue_path).expect("read the blue clip fixture");
    let red_bytes = std::fs::read(&red_path).expect("read the red clip fixture");
    let narration_bytes = std::fs::read(&narration_path).expect("read the narration fixture");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let blue_id = upload(&running, "blue clip", "video/mp4", &blue_bytes).await;
    let red_id = upload(&running, "red clip", "video/mp4", &red_bytes).await;
    let narration_id = upload(&running, "narration", "audio/wav", &narration_bytes).await;

    let worker = spawn_media_worker(&pg, seeded.tenant);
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
                        "source": blue_id,
                        "seconds": 2.0,
                        "narration": {"audio_document": narration_id},
                        "captions": "Blue chapter",
                        "marks": [{"key": "blue", "at_seconds": 1.0}],
                    },
                    {
                        "kind": "clip",
                        "source": red_id,
                        "seconds": 2.0,
                        "transition": "fade",
                        "narration": {"audio_document": narration_id},
                        "captions": "Red chapter",
                        "marks": [{"key": "red", "at_seconds": 0.5}],
                    },
                ],
                "output": {"width": 640, "height": 360, "fps": 30},
            }),
        ),
    )
    .await;
    worker.abort();
    let outcome = outcome.expect("produce.demo_film completes with a fade transition");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let output = &outcome.body["output"];
    let expected_duration = output["duration_s"]
        .as_f64()
        .unwrap_or_else(|| panic!("the film duration: {}", outcome.body));
    assert!(
        (expected_duration - 3.5).abs() < 0.01,
        "two 2 s chapters with a 0.5 s fade last 3.5 s, got {expected_duration}: {}",
        outcome.body
    );
    // Marks shift with the overlap: chapter 1 starts at 1.5 s, so its +0.5 s mark lands at 2.0 s.
    let marks = output["marks"].as_array().expect("marks");
    assert_eq!(marks.len(), 2, "{marks:?}");
    assert_eq!(marks[0]["key"], json!("blue"));
    assert!(
        (marks[0]["at_seconds"].as_f64().unwrap() - 1.0).abs() < 0.01,
        "{marks:?}"
    );
    assert_eq!(marks[1]["key"], json!("red"));
    assert!(
        (marks[1]["at_seconds"].as_f64().unwrap() - 2.0).abs() < 0.01,
        "{marks:?}"
    );

    let film_id = output["film_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or_else(|| panic!("the film document id: {}", outcome.body));
    let film_bytes = document_bytes(&pg, seeded.tenant, film_id).await;
    let probe = probe_bytes(&dir, "transition", &film_bytes).await;
    let streams = probe["streams"].as_array().expect("ffprobe streams");
    let video = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("video"))
        .unwrap_or_else(|| panic!("a video stream: {probe}"));
    assert_eq!(video["codec_name"], json!("h264"), "{probe}");
    let audio = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("audio"))
        .unwrap_or_else(|| panic!("an audio stream: {probe}"));
    assert_eq!(audio["codec_name"], json!("aac"), "{probe}");
    assert_eq!(audio["sample_rate"], json!("48000"), "{probe}");
    assert_eq!(audio["channels"], json!(2), "{probe}");
    let actual_duration: f64 = probe["format"]["duration"]
        .as_str()
        .expect("the container duration")
        .parse()
        .expect("a numeric duration");
    assert!(
        (actual_duration - expected_duration).abs() <= 1.0 / 30.0 + 1e-6,
        "the film lasts {actual_duration} s, expected {expected_duration} s ±1 frame: {probe}"
    );

    // The midpoint of the [1.5, 2.0] s fade blends the blue and red chapters.
    let film_path = dir.join("transition-film.mp4");
    std::fs::write(&film_path, &film_bytes).expect("write the film for frame decode");
    let first = frame_rgb(&film_path, 0.5).await;
    let second = frame_rgb(&film_path, 3.0).await;
    let midpoint = frame_rgb(&film_path, 1.75).await;
    let center = |rgb: &[u8]| -> [u8; 3] {
        let offset = ((360 / 2) * 640 + (640 / 2)) * 3;
        [rgb[offset], rgb[offset + 1], rgb[offset + 2]]
    };
    let first = center(&first);
    let second = center(&second);
    let midpoint = center(&midpoint);
    eprintln!("transition pixels: first {first:?}, midpoint {midpoint:?}, second {second:?}");
    assert!(
        first[2] > 140 && first[0] < 110,
        "the first chapter is blue: {first:?}"
    );
    assert!(
        second[0] > 140 && second[2] < 110,
        "the second chapter is red: {second:?}"
    );
    assert!(
        midpoint[0] > 60 && midpoint[2] > 60,
        "the fade midpoint blends both chapters: {midpoint:?}"
    );

    // The SRT sidecar: chapter 0's cue ends where the fade begins (1.5 s); chapter 1 runs to 3.5 s.
    let srt_id = output["captions_srt_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or_else(|| panic!("the srt caption document id: {}", outcome.body));
    let srt = String::from_utf8(document_bytes(&pg, seeded.tenant, srt_id).await)
        .expect("the SRT sidecar is UTF-8");
    assert!(
        srt.contains("00:00:00,000 --> 00:00:01,500"),
        "the first cue ends at the transition start: {srt}"
    );
    assert!(
        srt.contains("00:00:01,500 --> 00:00:03,500"),
        "the second cue starts at the overlapped chapter start: {srt}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
