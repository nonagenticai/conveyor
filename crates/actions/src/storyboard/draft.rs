#![forbid(unsafe_code)]
//! `storyboards.draft` — one content brief into a draft board (#2433 P1).
//!
//! The brief names a subject, a target duration and a scene budget; the action produces an
//! ordered scene/panel row-set that satisfies the existing panel schema and creates it through
//! the same `create_draft_tx` every other version reaches, so the draft inherits the version
//! family's whole contract (one live draft per key, per-panel locks, approval rules). The
//! generation is deterministic: the action composes the brief, it does not call a model.
//!
//! An unusable brief — blank subject, a scene count outside the bound, a non-positive or
//! unbounded duration — is refused before the store is called, so no board row is created.

use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::storyboard::{
    SceneIn, board_view, etag_of, invalid, scene_inputs, storyboard_error, verbatim_value,
};

/// The most scenes one brief may request. A storyboard past this is a plan, not a brief.
const MAX_SCENES: u32 = 50;
/// The longest storyboard a brief may target, in seconds (one hour).
const MAX_DURATION_SECONDS: f64 = 3600.0;

/// `storyboards.draft` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardDraftIn {
    /// The version-family key the draft is created under.
    pub key: String,
    /// The display title.
    pub title: String,
    /// What the board is about.
    pub subject: String,
    /// The intended running time, in seconds.
    pub target_duration_seconds: f64,
    /// How many scenes the brief asks for (`1..=50`).
    pub scene_budget: u32,
    /// The owning project, when the board belongs to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Configured verbatim items every voice-over line set must carry.
    #[serde(default)]
    pub verbatim_items: Vec<String>,
}

/// Draft a storyboard from the brief.
#[crate::action(
    name = "storyboards.draft",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_draft(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StoryboardDraftIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let subject = input.subject.trim();
    if subject.is_empty() {
        return Err(invalid("subject", "required", "must not be empty"));
    }
    if input.scene_budget == 0 || input.scene_budget > MAX_SCENES {
        return Err(invalid(
            "scene_budget",
            "out_of_bounds",
            format!("must be between 1 and {MAX_SCENES} scenes"),
        ));
    }
    if !input.target_duration_seconds.is_finite()
        || input.target_duration_seconds <= 0.0
        || input.target_duration_seconds > MAX_DURATION_SECONDS
    {
        return Err(invalid(
            "target_duration_seconds",
            "out_of_bounds",
            format!("must be greater than 0 and at most {MAX_DURATION_SECONDS} seconds"),
        ));
    }

    let per_scene = input.target_duration_seconds / f64::from(input.scene_budget);
    let scenes: Vec<SceneIn> = (0..input.scene_budget)
        .map(|index| {
            let number = index + 1;
            SceneIn {
                id: None,
                title: format!("Scene {number}"),
                synopsis: Some(format!(
                    "{subject}: beat {number} of {}",
                    input.scene_budget
                )),
                panels: vec![super::PanelIn {
                    id: None,
                    action_description: format!(
                        "{subject}: beat {number} of {}",
                        input.scene_budget
                    ),
                    dialogue: None,
                    vo_text: None,
                    shot_number: Some(format!("{number}A")),
                    shot_size: None,
                    angle: None,
                    movement: None,
                    transition_out: None,
                    duration_seconds: Some(per_scene),
                    characters: Vec::new(),
                    props: Vec::new(),
                    location: None,
                }],
            }
        })
        .collect();
    let scenes = scene_inputs(&scenes)?;

    let record = store::storyboard::create_draft_tx(
        &mut *tx,
        ctx.tenant,
        &store::storyboard::NewStoryboard {
            key: key.to_owned(),
            title: title.to_owned(),
            project_id: input.project_id,
            verbatim_items: verbatim_value(&input.verbatim_items),
            created_by: ctx.actor_id.to_string(),
            scenes,
            assets: Vec::new(),
        },
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.draft"))?;

    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.draft"))?
        .ok_or_else(super::not_found)?;
    store::storyboard::record_view_events_tx(
        &mut *tx,
        ctx.tenant,
        &view,
        "created",
        &ctx.actor_id.to_string(),
        &serde_json::json!({"source": "brief"}),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.draft"))?;
    Ok(HandlerOutput::created(board_view(&view)).with_etag(etag_of(view.storyboard.lock_version)))
}
