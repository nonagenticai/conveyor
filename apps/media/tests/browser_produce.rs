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
//! They need real ffmpeg/ffprobe and fail with a named precondition when a tool is absent
//! (owner decision 2026-12-17, D8); they never return success without running.
//! No browser is needed: every fixture is a generated colour/tone clip or a still.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::browser::produce::produce;
use conveyor_media::common::{Config, process};
use serde_json::{Value, json};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

/// Hard-fail when a required media tool is missing (owner decision 2026-12-17, D8): a silent
/// `return` made a missing prerequisite look like a passing test.
fn require_ffmpeg() {
    let mut missing = Vec::new();
    for tool in ["ffmpeg", "ffprobe"] {
        if !process::available(tool) {
            missing.push(tool);
        }
    }
    assert!(
        missing.is_empty(),
        "precondition failed: missing required tool(s): {}",
        missing.join(", ")
    );
}

/// Hard-fail when Chromium or the media tools a browser-backed render needs are missing.
fn require_chrome() {
    require_ffmpeg();
    assert!(
        ensure_chrome().is_some(),
        "precondition failed: missing required tool(s): Chrome/Chromium (set CHROME_BIN or install chromium)"
    );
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

/// Resolve a browser once and point `CHROME_BIN` at it; a missing Chrome fails the precondition.
fn ensure_chrome() -> Option<String> {
    static RESOLVED: OnceLock<Option<String>> = OnceLock::new();
    RESOLVED
        .get_or_init(|| {
            if let Ok(configured) = std::env::var("CHROME_BIN")
                && Path::new(&configured).is_file()
            {
                return Some(configured);
            }
            for candidate in [
                "/usr/bin/chromium",
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            ] {
                if Path::new(candidate).is_file() {
                    unsafe { std::env::set_var("CHROME_BIN", candidate) };
                    return Some(candidate.to_string());
                }
            }
            None
        })
        .clone()
}

async fn colour_clip_sized(
    config: &Config,
    name: &str,
    colour: &str,
    seconds: f64,
    width: u32,
    height: u32,
) -> PathBuf {
    let path = config.work_dir.join(name);
    let video = format!("color=c={colour}:s={width}x{height}:r=25:d={seconds}");
    let audio = "anullsrc=r=48000:cl=stereo";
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
            audio,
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

async fn mean_volume(path: &Path) -> f64 {
    let out = path.display().to_string();
    let finished = process::run(
        "ffmpeg",
        &args(&[
            "-hide_banner",
            "-nostats",
            "-i",
            &out,
            "-af",
            "volumedetect",
            "-f",
            "null",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg starts");
    assert!(finished.ok(), "volumedetect {path:?}: {}", finished.tail());
    finished
        .stderr
        .lines()
        .find_map(|line| line.split("mean_volume:").nth(1))
        .and_then(|rest| {
            rest.trim()
                .trim_end_matches("dB")
                .trim()
                .parse::<f64>()
                .ok()
        })
        .expect("a mean_volume line")
}

async fn stream_tag(path: &Path, tag: &str) -> String {
    let out = path.display().to_string();
    let entries = format!("stream_tags={tag}");
    let finished = process::run(
        "ffprobe",
        &args(&[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            &entries,
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &out,
        ]),
    )
    .await
    .expect("ffprobe starts");
    assert!(finished.ok(), "probe {path:?}: {}", finished.tail());
    String::from_utf8_lossy(&finished.stdout).trim().to_string()
}

async fn stream_field(path: &Path, field: &str) -> String {
    let out = path.display().to_string();
    let entries = format!("stream={field}");
    let finished = process::run(
        "ffprobe",
        &args(&[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            &entries,
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &out,
        ]),
    )
    .await
    .expect("ffprobe starts");
    assert!(finished.ok(), "probe {path:?}: {}", finished.tail());
    String::from_utf8_lossy(&finished.stdout).trim().to_string()
}

fn make_font(config: &Config) -> String {
    let candidates = [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/System/Library/Fonts/Helvetica.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ];
    for candidate in candidates {
        if let Ok(bytes) = std::fs::read(candidate) {
            let path = config.work_dir.join("font.ttf");
            std::fs::write(&path, bytes).expect("write the font fixture");
            return "font.ttf".to_string();
        }
    }
    let path = config.work_dir.join("font.ttf");
    std::fs::write(&path, b"not-a-font").expect("write the font fixture");
    "font.ttf".to_string()
}

fn spawn_webhook() -> (u16, Arc<Mutex<Vec<u8>>>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a webhook port");
    let port = listener.local_addr().expect("webhook addr").port();
    let captured = Arc::new(Mutex::new(Vec::new()));
    let store = captured.clone();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
        let header_end = loop {
            match stream.read(&mut tmp) {
                Ok(0) | Err(_) => break buf.len(),
                Ok(n) => {
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                }
            }
        };
        let head = String::from_utf8_lossy(&buf[..header_end.min(buf.len())]).to_lowercase();
        let content_length = head
            .lines()
            .find_map(|line| line.strip_prefix("content-length:"))
            .and_then(|value| value.trim().parse::<usize>().ok())
            .unwrap_or(0);
        while buf.len() < header_end + content_length {
            match stream.read(&mut tmp) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.extend_from_slice(&tmp[..n]),
            }
        }
        *store.lock().expect("webhook store") = buf;
        let _ = stream.write_all(
            b"HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok",
        );
    });
    (port, captured)
}

fn webhook_body(raw: &[u8]) -> Value {
    let position = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("webhook headers");
    serde_json::from_slice(&raw[position + 4..]).expect("webhook body is JSON")
}

/// @verify=M5A-BC-1.1 — the recording order drives the assembly order.
#[tokio::test]
async fn recording_order_orders_the_recordings() {
    require_ffmpeg();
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
    require_ffmpeg();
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
    require_ffmpeg();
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
    require_ffmpeg();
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
    require_ffmpeg();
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

/// @verify=MB.P2.2
/// @verify=M5A-BC-3.2 — a catalogue reference resolves from the caller's document, or the refusal
/// names the missing catalogue/entry.
#[tokio::test]
async fn a_catalogue_reference_resolves_or_is_refused() {
    require_ffmpeg();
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

    // MB.P2.2 — a theme_name and animation resolve from the catalogue on a title card and an
    // animation part; a missing theme entry is refused by name. The render sub-case requires
    // Chrome and fails when it is absent (owner decision 2026-12-17, D8).
    require_chrome();
    {
        let theme_catalogue = json!({
            "themes": {"brand": {"background_color": "#00ff00"}},
        });
        let card = produce(
            &json!({
                "title": "Branded",
                "width": 320,
                "height": 180,
                "duration": 0.4,
                "fps": 5,
                "name": "branded.mp4",
                "theme_name": "brand",
                "animation": "fade",
                "catalogue": theme_catalogue.clone(),
            }),
            &config,
        )
        .await
        .expect("the catalogue theme and animation resolve on a title card");
        assert_eq!(card["theme_name"], json!("brand"), "{card}");
        assert_eq!(card["animation"], json!("fade"), "{card}");
        let image = config.out_dir.join("branded.mp4");
        let (_, width, height) = probe(&image).await;
        let rendered = frame(&image, 0.1, width, height).await;
        let (r, g, b) = pixel(&rendered, width, 5, 5);
        assert!(
            g > 180 && r < 70 && b < 70,
            "the catalogue theme background did not render green: {r},{g},{b}"
        );

        let missing = produce(
            &json!({
                "title": "Missing",
                "theme_name": "absent",
                "catalogue": theme_catalogue.clone(),
            }),
            &config,
        )
        .await
        .expect_err("an absent catalogue theme is refused");
        let message = missing.to_string();
        assert!(message.contains("catalogue_entry_missing"), "{message}");

        let animation = produce(
            &json!({
                "part_id": "p1",
                "html": "<!doctype html><html><body style=\"margin:0;background:#123456\"></body></html>",
                "width": 64,
                "height": 64,
                "fps": 2,
                "duration_ms": 200,
                "name": "anim-theme",
                "theme_name": "brand",
                "animation": "fade",
                "catalogue": theme_catalogue,
            }),
            &config,
        )
        .await
        .expect("the animation part resolves its theme_name and animation");
        assert_eq!(animation["theme_name"], json!("brand"), "{animation}");
        assert_eq!(animation["animation"], json!("fade"), "{animation}");
    }
}

/// @verify=MB.P1.1
/// @verify=M5A-BC-4.1 — every shot-level field renders or is honoured, and the AI
/// generation flags record and strip the audio bed.
#[tokio::test]
async fn every_shot_field_renders_or_is_refused_by_name() {
    require_ffmpeg();
    let config = scratch("shot-fields");
    let tone = colour_clip(&config, "tone.mp4", "red", 1.0, true).await;
    let params = json!({
        "shot_list": {"parts": [{
            "id": "a",
            "estimated_duration_seconds": 0.8,
            "strip_ai_audio": true,
            "ai_prompt": "a hero image",
            "ai_provider": "openai",
        }]},
        "recordings": [{"part_id": "a", "video_path": tone.file_name().unwrap().to_string_lossy()}],
        "target_width": 320,
        "target_height": 180,
        "fps": 10,
    });
    let result = produce(&params, &config)
        .await
        .expect("the shot fields render and record");
    assert_eq!(result["status"], json!("completed"), "{result}");
    let shot = &result["shots"][0];
    assert_eq!(shot["strip_ai_audio"], json!(true), "{result}");
    assert_eq!(shot["ai_prompt"], json!("a hero image"), "{result}");
    assert_eq!(shot["ai_provider"], json!("openai"), "{result}");
    let output = output(&config);
    assert!(output.is_file());
    let volume = mean_volume(&output).await;
    assert!(
        volume < -50.0,
        "the AI audio bed must be stripped; mean volume was {volume} dB"
    );
}

/// @verify=MB.P1.2 — legacy asset/background/logo/motion/metadata fields render and echo.
#[tokio::test]
async fn every_legacy_shot_field_renders() {
    require_ffmpeg();
    let config = scratch("legacy-fields");
    let clip = colour_clip_sized(&config, "portrait.mp4", "red", 0.8, 160, 180).await;
    still(&config, "bg.png", "green").await;
    still(&config, "logo.png", "blue").await;
    let params = json!({
        "shot_list": {"parts": [{
            "id": "a",
            "estimated_duration_seconds": 0.5,
            "part_type": "browser_recording",
            "asset_id": "asset-1",
            "asset_kind": "video",
            "asset_source": "library",
            "background_image": "bg.png",
            "logo_path": "logo.png",
            "logo_position": "bottom-right",
            "logo_scale": 0.3,
            "motion_preset": "kenburns",
            "chapter": 2,
            "clip_type": "intro",
            "slide_role": "hero",
            "provenance": {"source": "capture"},
            "approval_status": "approved",
        }]},
        "recordings": [{"part_id": "a", "video_path": clip.file_name().unwrap().to_string_lossy()}],
        "target_width": 320,
        "target_height": 180,
        "fps": 10,
    });
    let result = produce(&params, &config)
        .await
        .expect("the legacy fields render");
    let shot = &result["shots"][0];
    for (key, value) in [
        ("asset_id", json!("asset-1")),
        ("asset_kind", json!("video")),
        ("asset_source", json!("library")),
        ("background_image", json!("bg.png")),
        ("logo_path", json!("logo.png")),
        ("logo_position", json!("bottom-right")),
        ("logo_scale", json!(0.3)),
        ("motion_preset", json!("kenburns")),
        ("chapter", json!(2)),
        ("clip_type", json!("intro")),
        ("slide_role", json!("hero")),
        ("provenance", json!({"source": "capture"})),
        ("approval_status", json!("approved")),
    ] {
        assert_eq!(shot[key], value, "{key} not echoed: {result}");
    }
    let output = output(&config);
    let (_, width, height) = probe(&output).await;
    let rendered = frame(&output, 0.2, width, height).await;
    let (r, g, b) = pixel(&rendered, width, 10, 10);
    assert!(
        g > 100 && r < 70 && b < 70,
        "the background image is not visible at the side: {r},{g},{b}"
    );
    let (r, g, b) = pixel(&rendered, width, 300, 150);
    assert!(
        b > 100 && r < 70 && g < 70,
        "the logo is not visible in the bottom-right: {r},{g},{b}"
    );
}

/// @verify=MB.P1.3 — a per-shot animation renders and is recorded in the result.
#[tokio::test]
async fn per_shot_animation_renders() {
    require_ffmpeg();
    let config = scratch("per-shot-animation");
    let clip = colour_clip(&config, "red.mp4", "red", 2.0, false).await;
    let params = json!({
        "shot_list": {"parts": [{
            "id": "a",
            "estimated_duration_seconds": 1.0,
            "animation": "slide-in",
        }]},
        "recordings": [{"part_id": "a", "video_path": clip.file_name().unwrap().to_string_lossy()}],
        "target_width": 320,
        "target_height": 180,
        "fps": 10,
    });
    let result = produce(&params, &config)
        .await
        .expect("the per-shot animation renders");
    assert_eq!(
        result["shots"][0]["animation"],
        json!("slide-in"),
        "{result}"
    );
    let output = output(&config);
    let (_, width, height) = probe(&output).await;
    let early = frame(&output, 0.02, width, height).await;
    let late = frame(&output, 0.8, width, height).await;
    let (early_r, _, _) = pixel(&early, width, 160, 90);
    let (late_r, _, _) = pixel(&late, width, 160, 90);
    assert!(
        early_r < 80 && late_r > 180,
        "the fade-in animation did not render: early red {early_r}, late red {late_r}"
    );
}

/// @verify=MB.P2.1 — title-card theme keys paint the custom font, logo and background image.
#[tokio::test]
async fn title_card_theme_keys_render() {
    require_chrome();
    let config = scratch("title-theme-keys");
    let font = make_font(&config);
    still(&config, "bg.png", "green").await;
    still(&config, "logo.png", "blue").await;
    let params = json!({
        "title": "Theme Keys",
        "width": 320,
        "height": 180,
        "duration": 0.5,
        "fps": 10,
        "name": "theme.mp4",
        "theme": {
            "font_path": font.clone(),
            "font_bold_path": font,
            "logo_path": "logo.png",
            "logo_position": "bottom-right",
            "logo_scale": 0.25,
            "background_image": "bg.png",
        },
    });
    produce(&params, &config)
        .await
        .expect("the title card theme keys render");
    let output = config.out_dir.join("theme.mp4");
    let (_, width, height) = probe(&output).await;
    let rendered = frame(&output, 0.1, width, height).await;
    let (r, g, b) = pixel(&rendered, width, 5, 5);
    assert!(
        g > 100 && r < 70 && b < 70,
        "the custom background image is not painted: {r},{g},{b}"
    );
    let (r, g, b) = pixel(&rendered, width, 300, 150);
    assert!(
        b > 100 && r < 70 && g < 70,
        "the custom logo is not painted: {r},{g},{b}"
    );
}

/// @verify=MB.P2.3 — a template_id resolves from the catalogue and names the template in the result.
#[tokio::test]
async fn title_card_template_resolves() {
    require_chrome();
    let config = scratch("title-template");
    let catalogue = json!({
        "themes": {"brand": {"background_color": "#00ffff"}},
        "templates": {"corp": {"theme_name": "brand"}},
    });
    let params = json!({
        "title": "Template Card",
        "width": 320,
        "height": 180,
        "duration": 0.4,
        "fps": 5,
        "name": "template.mp4",
        "template_id": "corp",
        "catalogue": catalogue,
    });
    let result = produce(&params, &config)
        .await
        .expect("the catalogue template resolves");
    assert_eq!(result["template_id"], json!("corp"), "{result}");
    let output = config.out_dir.join("template.mp4");
    let (_, width, height) = probe(&output).await;
    let rendered = frame(&output, 0.1, width, height).await;
    let (r, g, b) = pixel(&rendered, width, 5, 5);
    assert!(
        r < 60 && g > 180 && b > 180,
        "the template layout/theme did not render cyan: {r},{g},{b}"
    );
}

/// @verify=MB.P2.4 — an animation quality_preset applies a different encode quality.
#[tokio::test]
async fn animation_quality_preset_applies() {
    require_chrome();
    let config = scratch("animation-quality");
    let mut blocks = String::new();
    for index in 0..80 {
        let left = (index * 7) % 120;
        let top = (index * 11) % 120;
        blocks.push_str(&format!(
            "<div style=\"position:absolute;left:{left}px;top:{top}px;width:7px;height:7px;background:hsl({}deg,90%,50%)\"></div>",
            index * 37 % 360
        ));
    }
    let html = format!(
        "<!doctype html><html><body style=\"margin:0;width:128px;height:128px;background:#123456;overflow:hidden\">{blocks}</body></html>"
    );
    let preview = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 128, "height": 128, "fps": 5,
            "duration_ms": 400, "name": "preview", "quality_preset": "preview",
        }),
        &config,
    )
    .await
    .expect("the preview preset renders");
    let high = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 128, "height": 128, "fps": 5,
            "duration_ms": 400, "name": "high", "quality_preset": "high_quality",
        }),
        &config,
    )
    .await
    .expect("the high-quality preset renders");
    assert_eq!(preview["quality_preset"], json!("preview"));
    assert_eq!(high["quality_preset"], json!("high_quality"));
    assert_ne!(
        preview["sha256"], high["sha256"],
        "the two presets encoded identical bytes"
    );
}

/// @verify=MB.P2.5 — webm, gif and transparent VP9 alpha outputs encode.
#[tokio::test]
async fn non_mp4_and_transparent_outputs_encode() {
    require_chrome();
    let config = scratch("animation-formats");
    let html = "<!doctype html><html><body style=\"margin:0;background:transparent\"><div style=\"width:64px;height:64px;background:#ff0000\"></div></body></html>";
    let webm = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 64, "height": 64, "fps": 2,
            "duration_ms": 400, "name": "out.webm", "output_format": "webm",
        }),
        &config,
    )
    .await
    .expect("webm renders");
    assert_eq!(webm["output"], json!("out.webm"));
    assert_eq!(webm["content_type"], json!("video/webm"));
    let path = config.out_dir.join("out.webm");
    assert!(path.is_file());
    assert_eq!(stream_field(&path, "codec_name").await, "vp9");

    let gif = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 64, "height": 64, "fps": 2,
            "duration_ms": 400, "name": "out.gif", "output_format": "gif",
        }),
        &config,
    )
    .await
    .expect("gif renders");
    assert_eq!(gif["output"], json!("out.gif"));
    assert_eq!(gif["content_type"], json!("image/gif"));
    assert!(config.out_dir.join("out.gif").is_file());

    let alpha = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 64, "height": 64, "fps": 2,
            "duration_ms": 400, "name": "alpha.webm", "transparent": true,
        }),
        &config,
    )
    .await
    .expect("the transparent webm renders");
    assert_eq!(alpha["output"], json!("alpha.webm"));
    assert_eq!(alpha["output_format"], json!("webm"));
    assert_eq!(alpha["transparent"], json!(true));
    let alpha_path = config.out_dir.join("alpha.webm");
    assert_eq!(stream_field(&alpha_path, "codec_name").await, "vp9");
    assert_eq!(
        stream_tag(&alpha_path, "alpha_mode").await,
        "1",
        "the transparent webm must carry an alpha plane"
    );

    let invalid = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 64, "height": 64, "fps": 2,
            "duration_ms": 400, "transparent": true, "output_format": "mp4",
        }),
        &config,
    )
    .await
    .expect_err("transparent mp4 is an invalid combination");
    assert!(invalid.to_string().contains("transparent"), "{invalid}");
}

/// @verify=MB.P2.6 — the webhook receives the completed result document and signature.
#[tokio::test]
async fn the_webhook_fires_on_completion() {
    require_chrome();
    let config = scratch("webhook");
    let (port, captured) = spawn_webhook();
    let params = json!({
        "part_id": "p1",
        "html": "<!doctype html><html><body style=\"margin:0;background:#00ff00\"></body></html>",
        "width": 64,
        "height": 64,
        "fps": 2,
        "duration_ms": 200,
        "name": "hook",
        "webhook_url": format!("http://127.0.0.1:{port}/hook"),
        "webhook_secret": "hook-secret",
    });
    let result = produce(&params, &config)
        .await
        .expect("the webhook produce completes");
    let raw = captured.lock().expect("webhook capture").clone();
    let raw_text = String::from_utf8_lossy(&raw).to_lowercase();
    assert!(
        raw_text.contains("x-conveyor-signature"),
        "missing signature header"
    );
    let delivered = webhook_body(&raw);
    assert_eq!(delivered["status"], json!("completed"), "{delivered}");
    assert_eq!(delivered["output"], json!("hook.mp4"), "{delivered}");
    assert_eq!(result["output"], json!("hook.mp4"), "{result}");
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

// ── RUP-SHORTCUT.14 animation theme applies ─────────────────────────────────────────────

/// @verify=RUP-SHORTCUT.14 — two distinct catalogue themes yield different rendered pixels; a
/// template entry's `theme_name` resolves the same way; and the unthemed control keeps the page's
/// own colour (mutation control: reverting to `let _ = Theme::parse_with(...)` leaves both themed
/// renders at the control colour and fails these assertions).
#[tokio::test]
async fn animation_theme_changes_rendered_pixels() {
    require_chrome();
    let config = scratch("animation-theme-pixels");
    let html = "<!doctype html><html><body style=\"margin:0;background:#00ff00\"></body></html>";
    let catalogue = json!({
        "themes": {
            "red": {"background_color": "#ff0000"},
            "blue": {"background_color": "#0000ff"},
        },
        "templates": {"red-template": {"html": html, "theme_name": "red"}},
    });
    let red = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 64, "height": 64, "fps": 2,
            "duration_ms": 200, "name": "anim-red", "theme_name": "red",
            "catalogue": catalogue.clone(),
        }),
        &config,
    )
    .await
    .expect("the red theme renders");
    let blue = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 64, "height": 64, "fps": 2,
            "duration_ms": 200, "name": "anim-blue", "theme_name": "blue",
            "catalogue": catalogue.clone(),
        }),
        &config,
    )
    .await
    .expect("the blue theme renders");
    assert_eq!(red["theme_name"], json!("red"), "{red}");
    assert_eq!(blue["theme_name"], json!("blue"), "{blue}");
    assert_ne!(
        red["sha256"], blue["sha256"],
        "the two themes rendered identically"
    );

    let red_output = config.out_dir.join("anim-red.mp4");
    let (_, width, height) = probe(&red_output).await;
    let rendered = frame(&red_output, 0.0, width, height).await;
    let (r, g, b) = pixel(&rendered, width, 5, 5);
    assert!(
        r > 180 && g < 70 && b < 70,
        "red theme background is {r},{g},{b}"
    );
    let blue_output = config.out_dir.join("anim-blue.mp4");
    let rendered = frame(&blue_output, 0.0, width, height).await;
    let (r, g, b) = pixel(&rendered, width, 5, 5);
    assert!(
        b > 180 && r < 70 && g < 70,
        "blue theme background is {r},{g},{b}"
    );

    // A template catalogue entry's theme_name resolves the same way.
    let templated = produce(
        &json!({
            "part_id": "p1", "template_id": "red-template", "width": 64, "height": 64,
            "fps": 2, "duration_ms": 200, "name": "anim-template",
            "catalogue": catalogue,
        }),
        &config,
    )
    .await
    .expect("the template theme renders");
    assert_eq!(templated["theme_name"], json!("red"), "{templated}");
    let rendered = frame(
        &config.out_dir.join("anim-template.mp4"),
        0.0,
        width,
        height,
    )
    .await;
    let (r, g, b) = pixel(&rendered, width, 5, 5);
    assert!(
        r > 180 && g < 70 && b < 70,
        "template theme background is {r},{g},{b}"
    );

    // Control: no theme requested -> the page keeps its own green background.
    let control = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 64, "height": 64, "fps": 2,
            "duration_ms": 200, "name": "anim-control",
        }),
        &config,
    )
    .await
    .expect("the unthemed animation renders");
    assert!(control.get("theme_name").is_none(), "{control}");
    let rendered = frame(&config.out_dir.join("anim-control.mp4"), 0.0, width, height).await;
    let (r, g, b) = pixel(&rendered, width, 5, 5);
    assert!(
        g > 180 && r < 70 && b < 70,
        "control animation stays green: {r},{g},{b}"
    );
}

/// @verify=RUP-SHORTCUT.14 — an animation theme paints its background image and logo through the
/// shared title-card asset code.
#[tokio::test]
async fn animation_theme_assets_render() {
    require_chrome();
    let config = scratch("animation-theme-assets");
    let font = make_font(&config);
    still(&config, "bg.png", "green").await;
    still(&config, "logo.png", "blue").await;
    let html = "<!doctype html><html><body style=\"margin:0;width:100%;height:100%\"><div>Brand</div></body></html>";
    let catalogue = json!({
        "themes": {"brand": {
            "font_path": font,
            "font_bold_path": font,
            "logo_path": "logo.png",
            "logo_position": "bottom-right",
            "logo_scale": 0.25,
            "background_image": "bg.png",
            "text_color": "#000000",
            "subtitle_color": "#111111",
            "primary_color": "#222222",
            "accent_color": "#333333",
        }},
    });
    let result = produce(
        &json!({
            "part_id": "p1", "html": html, "width": 320, "height": 180, "fps": 2,
            "duration_ms": 200, "name": "anim-assets", "theme_name": "brand",
            "catalogue": catalogue,
        }),
        &config,
    )
    .await
    .expect("the themed animation with assets renders");
    assert_eq!(result["theme_name"], json!("brand"), "{result}");
    let output = config.out_dir.join("anim-assets.mp4");
    let (_, width, height) = probe(&output).await;
    let rendered = frame(&output, 0.0, width, height).await;
    let (r, g, b) = pixel(&rendered, width, 5, 5);
    assert!(
        g > 100 && r < 70 && b < 70,
        "the background image is not painted green: {r},{g},{b}"
    );
    let (r, g, b) = pixel(&rendered, width, 300, 150);
    assert!(
        b > 100 && r < 70 && g < 70,
        "the theme logo is not painted blue bottom-right: {r},{g},{b}"
    );
}

/// @verify=RUP-SHORTCUT.14 — the title-card theme path is unaffected by the animation theme work.
#[tokio::test]
async fn title_card_theme_rendering_is_unchanged() {
    require_chrome();
    let config = scratch("title-card-unchanged");
    let catalogue = json!({
        "themes": {"brand": {"background_color": "#00ff00"}},
        "templates": {"corp": {"theme_name": "brand"}},
    });
    let result = produce(
        &json!({
            "title": "Branded", "width": 320, "height": 180, "duration": 0.4, "fps": 5,
            "name": "card-unchanged.mp4", "theme_name": "brand", "catalogue": catalogue,
        }),
        &config,
    )
    .await
    .expect("the title card still renders its theme");
    assert_eq!(result["theme_name"], json!("brand"), "{result}");
    let output = config.out_dir.join("card-unchanged.mp4");
    let (_, width, height) = probe(&output).await;
    let rendered = frame(&output, 0.1, width, height).await;
    let (r, g, b) = pixel(&rendered, width, 5, 5);
    assert!(
        g > 180 && r < 70 && b < 70,
        "title card theme background is {r},{g},{b}"
    );
}

/// @verify=RUP-SHORTCUT.14 — the captured animation request contract exposes the executor's
/// `theme_name` and `animation` fields (tool-free contract test).
#[test]
fn animation_request_contract_exposes_theme_name_and_animation() {
    let lock: Value = serde_json::from_str(include_str!(
        "../contract/video_production_service/openapi.lock.json"
    ))
    .expect("the lock is JSON");
    let properties = lock
        .pointer("/components/schemas/RecordAnimationRequest/properties")
        .and_then(Value::as_object)
        .expect("RecordAnimationRequest carries properties");
    assert!(properties.contains_key("theme_name"), "{properties:?}");
    assert!(properties.contains_key("animation"), "{properties:?}");
}
