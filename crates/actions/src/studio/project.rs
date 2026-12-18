#![forbid(unsafe_code)]
//! M5V W1 — the project: a `video_project` card, its settings and its one timeline.
//!
//! Project identity is the card (§3.1 of `docs/plans/merqi/M5V/video-editor-design.md`), not a
//! `video_project` table: the card already carries the board, the lane, the thread and the
//! optimistic version. Settings are `card.meta.studio` as `studio.project/1`; the default track
//! preset and the default settings are declared once in `seed/catalogue.json`'s card type
//! definition. The timeline itself is [`super::timeline`]'s document.
//!
//! W1 actions: `studio.project_create` and `studio.project_get`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use schemars::JsonSchema;

use conveyor_domain::ListKind;
use conveyor_store as store;
use conveyor_store::card::NewCard;

use crate::control::{invalid, parent_error, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::timeline::{
    TimelinePreset, active_timeline_tx, create_timeline_document_tx, project_card_tx,
};

/// The project-settings schema discriminator (§3.1).
pub const STUDIO_PROJECT_SCHEMA: &str = "studio.project/1";

/// A project's settings, carried in `card.meta.studio` (§3.1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectSettings {
    /// The schema discriminator; always [`STUDIO_PROJECT_SCHEMA`].
    #[serde(default = "default_schema")]
    pub schema: String,
    /// The project frame rate as an exact rational `[num, den]`.
    #[serde(default = "default_fps")]
    pub fps: [u32; 2],
    /// Frame width in pixels.
    #[serde(default = "default_width")]
    pub width: u32,
    /// Frame height in pixels.
    #[serde(default = "default_height")]
    pub height: u32,
    /// Audio sample rate in hertz.
    #[serde(default = "default_sample_rate")]
    pub sample_rate: u32,
    /// Integrated loudness target in LUFS.
    #[serde(default = "default_loudness")]
    pub loudness_lufs: f64,
    /// True-peak ceiling in dBTP.
    #[serde(default = "default_true_peak")]
    pub true_peak_db: f64,
    /// The transition a new clip edge gets.
    #[serde(default = "default_transition")]
    pub default_transition: String,
    /// The segment-length cap for the render plan.
    #[serde(default = "default_segment_max_ticks")]
    pub segment_max_ticks: u64,
    /// The caption selection a render uses when the timeline plan does not override it.
    #[serde(default)]
    pub captions: ProjectCaptions,
}

/// The caption selection in a project card's studio meta (`studio.captions`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectCaptions {
    /// `cue` (the default), `word`, or `karaoke`.
    #[serde(default = "default_caption_mode")]
    pub mode: String,
}

impl Default for ProjectCaptions {
    fn default() -> Self {
        Self {
            mode: default_caption_mode(),
        }
    }
}

fn default_caption_mode() -> String {
    "cue".to_owned()
}

fn default_schema() -> String {
    STUDIO_PROJECT_SCHEMA.to_owned()
}
fn default_fps() -> [u32; 2] {
    [30000, 1001]
}
fn default_width() -> u32 {
    1920
}
fn default_height() -> u32 {
    1080
}
fn default_sample_rate() -> u32 {
    48000
}
fn default_loudness() -> f64 {
    -14.0
}
fn default_true_peak() -> f64 {
    -1.0
}
fn default_transition() -> String {
    "fade".to_owned()
}
fn default_segment_max_ticks() -> u64 {
    2_700_000
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            schema: default_schema(),
            fps: default_fps(),
            width: default_width(),
            height: default_height(),
            sample_rate: default_sample_rate(),
            loudness_lufs: default_loudness(),
            true_peak_db: default_true_peak(),
            default_transition: default_transition(),
            segment_max_ticks: default_segment_max_ticks(),
            captions: ProjectCaptions::default(),
        }
    }
}

impl ProjectSettings {
    /// The settings' own validity; a stored value is re-checked on read, so corruption is typed.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != STUDIO_PROJECT_SCHEMA {
            return Err(format!(
                "schema must be {STUDIO_PROJECT_SCHEMA:?}, not {:?}",
                self.schema
            ));
        }
        if self.fps[0] == 0 || self.fps[1] == 0 {
            return Err("fps components must be positive".to_owned());
        }
        if self.width == 0 || self.height == 0 {
            return Err("width and height must be positive".to_owned());
        }
        if self.sample_rate == 0 {
            return Err("sample_rate must be positive".to_owned());
        }
        if !self.loudness_lufs.is_finite() || !(-70.0..=-5.0).contains(&self.loudness_lufs) {
            return Err("loudness_lufs must be finite and within -70..=-5".to_owned());
        }
        if !self.true_peak_db.is_finite() || !(-9.0..=0.0).contains(&self.true_peak_db) {
            return Err("true_peak_db must be finite and within -9..=0".to_owned());
        }
        if self.true_peak_db <= self.loudness_lufs {
            return Err("true_peak_db must be above loudness_lufs".to_owned());
        }
        if self.default_transition.trim().is_empty() {
            return Err("default_transition must not be empty".to_owned());
        }
        if self.segment_max_ticks == 0 {
            return Err("segment_max_ticks must be positive".to_owned());
        }
        Ok(())
    }
}

/// Parse `card.meta.studio`, falling back to the design defaults for a card created before the
/// settings existed.
pub(crate) fn settings_from_card(
    card: &store::card::CardRecord,
) -> Result<ProjectSettings, ActionError> {
    let settings = match card.meta.get("studio") {
        None => ProjectSettings::default(),
        Some(value) => serde_json::from_value(value.clone()).map_err(|error| {
            tracing::error!(%error, card = %card.card.id, "studio: the stored project settings do not parse");
            ActionError::new(
                409,
                "project_settings_invalid",
                "the video project's stored settings do not match studio.project/1",
            )
        })?,
    };
    settings.validate().map_err(|detail| {
        tracing::error!(%detail, card = %card.card.id, "studio: the stored project settings are invalid");
        ActionError::new(
            409,
            "project_settings_invalid",
            "the video project's stored settings are invalid",
        )
    })?;
    Ok(settings)
}

/// `studio.project_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectCreateIn {
    /// The board the project's card lands on.
    pub board_id: Uuid,
    /// The lane the card starts in.
    pub list_id: Uuid,
    /// The project title.
    pub name: String,
    /// The brief.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The project settings; absent uses `studio.project/1`'s defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<ProjectSettings>,
}

/// `studio.project_create` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProjectCreateOut {
    /// The `video_project` card.
    pub card_id: String,
    /// The timeline document created at revision 1.
    pub timeline_document_id: String,
    /// The timeline document's version (also the revision seq).
    pub version: u64,
}

/// Create a video project: the `video_project` card, its settings and its revision-1 timeline.
#[crate::action(
    name = "studio.project_create",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_project_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectCreateIn,
) -> Result<HandlerOutput<ProjectCreateOut>, ActionError> {
    let action = "studio.project_create";
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let settings = input.settings.unwrap_or_default();
    settings
        .validate()
        .map_err(|detail| invalid("settings", "invalid_value", detail))?;
    let lane = store::list::get_list_record_tx(&mut *tx, ctx.tenant, input.list_id)
        .await
        .map_err(|error| crate::board::list_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("lane"))?;
    if lane.list.board_id != input.board_id {
        return Err(invalid(
            "list_id",
            "invalid_value",
            "the lane is not on the given board",
        ));
    }
    if lane.list.kind == ListKind::Archive {
        return Err(ActionError::new(
            409,
            "card-create-not-allowed",
            "a video project is not born in the archive lane; create it in a live lane",
        ));
    }

    // The type is seeded through the catalogue import; ensure it here so a tenant seeded before
    // the entry existed still opens its first video project without an admin edit.
    store::board::ensure_video_project_card_type_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "studio.project_create: seed the video_project card type");
            ActionError::internal()
        })?;
    let card_type = store::board::get_card_type_by_code_tx(
        &mut *tx,
        ctx.tenant,
        store::board::VIDEO_PROJECT_CARD_TYPE_CODE,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "studio.project_create: read the video_project card type");
        ActionError::internal()
    })?
    .ok_or_else(|| {
        ActionError::new(
            409,
            "project_type_missing",
            "the tenant has no video_project card type",
        )
    })?;

    let meta = json!({
        "studio": serde_json::to_value(&settings).map_err(|_| ActionError::internal())?,
    });
    store::position::lock_board_tx(&mut *tx, ctx.tenant, input.board_id)
        .await
        .map_err(|error| store_error(error, action))?;
    let position =
        store::position::next_card_position_tx(&mut *tx, ctx.tenant, input.board_id, input.list_id)
            .await
            .map_err(|error| store_error(error, action))?;
    let created = store::card::insert_card_tx(
        &mut *tx,
        ctx.tenant,
        &NewCard {
            list_id: input.list_id,
            card_type_id: card_type.id,
            name: name.to_owned(),
            description: input.description.unwrap_or_default(),
            position,
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: Some(ctx.actor_id),
            job_binding_id: None,
            feature_id: None,
            meta,
        },
    )
    .await
    .map_err(|error| match error {
        store::card::CardStoreError::Parent(error) => parent_error(error, action),
        store::card::CardStoreError::Database(error) => store_error(error, action),
        other => {
            tracing::error!(%other, "studio.project_create: insert the project card");
            ActionError::internal()
        }
    })?;

    let preset = match card_type
        .definition
        .pointer("/studio/default_track_preset")
        .and_then(Value::as_str)
    {
        Some("empty") => TimelinePreset::Empty,
        _ => TimelinePreset::Standard,
    };
    let timeline = create_timeline_document_tx(
        &mut *tx, &ctx, created.id, name, &settings, preset, "create",
    )
    .await?;
    let version = timeline.version.get();
    Ok(HandlerOutput::created(ProjectCreateOut {
        card_id: created.id.to_string(),
        timeline_document_id: timeline.id.to_string(),
        version,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

/// `studio.project_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectGetIn {
    /// The `video_project` card.
    pub card_id: Uuid,
}

/// The project card as the studio reads it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProjectCardOut {
    /// The card id.
    pub id: String,
    /// The project title.
    pub name: String,
    /// The brief.
    pub description: String,
    /// The board it sits on.
    pub board_id: String,
    /// The lane it sits in.
    pub list_id: String,
    /// Always `video_project`.
    pub card_type_code: String,
    /// Whether the project is archived.
    pub archived: bool,
    /// The card's optimistic-concurrency version.
    pub version: u64,
    /// `meta.studio` — the project settings.
    pub settings: Value,
}

/// The project's timeline pointer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TimelinePointerOut {
    /// The timeline document.
    pub id: String,
    /// Its version (also the revision seq).
    pub version: u64,
}

/// One media-bin document (the bin itself is W3; this is the pointer the project read returns).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProjectMediaOut {
    /// The media document.
    pub document_id: String,
    /// Its title.
    pub title: String,
    /// Always `media`.
    pub role: String,
    /// The media bytes' sha256.
    pub content_hash: Option<String>,
    /// Its version.
    pub version: u64,
}

/// `studio.project_get` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProjectGetOut {
    /// The project card.
    pub card: ProjectCardOut,
    /// The one active timeline, or `null` before it is created.
    pub timeline: Option<TimelinePointerOut>,
    /// The project's media-bin documents.
    pub media: Vec<ProjectMediaOut>,
    /// The caller's tenant role (`admin`, `member`, `viewer`).
    pub role: String,
    /// The timeline's last-render pointer, when one exists.
    pub last_render: Option<Value>,
}

/// Read one video project, its timeline pointer and its media bin.
#[crate::action(
    name = "studio.project_get",
    version = 1,
    kind = "internal",
    scopes = ["studio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_project_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectGetIn,
) -> Result<HandlerOutput<ProjectGetOut>, ActionError> {
    let action = "studio.project_get";
    let card = project_card_tx(&mut *tx, &ctx, input.card_id).await?;
    let timeline = active_timeline_tx(&mut *tx, &ctx, card.card.id).await?;
    let last_render = timeline
        .as_ref()
        .and_then(|record| record.meta.pointer("/studio/last_render").cloned());
    let (documents, _) = store::document::list_documents_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::DocumentFilter {
            card_id: Some(card.card.id),
            ..store::document::DocumentFilter::default()
        },
        &store::document::DocumentPage::new(100),
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    let media = documents
        .into_iter()
        .filter(|record| record.status == "active")
        .filter(|record| {
            record.meta.pointer("/studio/role").and_then(Value::as_str) == Some("media")
        })
        .map(|record| ProjectMediaOut {
            document_id: record.id.to_string(),
            title: record.title,
            role: "media".to_owned(),
            content_hash: record.content_hash,
            version: record.version.get(),
        })
        .collect();
    let settings =
        serde_json::to_value(settings_from_card(&card)?).map_err(|_| ActionError::internal())?;
    let version = card.card.version.get();
    Ok(HandlerOutput::ok(ProjectGetOut {
        card: ProjectCardOut {
            id: card.card.id.to_string(),
            name: card.name,
            description: card.description,
            board_id: card.card.board_id.to_string(),
            list_id: card.card.list_id.to_string(),
            card_type_code: card.card_type_code,
            archived: card.card.archived_at.is_some(),
            version,
            settings,
        },
        timeline: timeline.map(|record| TimelinePointerOut {
            id: record.id.to_string(),
            version: record.version.get(),
        }),
        media,
        role: ctx.role.as_str().to_owned(),
        last_render,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    // @verify=RES-1.2
    #[test]
    fn loudness_contract_bounds_and_pairing() {
        assert_eq!(ProjectSettings::default().validate(), Ok(()));

        let too_loud = ProjectSettings {
            loudness_lufs: -4.0,
            ..Default::default()
        };
        assert_eq!(
            too_loud.validate(),
            Err("loudness_lufs must be finite and within -70..=-5".to_owned())
        );

        let peak_too_low = ProjectSettings {
            true_peak_db: -10.0,
            ..Default::default()
        };
        assert_eq!(
            peak_too_low.validate(),
            Err("true_peak_db must be finite and within -9..=0".to_owned())
        );

        let peak_positive = ProjectSettings {
            true_peak_db: 0.5,
            ..Default::default()
        };
        assert_eq!(
            peak_positive.validate(),
            Err("true_peak_db must be finite and within -9..=0".to_owned())
        );

        let peak_not_above_loudness = ProjectSettings {
            loudness_lufs: -5.0,
            true_peak_db: -6.0,
            ..Default::default()
        };
        assert_eq!(
            peak_not_above_loudness.validate(),
            Err("true_peak_db must be above loudness_lufs".to_owned())
        );

        let peak_equal_loudness = ProjectSettings {
            loudness_lufs: -6.0,
            true_peak_db: -6.0,
            ..Default::default()
        };
        assert_eq!(
            peak_equal_loudness.validate(),
            Err("true_peak_db must be above loudness_lufs".to_owned())
        );

        let boundary = ProjectSettings {
            loudness_lufs: -70.0,
            true_peak_db: -9.0,
            ..Default::default()
        };
        assert_eq!(boundary.validate(), Ok(()));
    }
}
