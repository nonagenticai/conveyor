//! #1725 P7 (S8) — `produce.still`: a composed card is deterministic, escaped and self-contained.
//!
//! The renderer is not exercised here (that is `media.render_html`'s executor). These tests pin the
//! document the action hands it: caller text can never become markup, the background is the
//! input file the job was given, and the same card always produces the same bytes.

use conveyor_produce::still::{self, Still, Theme};

fn card<'a>(background: Option<&'a str>) -> Still<'a> {
    Still {
        title: "Episode one: stable ids",
        subtitle: Some("a short explainer"),
        body: Some("The brief and the position decide the id."),
        footer: Some("conveyor"),
        theme: Theme::Dark,
        background,
        width: 1280,
        height: 720,
    }
}

/// @verify=M5A-SV-3.1 — caller text can never become markup.
#[test]
fn caller_text_can_never_become_markup() {
    let hostile = Still {
        title: "<script>alert('x')</script> & \"friends\"",
        ..card(None)
    };
    let html = still::html(&hostile);
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;"));
    assert!(html.contains("&amp; &quot;friends&quot;"));
}

#[test]
fn the_background_is_the_job_s_input_file() {
    let html = still::html(&card(Some("background.png")));
    assert!(html.contains(r#"<img class="bg" src="inputs/background.png" alt="">"#));
    assert!(html.contains(r#"<div class="veil"></div>"#));
}

#[test]
fn no_background_means_no_image_and_no_veil() {
    let html = still::html(&card(None));
    assert!(!html.contains("<img"));
    assert!(!html.contains("class=\"veil\""));
}

#[test]
fn the_theme_picks_the_palette() {
    let dark = still::html(&card(None));
    let light = still::html(&Still {
        theme: Theme::Light,
        ..card(None)
    });
    assert!(dark.contains("background:#0b1020"));
    assert!(light.contains("background:#f6f4ef"));
    assert_ne!(dark, light);
}

#[test]
fn the_document_is_deterministic_and_sized() {
    let first = still::html(&card(None));
    let second = still::html(&card(None));
    assert_eq!(first, second, "the same card must render the same document");
    assert!(first.contains("width:1280px;height:720px"));
    assert!(first.contains("<h1>Episode one: stable ids</h1>"));
}

#[test]
fn empty_optional_text_is_omitted() {
    let sparse = Still {
        subtitle: Some("   "),
        body: None,
        footer: Some(""),
        ..card(None)
    };
    let html = still::html(&sparse);
    assert!(!html.contains("class=\"subtitle\""));
    assert!(!html.contains("class=\"body\""));
    assert!(!html.contains("class=\"footer\""));
    // The title and the accent rule are the card's floor.
    assert!(html.contains("<h1>Episode one: stable ids</h1>"));
    assert!(html.contains("class=\"rule\""));
}

#[test]
fn background_names_follow_the_content_type() {
    assert_eq!(still::background_name("image/png"), Some("background.png"));
    assert_eq!(
        still::background_name("image/jpeg; charset=binary"),
        Some("background.jpg")
    );
    assert_eq!(
        still::background_name("image/webp"),
        Some("background.webp")
    );
    assert_eq!(still::background_name("image/gif"), Some("background.gif"));
    assert_eq!(
        still::background_name("image/avif"),
        Some("background.avif")
    );
    assert_eq!(still::background_name("application/pdf"), None);
    assert_eq!(still::background_name("text/plain"), None);
}
