//! `media.render_html` — an HTML document to a PDF or a PNG.
//!
//! This is the browser image's first capability and the one every deck, report and slide artefact
//! ultimately rides on. It drives the image's own Chromium in headless mode:
//!
//! * PDF is the browser's own print path (`--print-to-pdf`), the same engine
//!   `html_render_service` used through Playwright's `page.pdf()`.
//! * PNG is a viewport screenshot (`--screenshot`), sized by the caller.
//! * `--virtual-time-budget` is how a document is given time to settle (fonts, images, script)
//!   without a Playwright `wait_until` vocabulary. A caller that asks for one of those
//!   Playwright-specific wait modes is **refused by name** rather than silently ignored — the
//!   `apps/research` precedent, and the difference between a declared gap and a lie.
//!
//! CONTENT WP2 (conveyor#2943) extends the PNG path with `device_scale_factor` (1–3),
//! `full_page`, `clip` and `omit_background` under a pixel cap and a byte cap. A request outside
//! the range, with an unbounded clip, or over the pixel/byte cap is refused with a typed error
//! before or after the render; the default request keeps the simpler `--screenshot` path.
//!
//! No network egress is needed for a self-contained document, and the HTML is written into the
//! job's own work directory, so a `file://` load cannot reach a path the job was not given.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::common::{CapabilityError, Config, process};

/// The kind slug this module implements.
pub const KIND: &str = "media.render_html";

/// The largest rendered bitmap, in pixels (`4096 × 4096`). At 4 bytes per RGBA pixel this is
/// exactly [`MAX_RENDER_BYTES`]; a higher scale or larger clip is refused rather than truncated.
pub const MAX_RENDER_PIXELS: u64 = 16_777_216;
/// The largest rendered PNG/PDF, in bytes.
pub const MAX_RENDER_BYTES: usize = 64 * 1024 * 1024;
/// The largest viewport dimension accepted.
pub const MAX_RENDER_DIMENSION: u32 = 16_384;
/// The device scale factor range (CONTENT WP2: 1–3).
pub const MIN_DEVICE_SCALE_FACTOR: f64 = 1.0;
/// The device scale factor upper bound.
pub const MAX_DEVICE_SCALE_FACTOR: f64 = 3.0;
/// The largest clip boundary accepted, in CSS pixels.
pub const MAX_CLIP_EXTENT: f64 = 16_384.0;

/// The browser binary. The image installs Chromium at `/usr/bin/chromium`; a developer box points
/// this at whatever Chrome it has.
const CHROME_ENV: &str = "CHROME_BIN";
const CHROME_DEFAULT: &str = "/usr/bin/chromium";

/// One clip rectangle in CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderClip {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// A typed render-limit refusal. The action maps `field`/`code` into its field error; the
/// executor maps it into [`CapabilityError::refused`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderLimitError {
    /// The input field at fault.
    pub field: &'static str,
    /// The stable refusal code.
    pub code: &'static str,
    /// The human-readable detail.
    pub detail: String,
}

impl RenderLimitError {
    fn new(field: &'static str, code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            field,
            code,
            detail: detail.into(),
        }
    }
}

impl std::fmt::Display for RenderLimitError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {} ({})", self.code, self.detail, self.field)
    }
}

impl std::error::Error for RenderLimitError {}

/// Validate the HTML render extension fields: dimension, scale range, bounded clip and the
/// pixel cap. Pure, so both the action and the executor enforce the same rule.
pub fn validate_render_budget(
    width: u32,
    height: u32,
    scale: f64,
    clip: Option<&RenderClip>,
) -> Result<(), RenderLimitError> {
    for (field, value) in [("width", width), ("height", height)] {
        if value == 0 || value > MAX_RENDER_DIMENSION {
            return Err(RenderLimitError::new(
                field,
                "out_of_range",
                format!("{field} must be between 1 and {MAX_RENDER_DIMENSION}"),
            ));
        }
    }
    if !scale.is_finite() || !(MIN_DEVICE_SCALE_FACTOR..=MAX_DEVICE_SCALE_FACTOR).contains(&scale) {
        return Err(RenderLimitError::new(
            "device_scale_factor",
            "out_of_range",
            format!(
                "device_scale_factor must be a number between {MIN_DEVICE_SCALE_FACTOR} and {MAX_DEVICE_SCALE_FACTOR}"
            ),
        ));
    }
    let (extent_width, extent_height) = match clip {
        Some(clip) => {
            let values = [clip.x, clip.y, clip.width, clip.height];
            if values.iter().any(|value| !value.is_finite())
                || clip.x < 0.0
                || clip.y < 0.0
                || clip.width <= 0.0
                || clip.height <= 0.0
                || clip.x + clip.width > MAX_CLIP_EXTENT
                || clip.y + clip.height > MAX_CLIP_EXTENT
            {
                return Err(RenderLimitError::new(
                    "clip",
                    "unbounded_clip",
                    format!(
                        "clip must be finite, non-negative with positive width/height and stay within {MAX_CLIP_EXTENT}px"
                    ),
                ));
            }
            (clip.width, clip.height)
        }
        None => (f64::from(width), f64::from(height)),
    };
    let pixels = (extent_width * scale).ceil() * (extent_height * scale).ceil();
    if !pixels.is_finite() || pixels > MAX_RENDER_PIXELS as f64 {
        return Err(RenderLimitError::new(
            "width",
            "pixel_cap_exceeded",
            format!(
                "the render needs {} pixels, over the {MAX_RENDER_PIXELS}-pixel cap",
                if pixels.is_finite() {
                    pixels as u64
                } else {
                    u64::MAX
                }
            ),
        ));
    }
    Ok(())
}

/// Refuse an artefact over [`MAX_RENDER_BYTES`] after rendering, with the same typed code the
/// action reports for a pixel-cap refusal.
pub fn enforce_render_byte_cap(bytes: usize) -> Result<(), RenderLimitError> {
    if bytes > MAX_RENDER_BYTES {
        return Err(RenderLimitError::new(
            "output",
            "byte_cap_exceeded",
            format!("the rendered artefact is {bytes} bytes, over the {MAX_RENDER_BYTES}-byte cap"),
        ));
    }
    Ok(())
}

fn parse_clip(params: &Value) -> Result<Option<RenderClip>, CapabilityError> {
    let Some(value) = params.get("clip") else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let object = value
        .as_object()
        .ok_or_else(|| CapabilityError::Invalid("clip must be an object".to_string()))?;
    let number = |name: &str| -> Result<f64, CapabilityError> {
        object
            .get(name)
            .and_then(Value::as_f64)
            .ok_or_else(|| CapabilityError::Invalid(format!("clip.{name} must be a number")))
    };
    Ok(Some(RenderClip {
        x: number("x")?,
        y: number("y")?,
        width: number("width")?,
        height: number("height")?,
    }))
}

/// Render `params` into `config.out_dir`.
pub async fn render(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let format = params
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or("pdf")
        .to_ascii_lowercase();
    if format != "pdf" && format != "png" {
        return Err(CapabilityError::Invalid(format!(
            "format must be \"pdf\" or \"png\", not {format:?}"
        )));
    }

    // Playwright's wait vocabulary has no faithful equivalent in the headless CLI. Refusing it by
    // name is the difference between a declared gap and a silent one.
    if let Some(wait_until) = params.get("wait_until").and_then(Value::as_str) {
        return Err(CapabilityError::refused(
            "wait_until_not_supported",
            format!(
                "wait_until={wait_until:?} is a Playwright runner mode with no headless equivalent; \
                 use wait_ms instead"
            ),
        ));
    }

    // The pod has no egress (ADR 0007 §3: a media job reaches nothing but conveyor's own routes).
    // A caller naming a URL is refused by name rather than left to fail at Chromium with a DNS
    // error that reads like a transient fault.
    if params.get("url").is_some() {
        return Err(CapabilityError::refused(
            "url_not_supported",
            "a media job has no network egress; pass the document as html or as an input file",
        ));
    }

    let width = u32::try_from(params.get("width").and_then(Value::as_u64).unwrap_or(1280))
        .map_err(|_| CapabilityError::Invalid("width is out of range".to_string()))?;
    let height = u32::try_from(params.get("height").and_then(Value::as_u64).unwrap_or(720))
        .map_err(|_| CapabilityError::Invalid("height is out of range".to_string()))?;
    let wait_ms = params.get("wait_ms").and_then(Value::as_u64).unwrap_or(0);
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("render");
    let scale = params
        .get("device_scale_factor")
        .and_then(Value::as_f64)
        .unwrap_or(1.0);
    let full_page = params
        .get("full_page")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let omit_background = params
        .get("omit_background")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let clip = parse_clip(params)?;
    validate_render_budget(width, height, scale, clip.as_ref())
        .map_err(|error| CapabilityError::refused(error.code, error.detail))?;
    let has_extensions =
        (scale - 1.0).abs() > f64::EPSILON || full_page || clip.is_some() || omit_background;

    std::fs::create_dir_all(&config.out_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.out_dir))
    })?;
    let output: PathBuf = config.out_dir.join(format!("{name}.{format}"));

    // The document: caller-supplied HTML (written into the work dir) or a file the job was given.
    let document = match (
        params.get("html").and_then(Value::as_str),
        params.get("input").and_then(Value::as_str),
    ) {
        (Some(html), None) => {
            // The captured reference refuses a document of zero characters (`html: String should
            // have at least 1 characters`, 422). An empty file renders a blank page, which would
            // turn that refusal into a silent success and a PDF nobody asked for.
            if html.is_empty() {
                return Err(CapabilityError::Invalid(
                    "html must have at least 1 character".to_string(),
                ));
            }
            let path = config.work_dir.join(format!("{name}.html"));
            std::fs::create_dir_all(&config.work_dir).map_err(|error| {
                CapabilityError::Failed(format!("cannot create {:?}: {error}", config.work_dir))
            })?;
            std::fs::write(&path, html).map_err(|error| {
                CapabilityError::Failed(format!("cannot write {:?}: {error}", path))
            })?;
            path
        }
        (None, Some(input)) => process::resolve_input(&config.work_dir, input)?,
        (Some(_), Some(_)) => {
            return Err(CapabilityError::Invalid(
                "pass exactly one of html or input".to_string(),
            ));
        }
        (None, None) => {
            return Err(CapabilityError::Invalid(
                "one of html or input is required".to_string(),
            ));
        }
    };

    let chrome = std::env::var(CHROME_ENV).unwrap_or_else(|_| CHROME_DEFAULT.to_string());
    let profile = config.work_dir.join(format!("{name}.profile"));

    if format == "png" && has_extensions {
        let (bytes, out_width, out_height) = capture_png_with_extensions(
            &chrome,
            &profile,
            &document,
            width,
            height,
            scale,
            full_page,
            clip,
            omit_background,
        )
        .await?;
        enforce_render_byte_cap(bytes.len())
            .map_err(|error| CapabilityError::refused(error.code, error.detail))?;
        std::fs::write(&output, &bytes).map_err(|error| {
            CapabilityError::Failed(format!("cannot write {:?}: {error}", output))
        })?;
        return Ok(json!({
            "output": output.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
            "format": "png",
            "bytes": bytes.len(),
            "sha256": hex(&Sha256::digest(&bytes)),
            "width": out_width,
            "height": out_height,
            "device_scale_factor": scale,
            "full_page": full_page,
            "omit_background": omit_background,
            "clip": clip.map(|clip| json!({
                "x": clip.x, "y": clip.y, "width": clip.width, "height": clip.height
            })),
        }));
    }

    // `--headless=new` is load-bearing: the legacy `--headless` mode hangs when another Chrome
    // owns the default profile, and a per-job `--user-data-dir` is what makes two concurrent
    // renders independent (measured on this box 2026-11-15: legacy mode did not exit at all).
    let mut args: Vec<String> = vec![
        "--headless=new".to_string(),
        "--disable-gpu".to_string(),
        "--no-sandbox".to_string(),
        "--no-first-run".to_string(),
        "--disable-extensions".to_string(),
        "--hide-scrollbars".to_string(),
        "--disable-dev-shm-usage".to_string(),
        format!("--user-data-dir={}", profile.display()),
    ];
    // Only when the caller asked to wait: `--virtual-time-budget=0` makes Chrome wait for a budget
    // that never advances, which is a hang rather than an immediate render (measured 2026-11-15).
    if wait_ms > 0 {
        args.push(format!("--virtual-time-budget={wait_ms}"));
    }
    if format == "pdf" {
        if (scale - 1.0).abs() > f64::EPSILON {
            args.push(format!("--force-device-scale-factor={scale}"));
        }
        args.push(format!("--print-to-pdf={}", output.display()));
    } else {
        args.push(format!("--window-size={width},{height}"));
        args.push(format!("--screenshot={}", output.display()));
    }
    crate::browser::append_chrome_keychain_args(&mut args);
    args.push(format!("file://{}", document.display()));

    let finished = process::run(&chrome, &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "the browser failed: {}",
            finished.tail()
        )));
    }
    let bytes = std::fs::read(&output).map_err(|error| {
        CapabilityError::Failed(format!(
            "the browser reported success but wrote no {format} at {:?}: {error}",
            output
        ))
    })?;
    if bytes.is_empty() {
        return Err(CapabilityError::Failed(format!(
            "the browser wrote an empty {format}"
        )));
    }
    enforce_render_byte_cap(bytes.len())
        .map_err(|error| CapabilityError::refused(error.code, error.detail))?;

    Ok(json!({
        "output": output.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
        "format": format,
        "bytes": bytes.len(),
        "sha256": hex(&Sha256::digest(&bytes)),
        "width": width,
        "height": height,
    }))
}

#[allow(clippy::too_many_arguments)]
async fn capture_png_with_extensions(
    chrome: &str,
    profile: &Path,
    document: &Path,
    width: u32,
    height: u32,
    scale: f64,
    full_page: bool,
    clip: Option<RenderClip>,
    omit_background: bool,
) -> Result<(Vec<u8>, u32, u32), CapabilityError> {
    let (mut child, mut session) =
        crate::browser::cdp::Session::launch(chrome, profile, &[]).await?;
    let captured = async {
        session
            .navigate(&format!("file://{}", document.display()))
            .await?;
        session
            .call(
                "Emulation.setDeviceMetricsOverride",
                json!({
                    "width": width,
                    "height": height,
                    "deviceScaleFactor": scale,
                    "mobile": false
                }),
            )
            .await?;
        if omit_background {
            session
                .call(
                    "Emulation.setDefaultBackgroundColorOverride",
                    json!({"color": {"r": 0, "g": 0, "b": 0, "a": 0}}),
                )
                .await?;
        }
        let effective_clip = if full_page {
            let metrics = session.call("Page.getLayoutMetrics", json!({})).await?;
            let content = metrics
                .get("cssContentSize")
                .or_else(|| metrics.get("contentSize"));
            let content_width = content
                .and_then(|value| value.get("width"))
                .and_then(Value::as_f64)
                .unwrap_or(f64::from(width))
                .max(f64::from(width));
            let content_height = content
                .and_then(|value| value.get("height"))
                .and_then(Value::as_f64)
                .unwrap_or(f64::from(height))
                .max(f64::from(height));
            let full = RenderClip {
                x: 0.0,
                y: 0.0,
                width: content_width,
                height: content_height,
            };
            validate_render_budget(width, height, scale, Some(&full))
                .map_err(|error| CapabilityError::refused(error.code, error.detail))?;
            Some(full)
        } else {
            clip
        };
        let mut capture = json!({
            "format": "png",
            "fromSurface": true,
            "captureBeyondViewport": full_page || effective_clip.is_some()
        });
        if let Some(clip) = effective_clip {
            capture["clip"] = json!({
                "x": clip.x,
                "y": clip.y,
                "width": clip.width,
                "height": clip.height,
                "scale": 1.0
            });
        }
        let value = session.call("Page.captureScreenshot", capture).await?;
        let data = value.get("data").and_then(Value::as_str).ok_or_else(|| {
            CapabilityError::Failed("the browser returned no screenshot data".to_string())
        })?;
        let bytes = crate::browser::cdp::base64_decode(data).map_err(CapabilityError::Failed)?;
        if bytes.is_empty() {
            return Err(CapabilityError::Failed(
                "the browser returned an empty screenshot".to_string(),
            ));
        }
        let (out_width, out_height) = match effective_clip {
            Some(clip) => (
                (clip.width * scale).ceil().max(1.0) as u32,
                (clip.height * scale).ceil().max(1.0) as u32,
            ),
            None => (
                (f64::from(width) * scale).ceil().max(1.0) as u32,
                (f64::from(height) * scale).ceil().max(1.0) as u32,
            ),
        };
        Ok((bytes, out_width, out_height))
    }
    .await;
    let _ = child.start_kill();
    captured
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_playwright_wait_mode_is_refused_by_name() {
        let params = json!({"html": "<p>x</p>", "wait_until": "networkidle"});
        let config = Config {
            service: "test".into(),
            work_dir: std::env::temp_dir(),
            out_dir: std::env::temp_dir(),
        };
        let error = render(&params, &config).await.unwrap_err();
        assert!(
            error.to_string().contains("wait_until_not_supported"),
            "{error}"
        );
    }

    #[tokio::test]
    async fn an_empty_document_is_refused_like_the_captured_reference() {
        // The capture pins `html: String should have at least 1 characters` (422). A blank page
        // rendered successfully would be the silent-success version of the same request.
        let params = json!({"html": ""});
        let config = Config {
            service: "test".into(),
            work_dir: std::env::temp_dir(),
            out_dir: std::env::temp_dir(),
        };
        let error = render(&params, &config).await.unwrap_err();
        assert!(
            error.to_string().contains("at least 1 character"),
            "{error}"
        );
    }

    #[tokio::test]
    async fn an_unknown_format_is_invalid() {
        let params = json!({"html": "<p>x</p>", "format": "docx"});
        let config = Config {
            service: "test".into(),
            work_dir: std::env::temp_dir(),
            out_dir: std::env::temp_dir(),
        };
        let error = render(&params, &config).await.unwrap_err();
        assert!(error.to_string().contains("format must be"), "{error}");
    }

    #[test]
    fn the_extensions_define_typed_limit_errors() {
        assert_eq!(
            validate_render_budget(1280, 720, 3.5, None)
                .expect_err("scale 3.5")
                .code,
            "out_of_range"
        );
        let clip = RenderClip {
            x: 0.0,
            y: 0.0,
            width: 100_000.0,
            height: 10.0,
        };
        assert_eq!(
            validate_render_budget(1280, 720, 1.0, Some(&clip))
                .expect_err("unbounded clip")
                .code,
            "unbounded_clip"
        );
        assert_eq!(
            validate_render_budget(16_384, 16_384, 3.0, None)
                .expect_err("pixel cap")
                .code,
            "pixel_cap_exceeded"
        );
        assert_eq!(
            enforce_render_byte_cap(MAX_RENDER_BYTES + 1)
                .expect_err("byte cap")
                .code,
            "byte_cap_exceeded"
        );
        assert!(validate_render_budget(1280, 720, 2.0, None).is_ok());
    }
}
