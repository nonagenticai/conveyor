//! @verify=MB.P3.1 — scripted steps drive the recording and write the named clips.
//! @verify=MB.P3.2 — scroll_config performs and captures the scroll.
//! @verify=MB.P3.3 — session origins seed localStorage before the recording.
//! @verify=MB.P3.4 — capture options apply to the capture.
//! @verify=MB.P3.5 — recording output options (non-mp4 and webhook) apply.
//! @verify=MB.P4.1 — inline auth is refused with auth_not_supported and the sealed-session reason.
//! @verify=MB.P4.2 — the kept inline-auth refusal carries no secret.
//! @verify=DF-U1.1 — scripted interactive steps record one live-time flow with marks.
//! @verify=DF-U1.2 — the live-time recording is H.264 yuv420p at the requested size/fps with marks.
//! @verify=DF-U1.4 — capture options, session origins and document injection apply.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::browser::record::record;
use conveyor_media::common::{Config, process};
use serde_json::{Value, json};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

/// Hard-fail when a required browser/media tool is missing. Owner decision 2026-12-17 (D8):
/// a silent `return` made a missing prerequisite look like a passing real-browser test.
fn require_browser_tools() {
    let mut missing = Vec::new();
    if ensure_chrome().is_none() {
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
    std::fs::create_dir_all(base.join("work/inputs")).expect("create work");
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
            "-i",
            &out,
            "-ss",
            &position,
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

/// Each connection has a thread of its own: a browser may open a spare connection and send nothing on
/// it, and a server that reads one connection at a time then never answers the request on the other.
fn spawn_page_server(page: &'static str) -> u16 {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            std::thread::spawn(move || {
                let mut request = [0u8; 2048];
                let _ = stream.read(&mut request);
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
    require_browser_tools();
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
    require_browser_tools();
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
    require_browser_tools();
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

/// @verify=MB.P3.4 — capture_scale, color_scheme, wait_for_selector, slow_mo_ms, timeout_ms
/// and quality_preset apply to the capture and are recorded. Headed capture is refused by type:
/// `headful: true`, top-level `headless: false` and `recording_config.headless: false` all carry
/// the field-scoped code `headful_not_supported` (owner decision 2026-12-17, #2438 narrowed).
#[tokio::test]
async fn capture_options_apply() {
    let config = scratch("capture-options");
    let base = json!({
        "html": "<!doctype html><html><head><style>\
            html,body{margin:0;height:100%;background:#ff0000}\
            @media (prefers-color-scheme: dark){html,body{background:#0000ff}}\
            </style></head><body><script>\
            setTimeout(function(){var d=document.createElement('div');d.id='ready';document.body.appendChild(d);},50);\
            </script></body></html>",
        "part_id": "opts",
        "width": 320,
        "height": 240,
        "duration_ms": 400,
        "fps": 2,
        "recording_config": {
            "capture_scale": 1.5,
            "color_scheme": "dark",
            "wait_for_selector": "#ready",
            "slow_mo_ms": 5,
            "timeout_ms": 5000,
            "quality_preset": "preview",
        },
    });
    // Pure typed refusals run before the tool precondition: Plan::parse owns them.
    // Mutation control: if headful/headed requests were accepted, each `expect_err` below
    // fails (the old test asserted an echoed `headless: false` capture instead).
    for (field, extra) in [
        ("headful", json!({"headful": true})),
        ("headless", json!({"headless": false})),
        (
            "recording_config.headless",
            json!({"recording_config": {
                "capture_scale": 1.5,
                "color_scheme": "dark",
                "headless": false,
            }}),
        ),
    ] {
        let mut params = base.clone();
        for (key, value) in extra.as_object().expect("an object") {
            params[key] = value.clone();
        }
        let error = record(&params, &config)
            .await
            .expect_err("a headed recording must be refused");
        let message = error.to_string();
        assert!(
            message.contains("headful_not_supported"),
            "{field}: {message}"
        );
        assert!(
            !message.contains("invalid parameters"),
            "{field}: {message}"
        );
    }

    require_browser_tools();
    let result = record(&base, &config)
        .await
        .expect("the capture options recording completes");
    assert_eq!(result["capture_scale"], json!(1.5), "{result}");
    assert_eq!(result["color_scheme"], json!("dark"), "{result}");
    assert_eq!(result["headless"], json!(true), "{result}");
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
    require_browser_tools();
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

// ── DF-U1 scripted live-time recording and capture options ──────────────────────────────

/// Route-aware loopback server: `/` and `/bootstrap` serve the bootstrap page, every other path
/// serves the main page.
fn spawn_origin_server(bootstrap: &'static str, main: &'static str) -> u16 {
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
            });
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
            "stream=codec_name,pix_fmt,width,height,r_frame_rate,avg_frame_rate,profile",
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
<input id="email" type="email">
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
  document.getElementById('email').addEventListener('input', (event) => {
    if (event.target.value === 'ada@example.test' && state === 'first|Ada|') {
      state += 'ada@example.test|';
      log.textContent = state;
    }
  });
  document.getElementById('second').addEventListener('click', () => {
    if (state === 'first|Ada|ada@example.test|') {
      state += 'second';
      log.textContent = state;
    }
  });
</script>
</body></html>
"#;

/// @verify=DF-U1.1 — a scripted `goto`/`click`/`fill`/`click`/`mark` flow executes in order over
/// one live-time recording and emits the chapter mark.
/// @verify=DV2-3.2 — a scripted fill works on an email input without a selection-range error.
#[tokio::test]
async fn scripted_steps_record_one_flow() {
    require_browser_tools();
    let port = spawn_page_server(FLOW_PAGE);
    let config = scratch("scripted-flow");
    let params = json!({
        "steps": [
            {"kind": "goto", "url": format!("http://127.0.0.1:{port}/")},
            {"kind": "click", "selector": "#first"},
            {"kind": "fill", "selector": "#name", "text": "Ada"},
            {"kind": "fill", "selector": "#email", "text": "ada@example.test"},
            {"kind": "click", "selector": "#second"},
            {"kind": "wait_for_text", "text": "first|Ada|ada@example.test|second"},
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
        json!([
            "goto",
            "click",
            "fill",
            "fill",
            "click",
            "wait_for_text",
            "mark"
        ]),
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
/// @verify=DV2-3.1 — marks use the captured frame time, so each mark lies inside the clip.
#[tokio::test]
async fn recording_is_h264_mp4_with_marks() {
    require_browser_tools();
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
        "marks are ordered in captured-frame time: {start} -> {finale}"
    );
    let duration = result["duration_seconds"]
        .as_f64()
        .expect("the encoded duration is a number");
    assert!(
        finale <= duration + 1e-6,
        "a frame-aligned mark lies inside the encoded clip: mark {finale}s, duration {duration}s"
    );

    let info = probe_stream(&output).await;
    let stream = &info["streams"][0];
    assert_eq!(stream["codec_name"], json!("h264"), "{info}");
    assert_eq!(stream["profile"], json!("High"), "{info}");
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

/// @verify=DF-U1.4 — the capture options apply (capture_scale keeps the output canvas, dark
/// colour scheme, slow-mo, timeout, quality preset, CSP bypass and hide selectors take effect),
/// session origins seed localStorage before capture, and inline auth refuses auth_not_supported
/// with no secret.
#[tokio::test]
async fn capture_options_and_origins_apply() {
    // Pure refusal assertions run before the tool precondition so they are always exercised.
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

    require_browser_tools();

    const BOOTSTRAP: &str = "<!doctype html><html><body>bootstrap</body></html>";
    const MAIN: &str = r#"<!doctype html>
<html><head><meta charset="utf-8">
<style>html, body { margin: 0; min-height: 100%; background: #101820; color: #ffffff; }</style></head>
<body>
<div id="origins">pending</div>
<div id="theme">pending</div>
<div id="hidden-state">pending</div>
<div id="banner" class="secret-banner">banner</div>
<div style="height:2000px"></div>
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

    let (webhook_port, captured) = spawn_webhook();
    let params = json!({
        "steps": [
            {"kind": "goto", "url": format!("http://127.0.0.1:{port}/app")},
            {"kind": "wait_for_text", "text": "origin-seeded"},
            {"kind": "wait_for_text", "text": "dark-mode"},
            {"kind": "wait_for_text", "text": "banner-hidden"},
            {"kind": "capture_document", "name": "captured"},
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
        "hide_selectors": [".secret-banner"],
        "record_clips": true,
        "clip_dwell_ms": 300,
        "output_format": "mp4",
        "webhook_url": format!("http://127.0.0.1:{webhook_port}/hook"),
        "scroll_config": {
            "enabled": true,
            "speed_px_per_second": 2000,
            "start_delay_seconds": 0,
            "end_delay_seconds": 0
        }
    });
    let result = record(&params, &config)
        .await
        .expect("the scripted capture with options and origins completes");
    assert_eq!(result["capture"], json!("live_time"), "{result}");
    assert_eq!(
        result["session"],
        json!({"applied": true, "cookies": 1, "origins": 1}),
        "{result}"
    );
    assert_eq!(result["marks"][0]["key"], json!("ready"), "{result}");
    assert!(
        result["final_scroll_y"].as_f64().unwrap_or(0.0) > 0.0,
        "scroll_config auto-scroll applied: {result}"
    );
    assert_eq!(result["scroll_config"]["enabled"], json!(true), "{result}");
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

    assert_eq!(result["clips"], json!(["ready.mp4"]), "{result}");
    let clip = config.out_dir.join("ready.mp4");
    assert!(
        clip.is_file(),
        "the named clip was written next to the video"
    );
    assert_eq!(probe_size(&clip).await, (320, 240));
    assert_eq!(codec_name(&clip).await, "h264");
    let documents = result["documents"].as_array().expect("documents is a list");
    assert!(
        documents
            .iter()
            .any(|document| document["file"] == json!("captured.html")),
        "the captured document is reported: {result}"
    );
    assert!(
        config.out_dir.join("captured.html").is_file(),
        "the captured document was written next to the video"
    );

    let raw = captured.lock().expect("webhook capture").clone();
    let delivered = webhook_body(&raw);
    assert_eq!(delivered["output"], json!("opts001.mp4"), "{delivered}");

    let output = config.out_dir.join("opts001.mp4");
    assert!(output.is_file(), "the recording exists at {output:?}");
    let info = probe_stream(&output).await;
    let stream = &info["streams"][0];
    assert_eq!(stream["width"], json!(320), "{info}");
    assert_eq!(stream["height"], json!(240), "{info}");
}

// ── RUP-SHORTCUT.4 remote URL options run through the live CDP path ─────────────────────

/// A remote page whose top strip is red and the rest green, tall enough to scroll.
const REMOTE_SCROLL_PAGE: &str = r#"<!doctype html>
<html><head><style>
html, body { margin: 0; padding: 0; }
#top { height: 40px; background: #ff0000; }
#bottom { height: 1600px; background: #00ff00; }
</style></head><body><div id="top"></div><div id="bottom"></div></body></html>
"#;

/// A remote page whose button appears after a delay and turns the page green when clicked.
const REMOTE_INTERACTION_PAGE: &str = r#"<!doctype html>
<html><head><style>
html, body { margin: 0; height: 100%; background: #ff0000; }
#go { position: absolute; left: 10px; top: 10px; width: 100px; height: 50px; }
</style></head><body><script>
setTimeout(function () {
  var button = document.createElement('button');
  button.id = 'go';
  button.textContent = 'go';
  button.addEventListener('click', function () {
    document.body.style.background = '#00ff00';
  });
  document.body.appendChild(button);
}, 150);
</script></body></html>
"#;

/// covers RUP-SHORTCUT.4 — a remote-URL `scroll_config` is applied through the live path, its
/// result is truthful, and removing the application leaves the page unscrolled (negative control).
#[tokio::test]
async fn remote_scroll_config_is_applied_live() {
    require_browser_tools();
    let port = spawn_page_server(REMOTE_SCROLL_PAGE);
    let config = scratch("remote-scroll");
    let params = json!({
        "url": format!("http://127.0.0.1:{port}/"),
        "allow_network": true,
        "allow_private_network": true,
        "part_id": "remote-scroll",
        "width": 320,
        "height": 240,
        "duration_ms": 1000,
        "fps": 5,
        "scroll_config": {
            "enabled": true,
            "speed_px_per_second": 5000,
            "start_delay_seconds": 0,
            "end_delay_seconds": 0,
        },
    });
    let result = record(&params, &config)
        .await
        .expect("the remote scrolling recording completes");
    assert_eq!(result["capture"], json!("live_time"), "{result}");
    assert_eq!(result["scroll_config"]["enabled"], json!(true), "{result}");
    assert!(
        result["final_scroll_y"].as_f64().unwrap_or(0.0) > 100.0,
        "the live auto-scroll moved the page: {result}"
    );
    let output = config.out_dir.join("remote-scroll.mp4");
    let (r, g, b) = pixel_at(&output, 0.0).await;
    assert!(
        r > 180 && g < 70 && b < 70,
        "the first frame is the unscrolled red top: {r},{g},{b}"
    );
    // Sample an interior frame: live-time capture can end one cadence short under shard load,
    // and seeking to the final frame's exact timestamp then yields no pixel.
    let (r, g, b) = pixel_at(&output, 0.4).await;
    assert!(
        g > 180 && r < 70 && b < 70,
        "the scrolled frame reached the green section: {r},{g},{b}"
    );

    // Negative control: the same remote page without scroll_config stays at the red top.
    // If the remote application were removed, the assertions above would stay red and fail.
    let mut control = params;
    control
        .as_object_mut()
        .expect("an object")
        .remove("scroll_config");
    control["part_id"] = json!("remote-scroll-control");
    let control_result = record(&control, &config)
        .await
        .expect("the unscrolled control records");
    assert!(
        control_result.get("scroll_config").is_none(),
        "no scroll config was requested: {control_result}"
    );
    let control_output = config.out_dir.join("remote-scroll-control.mp4");
    let (r, g, b) = pixel_at(&control_output, 0.4).await;
    assert!(
        r > 180 && g < 70 && b < 70,
        "the control frame stays red: {r},{g},{b}"
    );
}

/// covers RUP-SHORTCUT.4 — remote `interaction_steps` (wait, click) run through the live path and
/// change the frame; a control without the steps stays red (mutation control).
#[tokio::test]
async fn remote_interaction_steps_are_applied_live() {
    require_browser_tools();
    let port = spawn_page_server(REMOTE_INTERACTION_PAGE);
    let config = scratch("remote-steps");
    let params = json!({
        "url": format!("http://127.0.0.1:{port}/"),
        "allow_network": true,
        "allow_private_network": true,
        "part_id": "remote-steps",
        "width": 320,
        "height": 240,
        "duration_ms": 1200,
        "fps": 5,
        "recording_config": {
            "interaction_steps": [
                {"action": "wait", "selector": "#go", "timeout_ms": 2000, "hold_ms": 0},
                {"action": "click", "selector": "#go", "timeout_ms": 2000, "hold_ms": 0},
            ],
        },
    });
    let result = record(&params, &config)
        .await
        .expect("the remote interaction recording completes");
    assert_eq!(result["capture"], json!("live_time"), "{result}");
    assert_eq!(result["interaction_steps"], json!(2), "{result}");
    assert_eq!(
        result["steps"],
        json!(["wait_for_selector", "click"]),
        "{result}"
    );
    let output = config.out_dir.join("remote-steps.mp4");
    // Sample an interior frame: a 1200 ms @ 5 fps live capture can finish at 5 frames (1.0 s)
    // under shard load, so seeking to exactly 1.000 s can land past the last frame.
    let (r, g, b) = pixel_at(&output, 0.5).await;
    assert!(
        g > 180 && r < 70 && b < 70,
        "the click turned the page green: {r},{g},{b}"
    );

    // Negative control: without interaction_steps the remote page records through the virtual
    // path and never turns green; removing the live translation would fail the assertion above.
    let mut control = params;
    control
        .as_object_mut()
        .expect("an object")
        .remove("recording_config");
    control["part_id"] = json!("remote-steps-control");
    let control_result = record(&control, &config)
        .await
        .expect("the unclicked control records");
    assert!(
        control_result.get("interaction_steps").is_none(),
        "{control_result}"
    );
    let (r, g, b) = pixel_at(&config.out_dir.join("remote-steps-control.mp4"), 0.5).await;
    assert!(
        r > 180 && g < 70 && b < 70,
        "the control frame stays red: {r},{g},{b}"
    );
}

// ── RUP-SHORTCUT.5 step timeout, wait and capture warnings ──────────────────────────────

/// covers RUP-SHORTCUT.5 — a selector that appears after a delay is polled for up to
/// `timeout_ms`, and the click applies once it exists (mutation control: the old synchronous
/// script checked at load, found nothing and never clicked).
#[tokio::test]
async fn delayed_selector_is_polled_within_timeout() {
    require_browser_tools();
    let config = scratch("delayed-selector");
    let html = "<!doctype html><html><head><style>\
        html,body{margin:0;height:100%;background:#ff0000}\
        </style></head><body><script>\
        setTimeout(function(){var b=document.createElement('button');b.id='late';\
        b.style.position='absolute';b.style.left='10px';b.style.top='10px';\
        b.style.width='80px';b.style.height='40px';\
        b.addEventListener('click',function(){document.body.style.background='#00ff00';});\
        document.body.appendChild(b);},150);\
        </script></body></html>";
    let params = json!({
        "html": html,
        "part_id": "delayed",
        "width": 320,
        "height": 240,
        "duration_ms": 800,
        "fps": 4,
        "recording_config": {
            "interaction_steps": [
                {"action": "wait", "selector": "#late", "timeout_ms": 1000, "hold_ms": 0},
                {"action": "click", "selector": "#late", "timeout_ms": 1000, "hold_ms": 0},
            ],
        },
    });
    let result = record(&params, &config)
        .await
        .expect("the delayed-selector recording completes");
    assert_eq!(result["interaction_steps"], json!(2), "{result}");
    assert!(
        result.get("warnings").is_none(),
        "the delayed selector was found within its timeout: {result}"
    );
    let (r, g, b) = pixel_at(&config.out_dir.join("delayed.mp4"), 0.5).await;
    assert!(
        g > 180 && r < 70 && b < 70,
        "the click on the delayed selector turned the page green: {r},{g},{b}"
    );
}

/// covers RUP-SHORTCUT.5 — a missing selector times out into a warning naming step, action,
/// selector and timeout, is skipped, and the later step still applies.
#[tokio::test]
async fn missing_selector_warns_and_later_step_still_applies() {
    require_browser_tools();
    let config = scratch("missing-selector");
    let html = "<!doctype html><html><head><style>\
        html,body{margin:0;height:100%;background:#ff0000}\
        #real{position:absolute;left:10px;top:10px;width:80px;height:40px}\
        </style></head><body>\
        <button id=\"real\" onclick=\"document.body.style.background='#00ff00'\">Go</button>\
        </body></html>";
    let params = json!({
        "html": html,
        "part_id": "missing",
        "width": 320,
        "height": 240,
        "duration_ms": 800,
        "fps": 5,
        "recording_config": {
            "interaction_steps": [
                {"action": "click", "selector": "#missing", "timeout_ms": 200, "hold_ms": 0},
                {"action": "click", "selector": "#real", "timeout_ms": 500, "hold_ms": 0},
            ],
        },
    });
    let result = record(&params, &config)
        .await
        .expect("the recording completes despite the missed step");
    let warnings = result["warnings"].as_array().expect("a warnings array");
    assert_eq!(warnings.len(), 1, "{result}");
    assert_eq!(warnings[0]["step"], json!(0), "{result}");
    assert_eq!(warnings[0]["action"], json!("click"), "{result}");
    assert_eq!(warnings[0]["selector"], json!("#missing"), "{result}");
    assert_eq!(warnings[0]["timeout_ms"], json!(200), "{result}");
    let (r, g, b) = pixel_at(&config.out_dir.join("missing.mp4"), 0.6).await;
    assert!(
        g > 180 && r < 70 && b < 70,
        "the later step still applied after the warning: {r},{g},{b}"
    );
}

/// covers RUP-SHORTCUT.5 — a failing screen-capture step (bad goto, missing click target and
/// missed wait) records warnings while its screenshot still lands.
#[tokio::test]
async fn screen_capture_failures_warn_and_screenshot_still_lands() {
    require_browser_tools();
    let config = scratch("screen-warnings");
    let params = json!({
        "html": "<!doctype html><html><body style=\"margin:0;height:100%;background:#ff0000\"></body></html>",
        "part_id": "screenwarn",
        "width": 320,
        "height": 240,
        "timeout_ms": 1000,
        "steps": [
            {"goto": "file:///nonexistent-conveyor-screen-page.html", "capture_id": "bad-goto"},
            {
                "action": "click",
                "selector": "#nosuch",
                "wait_for": "#never",
                "capture_id": "errors",
            },
        ],
    });
    let result = record(&params, &config)
        .await
        .expect("the screen recording completes with warnings");
    let warnings = result["warnings"].as_array().expect("a warnings array");
    let actions: Vec<&str> = warnings
        .iter()
        .filter_map(|warning| warning["action"].as_str())
        .collect();
    assert!(actions.contains(&"goto"), "{warnings:?}");
    assert!(actions.contains(&"click"), "{warnings:?}");
    assert!(actions.contains(&"wait_for"), "{warnings:?}");
    let click = warnings
        .iter()
        .find(|warning| warning["action"] == json!("click"))
        .expect("the click warning");
    assert_eq!(click["step"], json!(1), "{click}");
    assert_eq!(click["selector"], json!("#nosuch"), "{click}");
    let wait_for = warnings
        .iter()
        .find(|warning| warning["action"] == json!("wait_for"))
        .expect("the wait_for warning");
    assert_eq!(wait_for["selector"], json!("#never"), "{wait_for}");
    assert_eq!(wait_for["timeout_ms"], json!(1000), "{wait_for}");
    assert_eq!(
        result["captures"].as_array().map(Vec::len),
        Some(2),
        "{result}"
    );
    for name in ["bad-goto.png", "errors.png"] {
        let path = config.out_dir.join(name);
        assert!(path.is_file(), "{name} must land despite the warning");
        assert!(
            std::fs::metadata(&path).expect("metadata").len() > 0,
            "{name} is non-empty"
        );
    }
}
