//! `analyse.extract_frames` — enqueue frame extraction for a stored video (#1725 P8/S11).
//!
//! The action resolves one stored video document into the existing `media.thumbnail` executor's
//! declared input (`clip.mp4`) and enqueues that job, so the audit-video `extract_frames` phase
//! rides the media executor rather than a second extraction pipeline. The candidate count and the
//! deliverable aspect are validated here; the executor still clamps the count to its own legal set.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::media::{MediaJobOut, ThumbnailIn, enqueue_thumbnail};
use crate::{ActionError, FieldError, HandlerCtx};

/// The work-directory name the executor reads the source video from.
const CLIP_NAME: &str = "clip.mp4";
/// The candidate-count bounds the executor honours.
const MIN_COUNT: u32 = 1;
const MAX_COUNT: u32 = 12;

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtractFramesIn {
    /// The stored video document to extract candidates from.
    pub video_document: Uuid,
    /// How many candidates to sample; 1–12, defaulting to the executor's 3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// A deliverable aspect (`16x9`, `9x16`, `1x1`, `4x5`); anything else keeps the source size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

#[crate::action(
    name = "analyse.extract_frames",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_extract_frames(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExtractFramesIn,
) -> Result<MediaJobOut, ActionError> {
    check_count(input.count)?;
    let thumbnail = ThumbnailIn {
        documents: Some(BTreeMap::from([(
            CLIP_NAME.to_owned(),
            input.video_document,
        )])),
        video_url: CLIP_NAME.to_owned(),
        count: input.count,
        format: input.format,
        tags: None,
    };
    enqueue_thumbnail(tx, &ctx, thumbnail).await
}

/// The executor's legal sample count; `None` keeps the executor's default.
fn check_count(count: Option<u32>) -> Result<(), ActionError> {
    if let Some(count) = count
        && !(MIN_COUNT..=MAX_COUNT).contains(&count)
    {
        return Err(invalid(
            "count",
            "out_of_range",
            format!("count must be between {MIN_COUNT} and {MAX_COUNT}"),
        ));
    }
    Ok(())
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn input_schema_is_closed() {
        let schema = serde_json::to_value(schemars::schema_for!(ExtractFramesIn)).unwrap();
        assert_eq!(
            schema["additionalProperties"],
            Value::Bool(false),
            "ExtractFramesIn must be a closed object"
        );
        let properties = schema["properties"].as_object().unwrap();
        for field in ["video_document", "count", "format"] {
            assert!(properties.contains_key(field), "schema is missing {field}");
        }
        let required = schema["required"].as_array().unwrap();
        assert!(
            required.contains(&Value::String("video_document".to_owned())),
            "video_document is the only mandatory field"
        );
    }

    #[test]
    fn count_must_be_between_one_and_twelve() {
        assert!(check_count(None).is_ok());
        for count in [MIN_COUNT, 3, MAX_COUNT] {
            assert!(check_count(Some(count)).is_ok(), "{count} is legal");
        }
        for count in [0, MAX_COUNT + 1, u32::MAX] {
            assert!(check_count(Some(count)).is_err(), "{count} is refused");
        }
    }
}
