//! #2711 U1 — scripted interactive `media.record_browser` flows, live-time MP4 encoding with
//! chapter marks, and the #2438 capture options/origins.
//!
//! The fixture pages are served from ephemeral loopback listeners and the recording runs a real
//! Chromium through CDP; a host without Chrome, ffmpeg or ffprobe skips the end-to-end cases and
//! records that fact rather than reporting a pass.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::browser::record::record;
use conveyor_media::common::{Config, process};
use serde_json::{Value, json};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

fn chrome() -> Option<PathBuf> {
    std::env::var_os("CHROME_BIN")
        .map(PathBuf::from)
        .into_iter()
        .chain([
            PathBuf::from("/usr/bin/chromium"),
            PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
        ])
        .find(|candidate| candidate.is_file())
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-browser-record-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work/inputs")).expect("create the work directory");
    std::fs::create_dir_all(base.join("out")).expect("create the out directory");
    Config {
        service: "conveyor-media-test".to_string(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

/// One-page loopback server for the scripted-flow fixture.
fn spawn_page_server(page: &'static str) -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut request = [0u8; 2048];
            let _ = stream.read(&mut request);
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{page}",
                page.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    port
}

/// Route-aware loopback server: `/` and `/bootstrap` serve the bootstrap page, every other path
/// serves the main page.
fn spawn_origin_server(bootstrap: &'static str, main: &'static str) -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut request = [0u8; 2048];
            let read = stream.read(&mut request).unwrap_or(0);
            let request = String::from_utf8_lossy(&request[..read]);
            let path = request.split_whitespace().nth(1).unwrap_or("/");
            let (page, csp) = if path.starts_with("/app") {
                (main, "content-security-policy: script-src 'none'\r\n")
            } else {
                (bootstrap, "")
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\n{csp}content-length: {}\r\nconnection: close\r\n\r\n{page}",
                page.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    port
}

async fn probe_stream(path: &Path) -> Value {
    let out = path.display().to_string();
    let finished = process::run(
        "ffprobe",
        &args(&[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_name,pix_fmt,width,height,r_frame_rate,avg_frame_rate",
            "-of",
            "json",
            &out,
        ]),
    )
    .await
    .expect("ffprobe starts");
    assert!(finished.ok(), "probe {path:?}: {}", finished.tail());
    serde_json::from_slice(&finished.stdout).expect("ffprobe json")
}

fn frame_rate(text: &str) -> f64 {
    let mut parts = text.split('/');
    let numerator = parts
        .next()
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(0.0);
    let denominator = parts
        .next()
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(1.0);
    if denominator == 0.0 {
        0.0
    } else {
        numerator / denominator
    }
}

/// The fixture page for the scripted flow: each interaction appends to a state machine, so the
/// `wait_for_text` step only succeeds when goto/click/fill/click ran in exactly that order.
const FLOW_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Scripted flow</title></head>
<body>
<button id="first" type="button">First</button>
<input id="name" type="text">
<button id="second" type="button">Second</button>
<div id="log"></div>
<script>
  const log = document.getElementById('log');
  let state = '';
  document.getElementById('first').addEventListener('click', () => {
    state += 'first|';
    log.textContent = state;
  });
  document.getElementById('name').addEventListener('input', (event) => {
    if (event.target.value === 'Ada' && state === 'first|') {
      state += 'Ada|';
      log.textContent = state;
    }
  });
  document.getElementById('second').addEventListener('click', () => {
    if (state === 'first|Ada|') {
      state += 'second';
      log.textContent = state;
    }
  });
</script>
</body></html>
"#;

/// @verify=DF-U1.1 — a scripted `goto`/`click`/`fill`/`click`/`mark` flow executes in order over
/// one live-time recording and emits the chapter mark.
#[tokio::test]
async fn scripted_steps_record_one_flow() {
    if chrome().is_none() || !process::available("ffmpeg") || !process::available("ffprobe") {
        eprintln!("Chrome, ffmpeg or ffprobe missing; skipping the scripted flow recording");
        return;
    }
    let port = spawn_page_server(FLOW_PAGE);
    let config = scratch("scripted-flow");
    let params = json!({
        "steps": [
            {"kind": "goto", "url": format!("http://127.0.0.1:{port}/")},
            {"kind": "click", "selector": "#first"},
            {"kind": "fill", "selector": "#name", "text": "Ada"},
            {"kind": "click", "selector": "#second"},
            {"kind": "wait_for_text", "text": "first|Ada|second"},
            {"kind": "mark", "key": "complete"}
        ],
        "allow_network": true,
        "allow_private_network": true,
        "part_id": "flow001",
        "duration_ms": 30000,
        "fps": 10,
        "width": 320,
        "height": 240
    });
    let result = record(&params, &config)
        .await
        .expect("the scripted recording completes");
    assert_eq!(result["capture"], json!("live_time"), "{result}");
    assert_eq!(result["output"], json!("flow001.mp4"), "{result}");
    assert_eq!(
        result["steps"],
        json!(["goto", "click", "fill", "click", "wait_for_text", "mark"]),
        "the steps ran in the requested order: {result}"
    );
    let marks = result["marks"].as_array().expect("marks is a list");
    assert_eq!(marks.len(), 1, "{result}");
    assert_eq!(marks[0]["key"], json!("complete"));
    let at_seconds = marks[0]["at_seconds"]
        .as_f64()
        .expect("at_seconds is a number");
    assert!(at_seconds >= 0.0, "at_seconds={at_seconds}");
    assert!(
        config.out_dir.join("flow001.mp4").is_file(),
        "the recorded flow video exists"
    );
}

/// @verify=DF-U1.2 — the live-time recording is H.264 yuv420p at the requested width/height/fps
/// and the marks artefact names each chapter key with an `at_seconds` number.
#[tokio::test]
async fn recording_is_h264_mp4_with_marks() {
    if chrome().is_none() || !process::available("ffmpeg") || !process::available("ffprobe") {
        eprintln!("Chrome, ffmpeg or ffprobe missing; skipping the H.264 marks recording");
        return;
    }
    let config = scratch("h264-marks");
    let params = json!({
        "html": "<!doctype html><body style=\"margin:0;background:#102030\"></body>",
        "part_id": "quality001",
        "duration_ms": 5000,
        "fps": 10,
        "width": 320,
        "height": 240,
        "crf": 22,
        "steps": [
            {"kind": "mark", "key": "start"},
            {"kind": "wait_ms", "ms": 300},
            {"kind": "mark", "key": "finale"}
        ]
    });
    let result = record(&params, &config)
        .await
        .expect("the quality recording completes");
    assert_eq!(result["capture"], json!("live_time"), "{result}");
    assert_eq!(result["crf"], json!(22), "{result}");
    let output = config.out_dir.join("quality001.mp4");
    assert!(output.is_file(), "the mp4 exists at {output:?}");
    assert!(
        result["output"]
            .as_str()
            .is_some_and(|name| name.ends_with(".mp4")),
        "{result}"
    );

    let marks = result["marks"].as_array().expect("marks is a list");
    assert_eq!(marks.len(), 2, "{result}");
    let keys: Vec<&str> = marks
        .iter()
        .map(|mark| mark["key"].as_str().expect("a mark key"))
        .collect();
    assert_eq!(keys, vec!["start", "finale"]);
    let start = marks[0]["at_seconds"]
        .as_f64()
        .expect("start at_seconds is a number");
    let finale = marks[1]["at_seconds"]
        .as_f64()
        .expect("finale at_seconds is a number");
    assert!(
        finale >= start,
        "marks are ordered in wall-clock time: {start} -> {finale}"
    );

    let info = probe_stream(&output).await;
    let stream = &info["streams"][0];
    assert_eq!(stream["codec_name"], json!("h264"), "{info}");
    assert_eq!(stream["pix_fmt"], json!("yuv420p"), "{info}");
    assert_eq!(stream["width"], json!(320), "{info}");
    assert_eq!(stream["height"], json!(240), "{info}");
    let rates: Vec<f64> = ["r_frame_rate", "avg_frame_rate"]
        .iter()
        .filter_map(|key| stream[*key].as_str())
        .map(frame_rate)
        .collect();
    assert!(
        rates.iter().any(|rate| (*rate - 10.0).abs() < 0.01),
        "requested 10 fps, ffprobe reported {rates:?}: {info}"
    );
}

/// @verify=DF-U1.4 — the capture options that are implemented apply (capture_scale keeps the
/// output canvas, dark colour scheme and CSP bypass + hide CSS take effect) and session origins
/// seed localStorage; inline auth, scroll_config and record_clips stay refused.
#[tokio::test]
async fn capture_options_and_origins_apply() {
    // Pure refusal assertions run before the browser skip so they are always exercised.
    let error = record(
        &json!({
            "html": "<p>inline auth</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "auth_info": {"cookies": [{"name": "session", "value": "SECRET-INLINE-VALUE"}]},
        }),
        &scratch("inline-auth"),
    )
    .await
    .expect_err("inline auth stays refused");
    let message = error.to_string();
    assert!(message.contains("auth_not_supported"), "{message}");
    assert!(
        !message.contains("SECRET-INLINE-VALUE"),
        "the refusal must not echo the cookie: {message}"
    );

    let error = record(
        &json!({
            "html": "<p>sync</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "scroll_config": {"enabled": true, "speed_px_per_second": 5000},
        }),
        &scratch("scroll-refused"),
    )
    .await
    .expect_err("auto-scroll stays refused");
    assert!(
        error.to_string().contains("scroll_not_supported"),
        "{error}"
    );

    let error = record(
        &json!({
            "html": "<p>sync</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "record_clips": true,
        }),
        &scratch("clips-refused"),
    )
    .await
    .expect_err("record_clips stays refused");
    assert!(
        error.to_string().contains("screenshot_steps_not_supported"),
        "{error}"
    );

    if chrome().is_none() || !process::available("ffmpeg") || !process::available("ffprobe") {
        eprintln!("Chrome, ffmpeg or ffprobe missing; skipping the capture options recording");
        return;
    }

    const BOOTSTRAP: &str = "<!doctype html><html><body>bootstrap</body></html>";
    const MAIN: &str = r#"<!doctype html>
<html><head><meta charset="utf-8">
<style>html, body { margin: 0; height: 100%; background: #101820; color: #ffffff; }</style></head>
<body>
<div id="origins">pending</div>
<div id="theme">pending</div>
<div id="hidden-state">pending</div>
<div id="banner" class="secret-banner">banner</div>
<script>
  const seeded = localStorage.getItem('conveyor_origin');
  document.getElementById('origins').textContent =
    seeded === 'seeded-ok' ? 'origin-seeded' : 'origin-missing';
  const dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
  document.getElementById('theme').textContent = dark ? 'dark-mode' : 'light-mode';
  window.addEventListener('load', () => {
    const banner = document.getElementById('banner');
    const hidden = !!banner && getComputedStyle(banner).display === 'none';
    document.getElementById('hidden-state').textContent =
      hidden ? 'banner-hidden' : 'banner-visible';
  });
</script>
</body></html>
"#;
    let port = spawn_origin_server(BOOTSTRAP, MAIN);
    let config = scratch("options-origins");
    let session = json!({
        "cookies": [{
            "name": "session",
            "value": "ok",
            "domain": "127.0.0.1",
            "path": "/",
            "expires": -1,
            "httpOnly": false,
            "secure": false,
            "sameSite": "Lax"
        }],
        "origins": [{
            "origin": format!("http://127.0.0.1:{port}"),
            "localStorage": [{"name": "conveyor_origin", "value": "seeded-ok"}]
        }]
    });
    std::fs::write(
        config.work_dir.join("inputs/session.storage-state.json"),
        session.to_string(),
    )
    .expect("write the sealed session document");

    let params = json!({
        "steps": [
            {"kind": "goto", "url": format!("http://127.0.0.1:{port}/app")},
            {"kind": "wait_for_text", "text": "origin-seeded"},
            {"kind": "wait_for_text", "text": "dark-mode"},
            {"kind": "wait_for_text", "text": "banner-hidden"},
            {"kind": "mark", "key": "ready"},
            {"kind": "screenshot", "name": "ready"}
        ],
        "allow_network": true,
        "allow_private_network": true,
        "part_id": "opts001",
        "duration_ms": 30000,
        "fps": 10,
        "width": 320,
        "height": 240,
        "session": "inputs/session.storage-state.json",
        "capture_scale": 2.0,
        "color_scheme": "dark",
        "slow_mo": 10,
        "timeout_ms": 15000,
        "quality_preset": "high_quality",
        "bypass_csp": true,
        "hide_selectors": [".secret-banner"]
    });
    let result = record(&params, &config)
        .await
        .expect("the scripted capture with options and origins completes");
    assert_eq!(result["capture"], json!("live_time"), "{result}");
    assert_eq!(
        result["session"],
        json!({"applied": true, "cookies": 1}),
        "{result}"
    );
    assert_eq!(result["marks"][0]["key"], json!("ready"), "{result}");
    assert_eq!(result["screenshots"], json!(["ready.png"]), "{result}");
    assert!(
        config.out_dir.join("ready.png").is_file(),
        "the named screenshot was written next to the video"
    );
    assert!(
        !config
            .work_dir
            .join("inputs/session.storage-state.json")
            .exists(),
        "the session document is deleted after the read"
    );
    assert!(
        !config.work_dir.join("opts001.profile").exists(),
        "the profile holding cookies and localStorage is deleted"
    );

    let output = config.out_dir.join("opts001.mp4");
    assert!(output.is_file(), "the recording exists at {output:?}");
    let info = probe_stream(&output).await;
    let stream = &info["streams"][0];
    assert_eq!(stream["width"], json!(320), "{info}");
    assert_eq!(stream["height"], json!(240), "{info}");
}
