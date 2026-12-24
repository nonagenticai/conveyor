//! Dedicated gap-unit scenario tests for the closed media units #2958 and #2960 (#3411).
//!
//! These live inside `browser::record` because `Plan::parse`, `inject_record_script` and
//! `strip_csp_meta` are private to that module. Every scenario carries a literal `@verify=<KEY>`
//! tag on its own dedicated test; no existing successor test was edited (strict owner ruling
//! 2026-12-22).

use std::time::{SystemTime, UNIX_EPOCH};

use super::*;

/// A fresh work/out pair under the system temp directory, unique to one test invocation.
fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-record-gap-{tag}-{}-{nanos}",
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

/// @verify=MED.REC.1 — a record_browser request at 600000 ms is accepted at the ten-minute
/// ceiling and the parsed plan carries that exact duration.
#[test]
fn record_duration_ceiling_accepts_ten_minutes() {
    let config = scratch("duration-accept");
    let params = json!({
        "html": "<p>duration</p>",
        "part_id": "medrec1",
        "duration_ms": 600_000,
        "width": 320,
        "height": 240,
    });
    let plan = Plan::parse(&params, &config.work_dir).expect("600000 ms is accepted");
    assert_eq!(plan.duration_ms, 600_000);
}

/// @verify=MED.REC.2 — a record_browser request at 600001 ms is refused naming the range
/// 100 and 600000.
#[test]
fn record_duration_ceiling_refuses_past_ten_minutes() {
    let config = scratch("duration-refuse");
    let params = json!({
        "html": "<p>duration</p>",
        "part_id": "medrec2",
        "duration_ms": 600_001,
        "width": 320,
        "height": 240,
    });
    let error = Plan::parse(&params, &config.work_dir)
        .err()
        .expect("600001 ms is refused");
    let message = error.to_string();
    assert!(
        message.contains("100 and 600000"),
        "the refusal names the new range: {message}"
    );
}

/// @verify=MED.REC.5 — a page-source virtual-time recording injects hide_css and
/// hide_selectors into each frame document.
#[test]
fn virtual_frames_inject_hide_css_and_hide_selectors() {
    let config = scratch("hide-controls");
    let params = json!({
        "html": "<html><body><div class=\"banner\">x</div></body></html>",
        "part_id": "medrec5",
        "duration_ms": 100,
        "width": 320,
        "height": 240,
        "hide_css": ".env-bar{display:none}",
        "hide_selectors": [".banner"],
    });
    let plan = Plan::parse(&params, &config.work_dir).expect("hide controls parse");
    assert_eq!(plan.hide_css.as_deref(), Some(".env-bar{display:none}"));
    assert_eq!(plan.hide_selectors, vec![".banner".to_string()]);
    let Page::Html(html) = &plan.page else {
        panic!("the inline html page is the source");
    };
    let document = inject_record_script(html, &plan, 0.0);
    assert!(document.contains("<style>"), "{document}");
    assert!(document.contains(".env-bar{display:none}"), "{document}");
    assert!(
        document.contains(".banner{display:none!important}"),
        "{document}"
    );
}

/// @verify=MED.REC.6 — a CSP meta tag is removed when bypass_csp is set, while a request without
/// bypass_csp keeps the meta tag.
#[test]
fn virtual_frames_strip_csp_meta_when_bypassing() {
    let config = scratch("csp-strip");
    let html = "<html><head><meta http-equiv=\"Content-Security-Policy\" content=\"style-src 'none'\"></head><body><p>x</p></body></html>";
    let params = json!({
        "html": html,
        "part_id": "medrec6",
        "duration_ms": 100,
        "width": 320,
        "height": 240,
        "bypass_csp": true,
    });
    let plan = Plan::parse(&params, &config.work_dir).expect("bypass_csp parses");
    assert!(plan.bypass_csp, "the parsed plan carries bypass_csp");
    let Page::Html(page) = &plan.page else {
        panic!("the inline html page is the source");
    };
    // The virtual-time path applies strip_csp_meta only when plan.bypass_csp is set.
    let document = inject_record_script(&strip_csp_meta(page), &plan, 0.0);
    assert!(
        !document
            .to_ascii_lowercase()
            .contains("content-security-policy"),
        "{document}"
    );

    // Control: without bypass_csp the frame document keeps the CSP meta tag.
    let mut plain = params.clone();
    plain["bypass_csp"] = json!(false);
    let plain_plan = Plan::parse(&plain, &config.work_dir).expect("without bypass_csp parses");
    assert!(!plain_plan.bypass_csp);
    let Page::Html(plain_html) = &plain_plan.page else {
        panic!("the inline html page is the source");
    };
    let kept = inject_record_script(plain_html, &plain_plan, 0.0);
    assert!(
        kept.to_ascii_lowercase()
            .contains("content-security-policy"),
        "{kept}"
    );
}

/// @verify=MED.REC.7 — a remote URL recording with hide_css (or bypass_csp) and no scripted live
/// steps is refused by code.
#[test]
fn remote_url_banner_controls_refused_by_code() {
    let config = scratch("remote-refusal");
    let params = json!({
        "url": "https://example.com/",
        "allow_network": true,
        "part_id": "medrec7",
        "duration_ms": 1000,
        "width": 320,
        "height": 240,
        "hide_css": ".env-bar{display:none}",
    });
    let error = Plan::parse(&params, &config.work_dir)
        .err()
        .expect("a remote url has no page source to inject into");
    let message = error.to_string();
    assert!(
        message.contains("hide_css_not_supported"),
        "the remote refusal names the typed code: {message}"
    );
    assert!(
        message.contains("html/input page source") || message.contains("scripted steps"),
        "the refusal names the required page source or steps: {message}"
    );

    let bypass = json!({
        "url": "https://example.com/",
        "allow_network": true,
        "part_id": "medrec7b",
        "duration_ms": 1000,
        "width": 320,
        "height": 240,
        "bypass_csp": true,
    });
    let error = Plan::parse(&bypass, &config.work_dir)
        .err()
        .expect("a remote url cannot bypass CSP without a page source");
    assert!(
        error.to_string().contains("bypass_csp_not_supported"),
        "the remote refusal names the typed code: {error}"
    );
}
