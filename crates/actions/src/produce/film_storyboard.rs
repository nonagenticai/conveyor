//! `produce.film_storyboard` — scene-level film storyboards bound to the caller's scene spine
//! (#2738 F1, P1).
//!
//! The caller decides the scenes: ids, order, seconds, kind (`clip`, `slide`, `still`), the
//! slide/source they draw on and the text they carry. The model writes only each scene's visual
//! direction (and a narration line when the caller supplied none). Everything structural — the
//! unique ids, the positive durations, the script budget tolerance, the identity binding and the
//! completeness check — lives in [`conveyor_produce::film_storyboard`] and runs before the model
//! call is bought. The stored storyboard document is `application/json` through the shared
//! document writer.

use conveyor_produce::film_storyboard as pure;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::produce::compose;
use crate::{ActionError, FieldError, HandlerCtx};

/// The action's registered name.
const ACTION: &str = "produce.film_storyboard";
/// A storyboard is a long completion; the engine's default would cut it off.
const TIMEOUT_MS: u32 = 120_000;
/// A brief shorter than this cannot describe anything.
const MIN_BRIEF_CHARS: usize = 8;
/// The cap on the brief, matching `produce.script` and `produce.storyboard`.
const MAX_BRIEF_CHARS: usize = 8_000;
/// The title's brief prefix cap.
const TITLE_BRIEF_CHARS: usize = 80;

/// The scene kind vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SceneKindIn {
    Clip,
    Slide,
    Still,
}

impl From<SceneKindIn> for pure::SceneKind {
    fn from(kind: SceneKindIn) -> Self {
        match kind {
            SceneKindIn::Clip => pure::SceneKind::Clip,
            SceneKindIn::Slide => pure::SceneKind::Slide,
            SceneKindIn::Still => pure::SceneKind::Still,
        }
    }
}

/// One scene of the caller's ordered spine.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneIn {
    /// The caller's stable scene id; carried through unchanged.
    pub id: String,
    /// The scene's duration in seconds; positive and within the budget tolerance.
    pub seconds: f64,
    /// `clip`, `slide` or `still`.
    pub kind: SceneKindIn,
    /// The slide key this scene draws on (slide scenes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide: Option<String>,
    /// The source this scene draws on (clip scenes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Caller-fixed on-screen text; preserved verbatim (empty when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_screen_text: Option<String>,
    /// Caller-fixed narration; preserved verbatim when supplied, otherwise the model fills it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narration: Option<String>,
}

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmStoryboardIn {
    /// What the film is about, in the caller's words.
    pub brief: String,
    /// The duration the film must fit, in milliseconds.
    pub target_duration_ms: u32,
    /// The ordered scene spine.
    pub scenes: Vec<SceneIn>,
    /// The model or schema id to route to; the router applies its own policy when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// What the action returns.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmStoryboardOut {
    /// The stored `application/json` storyboard document.
    pub document_id: String,
    /// The sum of the scene durations in milliseconds.
    pub total_duration_ms: u32,
    /// The number of scenes preserved in the storyboard.
    pub scene_count: u32,
    /// The stored document's byte length.
    pub bytes: u64,
}

/// What the model is asked to return.
#[derive(Debug, Deserialize)]
struct ModelAnswer {
    #[serde(default)]
    scenes: Vec<pure::Answer>,
}

#[crate::action(
    name = "produce.film_storyboard",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_film_storyboard(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FilmStoryboardIn,
) -> Result<FilmStoryboardOut, ActionError> {
    let brief = input.brief.trim();
    let brief_chars = brief.chars().count();
    if brief_chars < MIN_BRIEF_CHARS {
        return Err(invalid(
            "brief",
            "too_short",
            format!("a brief needs at least {MIN_BRIEF_CHARS} characters"),
        ));
    }
    if brief_chars > MAX_BRIEF_CHARS {
        return Err(invalid(
            "brief",
            "too_long",
            format!("a brief is capped at {MAX_BRIEF_CHARS} characters"),
        ));
    }
    if input.target_duration_ms == 0 {
        return Err(invalid(
            "target_duration_ms",
            "zero_duration",
            "a film storyboard needs a positive target duration",
        ));
    }

    let scenes: Vec<pure::SceneInput> = input
        .scenes
        .iter()
        .map(|scene| pure::SceneInput {
            id: scene.id.clone(),
            seconds: scene.seconds,
            kind: scene.kind.into(),
            slide: scene.slide.clone(),
            source: scene.source.clone(),
            on_screen_text: scene.on_screen_text.clone(),
            narration: scene.narration.clone(),
        })
        .collect();

    // Structure and budget are checked before a model call is bought: a duplicate id, a
    // zero-second scene or a spine outside tolerance is a 422 and the stub records zero calls.
    pure::validate(&scenes, input.target_duration_ms).map_err(refusal)?;

    let id_list = scenes
        .iter()
        .map(|scene| scene.id.trim())
        .collect::<Vec<_>>()
        .join(", ");
    let system = format!(
        "You write scene-level film storyboards. Answer with a single JSON object and nothing \
         else: {{\"scenes\": [{{\"id\": \"<id>\", \"visual\": \"<what the scene shows>\", \
         \"narration\": \"<one spoken line>\"}}]}}. The scenes array must contain exactly these \
         ids, in this order: {id_list}. Each visual is one or two sentences. Do not add, drop or \
         renumber a scene."
    );
    let user = serde_json::json!({
        "brief": brief,
        "target_duration_ms": input.target_duration_ms,
        "scenes": scenes
            .iter()
            .map(|scene| serde_json::json!({
                "id": scene.id.trim(),
                "seconds": scene.seconds,
                "kind": match scene.kind {
                    pure::SceneKind::Clip => "clip",
                    pure::SceneKind::Slide => "slide",
                    pure::SceneKind::Still => "still",
                },
                "slide": scene.slide.as_deref(),
                "source": scene.source.as_deref(),
                "on_screen_text": scene.on_screen_text.as_deref(),
                "narration": scene.narration.as_deref(),
            }))
            .collect::<Vec<_>>(),
    })
    .to_string();

    let content = compose::ask(
        &mut *tx,
        &ctx,
        compose::Ask {
            action: ACTION,
            system: &system,
            user: &user,
            model: input.model.as_deref(),
            max_tokens: None,
            timeout_ms: TIMEOUT_MS,
        },
    )
    .await?;
    let answer: ModelAnswer = compose::parse(ACTION, &content)?;

    let storyboard = pure::assemble(brief, input.target_duration_ms, &scenes, &answer.scenes)
        .map_err(refusal)?;

    let bytes = serde_json::to_vec(&storyboard).map_err(|error| {
        tracing::error!(%error, action = ACTION, "serialise the film storyboard");
        ActionError::internal()
    })?;
    let bytes_len = bytes.len() as u64;
    let scene_count = u32::try_from(storyboard.scenes.len()).unwrap_or(u32::MAX);
    let title = format!("Film storyboard: {}", short_brief(brief));

    let (document, _version) = create_from_bytes(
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
    Ok(FilmStoryboardOut {
        document_id: document.id,
        total_duration_ms: storyboard.total_duration_ms,
        scene_count,
        bytes: bytes_len,
    })
}

/// The brief's prefix for the stored document's title.
fn short_brief(brief: &str) -> String {
    let mut out: String = brief.chars().take(TITLE_BRIEF_CHARS).collect();
    if brief.chars().count() > TITLE_BRIEF_CHARS {
        out.push_str("...");
    }
    out
}

/// Map a pure refusal onto the family's field-scoped 422.
fn refusal(error: pure::StoryboardError) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: error.field(),
        code: error.code().to_owned(),
        detail: error.to_string(),
    }])
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
