//! #2711 U7 — `poll_http`, `extract_regex`, variable `goto` and `capture_document` in the shared
//! browser step engine.
//!
//! The poll/extract/capture assertions run unconditionally against an ephemeral loopback HTTP
//! fixture. The browser part (a real Chromium launched over CDP, steps executed with the variable
//! table) skips gracefully when no Chrome binary is installed.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use conveyor_media::browser::cdp;
use conveyor_media::browser::poll;
use conveyor_media::browser::steps;
use serde_json::json;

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

fn scratch(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-steps-poll-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&base).expect("create the scratch directory");
    base
}

struct FixtureServer {
    port: u16,
}

impl FixtureServer {
    fn start() -> Self {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
        let port = listener.local_addr().expect("the loopback port").port();
        let link = format!("http://127.0.0.1:{port}/confirm?token=confirm-abc123");
        let browser_link = format!("http://127.0.0.1:{port}/confirm?token=confirm-browser-xyz");
        std::thread::spawn(move || {
            let mut token_hits = 0u32;
            let mut token_open_hits = 0u32;
            let mut status_hits = 0u32;
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                // The hit counts need one connection at a time, so a spare connection on which the
                // browser sends nothing may hold the others only this long.
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let mut request = [0u8; 2048];
                let read = stream.read(&mut request).unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..read]);
                let path = request.split_whitespace().nth(1).unwrap_or("/").to_string();
                let (status, content_type, body) = if path == "/token" {
                    token_hits += 1;
                    if token_hits < 3 {
                        ("200 OK", "text/plain", "pending".to_string())
                    } else {
                        (
                            "200 OK",
                            "text/html",
                            format!(
                                "<!doctype html><html><body><p>ready</p><a id=\"link\" \
                                 href=\"{link}\">Confirm</a></body></html>"
                            ),
                        )
                    }
                } else if path == "/token-open" {
                    token_open_hits += 1;
                    if token_open_hits < 3 {
                        ("200 OK", "text/plain", "pending".to_string())
                    } else {
                        (
                            "200 OK",
                            "text/html",
                            format!(
                                "<!doctype html><html><body><p>ready</p><a id=\"link\" \
                                 href=\"{browser_link}\">Confirm</a></body></html>"
                            ),
                        )
                    }
                } else if path == "/status" {
                    status_hits += 1;
                    if status_hits < 2 {
                        (
                            "200 OK",
                            "application/json",
                            "{\"status\":\"pending\"}".to_string(),
                        )
                    } else {
                        (
                            "200 OK",
                            "application/json",
                            "{\"status\":\"ready\"}".to_string(),
                        )
                    }
                } else if path.starts_with("/confirm") {
                    (
                        "200 OK",
                        "text/html",
                        format!(
                            "<!doctype html><html><head><title>Confirmation</title></head>\
                             <body><h1>Confirmation complete</h1><p>path {path}</p></body></html>"
                        ),
                    )
                } else {
                    ("404 Not Found", "text/plain", "not found".to_string())
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        Self { port }
    }
}

/// @verify=DF-U7.1 — `poll_http` waits out two pending responses, `extract_regex` binds the
/// confirmation link, a variable `goto` opens it and `capture_document` stores the page HTML.
#[tokio::test]
async fn poll_http_extract_and_capture_document() {
    let server = FixtureServer::start();
    let policy = poll::NetworkPolicy::granted();

    // 1. poll_http until_text: the fixture says `pending` twice and only then returns the link.
    let token_url = format!("http://127.0.0.1:{}/token", server.port);
    let token_request = poll::PollRequest {
        url: &token_url,
        until_jsonpath: None,
        until_text: Some("ready"),
        interval_ms: 10,
        timeout_ms: 5_000,
    };
    let outcome = poll::poll_http(&token_request, &policy)
        .await
        .expect("poll_http waits for the ready response");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert!(
        outcome.attempts >= 3,
        "the fixture answered pending on the first two polls: attempts={}",
        outcome.attempts
    );
    let expected_link = format!(
        "http://127.0.0.1:{}/confirm?token=confirm-abc123",
        server.port
    );
    assert!(outcome.body.contains(&expected_link), "{}", outcome.body);

    // 2. extract_regex binds the link into a variable; {{name}} interpolation resolves it.
    let extracted = poll::extract_regex(&outcome.body, r#"href="([^"]+)""#, None)
        .expect("the href capture matches");
    assert_eq!(extracted, expected_link);
    let mut variables = poll::Variables::new();
    variables.insert("confirm_url".to_string(), extracted.clone());
    assert_eq!(
        poll::interpolate("{{confirm_url}}", &variables).expect("interpolate"),
        expected_link
    );

    // 3. until_jsonpath: the JSON fixture flips from pending to ready on the second poll.
    let status_url = format!("http://127.0.0.1:{}/status", server.port);
    let status_request = poll::PollRequest {
        url: &status_url,
        until_jsonpath: Some("$.status==\"ready\""),
        until_text: None,
        interval_ms: 10,
        timeout_ms: 5_000,
    };
    let status_outcome = poll::poll_http(&status_request, &policy)
        .await
        .expect("poll_http waits for the JSON status");
    assert!(
        status_outcome.attempts >= 2,
        "the status fixture answered pending once: attempts={}",
        status_outcome.attempts
    );
    assert!(
        status_outcome.body.contains("ready"),
        "{}",
        status_outcome.body
    );

    // 4. capture_document data path: the captured HTML is written and described structurally.
    let capture_base = scratch("capture");
    let out_dir = capture_base.join("out");
    let document = poll::write_capture("confirmation", &outcome.body, &out_dir)
        .expect("write the captured document");
    assert_eq!(document.name, "confirmation");
    assert_eq!(document.file, "confirmation.html");
    assert_eq!(document.content_type, "text/html");
    assert_eq!(document.bytes, outcome.body.len());
    let on_disk = std::fs::read_to_string(out_dir.join(&document.file))
        .expect("the captured document exists in out_dir");
    assert_eq!(on_disk, outcome.body);
    assert!(on_disk.contains(&expected_link));

    // 5. The shared step parser accepts the new kinds and the variable goto.
    let parsed = steps::parse_steps(&json!([
        {"kind": "poll_http", "url": token_url.clone(), "until_text": "ready", "interval_ms": 10, "timeout_ms": 5000},
        {"kind": "extract_regex", "pattern": "href=\"([^\"]+)\"", "variable": "confirm_url"},
        {"kind": "goto", "url": "{{confirm_url}}"},
        {"kind": "capture_document", "name": "confirmation"}
    ]))
    .expect("the new step kinds parse");
    let kinds: Vec<&str> = parsed.iter().map(|step| step.kind()).collect();
    assert_eq!(
        kinds,
        vec!["poll_http", "extract_regex", "goto", "capture_document"]
    );

    // 6. Browser end-to-end: Chrome drives the same flow over CDP.
    let chrome = chrome().unwrap_or_else(|| {
        panic!(
            "precondition failed: missing required tool(s): Chrome/Chromium (set CHROME_BIN or install chromium)"
        )
    });
    let flow_url = format!("http://127.0.0.1:{}/token-open", server.port);
    let base = scratch("browser");
    let out_dir = base.join("out");
    let frames_dir = base.join("work/frames");
    std::fs::create_dir_all(&out_dir).expect("create out_dir");
    std::fs::create_dir_all(&frames_dir).expect("create frames_dir");
    let profile = base.join("work/profile");
    let chrome = chrome.to_string_lossy().into_owned();
    let no_args: Vec<String> = Vec::new();
    let (mut child, mut session) = cdp::Session::launch(&chrome, &profile, &no_args)
        .await
        .expect("launch Chrome over CDP");
    let parsed = steps::parse_steps(&json!([
        {"kind": "poll_http", "url": flow_url.clone(), "until_text": "ready", "interval_ms": 10, "timeout_ms": 5000},
        {"kind": "extract_regex", "pattern": "href=\"([^\"]+)\"", "variable": "confirm_url"},
        {"kind": "goto", "url": "{{confirm_url}}"},
        {"kind": "capture_document", "name": "confirmation"}
    ]))
    .expect("the browser step list parses");
    let options = steps::LiveOptions {
        width: 320,
        height: 240,
        fps: 2,
        capture_scale: 1.0,
        slow_mo: Duration::ZERO,
        default_timeout: Duration::from_secs(5),
        max_duration: Duration::from_secs(30),
        bypass_csp: false,
        color_scheme: "light".to_string(),
        hide_css: None,
        hide_selectors: Vec::new(),
        out_dir: out_dir.clone(),
        frames_dir: frames_dir.clone(),
        scroll: None,
        fill_duration: false,
    };
    let outcome = steps::execute_scripted(&mut session, None, &parsed, &options).await;
    let _ = child.kill().await;
    let outcome = outcome.expect("the polled step flow runs");
    assert_eq!(
        outcome.steps,
        vec!["poll_http", "extract_regex", "goto", "capture_document"]
    );
    let expected_link = format!(
        "http://127.0.0.1:{}/confirm?token=confirm-browser-xyz",
        server.port
    );
    assert_eq!(
        outcome.variables.get("confirm_url").map(String::as_str),
        Some(expected_link.as_str())
    );
    let final_url = outcome.final_url.as_deref().unwrap_or("");
    assert!(
        final_url.starts_with(&format!("http://127.0.0.1:{}/confirm", server.port)),
        "final_url={final_url}"
    );
    assert_eq!(outcome.documents.len(), 1, "{:?}", outcome.documents);
    let document = &outcome.documents[0];
    assert_eq!(document.file, "confirmation.html");
    assert_eq!(document.content_type, "text/html");
    let captured = std::fs::read_to_string(out_dir.join(&document.file))
        .expect("the captured confirmation page exists");
    assert!(
        captured.contains("Confirmation complete"),
        "captured HTML: {captured}"
    );
}
