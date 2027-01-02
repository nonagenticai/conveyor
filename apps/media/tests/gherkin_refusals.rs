//! `media.run_gherkin`'s closed step table refuses an unsupported step by name — the executor
//! never imitates or quietly skips it (SPEC_V2 §5.8; conveyor#1589 bdd-exec-unsupported-step).
//!
//! @verify=bdd-exec-unsupported-step
//!
//! conveyor#4790 — the live walk scenarios in `apps/walk/features/portfolio.feature`:
//!
//! * @verify=MEETINGS-CEILING.1 the live `/meetings` scenario: a produced outcome deferred to
//!   `acceptance-blocked-by #4394`; no offline test proves it
//! * @verify=MEETINGS-CEILING.2 the live `/meetings/:id` scenario: a produced outcome deferred to
//!   `acceptance-blocked-by #4394`; no offline test proves it
//!
//! The offline scenario `@verify=MEETINGS-CEILING.3` is `a_slow_wait_reports_its_own_bound` below.

use conveyor_media::browser::gherkin;
use conveyor_media::common::config::Config;
use conveyor_media::common::process;
use serde_json::json;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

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

/// Hard-fail when a required browser/media tool is missing. Owner decision 2026-12-17 (D8):
/// a silent `return` made a missing prerequisite look like a passing real-browser test (#3437).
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

async fn codec_name(path: &std::path::Path) -> String {
    let finished = process::run(
        "ffprobe",
        &[
            "-v".to_string(),
            "error".to_string(),
            "-select_streams".to_string(),
            "v:0".to_string(),
            "-show_entries".to_string(),
            "stream=codec_name".to_string(),
            "-of".to_string(),
            "default=noprint_wrappers=1:nokey=1".to_string(),
            path.display().to_string(),
        ],
    )
    .await
    .expect("ffprobe starts");
    assert!(finished.ok(), "probe {path:?}: {}", finished.tail());
    String::from_utf8_lossy(&finished.stdout).trim().to_string()
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-contract-{tag}-{}-{nanos}",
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

#[tokio::test]
async fn an_unsupported_step_is_refused_by_name() {
    // The refusal happens before any browser starts: the step vocabulary is closed at parse.
    let feature =
        "Feature: interactions\n  Scenario: a drag\n    When I drag \"#card\" onto \"#done\"\n";
    let params = json!({
        "feature": feature,
        "target_url": "file:///tmp/page.html",
    });
    let error = gherkin::run(&params, &scratch("drag"))
        .await
        .expect_err("an unsupported step is not imitated");
    assert!(error.to_string().contains("step_not_supported"), "{error}");
    assert!(
        error
            .to_string()
            .contains("I drag \"#card\" onto \"#done\""),
        "{error}"
    );
}

const LOCATOR_PAGE: &str = r#"<!doctype html>
<html>
  <head><title>Locator fixture</title></head>
  <body>
    <button type="button">Volgende oppakken</button>
    <p><span id="start">Start hier</span></p>
    <p id="out">idle</p>
    <label for="term">Zoekterm</label>
    <input id="term">
    <input data-testid="email">
    <script>
      const join = (...parts) => parts.join('');
      const out = document.getElementById('out');
      document.querySelector('button').addEventListener('click', () => {
        out.textContent = join('actie', '-', 'voltooid');
      });
      document.getElementById('start').addEventListener('click', () => {
        out.textContent = join('tekst', '-', 'geklikt');
      });
      document.getElementById('term').addEventListener('input', (event) => {
        out.textContent = join('label', '-', event.target.value);
      });
      document.querySelector('[data-testid=email]').addEventListener('input', (event) => {
        out.textContent = join('testid', '-', event.target.value);
      });
    </script>
  </body>
</html>
"#;

/// @verify=DF-U5.1 — role/text/label/testid locators resolve against the live page and click or
/// type labelled controls that carry no id or class.
#[tokio::test]
async fn role_and_text_locators_click_labelled_controls() {
    require_browser_tools();
    let config = scratch("locators");
    let page = config.work_dir.join("locators.html");
    std::fs::write(&page, LOCATOR_PAGE).expect("write the locator fixture");
    let target = format!("file://{}", page.display());
    let feature = format!(
        "Feature: labelled controls\n  Scenario: resolve accessible locators\n    Given I open \
         \"{target}\"\n    When I click \"role=button[name=\"Volgende oppakken\"]\"\n    Then I \
         expect to see \"actie-voltooid\"\n    When I click \"text=\"Start hier\"\"\n    Then I \
         expect to see \"tekst-geklikt\"\n    When I type \"abc\" into \"label=\"Zoekterm\"\"\n    \
         Then I expect to see \"label-abc\"\n    When I type \"xyz\" into \"testid=email\"\n    Then \
         I expect to see \"testid-xyz\"\n"
    );
    let params = json!({
        "feature": feature,
        "target_url": target,
        "timeout_per_test_ms": 60000,
    });
    let report = gherkin::run(&params, &config)
        .await
        .expect("the labelled controls are driven by accessible locators");
    assert_eq!(report["passed"], json!(1), "{report}");
    assert_eq!(report["failed"], json!(0), "{report}");
    assert_eq!(
        report["scenarios"][0]["status"],
        json!("passed"),
        "{report}"
    );
}

/// @verify=DF-U5.2 — compound and ambiguous selectors are refused with a stable code before any
/// browser starts.
#[tokio::test]
async fn ambiguous_and_compound_selectors_are_refused() {
    let config = scratch("ambiguous-selector");
    for (selector, code) in [
        ("#a .b", "selector_not_supported"),
        ("div#x", "selector_not_supported"),
        ("h1, h2", "selector_not_supported"),
        ("text=Hello", "selector_ambiguous"),
        ("label=Name", "selector_ambiguous"),
        ("role=button[name=Go]", "selector_ambiguous"),
    ] {
        let feature =
            format!("Feature: selectors\n  Scenario: one\n    When I click \"{selector}\"\n");
        let params = json!({
            "feature": feature,
            "target_url": "file:///tmp/page.html",
        });
        let error = gherkin::run(&params, &config)
            .await
            .expect_err("a compound or ambiguous selector is refused before any browser starts");
        assert!(
            error.to_string().contains(code),
            "{selector}: expected {code}: {error}"
        );
        assert!(error.to_string().contains(selector), "{selector}: {error}");
    }
}

/// @verify=GHK-VIDEO — a `video: true` run encodes its captured frames to `video.mp4` (H.264) and
/// a `marks: true` run aggregates the scenario marks against the feature timeline.
#[tokio::test]
async fn a_video_run_encodes_frames_and_aggregates_marks() {
    require_browser_tools();
    let config = scratch("video-marks");
    let page = config.work_dir.join("page.html");
    std::fs::write(
        &page,
        r#"<!doctype html>
<html><head><title>Video fixture</title></head>
<body><p id="state">ready</p></body></html>
"#,
    )
    .expect("write the video fixture");
    let target = format!("file://{}", page.display());
    let feature = format!(
        "Feature: video and marks\n  Scenario: first\n    Given I open \"{target}\"\n    When I \
         mark \"done\"\n    Then I expect to see \"ready\"\n  Scenario: second\n    Given I open \
         \"{target}\"\n    When I mark \"done\"\n    Then I expect to see \"ready\"\n"
    );
    let params = json!({
        "feature": feature,
        "target_url": target,
        "timeout_per_test_ms": 60000,
        "video": true,
        "marks": true,
    });
    let report = gherkin::run(&params, &config)
        .await
        .expect("the video run passes");
    assert_eq!(report["passed"], json!(2), "{report}");
    assert_eq!(report["failed"], json!(0), "{report}");
    assert_eq!(report["video"], json!("video.mp4"), "{report}");

    let marks = report["marks"]
        .as_array()
        .expect("the report carries top-level marks");
    assert_eq!(marks.len(), 2, "{report}");
    for mark in marks {
        assert_eq!(mark["key"], json!("done"), "{mark}");
        assert!(mark["scenario"].as_str().is_some(), "{mark}");
        let at_seconds = mark["at_seconds"].as_f64().expect("at_seconds is a number");
        assert!(at_seconds.is_finite() && at_seconds >= 0.0, "{mark}");
    }

    let video = config.out_dir.join("video.mp4");
    let metadata = std::fs::metadata(&video).expect("video.mp4 is written");
    assert!(metadata.len() > 0, "video.mp4 is not empty");
    assert_eq!(codec_name(&video).await, "h264");
}

const REFUSAL_FEATURE: &str = "Feature: login\n  Scenario: page\n    Then I expect to see \"x\"\n";

fn login_doc(otp: serde_json::Value) -> serde_json::Value {
    json!({
        "url": "http://127.0.0.1:1/login",
        "username": "alice",
        "password": "SECRET-LOGIN-PASSWORD",
        "username_selector": "#email",
        "password_selector": "#password",
        "submit_selector": "#submit",
        "otp": otp,
    })
}

fn write_login(config: &Config, doc: &serde_json::Value) -> PathBuf {
    let path = config.work_dir.join("login.json");
    std::fs::write(&path, doc.to_string()).expect("write the login document");
    path
}

/// @verify=GHK-TOTP-1 — a login with a TOTP `otp` block is accepted by the closed login schema (and
/// its secret never leaks).
#[tokio::test]
async fn a_login_with_a_totp_secret_is_accepted_by_the_schema() {
    let config = scratch("totp-accepted");
    let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    let doc = login_doc(json!({
        "otp_selector": "#code",
        "submit_selector": "#verify",
        "totp_secret": secret,
    }));
    let path = write_login(&config, &doc);
    let params = json!({
        "feature": REFUSAL_FEATURE,
        "target_url": "file:///tmp/page.html",
        "login": "login.json",
    });
    // Without allow_network the http login URL is refused after the login document parsed; an
    // otp refusal or malformed-login refusal would have come first.
    let error = gherkin::run(&params, &config)
        .await
        .expect_err("the http login URL needs network egress");
    let message = error.to_string();
    assert!(message.contains("egress_denied"), "{message}");
    assert!(!message.contains("login_otp_not_supported"), "{message}");
    assert!(!message.contains("login_malformed"), "{message}");
    assert!(
        !message.contains(secret),
        "the secret is never echoed: {message}"
    );
    assert!(
        !path.exists(),
        "the login document is deleted after the read"
    );
}

/// @verify=GHK-TOTP-2 — a malformed TOTP secret is refused by field and never echoed.
#[tokio::test]
async fn a_malformed_totp_secret_is_refused_by_field_without_echoing_it() {
    let config = scratch("totp-malformed");
    let bad = "NOT-BASE32-SECRET-VALUE!!";
    let doc = login_doc(json!({
        "otp_selector": "#code",
        "submit_selector": "#verify",
        "totp_secret": bad,
    }));
    write_login(&config, &doc);
    let params = json!({
        "feature": REFUSAL_FEATURE,
        "target_url": "file:///tmp/page.html",
        "login": "login.json",
    });
    let error = gherkin::run(&params, &config)
        .await
        .expect_err("a malformed TOTP secret is refused");
    let message = error.to_string();
    assert!(message.contains("login_malformed"), "{message}");
    assert!(message.contains("login.otp.totp_secret"), "{message}");
    assert!(
        !message.contains(bad),
        "the secret is never echoed: {message}"
    );
}

/// @verify=GHK-TOTP-3 — an `otp` block with no `totp_secret` still needs a human answer and is
/// refused with the existing `login_otp_not_supported` code.
#[tokio::test]
async fn an_otp_login_without_a_totp_secret_is_still_refused() {
    let config = scratch("totp-human");
    let doc = login_doc(json!({
        "otp_selector": "#code",
        "submit_selector": "#verify",
        "wait_ms": 5000,
    }));
    write_login(&config, &doc);
    let params = json!({
        "feature": REFUSAL_FEATURE,
        "target_url": "file:///tmp/page.html",
        "login": "login.json",
    });
    let error = gherkin::run(&params, &config)
        .await
        .expect_err("a human-answered OTP is not served by gherkin");
    assert!(
        error.to_string().contains("login_otp_not_supported"),
        "{error}"
    );
}

/// @verify=GHK-TOTP-4 — the login `otp` block's closed schema still rejects unknown fields.
#[tokio::test]
async fn a_login_otp_with_an_unknown_field_is_refused() {
    let config = scratch("totp-unknown");
    let doc = login_doc(json!({
        "otp_selector": "#code",
        "submit_selector": "#verify",
        "totp_secret": "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
        "pin_length": 6,
    }));
    write_login(&config, &doc);
    let params = json!({
        "feature": REFUSAL_FEATURE,
        "target_url": "file:///tmp/page.html",
        "login": "login.json",
    });
    let error = gherkin::run(&params, &config)
        .await
        .expect_err("an unknown otp field is refused");
    let message = error.to_string();
    assert!(message.contains("login_malformed"), "{message}");
    assert!(message.contains("pin_length"), "{message}");
}

/// @verify=GHK-TOTP-5 — the shared TOTP helper matches the RFC 6238 Appendix B SHA-1 vectors.
#[test]
fn totp_codes_match_rfc_6238_vectors() {
    let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    for (unix, expected) in [
        (59_u64, "287082"),
        (1_111_111_109, "081804"),
        (1_111_111_111, "050471"),
        (1_234_567_890, "005924"),
        (2_000_000_000, "279037"),
    ] {
        let code = conveyor_media::browser::record::totp_code_at(secret, unix)
            .expect("the RFC test secret decodes");
        assert_eq!(code, expected, "vector at {unix}");
    }
}

const TOTP_LOGIN_PAGE: &str = r#"<!doctype html>
<html>
  <head><title>TOTP login fixture</title></head>
  <body>
    <div id="root"></div>
    <script>
      const root = document.getElementById('root');
      if (document.cookie.indexOf('session=ok') >= 0) {
        const ok = document.createElement('div');
        ok.id = 'authenticated';
        ok.textContent = 'authenticated';
        root.appendChild(ok);
      } else {
        root.innerHTML =
          '<input id="email" type="text">' +
          '<input id="password" type="password">' +
          '<button id="submit" type="button">Sign in</button>';
        document.getElementById('submit').addEventListener('click', () => {
          root.innerHTML =
            '<input id="otp" type="text">' +
            '<button id="verify" type="button">Verify</button>' +
            '<div id="error"></div>';
          document.getElementById('verify').addEventListener('click', () => {
            const code = document.getElementById('otp').value.trim();
            if (/^[0-9]{6}$/.test(code)) {
              document.cookie = 'session=ok; path=/';
              location.reload();
            } else {
              document.getElementById('error').textContent = 'bad code';
            }
          });
        });
      }
    </script>
  </body>
</html>
"#;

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

/// @verify=GHK-TOTP-6 — a login `otp` block with a TOTP secret answers the challenge at submit
/// time: the generated 6-digit code is typed into the challenge field, submitted and the
/// authenticated page is reached, without the secret or code entering the report.
#[tokio::test]
async fn a_totp_login_answers_the_challenge_and_lands() {
    require_browser_tools();
    let port = spawn_page_server(TOTP_LOGIN_PAGE);
    let config = scratch("totp-login");
    let url = format!("http://127.0.0.1:{port}/");
    let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    let login = json!({
        "url": url,
        "username": "alice",
        "password": "SECRET-LOGIN-PASSWORD",
        "username_selector": "#email",
        "password_selector": "#password",
        "submit_selector": "#submit",
        "success_selector": "#authenticated",
        "timeout_ms": 15000,
        "otp": {
            "otp_selector": "#otp",
            "submit_selector": "#verify",
            "totp_secret": secret,
        },
    });
    let path = write_login(&config, &login);
    let feature = format!(
        "Feature: totp login\n  Scenario: the session is authenticated\n    Given I open \
         \"{url}\"\n    Then I expect the page to have a \"#authenticated\" element\n"
    );
    let params = json!({
        "feature": feature,
        "target_url": url,
        "allow_network": true,
        "timeout_per_test_ms": 60000,
        "login": "login.json",
    });
    let report = gherkin::run(&params, &config)
        .await
        .expect("the TOTP login completes and the authenticated page is reached");
    assert_eq!(report["passed"], json!(1), "{report}");
    assert_eq!(report["failed"], json!(0), "{report}");
    let rendered = report.to_string();
    assert!(
        !rendered.contains(secret),
        "the report never carries the secret: {rendered}"
    );
    assert!(
        !rendered.contains("SECRET-LOGIN-PASSWORD"),
        "the report never carries the password: {rendered}"
    );
    assert!(
        !path.exists(),
        "the login document is deleted after the read"
    );
}

const SHARED_CONTEXT_PAGE: &str = r#"<!doctype html>
<html>
  <head><title>Shared context fixture</title></head>
  <body>
    <p id="count">count=0</p>
    <p id="cookie">cookie=none</p>
    <button id="bg" type="button">background</button>
    <button id="set-cookie" type="button">set cookie</button>
    <script>
      const render = () => {
        const count = Number(localStorage.getItem('bg_count') || '0');
        document.getElementById('count').textContent = 'count=' + count;
        const cookie = document.cookie.indexOf('shared=ok') >= 0 ? 'ok' : 'none';
        document.getElementById('cookie').textContent = 'cookie=' + cookie;
      };
      document.getElementById('bg').addEventListener('click', () => {
        const count = Number(localStorage.getItem('bg_count') || '0') + 1;
        localStorage.setItem('bg_count', String(count));
        render();
      });
      document.getElementById('set-cookie').addEventListener('click', () => {
        document.cookie = 'shared=ok; path=/';
        render();
      });
      render();
    </script>
  </body>
</html>
"#;

/// @verify=DI-5.2 — every scenario of a feature runs in one shared browser context and its
/// Background runs before each: the cookie and localStorage state set in scenario 1 are visible
/// in scenario 2, and the Background increment advances once per scenario.
#[tokio::test]
async fn shared_context_reuses_session_across_scenarios() {
    require_browser_tools();
    let port = spawn_page_server(SHARED_CONTEXT_PAGE);
    let config = scratch("shared-context");
    let url = format!("http://127.0.0.1:{port}/");
    let feature = format!(
        "Feature: shared context\n  Background:\n    Given I open \"{url}\"\n    When I click \
         \"#bg\"\n  Scenario: first\n    When I click \"#set-cookie\"\n    Then I expect to see \
         \"cookie=ok\"\n    And I expect to see \"count=1\"\n  Scenario: second\n    Then I \
         expect to see \"cookie=ok\"\n    And I expect to see \"count=2\"\n"
    );
    let params = json!({
        "feature": feature,
        "target_url": url,
        "allow_network": true,
        "timeout_per_test_ms": 60000,
    });
    let report = gherkin::run(&params, &config)
        .await
        .expect("both scenarios run in the one shared browser context");
    assert_eq!(report["passed"], json!(2), "{report}");
    assert_eq!(report["failed"], json!(0), "{report}");
    let scenarios = report["scenarios"]
        .as_array()
        .expect("the report lists both scenarios");
    assert_eq!(scenarios.len(), 2, "{report}");
    for scenario in scenarios {
        assert_eq!(scenario["status"], json!("passed"), "{report}");
    }
    // Background (open + click) runs before each scenario's own steps: 5 steps in the first
    // scenario, 4 in the second, with the same Background click first in both.
    let first_steps = scenarios[0]["steps"]
        .as_array()
        .expect("first scenario steps");
    let second_steps = scenarios[1]["steps"]
        .as_array()
        .expect("second scenario steps");
    assert_eq!(first_steps.len(), 5, "{report}");
    assert_eq!(second_steps.len(), 4, "{report}");
    for steps in [first_steps, second_steps] {
        let background_click = steps[1]["text"]
            .as_str()
            .expect("the background click step text");
        assert!(
            background_click.contains("I click \"#bg\""),
            "the Background ran before the scenario: {report}"
        );
    }
}

const SLOW_WAIT_PAGE: &str = r#"<!doctype html>
<html>
  <head><title>Slow wait fixture</title></head>
  <body><h1>Ready</h1></body>
</html>
"#;

/// @verify=MEETINGS-CEILING.3 — a wait that exceeds its own bound fails naming that step and its
/// bound, not the per-test ceiling; the step bounds add up to more than the per-test budget and
/// the ceiling is raised to them so each wait reports its own bound.
#[tokio::test]
async fn a_slow_wait_reports_its_own_bound() {
    require_browser_tools();
    let port = spawn_page_server(SLOW_WAIT_PAGE);
    let config = scratch("slow-wait");
    let url = format!("http://127.0.0.1:{port}/");
    // The navigation bound (15 s) plus the two waits (1 s + 6 s) add up to 22 s, more than the
    // 5 s per-test budget: the ceiling must not cut the scenario before each wait spends its own
    // bound, and the first slow wait must name itself and "1000 ms" in the result.
    let feature = format!(
        "Feature: slow waits\n  Scenario: a wait exceeds its own bound\n    Given I open \
         \"{url}\"\n    And I wait for \"#never\" within 1000 ms\n    And I wait for \"#never\" \
         within 6000 ms\n"
    );
    let params = json!({
        "feature": feature,
        "target_url": url,
        "allow_network": true,
        "timeout_per_test_ms": 5000,
    });
    let error = gherkin::run(&params, &config)
        .await
        .expect_err("a wait that exceeds its own bound fails the scenario");
    assert!(
        error.to_string().contains("a wait exceeds its own bound"),
        "{error}"
    );
    let report: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(config.out_dir.join("report.json"))
            .expect("the report is written"),
    )
    .expect("the report is JSON");
    let scenario = &report["scenarios"][0];
    assert_eq!(scenario["status"], json!("failed"), "{report}");
    assert!(
        !report.to_string().contains("per-test ceiling"),
        "the per-test ceiling must not mask the slow wait: {report}"
    );
    let steps = scenario["steps"]
        .as_array()
        .expect("the scenario reports its steps");
    assert_eq!(steps.len(), 3, "{report}");
    assert_eq!(steps[0]["status"], json!("passed"), "{report}");
    assert_eq!(steps[1]["status"], json!("failed"), "{report}");
    let first = steps[1]["detail"].as_str().unwrap_or_default();
    assert!(first.contains("wait_for"), "{first}");
    assert!(first.contains("#never"), "{first}");
    assert!(first.contains("1000 ms"), "{first}");
    assert!(!first.contains("per-test ceiling"), "{first}");
    // The later wait still spends its own 6 s bound rather than being cancelled early.
    assert_eq!(steps[2]["status"], json!("failed"), "{report}");
    let second = steps[2]["detail"].as_str().unwrap_or_default();
    assert!(second.contains("#never"), "{second}");
    assert!(second.contains("6000 ms"), "{second}");
}
