//! Dedicated gap-unit tests for closed issues #2958 and #2960 (conveyor#3411).
//!
//! These are new tests in a new file (no legacy tags were added to the existing successor unit
//! tests in `src/browser/record.rs`). They exercise the real public `record()` entry point:
//!
//! - MED.REC.1 / MED.REC.2: the ten-minute duration ceiling on `media.record_browser`. The
//!   ten-minute request is accepted and then refused on the *next* validation (an illegal
//!   `part_id`) before any browser is touched, so acceptance is proved without a recording.
//! - MED.REC.5 / MED.REC.6: a virtual-time page recording writes the injected frame document
//!   carrying `hide_css`/`hide_selectors` and, with `bypass_csp`, without the CSP meta tag.
//! - MED.REC.7: a remote URL with `hide_css` stays refused with `hide_css_not_supported`.
//!
// @verify=MED.REC.1
// @verify=MED.REC.2
// @verify=MED.REC.5
// @verify=MED.REC.6
// @verify=MED.REC.7

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::browser::record::record;
use conveyor_media::common::{Config, process};
use serde_json::json;

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-keybind-gap-{tag}-{}-{nanos}",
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

/// Hard-fail when a required browser tool is missing: a silent skip proves nothing.
fn require_browser_tools() {
    let chrome = std::env::var("CHROME_BIN")
        .ok()
        .is_some_and(|path| Path::new(&path).is_file())
        || [
            "/usr/bin/chromium",
            "/usr/bin/google-chrome",
            "/usr/bin/google-chrome-stable",
            "/opt/google/chrome/google-chrome",
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        ]
        .iter()
        .any(|path| Path::new(path).is_file());
    assert!(
        chrome && process::available("ffmpeg"),
        "precondition failed: missing Chromium/Chrome or ffmpeg"
    );
}

/// @verify=MED.REC.1 — a record_browser request with duration_ms 600000 passes the duration
/// validation (it reaches the following validation and is refused there for its bad part_id).
#[tokio::test]
async fn record_duration_ceiling_accepts_ten_minutes() {
    let config = scratch("duration-accepts");
    let error = record(
        &json!({
            "html": "<p>duration</p>",
            "part_id": "../not-a-bare-name",
            "duration_ms": 600_000,
            "width": 320,
            "height": 240,
        }),
        &config,
    )
    .await
    .expect_err("the illegal part_id is refused");
    let message = error.to_string();
    assert!(
        message.contains("part_id"),
        "the refusal after the duration check names part_id: {message}"
    );
    assert!(
        !message.contains("duration"),
        "600000 ms must pass the duration validation: {message}"
    );
}

/// @verify=MED.REC.2 — a record_browser request with duration_ms 600001 is refused naming the
/// new range 100 and 600000.
#[tokio::test]
async fn record_duration_ceiling_refuses_past_ten_minutes() {
    let config = scratch("duration-refuses");
    let error = record(
        &json!({
            "html": "<p>duration</p>",
            "part_id": "dur002",
            "duration_ms": 600_001,
            "width": 320,
            "height": 240,
        }),
        &config,
    )
    .await
    .expect_err("600001 ms is refused");
    let message = error.to_string();
    assert!(
        message.contains("100 and 600000"),
        "the refusal names the new range: {message}"
    );
}

/// @verify=MED.REC.5 — hide_css and hide_selectors are injected into the frame document.
#[tokio::test]
async fn virtual_frames_apply_hide_css_and_selectors() {
    require_browser_tools();
    let config = scratch("frames-hide");
    let result = record(
        &json!({
            "html": "<html><body><div class=\"banner\">x</div></body></html>",
            "part_id": "gap005",
            "duration_ms": 100,
            "fps": 10,
            "width": 320,
            "height": 240,
            "hide_css": ".env-bar{display:none}",
            "hide_selectors": [".banner"],
        }),
        &config,
    )
    .await
    .expect("the virtual-time recording honours the hide controls");
    assert_eq!(result["status"], json!("completed"), "{result}");
    let frame = std::fs::read_to_string(config.work_dir.join("gap005-frame-00000.html"))
        .expect("the frame document is written into the work directory");
    assert!(frame.contains(".env-bar{display:none}"), "{frame}");
    assert!(frame.contains(".banner{display:none!important}"), "{frame}");
}

/// @verify=MED.REC.6 — a Content-Security-Policy meta tag is absent from the frame document
/// when bypass_csp is set.
#[tokio::test]
async fn virtual_frames_strip_csp_when_bypassing() {
    require_browser_tools();
    let config = scratch("frames-csp");
    let result = record(
        &json!({
            "html": "<html><head><meta http-equiv=\"Content-Security-Policy\" content=\"style-src 'none'\"></head><body><p>x</p></body></html>",
            "part_id": "gap006",
            "duration_ms": 100,
            "fps": 10,
            "width": 320,
            "height": 240,
            "bypass_csp": true,
        }),
        &config,
    )
    .await
    .expect("the virtual-time recording bypasses the CSP meta tag");
    assert_eq!(result["status"], json!("completed"), "{result}");
    let frame = std::fs::read_to_string(config.work_dir.join("gap006-frame-00000.html"))
        .expect("the frame document is written into the work directory");
    assert!(
        !frame
            .to_ascii_lowercase()
            .contains("content-security-policy"),
        "{frame}"
    );
    assert!(
        frame.contains("__conveyorFrameApplied"),
        "the injected frame script is present: {frame}"
    );
}

/// @verify=MED.REC.7 — a remote URL with hide_css and no page source is refused with
/// hide_css_not_supported.
#[tokio::test]
async fn remote_url_banner_controls_stay_refused() {
    let config = scratch("remote-hide");
    let error = record(
        &json!({
            "url": "https://example.com/",
            "allow_network": true,
            "part_id": "gap007",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "hide_css": ".env-bar{display:none}",
        }),
        &config,
    )
    .await
    .expect_err("a remote url without a page source refuses hide_css");
    let message = error.to_string();
    assert!(message.contains("hide_css_not_supported"), "{message}");
}
