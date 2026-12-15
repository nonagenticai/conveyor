//! `media.verify_selectors` (#2745): the live browser selector probe, first-match ordering
//! hazards, sealed authenticated login with an OTP challenge, hidden chrome with CSP bypass and
//! the stored screenshot references.
//!
//! @verify=SEL.4 — an earlier matching element is reported as a first-match ordering hazard, and
//! a selector with one visible match and no earlier match is marked click-safe.
//! @verify=SEL.5 — a sealed login session with an OTP challenge reaches a protected page and
//! hides the configured chrome; each requested scene id has its stored screenshot reference.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use conveyor_media::browser::{record, selector_probe};
use conveyor_media::common::Config;
use serde_json::{Value, json};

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
        "conveyor-media-selector-probe-{tag}-{}-{nanos}",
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

/// One-page loopback server for the ordering fixture.
fn spawn_page_server(page: &'static str) -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut request = [0u8; 4096];
            let _ = stream.read(&mut request);
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{page}",
                page.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    port
}

const ORDERING_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Hazard fixture</title></head>
<body>
<button id="earlier" class="action" type="button">Earlier</button>
<button id="target" class="action" type="button">Target</button>
<button id="unique" class="unique-action" type="button">Unique</button>
</body></html>
"#;

/// @verify=SEL.4 — a selector matching an earlier element and the intended target records the
/// ordering hazard and is not click-safe; a unique visible selector is click-safe.
#[tokio::test]
async fn first_match_ordering_hazard_is_reported() {
    if chrome().is_none() {
        eprintln!("Chrome missing; skipping the selector ordering probe");
        return;
    }
    let port = spawn_page_server(ORDERING_PAGE);
    let config = scratch("ordering");
    let params = json!({
        "pages": [{
            "id": "hazard",
            "url": format!("http://127.0.0.1:{port}/"),
            "scene_id": "hazard"
        }],
        "selectors": [
            {
                "id": "ambiguous",
                "page": "hazard",
                "element": "Target action",
                "selector": ".action",
                "expected_status": "proven_live",
                "click_target": true
            },
            {
                "id": "unique",
                "page": "hazard",
                "element": "Unique action",
                "selector": ".unique-action",
                "expected_status": "proven_live",
                "click_target": true
            }
        ],
        "allow_network": true,
        "allow_private_network": true,
        "deployed_sha": "sha-sel4"
    });
    let result = selector_probe::probe(&params, &config)
        .await
        .expect("the ordering probe completes");
    assert!(config.out_dir.join("corpus.json").is_file());
    assert!(config.out_dir.join("browser-pass.md").is_file());
    assert!(config.out_dir.join("hazard.png").is_file());
    let corpus: Value = serde_json::from_slice(
        &std::fs::read(config.out_dir.join("corpus.json")).expect("the stored corpus"),
    )
    .expect("the corpus is JSON");
    let rows = corpus["rows"].as_array().expect("rows");
    let ambiguous = rows
        .iter()
        .find(|row| row["id"] == json!("ambiguous"))
        .expect("ambiguous row");
    assert_eq!(ambiguous["status"], json!("proven_live"), "{corpus}");
    assert_eq!(ambiguous["match_count"], json!(2), "{ambiguous}");
    assert_eq!(ambiguous["visible_count"], json!(2), "{ambiguous}");
    assert_eq!(
        ambiguous["click_safe"],
        json!(false),
        "the hazard row is not click-safe: {ambiguous}"
    );
    assert_eq!(
        ambiguous["ordering_hazard"]["kind"],
        json!("first_match_precedes"),
        "{ambiguous}"
    );
    let unique = rows
        .iter()
        .find(|row| row["id"] == json!("unique"))
        .expect("unique row");
    assert_eq!(unique["status"], json!("proven_live"), "{corpus}");
    assert_eq!(unique["match_count"], json!(1), "{unique}");
    assert_eq!(unique["visible_count"], json!(1), "{unique}");
    assert_eq!(
        unique["click_safe"],
        json!(true),
        "a unique visible match is click-safe: {unique}"
    );
    assert!(
        unique["ordering_hazard"].is_null(),
        "no ordering hazard: {unique}"
    );
    assert_eq!(corpus["counts"]["total"], json!(2), "{corpus}");
    assert_eq!(result["counts"]["total"], json!(2), "{result}");
}

const TOTP_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
const LOGIN_PASSWORD: &str = "fixture-password-f7";

const LOGIN_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Login</title></head>
<body>
<input id="user"><input id="pass" type="password">
<button id="signin" type="button">Sign in</button>
<div id="otp-box" style="display:none">
  <input id="otp" autocomplete="one-time-code">
  <button id="otp-submit" type="button">Verify</button>
</div>
<p id="login-error"></p>
<script>
document.getElementById('signin').addEventListener('click', () => {
  const user = document.getElementById('user').value;
  const pass = document.getElementById('pass').value;
  if (user === 'alice' && pass === 'fixture-password-f7') {
    document.getElementById('otp-box').style.display = 'block';
  } else {
    document.getElementById('login-error').textContent = 'bad credentials';
  }
});
document.getElementById('otp-submit').addEventListener('click', async () => {
  const code = document.getElementById('otp').value;
  const response = await fetch('/verify?code=' + encodeURIComponent(code));
  if (response.ok) {
    document.cookie = 'sid=ok; path=/';
    window.location.href = '/app';
  } else {
    document.getElementById('login-error').textContent = 'bad code';
  }
});
</script></body></html>
"#;

const PROTECTED_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Protected app</title>
<link rel="stylesheet" href="/site.css">
</head><body>
<div class="env-bar"></div>
<h1 id="protected-title">Protected dashboard</h1>
<button id="protected-action" type="button">Continue</button>
</body></html>
"#;

const SITE_CSS: &str = ".env-bar { display: block; width: 400px; height: 160px; background: #ff0000; }\nbody { margin: 0; background: #ffffff; }\n";

fn query_param(target: &str, name: &str) -> Option<String> {
    let query = target.split_once('?')?.1;
    for pair in query.split('&') {
        if let Some((key, value)) = pair.split_once('=')
            && key == name
        {
            return Some(percent_decode(value));
        }
    }
    None
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok();
            if let Some(hex) = hex
                && let Ok(value) = u8::from_str_radix(hex, 16)
            {
                out.push(value);
                index += 3;
                continue;
            }
        }
        if byte == b'+' {
            out.push(b' ');
        } else {
            out.push(byte);
        }
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Loopback fixture for the authenticated pass: `/login` poses a password + TOTP challenge,
/// `/verify` checks the RFC 6238 code, and `/app` is served only with the `sid=ok` cookie under a
/// strict CSP that the injected hide CSS needs `Page.setBypassCSP` to overcome.
fn spawn_auth_server() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let mut request = [0u8; 8192];
                let read = stream.read(&mut request).unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..read]);
                let request_line = request.lines().next().unwrap_or("");
                let target = request_line.split_whitespace().nth(1).unwrap_or("/");
                let path = target.split('?').next().unwrap_or(target);
                let lowercase = request.to_ascii_lowercase();
                let (status, content_type, extra_headers, body) = match path {
                    "/login" => (
                        "200 OK",
                        "text/html; charset=utf-8",
                        "",
                        LOGIN_PAGE.to_string(),
                    ),
                    "/site.css" => (
                        "200 OK",
                        "text/css; charset=utf-8",
                        "",
                        SITE_CSS.to_string(),
                    ),
                    "/app" => {
                        if lowercase.contains("cookie:") && lowercase.contains("sid=ok") {
                            (
                                "200 OK",
                                "text/html; charset=utf-8",
                                "content-security-policy: default-src 'self'; style-src 'self'; \
                                 script-src 'self'\r\n",
                                PROTECTED_PAGE.to_string(),
                            )
                        } else {
                            (
                                "403 Forbidden",
                                "text/plain; charset=utf-8",
                                "",
                                "not authenticated".to_string(),
                            )
                        }
                    }
                    "/verify" => {
                        let code = query_param(target, "code").unwrap_or_default();
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|elapsed| elapsed.as_secs())
                            .unwrap_or(0);
                        let valid = [now.saturating_sub(30), now, now + 30].iter().any(|secs| {
                            record::totp_code_at(TOTP_SECRET, *secs).ok().as_deref()
                                == Some(code.as_str())
                        });
                        if valid {
                            ("200 OK", "text/plain; charset=utf-8", "", "ok".to_string())
                        } else {
                            (
                                "401 Unauthorized",
                                "text/plain; charset=utf-8",
                                "",
                                "bad".to_string(),
                            )
                        }
                    }
                    other => (
                        "404 Not Found",
                        "text/plain; charset=utf-8",
                        "",
                        format!("missing {other}"),
                    ),
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\n{extra_headers}content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            });
        }
    });
    port
}

/// @verify=SEL.5 — a sealed login with an OTP challenge reaches the protected page; the
/// protected selector is proven_live, the hidden `.env-bar` is absent from the screenshot, and
/// the requested scene id has its stored screenshot reference.
#[tokio::test]
async fn authenticated_probe_uses_sealed_login_and_hides_chrome() {
    if chrome().is_none() {
        eprintln!("Chrome missing; skipping the authenticated selector probe");
        return;
    }
    let port = spawn_auth_server();
    let config = scratch("authenticated");
    let login = json!({
        "url": format!("http://127.0.0.1:{port}/login"),
        "username": "alice",
        "password": LOGIN_PASSWORD,
        "username_selector": "#user",
        "password_selector": "#pass",
        "submit_selector": "#signin",
        "success_selector": "#protected-title",
        "timeout_ms": 30000,
        "otp": {
            "otp_selector": "#otp",
            "submit_selector": "#otp-submit",
            "totp_secret": TOTP_SECRET
        }
    });
    std::fs::write(config.work_dir.join("inputs/login.json"), login.to_string())
        .expect("write the sealed login document");
    let params = json!({
        "pages": [{
            "id": "app",
            "url": format!("http://127.0.0.1:{port}/app"),
            "scene_id": "protected",
            "requires_auth": true
        }],
        "selectors": [
            {
                "id": "protected-title",
                "page": "app",
                "element": "Protected title",
                "selector": "#protected-title",
                "expected_status": "proven_live",
                "click_target": true
            },
            {
                "id": "chrome-bar",
                "page": "app",
                "element": "Environment bar",
                "selector": ".env-bar",
                "expected_status": "proven_live"
            }
        ],
        "hidden_selectors": [".env-bar"],
        "bypass_csp": true,
        "allow_network": true,
        "allow_private_network": true,
        "login": "inputs/login.json",
        "deployed_sha": "sha-sel5"
    });
    let result = selector_probe::probe(&params, &config)
        .await
        .expect("the authenticated probe completes");
    let corpus: Value = serde_json::from_slice(
        &std::fs::read(config.out_dir.join("corpus.json")).expect("the stored corpus"),
    )
    .expect("the corpus is JSON");
    let rows = corpus["rows"].as_array().expect("rows");
    let protected = rows
        .iter()
        .find(|row| row["id"] == json!("protected-title"))
        .expect("protected row");
    assert_eq!(protected["status"], json!("proven_live"), "{corpus}");
    assert_eq!(protected["match_count"], json!(1), "{protected}");
    assert_eq!(protected["visible_count"], json!(1), "{protected}");
    assert_eq!(protected["click_safe"], json!(true), "{protected}");
    assert_eq!(
        protected["page_title"],
        json!("Protected app"),
        "{protected}"
    );
    let chrome_bar = rows
        .iter()
        .find(|row| row["id"] == json!("chrome-bar"))
        .expect("chrome row");
    assert_eq!(chrome_bar["match_count"], json!(1), "{chrome_bar}");
    assert_eq!(
        chrome_bar["visible_count"],
        json!(0),
        "the hidden chrome is not visible: {chrome_bar}"
    );
    let pages = corpus["pages"].as_array().expect("pages");
    let screenshots = pages[0]["screenshots"].as_array().expect("screenshots");
    assert_eq!(screenshots.len(), 1, "{corpus}");
    assert_eq!(screenshots[0]["scene_id"], json!("protected"), "{corpus}");
    assert_eq!(screenshots[0]["file"], json!("protected.png"), "{corpus}");
    assert_eq!(
        screenshots[0]["sha256"].as_str().map(str::len),
        Some(64),
        "{corpus}"
    );
    assert_eq!(
        result["screenshots"][0]["file"],
        json!("protected.png"),
        "{result}"
    );
    let png = std::fs::read(config.out_dir.join("protected.png")).expect("the stored screenshot");
    let decoded = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
        .expect("the screenshot is a PNG")
        .to_rgba8();
    let mut red_pixels = 0usize;
    for pixel in decoded.pixels() {
        let [red, green, blue, _] = pixel.0;
        if red > 200 && green < 80 && blue < 80 {
            red_pixels += 1;
        }
    }
    assert_eq!(
        red_pixels, 0,
        "the hidden .env-bar must be absent from the screenshot"
    );
    assert!(
        !config.work_dir.join("inputs/login.json").exists(),
        "the sealed login document is deleted after the read"
    );
    let browser_pass = std::fs::read_to_string(config.out_dir.join("browser-pass.md"))
        .expect("the browser pass document");
    let rendered = format!("{result}\n{corpus}\n{browser_pass}");
    assert!(
        !rendered.contains(LOGIN_PASSWORD),
        "the password never appears in the result or documents"
    );
    assert!(
        !rendered.contains(TOTP_SECRET),
        "the TOTP secret never appears in the result or documents"
    );
}
