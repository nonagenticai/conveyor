//! `produce.still` — a deterministic title card, slide or thumbnail, rendered to PNG.
//!
//! The still is **composed**, not generated: the caller supplies the text, the conveyor writes the
//! HTML and the existing `media.render_html` executor screenshots it. That split is why this
//! module exists — the templates, the escaping and the layout are data, and the only external
//! dependency is the renderer every deck and report already rides on.
//!
//! ## Escaping is not optional
//!
//! Every caller-supplied string is HTML-escaped before it reaches the document. Callers may type
//! `<script>` into a title; the rendered still must show it as text, never execute it. The
//! background is a file the job was given, referenced as `inputs/<name>` — the runner materialises
//! declared inputs under `work_dir/inputs/`, so the composed document at `work_dir/<name>.html`
//! resolves it without any network access.

use serde::{Deserialize, Serialize};

/// The card's colour scheme.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Dark background, light text — the default.
    #[default]
    Dark,
    /// Light background, dark text.
    Light,
}

/// Everything the document needs; the action supplies it after validating its input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Still<'a> {
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub body: Option<&'a str>,
    pub footer: Option<&'a str>,
    pub theme: Theme,
    /// The input file's name inside the job's work directory, e.g. `background.png`.
    pub background: Option<&'a str>,
    pub width: u32,
    pub height: u32,
}

/// The filename a background document of `content_type` is given in the job's inputs.
///
/// Only the five image types Chromium renders are accepted; anything else is `None`, and the
/// action refuses it rather than rendering a broken image. Parameters (`; charset=…`) are ignored.
pub fn background_name(content_type: &str) -> Option<&'static str> {
    let base = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match base.as_str() {
        "image/png" => Some("background.png"),
        "image/jpeg" => Some("background.jpg"),
        "image/webp" => Some("background.webp"),
        "image/gif" => Some("background.gif"),
        "image/avif" => Some("background.avif"),
        _ => None,
    }
}

/// Escape text for an HTML text node or a double-quoted attribute value.
pub fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// Escaped text with newlines preserved as line breaks.
fn paragraph(text: &str) -> String {
    escape_html(text).replace('\n', "<br>")
}

/// The composed document. Same input, same bytes — there is no clock, random value or model here.
pub fn html(still: &Still<'_>) -> String {
    let (page_background, text, veil, accent, muted) = match still.theme {
        Theme::Dark => (
            "#0b1020",
            "#f5f7ff",
            "rgba(6,9,20,.62)",
            "#7aa2ff",
            "opacity:.9",
        ),
        Theme::Light => (
            "#f6f4ef",
            "#16181d",
            "rgba(246,244,239,.72)",
            "#3552c9",
            "opacity:.78",
        ),
    };

    let mut html = String::with_capacity(2_048);
    html.push_str("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><style>");
    html.push_str(
        "*{box-sizing:border-box}html,body{margin:0;padding:0;overflow:hidden}\
         body{font-family:system-ui,-apple-system,'Segoe UI',Roboto,sans-serif}\
         .card{position:relative;width:100%;height:100%;display:flex;flex-direction:column;\
         justify-content:center;padding:7% 8%}\
         .bg{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}\
         .veil{position:absolute;inset:0}\
         .content{position:relative;z-index:1;max-width:90%}\
         .rule{width:12vw;height:.6vw;min-height:6px;border-radius:999px;margin-bottom:3vh}\
         h1{margin:0;font-size:6vw;line-height:1.06;font-weight:700;letter-spacing:-.015em}\
         .subtitle{margin:2.2vh 0 0;font-size:3vw;line-height:1.3;font-weight:400}\
         .body{margin:2.2vh 0 0;font-size:2.4vw;line-height:1.5}\
         .footer{position:absolute;left:8%;right:8%;bottom:6%;z-index:1;font-size:1.7vw;\
         font-weight:500;opacity:.8}",
    );
    use std::fmt::Write as _;
    let _ = write!(
        html,
        "html,body{{width:{}px;height:{}px;background:{page_background};color:{text}}}\
         .veil{{background:{veil}}}.rule{{background:{accent}}}.subtitle,.body{{{muted}}}",
        still.width, still.height
    );
    html.push_str("</style></head><body><div class=\"card\">");

    if let Some(background) = still.background {
        let _ = write!(
            html,
            "<img class=\"bg\" src=\"inputs/{}\" alt=\"\"><div class=\"veil\"></div>",
            escape_html(background)
        );
    }

    html.push_str("<div class=\"content\"><div class=\"rule\"></div><h1>");
    html.push_str(&escape_html(still.title));
    html.push_str("</h1>");
    if let Some(subtitle) = non_empty(still.subtitle) {
        let _ = write!(html, "<p class=\"subtitle\">{}</p>", paragraph(subtitle));
    }
    if let Some(body) = non_empty(still.body) {
        let _ = write!(html, "<p class=\"body\">{}</p>", paragraph(body));
    }
    html.push_str("</div>");
    if let Some(footer) = non_empty(still.footer) {
        let _ = write!(html, "<div class=\"footer\">{}</div>", paragraph(footer));
    }
    html.push_str("</div></body></html>");
    html
}

/// `Some(trimmed)` when the optional text has content, `None` otherwise.
fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}
