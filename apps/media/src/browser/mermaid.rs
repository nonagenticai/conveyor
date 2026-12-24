//! `media.render_mermaid` — Mermaid source to one static SVG document (CONTENT WP2, conveyor#2943).
//!
//! AD6 pins `@mermaid-js/mermaid-cli` in the browser image (the Dockerfile installs the exact
//! version below) and renders offline: `allow_network` is refused when true, the browser is
//! launched with host resolution disabled, and the produced SVG is validated by
//! [`crate::svg_safety::validate_static_svg`] before it can be stored. A document with script,
//! an event handler, a foreign object or an external reference fails permanently; a failed SVG
//! is never returned as a success.

use std::path::PathBuf;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::common::{CapabilityError, Config, process};
use crate::svg_safety::{self, MAX_SVG_BYTES};

/// The capability kind slug.
pub const KIND: &str = "media.render_mermaid";
/// The pinned renderer name recorded in the result and every figure plan.
pub const RENDERER_NAME: &str = "@mermaid-js/mermaid-cli";
/// The pinned `@mermaid-js/mermaid-cli` version installed in the browser image (AD6).
pub const RENDERER_VERSION: &str = "11.4.2";
/// The environment variable pointing at the pinned renderer binary when it is not on PATH.
pub const CLI_ENV: &str = "MERMAID_CLI_BIN";
/// The default output width when the SVG carries no measurable size.
pub const DEFAULT_WIDTH: u32 = 960;
/// The default output height when the SVG carries no measurable size.
pub const DEFAULT_HEIGHT: u32 = 600;
/// The browser binary variable the browser image uses (same as `browser/render.rs`).
const CHROME_ENV: &str = "CHROME_BIN";
const CHROME_DEFAULT: &str = "/usr/bin/chromium";

/// One sealed static Mermaid SVG: the document, its digest, dimensions and renderer identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticSvg {
    /// The validated static SVG document.
    pub svg: String,
    /// Lowercase hex SHA-256 of `svg.as_bytes()`.
    pub sha256: String,
    /// The SVG length in bytes.
    pub bytes: usize,
    /// The measured SVG width in CSS pixels.
    pub width: u32,
    /// The measured SVG height in CSS pixels.
    pub height: u32,
    /// [`RENDERER_NAME`].
    pub renderer_name: &'static str,
    /// [`RENDERER_VERSION`].
    pub renderer_version: &'static str,
}

/// Validate an SVG produced by the pinned Mermaid renderer and seal its metadata.
///
/// The SVG must pass static safety validation; the width and height come from the SVG's own
/// root attributes (or viewBox), falling back to the supplied defaults when the renderer emits
/// a dimensionless document.
pub fn seal_static_svg(
    svg: &str,
    fallback_width: u32,
    fallback_height: u32,
) -> Result<StaticSvg, CapabilityError> {
    svg_safety::validate_static_svg(svg)
        .map_err(|error| CapabilityError::refused(error.code, error.detail))?;
    if svg.len() > MAX_SVG_BYTES {
        return Err(CapabilityError::refused(
            "svg_too_large",
            format!(
                "the rendered SVG is {} bytes, over the {MAX_SVG_BYTES}-byte cap",
                svg.len()
            ),
        ));
    }
    let (measured_width, measured_height) =
        svg_dimensions(svg).unwrap_or((fallback_width.max(1), fallback_height.max(1)));
    let bytes = svg.as_bytes();
    Ok(StaticSvg {
        svg: svg.to_owned(),
        sha256: hex(&Sha256::digest(bytes)),
        bytes: bytes.len(),
        width: measured_width,
        height: measured_height,
        renderer_name: RENDERER_NAME,
        renderer_version: RENDERER_VERSION,
    })
}

/// Measure an SVG root element's width/height attributes, else its viewBox, in whole pixels.
pub fn svg_dimensions(svg: &str) -> Option<(u32, u32)> {
    let lower = svg.to_ascii_lowercase();
    let open_start = lower.find("<svg")?;
    let open_end = lower[open_start..].find('>')? + open_start;
    let open_tag = &svg[open_start..=open_end];
    let width = attr_number(open_tag, "width");
    let height = attr_number(open_tag, "height");
    if let (Some(width), Some(height)) = (width, height)
        && width > 0.0
        && height > 0.0
    {
        return Some((
            width.round().max(1.0) as u32,
            height.round().max(1.0) as u32,
        ));
    }
    let view_box = attr_text(open_tag, "viewbox")?;
    let values: Vec<f64> = view_box
        .split(|ch: char| ch.is_ascii_whitespace() || ch == ',')
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<f64>().ok())
        .collect();
    if values.len() == 4 && values[2] > 0.0 && values[3] > 0.0 {
        return Some((
            values[2].round().max(1.0) as u32,
            values[3].round().max(1.0) as u32,
        ));
    }
    None
}

/// Read one numeric attribute from an SVG opening tag, tolerating a `px` suffix.
fn attr_number(tag: &str, name: &str) -> Option<f64> {
    let raw = attr_text(tag, name)?;
    let cleaned = raw
        .trim()
        .trim_end_matches(|ch: char| ch.is_ascii_alphabetic() || ch == '%')
        .trim();
    cleaned.parse::<f64>().ok()
}

/// Read one attribute's raw value from an SVG opening tag (attribute names matched
/// case-insensitively).
fn attr_text(tag: &str, name: &str) -> Option<String> {
    let lower_tag = tag.to_ascii_lowercase();
    let name_lower = name.to_ascii_lowercase();
    let bytes = lower_tag.as_bytes();
    let mut index = 0_usize;
    while let Some(found) = lower_tag[index..].find(&name_lower) {
        let start = index + found;
        let after = start + name_lower.len();
        let before_ok =
            start == 0 || matches!(bytes[start - 1], b' ' | b'\t' | b'\n' | b'\r' | b'<');
        let after_ok =
            after < bytes.len() && (bytes[after].is_ascii_whitespace() || bytes[after] == b'=');
        if before_ok && after_ok {
            let mut cursor = after;
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            if cursor < bytes.len() && bytes[cursor] == b'=' {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                if cursor < bytes.len() {
                    let quote = bytes[cursor];
                    if quote == b'"' || quote == b'\'' {
                        let value_start = cursor + 1;
                        if let Some(relative_end) = tag[value_start..].find(quote as char) {
                            return Some(tag[value_start..value_start + relative_end].to_owned());
                        }
                        return None;
                    }
                    let value_start = cursor;
                    let mut end = cursor;
                    while end < bytes.len()
                        && !bytes[end].is_ascii_whitespace()
                        && bytes[end] != b'>'
                        && bytes[end] != b'/'
                    {
                        end += 1;
                    }
                    return Some(tag[value_start..end].to_owned());
                }
            }
        }
        index = after;
    }
    None
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Render one Mermaid source document to a static SVG in `config.out_dir`.
pub async fn render(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    if params.get("allow_network").and_then(Value::as_bool) == Some(true) {
        return Err(CapabilityError::refused(
            "egress_not_permitted",
            "media.render_mermaid renders offline; allow_network must be false",
        ));
    }
    let (source, source_sha256) = match params.get("source").and_then(Value::as_str) {
        Some(source) => (
            source.to_owned(),
            params
                .get("source_sha256")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| hex(&Sha256::digest(source.as_bytes()))),
        ),
        None => {
            let input = params.get("input").and_then(Value::as_str).ok_or_else(|| {
                CapabilityError::Invalid("one of source or input is required".to_string())
            })?;
            let path = process::resolve_input(&config.work_dir, input)?;
            let bytes = std::fs::read(&path).map_err(|error| {
                CapabilityError::Invalid(format!("cannot read {:?}: {error}", path))
            })?;
            let source = String::from_utf8(bytes).map_err(|_| {
                CapabilityError::Invalid("the Mermaid source input is not UTF-8".to_string())
            })?;
            let sha = hex(&Sha256::digest(source.as_bytes()));
            (source, sha)
        }
    };
    svg_safety::validate_mermaid_source(&source)
        .map_err(|error| CapabilityError::refused(error.code, error.detail))?;

    let width = params
        .get("width")
        .and_then(Value::as_u64)
        .map(|value| u32::try_from(value).unwrap_or(DEFAULT_WIDTH))
        .unwrap_or(DEFAULT_WIDTH);
    let height = params
        .get("height")
        .and_then(Value::as_u64)
        .map(|value| u32::try_from(value).unwrap_or(DEFAULT_HEIGHT))
        .unwrap_or(DEFAULT_HEIGHT);
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("diagram");

    std::fs::create_dir_all(&config.work_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.work_dir))
    })?;
    std::fs::create_dir_all(&config.out_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.out_dir))
    })?;
    let source_path: PathBuf = config.work_dir.join(format!("{name}.mmd"));
    std::fs::write(&source_path, source.as_bytes()).map_err(|error| {
        CapabilityError::Failed(format!("cannot write {:?}: {error}", source_path))
    })?;
    let chrome = std::env::var(CHROME_ENV).unwrap_or_else(|_| CHROME_DEFAULT.to_string());
    let puppeteer_path = config.work_dir.join(format!("{name}.puppeteer.json"));
    let puppeteer = json!({
        "executablePath": chrome,
        "args": [
            "--no-sandbox",
            "--disable-gpu",
            "--disable-dev-shm-usage",
            "--no-first-run",
            "--disable-extensions",
            "--host-resolver-rules=MAP * ~NOTFOUND"
        ]
    });
    std::fs::write(
        &puppeteer_path,
        serde_json::to_vec_pretty(&puppeteer).map_err(|_| ActionInternal::internal())?,
    )
    .map_err(|error| {
        CapabilityError::Failed(format!("cannot write {:?}: {error}", puppeteer_path))
    })?;
    let output_path: PathBuf = config.out_dir.join(format!("{name}.svg"));
    let tool = std::env::var(CLI_ENV).unwrap_or_else(|_| "mmdc".to_string());
    let args = vec![
        "-i".to_string(),
        source_path.display().to_string(),
        "-o".to_string(),
        output_path.display().to_string(),
        "-p".to_string(),
        puppeteer_path.display().to_string(),
        "-b".to_string(),
        "transparent".to_string(),
        "-t".to_string(),
        "neutral".to_string(),
    ];
    let finished = process::run(&tool, &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Permanent(format!(
            "the pinned Mermaid renderer {RENDERER_NAME}@{RENDERER_VERSION} failed: {}",
            finished.tail()
        )));
    }
    let bytes = std::fs::read(&output_path).map_err(|error| {
        CapabilityError::Failed(format!(
            "the Mermaid renderer reported success but wrote no SVG at {:?}: {error}",
            output_path
        ))
    })?;
    let svg = std::str::from_utf8(&bytes).map_err(|_| {
        CapabilityError::Permanent("the Mermaid renderer wrote a non-UTF-8 SVG".to_string())
    })?;
    let sealed = seal_static_svg(svg, width, height)?;
    Ok(json!({
        "output": format!("{name}.svg"),
        "format": "svg",
        "bytes": sealed.bytes,
        "sha256": sealed.sha256,
        "width": sealed.width,
        "height": sealed.height,
        "renderer": {"name": sealed.renderer_name, "version": sealed.renderer_version},
        "renderer_version": sealed.renderer_version,
        "egress": false,
        "source_sha256": source_sha256,
    }))
}

/// Never reached: a JSON value of the fixed puppeteer map always serialises. Kept local so the
/// `render` function does not need an action-layer error type.
struct ActionInternal;
impl ActionInternal {
    fn internal() -> CapabilityError {
        CapabilityError::Failed("the puppeteer configuration did not serialise".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_static_svg_is_sealed_with_version_sha_and_dimensions() {
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"320\" height=\"200\" viewBox=\"0 0 320 200\"><rect width=\"320\" height=\"200\" fill=\"#fff\"/></svg>";
        let sealed = seal_static_svg(svg, 960, 600).expect("a static SVG is accepted");
        assert_eq!(sealed.width, 320);
        assert_eq!(sealed.height, 200);
        assert_eq!(sealed.renderer_name, RENDERER_NAME);
        assert_eq!(sealed.renderer_version, RENDERER_VERSION);
        assert_eq!(sealed.sha256.len(), 64);
        assert_eq!(sealed.bytes, svg.len());
    }

    #[test]
    fn an_unsafe_svg_is_refused() {
        let error = seal_static_svg(
            "<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>",
            960,
            600,
        )
        .expect_err("script SVG is refused");
        assert!(error.to_string().contains("svg_script"), "{error}");
        let error = seal_static_svg(
            "<svg xmlns=\"http://www.w3.org/2000/svg\"><image href=\"https://evil.example/a.png\"/></svg>",
            960,
            600,
        )
        .expect_err("external SVG is refused");
        assert!(
            error.to_string().contains("svg_external_reference"),
            "{error}"
        );
    }

    #[test]
    fn a_viewbox_dimension_is_measured_when_attributes_are_absent() {
        assert_eq!(
            svg_dimensions(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 640 480\"></svg>"
            ),
            Some((640, 480))
        );
    }
}
