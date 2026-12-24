#![forbid(unsafe_code)]
//! `storyboards.events` — the ordered panel/scene edit feed (#2433 P4).
//!
//! One action with a subject filter: a feed for one panel, one for one scene, or the whole
//! board's trail when neither is named. The trail is keyed by the version family
//! (`storyboard.key`), so a later version of the same board keeps the history, and every event
//! carries the `board_version` that produced it. Events are append-only: a panel's feed never
//! shows another panel's events.

use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::storyboard::{invalid, storyboard_error};

/// `storyboards.events` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardEventsIn {
    /// Any version of the board whose key's feed is read.
    pub id: Uuid,
    /// Filter to one panel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel_id: Option<Uuid>,
    /// Filter to one scene.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<Uuid>,
}

/// One edit event as the feed returns it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct StoryboardEventOut {
    /// The event id.
    pub id: String,
    /// The board version row that produced the event.
    pub storyboard_id: String,
    /// `panel | scene`.
    pub subject_kind: String,
    /// The edited panel or scene.
    pub subject_id: String,
    /// `created | updated | rewritten | image_attached | restored`.
    pub event_type: String,
    /// The `storyboard.version` that produced the event.
    pub board_version: i64,
    /// The board lock version at the time.
    pub lock_version: i64,
    /// The acting user.
    pub actor_id: String,
    /// Event-specific detail.
    pub detail: serde_json::Value,
    /// Creation time.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Read a panel's, a scene's or the board's event feed, oldest first.
#[crate::action(
    name = "storyboards.events",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_events(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StoryboardEventsIn,
) -> Result<Vec<StoryboardEventOut>, ActionError> {
    if input.panel_id.is_some() && input.scene_id.is_some() {
        return Err(invalid(
            "panel_id",
            "one_subject",
            "name a panel or a scene, not both",
        ));
    }
    let header = store::storyboard::get_header_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.events"))?;
    let (subject_kind, subject_id) = match (input.panel_id, input.scene_id) {
        (Some(id), None) => (Some("panel"), Some(id)),
        (None, Some(id)) => (Some("scene"), Some(id)),
        _ => (None, None),
    };
    let rows = store::storyboard::list_events_tx(
        &mut *tx,
        ctx.tenant,
        &header.key,
        subject_kind,
        subject_id,
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.events"))?;
    Ok(rows
        .into_iter()
        .map(|row| StoryboardEventOut {
            id: row.id.to_string(),
            storyboard_id: row.storyboard_id.to_string(),
            subject_kind: row.subject_kind,
            subject_id: row.subject_id.to_string(),
            event_type: row.event_type,
            board_version: row.board_version,
            lock_version: row.lock_version,
            actor_id: row.actor_id,
            detail: row.detail,
            created_at: row.created_at,
        })
        .collect())
}
