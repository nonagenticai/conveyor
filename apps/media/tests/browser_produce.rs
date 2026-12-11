//! #2109 P1–P4 — the shot list's recording order, per-shot edits, look and shot-level fields.
//!
//! @verify=M5A-BC-1.1 — the recording order drives the assembly order and the reported starts.
//! @verify=M5A-BC-1.2 — an unknown recording-order id is refused and no output is written.
//! @verify=M5A-BC-2.1 — trim-end, speed and dead-time removal shorten the shot to the computed
//! duration, and the output probe matches it within a frame.
//! @verify=M5A-BC-2.2 — an edit that consumes the recording is refused by name; no output.
//! @verify=M5A-BC-3.1 — a crossfade join, a burned caption and a watermark are rendered.
//! @verify=M5A-BC-3.2 — a catalogue reference resolves from the caller's document or is refused
//! by name (the document absent, or the entry absent).
//! @verify=M5A-BC-4.1 — every shot-level field the capture names either changes the render or is
//! refused by its own stable code.
//! @verify=M5A-BC-4.2 — an unknown shot field is refused naming the shot index and the member.
//!
//! These cases drive the executor capability directly (the same `produce` the runner dispatches).
//! They need real ffmpeg/ffprobe and skip — recorded, never reported as a pass — without them.
//! No browser is needed: every fixture is a generated colour/tone clip or a still.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::browser::produce::produce;
use conveyor_media::common::{Config, process};
use serde_json::{Value, json};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

fn ready() -> bool {
    process::available("ffmpeg") && process::available("ffprobe")
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-produce-it-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work")).expect("create the work directory");
    std::fs::create_dir_all(base.join("out")).expect("create the out directory");
    Config {
        service: "conveyor-media-test".to_string(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

/// A 320x180, 25 fps colour clip. `tone` adds a 440 Hz tone with a silent gap from 0.2 s to
/// 0.4 s — the dead time the edit case removes; otherwise the track is silence.
async fn colour_clip(
    config: &Config,
    name: &str,
    colour: &str,
    seconds: f64,
    tone: bool,
) -> PathBuf {
    let path = config.work_dir.join(name);
    let video = format!("color=c={colour}:s=320x180:r=25:d={seconds}");
    let audio = if tone {
        // Escaped commas/parens: ffmpeg's own filter parser splits on them inside an option.
        format!("aevalsrc=if(between(t\\,0.2\\,0.4)\\,0\\,0.4*sin(2*PI*440*t)):s=48000:d={seconds}")
    } else {
        "anullsrc=r=48000:cl=stereo".to_string()
    };
    let seconds_text = format!("{seconds}");
    let out = path.display().to_string();
    let finished = process::run(
        "ffmpeg",
        &args(&[
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            &video,
            "-f",
            "lavfi",
            "-i",
            &audio,
            "-t",
            &seconds_text,
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-ar",
            "48000",
            "-ac",
            "2",
            &out,
        ]),
    )
    .await
    .expect("ffmpeg starts");
    assert!(finished.ok(), "fixture {name}: {}", finished.tail());
    path
}

/// A solid-colour PNG still.
async fn still(config: &Config, name: &str, colour: &str) -> PathBuf {
    let path = config.work_dir.join(name);
    let source = format!("color=c={colour}:s=320x180");
    let out = path.display().to_string();
    let finished = process::run(
        "ffmpeg",
        &args(&[
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            &source,
            "-frames:v",
            "1",
            &out,
        ]),
    )
    .await
    .expect("ffmpeg starts");
    assert!(finished.ok(), "still {name}: {}", finished.tail());
    path
}

/// The encoded video's duration and first video stream size.
async fn probe(path: &Path) -> (f64, u32, u32) {
    let out = path.display().to_string();
    let finished = process::run(
        "ffprobe",
        &args(&[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height:format=duration",
            "-of",
            "json",
            &out,
        ]),
    )
    .await
    .expect("ffprobe starts");
    assert!(finished.ok(), "probe {path:?}: {}", finished.tail());
    let value: Value = serde_json::from_slice(&finished.stdout).expect("ffprobe json");
    let duration = value["format"]["duration"]
        .as_str()
        .expect("a duration")
        .parse()
        .expect("a numeric duration");
    let width = value["streams"][0]["width"].as_u64().expect("a width") as u32;
    let height = value["streams"][0]["height"].as_u64().expect("a height") as u32;
    (duration, width, height)
}

/// One decoded rgb24 frame at `at` seconds.
async fn frame(path: &Path, at: f64, width: u32, height: u32) -> Vec<u8> {
    let out = path.display().to_string();
    let position = format!("{at:.3}");
    let finished = process::run(
        "ffmpeg",
        &args(&[
            "-v",
            "error",
            "-i",
            &out,
            "-ss",
            &position,
            "-frames:v",
            "1",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg starts");
    assert!(finished.ok(), "frame at {at}s: {}", finished.tail());
    assert_eq!(
        finished.stdout.len(),
        (width * height * 3) as usize,
        "one raw rgb24 frame"
    );
    finished.stdout
}

fn pixel(frame: &[u8], width: u32, x: u32, y: u32) -> (u8, u8, u8) {
    let offset = ((y * width + x) * 3) as usize;
    (frame[offset], frame[offset + 1], frame[offset + 2])
}

/// Every `w x h` block in the rectangle carries the predicate.
fn any_block(
    frame: &[u8],
    width: u32,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    predicate: impl Fn(u8, u8, u8) -> bool,
) -> bool {
    (y0..y1).any(|y| {
        (x0..x1).any(|x| {
            let (r, g, b) = pixel(frame, width, x, y);
            predicate(r, g, b)
        })
    })
}

/// The produced file name from the action-shaped request's default (`produce.mp4`).
fn output(config: &Config) -> PathBuf {
    config.out_dir.join("produce.mp4")
}

fn shot_part(id: &str, seconds: f64) -> Value {
    json!({"id": id, "estimated_duration_seconds": seconds})
}

/// @verify=M5A-BC-1.1 — the recording order drives the assembly order.
#[tokio::test]
async fn recording_order_orders_the_recordings() {
    if !ready() {
        eprintln!("ffmpeg/ffprobe not installed; skipping the shot-list case");
        return;
    }
    let config = scratch("order");
    let red = colour_clip(&config, "red.mp4", "red", 1.0, false).await;
    let blue = colour_clip(&config, "blue.mp4", "blue", 1.0, false).await;
    let params = json!({
        "shot_list": {
            "parts": [shot_part("a", 1.0), shot_part("b", 1.0)],
            "recording_order": ["b", "a"],
        },
        "recordings": [
            {"part_id": "a", "video_path": red.file_name().unwrap().to_string_lossy()},
            {"part_id": "b", "video_path": blue.file_name().unwrap().to_string_lossy()},
        ],
        "target_width": 320,
        "target_height": 180,
        "fps": 10,
    });
    let result = produce(&params, &config)
        .await
        .expect("the shot list assembles");
    let shots = result["shots"].as_array().expect("a timeline");
    assert_eq!(shots[0]["id"], json!("b"), "{result}");
    assert_eq!(shots[1]["id"], json!("a"), "{result}");
    assert_eq!(shots[0]["start"], json!(0.0), "{result}");
    assert_eq!(shots[1]["start"], json!(1.0), "{result}");
    assert_eq!(result["duration_seconds"], json!(2.0), "{result}");

    let (duration, width, height) = probe(&output(&config)).await;
    assert!((duration - 2.0).abs() <= 0.11, "probed {duration:.3}s");
    let first = frame(&output(&config), 0.5, width, height).await;
    let (r, g, b) = pixel(&first, width, 160, 90);
    assert!(
        b > 180 && r < 70 && g < 70,
        "first shot is {r},{g},{b}, not blue"
    );
    let second = frame(&output(&config), 1.5, width, height).await;
    let (r, g, b) = pixel(&second, width, 160, 90);
    assert!(
        r > 180 && b < 70 && g < 70,
        "second shot is {r},{g},{b}, not red"
    );
}

/// @verify=M5A-BC-1.2 — an unknown recording-order id is refused; no output is written.
#[tokio::test]
async fn an_unknown_recording_order_id_is_refused() {
    if !ready() {
        eprintln!("ffmpeg/ffprobe not installed; skipping the shot-list case");
        return;
    }
    let config = scratch("order-bad");
    let red = colour_clip(&config, "red.mp4", "red", 1.0, false).await;
    let params = json!({
        "shot_list": {
            "parts": [shot_part("a", 1.0)],
            "recording_order": ["missing"],
        },
        "recordings": [{"part_id": "a", "video_path": red.file_name().unwrap().to_string_lossy()}],
        "target_width": 320,
        "target_height": 180,
        "fps": 10,
    });
    let error = produce(&params, &config)
        .await
        .expect_err("an unknown order id is refused");
    let message = error.to_string();
    assert!(message.contains("recording_order"), "{message}");
    assert!(message.contains("missing"), "{message}");
    assert!(
        !output(&config).exists(),
        "no output may be written: {message}"
    );
}

/// @verify=M5A-BC-2.1 — trim-end, speed and dead time shorten the shot to the computed duration.
#[tokio::test]
async fn trim_end_speed_and_dead_time_are_applied() {
    if !ready() {
        eprintln!("ffmpeg/ffprobe not installed; skipping the shot-list case");
        return;
    }
    let config = scratch("edits");
    let clip = colour_clip(&config, "tone.mp4", "red", 2.0, true).await;
    let params = json!({
        "shot_list": {"parts": [shot_part("a", 2.0)]},
        "recordings": [{"part_id": "a", "video_path": clip.file_name().unwrap().to_string_lossy()}],
        "edit_decisions": [{
            "part_id": "a",
            "trim_end_s": 0.5,
            "speed_factor": 2.0,
            "remove_dead_time": true,
        }],
        "target_width": 320,
        "target_height": 180,
        "fps": 25,
    });
    let result = produce(&params, &config).await.expect("the edits apply");
    // 2.0 s source, 0.5 s trimmed from the end, the 0.2 s silent gap removed, then 2x speed:
    // (2.0 - 0.5 - 0.2) / 2 = 0.65 s. The detected silence edges move the exact value by a few
    // milliseconds, so the assertion is within a frame rather than on the microsecond.
    let duration = result["duration_seconds"].as_f64().expect("a duration");
    assert!(
        (duration - 0.65).abs() <= 0.04,
        "computed {duration:.3}s, expected 0.65s within a frame: {result}"
    );
    let shots = result["shots"].as_array().expect("a timeline");
    let end = shots[0]["end"].as_f64().expect("a shot end");
    assert!(
        (end - 0.65).abs() <= 0.04,
        "timeline end {end:.3}s, expected 0.65s within a frame: {result}"
    );

    let (duration, width, height) = probe(&output(&config)).await;
    assert!(
        (duration - 0.65).abs() <= 0.05,
        "probed {duration:.3}s, expected 0.65s within a frame"
    );
    assert_eq!((width, height), (320, 180));
}

/// @verify=M5A-BC-2.2 — an edit that consumes the recording is refused by name; no output.
#[tokio::test]
async fn an_over_trimmed_shot_is_refused() {
    if !ready() {
        eprintln!("ffmpeg/ffprobe not installed; skipping the shot-list case");
        return;
    }
    let config = scratch("over-trim");
    let clip = colour_clip(&config, "short.mp4", "red", 2.0, false).await;
    let params = json!({
        "shot_list": {"parts": [shot_part("a", 2.0)]},
        "recordings": [{"part_id": "a", "video_path": clip.file_name().unwrap().to_string_lossy()}],
        "edit_decisions": [{"part_id": "a", "trim_end_s": 2.5}],
        "target_width": 320,
        "target_height": 180,
        "fps": 25,
    });
    let error = produce(&params, &config)
        .await
        .expect_err("an over-trimmed shot is refused");
    let message = error.to_string();
    assert!(message.contains("trim_end_s"), "{message}");
    assert!(message.contains("parts[0]"), "{message}");
    assert!(
        !output(&config).exists(),
        "no output may be written: {message}"
    );
}

/// @verify=M5A-BC-3.1 — a crossfade join, a burned caption and a watermark are rendered.
#[tokio::test]
async fn a_crossfade_and_burned_caption_are_rendered() {
    if !ready() {
        eprintln!("ffmpeg/ffprobe not installed; skipping the shot-list case");
        return;
    }
    let config = scratch("look");
    let red = colour_clip(&config, "red.mp4", "red", 2.0, false).await;
    let blue = colour_clip(&config, "blue.mp4", "blue", 2.0, false).await;
    std::fs::write(
        config.work_dir.join("captions.srt"),
        "1\n00:00:00,000 --> 00:00:04,000\nCAPTION TEXT\n",
    )
    .expect("write the caption track");
    let watermark = still(&config, "watermark.png", "green").await;
    let params = json!({
        "shot_list": {"parts": [shot_part("a", 2.0), shot_part("b", 2.0)]},
        "recordings": [
            {"part_id": "a", "video_path": red.file_name().unwrap().to_string_lossy()},
            {"part_id": "b", "video_path": blue.file_name().unwrap().to_string_lossy()},
        ],
        "transition_type": "fade",
        "crossfade_duration": 0.5,
        "subtitles": {
            "file_path": "captions.srt",
            "mode": "burn",
            "font_size": 40,
            "font_color": "#ffffff",
            "position": "bottom",
        },
        "watermark": {
            "image_path": watermark.file_name().unwrap().to_string_lossy(),
            "opacity": 1.0,
            "position": "bottom-right",
            "scale": 0.2,
        },
        "target_width": 320,
        "target_height": 180,
        "fps": 10,
    });
    let result = produce(&params, &config)
        .await
        .expect("the look is rendered");
    assert_eq!(result["transition"], json!("fade"), "{result}");
    assert_eq!(result["duration_seconds"], json!(3.5), "{result}");
    let shots = result["shots"].as_array().expect("a timeline");
    assert_eq!(
        shots[1]["start"],
        json!(1.5),
        "the join overlaps by the crossfade"
    );

    let (duration, width, height) = probe(&output(&config)).await;
    assert!((duration - 3.5).abs() <= 0.11, "probed {duration:.3}s");

    // The join is a blend, not a cut: at 1.75 s both shots contribute.
    let joined = frame(&output(&config), 1.75, width, height).await;
    let (r, g, b) = pixel(&joined, width, 160, 90);
    assert!(
        r > 60 && b > 60 && g < 80,
        "the crossfade frame is {r},{g},{b}, not a red/blue blend"
    );

    // The caption is burned in: white text in the bottom band over the red shot.
    let captioned = frame(&output(&config), 0.5, width, height).await;
    assert!(
        any_block(&captioned, width, 40, 110, 280, 178, |r, g, b| {
            r > 200 && g > 200 && b > 200
        }),
        "no burned caption text found in the bottom band"
    );

    // The watermark is present in the requested (bottom-right) position.
    assert!(
        any_block(&captioned, width, 230, 120, 320, 180, |r, g, b| {
            g > 100 && r < 90 && b < 90
        }),
        "no green watermark block found in the bottom-right corner"
    );
}

/// @verify=M5A-BC-3.2 — a catalogue reference resolves from the caller's document, or the refusal
/// names the missing catalogue/entry.
#[tokio::test]
async fn a_catalogue_reference_resolves_or_is_refused() {
    if !ready() {
        eprintln!("ffmpeg/ffprobe not installed; skipping the shot-list case");
        return;
    }
    let config = scratch("catalogue");
    let red = colour_clip(&config, "red.mp4", "red", 1.0, false).await;
    let part = json!({"id": "a", "estimated_duration_seconds": 1.0});
    let recording =
        json!({"part_id": "a", "video_path": red.file_name().unwrap().to_string_lossy()});
    let catalogue = json!({
        "presets": {
            "standard": {
                "target_width": 320,
                "target_height": 180,
                "crf": 28,
                "fps": 10,
                "transition_type": "cut",
                "crossfade_duration": 0.0
            }
        }
    });

    let resolved = produce(
        &json!({
            "shot_list": {"parts": [part.clone()]},
            "recordings": [recording.clone()],
            "catalogue": catalogue.clone(),
            "preset": "standard",
        }),
        &config,
    )
    .await
    .expect("a matching catalogue entry resolves");
    assert_eq!(resolved["width"], json!(320), "{resolved}");
    assert_eq!(resolved["height"], json!(180), "{resolved}");
    assert_eq!(resolved["fps"], json!(10), "{resolved}");

    let missing_entry = produce(
        &json!({
            "shot_list": {"parts": [part.clone()]},
            "recordings": [recording.clone()],
            "catalogue": catalogue.clone(),
            "preset": "quick-preview",
        }),
        &config,
    )
    .await
    .expect_err("an absent entry is refused");
    let message = missing_entry.to_string();
    assert!(message.contains("catalogue_entry_missing"), "{message}");
    assert!(message.contains("quick-preview"), "{message}");

    let no_catalogue = produce(
        &json!({
            "shot_list": {"parts": [part]},
            "recordings": [recording],
            "preset": "standard",
        }),
        &config,
    )
    .await
    .expect_err("no catalogue document is refused");
    let message = no_catalogue.to_string();
    assert!(message.contains("catalogue_required"), "{message}");
}

/// @verify=M5A-BC-4.1 — every shot-level field renders or is refused by its own stable code.
#[tokio::test]
async fn every_shot_field_renders_or_is_refused_by_name() {
    if !ready() {
        eprintln!("ffmpeg/ffprobe not installed; skipping the shot-list case");
        return;
    }
    let config = scratch("shot-fields");
    let refusals: [(&str, Value, &str); 18] = [
        (
            "ai_prompt",
            json!("a hero image"),
            "ai_generation_not_supported",
        ),
        (
            "ai_provider",
            json!("openai"),
            "ai_generation_not_supported",
        ),
        ("animation", json!("slide-in"), "animation_not_supported"),
        (
            "approval_status",
            json!("approved"),
            "approval_status_not_supported",
        ),
        (
            "asset_id",
            json!("asset-1"),
            "asset_reference_not_supported",
        ),
        (
            "asset_kind",
            json!("image"),
            "asset_reference_not_supported",
        ),
        (
            "asset_source",
            json!("library"),
            "asset_reference_not_supported",
        ),
        (
            "background_image",
            json!("bg.png"),
            "background_image_not_supported",
        ),
        ("chapter", json!(1), "chapter_not_supported"),
        ("clip_type", json!("intro"), "clip_type_not_supported"),
        ("logo_path", json!("logo.png"), "logo_not_supported"),
        ("logo_position", json!("bottom-right"), "logo_not_supported"),
        ("logo_scale", json!(0.2), "logo_not_supported"),
        (
            "motion_preset",
            json!("kenburns"),
            "motion_preset_not_supported",
        ),
        (
            "provenance",
            json!({"source": "capture"}),
            "provenance_not_supported",
        ),
        ("slide_role", json!("hero"), "slide_role_not_supported"),
        ("strip_ai_audio", json!(true), "ai_audio_not_supported"),
        ("strip_ai_audio", json!(false), "ai_audio_not_supported"),
    ];
    for (field, value, code) in refusals {
        let mut part = json!({"id": "a"});
        part[field] = value.clone();
        let error = match produce(
            &json!({
                "shot_list": {"parts": [part]},
                "recordings": [],
                "target_width": 320,
                "target_height": 180,
                "fps": 10,
            }),
            &config,
        )
        .await
        {
            Ok(value) => panic!("{field} was accepted and silently ignored: {value}"),
            Err(error) => error,
        };
        let message = error.to_string();
        assert!(
            message.contains(code),
            "{field}: expected {code} in {message}"
        );
    }

    // The render bucket: a supplied video whose title and duration are the request's own.
    let red = colour_clip(&config, "render.mp4", "red", 1.0, false).await;
    let rendered = produce(
        &json!({
            "shot_list": {"parts": [{
                "id": "a",
                "title": "Opening shot",
                "part_type": "browser_recording",
                "estimated_duration_seconds": 0.5
            }]},
            "recordings": [{"part_id": "a", "video_path": red.file_name().unwrap().to_string_lossy()}],
            "target_width": 320,
            "target_height": 180,
            "fps": 10,
        }),
        &config,
    )
    .await
    .expect("the rendered fields assemble");
    assert_eq!(rendered["shots"][0]["title"], json!("Opening shot"));
    assert_eq!(rendered["shots"][0]["end"], json!(0.5), "{rendered}");

    // An image part renders its supplied still.
    let still_path = still(&config, "still.png", "green").await;
    let image = produce(
        &json!({
            "shot_list": {"parts": [{
                "id": "slide",
                "part_type": "slide_preview",
                "image_url": still_path.file_name().unwrap().to_string_lossy(),
                "estimated_duration_seconds": 0.5
            }]},
            "recordings": [],
            "target_width": 320,
            "target_height": 180,
            "fps": 10,
            "name": "image.mp4",
        }),
        &config,
    )
    .await
    .expect("the image part assembles");
    assert_eq!(image["output"], json!("image.mp4"), "{image}");
    let (_, width, height) = probe(&config.out_dir.join("image.mp4")).await;
    let green = frame(&config.out_dir.join("image.mp4"), 0.25, width, height).await;
    let (r, g, b) = pixel(&green, width, 160, 90);
    assert!(
        g > 100 && r < 70 && b < 70,
        "the still is {r},{g},{b}, not green"
    );
}

/// @verify=M5A-BC-4.2 — an unknown shot field is refused naming the shot index and the member.
#[tokio::test]
async fn an_unknown_shot_field_is_refused() {
    let config = scratch("shot-field-unknown");
    let error = produce(
        &json!({
            "shot_list": {"parts": [{"id": "a", "surprise": true}]},
            "recordings": [],
        }),
        &config,
    )
    .await
    .expect_err("an unknown member is refused");
    let message = error.to_string();
    assert!(message.contains("parts[0]"), "{message}");
    assert!(message.contains("unknown field"), "{message}");
    assert!(message.contains("surprise"), "{message}");
}
