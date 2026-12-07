#![forbid(unsafe_code)]
//! SVG → PNG. The SVG is parsed with the same `usvg` options the document was produced under
//! (the embedded faces), then rasterised at 2× so text stays legible when the image is
//! embedded at page width.
//!
//! The raster is capped at [`MAX_DIMENSION`] on its longest side: a deterministic scale rule
//! matters more than resolution, because a scale that depended on available memory would make
//! the bytes depend on the host.

use crate::{RenderError, font};

/// The largest PNG edge. 2× an A4 landscape page is 2246 px, comfortably inside it.
const MAX_DIMENSION: f64 = 4096.0;

/// The preferred raster scale.
const SCALE: f64 = 2.0;

/// Rasterise an SVG document.
pub(crate) fn render(svg: &[u8]) -> Result<Vec<u8>, RenderError> {
    let text = std::str::from_utf8(svg).map_err(|error| RenderError::Invalid(error.to_string()))?;
    let tree = usvg::Tree::from_str(text, font::options())?;
    let size = tree.size();
    let (width, height) = dimensions(f64::from(size.width()), f64::from(size.height()));
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).ok_or_else(|| {
        RenderError::Invalid(format!("a {width}×{height} pixmap could not be allocated"))
    })?;
    let scale = width as f64 / f64::from(size.width());
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale as f32, scale as f32),
        &mut pixmap.as_mut(),
    );
    pixmap
        .encode_png()
        .map_err(|error| RenderError::Invalid(format!("png: {error}")))
}

/// Rasterise an SVG document at an exact pixel size.
///
/// This is the same one `usvg` parse and embedded face set [`render`] uses; only the scale rule
/// differs. A producer that owns its own page size (the blog OG card, B07) declares the exact
/// canvas and the raster must match it: a 1200×630 card that came back 2400×1260 would make the
/// published `og:image` dimensions differ from the ones the page declares.
pub(crate) fn render_sized(svg: &[u8], width: u32, height: u32) -> Result<Vec<u8>, RenderError> {
    if width == 0 || height == 0 {
        return Err(RenderError::Invalid(
            "a sized raster needs a non-zero width and height".to_owned(),
        ));
    }
    if u64::from(width) * u64::from(height) > (MAX_DIMENSION * MAX_DIMENSION) as u64 {
        return Err(RenderError::Invalid(format!(
            "a {width}×{height} raster exceeds the {MAX_DIMENSION}×{MAX_DIMENSION} cap"
        )));
    }
    let text = std::str::from_utf8(svg).map_err(|error| RenderError::Invalid(error.to_string()))?;
    let tree = usvg::Tree::from_str(text, font::options())?;
    let size = tree.size();
    let source_width = f64::from(size.width()).max(f64::MIN_POSITIVE);
    let source_height = f64::from(size.height()).max(f64::MIN_POSITIVE);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).ok_or_else(|| {
        RenderError::Invalid(format!("a {width}×{height} pixmap could not be allocated"))
    })?;
    let scale_x = f64::from(width) / source_width;
    let scale_y = f64::from(height) / source_height;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale_x as f32, scale_y as f32),
        &mut pixmap.as_mut(),
    );
    pixmap
        .encode_png()
        .map_err(|error| RenderError::Invalid(format!("png: {error}")))
}

/// The pixel dimensions for a page, scaled up to [`SCALE`] and down to [`MAX_DIMENSION`].
fn dimensions(width: f64, height: f64) -> (u32, u32) {
    let width = width.max(1.0);
    let height = height.max(1.0);
    let fit = (MAX_DIMENSION / width.max(height)).min(SCALE);
    let scale = fit.max(f64::MIN_POSITIVE);
    (
        (width * scale).round().max(1.0) as u32,
        (height * scale).round().max(1.0) as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_a4_page_rasterises_at_two_times() {
        let (width, height) = dimensions(1122.52, 793.7);
        assert_eq!((width, height), (2245, 1587));
    }

    #[test]
    fn an_oversize_page_is_scaled_down_not_refused() {
        let (width, height) = dimensions(10_000.0, 5_000.0);
        assert!(width <= MAX_DIMENSION as u32, "{width}");
        assert!(height <= MAX_DIMENSION as u32, "{height}");
        assert_eq!(width, 4096);
        assert_eq!(height, 2048);
    }

    #[test]
    fn a_sized_raster_is_exactly_the_requested_size() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630"><rect width="1200" height="630" fill="#ffffff"/></svg>"##;
        let bytes = render_sized(svg, 1200, 630).expect("render");
        // PNG: 8-byte signature, a 4-byte chunk length, then the `IHDR` chunk whose first two
        // big-endian u32s are the pixel width and height.
        assert_eq!(&bytes[12..16], b"IHDR");
        let width = u32::from_be_bytes(bytes[16..20].try_into().expect("width"));
        let height = u32::from_be_bytes(bytes[20..24].try_into().expect("height"));
        assert_eq!((width, height), (1200, 630));
    }
}
