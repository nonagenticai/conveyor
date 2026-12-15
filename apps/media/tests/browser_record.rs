//! @verify=MB.P3.1 — scripted steps drive the recording and write the named clips.
//! @verify=MB.P3.2 — scroll_config performs and captures the scroll.
//! @verify=MB.P3.3 — session origins seed localStorage before the recording.
//! @verify=MB.P3.4 — capture options apply to the capture.
//! @verify=MB.P3.5 — recording output options (non-mp4 and webhook) apply.
//! @verify=MB.P4.1 — inline auth is refused with auth_not_supported and the sealed-session reason.
//! @verify=MB.P4.2 — the kept inline-auth refusal carries no secret.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::browser::record::record;
use conveyor_media::common::{Config, process};
use serde_json::{Value, json};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

fn ready() -> bool {
    process::available("ffmpeg") && process::available("ffprobe")
}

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

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-record-it-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work")).expect("create work");
    std::fs::create_dir_all(base.join("out")).expect("create out");
    Config {
        service: "conveyor-media-test".to_string(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

/// The rgb24 top-left block of one decoded frame at `at` seconds.
async fn pixel_at(path: &Path, at: f64) -> (u8, u8, u8) {
    let out = path.display().to_string();
    let position = format!("{at:.3}");
    let finished = process::run(
        "ffmpeg",
        &args(&[
            "-v",
            "error",
            "-ss",
            &position,
            "-i",
            &out,
            "-frames:v",
            "1",
            "-vf",
            "crop=2:2:2:2",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg starts");
    assert!(
        finished.ok(),
        "frame at {at}s of {path:?}: {}",
        finished.tail()
    );
    assert!(finished.stdout.len() >= 3, "one rgb24 pixel");
    (finished.stdout[0], finished.stdout[1], finished.stdout[2])
}

async fn probe_size(path: &Path) -> (u32, u32) {
    let out = path.display().to_string();
    let finished = process::run(
        "ffprobe",
        &args(&[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height",
            "-of",
            "csv=p=0",
            &out,
        ]),
    )
    .await
    .expect("ffprobe starts");
    assert!(finished.ok(), "probe {path:?}: {}", finished.tail());
    let text = String::from_utf8_lossy(&finished.stdout);
    let mut parts = text.trim().split(',');
    let width = parts.next().unwrap_or_default().parse().expect("width");
    let height = parts.next().unwrap_or_default().parse().expect("height");
    (width, height)
}

async fn codec_name(path: &Path) -> String {
    let out = path.display().to_string();
    let finished = process::run(
        "ffprobe",
        &args(&[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_name",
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

fn spawn_page_server(page: &'static str) -> u16 {
    use std::io::{Read, Write};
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

/// @verify=MB.P3.1 — scripted steps run in order and the named clips are written.
#[tokio::test]
async fn scripted_steps_record_the_named_clips() {
    if ensure_chrome().is_none() || !ready() {
        return;
    }
    let config = scratch("scripted-steps");
    let html = "<!doctype html><html><head><style>\
        html,body{margin:0;height:100%;background:#ff0000}\
        #go{position:absolute;left:10px;top:10px;width:80px;height:40px}\
        </style></head><body>\
        <button id=\"go\" onclick=\"document.body.style.background='#00ff00'\">Go</button>\
        </body></html>";
    let params = json!({
        "html": html,
        "part_id": "demo",
        "width": 320,
        "height": 240,
        "fps": 4,
        "steps": [
            {"capture_id": "before"},
            {"action": "click", "selector": "#go", "capture_id": "after", "settle_ms": 100},
        ],
        "record_clips": true,
        "clip_dwell_ms": 400,
    });
    let result = record(&params, &config)
        .await
        .expect("the scripted recording completes");
    assert_eq!(
        result["clips"],
        json!(["before.mp4", "after.mp4"]),
        "{result}"
    );
    assert_eq!(
        result["captures"].as_array().map(Vec::len),
        Some(2),
        "{result}"
    );
    for name in ["before.png", "after.png", "before.mp4", "after.mp4"] {
        assert!(config.out_dir.join(name).is_file(), "{name} must exist");
    }
    let (r, g, b) = pixel_at(&config.out_dir.join("before.mp4"), 0.05).await;
    assert!(
        r > 180 && g < 70 && b < 70,
        "before clip is {r},{g},{b}, not red"
    );
    let (r, g, b) = pixel_at(&config.out_dir.join("after.mp4"), 0.2).await;
    assert!(
        g > 180 && r < 70 && b < 70,
        "after clip is {r},{g},{b}, not green"
    );
}

/// @verify=MB.P3.2 — scroll_config performs the scroll and the captured frames show it.
#[tokio::test]
async fn scroll_config_captures_the_scroll() {
    if ensure_chrome().is_none() || !ready() {
        return;
    }
    let config = scratch("scroll-config");
    let html = "<!doctype html><html><head><style>\
        html,body{margin:0;padding:0}\
        #top{height:1000px;background:#ff0000}\
        #bottom{height:1000px;background:#00ff00}\
        </style></head><body><div id=\"top\"></div><div id=\"bottom\"></div></body></html>";
    let params = json!({
        "html": html,
        "part_id": "scroll",
        "width": 320,
        "height": 240,
        "duration_ms": 1500,
        "fps": 5,
        "scroll_config": {
            "enabled": true,
            "speed_px_per_second": 1000,
            "start_delay_seconds": 0,
            "end_delay_seconds": 0,
        },
    });
    let result = record(&params, &config)
        .await
        .expect("the scrolling recording completes");
    assert_eq!(result["scroll_config"]["enabled"], json!(true), "{result}");
    let output = config.out_dir.join("scroll.mp4");
    let (r, g, b) = pixel_at(&output, 0.0).await;
    assert!(
        r > 180 && g < 70 && b < 70,
        "first frame is {r},{g},{b}, not red"
    );
    let (r, g, b) = pixel_at(&output, 1.3).await;
    assert!(
        g > 180 && r < 70 && b < 70,
        "scrolled frame is {r},{g},{b}, not green"
    );
}

const ORIGINS_PAGE: &str = r#"<!doctype html>
<html><head><style>html, body { margin: 0; height: 100%; background: #ff0000; }</style></head>
<body><script>
  if (localStorage.getItem('theme') === 'ok') {
    document.body.style.background = '#00ff00';
  }
</script></body></html>
"#;

/// @verify=MB.P3.3 — session origins seed localStorage before the recording.
#[tokio::test]
async fn session_origins_seed_local_storage() {
    if ensure_chrome().is_none() || !ready() {
        return;
    }
    let port = spawn_page_server(ORIGINS_PAGE);
    let config = scratch("session-origins");
    let inputs = config.work_dir.join("inputs");
    std::fs::create_dir_all(&inputs).expect("create inputs");
    let session = json!({
        "cookies": [],
        "origins": [{
            "origin": format!("http://127.0.0.1:{port}"),
            "localStorage": [{"name": "theme", "value": "ok"}],
        }],
    });
    let path = inputs.join("session.storage-state.json");
    std::fs::write(&path, session.to_string()).expect("write session");
    let params = json!({
        "url": format!("http://127.0.0.1:{port}/"),
        "allow_network": true,
        "allow_private_network": true,
        "part_id": "origin001",
        "duration_ms": 400,
        "fps": 2,
        "width": 320,
        "height": 240,
        "session": "inputs/session.storage-state.json",
    });
    let result = record(&params, &config)
        .await
        .expect("the origin-seeded recording completes");
    assert_eq!(result["session"]["applied"], json!(true), "{result}");
    assert_eq!(result["session"]["origins"], json!(1), "{result}");
    assert_eq!(result["session"]["cookies"], json!(0), "{result}");
    assert!(
        !path.exists(),
        "the session document is deleted after the read"
    );
    assert!(
        !config.work_dir.join("origin001.profile").exists(),
        "the profile holding the seeded localStorage is deleted"
    );
    let output = config.out_dir.join("origin001.mp4");
    let (r, g, b) = pixel_at(&output, 0.0).await;
    assert!(
        g > 180 && r < 70 && b < 70,
        "frame is {r},{g},{b}, not green"
    );
}

/// @verify=MB.P3.4 — capture_scale, color_scheme, headless, wait_for_selector, slow_mo_ms,
/// timeout_ms and quality_preset apply to the capture and are recorded.
#[tokio::test]
async fn capture_options_apply() {
    if ensure_chrome().is_none() || !ready() {
        return;
    }
    let config = scratch("capture-options");
    let html = "<!doctype html><html><head><style>\
        html,body{margin:0;height:100%;background:#ff0000}\
        @media (prefers-color-scheme: dark){html,body{background:#0000ff}}\
        </style></head><body><script>\
        setTimeout(function(){var d=document.createElement('div');d.id='ready';document.body.appendChild(d);},50);\
        </script></body></html>";
    let params = json!({
        "html": html,
        "part_id": "opts",
        "width": 320,
        "height": 240,
        "duration_ms": 400,
        "fps": 2,
        "recording_config": {
            "capture_scale": 1.5,
            "color_scheme": "dark",
            "headless": false,
            "wait_for_selector": "#ready",
            "slow_mo_ms": 5,
            "timeout_ms": 5000,
            "quality_preset": "preview",
        },
    });
    let result = record(&params, &config)
        .await
        .expect("the capture options recording completes");
    assert_eq!(result["capture_scale"], json!(1.5), "{result}");
    assert_eq!(result["color_scheme"], json!("dark"), "{result}");
    assert_eq!(result["headless"], json!(false), "{result}");
    assert_eq!(result["wait_for_selector"], json!("#ready"), "{result}");
    assert_eq!(result["slow_mo_ms"], json!(5), "{result}");
    assert_eq!(result["timeout_ms"], json!(5000), "{result}");
    assert_eq!(result["quality_preset"], json!("preview"), "{result}");
    assert_eq!(result["width"], json!(480), "{result}");
    assert_eq!(result["height"], json!(360), "{result}");
    let output = config.out_dir.join("opts.mp4");
    assert_eq!(probe_size(&output).await, (480, 360));
    let (r, g, b) = pixel_at(&output, 0.0).await;
    assert!(
        b > 180 && r < 70 && g < 70,
        "dark capture is {r},{g},{b}, not blue"
    );
}

/// @verify=MB.P3.5 — a non-mp4 output encodes and the webhook receives the result.
#[tokio::test]
async fn recording_output_options_apply() {
    if ensure_chrome().is_none() || !ready() {
        return;
    }
    let config = scratch("record-output-options");
    let (port, captured) = spawn_webhook();
    let params = json!({
        "html": "<!doctype html><html><body style=\"margin:0;background:#00ff00\"></body></html>",
        "part_id": "web",
        "width": 320,
        "height": 240,
        "duration_ms": 300,
        "fps": 2,
        "recording_config": {
            "output_format": "webm",
            "quality_preset": "high_quality",
        },
        "webhook_url": format!("http://127.0.0.1:{port}/hook"),
    });
    let result = record(&params, &config)
        .await
        .expect("the webm recording completes");
    assert_eq!(result["output"], json!("web.webm"), "{result}");
    assert_eq!(result["output_format"], json!("webm"), "{result}");
    assert_eq!(result["quality_preset"], json!("high_quality"), "{result}");
    let output = config.out_dir.join("web.webm");
    assert!(output.is_file(), "the webm output exists");
    assert_eq!(codec_name(&output).await, "vp9");
    let raw = captured.lock().expect("webhook capture").clone();
    let delivered = webhook_body(&raw);
    assert_eq!(delivered["output"], json!("web.webm"), "{delivered}");
    assert_eq!(delivered["output_format"], json!("webm"), "{delivered}");
}

/// @verify=MB.P4.2 — the inline-auth refusal keeps its typed reason and carries no secret.
#[tokio::test]
async fn the_auth_refusal_carries_no_secret() {
    let config = scratch("auth-refusal");
    for field in ["auth_config", "auth_info"] {
        let mut params = json!({
            "html": "<p>inline auth</p>",
            "part_id": "auth001",
            "duration_ms": 400,
            "width": 320,
            "height": 240,
        });
        params[field] = json!({
            "cookies": [{"name": "session", "value": "SECRET-COOKIE-VALUE", "token": "SECRET-TOKEN"}]
        });
        let error = record(&params, &config)
            .await
            .expect_err("inline auth is refused");
        let message = error.to_string();
        assert!(message.contains("auth_not_supported"), "{message}");
        assert!(message.contains("session"), "{message}");
        assert!(message.contains("login"), "{message}");
        assert!(!message.contains("SECRET-COOKIE-VALUE"), "{message}");
        assert!(!message.contains("SECRET-TOKEN"), "{message}");
    }
}
