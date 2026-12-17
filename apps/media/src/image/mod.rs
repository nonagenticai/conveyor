//! Pure PNG/JPEG screenshot preparation: crop, split, downscale and re-encode.
//!
//! `media.prepare_image` (#2744) runs in the server process over a stored document's bytes, so
//! this is a library module rather than an executor job kind. The same source bytes and options
//! always produce the same encoded bytes, dimensions and digests: there is no clock, no random
//! state and no external process in the path.
//!
//! Only PNG and JPEG are accepted as input and produced as output. The operations apply in one
//! order: an optional pixel crop of the source, an optional split of that (cropped) region along
//! its horizontal or vertical axis, then an optional downscale to fit the width/height bounds
//! preserving aspect ratio (never upscaling), then encoding in the requested format. Every
//! refusal is a typed [`PrepareError`] naming the request field the caller must fix; this module
//! writes nothing.

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageFormat, imageops::FilterType};

/// The default JPEG quality when the request names none.
pub const DEFAULT_JPEG_QUALITY: u8 = 85;

/// The output format a prepared image is encoded in (and the only input formats accepted).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
}

impl Format {
    /// The MIME type of this format.
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
        }
    }

    /// The wire name of this format (`png`, `jpeg`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpeg",
        }
    }
}

/// The axis a split cuts along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitAxis {
    /// Cut across the width: the top region then the bottom region.
    Horizontal,
    /// Cut across the height: the left region then the right region.
    Vertical,
}

/// A pixel crop rectangle in source coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// A split position, in pixels of the (optionally cropped) image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Split {
    pub axis: SplitAxis,
    pub at: u32,
}

/// The preparation options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub crop: Option<Crop>,
    pub split: Option<Split>,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    pub format: Format,
    pub quality: u8,
}

/// The source-pixel rectangle a prepared output came from (before any downscale).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// One encoded output region.
#[derive(Clone, Debug)]
pub struct Prepared {
    /// The rectangle in the source image this output was cut from.
    pub region: Region,
    /// The output width after any downscale.
    pub width: u32,
    /// The output height after any downscale.
    pub height: u32,
    /// The output format.
    pub format: Format,
    /// The encoded image bytes.
    pub bytes: Vec<u8>,
}

/// The source dimensions and every prepared output, in split order.
#[derive(Clone, Debug)]
pub struct PreparedSet {
    pub source_width: u32,
    pub source_height: u32,
    pub outputs: Vec<Prepared>,
}

/// A typed refusal naming the request field to fix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrepareError {
    /// The action input field the refusal belongs to (`document_id`, `crop`, `split`, ...).
    pub field: &'static str,
    /// A stable refusal slug.
    pub code: &'static str,
    /// The human-readable detail.
    pub detail: String,
}

impl PrepareError {
    fn new(field: &'static str, code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            field,
            code,
            detail: detail.into(),
        }
    }
}

/// Validate the options that do not depend on the source image's dimensions.
pub fn validate_request(request: &Request) -> Result<(), PrepareError> {
    if request.max_width == Some(0) {
        return Err(PrepareError::new(
            "max_width",
            "invalid_value",
            "must be a positive integer",
        ));
    }
    if request.max_height == Some(0) {
        return Err(PrepareError::new(
            "max_height",
            "invalid_value",
            "must be a positive integer",
        ));
    }
    if !(1..=100).contains(&request.quality) {
        return Err(PrepareError::new(
            "quality",
            "invalid_value",
            "must be between 1 and 100",
        ));
    }
    Ok(())
}

/// Decode `bytes`, apply the request's crop, split, downscale and encode to every output region.
pub fn prepare(bytes: &[u8], request: &Request) -> Result<PreparedSet, PrepareError> {
    validate_request(request)?;
    let source_format = detect_format(bytes).ok_or_else(|| {
        PrepareError::new(
            "document_id",
            "not_image",
            "the source document is not a PNG or JPEG image",
        )
    })?;
    let source = image::load_from_memory_with_format(bytes, source_format).map_err(|error| {
        PrepareError::new(
            "document_id",
            "invalid_image",
            format!("the source image could not be decoded: {error}"),
        )
    })?;
    let (source_width, source_height) = (source.width(), source.height());
    if source_width == 0 || source_height == 0 {
        return Err(PrepareError::new(
            "document_id",
            "invalid_image",
            "the source image has zero width or height",
        ));
    }

    let base = match request.crop {
        Some(crop) => {
            validate_crop(crop, source_width, source_height)?;
            (crop.x, crop.y, crop.width, crop.height)
        }
        None => (0, 0, source_width, source_height),
    };
    let regions = match request.split {
        Some(split) => split_regions(base, split)?,
        None => vec![Region {
            x: base.0,
            y: base.1,
            width: base.2,
            height: base.3,
        }],
    };

    let mut outputs = Vec::with_capacity(regions.len());
    for region in regions {
        let mut piece = source.crop_imm(region.x, region.y, region.width, region.height);
        let (new_width, new_height) = fit_within(
            region.width,
            region.height,
            request.max_width,
            request.max_height,
        );
        if (new_width, new_height) != (region.width, region.height) {
            piece = piece.resize_exact(new_width, new_height, FilterType::Lanczos3);
        }
        let encoded = encode(&piece, request.format, request.quality)?;
        outputs.push(Prepared {
            region,
            width: new_width,
            height: new_height,
            format: request.format,
            bytes: encoded,
        });
    }
    Ok(PreparedSet {
        source_width,
        source_height,
        outputs,
    })
}

/// The largest `(width, height)` no larger than the given bounds that preserves the aspect
/// ratio. An image already inside the bounds is returned unchanged: preparation never upscales.
pub fn fit_within(
    width: u32,
    height: u32,
    max_width: Option<u32>,
    max_height: Option<u32>,
) -> (u32, u32) {
    let over_width = max_width.is_some_and(|bound| width > bound);
    let over_height = max_height.is_some_and(|bound| height > bound);
    if !over_width && !over_height {
        return (width, height);
    }
    match (max_width, max_height) {
        (Some(mw), Some(mh)) => {
            // The width bound is tighter (or equal) when mw/width <= mh/height.
            if u64::from(width) * u64::from(mh) >= u64::from(height) * u64::from(mw) {
                let new_height = scaled(height, mw, width).clamp(1, mh);
                (mw, new_height)
            } else {
                let new_width = scaled(width, mh, height).clamp(1, mw);
                (new_width, mh)
            }
        }
        (Some(mw), None) => (mw, scaled(height, mw, width).max(1)),
        (None, Some(mh)) => (scaled(width, mh, height).max(1), mh),
        (None, None) => (width, height),
    }
}

/// `value * numerator / denominator` rounded to nearest.
fn scaled(value: u32, numerator: u32, denominator: u32) -> u32 {
    let product = u64::from(value) * u64::from(numerator);
    let rounded = (product + u64::from(denominator) / 2) / u64::from(denominator);
    rounded.min(u64::from(u32::MAX)) as u32
}

fn validate_crop(crop: Crop, width: u32, height: u32) -> Result<(), PrepareError> {
    if crop.width == 0 || crop.height == 0 {
        return Err(PrepareError::new(
            "crop",
            "zero_area",
            "crop.width and crop.height must be positive",
        ));
    }
    let right = u64::from(crop.x) + u64::from(crop.width);
    let bottom = u64::from(crop.y) + u64::from(crop.height);
    if right > u64::from(width) || bottom > u64::from(height) {
        return Err(PrepareError::new(
            "crop",
            "out_of_bounds",
            format!(
                "crop rectangle (x={}, y={}, width={}, height={}) lies outside the {}x{} source image",
                crop.x, crop.y, crop.width, crop.height, width, height
            ),
        ));
    }
    Ok(())
}

fn split_regions(base: (u32, u32, u32, u32), split: Split) -> Result<Vec<Region>, PrepareError> {
    let (x, y, width, height) = base;
    match split.axis {
        SplitAxis::Horizontal => {
            if split.at == 0 || split.at >= height {
                return Err(PrepareError::new(
                    "split",
                    "zero_area",
                    format!(
                        "at must be greater than 0 and less than {height} for a horizontal split"
                    ),
                ));
            }
            Ok(vec![
                Region {
                    x,
                    y,
                    width,
                    height: split.at,
                },
                Region {
                    x,
                    y: y + split.at,
                    width,
                    height: height - split.at,
                },
            ])
        }
        SplitAxis::Vertical => {
            if split.at == 0 || split.at >= width {
                return Err(PrepareError::new(
                    "split",
                    "zero_area",
                    format!("at must be greater than 0 and less than {width} for a vertical split"),
                ));
            }
            Ok(vec![
                Region {
                    x,
                    y,
                    width: split.at,
                    height,
                },
                Region {
                    x: x + split.at,
                    y,
                    width: width - split.at,
                    height,
                },
            ])
        }
    }
}

fn detect_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some(ImageFormat::Jpeg)
    } else {
        None
    }
}

fn encode(image: &DynamicImage, format: Format, quality: u8) -> Result<Vec<u8>, PrepareError> {
    let mut bytes = Vec::new();
    match format {
        Format::Png => {
            let rgba = image.to_rgba8();
            DynamicImage::ImageRgba8(rgba)
                .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
                .map_err(|error| {
                    PrepareError::new(
                        "output",
                        "encode_failed",
                        format!("could not encode the PNG output: {error}"),
                    )
                })?;
        }
        Format::Jpeg => {
            let rgb = image.to_rgb8();
            let mut encoder = JpegEncoder::new_with_quality(&mut bytes, quality);
            encoder.encode_image(&rgb).map_err(|error| {
                PrepareError::new(
                    "output",
                    "encode_failed",
                    format!("could not encode the JPEG output: {error}"),
                )
            })?;
        }
    }
    Ok(bytes)
}

/// Decode a PNG or JPEG into `(width, height, RGBA8 pixels)`.
///
/// Used by callers and tests that need to compare a stored prepared image's pixels with the
/// source; it accepts the same two formats this module prepares.
pub fn decode_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let format = detect_format(bytes).ok_or_else(|| "not a PNG or JPEG image".to_owned())?;
    let image = image::load_from_memory_with_format(bytes, format)
        .map_err(|error| format!("the image could not be decoded: {error}"))?;
    let (width, height) = (image.width(), image.height());
    Ok((width, height, image.to_rgba8().into_raw()))
}

/// Encode a raw RGBA8 buffer as PNG — the fixture helper for building source screenshots.
pub fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let expected = width as usize * height as usize * 4;
    if rgba.len() != expected {
        return Err(format!(
            "the RGBA buffer has {} bytes; {width}x{height} needs {expected}",
            rgba.len()
        ));
    }
    let image = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| "could not build the RGBA image".to_owned())?;
    let mut bytes = Vec::new();
    DynamicImage::ImageRgba8(image)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .map_err(|error| format!("could not encode the PNG fixture: {error}"))?;
    Ok(bytes)
}
