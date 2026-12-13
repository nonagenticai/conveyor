#![forbid(unsafe_code)]
//! The storyboard panel board and its per-line voice-over (#1804).
//!
//! A board is a **version family** (`conveyor_store::storyboard`): rows share `(tenant_id, key)`,
//! each with its own `version` and `status`. Two partial unique indexes carry the invariant — at
//! most one `draft` and at most one `approved` per key — so "two drafts of one key" and "approve a
//! second draft" are refused by the database, never by a check two transactions can both pass.
//!
//! The action layer here is deliberately thin: it converts the wire documents to the store inputs,
//! applies the `If-Match` precondition (`CONTRACT §3`) and maps the store's typed errors to
//! `404`/`409` (carrying the current representation)/`422`. Every validation that decides whether a
//! row is legal — speed bounds, line duration, verbatim coverage, per-panel locks — lives in the
//! store, so it holds for every caller of the transaction.
//!
//! **Per-panel compare-and-swap.** `storyboards.reorder` carries a `(panel_id, lock_version)` pair
//! per panel; one stale lock refuses the whole reorder with `409` and moves nothing.
//!
//! **Verbatim voice-over.** A line's text is stored byte-for-byte. The action layer never trims it;
//! trimming would break the product's guarantee that a reviewer's words reach the synthesizer
//! unchanged.

use chrono::{DateTime, Utc};
use conveyor_domain::Version;
use conveyor_store as store;
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::invoke::ActionError;
use crate::spec::FieldError;

pub mod assets;
pub mod boards;
pub mod draft;
pub mod events;
pub mod panel_authoring;
pub mod snapshots;
pub mod vo;

/// The shot-size vocabulary migration `0152` accepts.
const SHOT_SIZES: &[&str] = &[
    "EWS",
    "WS",
    "LS",
    "MLS",
    "MS",
    "MCU",
    "CU",
    "ECU",
    "establishing",
    "insert",
    "OTS",
    "POV",
    "two_shot",
];
/// The camera-angle vocabulary migration `0152` accepts.
const ANGLES: &[&str] = &["eye_level", "high", "low", "dutch", "overhead", "worm"];
/// The camera-movement vocabulary migration `0152` accepts.
const MOVEMENTS: &[&str] = &[
    "static", "pan", "tilt", "dolly", "zoom", "crane", "handheld", "push_in", "pull_out",
];
/// The outgoing-transition vocabulary migration `0152` accepts.
const TRANSITIONS: &[&str] = &[
    "cut",
    "dissolve",
    "wipe",
    "fade_in",
    "fade_out",
    "match_cut",
];
/// The three asset kinds a panel may resolve.
const ASSET_KINDS: &[&str] = &["character", "location", "prop"];

// ── inputs ────────────────────────────────────────────────────────────────────────────────

/// One character/location/prop asset the caller declares before panels resolve names against it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetIn {
    /// `character | location | prop`.
    pub kind: String,
    /// The stable key within the kind; blank falls back to the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The display name panels refer to.
    pub name: String,
    /// A short description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// One panel, with all twelve w2v fields. `id` is honoured only by `storyboards.update`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PanelIn {
    /// The existing panel to update in place (ignored on create).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    /// What happens in the shot.
    pub action_description: String,
    /// Spoken dialogue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialogue: Option<String>,
    /// Voice-over text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vo_text: Option<String>,
    /// The shot number (text; w2v emits it as a string).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_number: Option<String>,
    /// The shot size vocabulary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_size: Option<String>,
    /// The camera angle vocabulary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angle: Option<String>,
    /// The camera movement vocabulary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movement: Option<String>,
    /// The outgoing transition vocabulary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition_out: Option<String>,
    /// The panel duration in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<f64>,
    /// Character asset names.
    #[serde(default)]
    pub characters: Vec<String>,
    /// Prop asset names.
    #[serde(default)]
    pub props: Vec<String>,
    /// A location asset name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

/// One scene, in board order, with its panels in board order.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneIn {
    /// The existing scene to update in place (ignored on create).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    /// The scene title.
    pub title: String,
    /// The scene synopsis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synopsis: Option<String>,
    /// The scene's panels, in order.
    pub panels: Vec<PanelIn>,
}

/// `storyboards.create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardCreateIn {
    /// The version-family key.
    pub key: String,
    /// The display title.
    pub title: String,
    /// The owning project, when the board belongs to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Every configured item must appear in the board's voice-over lines.
    #[serde(default)]
    pub verbatim_items: Vec<String>,
    /// Assets to upsert before panel names are resolved.
    #[serde(default)]
    pub assets: Vec<AssetIn>,
    /// The row-set.
    pub scenes: Vec<SceneIn>,
}

/// `storyboards.get` / `.update` / `.reorder` / `.approve` input's common id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardIdIn {
    /// The version row id.
    pub id: Uuid,
}

/// `storyboards.list` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct StoryboardListIn {
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: crate::views::PageIn,
}

/// `storyboards.update` input: a full replacement of the row-set. The row version travels as
/// `If-Match` (or `_version`), never in the body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardUpdateIn {
    /// The draft version to edit.
    pub id: Uuid,
    /// The new title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Replaces the configured verbatim items when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verbatim_items: Option<Vec<String>>,
    /// Assets to upsert before panel names are resolved.
    #[serde(default)]
    pub assets: Vec<AssetIn>,
    /// The whole row-set, in order.
    pub scenes: Vec<SceneIn>,
}

/// One `(panel_id, lock_version)` compare-and-swap pair of a reorder.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PanelOrderIn {
    /// The panel to place.
    pub id: Uuid,
    /// The lock the caller read for that panel.
    pub lock_version: i64,
}

/// `storyboards.reorder` input: the desired order, one CAS pair per panel.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardReorderIn {
    /// The draft to reorder.
    pub id: Uuid,
    /// Every panel of the board, in the desired order.
    pub panels: Vec<PanelOrderIn>,
}

/// `storyboards.approve` input: approve one panel, or finalize the whole draft.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardApproveIn {
    /// The draft version.
    pub id: Uuid,
    /// Approve this one panel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel_id: Option<Uuid>,
    /// Finalize the draft: every panel must already be approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finalize: Option<bool>,
}

/// `storyboards.restore` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardRestoreIn {
    /// The version whose row-set is copied into a new draft.
    pub source_version_id: Uuid,
}

/// One voice-over line of `vo_lines.set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VoLineIn {
    /// The reviewer's text, stored byte-for-byte.
    pub text: String,
    /// The line's duration in seconds (must be positive).
    pub seconds: f64,
    /// The voice pack to synthesise with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_pack: Option<String>,
    /// The synthesis speed (`0.5–2.0`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
}

/// `vo_lines.set` input: replace one panel's whole line set.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VoLinesSetIn {
    /// The panel whose lines are replaced.
    pub panel_id: Uuid,
    /// The panel's lines, in order.
    pub lines: Vec<VoLineIn>,
}

// ── outputs ───────────────────────────────────────────────────────────────────────────────

/// A storyboard version header as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StoryboardOut {
    /// The row id.
    pub id: String,
    /// The version-family key.
    pub key: String,
    /// The display title.
    pub title: String,
    /// The owning project, when it names one.
    pub project_id: Option<String>,
    /// `draft | approved | superseded`.
    pub status: String,
    /// The version within the key.
    pub version: i64,
    /// The optimistic-concurrency counter the `ETag` carries.
    pub lock_version: i64,
    /// The configured verbatim items.
    pub verbatim_items: Vec<String>,
    /// Who approved the version, once approved.
    pub approved_by: Option<String>,
    /// When the version was approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// Who created the version.
    pub created_by: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// A character/location/prop asset as a read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AssetOut {
    /// The row id.
    pub id: String,
    /// `character | location | prop`.
    pub kind: String,
    /// The stable key within the kind.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The description.
    pub description: String,
}

/// One voice-over line as a read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VoLineOut {
    /// The row id.
    pub id: String,
    /// The owning panel.
    pub panel_id: String,
    /// The line's order within the panel.
    pub position: i32,
    /// The reviewer's text, byte-for-byte.
    pub text: String,
    /// The line's duration in seconds.
    pub seconds: f64,
    /// The voice pack (`""` when none).
    pub voice_pack: String,
    /// The synthesis speed.
    pub speed: f64,
}

/// One generated image of a panel as a read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PanelImageOut {
    /// The image row id.
    pub id: String,
    /// The generation that produced the image.
    pub job_id: String,
    /// The stored document, when its bytes are still addressable.
    pub document_id: Option<String>,
    /// The prompt the generation ran with.
    pub prompt: String,
    /// The stored MIME type.
    pub content_type: String,
    /// Who requested the generation.
    pub created_by: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

/// One panel with its ordered voice-over lines.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PanelOut {
    /// The row id.
    pub id: String,
    /// The owning scene.
    pub scene_id: String,
    /// The panel's board-wide order.
    pub position: i32,
    /// What happens in the shot.
    pub action_description: String,
    /// Spoken dialogue.
    pub dialogue: String,
    /// Voice-over text.
    pub vo_text: String,
    /// The shot number.
    pub shot_number: String,
    /// The shot-size vocabulary.
    pub shot_size: String,
    /// The camera-angle vocabulary.
    pub angle: String,
    /// The camera-movement vocabulary.
    pub movement: String,
    /// The outgoing-transition vocabulary.
    pub transition_out: String,
    /// The panel duration in seconds.
    pub duration_seconds: f64,
    /// Resolved character asset ids.
    pub characters: Vec<String>,
    /// Resolved prop asset ids.
    pub props: Vec<String>,
    /// The resolved location asset id.
    pub location_id: Option<String>,
    /// The per-panel compare-and-swap counter.
    pub lock_version: i64,
    /// Who approved the panel, once approved.
    pub approved_by: Option<String>,
    /// When the panel was approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// The panel's newest generated image, when it has one.
    pub image: Option<PanelImageOut>,
    /// The panel's voice-over lines, in order.
    pub vo_lines: Vec<VoLineOut>,
}

/// One scene with its ordered panels.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SceneOut {
    /// The row id.
    pub id: String,
    /// The scene's order within the board.
    pub position: i32,
    /// The scene title.
    pub title: String,
    /// The scene synopsis.
    pub synopsis: String,
    /// The scene's panels, in board order.
    pub panels: Vec<PanelOut>,
}

/// One entry in a board key's version history.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VersionSummaryOut {
    /// The version row id.
    pub id: String,
    /// The version within the key.
    pub version: i64,
    /// `draft | approved | superseded`.
    pub status: String,
    /// Who approved it, when approved.
    pub approved_by: Option<String>,
    /// When it was approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// The version's title.
    pub title: String,
}

/// One version of a board, fully nested.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BoardView {
    /// The version header, flattened into the board document: a reader sees `id`, `key`,
    /// `title`, `status`, `version`, `lock_version`, `approved_by`, … at the top level.
    #[serde(flatten)]
    pub storyboard: StoryboardOut,
    /// The version's scenes, in order.
    pub scenes: Vec<SceneOut>,
    /// Every asset the version's panels resolve, deduplicated.
    pub assets: Vec<AssetOut>,
    /// The other versions of the same key, newest first.
    pub versions: Vec<VersionSummaryOut>,
}

/// A compact summary of one live version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SummaryOut {
    /// The version row id.
    pub id: String,
    /// The version's title.
    pub title: String,
    /// The version within the key.
    pub version: i64,
    /// The board-level compare-and-swap counter.
    pub lock_version: i64,
    /// `draft | approved`.
    pub status: String,
    /// Who approved it, when approved.
    pub approved_by: Option<String>,
    /// When it was approved.
    pub approved_at: Option<DateTime<Utc>>,
}

/// One key's live board: its current draft and/or its approved version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LiveBoardOut {
    /// The version-family key.
    pub key: String,
    /// The live version's title (the draft when one exists, otherwise the approved version).
    pub title: String,
    /// The key's one live draft, when it has one.
    pub draft: Option<SummaryOut>,
    /// The key's one live approved version, when it has one.
    pub approved: Option<SummaryOut>,
}

// ── refusal helpers ──────────────────────────────────────────────────────────────────────

/// A `422` on one field of the caller's document.
pub(crate) fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// A board that does not exist in the caller's tenant.
pub(crate) fn not_found() -> ActionError {
    ActionError::new(404, "storyboard.not_found", "no storyboard in this tenant")
}

/// Map a storyboard-store refusal to its action contract.
///
/// `VersionMismatch` carries a `409` here; the handlers that can name the current representation
/// (`update`, `reorder`, `approve`) catch it first and attach it.
pub(crate) fn storyboard_error(
    error: store::storyboard::StoryboardStoreError,
    action: &str,
) -> ActionError {
    use store::storyboard::StoryboardStoreError as E;
    match error {
        E::NotFound => not_found(),
        E::DraftExists => ActionError::new(
            409,
            "storyboard.draft_exists",
            "this key already has a draft; edit it, or approve it before creating another version",
        ),
        E::NotDraft(status) => ActionError::new(
            409,
            "storyboard.not_draft",
            format!("the storyboard is {status}, not a draft"),
        ),
        E::VersionMismatch { current } => ActionError::new(
            409,
            "storyboard.version_mismatch",
            format!("the storyboard moved to lock version {current} before this call"),
        ),
        E::PanelsNotApproved { remaining } => ActionError::new(
            409,
            "storyboard.panels_not_approved",
            format!("{remaining} panel(s) are not approved yet"),
        ),
        E::ReorderIncomplete { expected, got } => invalid(
            "panels",
            "reorder_incomplete",
            format!("the board has {expected} panel(s); the reorder named {got}"),
        ),
        E::DuplicateId { id } => invalid(
            "scenes",
            "duplicate_id",
            format!("row {id} is named more than once"),
        ),
        E::InvalidSpeed { speed } => invalid(
            "speed",
            "speed_out_of_range",
            format!("voice-over speed {speed} is outside 0.5–2.0"),
        ),
        E::InvalidSeconds { seconds } => invalid(
            "seconds",
            "invalid_value",
            format!("voice-over seconds must be positive, got {seconds}"),
        ),
        E::LinesOverDuration { total, duration } => invalid(
            "seconds",
            "overrun",
            format!("voice-over lines total {total} s, longer than the panel's {duration} s"),
        ),
        E::MissingVerbatim { item } => invalid(
            "text",
            "missing_verbatim",
            format!(
                "the configured verbatim item {item:?} does not appear in the voice-over lines"
            ),
        ),
        E::UnknownAsset { kind, name } => invalid(
            "characters",
            "unknown_asset",
            format!("no {kind} asset named {name:?} exists in this tenant"),
        ),
        E::ProjectNotFound => ActionError::new(
            404,
            "storyboard.project_not_found",
            "the referenced project does not exist in this tenant",
        ),
        E::PanelNotFound => ActionError::new(
            404,
            "storyboard.panel_not_found",
            "the panel does not exist on this storyboard",
        ),
        E::AssetExists => ActionError::new(
            409,
            "storyboard.asset_exists",
            "an asset with this kind and key already exists on the board",
        ),
        E::AssetNotFound => ActionError::new(
            404,
            "storyboard.asset_not_found",
            "the asset does not exist on this board",
        ),
        E::AssetInUse => ActionError::new(
            409,
            "storyboard.asset_in_use",
            "a panel on the board still references this asset; detach it before deleting",
        ),
        E::SnapshotNotFound => ActionError::new(
            404,
            "storyboard.snapshot_not_found",
            "the snapshot does not exist for this board",
        ),
        E::SnapshotExists => ActionError::new(
            409,
            "storyboard.snapshot_exists",
            "a snapshot with this name already exists for the board",
        ),
        E::SnapshotInvalid => ActionError::internal(),
        E::BranchExists(name) => ActionError::new(
            409,
            "storyboard.branch_exists",
            format!("a branch named {name:?} already exists for this storyboard"),
        ),
        E::BranchNotFound => ActionError::new(
            404,
            "storyboard.branch_not_found",
            "the storyboard branch does not exist in this tenant",
        ),
        E::InvalidMergeTarget => invalid(
            "target_storyboard_id",
            "not_a_branch_target",
            "the target must be this branch's root storyboard or another branch of the same root",
        ),
        E::Conflicted { panels } => ActionError::new(
            409,
            "storyboard.merge_conflict",
            format!(
                "{} panel(s) were edited differently on both sides: {}",
                panels.len(),
                panels.join(", ")
            ),
        ),
        E::Database(error) => {
            tracing::error!(%error, action, "storyboard store failure");
            ActionError::internal()
        }
    }
}

// ── conversion helpers ───────────────────────────────────────────────────────────────────

/// A JSON number as a decimal, refusing a value that does not fit.
pub(crate) fn decimal(raw: f64, field: &str) -> Result<Decimal, ActionError> {
    Decimal::try_from(raw).map_err(|_| invalid(field, "invalid_value", "is not a decimal number"))
}

/// Check a supplied vocabulary value against the schema's own list.
fn vocabulary(value: &str, allowed: &[&str], field: &str) -> Result<(), ActionError> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(invalid(
            field,
            "invalid_value",
            format!("must be one of {}", allowed.join(", ")),
        ))
    }
}

/// Convert one wire panel to its store input, applying the column defaults for absent members.
pub(crate) fn panel_input(
    input: &PanelIn,
) -> Result<store::storyboard::StoryboardPanelInput, ActionError> {
    let mut out = store::storyboard::StoryboardPanelInput {
        id: input.id,
        ..Default::default()
    };
    out.action_description.clone_from(&input.action_description);
    if let Some(dialogue) = &input.dialogue {
        out.dialogue.clone_from(dialogue);
    }
    if let Some(vo_text) = &input.vo_text {
        out.vo_text.clone_from(vo_text);
    }
    if let Some(shot_number) = &input.shot_number {
        out.shot_number.clone_from(shot_number);
    }
    if let Some(shot_size) = &input.shot_size {
        vocabulary(shot_size, SHOT_SIZES, "shot_size")?;
        out.shot_size.clone_from(shot_size);
    }
    if let Some(angle) = &input.angle {
        vocabulary(angle, ANGLES, "angle")?;
        out.angle.clone_from(angle);
    }
    if let Some(movement) = &input.movement {
        vocabulary(movement, MOVEMENTS, "movement")?;
        out.movement.clone_from(movement);
    }
    if let Some(transition_out) = &input.transition_out {
        vocabulary(transition_out, TRANSITIONS, "transition_out")?;
        out.transition_out.clone_from(transition_out);
    }
    out.duration_seconds = match input.duration_seconds {
        Some(seconds) => decimal(seconds, "duration_seconds")?,
        None => Decimal::ZERO,
    };
    out.characters.clone_from(&input.characters);
    out.props.clone_from(&input.props);
    out.location.clone_from(&input.location);
    Ok(out)
}

/// Convert one wire scene to its store input.
fn scene_input(input: &SceneIn) -> Result<store::storyboard::StoryboardSceneInput, ActionError> {
    let panels = input
        .panels
        .iter()
        .map(panel_input)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(store::storyboard::StoryboardSceneInput {
        id: input.id,
        title: input.title.clone(),
        synopsis: input.synopsis.clone().unwrap_or_default(),
        panels,
    })
}

/// Convert every wire scene to its store input, in order.
pub(crate) fn scene_inputs(
    scenes: &[SceneIn],
) -> Result<Vec<store::storyboard::StoryboardSceneInput>, ActionError> {
    scenes.iter().map(scene_input).collect()
}

/// Convert one wire asset to its store input, checking the kind.
pub(crate) fn asset_input(
    input: &AssetIn,
) -> Result<store::storyboard::NewStoryboardAsset, ActionError> {
    vocabulary(&input.kind, ASSET_KINDS, "assets.kind")?;
    Ok(store::storyboard::NewStoryboardAsset {
        kind: input.kind.clone(),
        key: input.key.clone().unwrap_or_default(),
        name: input.name.clone(),
        description: input.description.clone().unwrap_or_default(),
    })
}

/// Convert every wire asset to its store input, in order.
pub(crate) fn asset_inputs(
    assets: &[AssetIn],
) -> Result<Vec<store::storyboard::NewStoryboardAsset>, ActionError> {
    assets.iter().map(asset_input).collect()
}

/// The configured verbatim items as the JSON array the store column holds.
pub(crate) fn verbatim_value(items: &[String]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|item| Value::String(item.clone()))
            .collect(),
    )
}

/// The configured verbatim items of a stored row (an absent or non-array value configures none).
pub(crate) fn verbatim_items(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

// ── output helpers ──────────────────────────────────────────────────────────────────────

/// A decimal as a JSON number.
fn number(value: Decimal) -> f64 {
    use rust_decimal::prelude::ToPrimitive;
    value.to_f64().unwrap_or_default()
}

/// One stored voice-over line as a read returns it.
pub(crate) fn vo_line_out(line: &store::storyboard::StoryboardVoLineRecord) -> VoLineOut {
    VoLineOut {
        id: line.id.to_string(),
        panel_id: line.panel_id.to_string(),
        position: line.position,
        text: line.text.clone(),
        seconds: number(line.seconds),
        voice_pack: line.voice_pack.clone(),
        speed: number(line.speed),
    }
}

/// One stored panel (with its lines) as a read returns it.
fn panel_out(view: &store::storyboard::StoryboardPanelView) -> PanelOut {
    let panel = &view.panel;
    PanelOut {
        id: panel.id.to_string(),
        scene_id: panel.scene_id.to_string(),
        position: panel.position,
        action_description: panel.action_description.clone(),
        dialogue: panel.dialogue.clone(),
        vo_text: panel.vo_text.clone(),
        shot_number: panel.shot_number.clone(),
        shot_size: panel.shot_size.clone(),
        angle: panel.angle.clone(),
        movement: panel.movement.clone(),
        transition_out: panel.transition_out.clone(),
        duration_seconds: number(panel.duration_seconds),
        characters: panel.characters.iter().map(ToString::to_string).collect(),
        props: panel.props.iter().map(ToString::to_string).collect(),
        location_id: panel.location_id.map(|id| id.to_string()),
        lock_version: panel.lock_version,
        approved_by: panel.approved_by.clone(),
        approved_at: panel.approved_at,
        image: view.image.as_ref().map(|image| PanelImageOut {
            id: image.id.to_string(),
            job_id: image.job_id.to_string(),
            document_id: image.document_id.map(|id| id.to_string()),
            prompt: image.prompt.clone(),
            content_type: image.content_type.clone(),
            created_by: image.created_by.clone(),
            created_at: image.created_at,
        }),
        vo_lines: view.vo_lines.iter().map(vo_line_out).collect(),
    }
}

/// One stored scene as a read returns it.
fn scene_out(view: &store::storyboard::StoryboardSceneView) -> SceneOut {
    SceneOut {
        id: view.scene.id.to_string(),
        position: view.scene.position,
        title: view.scene.title.clone(),
        synopsis: view.scene.synopsis.clone(),
        panels: view.panels.iter().map(panel_out).collect(),
    }
}

/// One stored version header as a read returns it.
pub(crate) fn storyboard_out(record: &store::storyboard::StoryboardRecord) -> StoryboardOut {
    StoryboardOut {
        id: record.id.to_string(),
        key: record.key.clone(),
        title: record.title.clone(),
        project_id: record.project_id.map(|id| id.to_string()),
        status: record.status.clone(),
        version: record.version,
        lock_version: record.lock_version,
        verbatim_items: verbatim_items(&record.verbatim_items),
        approved_by: record.approved_by.clone(),
        approved_at: record.approved_at,
        created_by: record.created_by.clone(),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// One stored asset as a read returns it.
pub(crate) fn asset_out(asset: &store::storyboard::StoryboardAssetRecord) -> AssetOut {
    AssetOut {
        id: asset.id.to_string(),
        kind: asset.kind.clone(),
        key: asset.key.clone(),
        name: asset.name.clone(),
        description: asset.description.clone(),
    }
}

/// A fully nested version as every read returns it.
pub(crate) fn board_view(view: &store::storyboard::StoryboardView) -> BoardView {
    BoardView {
        storyboard: storyboard_out(&view.storyboard),
        scenes: view.scenes.iter().map(scene_out).collect(),
        assets: view.assets.iter().map(asset_out).collect(),
        versions: view
            .versions
            .iter()
            .map(|version| VersionSummaryOut {
                id: version.id.to_string(),
                version: version.version,
                status: version.status.clone(),
                approved_by: version.approved_by.clone(),
                approved_at: version.approved_at,
                title: version.title.clone(),
            })
            .collect(),
    }
}

/// One stored live board as the list returns it.
pub(crate) fn live_board_out(board: &store::storyboard::LiveBoard) -> LiveBoardOut {
    let summary = |summary: &store::storyboard::StoryboardSummary| SummaryOut {
        id: summary.id.to_string(),
        title: summary.title.clone(),
        version: summary.version,
        lock_version: summary.lock_version,
        status: summary.status.clone(),
        approved_by: summary.approved_by.clone(),
        approved_at: summary.approved_at,
    };
    let title = board
        .draft
        .as_ref()
        .or(board.approved.as_ref())
        .map(|summary| summary.title.clone())
        .unwrap_or_default();
    LiveBoardOut {
        key: board.key.clone(),
        title,
        draft: board.draft.as_ref().map(summary),
        approved: board.approved.as_ref().map(summary),
    }
}

/// The JSON body a precondition refusal carries: the caller's next GET.
pub(crate) fn view_json(view: &BoardView) -> Value {
    serde_json::to_value(view).unwrap_or(Value::Null)
}

/// A stale lock supplied in a request **body** — `409`, carrying the current board.
///
/// A body-carried `(id, lock_version)` pair is a domain compare-and-swap, not an `If-Match`
/// header: the contract's `412` is for a missing precondition, while a stale one is the
/// `409` the reorder action has always returned. The issue's per-panel lock is the same shape.
pub(crate) fn version_conflict(view: &BoardView, detail: impl Into<String>) -> ActionError {
    let mut error = ActionError::new(409, "storyboard.version_mismatch", detail);
    error.current = Some(view_json(view));
    error
}

/// The `ETag` of a board read at `lock_version`.
pub(crate) fn etag_of(lock_version: i64) -> String {
    crate::board::etag_of(lock_version)
}

/// A `_version` precondition as a [`Version`].
pub(crate) fn version_of(raw: i64) -> Version {
    crate::board::row_version(raw)
}
