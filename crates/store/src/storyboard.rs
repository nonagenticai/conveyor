#![forbid(unsafe_code)]
//! The storyboard panel board and its per-line voice-over (#1804).
//!
//! A board is a **version family**: rows share `(tenant_id, key)`, each with its own
//! `version` and `status`. Two partial unique indexes (migration `0152`) carry the whole
//! invariant — at most one `draft` and at most one `approved` per key — so "two drafts of one
//! key" and "approve a second draft" are refused by the database, not by a check two
//! transactions can both pass.
//!
//! The header row IS the version; its scenes, panels and voice-over lines hang off it. Editing
//! is copy-forward: an approved version is frozen, and a [`restore_tx`] copies an older
//! row-set into a new draft at `max(version) + 1`. Approving a draft supersedes the previous
//! approved row for the key (status only, never its content).
//!
//! **Per-panel compare-and-swap.** `storyboard_panel.lock_version` is deliberate: a reorder
//! carries a `(panel_id, lock_version)` pair per panel and refuses the whole reorder if any
//! one panel is stale, not just the board's own counter.
//!
//! **Verbatim voice-over.** `storyboard_vo_line.text` is stored byte-for-byte, never trimmed
//! or rewritten; every configured `storyboard.verbatim_items` string must appear in the
//! board's voice-over lines before a line set is accepted.
//!
//! **Positions.** `storyboard_scene.position` is per board and `storyboard_panel.position` is
//! board-wide (`UNIQUE (storyboard_id, position)`), so a nested scene/panel payload is
//! flattened in order: scenes get their payload index, panels get a single running index
//! across the whole payload.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// The fastest a voice-over line may be synthesised (`speed BETWEEN 0.5 AND 2.0`).
///
/// `Decimal::new` is not a const fn in this toolchain, so the literal is spelled with
/// `from_parts` (`lo`, `mid`, `hi`, negative, scale): mantissa 5 at scale 1 is `0.5`.
const MIN_SPEED: Decimal = Decimal::from_parts(5, 0, 0, false, 1);
/// The slowest a voice-over line may be synthesised (`2.0`, mantissa 20 at scale 1).
const MAX_SPEED: Decimal = Decimal::from_parts(20, 0, 0, false, 1);
/// The temporary shift used while positions are rewritten, so a reassignment never collides
/// with a position another row still holds. Larger than any real board.
const POSITION_OFFSET: i32 = 1_000_000;

/// Why a storyboard operation failed.
#[derive(Debug, thiserror::Error)]
pub enum StoryboardStoreError {
    /// No such row in this tenant.
    #[error("the storyboard does not exist in this tenant")]
    NotFound,
    /// A draft already exists for this key (`uq_storyboard_draft`).
    #[error("a draft of this storyboard key already exists")]
    DraftExists,
    /// The row is not a draft, so it cannot be edited, reordered or approved.
    #[error("the storyboard is {0}, not a draft")]
    NotDraft(String),
    /// A supplied `lock_version` names a version the row is not at.
    #[error("the storyboard is at lock version {current}, not the version the caller supplied")]
    VersionMismatch {
        /// The row's current lock version.
        current: Version,
    },
    /// A version cannot be approved while panels remain unapproved.
    #[error("the storyboard has {remaining} unapproved panel(s)")]
    PanelsNotApproved {
        /// How many panels still lack an approval.
        remaining: i64,
    },
    /// A reorder did not name exactly the board's panels.
    #[error("the reorder expects {expected} panel(s) but named {got}")]
    ReorderIncomplete {
        /// The number of panels on the board.
        expected: usize,
        /// The number of entries the caller supplied.
        got: usize,
    },
    /// The payload names the same row id more than once.
    #[error("the payload names row {id} more than once")]
    DuplicateId {
        /// The repeated row id.
        id: Uuid,
    },
    /// A voice-over speed is outside `0.5–2.0`.
    #[error("voice-over speed {speed} is outside 0.5–2.0")]
    InvalidSpeed {
        /// The rejected speed.
        speed: Decimal,
    },
    /// A voice-over line has a non-positive duration.
    #[error("voice-over seconds must be positive, got {seconds}")]
    InvalidSeconds {
        /// The rejected duration.
        seconds: Decimal,
    },
    /// The panel's voice-over lines run longer than the panel itself.
    #[error("voice-over lines total {total} s, longer than the panel's {duration} s")]
    LinesOverDuration {
        /// The lines' summed duration.
        total: Decimal,
        /// The panel's `duration_seconds`.
        duration: Decimal,
    },
    /// A configured verbatim item does not appear in the board's voice-over lines.
    #[error(
        "the configured verbatim item {item:?} does not appear in the board's voice-over lines"
    )]
    MissingVerbatim {
        /// The missing item, exactly as configured.
        item: String,
    },
    /// A panel names an asset that does not exist in this tenant.
    #[error("no {kind} asset named {name:?} exists in this tenant")]
    UnknownAsset {
        /// The asset kind the name was resolved against.
        kind: String,
        /// The unresolved name.
        name: String,
    },
    /// `project_id` is not a project of this tenant.
    #[error("the referenced project does not exist in this tenant")]
    ProjectNotFound,
    /// The panel does not exist in this tenant or does not belong to the named board.
    #[error("the panel does not exist on this board")]
    PanelNotFound,
    /// An asset with this `(kind, key)` already exists on the board.
    #[error("an asset with this kind and key already exists on the board")]
    AssetExists,
    /// No such asset on this board (cross-board access is indistinguishable from absence).
    #[error("the asset does not exist on this board")]
    AssetNotFound,
    /// The asset is still referenced by a panel, so deleting it would strand the reference.
    #[error("the asset is still referenced by a storyboard panel")]
    AssetInUse,
    /// No such snapshot for this board key.
    #[error("the snapshot does not exist for this board")]
    SnapshotNotFound,
    /// A snapshot with this name already exists for the board key.
    #[error("a snapshot with this name already exists for the board")]
    SnapshotExists,
    /// A stored snapshot payload could not be read back.
    #[error("the snapshot payload is not a readable storyboard capture")]
    SnapshotInvalid,
    /// A branch with this name already exists for the root board.
    #[error("a branch named {0:?} already exists for this storyboard")]
    BranchExists(String),
    /// No such branch in this tenant.
    #[error("the storyboard branch does not exist in this tenant")]
    BranchNotFound,
    /// A merge named a target that is not this branch's root or another branch of that root.
    #[error("the merge target is not this branch's root or another branch of the same root")]
    InvalidMergeTarget,
    /// A merge found panels edited differently on both sides.
    #[error("{} panel(s) conflict: {}", panels.len(), panels.join(", "))]
    Conflicted {
        /// The conflicting panels, each named `scene.panel (shot)`.
        panels: Vec<String>,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

// ── records ───────────────────────────────────────────────────────────────────────────────

/// A storyboard version header as stored.
#[derive(Clone, Debug)]
pub struct StoryboardRecord {
    /// The row id.
    pub id: Uuid,
    /// The version-family key.
    pub key: String,
    /// The display title.
    pub title: String,
    /// The project this board belongs to, when it names one.
    pub project_id: Option<Uuid>,
    /// `draft | approved | superseded`.
    pub status: String,
    /// The version within the key (`UNIQUE (tenant_id, key, version)`).
    pub version: i64,
    /// The optimistic-concurrency counter the board `If-Match` compares.
    pub lock_version: i64,
    /// Configured verbatim items every voice-over line set must carry.
    pub verbatim_items: Value,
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

/// A tenant-scoped character/location/prop asset as stored.
#[derive(Clone, Debug)]
pub struct StoryboardAssetRecord {
    /// The row id.
    pub id: Uuid,
    /// `character | location | prop`.
    pub kind: String,
    /// The stable key within the kind.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The description (`''` when absent).
    pub description: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One scene of one storyboard version.
#[derive(Clone, Debug)]
pub struct StoryboardSceneRecord {
    /// The row id.
    pub id: Uuid,
    /// The owning storyboard version.
    pub storyboard_id: Uuid,
    /// The scene's order within the board.
    pub position: i32,
    /// The scene title.
    pub title: String,
    /// The scene synopsis.
    pub synopsis: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One panel of one storyboard version, with all twelve w2v fields.
#[derive(Clone, Debug)]
pub struct StoryboardPanelRecord {
    /// The row id.
    pub id: Uuid,
    /// The owning storyboard version.
    pub storyboard_id: Uuid,
    /// The scene the panel sits in.
    pub scene_id: Uuid,
    /// The panel's board-wide order (`UNIQUE (storyboard_id, position)`).
    pub position: i32,
    /// What happens in the shot.
    pub action_description: String,
    /// Spoken dialogue.
    pub dialogue: String,
    /// Voice-over text (distinct from dialogue).
    pub vo_text: String,
    /// The shot number (text; w2v emits it as a string).
    pub shot_number: String,
    /// The shot size vocabulary.
    pub shot_size: String,
    /// The camera angle vocabulary.
    pub angle: String,
    /// The camera movement vocabulary.
    pub movement: String,
    /// The outgoing transition vocabulary.
    pub transition_out: String,
    /// The panel's duration in seconds.
    pub duration_seconds: Decimal,
    /// Resolved `character` asset ids.
    pub characters: Vec<Uuid>,
    /// Resolved `prop` asset ids.
    pub props: Vec<Uuid>,
    /// The resolved `location` asset id.
    pub location_id: Option<Uuid>,
    /// The per-panel compare-and-swap counter.
    pub lock_version: i64,
    /// Who approved the panel, once approved.
    pub approved_by: Option<String>,
    /// When the panel was approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One voice-over line of one panel.
#[derive(Clone, Debug)]
pub struct StoryboardVoLineRecord {
    /// The row id.
    pub id: Uuid,
    /// The owning panel.
    pub panel_id: Uuid,
    /// The line's order within the panel.
    pub position: i32,
    /// The reviewer's text, byte-for-byte.
    pub text: String,
    /// The line's duration in seconds.
    pub seconds: Decimal,
    /// The voice pack the line is synthesised with (`''` when none).
    pub voice_pack: String,
    /// The synthesis speed (`0.5–2.0`).
    pub speed: Decimal,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One generated image of one panel (0174, conveyor#2433).
#[derive(Clone, Debug)]
pub struct StoryboardPanelImageRecord {
    /// The row id.
    pub id: Uuid,
    /// The owning storyboard version.
    pub storyboard_id: Uuid,
    /// The panel the image belongs to.
    pub panel_id: Uuid,
    /// The generation that produced the image.
    pub job_id: Uuid,
    /// The stored document, when its bytes are still addressable.
    pub document_id: Option<Uuid>,
    /// The prompt the generation ran with.
    pub prompt: String,
    /// The stored MIME type.
    pub content_type: String,
    /// Who requested the generation.
    pub created_by: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

/// A panel with its ordered voice-over lines and its newest generated image.
#[derive(Clone, Debug)]
pub struct StoryboardPanelView {
    /// The panel row.
    pub panel: StoryboardPanelRecord,
    /// The panel's voice-over lines, in order.
    pub vo_lines: Vec<StoryboardVoLineRecord>,
    /// The newest generated image, when the panel has one.
    pub image: Option<StoryboardPanelImageRecord>,
}

/// A scene with its ordered panels.
#[derive(Clone, Debug)]
pub struct StoryboardSceneView {
    /// The scene row.
    pub scene: StoryboardSceneRecord,
    /// The scene's panels, in board order.
    pub panels: Vec<StoryboardPanelView>,
}

/// One version of a board, fully nested.
#[derive(Clone, Debug)]
pub struct StoryboardView {
    /// The version header.
    pub storyboard: StoryboardRecord,
    /// The version's scenes, in order.
    pub scenes: Vec<StoryboardSceneView>,
    /// Every asset the version's panels resolve, deduplicated.
    pub assets: Vec<StoryboardAssetRecord>,
    /// The other versions of the same key, newest first, for the history/restore screen.
    pub versions: Vec<StoryboardVersionSummary>,
}

/// One entry in a board key's version history.
#[derive(Clone, Debug)]
pub struct StoryboardVersionSummary {
    /// The version row id.
    pub id: Uuid,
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

/// A compact summary of one live version.
#[derive(Clone, Debug)]
pub struct StoryboardSummary {
    /// The version row id.
    pub id: Uuid,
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
#[derive(Clone, Debug)]
pub struct LiveBoard {
    /// The version-family key.
    pub key: String,
    /// The key's one live draft, when it has one.
    pub draft: Option<StoryboardSummary>,
    /// The key's one live approved version, when it has one.
    pub approved: Option<StoryboardSummary>,
}

// ── inputs ────────────────────────────────────────────────────────────────────────────────

/// A character/location/prop asset to upsert by `(kind, key)`.
#[derive(Clone, Debug)]
pub struct NewStoryboardAsset {
    /// `character | location | prop`.
    pub kind: String,
    /// The stable key within the kind; blank falls back to the name.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The description.
    pub description: String,
}

/// One panel in a create payload, or in a full-replacement update payload.
///
/// `id` is `Some` only on an update: it names an existing panel to change in place. `None`
/// inserts a new panel. Character and prop references are asset **names**; `location` is a
/// `location` asset name.
#[derive(Clone, Debug)]
pub struct StoryboardPanelInput {
    /// The existing panel to update, or `None` to insert one.
    pub id: Option<Uuid>,
    /// What happens in the shot.
    pub action_description: String,
    /// Spoken dialogue.
    pub dialogue: String,
    /// Voice-over text.
    pub vo_text: String,
    /// The shot number.
    pub shot_number: String,
    /// The shot size vocabulary (`MS` by default).
    pub shot_size: String,
    /// The camera angle vocabulary (`eye_level` by default).
    pub angle: String,
    /// The camera movement vocabulary (`static` by default).
    pub movement: String,
    /// The outgoing transition vocabulary (`cut` by default).
    pub transition_out: String,
    /// The panel duration in seconds.
    pub duration_seconds: Decimal,
    /// Character asset names.
    pub characters: Vec<String>,
    /// Prop asset names.
    pub props: Vec<String>,
    /// A location asset name, when the panel names one.
    pub location: Option<String>,
}

impl Default for StoryboardPanelInput {
    fn default() -> Self {
        Self {
            id: None,
            action_description: String::new(),
            dialogue: String::new(),
            vo_text: String::new(),
            shot_number: String::new(),
            // The column CHECKs accept only the vocabulary; the defaults mirror the schema.
            shot_size: "MS".to_owned(),
            angle: "eye_level".to_owned(),
            movement: "static".to_owned(),
            transition_out: "cut".to_owned(),
            duration_seconds: Decimal::ZERO,
            characters: Vec::new(),
            props: Vec::new(),
            location: None,
        }
    }
}

/// One scene in a create payload, or in a full-replacement update payload.
///
/// `id` is `Some` only on an update. Panel positions are flattened across the whole payload
/// in order, because `storyboard_panel.position` is unique board-wide.
#[derive(Clone, Debug, Default)]
pub struct StoryboardSceneInput {
    /// The existing scene to update, or `None` to insert one.
    pub id: Option<Uuid>,
    /// The scene title.
    pub title: String,
    /// The scene synopsis.
    pub synopsis: String,
    /// The scene's panels, in order.
    pub panels: Vec<StoryboardPanelInput>,
}

/// A board version to create.
#[derive(Clone, Debug)]
pub struct NewStoryboard {
    /// The version-family key.
    pub key: String,
    /// The display title.
    pub title: String,
    /// The project the board belongs to, when it names one.
    pub project_id: Option<Uuid>,
    /// Configured verbatim items every voice-over line set must carry.
    pub verbatim_items: Value,
    /// Who is creating the version.
    pub created_by: String,
    /// The row-set. Any `id` in the payload is ignored on create.
    pub scenes: Vec<StoryboardSceneInput>,
    /// Assets to upsert before panels resolve their names.
    pub assets: Vec<NewStoryboardAsset>,
}

/// What an edit of a draft may change.
///
/// `scenes: Some(..)` is a **full replacement**: existing rows arrive with their `id` and are
/// updated in place (fields + `lock_version + 1`), new rows have no `id`, and rows absent from
/// the payload are deleted. A deleted panel takes its voice-over lines with it; a kept panel
/// keeps them. Positions come from the payload order. `None` leaves the row-set untouched.
#[derive(Clone, Debug, Default)]
pub struct StoryboardDraftPatch<'a> {
    /// The board `If-Match` precondition, compared against `lock_version`.
    pub expected: Option<Version>,
    /// The new title.
    pub title: Option<&'a str>,
    /// Replaces the configured verbatim items when supplied.
    pub verbatim_items: Option<&'a Value>,
    /// Replaces the whole scene/panel row-set when supplied.
    pub scenes: Option<&'a [StoryboardSceneInput]>,
    /// Upserts these assets before panel names are resolved.
    pub assets: Option<&'a [NewStoryboardAsset]>,
}

/// One voice-over line to write.
#[derive(Clone, Debug)]
pub struct NewVoLine {
    /// The reviewer's text, stored exactly as supplied.
    pub text: String,
    /// The line's duration in seconds (must be positive).
    pub seconds: Decimal,
    /// The voice pack to synthesise with (`''` when none).
    pub voice_pack: String,
    /// The synthesis speed (must be within `0.5–2.0`).
    pub speed: Decimal,
}

// ── rows ──────────────────────────────────────────────────────────────────────────────────

const HEADER_COLUMNS: &str = "id, key, title, project_id, status, version, lock_version, \
                              verbatim_items, approved_by, approved_at, created_by, created_at, \
                              updated_at";
const ASSET_COLUMNS: &str = "id, kind, key, name, description, created_at, updated_at";
const SCENE_COLUMNS: &str = "id, storyboard_id, position, title, synopsis, created_at, updated_at";
const PANEL_COLUMNS: &str = "id, storyboard_id, scene_id, position, action_description, \
                             dialogue, vo_text, shot_number, shot_size, angle, movement, \
                             transition_out, duration_seconds, characters, props, location_id, \
                             lock_version, approved_by, approved_at, created_at, updated_at";
const VO_LINE_COLUMNS: &str =
    "id, panel_id, position, text, seconds, voice_pack, speed, created_at, updated_at";
const PANEL_IMAGE_COLUMNS: &str = "id, storyboard_id, panel_id, job_id, document_id, prompt, \
                                   content_type, created_by, created_at";

#[derive(sqlx::FromRow)]
struct HeaderRow {
    id: Uuid,
    key: String,
    title: String,
    project_id: Option<Uuid>,
    status: String,
    version: i64,
    lock_version: i64,
    verbatim_items: Value,
    approved_by: Option<String>,
    approved_at: Option<DateTime<Utc>>,
    created_by: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<HeaderRow> for StoryboardRecord {
    fn from(row: HeaderRow) -> Self {
        Self {
            id: row.id,
            key: row.key,
            title: row.title,
            project_id: row.project_id,
            status: row.status,
            version: row.version,
            lock_version: row.lock_version,
            verbatim_items: row.verbatim_items,
            approved_by: row.approved_by,
            approved_at: row.approved_at,
            created_by: row.created_by,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct AssetRow {
    id: Uuid,
    kind: String,
    key: String,
    name: String,
    description: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<AssetRow> for StoryboardAssetRecord {
    fn from(row: AssetRow) -> Self {
        Self {
            id: row.id,
            kind: row.kind,
            key: row.key,
            name: row.name,
            description: row.description,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct SceneRow {
    id: Uuid,
    storyboard_id: Uuid,
    position: i32,
    title: String,
    synopsis: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<SceneRow> for StoryboardSceneRecord {
    fn from(row: SceneRow) -> Self {
        Self {
            id: row.id,
            storyboard_id: row.storyboard_id,
            position: row.position,
            title: row.title,
            synopsis: row.synopsis,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct PanelRow {
    id: Uuid,
    storyboard_id: Uuid,
    scene_id: Uuid,
    position: i32,
    action_description: String,
    dialogue: String,
    vo_text: String,
    shot_number: String,
    shot_size: String,
    angle: String,
    movement: String,
    transition_out: String,
    duration_seconds: Decimal,
    characters: Value,
    props: Value,
    location_id: Option<Uuid>,
    lock_version: i64,
    approved_by: Option<String>,
    approved_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PanelRow> for StoryboardPanelRecord {
    fn from(row: PanelRow) -> Self {
        Self {
            id: row.id,
            storyboard_id: row.storyboard_id,
            scene_id: row.scene_id,
            position: row.position,
            action_description: row.action_description,
            dialogue: row.dialogue,
            vo_text: row.vo_text,
            shot_number: row.shot_number,
            shot_size: row.shot_size,
            angle: row.angle,
            movement: row.movement,
            transition_out: row.transition_out,
            duration_seconds: row.duration_seconds,
            // The columns only ever hold ids written by this module; a hand-written row that is
            // not an array reads as "references nothing", which is the safe side.
            characters: json_uuids(&row.characters),
            props: json_uuids(&row.props),
            location_id: row.location_id,
            lock_version: row.lock_version,
            approved_by: row.approved_by,
            approved_at: row.approved_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct VoLineRow {
    id: Uuid,
    panel_id: Uuid,
    position: i32,
    text: String,
    seconds: Decimal,
    voice_pack: String,
    speed: Decimal,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct PanelImageRow {
    id: Uuid,
    storyboard_id: Uuid,
    panel_id: Uuid,
    job_id: Uuid,
    document_id: Option<Uuid>,
    prompt: String,
    content_type: String,
    created_by: String,
    created_at: DateTime<Utc>,
}

impl From<PanelImageRow> for StoryboardPanelImageRecord {
    fn from(row: PanelImageRow) -> Self {
        Self {
            id: row.id,
            storyboard_id: row.storyboard_id,
            panel_id: row.panel_id,
            job_id: row.job_id,
            document_id: row.document_id,
            prompt: row.prompt,
            content_type: row.content_type,
            created_by: row.created_by,
            created_at: row.created_at,
        }
    }
}

impl From<VoLineRow> for StoryboardVoLineRecord {
    fn from(row: VoLineRow) -> Self {
        Self {
            id: row.id,
            panel_id: row.panel_id,
            position: row.position,
            text: row.text,
            seconds: row.seconds,
            voice_pack: row.voice_pack,
            speed: row.speed,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct VersionSummaryRow {
    id: Uuid,
    version: i64,
    status: String,
    approved_by: Option<String>,
    approved_at: Option<DateTime<Utc>>,
    title: String,
}

impl From<VersionSummaryRow> for StoryboardVersionSummary {
    fn from(row: VersionSummaryRow) -> Self {
        Self {
            id: row.id,
            version: row.version,
            status: row.status,
            approved_by: row.approved_by,
            approved_at: row.approved_at,
            title: row.title,
        }
    }
}

#[derive(sqlx::FromRow)]
struct LiveSummaryRow {
    id: Uuid,
    key: String,
    title: String,
    version: i64,
    lock_version: i64,
    status: String,
    approved_by: Option<String>,
    approved_at: Option<DateTime<Utc>>,
}

impl From<LiveSummaryRow> for StoryboardSummary {
    fn from(row: LiveSummaryRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            version: row.version,
            lock_version: row.lock_version,
            status: row.status,
            approved_by: row.approved_by,
            approved_at: row.approved_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct PanelContextRow {
    storyboard_id: Uuid,
    duration_seconds: Decimal,
    status: String,
    verbatim_items: Value,
}

// ── assets ────────────────────────────────────────────────────────────────────────────────

/// Upsert one asset by `(tenant, board key, kind, key)`.
///
/// A blank key falls back to the name, so a caller that only knows the name still gets a
/// stable, reusable row. The board scope is the version family's `storyboard.key`; an asset
/// written before 0174 has the empty scope and remains resolvable by name (see
/// [`resolve_one_asset_tx`]).
pub async fn upsert_asset_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    asset: &NewStoryboardAsset,
) -> Result<StoryboardAssetRecord, StoryboardStoreError> {
    let sql = format!(
        "INSERT INTO storyboard_asset (tenant_id, storyboard_key, kind, key, name, description)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (tenant_id, storyboard_key, kind, key)
         DO UPDATE SET name = EXCLUDED.name, description = EXCLUDED.description,
                       updated_at = now()
         RETURNING {ASSET_COLUMNS}"
    );
    let row: AssetRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(storyboard_key)
        .bind(&asset.kind)
        .bind(asset_key(asset))
        .bind(&asset.name)
        .bind(&asset.description)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Upsert every asset in the payload for one board, in order.
pub async fn upsert_assets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    assets: &[NewStoryboardAsset],
) -> Result<Vec<StoryboardAssetRecord>, StoryboardStoreError> {
    let mut out = Vec::with_capacity(assets.len());
    for asset in assets {
        out.push(upsert_asset_tx(&mut *conn, tenant, storyboard_key, asset).await?);
    }
    Ok(out)
}

/// The key an asset upsert uses: the supplied key, or the name when the key is blank.
fn asset_key(asset: &NewStoryboardAsset) -> &str {
    let key = asset.key.trim();
    if key.is_empty() {
        asset.name.trim()
    } else {
        key
    }
}

/// Resolve one referenced name to its asset id.
///
/// A board's own asset wins over a pre-0174 tenant-wide row (`storyboard_key = ''`); another
/// board's asset is never visible, which is what makes asset CRUD board-scoped.
async fn resolve_one_asset_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    kind: &str,
    name: &str,
) -> Result<Uuid, StoryboardStoreError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM storyboard_asset
          WHERE tenant_id = $1 AND kind = $2 AND name = $3
            AND (storyboard_key = $4 OR storyboard_key = '')
          ORDER BY (storyboard_key = $4) DESC, created_at, id LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .bind(name)
    .bind(storyboard_key)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(id) = id {
        return Ok(id);
    }
    // A referenced name that no explicit `assets` entry registered becomes a reusable board
    // asset: P1.1 is "a name resolves to a reusable board asset", not "pre-register every
    // name first". The upsert's key falls back to the name, so the row is stable.
    let created = upsert_asset_tx(
        &mut *conn,
        tenant,
        storyboard_key,
        &NewStoryboardAsset {
            kind: kind.to_owned(),
            key: String::new(),
            name: name.to_owned(),
            description: String::new(),
        },
    )
    .await?;
    Ok(created.id)
}

/// Resolve a list of referenced names, dropping blanks and duplicates while preserving order.
async fn resolve_names_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    kind: &str,
    names: &[String],
) -> Result<Vec<Uuid>, StoryboardStoreError> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for name in names {
        if name.is_empty() {
            continue;
        }
        let id = resolve_one_asset_tx(&mut *conn, tenant, storyboard_key, kind, name).await?;
        if seen.insert(id) {
            out.push(id);
        }
    }
    Ok(out)
}

/// Resolve a panel's character/prop/location names to ids and their stored JSON forms.
async fn resolve_panel_assets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    panel: &StoryboardPanelInput,
) -> Result<(Value, Value, Option<Uuid>), StoryboardStoreError> {
    let characters = resolve_names_tx(
        &mut *conn,
        tenant,
        storyboard_key,
        "character",
        &panel.characters,
    )
    .await?;
    let props = resolve_names_tx(&mut *conn, tenant, storyboard_key, "prop", &panel.props).await?;
    let location_id = match panel.location.as_deref() {
        Some(name) if !name.is_empty() => {
            Some(resolve_one_asset_tx(&mut *conn, tenant, storyboard_key, "location", name).await?)
        }
        _ => None,
    };
    Ok((uuid_array(&characters), uuid_array(&props), location_id))
}

// ── create ────────────────────────────────────────────────────────────────────────────────

/// Create `version 1` of a key as a draft, with its scenes, panels and assets.
pub async fn create_draft_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewStoryboard,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    if let Some(project_id) = input.project_id {
        ensure_project_tx(&mut *conn, tenant, project_id).await?;
    }
    let verbatim = normalize_items(&input.verbatim_items);
    let sql = format!(
        "INSERT INTO storyboard (tenant_id, key, title, project_id, verbatim_items, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {HEADER_COLUMNS}"
    );
    let row = match sqlx::query_as::<_, HeaderRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.key)
        .bind(&input.title)
        .bind(input.project_id)
        .bind(&verbatim)
        .bind(&input.created_by)
        .fetch_one(&mut *conn)
        .await
    {
        Ok(row) => row,
        Err(error) if is_draft_conflict(&error) => {
            return Err(StoryboardStoreError::DraftExists);
        }
        Err(error) => return Err(StoryboardStoreError::Database(error)),
    };
    upsert_assets_tx(&mut *conn, tenant, &input.key, &input.assets).await?;
    insert_scene_set_tx(&mut *conn, tenant, &input.key, row.id, &input.scenes).await?;
    Ok(row.into())
}

/// Insert every scene and panel of a create payload.
async fn insert_scene_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    storyboard_id: Uuid,
    scenes: &[StoryboardSceneInput],
) -> Result<(), StoryboardStoreError> {
    let mut panel_position: i32 = 0;
    for (scene_index, scene) in scenes.iter().enumerate() {
        let position = i32::try_from(scene_index).unwrap_or(i32::MAX);
        let scene_id: Uuid = sqlx::query_scalar(
            "INSERT INTO storyboard_scene (tenant_id, storyboard_id, position, title, synopsis)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(storyboard_id)
        .bind(position)
        .bind(&scene.title)
        .bind(&scene.synopsis)
        .fetch_one(&mut *conn)
        .await?;
        for panel in &scene.panels {
            insert_panel_tx(
                &mut *conn,
                tenant,
                storyboard_key,
                storyboard_id,
                scene_id,
                panel_position,
                panel,
            )
            .await?;
            panel_position = panel_position.saturating_add(1);
        }
    }
    Ok(())
}

/// Insert one panel, resolving its asset names.
async fn insert_panel_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    storyboard_id: Uuid,
    scene_id: Uuid,
    position: i32,
    panel: &StoryboardPanelInput,
) -> Result<Uuid, StoryboardStoreError> {
    let (characters, props, location_id) =
        resolve_panel_assets_tx(&mut *conn, tenant, storyboard_key, panel).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO storyboard_panel
             (tenant_id, storyboard_id, scene_id, position, action_description, dialogue,
              vo_text, shot_number, shot_size, angle, movement, transition_out,
              duration_seconds, characters, props, location_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(scene_id)
    .bind(position)
    .bind(&panel.action_description)
    .bind(&panel.dialogue)
    .bind(&panel.vo_text)
    .bind(&panel.shot_number)
    .bind(&panel.shot_size)
    .bind(&panel.angle)
    .bind(&panel.movement)
    .bind(&panel.transition_out)
    .bind(panel.duration_seconds)
    .bind(&characters)
    .bind(&props)
    .bind(location_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(id)
}

// ── read ──────────────────────────────────────────────────────────────────────────────────

/// Read one version, fully nested, with its key's version history.
pub async fn get_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<StoryboardView>, StoryboardStoreError> {
    let header: Option<HeaderRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {HEADER_COLUMNS} FROM storyboard WHERE tenant_id = $1 AND id = $2"
    )))
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(header) = header else {
        return Ok(None);
    };
    let key = header.key.clone();

    let scene_rows: Vec<SceneRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {SCENE_COLUMNS} FROM storyboard_scene
          WHERE tenant_id = $1 AND storyboard_id = $2 ORDER BY position"
    )))
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let panel_records: Vec<StoryboardPanelRecord> =
        sqlx::query_as::<_, PanelRow>(sqlx::AssertSqlSafe(format!(
            "SELECT {PANEL_COLUMNS} FROM storyboard_panel
              WHERE tenant_id = $1 AND storyboard_id = $2 ORDER BY position"
        )))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();

    let panel_ids: Vec<Uuid> = panel_records.iter().map(|panel| panel.id).collect();
    let mut vo_by_panel: HashMap<Uuid, Vec<StoryboardVoLineRecord>> = HashMap::new();
    if !panel_ids.is_empty() {
        let vo_rows: Vec<VoLineRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {VO_LINE_COLUMNS} FROM storyboard_vo_line
              WHERE tenant_id = $1 AND panel_id = ANY($2::uuid[])
              ORDER BY panel_id, position"
        )))
        .bind(tenant.as_uuid())
        .bind(panel_ids.as_slice())
        .fetch_all(&mut *conn)
        .await?;
        for row in vo_rows {
            let record: StoryboardVoLineRecord = row.into();
            vo_by_panel.entry(record.panel_id).or_default().push(record);
        }
    }

    let mut image_by_panel: HashMap<Uuid, StoryboardPanelImageRecord> = HashMap::new();
    if !panel_ids.is_empty() {
        // The newest image per panel; the older generations stay as history.
        let image_rows: Vec<PanelImageRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT DISTINCT ON (panel_id) {PANEL_IMAGE_COLUMNS}
               FROM storyboard_panel_image
              WHERE tenant_id = $1 AND panel_id = ANY($2::uuid[])
              ORDER BY panel_id, created_at DESC, id DESC"
        )))
        .bind(tenant.as_uuid())
        .bind(panel_ids.as_slice())
        .fetch_all(&mut *conn)
        .await?;
        for row in image_rows {
            let record: StoryboardPanelImageRecord = row.into();
            image_by_panel.insert(record.panel_id, record);
        }
    }

    let mut panels_by_scene: HashMap<Uuid, Vec<StoryboardPanelView>> = HashMap::new();
    let mut asset_ids: HashSet<Uuid> = HashSet::new();
    for panel in panel_records {
        asset_ids.extend(panel.characters.iter().copied());
        asset_ids.extend(panel.props.iter().copied());
        if let Some(location_id) = panel.location_id {
            asset_ids.insert(location_id);
        }
        let vo_lines = vo_by_panel.remove(&panel.id).unwrap_or_default();
        let image = image_by_panel.remove(&panel.id);
        panels_by_scene
            .entry(panel.scene_id)
            .or_default()
            .push(StoryboardPanelView {
                panel,
                vo_lines,
                image,
            });
    }

    let scenes: Vec<StoryboardSceneView> = scene_rows
        .into_iter()
        .map(|row| {
            let scene: StoryboardSceneRecord = row.into();
            let panels = panels_by_scene.remove(&scene.id).unwrap_or_default();
            StoryboardSceneView { scene, panels }
        })
        .collect();

    let assets = if asset_ids.is_empty() {
        Vec::new()
    } else {
        let ids: Vec<Uuid> = asset_ids.into_iter().collect();
        sqlx::query_as::<_, AssetRow>(sqlx::AssertSqlSafe(format!(
            "SELECT {ASSET_COLUMNS} FROM storyboard_asset
              WHERE tenant_id = $1 AND id = ANY($2::uuid[]) ORDER BY kind, name"
        )))
        .bind(tenant.as_uuid())
        .bind(ids.as_slice())
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(Into::into)
        .collect()
    };

    let versions = list_versions_tx(&mut *conn, tenant, &key).await?;
    Ok(Some(StoryboardView {
        storyboard: header.into(),
        scenes,
        assets,
        versions,
    }))
}

/// Every version of one key, newest first.
pub async fn list_versions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Vec<StoryboardVersionSummary>, StoryboardStoreError> {
    let rows: Vec<VersionSummaryRow> = sqlx::query_as(
        "SELECT id, version, status, approved_by, approved_at, title
           FROM storyboard
          WHERE tenant_id = $1 AND key = $2
          ORDER BY version DESC",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Every live board in the tenant: one row per key carrying its draft and/or approved version.
///
/// A branch's board is hidden: its head (and frozen base) live under their own keys in the
/// branch's child project, so any key named by a branch row is excluded from the listing.
pub async fn list_live_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<LiveBoard>, StoryboardStoreError> {
    let rows: Vec<LiveSummaryRow> = sqlx::query_as(
        "SELECT s.id, s.key, s.title, s.version, s.lock_version, s.status,
                s.approved_by, s.approved_at
           FROM storyboard s
          WHERE s.tenant_id = $1 AND s.status IN ('draft', 'approved')
            AND NOT EXISTS (
                SELECT 1
                  FROM storyboard_branch b
                  JOIN storyboard branch_version
                    ON branch_version.id IN (b.head_storyboard_id, b.base_storyboard_id)
                 WHERE b.tenant_id = $1
                   AND branch_version.key = s.key
            )
          ORDER BY s.key, s.status",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;

    let mut boards: Vec<LiveBoard> = Vec::new();
    for row in rows {
        let key = row.key.clone();
        let summary: StoryboardSummary = row.into();
        if !boards.last().is_some_and(|board| board.key == key) {
            boards.push(LiveBoard {
                key,
                draft: None,
                approved: None,
            });
        }
        let slot = boards.last_mut().expect("the key's board was just ensured");
        if summary.status == "draft" {
            slot.draft = Some(summary);
        } else {
            slot.approved = Some(summary);
        }
    }
    Ok(boards)
}

// ── update ────────────────────────────────────────────────────────────────────────────────

/// Change a draft's header and, when supplied, replace its whole scene/panel row-set.
///
/// Existing scenes and panels are updated in place (a panel's `lock_version` is bumped), new
/// ones are inserted, and rows absent from the payload are deleted. Positions come from the
/// payload order. Assets are upserted before panel names are resolved.
pub async fn update_draft_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    patch: &StoryboardDraftPatch<'_>,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let current = lock_header_tx(&mut *conn, tenant, id).await?;
    if patch
        .expected
        .is_some_and(|expected| u64::try_from(current.lock_version).ok() != Some(expected.get()))
    {
        return Err(StoryboardStoreError::VersionMismatch {
            current: crate::version_of(current.lock_version),
        });
    }
    if current.status != "draft" {
        return Err(StoryboardStoreError::NotDraft(current.status));
    }

    if let Some(scenes) = patch.scenes {
        replace_scene_set_tx(&mut *conn, tenant, &current.key, id, scenes, patch.assets).await?;
    } else if let Some(assets) = patch.assets {
        upsert_assets_tx(&mut *conn, tenant, &current.key, assets).await?;
    }

    let sql = format!(
        "UPDATE storyboard
            SET title = COALESCE($3::text, title),
                verbatim_items = COALESCE($4::jsonb, verbatim_items),
                lock_version = lock_version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {HEADER_COLUMNS}"
    );
    let row: HeaderRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.title)
        .bind(patch.verbatim_items)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Apply a full-replacement scene/panel payload to a draft.
async fn replace_scene_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    storyboard_id: Uuid,
    scenes: &[StoryboardSceneInput],
    assets: Option<&[NewStoryboardAsset]>,
) -> Result<(), StoryboardStoreError> {
    if let Some(assets) = assets {
        upsert_assets_tx(&mut *conn, tenant, storyboard_key, assets).await?;
    }

    // Validate every supplied id belongs to this board, and appears at most once.
    let existing_scenes: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM storyboard_scene WHERE tenant_id = $1 AND storyboard_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .fetch_all(&mut *conn)
    .await?;
    let existing_panels: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM storyboard_panel WHERE tenant_id = $1 AND storyboard_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .fetch_all(&mut *conn)
    .await?;
    let scene_set: HashSet<Uuid> = existing_scenes.into_iter().collect();
    let panel_set: HashSet<Uuid> = existing_panels.into_iter().collect();

    let mut named_scenes: HashSet<Uuid> = HashSet::new();
    let mut named_panels: HashSet<Uuid> = HashSet::new();
    for scene in scenes {
        if let Some(id) = scene.id {
            if !scene_set.contains(&id) {
                return Err(StoryboardStoreError::NotFound);
            }
            if !named_scenes.insert(id) {
                return Err(StoryboardStoreError::DuplicateId { id });
            }
        }
        for panel in &scene.panels {
            if let Some(id) = panel.id {
                if !panel_set.contains(&id) {
                    return Err(StoryboardStoreError::NotFound);
                }
                if !named_panels.insert(id) {
                    return Err(StoryboardStoreError::DuplicateId { id });
                }
            }
        }
    }

    // Move every existing row out of the position range the payload will claim, so an
    // in-place reassignment can never collide with a position another row still holds.
    sqlx::query(
        "UPDATE storyboard_scene SET position = position + $3, updated_at = now()
          WHERE tenant_id = $1 AND storyboard_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(POSITION_OFFSET)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE storyboard_panel SET position = position + $3, updated_at = now()
          WHERE tenant_id = $1 AND storyboard_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(POSITION_OFFSET)
    .execute(&mut *conn)
    .await?;

    let mut kept_scenes: Vec<Uuid> = Vec::with_capacity(scenes.len());
    let mut kept_panels: Vec<Uuid> = Vec::new();
    let mut panel_position: i32 = 0;
    for (scene_index, scene) in scenes.iter().enumerate() {
        let position = i32::try_from(scene_index).unwrap_or(i32::MAX);
        let scene_id: Uuid = match scene.id {
            Some(scene_id) => {
                sqlx::query(
                    "UPDATE storyboard_scene
                        SET position = $3, title = $4, synopsis = $5, updated_at = now()
                      WHERE tenant_id = $1 AND id = $2 AND storyboard_id = $6",
                )
                .bind(tenant.as_uuid())
                .bind(scene_id)
                .bind(position)
                .bind(&scene.title)
                .bind(&scene.synopsis)
                .bind(storyboard_id)
                .execute(&mut *conn)
                .await?;
                scene_id
            }
            None => sqlx::query_scalar(
                "INSERT INTO storyboard_scene (tenant_id, storyboard_id, position, title, synopsis)
                 VALUES ($1, $2, $3, $4, $5) RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(storyboard_id)
            .bind(position)
            .bind(&scene.title)
            .bind(&scene.synopsis)
            .fetch_one(&mut *conn)
            .await?,
        };
        kept_scenes.push(scene_id);

        for panel in &scene.panels {
            let panel_id: Uuid = match panel.id {
                Some(panel_id) => {
                    update_panel_tx(
                        &mut *conn,
                        tenant,
                        storyboard_key,
                        storyboard_id,
                        panel_id,
                        scene_id,
                        panel_position,
                        panel,
                    )
                    .await?;
                    panel_id
                }
                None => {
                    insert_panel_tx(
                        &mut *conn,
                        tenant,
                        storyboard_key,
                        storyboard_id,
                        scene_id,
                        panel_position,
                        panel,
                    )
                    .await?
                }
            };
            kept_panels.push(panel_id);
            panel_position = panel_position.saturating_add(1);
        }
    }

    // Delete what the payload no longer names. Deleting a scene cascades its panels (and
    // their voice-over lines); deleting a panel alone cascades its voice-over lines.
    sqlx::query(
        "DELETE FROM storyboard_scene
          WHERE tenant_id = $1 AND storyboard_id = $2 AND NOT (id = ANY($3::uuid[]))",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(kept_scenes.as_slice())
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "DELETE FROM storyboard_panel
          WHERE tenant_id = $1 AND storyboard_id = $2 AND NOT (id = ANY($3::uuid[]))",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(kept_panels.as_slice())
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Update one existing panel in place, bumping its per-panel lock.
#[allow(clippy::too_many_arguments)]
async fn update_panel_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    storyboard_id: Uuid,
    panel_id: Uuid,
    scene_id: Uuid,
    position: i32,
    panel: &StoryboardPanelInput,
) -> Result<(), StoryboardStoreError> {
    let (characters, props, location_id) =
        resolve_panel_assets_tx(&mut *conn, tenant, storyboard_key, panel).await?;
    sqlx::query(
        // Editing a panel's content invalidates its approval: `approve_version` must never
        // finalise a board whose panel changed after it was approved. Reordering uses
        // `reorder_panels_tx`, so an update here is a content edit (or a scene move).
        "UPDATE storyboard_panel
            SET scene_id = $3, position = $4, action_description = $5, dialogue = $6,
                vo_text = $7, shot_number = $8, shot_size = $9, angle = $10, movement = $11,
                transition_out = $12, duration_seconds = $13, characters = $14, props = $15,
                location_id = $16, approved_by = NULL, approved_at = NULL,
                lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND storyboard_id = $17",
    )
    .bind(tenant.as_uuid())
    .bind(panel_id)
    .bind(scene_id)
    .bind(position)
    .bind(&panel.action_description)
    .bind(&panel.dialogue)
    .bind(&panel.vo_text)
    .bind(&panel.shot_number)
    .bind(&panel.shot_size)
    .bind(&panel.angle)
    .bind(&panel.movement)
    .bind(&panel.transition_out)
    .bind(panel.duration_seconds)
    .bind(&characters)
    .bind(&props)
    .bind(location_id)
    .bind(storyboard_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

// ── reorder ──────────────────────────────────────────────────────────────────────────────

/// Reorder a draft's panels with a per-panel compare-and-swap.
///
/// `moves` is the desired order, one `(panel_id, lock_version)` per panel. Every lock is
/// checked before any row moves: a single stale lock refuses the whole reorder with
/// [`StoryboardStoreError::VersionMismatch`] and leaves every position where it was. On
/// success positions become `0..n` in `moves` order and each panel's lock is bumped.
pub async fn reorder_panels_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_id: Uuid,
    moves: &[(Uuid, i64)],
) -> Result<Vec<StoryboardPanelRecord>, StoryboardStoreError> {
    let header = lock_header_tx(&mut *conn, tenant, storyboard_id).await?;
    if header.status != "draft" {
        return Err(StoryboardStoreError::NotDraft(header.status));
    }

    let rows: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT id, lock_version FROM storyboard_panel
          WHERE tenant_id = $1 AND storyboard_id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .fetch_all(&mut *conn)
    .await?;
    let locks: HashMap<Uuid, i64> = rows.into_iter().collect();
    if moves.len() != locks.len() {
        return Err(StoryboardStoreError::ReorderIncomplete {
            expected: locks.len(),
            got: moves.len(),
        });
    }

    let mut seen: HashSet<Uuid> = HashSet::new();
    for (panel_id, lock) in moves {
        let Some(current) = locks.get(panel_id) else {
            return Err(StoryboardStoreError::NotFound);
        };
        if current != lock {
            return Err(StoryboardStoreError::VersionMismatch {
                current: crate::version_of(*current),
            });
        }
        if !seen.insert(*panel_id) {
            return Err(StoryboardStoreError::ReorderIncomplete {
                expected: locks.len(),
                got: seen.len(),
            });
        }
    }

    // Every lock matched. Shift out of the target range, then assign `0..n`.
    sqlx::query(
        "UPDATE storyboard_panel SET position = position + $3, updated_at = now()
          WHERE tenant_id = $1 AND storyboard_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(POSITION_OFFSET)
    .execute(&mut *conn)
    .await?;
    for (index, (panel_id, _)) in moves.iter().enumerate() {
        let position = i32::try_from(index).unwrap_or(i32::MAX);
        sqlx::query(
            "UPDATE storyboard_panel
                SET position = $3, lock_version = lock_version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(panel_id)
        .bind(position)
        .execute(&mut *conn)
        .await?;
    }
    // The board changed too, so its own `If-Match` counter must move with it.
    sqlx::query(
        "UPDATE storyboard SET lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .execute(&mut *conn)
    .await?;

    let panels: Vec<PanelRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {PANEL_COLUMNS} FROM storyboard_panel
          WHERE tenant_id = $1 AND storyboard_id = $2 ORDER BY position"
    )))
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(panels.into_iter().map(Into::into).collect())
}

// ── approval ─────────────────────────────────────────────────────────────────────────────

/// Approve one panel of a draft, stamping `approved_by`/`approved_at`.
pub async fn approve_panel_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    panel_id: Uuid,
    approved_by: &str,
) -> Result<StoryboardPanelRecord, StoryboardStoreError> {
    let status: Option<(String,)> = sqlx::query_as(
        "SELECT s.status
           FROM storyboard_panel p
           JOIN storyboard s ON s.id = p.storyboard_id AND s.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND p.id = $2
          FOR UPDATE OF p, s",
    )
    .bind(tenant.as_uuid())
    .bind(panel_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((status,)) = status else {
        return Err(StoryboardStoreError::NotFound);
    };
    if status != "draft" {
        return Err(StoryboardStoreError::NotDraft(status));
    }
    let row: PanelRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE storyboard_panel
            SET approved_by = $3, approved_at = now(), lock_version = lock_version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {PANEL_COLUMNS}"
    )))
    .bind(tenant.as_uuid())
    .bind(panel_id)
    .bind(approved_by)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row.into())
}

/// Approve and finalize a draft version.
///
/// Every panel must be approved first. The key's previous approved version is superseded
/// before this one becomes approved (the partial unique index is immediate), and superseding
/// changes only the old row's status — never its content.
pub async fn approve_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    approved_by: &str,
    expected: Option<Version>,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let current = lock_header_tx(&mut *conn, tenant, id).await?;
    if expected
        .is_some_and(|expected| u64::try_from(current.lock_version).ok() != Some(expected.get()))
    {
        return Err(StoryboardStoreError::VersionMismatch {
            current: crate::version_of(current.lock_version),
        });
    }
    if current.status != "draft" {
        return Err(StoryboardStoreError::NotDraft(current.status));
    }
    let remaining: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM storyboard_panel
          WHERE tenant_id = $1 AND storyboard_id = $2 AND approved_at IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if remaining > 0 {
        return Err(StoryboardStoreError::PanelsNotApproved { remaining });
    }

    // The previous approved version leaves the partial unique index first.
    sqlx::query(
        "UPDATE storyboard
            SET status = 'superseded', lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND key = $2 AND status = 'approved' AND id <> $3",
    )
    .bind(tenant.as_uuid())
    .bind(&current.key)
    .bind(id)
    .execute(&mut *conn)
    .await?;

    let sql = format!(
        "UPDATE storyboard
            SET status = 'approved', approved_by = $3, approved_at = now(),
                lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {HEADER_COLUMNS}"
    );
    let row: HeaderRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(approved_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

// ── restore ──────────────────────────────────────────────────────────────────────────────

/// Copy a source version's row-set into a new draft at `max(version) + 1`.
///
/// The source may be any status (approved, superseded or a draft); its rows are never
/// mutated. Assets are scoped to the board key (0174) and shared across its versions, so the
/// copy keeps the panel's asset ids.
pub async fn restore_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    source_id: Uuid,
    created_by: &str,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let source = get_version_tx(&mut *conn, tenant, source_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    let next: i64 = sqlx::query_scalar(
        "SELECT coalesce(max(version), 0) + 1 FROM storyboard
          WHERE tenant_id = $1 AND key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(&source.storyboard.key)
    .fetch_one(&mut *conn)
    .await?;

    let sql = format!(
        "INSERT INTO storyboard
             (tenant_id, key, title, project_id, verbatim_items, version, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {HEADER_COLUMNS}"
    );
    let row = match sqlx::query_as::<_, HeaderRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&source.storyboard.key)
        .bind(&source.storyboard.title)
        .bind(source.storyboard.project_id)
        .bind(&source.storyboard.verbatim_items)
        .bind(next)
        .bind(created_by)
        .fetch_one(&mut *conn)
        .await
    {
        Ok(row) => row,
        Err(error) if is_draft_conflict(&error) => {
            return Err(StoryboardStoreError::DraftExists);
        }
        Err(error) => return Err(StoryboardStoreError::Database(error)),
    };

    for scene_view in &source.scenes {
        let scene = &scene_view.scene;
        let scene_id: Uuid = sqlx::query_scalar(
            "INSERT INTO storyboard_scene (tenant_id, storyboard_id, position, title, synopsis)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(row.id)
        .bind(scene.position)
        .bind(&scene.title)
        .bind(&scene.synopsis)
        .fetch_one(&mut *conn)
        .await?;
        for panel_view in &scene_view.panels {
            let panel = &panel_view.panel;
            let panel_id: Uuid = sqlx::query_scalar(
                "INSERT INTO storyboard_panel
                     (tenant_id, storyboard_id, scene_id, position, action_description, dialogue,
                      vo_text, shot_number, shot_size, angle, movement, transition_out,
                      duration_seconds, characters, props, location_id)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
                 RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(row.id)
            .bind(scene_id)
            .bind(panel.position)
            .bind(&panel.action_description)
            .bind(&panel.dialogue)
            .bind(&panel.vo_text)
            .bind(&panel.shot_number)
            .bind(&panel.shot_size)
            .bind(&panel.angle)
            .bind(&panel.movement)
            .bind(&panel.transition_out)
            .bind(panel.duration_seconds)
            .bind(uuid_array(&panel.characters))
            .bind(uuid_array(&panel.props))
            .bind(panel.location_id)
            .fetch_one(&mut *conn)
            .await?;
            for line in &panel_view.vo_lines {
                sqlx::query(
                    "INSERT INTO storyboard_vo_line
                         (tenant_id, panel_id, position, text, seconds, voice_pack, speed)
                     VALUES ($1, $2, $3, $4, $5, $6, $7)",
                )
                .bind(tenant.as_uuid())
                .bind(panel_id)
                .bind(line.position)
                .bind(&line.text)
                .bind(line.seconds)
                .bind(&line.voice_pack)
                .bind(line.speed)
                .execute(&mut *conn)
                .await?;
            }
        }
    }
    Ok(row.into())
}

// ── voice-over ───────────────────────────────────────────────────────────────────────────

/// Replace one panel's voice-over lines, atomically.
///
/// The text is stored exactly as supplied — never trimmed. Each line's `seconds` must be
/// positive and its `speed` within `0.5–2.0`; the panel's lines must not run longer than its
/// `duration_seconds` (when non-zero); and every configured `verbatim_items` string must
/// appear in the board's voice-over lines. All validation happens before any row changes.
pub async fn set_vo_lines_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    panel_id: Uuid,
    lines: &[NewVoLine],
) -> Result<Vec<StoryboardVoLineRecord>, StoryboardStoreError> {
    let panel: Option<PanelContextRow> = sqlx::query_as(
        "SELECT p.storyboard_id, p.duration_seconds, s.status, s.verbatim_items
           FROM storyboard_panel p
           JOIN storyboard s ON s.id = p.storyboard_id AND s.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND p.id = $2
          FOR UPDATE OF p, s",
    )
    .bind(tenant.as_uuid())
    .bind(panel_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(panel) = panel else {
        return Err(StoryboardStoreError::NotFound);
    };
    if panel.status != "draft" {
        return Err(StoryboardStoreError::NotDraft(panel.status));
    }

    let mut total = Decimal::ZERO;
    for line in lines {
        if line.seconds <= Decimal::ZERO {
            return Err(StoryboardStoreError::InvalidSeconds {
                seconds: line.seconds,
            });
        }
        if line.speed < MIN_SPEED || line.speed > MAX_SPEED {
            return Err(StoryboardStoreError::InvalidSpeed { speed: line.speed });
        }
        total += line.seconds;
    }
    if panel.duration_seconds > Decimal::ZERO && total > panel.duration_seconds {
        return Err(StoryboardStoreError::LinesOverDuration {
            total,
            duration: panel.duration_seconds,
        });
    }

    let items = verbatim_items(&panel.verbatim_items);
    if !items.is_empty() {
        let others: Vec<(String,)> = sqlx::query_as(
            "SELECT v.text
               FROM storyboard_vo_line v
               JOIN storyboard_panel p ON p.id = v.panel_id AND p.tenant_id = v.tenant_id
              WHERE v.tenant_id = $1 AND p.storyboard_id = $2 AND v.panel_id <> $3",
        )
        .bind(tenant.as_uuid())
        .bind(panel.storyboard_id)
        .bind(panel_id)
        .fetch_all(&mut *conn)
        .await?;
        let mut texts: Vec<&str> = others.iter().map(|(text,)| text.as_str()).collect();
        texts.extend(lines.iter().map(|line| line.text.as_str()));
        for item in &items {
            if !item.is_empty() && !texts.iter().any(|text| text.contains(item.as_str())) {
                return Err(StoryboardStoreError::MissingVerbatim { item: item.clone() });
            }
        }
    }

    sqlx::query("DELETE FROM storyboard_vo_line WHERE tenant_id = $1 AND panel_id = $2")
        .bind(tenant.as_uuid())
        .bind(panel_id)
        .execute(&mut *conn)
        .await?;

    let mut out = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        let position = i32::try_from(index).unwrap_or(i32::MAX);
        let row: VoLineRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "INSERT INTO storyboard_vo_line
                 (tenant_id, panel_id, position, text, seconds, voice_pack, speed)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             RETURNING {VO_LINE_COLUMNS}"
        )))
        .bind(tenant.as_uuid())
        .bind(panel_id)
        .bind(position)
        .bind(&line.text)
        .bind(line.seconds)
        .bind(&line.voice_pack)
        .bind(line.speed)
        .fetch_one(&mut *conn)
        .await?;
        out.push(row.into());
    }

    // A changed voice-over changes what the panel delivers, so its approval no longer covers
    // it. The lock bump keeps a stale panel edit from landing after the lines changed.
    sqlx::query(
        "UPDATE storyboard_panel
            SET approved_by = NULL, approved_at = NULL,
                lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(panel_id)
    .execute(&mut *conn)
    .await?;
    Ok(out)
}

/// One panel's voice-over lines, in order.
pub async fn list_vo_lines_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    panel_id: Uuid,
) -> Result<Vec<StoryboardVoLineRecord>, StoryboardStoreError> {
    let rows: Vec<VoLineRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {VO_LINE_COLUMNS} FROM storyboard_vo_line
          WHERE tenant_id = $1 AND panel_id = $2 ORDER BY position"
    )))
    .bind(tenant.as_uuid())
    .bind(panel_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

// ── helpers ──────────────────────────────────────────────────────────────────────────────

/// Read one version header and hold its row lock until the transaction ends.
async fn lock_header_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let row: Option<HeaderRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {HEADER_COLUMNS} FROM storyboard
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    )))
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    row.map(Into::into).ok_or(StoryboardStoreError::NotFound)
}

/// Resolve `project_id` in the caller's tenant (the FK alone would accept another tenant's id).
async fn ensure_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), StoryboardStoreError> {
    let present: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await?;
    if present {
        Ok(())
    } else {
        Err(StoryboardStoreError::ProjectNotFound)
    }
}

/// A jsonb array of asset ids, as the panel columns store them.
fn uuid_array(ids: &[Uuid]) -> Value {
    Value::Array(ids.iter().map(|id| json!(id.to_string())).collect())
}

/// Parse a jsonb id array, tolerating a hand-written row that is not one.
fn json_uuids(value: &Value) -> Vec<Uuid> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .filter_map(|raw| Uuid::parse_str(raw).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// The configured verbatim items as strings (an absent or non-array value configures none).
fn verbatim_items(value: &Value) -> Vec<String> {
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

/// Normalise a create's `verbatim_items`: SQL `NULL` becomes the column's empty array.
fn normalize_items(value: &Value) -> Value {
    if value.is_null() {
        Value::Array(Vec::new())
    } else {
        value.clone()
    }
}

fn is_unique_violation(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

/// A create that collides with an existing row of the same key.
///
/// Postgres reports ONE violated constraint; a second `version 1` of a key can violate both
/// `storyboard_tenant_key_version_key` and `uq_storyboard_draft`, so both mean "this key
/// already has a draft".
fn is_draft_conflict(error: &sqlx::Error) -> bool {
    is_unique_violation(error, "uq_storyboard_draft")
        || is_unique_violation(error, "storyboard_tenant_key_version_key")
}

// ── branches and merges (#1953, gap U5) ───────────────────────────────────────────────────

/// One branch of a storyboard key: the version it forked from, its live head, and the hidden
/// child project its board lives in.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct StoryboardBranchRecord {
    /// The branch row id.
    pub id: Uuid,
    /// The version of the root key the branch was forked from.
    pub root_storyboard_id: Uuid,
    /// The exact version the fork copied (the merge base).
    pub base_storyboard_id: Uuid,
    /// The branch's live draft.
    pub head_storyboard_id: Uuid,
    /// The hidden child project the branch board belongs to.
    pub child_project_id: Uuid,
    /// The producer's branch name.
    pub name: String,
    /// Always true today; the column exists so a branch can be revealed later without a migration.
    pub hidden: bool,
    /// The target a merge adopted the branch into, once it merged.
    pub merged_into_storyboard_id: Option<Uuid>,
    /// When that merge ran.
    pub merged_at: Option<DateTime<Utc>>,
    /// Who forked it.
    pub created_by: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// What a branch diff compares the branch's head against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffAgainst {
    /// The version the branch was forked from.
    Base,
    /// The root key's live head (its draft when it has one, else its approved version).
    Root,
    /// Another branch's head, named by its branch id.
    Sibling(Uuid),
}

impl DiffAgainst {
    /// The wire spelling this comparison answers with.
    pub fn name(&self) -> &'static str {
        match self {
            DiffAgainst::Base => "base",
            DiffAgainst::Root => "root",
            DiffAgainst::Sibling(_) => "sibling",
        }
    }
}

/// One entry in a diff, named by its stable positional identity.
///
/// A panel entry carries the panel content. A scene-prose entry carries `{title, synopsis}` and
/// uses the sentinel `panel_position` `-1`; its `scene_position` names the scene.
#[derive(Clone, Debug)]
pub struct PanelEntry {
    /// The scene's position.
    pub scene_position: i32,
    /// The panel's board-wide position.
    pub panel_position: i32,
    /// The panel's shot number, for the human reader.
    pub shot_number: String,
    /// The panel as the reference has it (`None` for an addition).
    pub reference: Option<Value>,
    /// The panel as the branch head has it (`None` for a removal).
    pub head: Option<Value>,
}

/// A branch compared with one reference, per panel.
#[derive(Clone, Debug)]
pub struct BranchDiff {
    /// The branch compared.
    pub branch_id: Uuid,
    /// `base | root | sibling`.
    pub against: String,
    /// The version compared against.
    pub reference_storyboard_id: Uuid,
    /// The sibling branch compared, when one was named.
    pub sibling_branch_id: Option<Uuid>,
    /// True when no panel or scene prose was added, changed or removed.
    pub clean: bool,
    /// Panels the branch added.
    pub added: Vec<PanelEntry>,
    /// Panels edited on both sides.
    pub changed: Vec<PanelEntry>,
    /// Panels the branch removed.
    pub removed: Vec<PanelEntry>,
}

/// One recorded merge.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct StoryboardMergeRecord {
    /// The merge row id.
    pub id: Uuid,
    /// The branch merged.
    pub branch_id: Uuid,
    /// The version the fork started from.
    pub base_storyboard_id: Uuid,
    /// The branch head merged.
    pub source_storyboard_id: Uuid,
    /// The version the caller named as the target.
    pub target_storyboard_id: Uuid,
    /// The draft the merge wrote.
    pub result_storyboard_id: Uuid,
    /// `merged | conflicted`.
    pub status: String,
    /// The conflicting panels, each named `scene.panel (shot)`.
    pub conflicting_panels: Value,
    /// Who ran the merge.
    pub created_by: String,
    /// When it ran.
    pub created_at: DateTime<Utc>,
}

/// The outcome of a merge.
///
/// A clean merge carries the draft the changes landed in; a conflicted merge carries the named
/// target unchanged and `merge.status == "conflicted"`. Both rows are committed — a conflict is
/// an auditable outcome, not a rolled-back error.
#[derive(Clone, Debug)]
pub struct MergeOutcome {
    /// The recorded merge.
    pub merge: StoryboardMergeRecord,
    /// The draft the branch's changes landed in, or the unchanged named target when conflicted.
    pub target: StoryboardRecord,
}

/// A scene's content, keyed by its position across a copy.
///
/// Two scenes are equal when their prose (`title`, `synopsis`) is equal; the position is the
/// key, not the content.
#[derive(Clone, Debug)]
struct SceneCopy {
    position: i32,
    title: String,
    synopsis: String,
}

impl PartialEq for SceneCopy {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title && self.synopsis == other.synopsis
    }
}

/// A panel's content, keyed positionally across a copy.
#[derive(Clone, Debug)]
struct PanelCopy {
    scene_position: i32,
    panel_position: i32,
    action_description: String,
    dialogue: String,
    vo_text: String,
    shot_number: String,
    shot_size: String,
    angle: String,
    movement: String,
    transition_out: String,
    duration_seconds: Decimal,
    characters: Vec<Uuid>,
    props: Vec<Uuid>,
    location_id: Option<Uuid>,
    vo_lines: Vec<VoCopy>,
}

/// Two panels are equal when their **content** is equal. Positions are excluded deliberately:
/// an insertion reassigns every position contiguously, so comparing them would report every
/// untouched panel below the insertion as changed — a false diff entry and a false conflict.
impl PartialEq for PanelCopy {
    fn eq(&self, other: &Self) -> bool {
        self.action_description == other.action_description
            && self.dialogue == other.dialogue
            && self.vo_text == other.vo_text
            && self.shot_number == other.shot_number
            && self.shot_size == other.shot_size
            && self.angle == other.angle
            && self.movement == other.movement
            && self.transition_out == other.transition_out
            && self.duration_seconds == other.duration_seconds
            && self.characters == other.characters
            && self.props == other.props
            && self.location_id == other.location_id
            && self.vo_lines == other.vo_lines
    }
}

/// One voice-over line's content, keyed by its position within the panel.
#[derive(Clone, Debug, PartialEq)]
struct VoCopy {
    position: i32,
    text: String,
    seconds: Decimal,
    voice_pack: String,
    speed: Decimal,
}

/// The visible projection of a panel, for a diff payload.
fn panel_projection(panel: &PanelCopy) -> Value {
    json!({
        "action_description": panel.action_description,
        "dialogue": panel.dialogue,
        "vo_text": panel.vo_text,
        "shot_number": panel.shot_number,
        "shot_size": panel.shot_size,
        "angle": panel.angle,
        "movement": panel.movement,
        "transition_out": panel.transition_out,
        "duration_seconds": panel.duration_seconds,
        "characters": panel.characters,
        "props": panel.props,
        "location_id": panel.location_id,
        "vo_lines": panel.vo_lines.iter().map(|line| json!({
            "position": line.position,
            "text": line.text,
            "seconds": line.seconds,
            "voice_pack": line.voice_pack,
            "speed": line.speed,
        })).collect::<Vec<_>>(),
    })
}

/// The visible projection of a scene's prose, for a diff payload.
fn scene_projection(scene: &SceneCopy) -> Value {
    json!({
        "title": scene.title,
        "synopsis": scene.synopsis,
    })
}

/// A version's panels keyed by their identity, plus each scene's prose.
///
/// A panel's cross-copy identity is its shot number when that shot occurs exactly **once on the
/// whole board** — the stable id a producer keeps across an edit. A blank shot, or a shot that
/// appears more than once, is keyed by its position instead (`scene:{sp}:panel:{pp}`, the
/// migration's stated identity). Disambiguation is by position, never by occurrence order: an
/// occurrence-numbered key (`shot:X#2`) renumbers when an earlier duplicate is added or removed,
/// which would read unchanged panels as changed.
fn panel_copies(
    view: &StoryboardView,
) -> (
    std::collections::BTreeMap<String, PanelCopy>,
    std::collections::BTreeMap<i32, SceneCopy>,
) {
    let mut scenes = std::collections::BTreeMap::new();
    for scene in &view.scenes {
        scenes.insert(
            scene.scene.position,
            SceneCopy {
                position: scene.scene.position,
                title: scene.scene.title.clone(),
                synopsis: scene.scene.synopsis.clone(),
            },
        );
    }
    // Pass one: how often each non-blank shot occurs board-wide.
    let mut shot_counts: HashMap<&str, usize> = HashMap::new();
    for scene in &view.scenes {
        for panel in &scene.panels {
            let shot = panel.panel.shot_number.trim();
            if !shot.is_empty() {
                *shot_counts.entry(shot).or_insert(0) += 1;
            }
        }
    }
    let mut panels = std::collections::BTreeMap::new();
    for scene in &view.scenes {
        for panel in &scene.panels {
            let record = &panel.panel;
            // Pass two: a unique shot is the key; a blank or duplicated one falls back to its
            // position, which is unique board-wide.
            let shot = record.shot_number.trim();
            let key = if !shot.is_empty() && shot_counts.get(shot) == Some(&1) {
                format!("shot:{shot}")
            } else {
                format!("scene:{}:panel:{}", scene.scene.position, record.position)
            };
            panels.insert(
                key,
                PanelCopy {
                    scene_position: scene.scene.position,
                    panel_position: record.position,
                    action_description: record.action_description.clone(),
                    dialogue: record.dialogue.clone(),
                    vo_text: record.vo_text.clone(),
                    shot_number: record.shot_number.clone(),
                    shot_size: record.shot_size.clone(),
                    angle: record.angle.clone(),
                    movement: record.movement.clone(),
                    transition_out: record.transition_out.clone(),
                    duration_seconds: record.duration_seconds,
                    characters: record.characters.clone(),
                    props: record.props.clone(),
                    location_id: record.location_id,
                    vo_lines: panel
                        .vo_lines
                        .iter()
                        .map(|line| VoCopy {
                            position: line.position,
                            text: line.text.clone(),
                            seconds: line.seconds,
                            voice_pack: line.voice_pack.clone(),
                            speed: line.speed,
                        })
                        .collect(),
                },
            );
        }
    }
    (panels, scenes)
}

/// An uppercase, dash-separated key segment for a branch name.
fn branch_slug(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    let mut last_dash = true;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_uppercase());
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        slug.push_str("BRANCH");
    }
    slug
}

/// Read one branch.
pub async fn get_branch_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<StoryboardBranchRecord>, StoryboardStoreError> {
    let row = sqlx::query_as::<_, StoryboardBranchRecord>(
        "SELECT id, root_storyboard_id, base_storyboard_id, head_storyboard_id,
                child_project_id, name, hidden, merged_into_storyboard_id, merged_at,
                created_by, created_at, updated_at
           FROM storyboard_branch WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// Every branch of one storyboard, oldest first, with each branch's **current** head.
pub async fn list_branches_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_id: Uuid,
) -> Result<Vec<StoryboardBranchRecord>, StoryboardStoreError> {
    let mut rows = sqlx::query_as::<_, StoryboardBranchRecord>(
        "SELECT id, root_storyboard_id, base_storyboard_id, head_storyboard_id,
                child_project_id, name, hidden, merged_into_storyboard_id, merged_at,
                created_by, created_at, updated_at
           FROM storyboard_branch
          WHERE tenant_id = $1 AND root_storyboard_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .fetch_all(&mut *conn)
    .await?;
    // The stored head is frozen at fork time; a caller edits the live draft, so report that.
    for row in &mut rows {
        row.head_storyboard_id = current_head_tx(&mut *conn, tenant, row).await?;
    }
    Ok(rows)
}

/// The inputs of one board copy: the source version and the new header's identity.
struct BranchCopy<'a> {
    /// The version copied.
    source: &'a StoryboardView,
    /// The new version's key.
    key: &'a str,
    /// The new version's title.
    title: &'a str,
    /// The project the new version belongs to.
    project_id: Uuid,
    /// `draft | superseded`.
    status: &'static str,
    /// Who made the copy.
    created_by: &'a str,
}

/// Copy one version's scenes, panels and voice-over lines into a new header row of `status`.
///
/// The copy re-ids every row (a board is a row-set, not a graph of shared ids), so a fork's base
/// and head are independent of the version they were taken from.
async fn copy_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    copy: &BranchCopy<'_>,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let header_sql = format!(
        "INSERT INTO storyboard
             (tenant_id, key, title, project_id, verbatim_items, version, status, created_by)
         VALUES ($1, $2, $3, $4, $5, 1, $6, $7)
         RETURNING {HEADER_COLUMNS}"
    );
    let row: HeaderRow = sqlx::query_as::<_, HeaderRow>(sqlx::AssertSqlSafe(header_sql))
        .bind(tenant.as_uuid())
        .bind(copy.key)
        .bind(copy.title)
        .bind(copy.project_id)
        .bind(&copy.source.storyboard.verbatim_items)
        .bind(copy.status)
        .bind(copy.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if is_draft_conflict(&error) {
                StoryboardStoreError::DraftExists
            } else {
                StoryboardStoreError::Database(error)
            }
        })?;
    for scene_view in &copy.source.scenes {
        let scene = &scene_view.scene;
        let scene_id: Uuid = sqlx::query_scalar(
            "INSERT INTO storyboard_scene (tenant_id, storyboard_id, position, title, synopsis)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(row.id)
        .bind(scene.position)
        .bind(&scene.title)
        .bind(&scene.synopsis)
        .fetch_one(&mut *conn)
        .await?;
        for panel_view in &scene_view.panels {
            let panel = &panel_view.panel;
            let panel_id: Uuid = sqlx::query_scalar(
                "INSERT INTO storyboard_panel
                     (tenant_id, storyboard_id, scene_id, position, action_description, dialogue,
                      vo_text, shot_number, shot_size, angle, movement, transition_out,
                      duration_seconds, characters, props, location_id)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
                 RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(row.id)
            .bind(scene_id)
            .bind(panel.position)
            .bind(&panel.action_description)
            .bind(&panel.dialogue)
            .bind(&panel.vo_text)
            .bind(&panel.shot_number)
            .bind(&panel.shot_size)
            .bind(&panel.angle)
            .bind(&panel.movement)
            .bind(&panel.transition_out)
            .bind(panel.duration_seconds)
            .bind(uuid_array(&panel.characters))
            .bind(uuid_array(&panel.props))
            .bind(panel.location_id)
            .fetch_one(&mut *conn)
            .await?;
            for line in &panel_view.vo_lines {
                sqlx::query(
                    "INSERT INTO storyboard_vo_line
                         (tenant_id, panel_id, position, text, seconds, voice_pack, speed)
                     VALUES ($1, $2, $3, $4, $5, $6, $7)",
                )
                .bind(tenant.as_uuid())
                .bind(panel_id)
                .bind(line.position)
                .bind(&line.text)
                .bind(line.seconds)
                .bind(&line.voice_pack)
                .bind(line.speed)
                .execute(&mut *conn)
                .await?;
            }
        }
    }
    Ok(row.into())
}

/// Fork a version into a hidden child branch: a child project, a copied board and a branch row.
pub async fn fork_branch_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_id: Uuid,
    name: &str,
    created_by: &str,
) -> Result<StoryboardBranchRecord, StoryboardStoreError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(StoryboardStoreError::BranchExists(String::new()));
    }
    let root = get_version_tx(&mut *conn, tenant, storyboard_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    let slug = branch_slug(name);
    let project_key = format!("{}-{}", root.storyboard.key, slug);
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, parent_project_id, hidden, meta)
         VALUES ($1, $2, $3, 'active', $4, true, '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(&project_key)
    .bind(format!("{} — branch {}", root.storyboard.title, name))
    .bind(root.storyboard.project_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| {
        // Two branch names can slug to one project key (`alt cut` and `alt-cut`); that is a
        // duplicate branch, not a server fault.
        if is_unique_violation(&error, "project_tenant_key_key") {
            StoryboardStoreError::BranchExists(name.to_owned())
        } else {
            StoryboardStoreError::Database(error)
        }
    })?;

    // Freeze the merge base. The version the caller forked from may itself be a mutable draft,
    // so the base is copied into its own `superseded` row — no edit path accepts that status,
    // and the branch's three-way merge therefore compares against the exact forked content.
    let base_key = format!("{}--{}--BASE", root.storyboard.key, slug);
    let base_title = format!("{} — {} (fork base)", root.storyboard.title, name);
    let base = copy_version_tx(
        &mut *conn,
        tenant,
        &BranchCopy {
            source: &root,
            key: &base_key,
            title: &base_title,
            project_id,
            status: "superseded",
            created_by,
        },
    )
    .await
    .map_err(|error| match error {
        StoryboardStoreError::DraftExists => StoryboardStoreError::BranchExists(name.to_owned()),
        other => other,
    })?;

    let branch_key = format!("{}--{}", root.storyboard.key, slug);
    let title = format!("{} — {}", root.storyboard.title, name);
    let head = copy_version_tx(
        &mut *conn,
        tenant,
        &BranchCopy {
            source: &root,
            key: &branch_key,
            title: &title,
            project_id,
            status: "draft",
            created_by,
        },
    )
    .await
    .map_err(|error| match error {
        StoryboardStoreError::DraftExists => StoryboardStoreError::BranchExists(name.to_owned()),
        other => other,
    })?;

    let branch = sqlx::query_as::<_, StoryboardBranchRecord>(
        "INSERT INTO storyboard_branch
             (tenant_id, root_storyboard_id, base_storyboard_id, head_storyboard_id,
              child_project_id, name, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id, root_storyboard_id, base_storyboard_id, head_storyboard_id,
                   child_project_id, name, hidden, merged_into_storyboard_id, merged_at,
                   created_by, created_at, updated_at",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(base.id)
    .bind(head.id)
    .bind(project_id)
    .bind(name)
    .bind(created_by)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error, "storyboard_branch_tenant_root_name_key") {
            StoryboardStoreError::BranchExists(name.to_owned())
        } else {
            StoryboardStoreError::Database(error)
        }
    })?;
    Ok(branch)
}

/// A branch's **current** head, resolved at read time.
///
/// `head_storyboard_id` is frozen when the fork is made. Once the branch's draft is approved (and
/// restored into a new draft) the stored id is no longer the live head, so a diff or merge that
/// read it directly would compare against stale content. Resolve the head row's key instead: its
/// live draft, else its live approved version, else the stored id (the same shape as the root arm
/// of [`reference_version_tx`]).
async fn current_head_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    branch: &StoryboardBranchRecord,
) -> Result<Uuid, StoryboardStoreError> {
    let Some(head) = get_version_tx(&mut *conn, tenant, branch.head_storyboard_id).await? else {
        return Ok(branch.head_storyboard_id);
    };
    Ok(live_version_tx(&mut *conn, tenant, &head.storyboard.key)
        .await?
        .unwrap_or(branch.head_storyboard_id))
}

/// One key's live version row: its draft when it has one, else its approved version.
///
/// The branch lookup reads this directly rather than through [`list_live_tx`], which hides a
/// branch's own keys from the ordinary board listing.
async fn live_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<Uuid>, StoryboardStoreError> {
    let id = sqlx::query_scalar(
        "SELECT id FROM storyboard
          WHERE tenant_id = $1 AND key = $2 AND status IN ('draft', 'approved')
          ORDER BY CASE status WHEN 'draft' THEN 0 ELSE 1 END
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(id)
}

/// The version a comparison reads: the branch's base, the root's live head, or a sibling's head.
async fn reference_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    branch: &StoryboardBranchRecord,
    against: DiffAgainst,
) -> Result<Uuid, StoryboardStoreError> {
    match against {
        DiffAgainst::Base => Ok(branch.base_storyboard_id),
        DiffAgainst::Root => {
            let root = get_version_tx(&mut *conn, tenant, branch.root_storyboard_id)
                .await?
                .ok_or(StoryboardStoreError::NotFound)?;
            Ok(live_version_tx(&mut *conn, tenant, &root.storyboard.key)
                .await?
                .unwrap_or(branch.root_storyboard_id))
        }
        DiffAgainst::Sibling(id) => {
            let sibling = get_branch_tx(&mut *conn, tenant, id)
                .await?
                .ok_or(StoryboardStoreError::BranchNotFound)?;
            current_head_tx(&mut *conn, tenant, &sibling).await
        }
    }
}

/// Diff a branch's head against its base, the root's live head, or a sibling branch.
pub async fn diff_branch_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    branch_id: Uuid,
    against: DiffAgainst,
) -> Result<BranchDiff, StoryboardStoreError> {
    let branch = get_branch_tx(&mut *conn, tenant, branch_id)
        .await?
        .ok_or(StoryboardStoreError::BranchNotFound)?;
    let reference_id = reference_version_tx(&mut *conn, tenant, &branch, against).await?;
    let head_id = current_head_tx(&mut *conn, tenant, &branch).await?;
    let head = get_version_tx(&mut *conn, tenant, head_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    let reference = get_version_tx(&mut *conn, tenant, reference_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    let (head_panels, head_scenes) = panel_copies(&head);
    let (reference_panels, reference_scenes) = panel_copies(&reference);

    let mut added = Vec::new();
    let mut changed = Vec::new();
    let mut removed = Vec::new();
    for (key, panel) in &head_panels {
        match reference_panels.get(key) {
            None => added.push(panel_entry(panel, None, Some(panel_projection(panel)))),
            Some(reference_panel) if reference_panel != panel => changed.push(panel_entry(
                panel,
                Some(panel_projection(reference_panel)),
                Some(panel_projection(panel)),
            )),
            Some(_) => {}
        }
    }
    for (key, panel) in &reference_panels {
        if !head_panels.contains_key(key) {
            removed.push(panel_entry(panel, Some(panel_projection(panel)), None));
        }
    }
    // A scene's prose is content the branch carries: a title/synopsis edit dirties the diff and
    // is reported in `changed`, identified by the scene's position. The entry uses the sentinel
    // panel position `-1` (stored panel positions are non-negative) and carries the prose in
    // `reference`/`head`, the same shape a panel entry carries its content.
    let mut scene_positions: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
    scene_positions.extend(head_scenes.keys().copied());
    scene_positions.extend(reference_scenes.keys().copied());
    for position in scene_positions {
        let head_scene = head_scenes.get(&position);
        let reference_scene = reference_scenes.get(&position);
        if head_scene != reference_scene {
            changed.push(PanelEntry {
                scene_position: position,
                panel_position: -1,
                shot_number: String::new(),
                reference: reference_scene.map(scene_projection),
                head: head_scene.map(scene_projection),
            });
        }
    }
    let order = |a: &PanelEntry, b: &PanelEntry| {
        (a.scene_position, a.panel_position).cmp(&(b.scene_position, b.panel_position))
    };
    added.sort_by(order);
    changed.sort_by(order);
    removed.sort_by(order);
    let clean = added.is_empty() && changed.is_empty() && removed.is_empty();
    Ok(BranchDiff {
        branch_id,
        against: against.name().to_owned(),
        reference_storyboard_id: reference_id,
        sibling_branch_id: match against {
            DiffAgainst::Sibling(id) => Some(id),
            _ => None,
        },
        clean,
        added,
        changed,
        removed,
    })
}

fn panel_entry(panel: &PanelCopy, reference: Option<Value>, head: Option<Value>) -> PanelEntry {
    PanelEntry {
        scene_position: panel.scene_position,
        panel_position: panel.panel_position,
        shot_number: panel.shot_number.clone(),
        reference,
        head,
    }
}

/// The target a merge reads and, when the merge is clean, writes into.
struct MergeTarget {
    /// The version the caller named. Unchanged by a conflicted merge.
    named: StoryboardRecord,
    /// The content the three-way merge compares against: the named draft, an approved target's
    /// existing live draft, or the approved version itself when the key has no draft.
    view: StoryboardView,
    /// True when a draft must be copy-forwarded from the approved target before writing.
    restore: bool,
}

/// The live draft of one key, when it has one (the partial unique index allows at most one).
async fn live_draft_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<Uuid>, StoryboardStoreError> {
    let id = sqlx::query_scalar(
        "SELECT id FROM storyboard
          WHERE tenant_id = $1 AND key = $2 AND status = 'draft'",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(id)
}

/// Refuse a target that is neither this branch's root key nor another branch head of that root.
///
/// A version id alone is not enough: a branch's head may have been approved and restored, so the
/// sibling is matched by its **current** head's key, not by the frozen id.
async fn ensure_merge_target_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    branch: &StoryboardBranchRecord,
    target_id: Uuid,
) -> Result<(), StoryboardStoreError> {
    let target = get_version_tx(&mut *conn, tenant, target_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    let root = get_version_tx(&mut *conn, tenant, branch.root_storyboard_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    if target.storyboard.key == root.storyboard.key {
        return Ok(());
    }
    for sibling in list_branches_tx(&mut *conn, tenant, branch.root_storyboard_id).await? {
        if sibling.id == branch.id {
            continue;
        }
        let Some(head) = get_version_tx(&mut *conn, tenant, sibling.head_storyboard_id).await?
        else {
            continue;
        };
        if head.storyboard.key == target.storyboard.key {
            return Ok(());
        }
    }
    Err(StoryboardStoreError::InvalidMergeTarget)
}

/// Resolve the target a merge reads: the target draft, an approved target's live draft, or an
/// approved target that must be copy-forwarded.
async fn merge_target_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    target_id: Uuid,
) -> Result<MergeTarget, StoryboardStoreError> {
    let named = get_version_tx(&mut *conn, tenant, target_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    if named.storyboard.status == "draft" {
        return Ok(MergeTarget {
            named: named.storyboard.clone(),
            view: named,
            restore: false,
        });
    }
    if named.storyboard.status != "approved" {
        return Err(StoryboardStoreError::NotDraft(named.storyboard.status));
    }
    // An approved target is never mutated. Its key's live draft, when there is one, is the
    // editable head: merge into that draft rather than asking `restore_tx` for a second one
    // (the one-draft invariant would refuse it).
    if let Some(draft_id) = live_draft_id_tx(&mut *conn, tenant, &named.storyboard.key).await? {
        let draft = get_version_tx(&mut *conn, tenant, draft_id)
            .await?
            .ok_or(StoryboardStoreError::NotFound)?;
        return Ok(MergeTarget {
            named: named.storyboard.clone(),
            view: draft,
            restore: false,
        });
    }
    Ok(MergeTarget {
        named: named.storyboard.clone(),
        view: named,
        restore: true,
    })
}

/// Merge a branch's head into a target version (the root or a sibling). An approved target gets a
/// copy-forward draft, or is merged through its existing live draft. Panels and scene prose are
/// each three-wayed; an edit made differently on both sides records a `conflicted` merge (with no
/// target change) and names the panel or scene. Every surviving scene is written, including one
/// whose panels the branch removed.
pub async fn merge_branch_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    branch_id: Uuid,
    target_storyboard_id: Uuid,
    created_by: &str,
) -> Result<MergeOutcome, StoryboardStoreError> {
    let branch = get_branch_tx(&mut *conn, tenant, branch_id)
        .await?
        .ok_or(StoryboardStoreError::BranchNotFound)?;
    ensure_merge_target_tx(&mut *conn, tenant, &branch, target_storyboard_id).await?;
    let source_id = current_head_tx(&mut *conn, tenant, &branch).await?;
    let source = get_version_tx(&mut *conn, tenant, source_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    let base = get_version_tx(&mut *conn, tenant, branch.base_storyboard_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    let target = merge_target_tx(&mut *conn, tenant, target_storyboard_id).await?;
    let target_view = &target.view;

    let (source_panels, source_scenes) = panel_copies(&source);
    let (base_panels, base_scenes) = panel_copies(&base);
    let (target_panels, target_scenes) = panel_copies(target_view);

    let mut merged: std::collections::BTreeMap<String, PanelCopy> =
        std::collections::BTreeMap::new();
    let mut conflicts: Vec<String> = Vec::new();
    let mut keys: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    keys.extend(base_panels.keys().cloned());
    keys.extend(source_panels.keys().cloned());
    keys.extend(target_panels.keys().cloned());
    for key in keys {
        let base_panel = base_panels.get(&key);
        let source_panel = source_panels.get(&key);
        let target_panel = target_panels.get(&key);
        let source_changed = source_panel != base_panel;
        let target_changed = target_panel != base_panel;
        let chosen = if !source_changed {
            target_panel
        } else if !target_changed {
            source_panel
        } else if source_panel == target_panel {
            target_panel
        } else {
            let shot = source_panel
                .or(target_panel)
                .map(|panel| panel.shot_number.clone())
                .unwrap_or_default();
            let shot = if shot.is_empty() {
                "shot unknown".to_owned()
            } else {
                format!("shot {shot}")
            };
            let (scene_position, panel_position) = source_panel
                .or(target_panel)
                .or(base_panel)
                .map(|panel| (panel.scene_position, panel.panel_position))
                .unwrap_or((0, 0));
            conflicts.push(format!(
                "scene {scene_position} panel {panel_position} ({shot})"
            ));
            None
        };
        if let Some(panel) = chosen {
            merged.insert(key, panel.clone());
        }
    }

    // The prose is three-wayed exactly as a panel: the source's edit lands when the target kept
    // the base, the target's edit wins otherwise, and two different edits conflict, naming the
    // scene. A scene deleted on one side and untouched on the other is deleted.
    let mut merged_scenes: std::collections::BTreeMap<i32, SceneCopy> =
        std::collections::BTreeMap::new();
    let mut scene_positions: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
    scene_positions.extend(base_scenes.keys().copied());
    scene_positions.extend(source_scenes.keys().copied());
    scene_positions.extend(target_scenes.keys().copied());
    for position in scene_positions {
        let base_scene = base_scenes.get(&position);
        let source_scene = source_scenes.get(&position);
        let target_scene = target_scenes.get(&position);
        let source_changed = source_scene != base_scene;
        let target_changed = target_scene != base_scene;
        let chosen = if !source_changed {
            target_scene
        } else if !target_changed {
            source_scene
        } else if source_scene == target_scene {
            target_scene
        } else {
            conflicts.push(format!("scene {position} prose"));
            None
        };
        if let Some(scene) = chosen {
            merged_scenes.insert(position, scene.clone());
        }
    }
    // Every merged panel needs its scene row even when the prose merge did not name one (a panel
    // that landed in a scene the other side deleted). This also keeps a source-only scene whose
    // panel lands, and preserves a target scene the branch emptied of panels.
    for panel in merged.values() {
        merged_scenes
            .entry(panel.scene_position)
            .or_insert_with(|| {
                target_scenes
                    .get(&panel.scene_position)
                    .or_else(|| source_scenes.get(&panel.scene_position))
                    .cloned()
                    .unwrap_or(SceneCopy {
                        position: panel.scene_position,
                        title: String::new(),
                        synopsis: String::new(),
                    })
            });
    }

    if !conflicts.is_empty() {
        // A conflicted merge is an outcome, not a rolled-back error: the row must survive so the
        // conflict is auditable, while no target row is touched.
        let merge = sqlx::query_as::<_, StoryboardMergeRecord>(
            "INSERT INTO storyboard_merge
                 (tenant_id, branch_id, base_storyboard_id, source_storyboard_id,
                  target_storyboard_id, result_storyboard_id, status, conflicting_panels, created_by)
             VALUES ($1, $2, $3, $4, $5, $6, 'conflicted', $7, $8)
             RETURNING id, branch_id, base_storyboard_id, source_storyboard_id,
                       target_storyboard_id, result_storyboard_id, status,
                       conflicting_panels, created_by, created_at",
        )
        .bind(tenant.as_uuid())
        .bind(branch_id)
        .bind(branch.base_storyboard_id)
        .bind(source_id)
        .bind(target_storyboard_id)
        .bind(target_view.storyboard.id)
        .bind(json!(conflicts))
        .bind(created_by)
        .fetch_one(&mut *conn)
        .await?;
        return Ok(MergeOutcome {
            merge,
            target: target.named.clone(),
        });
    }

    // The draft the merge writes into: the target itself, an approved target's live draft, or a
    // fresh copy-forward of the approved target when it has none.
    let draft = if target.restore {
        restore_tx(&mut *conn, tenant, target_storyboard_id, created_by).await?
    } else {
        target_view.storyboard.clone()
    };
    let draft_id = draft.id;

    // Rewrite the target draft from the merged panel set. The draft is editable; an approved
    // version was copy-forwarded above and is never mutated.
    sqlx::query("DELETE FROM storyboard_scene WHERE tenant_id = $1 AND storyboard_id = $2")
        .bind(tenant.as_uuid())
        .bind(draft_id)
        .execute(&mut *conn)
        .await?;

    // Write in board order, renumbering the panel positions: two sides may each hold a panel at
    // the same stored position, and the merged draft needs one unique board-wide order.
    let mut ordered: Vec<&PanelCopy> = merged.values().collect();
    ordered.sort_by_key(|panel| (panel.scene_position, panel.panel_position));
    // Every scene of the merged result is written, including one with no panels left.
    let mut scene_ids: HashMap<i32, Uuid> = HashMap::new();
    for (scene_position, scene) in &merged_scenes {
        let scene_id: Uuid = sqlx::query_scalar(
            "INSERT INTO storyboard_scene (tenant_id, storyboard_id, position, title, synopsis)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(draft_id)
        .bind(scene.position)
        .bind(&scene.title)
        .bind(&scene.synopsis)
        .fetch_one(&mut *conn)
        .await?;
        scene_ids.insert(*scene_position, scene_id);
    }
    for (next_position, panel) in ordered.iter().enumerate() {
        let next_position = i32::try_from(next_position).unwrap_or(i32::MAX);
        let Some(scene_id) = scene_ids.get(&panel.scene_position).copied() else {
            continue;
        };
        let panel_id: Uuid = sqlx::query_scalar(
            "INSERT INTO storyboard_panel
                 (tenant_id, storyboard_id, scene_id, position, action_description, dialogue,
                  vo_text, shot_number, shot_size, angle, movement, transition_out,
                  duration_seconds, characters, props, location_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
             RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(draft_id)
        .bind(scene_id)
        .bind(next_position)
        .bind(&panel.action_description)
        .bind(&panel.dialogue)
        .bind(&panel.vo_text)
        .bind(&panel.shot_number)
        .bind(&panel.shot_size)
        .bind(&panel.angle)
        .bind(&panel.movement)
        .bind(&panel.transition_out)
        .bind(panel.duration_seconds)
        .bind(uuid_array(&panel.characters))
        .bind(uuid_array(&panel.props))
        .bind(panel.location_id)
        .fetch_one(&mut *conn)
        .await?;
        for line in &panel.vo_lines {
            sqlx::query(
                "INSERT INTO storyboard_vo_line
                     (tenant_id, panel_id, position, text, seconds, voice_pack, speed)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(tenant.as_uuid())
            .bind(panel_id)
            .bind(line.position)
            .bind(&line.text)
            .bind(line.seconds)
            .bind(&line.voice_pack)
            .bind(line.speed)
            .execute(&mut *conn)
            .await?;
        }
    }
    sqlx::query(
        "UPDATE storyboard SET lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(draft_id)
    .execute(&mut *conn)
    .await?;

    let merge = sqlx::query_as::<_, StoryboardMergeRecord>(
        "INSERT INTO storyboard_merge
             (tenant_id, branch_id, base_storyboard_id, source_storyboard_id,
              target_storyboard_id, result_storyboard_id, status, conflicting_panels, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, 'merged', '[]'::jsonb, $7)
         RETURNING id, branch_id, base_storyboard_id, source_storyboard_id,
                   target_storyboard_id, result_storyboard_id, status,
                   conflicting_panels, created_by, created_at",
    )
    .bind(tenant.as_uuid())
    .bind(branch_id)
    .bind(branch.base_storyboard_id)
    .bind(source_id)
    .bind(target_storyboard_id)
    .bind(draft_id)
    .bind(created_by)
    .fetch_one(&mut *conn)
    .await?;

    sqlx::query(
        "UPDATE storyboard_branch
            SET merged_into_storyboard_id = $3, merged_at = now(), updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(branch_id)
    .bind(draft_id)
    .execute(&mut *conn)
    .await?;

    let target_record = get_version_tx(&mut *conn, tenant, draft_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?
        .storyboard;
    Ok(MergeOutcome {
        merge,
        target: target_record,
    })
}

// ── authoring: board-scoped assets, panel rewrite/image, events and snapshots (#2433) ─────

/// Read one version header without locking it.
pub async fn get_header_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let row: Option<HeaderRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {HEADER_COLUMNS} FROM storyboard WHERE tenant_id = $1 AND id = $2"
    )))
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    row.map(Into::into).ok_or(StoryboardStoreError::NotFound)
}

/// What an asset update may change.
#[derive(Clone, Debug, Default)]
pub struct StoryboardAssetPatch<'a> {
    /// The new stable key within the kind.
    pub key: Option<&'a str>,
    /// The new display name.
    pub name: Option<&'a str>,
    /// The new description.
    pub description: Option<&'a str>,
}

/// Create one asset on a board; a duplicate `(kind, key)` is refused.
pub async fn create_asset_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    asset: &NewStoryboardAsset,
) -> Result<StoryboardAssetRecord, StoryboardStoreError> {
    let sql = format!(
        "INSERT INTO storyboard_asset (tenant_id, storyboard_key, kind, key, name, description)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {ASSET_COLUMNS}"
    );
    match sqlx::query_as::<_, AssetRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(storyboard_key)
        .bind(&asset.kind)
        .bind(asset_key(asset))
        .bind(&asset.name)
        .bind(&asset.description)
        .fetch_one(&mut *conn)
        .await
    {
        Ok(row) => Ok(row.into()),
        Err(error) if is_unique_violation(&error, "storyboard_asset_scope_key") => {
            Err(StoryboardStoreError::AssetExists)
        }
        Err(error) => Err(StoryboardStoreError::Database(error)),
    }
}

/// Every asset owned by one board, ordered by kind and name.
pub async fn list_assets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
) -> Result<Vec<StoryboardAssetRecord>, StoryboardStoreError> {
    let rows: Vec<AssetRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {ASSET_COLUMNS} FROM storyboard_asset
          WHERE tenant_id = $1 AND storyboard_key = $2
          ORDER BY kind, name"
    )))
    .bind(tenant.as_uuid())
    .bind(storyboard_key)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Update one asset owned by this board. An asset of another board reads as absent.
pub async fn update_asset_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    id: Uuid,
    patch: &StoryboardAssetPatch<'_>,
) -> Result<StoryboardAssetRecord, StoryboardStoreError> {
    let sql = format!(
        "UPDATE storyboard_asset
            SET key = COALESCE($4, key),
                name = COALESCE($5, name),
                description = COALESCE($6, description),
                updated_at = now()
          WHERE tenant_id = $1 AND storyboard_key = $2 AND id = $3
          RETURNING {ASSET_COLUMNS}"
    );
    match sqlx::query_as::<_, AssetRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(storyboard_key)
        .bind(id)
        .bind(patch.key)
        .bind(patch.name)
        .bind(patch.description)
        .fetch_optional(&mut *conn)
        .await
    {
        Ok(Some(row)) => Ok(row.into()),
        Ok(None) => Err(StoryboardStoreError::AssetNotFound),
        Err(error) if is_unique_violation(&error, "storyboard_asset_scope_key") => {
            Err(StoryboardStoreError::AssetExists)
        }
        Err(error) => Err(StoryboardStoreError::Database(error)),
    }
}

/// Delete one asset owned by this board.
///
/// A panel that still names the asset refuses the delete: the panel columns hold asset ids, and
/// removing the row under them would leave a reference to nothing.
pub async fn delete_asset_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    id: Uuid,
) -> Result<(), StoryboardStoreError> {
    let owned: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM storyboard_asset
          WHERE tenant_id = $1 AND storyboard_key = $2 AND id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_key)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    if owned.is_none() {
        return Err(StoryboardStoreError::AssetNotFound);
    }
    let referenced: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM storyboard_panel
          WHERE tenant_id = $1
            AND (characters ? $2::text OR props ? $2::text OR location_id = $3)",
    )
    .bind(tenant.as_uuid())
    .bind(id.to_string())
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if referenced > 0 {
        return Err(StoryboardStoreError::AssetInUse);
    }
    sqlx::query(
        "DELETE FROM storyboard_asset WHERE tenant_id = $1 AND storyboard_key = $2 AND id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_key)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Rewrite one panel's authored direction under its per-panel lock version.
///
/// The panel's lock and the board's lock both advance; the approval stamps are cleared because
/// the content changed. A stale `expected_lock` refuses before any row is written.
pub async fn rewrite_panel_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_id: Uuid,
    panel_id: Uuid,
    instruction: &str,
    expected_lock: i64,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let header = lock_header_tx(&mut *conn, tenant, storyboard_id).await?;
    if header.status != "draft" {
        return Err(StoryboardStoreError::NotDraft(header.status));
    }
    let current: Option<i64> = sqlx::query_scalar(
        "SELECT lock_version FROM storyboard_panel
          WHERE tenant_id = $1 AND storyboard_id = $2 AND id = $3 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(panel_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(current) = current else {
        return Err(StoryboardStoreError::PanelNotFound);
    };
    if current != expected_lock {
        return Err(StoryboardStoreError::VersionMismatch {
            current: crate::version_of(current),
        });
    }
    sqlx::query(
        "UPDATE storyboard_panel
            SET action_description = $4, approved_by = NULL, approved_at = NULL,
                lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND storyboard_id = $2 AND id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(panel_id)
    .bind(instruction)
    .execute(&mut *conn)
    .await?;
    let row: HeaderRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE storyboard
            SET lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {HEADER_COLUMNS}"
    )))
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row.into())
}

/// Attach a generated image to one panel, recording the producing job id.
///
/// The panel and board locks both advance and the approval stamps clear: the image is part of
/// the panel's authored content.
#[allow(clippy::too_many_arguments)]
pub async fn attach_panel_image_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_id: Uuid,
    panel_id: Uuid,
    job_id: Uuid,
    document_id: Option<Uuid>,
    prompt: &str,
    content_type: &str,
    created_by: &str,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let header = lock_header_tx(&mut *conn, tenant, storyboard_id).await?;
    if header.status != "draft" {
        return Err(StoryboardStoreError::NotDraft(header.status));
    }
    let exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM storyboard_panel
          WHERE tenant_id = $1 AND storyboard_id = $2 AND id = $3 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(panel_id)
    .fetch_optional(&mut *conn)
    .await?;
    if exists.is_none() {
        return Err(StoryboardStoreError::PanelNotFound);
    }
    sqlx::query(
        "INSERT INTO storyboard_panel_image
             (tenant_id, storyboard_id, panel_id, job_id, document_id, prompt, content_type,
              created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(panel_id)
    .bind(job_id)
    .bind(document_id)
    .bind(prompt)
    .bind(content_type)
    .bind(created_by)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE storyboard_panel
            SET approved_by = NULL, approved_at = NULL, lock_version = lock_version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND storyboard_id = $2 AND id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .bind(panel_id)
    .execute(&mut *conn)
    .await?;
    let row: HeaderRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE storyboard
            SET lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {HEADER_COLUMNS}"
    )))
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row.into())
}

/// One panel or scene edit as the feed returns it.
#[derive(Clone, Debug)]
pub struct StoryboardEventRecord {
    /// The event id.
    pub id: Uuid,
    /// The version row that produced the event.
    pub storyboard_id: Uuid,
    /// The version family the event belongs to.
    pub storyboard_key: String,
    /// `panel | scene`.
    pub subject_kind: String,
    /// The edited panel or scene.
    pub subject_id: Uuid,
    /// `created | updated | rewritten | image_attached | restored`.
    pub event_type: String,
    /// The `storyboard.version` that produced the event.
    pub board_version: i64,
    /// The board lock version at the time.
    pub lock_version: i64,
    /// The acting user.
    pub actor_id: String,
    /// Event-specific detail.
    pub detail: Value,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct EventRow {
    id: Uuid,
    storyboard_id: Uuid,
    storyboard_key: String,
    subject_kind: String,
    subject_id: Uuid,
    event_type: String,
    board_version: i64,
    lock_version: i64,
    actor_id: String,
    detail: Value,
    created_at: DateTime<Utc>,
}

impl From<EventRow> for StoryboardEventRecord {
    fn from(row: EventRow) -> Self {
        Self {
            id: row.id,
            storyboard_id: row.storyboard_id,
            storyboard_key: row.storyboard_key,
            subject_kind: row.subject_kind,
            subject_id: row.subject_id,
            event_type: row.event_type,
            board_version: row.board_version,
            lock_version: row.lock_version,
            actor_id: row.actor_id,
            detail: row.detail,
            created_at: row.created_at,
        }
    }
}

/// Append one panel/scene event for a board version.
#[allow(clippy::too_many_arguments)]
pub async fn record_event_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard: &StoryboardRecord,
    subject_kind: &str,
    subject_id: Uuid,
    event_type: &str,
    actor: &str,
    detail: &Value,
) -> Result<(), StoryboardStoreError> {
    sqlx::query(
        "INSERT INTO storyboard_event
             (tenant_id, storyboard_id, storyboard_key, subject_kind, subject_id, event_type,
              board_version, lock_version, actor_id, detail)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard.id)
    .bind(&storyboard.key)
    .bind(subject_kind)
    .bind(subject_id)
    .bind(event_type)
    .bind(storyboard.version)
    .bind(storyboard.lock_version)
    .bind(actor)
    .bind(detail)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Append one event for every scene and panel a write left on the board.
pub async fn record_view_events_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    view: &StoryboardView,
    event_type: &str,
    actor: &str,
    detail: &Value,
) -> Result<(), StoryboardStoreError> {
    for scene in &view.scenes {
        record_event_tx(
            &mut *conn,
            tenant,
            &view.storyboard,
            "scene",
            scene.scene.id,
            event_type,
            actor,
            detail,
        )
        .await?;
        for panel in &scene.panels {
            record_event_tx(
                &mut *conn,
                tenant,
                &view.storyboard,
                "panel",
                panel.panel.id,
                event_type,
                actor,
                detail,
            )
            .await?;
        }
    }
    Ok(())
}

/// The events of one board key, optionally for one panel or one scene, oldest first.
pub async fn list_events_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
) -> Result<Vec<StoryboardEventRecord>, StoryboardStoreError> {
    let rows: Vec<EventRow> = match (subject_kind, subject_id) {
        (Some(kind), Some(id)) => {
            let sql = format!(
                "SELECT {EVENT_COLUMNS} FROM storyboard_event
                  WHERE tenant_id = $1 AND storyboard_key = $2
                    AND subject_kind = $3 AND subject_id = $4
                  ORDER BY created_at, id"
            );
            sqlx::query_as::<_, EventRow>(sqlx::AssertSqlSafe(sql))
                .bind(tenant.as_uuid())
                .bind(storyboard_key)
                .bind(kind)
                .bind(id)
                .fetch_all(&mut *conn)
                .await?
        }
        _ => {
            let sql = format!(
                "SELECT {EVENT_COLUMNS} FROM storyboard_event
                  WHERE tenant_id = $1 AND storyboard_key = $2
                  ORDER BY created_at, id"
            );
            sqlx::query_as::<_, EventRow>(sqlx::AssertSqlSafe(sql))
                .bind(tenant.as_uuid())
                .bind(storyboard_key)
                .fetch_all(&mut *conn)
                .await?
        }
    };
    Ok(rows.into_iter().map(Into::into).collect())
}

const EVENT_COLUMNS: &str = "id, storyboard_id, storyboard_key, subject_kind, subject_id, \
                             event_type, board_version, lock_version, actor_id, detail, created_at";

/// A named snapshot of one board key.
#[derive(Clone, Debug)]
pub struct StoryboardSnapshotRecord {
    /// The row id.
    pub id: Uuid,
    /// The version family.
    pub storyboard_key: String,
    /// The snapshot name (unique per key).
    pub name: String,
    /// The `storyboard.version` captured.
    pub board_version: i64,
    /// The captured graph.
    pub payload: Value,
    /// Who took the snapshot.
    pub created_by: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

/// A snapshot as the list returns it (no payload).
#[derive(Clone, Debug)]
pub struct StoryboardSnapshotSummary {
    /// The row id.
    pub id: Uuid,
    /// The snapshot name.
    pub name: String,
    /// The board version captured.
    pub board_version: i64,
    /// Who took the snapshot.
    pub created_by: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
struct SnapshotPayload {
    scenes: Vec<SnapshotScene>,
}

#[derive(Serialize, Deserialize)]
struct SnapshotScene {
    position: i32,
    title: String,
    synopsis: String,
    panels: Vec<SnapshotPanel>,
}

#[derive(Serialize, Deserialize)]
struct SnapshotPanel {
    position: i32,
    action_description: String,
    dialogue: String,
    vo_text: String,
    shot_number: String,
    shot_size: String,
    angle: String,
    movement: String,
    transition_out: String,
    duration_seconds: Decimal,
    characters: Vec<Uuid>,
    props: Vec<Uuid>,
    location_id: Option<Uuid>,
    approved_by: Option<String>,
    approved_at: Option<DateTime<Utc>>,
    vo_lines: Vec<SnapshotVoLine>,
    images: Vec<SnapshotImage>,
}

#[derive(Serialize, Deserialize)]
struct SnapshotVoLine {
    position: i32,
    text: String,
    seconds: Decimal,
    voice_pack: String,
    speed: Decimal,
}

#[derive(Serialize, Deserialize)]
struct SnapshotImage {
    job_id: Uuid,
    document_id: Option<Uuid>,
    prompt: String,
    content_type: String,
    created_by: String,
}

impl SnapshotPayload {
    fn from_view(view: &StoryboardView) -> Self {
        Self {
            scenes: view
                .scenes
                .iter()
                .map(|scene| SnapshotScene {
                    position: scene.scene.position,
                    title: scene.scene.title.clone(),
                    synopsis: scene.scene.synopsis.clone(),
                    panels: scene
                        .panels
                        .iter()
                        .map(|panel| SnapshotPanel {
                            position: panel.panel.position,
                            action_description: panel.panel.action_description.clone(),
                            dialogue: panel.panel.dialogue.clone(),
                            vo_text: panel.panel.vo_text.clone(),
                            shot_number: panel.panel.shot_number.clone(),
                            shot_size: panel.panel.shot_size.clone(),
                            angle: panel.panel.angle.clone(),
                            movement: panel.panel.movement.clone(),
                            transition_out: panel.panel.transition_out.clone(),
                            duration_seconds: panel.panel.duration_seconds,
                            characters: panel.panel.characters.clone(),
                            props: panel.panel.props.clone(),
                            location_id: panel.panel.location_id,
                            approved_by: panel.panel.approved_by.clone(),
                            approved_at: panel.panel.approved_at,
                            vo_lines: panel
                                .vo_lines
                                .iter()
                                .map(|line| SnapshotVoLine {
                                    position: line.position,
                                    text: line.text.clone(),
                                    seconds: line.seconds,
                                    voice_pack: line.voice_pack.clone(),
                                    speed: line.speed,
                                })
                                .collect(),
                            images: panel
                                .image
                                .iter()
                                .map(|image| SnapshotImage {
                                    job_id: image.job_id,
                                    document_id: image.document_id,
                                    prompt: image.prompt.clone(),
                                    content_type: image.content_type.clone(),
                                    created_by: image.created_by.clone(),
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

/// Take a named snapshot of one board version.
pub async fn create_snapshot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_id: Uuid,
    name: &str,
    created_by: &str,
) -> Result<StoryboardSnapshotRecord, StoryboardStoreError> {
    let view = get_version_tx(&mut *conn, tenant, storyboard_id)
        .await?
        .ok_or(StoryboardStoreError::NotFound)?;
    let payload = serde_json::to_value(SnapshotPayload::from_view(&view))
        .map_err(|_| StoryboardStoreError::SnapshotInvalid)?;
    match sqlx::query_as::<_, SnapshotRow>(
        "INSERT INTO storyboard_snapshot
             (tenant_id, storyboard_key, name, board_version, payload, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, storyboard_key, name, board_version, payload, created_by, created_at",
    )
    .bind(tenant.as_uuid())
    .bind(&view.storyboard.key)
    .bind(name)
    .bind(view.storyboard.version)
    .bind(&payload)
    .bind(created_by)
    .fetch_one(&mut *conn)
    .await
    {
        Ok(row) => Ok(row.into()),
        Err(error) if is_unique_violation(&error, "storyboard_snapshot_name_key") => {
            Err(StoryboardStoreError::SnapshotExists)
        }
        Err(error) => Err(StoryboardStoreError::Database(error)),
    }
}

#[derive(sqlx::FromRow)]
struct SnapshotRow {
    id: Uuid,
    storyboard_key: String,
    name: String,
    board_version: i64,
    payload: Value,
    created_by: String,
    created_at: DateTime<Utc>,
}

impl From<SnapshotRow> for StoryboardSnapshotRecord {
    fn from(row: SnapshotRow) -> Self {
        Self {
            id: row.id,
            storyboard_key: row.storyboard_key,
            name: row.name,
            board_version: row.board_version,
            payload: row.payload,
            created_by: row.created_by,
            created_at: row.created_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct SnapshotSummaryRow {
    id: Uuid,
    name: String,
    board_version: i64,
    created_by: String,
    created_at: DateTime<Utc>,
}

impl From<SnapshotSummaryRow> for StoryboardSnapshotSummary {
    fn from(row: SnapshotSummaryRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            board_version: row.board_version,
            created_by: row.created_by,
            created_at: row.created_at,
        }
    }
}

/// Every snapshot of one board key, newest first.
pub async fn list_snapshots_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
) -> Result<Vec<StoryboardSnapshotSummary>, StoryboardStoreError> {
    let rows: Vec<SnapshotSummaryRow> = sqlx::query_as(
        "SELECT id, name, board_version, created_by, created_at
           FROM storyboard_snapshot
          WHERE tenant_id = $1 AND storyboard_key = $2
          ORDER BY created_at DESC, id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_key)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Delete one snapshot of this board key.
pub async fn delete_snapshot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_key: &str,
    snapshot_id: Uuid,
) -> Result<(), StoryboardStoreError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM storyboard_snapshot
          WHERE tenant_id = $1 AND storyboard_key = $2 AND id = $3
          RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(storyboard_key)
    .bind(snapshot_id)
    .fetch_optional(&mut *conn)
    .await?;
    if deleted.is_none() {
        return Err(StoryboardStoreError::SnapshotNotFound);
    }
    Ok(())
}

/// Restore a snapshot into a draft, replacing its whole scene/panel row-set.
///
/// New row ids are minted (the snapshot carries content, never ids), so a restore into a later
/// version of the same key cannot collide with the source version's rows. Approval stamps and
/// panel images are restored verbatim because they are part of what was captured.
pub async fn restore_snapshot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    storyboard_id: Uuid,
    snapshot_id: Uuid,
    expected: Option<Version>,
    actor: &str,
) -> Result<StoryboardRecord, StoryboardStoreError> {
    let header = lock_header_tx(&mut *conn, tenant, storyboard_id).await?;
    if expected
        .is_some_and(|expected| u64::try_from(header.lock_version).ok() != Some(expected.get()))
    {
        return Err(StoryboardStoreError::VersionMismatch {
            current: crate::version_of(header.lock_version),
        });
    }
    if header.status != "draft" {
        return Err(StoryboardStoreError::NotDraft(header.status));
    }
    let payload: Option<Value> = sqlx::query_scalar(
        "SELECT payload FROM storyboard_snapshot
          WHERE tenant_id = $1 AND storyboard_key = $2 AND id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(&header.key)
    .bind(snapshot_id)
    .fetch_optional(&mut *conn)
    .await?;
    let payload = payload.ok_or(StoryboardStoreError::SnapshotNotFound)?;
    let payload: SnapshotPayload =
        serde_json::from_value(payload).map_err(|_| StoryboardStoreError::SnapshotInvalid)?;

    sqlx::query("DELETE FROM storyboard_scene WHERE tenant_id = $1 AND storyboard_id = $2")
        .bind(tenant.as_uuid())
        .bind(storyboard_id)
        .execute(&mut *conn)
        .await?;

    for scene in &payload.scenes {
        let scene_id: Uuid = sqlx::query_scalar(
            "INSERT INTO storyboard_scene (tenant_id, storyboard_id, position, title, synopsis)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(storyboard_id)
        .bind(scene.position)
        .bind(&scene.title)
        .bind(&scene.synopsis)
        .fetch_one(&mut *conn)
        .await?;
        for panel in &scene.panels {
            let panel_id: Uuid = sqlx::query_scalar(
                "INSERT INTO storyboard_panel
                     (tenant_id, storyboard_id, scene_id, position, action_description, dialogue,
                      vo_text, shot_number, shot_size, angle, movement, transition_out,
                      duration_seconds, characters, props, location_id, approved_by, approved_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                         $17, $18)
                 RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(storyboard_id)
            .bind(scene_id)
            .bind(panel.position)
            .bind(&panel.action_description)
            .bind(&panel.dialogue)
            .bind(&panel.vo_text)
            .bind(&panel.shot_number)
            .bind(&panel.shot_size)
            .bind(&panel.angle)
            .bind(&panel.movement)
            .bind(&panel.transition_out)
            .bind(panel.duration_seconds)
            .bind(uuid_array(&panel.characters))
            .bind(uuid_array(&panel.props))
            .bind(panel.location_id)
            .bind(&panel.approved_by)
            .bind(panel.approved_at)
            .fetch_one(&mut *conn)
            .await?;
            for line in &panel.vo_lines {
                sqlx::query(
                    "INSERT INTO storyboard_vo_line
                         (tenant_id, panel_id, position, text, seconds, voice_pack, speed)
                     VALUES ($1, $2, $3, $4, $5, $6, $7)",
                )
                .bind(tenant.as_uuid())
                .bind(panel_id)
                .bind(line.position)
                .bind(&line.text)
                .bind(line.seconds)
                .bind(&line.voice_pack)
                .bind(line.speed)
                .execute(&mut *conn)
                .await?;
            }
            for image in &panel.images {
                let created_by: &str = if image.created_by.is_empty() {
                    actor
                } else {
                    &image.created_by
                };
                sqlx::query(
                    "INSERT INTO storyboard_panel_image
                         (tenant_id, storyboard_id, panel_id, job_id, document_id, prompt,
                          content_type, created_by)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                )
                .bind(tenant.as_uuid())
                .bind(storyboard_id)
                .bind(panel_id)
                .bind(image.job_id)
                .bind(image.document_id)
                .bind(&image.prompt)
                .bind(&image.content_type)
                .bind(created_by)
                .execute(&mut *conn)
                .await?;
            }
        }
    }

    let row: HeaderRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE storyboard
            SET lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {HEADER_COLUMNS}"
    )))
    .bind(tenant.as_uuid())
    .bind(storyboard_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row.into())
}
