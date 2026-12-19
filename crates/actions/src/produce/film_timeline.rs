//! `produce.film_timeline` — compile authored chapters into a stored resolved timeline document
//! (#2738 F1, P2).
//!
//! The caller supplies the storyboard document, the slide-key set, the named takes with their
//! marks documents, the still image documents, the ordered chapters and optionally a stored
//! `produce.vo_pack` timing manifest (`voice_over_document`) whose scenes resolve each chapter's
//! `narration_key` to its stored narration WAV document id. Clip ranges (`start`/`end` in
//! seconds, `mark:<key>` or `end`) are resolved against the take's marks by
//! [`conveyor_produce::film_timeline`]; every refusal is field-scoped and names the chapter key
//! and mark. Nothing is stored until the whole timeline compiles.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::film_timeline as pure;

use crate::documents::actions::{NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::{ActionError, FieldError, HandlerCtx};

/// The action's registered name.
const ACTION: &str = "produce.film_timeline";

/// The chapter kind vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ChapterKindIn {
    Slide,
    Clip,
    Still,
}

impl From<ChapterKindIn> for pure::ChapterKind {
    fn from(kind: ChapterKindIn) -> Self {
        match kind {
            ChapterKindIn::Slide => pure::ChapterKind::Slide,
            ChapterKindIn::Clip => pure::ChapterKind::Clip,
            ChapterKindIn::Still => pure::ChapterKind::Still,
        }
    }
}

/// A chapter position: a number of seconds or a reference (`mark:<key>` or `end`).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum PointIn {
    Seconds(f64),
    Text(String),
}

impl From<PointIn> for pure::Point {
    fn from(point: PointIn) -> Self {
        match point {
            PointIn::Seconds(value) => pure::Point::Seconds(value),
            PointIn::Text(text) => pure::Point::Text(text),
        }
    }
}

/// One named take and its marks document.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TakeIn {
    /// The take's name; clip chapters reference it by this name.
    pub name: String,
    /// The stored `application/json` marks document.
    pub marks_document: Uuid,
    /// The stored clip document the take's clip chapters play (a `video/*` document), carried
    /// into each clip chapter as `clip_document` so `produce.demo_film` can consume the timeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Uuid>,
}

/// One still key and its stored image document.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StillIn {
    /// The still's key; still chapters reference it by this key or its document id.
    pub key: String,
    /// The stored image document.
    pub document: Uuid,
}

/// One chapter-local mark carried onto the resolved timeline.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineMarkIn {
    /// The mark's key.
    pub key: String,
    /// Seconds from the start of the chapter.
    pub at_seconds: f64,
}

impl From<TimelineMarkIn> for pure::Mark {
    fn from(mark: TimelineMarkIn) -> Self {
        pure::Mark {
            key: mark.key,
            at_seconds: mark.at_seconds,
        }
    }
}

/// One authored chapter.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineChapterIn {
    /// The chapter's unique key.
    pub key: String,
    /// `slide`, `clip` or `still`.
    pub kind: ChapterKindIn,
    /// The slide key (slide chapters), checked against the slide set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide: Option<String>,
    /// The take name (clip chapters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The clip's start: seconds or `mark:<key>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<PointIn>,
    /// The clip's end: seconds, `mark:<key>` or `end`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<PointIn>,
    /// The still key or image document id (still chapters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The narration key the chapter carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narration_key: Option<String>,
    /// The chapter's duration in seconds for a slide or still chapter (clip chapters derive it
    /// from their resolved range). Must be positive and finite when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
    /// Chapter-local marks carried onto the resolved timeline row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<TimelineMarkIn>,
    /// The chapter's caption text, carried onto the resolved timeline row when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions: Option<String>,
}

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmTimelineIn {
    /// The stored `application/json` storyboard document whose scenes are in order.
    pub storyboard_document: Uuid,
    /// The slide-key set.
    #[serde(default)]
    pub slides: Vec<String>,
    /// The named takes with their marks documents.
    #[serde(default)]
    pub takes: Vec<TakeIn>,
    /// The still image documents.
    #[serde(default)]
    pub stills: Vec<StillIn>,
    /// The ordered chapters.
    pub chapters: Vec<TimelineChapterIn>,
    /// A stored `produce.vo_pack` timing manifest (`conveyor.vo_timing/1`) whose scenes resolve
    /// each chapter's `narration_key` to its stored WAV document id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_over_document: Option<Uuid>,
}

/// What the action returns.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmTimelineOut {
    /// The stored `application/json` timeline document.
    pub document_id: String,
    /// The number of chapters stored in order.
    pub chapter_count: u32,
    /// The stored document's byte length.
    pub bytes: u64,
}

/// The stored timeline document.
#[derive(Serialize)]
struct TimelineDocument<'a> {
    schema: &'static str,
    storyboard_document: String,
    chapters: &'a [pure::ResolvedChapter],
}

#[crate::action(
    name = "produce.film_timeline",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "documents:write"],
    idempotent = false,
    timeout_ms = 60_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_film_timeline(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FilmTimelineIn,
) -> Result<FilmTimelineOut, ActionError> {
    if input.chapters.is_empty() {
        return Err(invalid(
            "chapters",
            "empty",
            "a timeline needs at least one chapter",
        ));
    }
    for (index, chapter) in input.chapters.iter().enumerate() {
        if let Some(seconds) = chapter.seconds
            && (!seconds.is_finite() || seconds <= 0.0)
        {
            return Err(invalid(
                &format!("chapters[{index}].seconds"),
                "invalid_seconds",
                format!(
                    "chapter {:?} seconds must be a positive finite number",
                    chapter.key
                ),
            ));
        }
    }

    // The storyboard document must exist and be a storyboard (scenes in order).
    let storyboard = fetch_bytes(&mut *tx, ctx.tenant, input.storyboard_document, ACTION).await?;
    let parsed: Value = serde_json::from_slice(&storyboard.bytes).map_err(|error| {
        tracing::warn!(%error, action = ACTION, "the storyboard document is not JSON");
        invalid(
            "storyboard_document",
            "not_a_storyboard",
            "the storyboard document is not a JSON document",
        )
    })?;
    let scenes = parsed
        .get("scenes")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            invalid(
                "storyboard_document",
                "not_a_storyboard",
                "the storyboard document has no scenes array",
            )
        })?;
    if scenes.is_empty() {
        return Err(invalid(
            "storyboard_document",
            "not_a_storyboard",
            "the storyboard document has no scenes",
        ));
    }
    for (index, scene) in scenes.iter().enumerate() {
        let has_id = scene
            .get("id")
            .and_then(Value::as_str)
            .is_some_and(|id| !id.trim().is_empty());
        if !has_id {
            return Err(invalid(
                "storyboard_document",
                "not_a_storyboard",
                format!("storyboard scene {index} has no id"),
            ));
        }
    }

    // Read and parse every take's marks document.
    let mut takes = Vec::with_capacity(input.takes.len());
    for (index, take) in input.takes.iter().enumerate() {
        let loaded = fetch_bytes(&mut *tx, ctx.tenant, take.marks_document, ACTION).await?;
        let marks: pure::MarksDocument =
            serde_json::from_slice(&loaded.bytes).map_err(|error| {
                tracing::warn!(%error, action = ACTION, "a marks document is not valid marks JSON");
                invalid(
                    &format!("takes[{index}].marks_document"),
                    "invalid_marks",
                    "the marks document is not a marks document",
                )
            })?;
        takes.push(pure::TakeInput {
            name: take.name.clone(),
            marks,
            document: take.document.map(|document| document.to_string()),
        });
    }

    // Every still must be an existing image document.
    let mut stills = Vec::with_capacity(input.stills.len());
    for (index, still) in input.stills.iter().enumerate() {
        let loaded = fetch_bytes(&mut *tx, ctx.tenant, still.document, ACTION).await?;
        if !loaded.content_type.starts_with("image/") {
            return Err(invalid(
                &format!("stills[{index}].document"),
                "not_an_image",
                format!(
                    "still {:?} document is {}, not an image",
                    still.key, loaded.content_type
                ),
            ));
        }
        stills.push(pure::StillInput {
            key: still.key.clone(),
            document: still.document.to_string(),
        });
    }

    // Optionally read the voice-over timing manifest: its scenes resolve each chapter's
    // narration_key to the stored WAV document id.
    let voice_over = match input.voice_over_document {
        None => None,
        Some(document_id) => {
            let loaded = fetch_bytes(&mut *tx, ctx.tenant, document_id, ACTION).await?;
            let parsed: pure::VoiceOverDocument =
                serde_json::from_slice(&loaded.bytes).map_err(|error| {
                    tracing::warn!(
                        %error,
                        action = ACTION,
                        "the voice-over document is not a timing manifest"
                    );
                    invalid(
                        "voice_over_document",
                        "not_a_voice_over",
                        "the voice_over_document is not a JSON voice-over timing manifest",
                    )
                })?;
            Some(parsed)
        }
    };

    let chapters: Vec<pure::ChapterInput> = input
        .chapters
        .iter()
        .map(|chapter| pure::ChapterInput {
            key: chapter.key.clone(),
            kind: chapter.kind.into(),
            slide: chapter.slide.clone(),
            source: chapter.source.clone(),
            start: chapter.start.clone().map(pure::Point::from),
            end: chapter.end.clone().map(pure::Point::from),
            image: chapter.image.clone(),
            narration_key: chapter.narration_key.clone(),
            seconds: chapter.seconds,
            marks: chapter
                .marks
                .iter()
                .cloned()
                .map(pure::Mark::from)
                .collect(),
            captions: chapter.captions.clone(),
        })
        .collect();

    let resolved = pure::compile(
        &input.slides,
        &takes,
        &stills,
        &chapters,
        voice_over.as_ref(),
    )
    .map_err(|error| {
        ActionError::invalid_input(vec![FieldError {
            field: error.field(),
            code: error.code().to_owned(),
            detail: error.to_string(),
        }])
    })?;
    let chapter_count = u32::try_from(resolved.len()).unwrap_or(u32::MAX);

    let document = TimelineDocument {
        schema: pure::SCHEMA,
        storyboard_document: input.storyboard_document.to_string(),
        chapters: &resolved,
    };
    let bytes = serde_json::to_vec(&document).map_err(|error| {
        tracing::error!(%error, action = ACTION, "serialise the film timeline");
        ActionError::internal()
    })?;
    let bytes_len = bytes.len() as u64;
    let title = format!("Film timeline ({chapter_count} chapters)");

    let (stored, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action: ACTION,
            title: &title,
            content_type: "application/json",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(serde_json::json!({"action": ACTION})),
        },
        bytes,
    )
    .await?;

    Ok(FilmTimelineOut {
        document_id: stored.id,
        chapter_count,
        bytes: bytes_len,
    })
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
