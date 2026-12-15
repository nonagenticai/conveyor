//! #2740 (F3) — the pure static-insert sanitizer.
//!
//! These tests pin the sanitizer's contract without a model, a database or a browser: scripts,
//! inline handlers and remote tracking pixels are stripped, same-origin brand images survive,
//! confirmation tokens are redacted, and empty or oversized captures are refused.

use conveyor_produce::static_insert::{MAX_CAPTURE_BYTES, SanitizeError, sanitize};

const FIXTURE: &str = r#"<!doctype html>
<html lang="nl">
<head><title>Bevestig uw afspraak</title></head>
<body onload="steal()">
  <script>window.track('x');</script>
  <main>
    <p><a href="https://app.example/b/AbCdEf123456/confirm">Afspraak bevestigen</a></p>
    <p><a href="https://app.example/b/m/Ref12345678">Bekijk</a></p>
    <img src="https://tracker.example/pixel.gif" alt="">
    <img src="https://app.example/static/brand/mark-48.png" alt="" width="24" height="24">
  </main>
</body>
</html>"#;

/// @verify=INS-1.1 — scripts, event handlers and remote pixels are stripped and tokens redacted.
#[test]
fn sanitizer_strips_scripts_handlers_pixels_and_redacts_tokens() {
    let sanitized = sanitize(FIXTURE, Some("https://app.example")).expect("the fixture sanitizes");
    let lower = sanitized.html.to_ascii_lowercase();

    assert!(
        !lower.contains("<script"),
        "no script block remains: {}",
        sanitized.html
    );
    assert!(
        !lower.contains("window.track"),
        "script body removed: {}",
        sanitized.html
    );
    assert!(
        !lower.contains("onload"),
        "no on* handler remains: {}",
        sanitized.html
    );
    assert!(
        !lower.contains("steal()"),
        "handler body removed: {}",
        sanitized.html
    );
    assert_eq!(sanitized.stripped_scripts, 1);
    assert_eq!(sanitized.stripped_handlers, 1);

    assert!(
        !sanitized.html.contains("tracker.example"),
        "the remote tracking pixel is removed: {}",
        sanitized.html
    );
    assert_eq!(sanitized.stripped_pixels, 1);
    assert!(
        sanitized
            .html
            .contains("https://app.example/static/brand/mark-48.png"),
        "the same-origin brand image remains: {}",
        sanitized.html
    );

    assert!(
        sanitized.html.contains("/b/{token}"),
        "the confirmation token is redacted: {}",
        sanitized.html
    );
    assert!(
        !sanitized.html.contains("AbCdEf123456"),
        "the raw token is gone: {}",
        sanitized.html
    );
    assert!(
        sanitized.html.contains("/b/m/{ref}"),
        "the /b/m/ reference is redacted: {}",
        sanitized.html
    );
    assert!(
        !sanitized.html.contains("Ref12345678"),
        "the raw reference is gone: {}",
        sanitized.html
    );
    assert_eq!(sanitized.byte_size, sanitized.html.len());
}

#[test]
fn empty_and_whitespace_captures_are_refused() {
    assert_eq!(sanitize("", None), Err(SanitizeError::Empty));
    assert_eq!(sanitize("   \n\t", None), Err(SanitizeError::Empty));
}

#[test]
fn an_oversized_capture_is_refused_at_the_cap() {
    let oversized = format!("<p>{}</p>", "a".repeat(MAX_CAPTURE_BYTES));
    let error = sanitize(&oversized, None).expect_err("over the cap is refused");
    match error {
        SanitizeError::TooLarge { bytes, cap } => {
            assert!(bytes > cap, "{bytes} > {cap}");
            assert_eq!(cap, MAX_CAPTURE_BYTES);
        }
        other => panic!("expected TooLarge, got {other:?}"),
    }
}

#[test]
fn sanitizing_twice_is_stable() {
    let once = sanitize(FIXTURE, Some("https://app.example")).expect("sanitizes");
    let twice = sanitize(&once.html, Some("https://app.example")).expect("re-sanitizes");
    assert_eq!(once.html, twice.html);
    assert_eq!(twice.stripped_scripts, 0);
    assert_eq!(twice.stripped_handlers, 0);
    assert_eq!(twice.stripped_pixels, 0);
}
