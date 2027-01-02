//! #2109 P6 — a real-Chrome, real-ffmpeg authenticated two-shot capture into one stored video.
//!
//! @verify=M5A-BC-6.1 — a two-shot shot list whose pages are gated by a sealed session cookie is
//! captured at the requested canvas/cadence and assembled into one encoded video; the probed
//! duration and canvas match the request.
//!
//! The pages are served from an ephemeral loopback listener and show green only when the
//! `session=ok` cookie is present, so a video whose frames are green is proof the sealed session
//! reached both recordings. A host without Chrome or ffmpeg fails the precondition by name
//! (owner decision 2026-12-17, D8); it never returns success without exercising the capture.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::browser::produce::produce;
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

/// Hard-fail when the real-browser capture's prerequisites are missing (owner decision
/// 2026-12-17, D8): a silent `return` made a missing binary look like a passing e2e.
fn require_browser_tools() {
    let mut missing = Vec::new();
    if chrome().is_none() {
        missing.push("Chrome/Chromium (set CHROME_BIN or install chromium)");
    }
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

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-browser-e2e-{tag}-{}-{nanos}",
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

/// A page that is green only when the `session=ok` cookie is present; red otherwise.
fn gated_page(title: &str) -> String {
    format!(
        r#"<!doctype html>
<html><head><title>{title}</title>
<style>html, body {{ margin: 0; height: 100%; background: #ff0000; }}</style></head>
<body><script>
  document.body.style.background =
    document.cookie.indexOf('session=ok') >= 0 ? '#00ff00' : '#ff0000';
</script></body></html>
"#
    )
}

/// A two-page loopback server. The browser is a child process, so it reaches the listener the
/// test thread serves.
/// Each connection has a thread of its own: a browser may open a spare connection and send nothing on
/// it, and a server that reads one connection at a time then never answers the request on the other.
fn spawn_server() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            std::thread::spawn(move || {
                let mut request = [0u8; 2048];
                let read = stream.read(&mut request).unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..read]);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let page = if path.starts_with("/two") {
                    gated_page("two")
                } else {
                    gated_page("one")
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{page}",
                    page.len()
                );
                let _ = stream.write_all(response.as_bytes());
            });
        }
    });
    port
}

fn session_document() -> &'static str {
    r#"{"cookies":[{"name":"session","value":"ok","domain":"127.0.0.1","path":"/","expires":-1,"httpOnly":false,"secure":false,"sameSite":"Lax"}],"origins":[]}"#
}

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
    assert_eq!(finished.stdout.len(), (width * height * 3) as usize);
    finished.stdout
}

fn pixel(frame: &[u8], width: u32, x: u32, y: u32) -> (u8, u8, u8) {
    let offset = ((y * width + x) * 3) as usize;
    (frame[offset], frame[offset + 1], frame[offset + 2])
}

/// @verify=M5A-BC-6.1 — an authenticated two-shot capture produces one video.
#[tokio::test]
async fn an_authenticated_two_shot_capture_produces_one_video() {
    require_browser_tools();
    let config = scratch("two-shot");
    let port = spawn_server();

    for (part, path) in [("shot-a", "/one"), ("shot-b", "/two")] {
        std::fs::write(
            config.work_dir.join("inputs/session.storage-state.json"),
            session_document(),
        )
        .expect("write the sealed session document");
        let result = record(
            &json!({
                "url": format!("http://127.0.0.1:{port}{path}"),
                "allow_network": true,
                "allow_private_network": true,
                "part_id": part,
                "duration_ms": 500,
                "fps": 10,
                "width": 320,
                "height": 240,
                "session": "inputs/session.storage-state.json",
            }),
            &config,
        )
        .await
        .unwrap_or_else(|error| panic!("{part}: the authenticated recording failed: {error}"));
        assert_eq!(result["session"], json!({"applied": true, "cookies": 1}));
        assert!(
            !config
                .work_dir
                .join("inputs/session.storage-state.json")
                .exists(),
            "the session document is consumed by the read"
        );
        assert!(
            !config.work_dir.join(format!("{part}.profile")).exists(),
            "the profile holding the applied cookie is deleted"
        );
    }

    // The recording kind writes its mp4 into `out_dir`; the shot list resolves its supplied
    // recordings inside the job's work directory, as the runner's input materialisation does.
    for part in ["shot-a.mp4", "shot-b.mp4"] {
        std::fs::copy(config.out_dir.join(part), config.work_dir.join(part))
            .unwrap_or_else(|error| panic!("stage {part} for the shot list: {error}"));
    }

    let params = json!({
        "shot_list": {"parts": [
            {"id": "shot-a", "estimated_duration_seconds": 0.5},
            {"id": "shot-b", "estimated_duration_seconds": 0.5},
        ]},
        "recordings": [
            {"part_id": "shot-a", "video_path": "shot-a.mp4"},
            {"part_id": "shot-b", "video_path": "shot-b.mp4"},
        ],
        "target_width": 320,
        "target_height": 240,
        "fps": 10,
        "name": "capture.mp4",
    });
    let result = produce(&params, &config)
        .await
        .expect("the two recordings assemble");
    assert_eq!(result["duration_seconds"], json!(1.0), "{result}");
    assert_eq!(result["width"], json!(320));
    assert_eq!(result["height"], json!(240));
    assert_eq!(result["output"], json!("capture.mp4"));

    let output = config.out_dir.join("capture.mp4");
    let (duration, width, height) = probe(&output).await;
    assert!(
        (duration - 1.0).abs() <= 0.11,
        "probed {duration:.3}s, requested 1.0s at 10 fps"
    );
    assert_eq!((width, height), (320, 240), "the canvas is the request's");

    // Both shots are the cookie-gated green page: the sealed session reached each recording.
    for at in [0.25, 0.75] {
        let decoded = frame(&output, at, width, height).await;
        let (r, g, b) = pixel(&decoded, width, 160, 120);
        assert!(
            g > 180 && r < 70 && b < 70,
            "the frame at {at}s is {r},{g},{b}, not the authenticated green page"
        );
    }
}
