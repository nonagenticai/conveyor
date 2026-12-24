//! `media.prepare_image` — crop, split, downscale and re-encode a stored screenshot (#2744).
//!
//! The action is synchronous and runs in the server process: it reads one stored PNG or JPEG
//! document through the documents byte path, applies the pure preparation module
//! (`conveyor_media::image`), and stores each output region as a new active image document
//! carrying provenance metadata naming the source document and the source-pixel rectangle.
//!
//! The input schema is closed: an unknown member is refused by validation before the source
//! document is read or anything is stored. Invalid bounds, formats, qualities, crops and splits
//! are typed 422 refusals naming the offending field, and every refusal leaves the tenant
//! document set unchanged because all outputs are rendered before the first document is stored.
//!
//! Preparation is deterministic: the same source document and options always produce identical
//! output bytes, dimensions and SHA-256 digests (there is no clock, randomness or child process).

use conveyor_media::image as image_prep;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::{NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, sha256_hex};

/// The action's name, as the broker and the registry spell it.
pub const PREPARE_IMAGE: &str = "media.prepare_image";

/// The output format `media.prepare_image` encodes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PrepareFormat {
    /// A lossless PNG document.
    Png,
    /// A JPEG document at the requested `quality`.
    Jpeg,
}

impl PrepareFormat {
    fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpeg",
        }
    }

    fn to_image(self) -> image_prep::Format {
        match self {
            Self::Png => image_prep::Format::Png,
            Self::Jpeg => image_prep::Format::Jpeg,
        }
    }
}

/// The axis a split cuts along (`horizontal` produces top then bottom; `vertical` left then right).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PrepareAxis {
    Horizontal,
    Vertical,
}

impl PrepareAxis {
    fn to_image(self) -> image_prep::SplitAxis {
        match self {
            Self::Horizontal => image_prep::SplitAxis::Horizontal,
            Self::Vertical => image_prep::SplitAxis::Vertical,
        }
    }
}

/// A pixel crop rectangle in source coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrepareCropIn {
    /// Left edge in source pixels.
    pub x: u32,
    /// Top edge in source pixels.
    pub y: u32,
    /// Width in pixels; must be positive and stay inside the source image.
    pub width: u32,
    /// Height in pixels; must be positive and stay inside the source image.
    pub height: u32,
}

/// A split position in pixels of the (optionally cropped) image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrepareSplitIn {
    /// The axis to cut along.
    pub axis: PrepareAxis,
    /// The pixel position of the cut: a row for `horizontal` (top height), a column for
    /// `vertical` (left width). Must be strictly inside the image.
    pub at: u32,
}

/// `media.prepare_image` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrepareImageIn {
    /// The stored PNG or JPEG source document to prepare.
    pub document_id: Uuid,
    /// Optional pixel crop rectangle applied to the source before any split or downscale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<PrepareCropIn>,
    /// Optional split of the (cropped) image into two output documents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<PrepareSplitIn>,
    /// Maximum output width in pixels; aspect ratio is preserved and images are never upscaled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<u32>,
    /// Maximum output height in pixels; aspect ratio is preserved and images are never upscaled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<u32>,
    /// Output format (`png` or `jpeg`); defaults to `png`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<PrepareFormat>,
    /// JPEG quality from 1 to 100; defaults to 85. Validated when present and applied to JPEG.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<u32>,
}

/// The source-pixel rectangle a prepared output region was cut from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PreparedRegionOut {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// One stored prepared image document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PreparedImageOut {
    /// The new tenant document id holding the encoded region.
    pub document_id: Uuid,
    /// `image/png` or `image/jpeg`.
    pub content_type: String,
    /// The output width in pixels after any downscale.
    pub width: u32,
    /// The output height in pixels after any downscale.
    pub height: u32,
    /// The stored byte count.
    pub size_bytes: u64,
    /// SHA-256 of the stored bytes, lowercase hex.
    pub sha256: String,
    /// The source-pixel rectangle this output came from, before downscaling.
    pub region: PreparedRegionOut,
}

/// `media.prepare_image` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PrepareImageOut {
    /// The source document the outputs were prepared from.
    pub source_document_id: Uuid,
    /// The source image's width in pixels.
    pub source_width: u32,
    /// The source image's height in pixels.
    pub source_height: u32,
    /// The format every output was encoded in.
    pub format: PrepareFormat,
    /// One entry per output region: the single crop/resize, or the two split regions in order.
    pub outputs: Vec<PreparedImageOut>,
}

fn invalid_field(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn prepare_refusal(failure: image_prep::PrepareError) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: failure.field.to_owned(),
        code: failure.code.to_owned(),
        detail: failure.detail,
    }])
}

/// Prepare a stored PNG/JPEG screenshot into cropped, split and/or downscaled image documents.
#[crate::action(
    name = "media.prepare_image",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_prepare_image(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PrepareImageIn,
) -> Result<PrepareImageOut, ActionError> {
    // Validate the option fields before reading the source document or storing anything.
    if input.max_width == Some(0) {
        return Err(invalid_field(
            "max_width",
            "invalid_value",
            "must be a positive integer",
        ));
    }
    if input.max_height == Some(0) {
        return Err(invalid_field(
            "max_height",
            "invalid_value",
            "must be a positive integer",
        ));
    }
    let raw_quality = input
        .quality
        .unwrap_or(u32::from(image_prep::DEFAULT_JPEG_QUALITY));
    if !(1..=100).contains(&raw_quality) {
        return Err(invalid_field(
            "quality",
            "invalid_value",
            "must be between 1 and 100",
        ));
    }
    let quality = u8::try_from(raw_quality).map_err(|_| ActionError::internal())?;
    let format = input.format.unwrap_or(PrepareFormat::Png);

    let loaded = fetch_bytes(&mut *tx, ctx.tenant, input.document_id, PREPARE_IMAGE).await?;
    let request = image_prep::Request {
        crop: input.crop.map(|crop| image_prep::Crop {
            x: crop.x,
            y: crop.y,
            width: crop.width,
            height: crop.height,
        }),
        split: input.split.map(|split| image_prep::Split {
            axis: split.axis.to_image(),
            at: split.at,
        }),
        max_width: input.max_width,
        max_height: input.max_height,
        format: format.to_image(),
        quality,
    };
    let prepared = image_prep::prepare(&loaded.bytes, &request).map_err(prepare_refusal)?;

    let source_width = prepared.source_width;
    let source_height = prepared.source_height;
    let source_sha256 = loaded.content_hash.clone();
    let total = prepared.outputs.len();
    let axis = input.split.map(|split| split.axis);
    let mut outputs = Vec::with_capacity(total);
    for (index, output) in prepared.outputs.into_iter().enumerate() {
        let sha256 = sha256_hex(&output.bytes);
        let size_bytes = output.bytes.len() as u64;
        let content_type = output.format.content_type();
        let title = output_title(index, total, axis);
        let meta = json!({
            "operation": PREPARE_IMAGE,
            "source_document_id": input.document_id.to_string(),
            "source_sha256": source_sha256,
            "source_width": source_width,
            "source_height": source_height,
            "region": {
                "x": output.region.x,
                "y": output.region.y,
                "width": output.region.width,
                "height": output.region.height,
            },
            "format": format.as_str(),
            "output_width": output.width,
            "output_height": output.height,
        });
        let (document, _revision) = create_from_bytes(
            &mut *tx,
            &ctx.call(),
            NewBytesDocument {
                action: PREPARE_IMAGE,
                title: &title,
                content_type,
                kind: "document",
                project_id: None,
                card_id: None,
                parent_document_id: None,
                category: None,
                unit: None,
                meta: Some(meta),
            },
            output.bytes,
        )
        .await?;
        let document_id = Uuid::parse_str(&document.id).map_err(|error| {
            tracing::error!(%error, document = %document.id, "the prepared image's id is not a uuid");
            ActionError::internal()
        })?;
        outputs.push(PreparedImageOut {
            document_id,
            content_type: content_type.to_owned(),
            width: output.width,
            height: output.height,
            size_bytes,
            sha256,
            region: PreparedRegionOut {
                x: output.region.x,
                y: output.region.y,
                width: output.region.width,
                height: output.region.height,
            },
        });
    }

    Ok(PrepareImageOut {
        source_document_id: input.document_id,
        source_width,
        source_height,
        format,
        outputs,
    })
}

/// The stored document's display title for one output region.
fn output_title(index: usize, total: usize, axis: Option<PrepareAxis>) -> String {
    if total == 1 {
        return "Prepared image".to_owned();
    }
    match axis {
        Some(PrepareAxis::Horizontal) => {
            let part = if index == 0 { "top" } else { "bottom" };
            format!("Prepared image ({part})")
        }
        Some(PrepareAxis::Vertical) => {
            let part = if index == 0 { "left" } else { "right" };
            format!("Prepared image ({part})")
        }
        None => format!("Prepared image {}", index + 1),
    }
}
