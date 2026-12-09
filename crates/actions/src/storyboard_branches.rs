#![forbid(unsafe_code)]
//! `storyboards.fork` · `.branches` · `.diff` · `.merge` (#1953, gap U5).
//!
//! A branch is a board copied into a hidden child project, with the exact version it forked from
//! as its merge base and its own live draft as its head. The root's version family is untouched:
//! a fork writes a NEW key, so the one-draft/one-approved invariants of 0154 still hold for both
//! sides.
//!
//! Diff and merge identify a panel by its shot when that shot is unique board-wide, else by
//! `(scene.position, panel.position)`, because a copy re-ids every row. A merge never mutates an
//! approved version — an approved target is merged through its live draft, or copy-forwarded into
//! a new one when it has none — and a panel edited differently on both sides commits a
//! `conflicted` merge row and answers `409`, naming every conflicting panel.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::storyboard::{invalid, storyboard_error};

use store::storyboard::{
    BranchDiff, DiffAgainst, PanelEntry, StoryboardBranchRecord, StoryboardMergeRecord,
};

/// The input `storyboards.fork` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ForkIn {
    /// The version of the root board to fork.
    pub storyboard_id: Uuid,
    /// The branch name, unique per root board.
    pub name: String,
}

/// The input `storyboards.branches` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BranchesIn {
    /// The root version whose branches are listed.
    pub storyboard_id: Uuid,
}

/// The input `storyboards.diff` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiffIn {
    /// The branch to diff.
    pub branch_id: Uuid,
    /// `base | root | sibling`; `base` when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub against: Option<String>,
    /// The sibling branch to diff against; required when `against` is `sibling`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sibling_branch_id: Option<Uuid>,
}

/// The input `storyboards.merge` takes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MergeIn {
    /// The branch to merge.
    pub branch_id: Uuid,
    /// The root or sibling version the branch's changes land in.
    pub target_storyboard_id: Uuid,
}

/// One branch, with the versions it links.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BranchOut {
    /// The branch row id.
    pub id: String,
    /// The root version it was forked from.
    pub root_storyboard_id: String,
    /// The exact version the fork copied (the merge base).
    pub base_storyboard_id: String,
    /// The branch's live draft.
    pub head_storyboard_id: String,
    /// The hidden child project.
    pub child_project_id: String,
    /// The producer's name for the branch.
    pub name: String,
    /// Always true today.
    pub hidden: bool,
    /// The target a merge adopted it into, once merged.
    pub merged_into_storyboard_id: Option<String>,
    /// When that merge ran.
    pub merged_at: Option<DateTime<Utc>>,
    /// Who forked it.
    pub created_by: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

fn branch_out(record: &StoryboardBranchRecord) -> BranchOut {
    BranchOut {
        id: record.id.to_string(),
        root_storyboard_id: record.root_storyboard_id.to_string(),
        base_storyboard_id: record.base_storyboard_id.to_string(),
        head_storyboard_id: record.head_storyboard_id.to_string(),
        child_project_id: record.child_project_id.to_string(),
        name: record.name.clone(),
        hidden: record.hidden,
        merged_into_storyboard_id: record.merged_into_storyboard_id.map(|id| id.to_string()),
        merged_at: record.merged_at,
        created_by: record.created_by.clone(),
        created_at: record.created_at,
    }
}

/// One diff entry, as the wire returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PanelDiffOut {
    /// The scene's position.
    pub scene_position: i32,
    /// The panel's board-wide position.
    pub panel_position: i32,
    /// The panel's shot number.
    pub shot_number: String,
    /// The panel as the reference has it; absent for an addition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<Value>,
    /// The panel as the branch head has it; absent for a removal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<Value>,
}

fn entry_out(entry: &PanelEntry) -> PanelDiffOut {
    PanelDiffOut {
        scene_position: entry.scene_position,
        panel_position: entry.panel_position,
        shot_number: entry.shot_number.clone(),
        reference: entry.reference.clone(),
        head: entry.head.clone(),
    }
}

/// A branch compared with one reference.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BranchDiffOut {
    /// The branch compared.
    pub branch_id: String,
    /// `base | root | sibling`.
    pub against: String,
    /// The version compared against.
    pub reference_storyboard_id: String,
    /// The sibling branch compared, when one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sibling_branch_id: Option<String>,
    /// True when no panel was added, changed or removed.
    pub clean: bool,
    /// Added panels.
    pub added: Vec<PanelDiffOut>,
    /// Panels edited on both sides.
    pub changed: Vec<PanelDiffOut>,
    /// Removed panels.
    pub removed: Vec<PanelDiffOut>,
}

fn diff_out(diff: BranchDiff) -> BranchDiffOut {
    BranchDiffOut {
        branch_id: diff.branch_id.to_string(),
        against: diff.against,
        reference_storyboard_id: diff.reference_storyboard_id.to_string(),
        sibling_branch_id: diff.sibling_branch_id.map(|id| id.to_string()),
        clean: diff.clean,
        added: diff.added.iter().map(entry_out).collect(),
        changed: diff.changed.iter().map(entry_out).collect(),
        removed: diff.removed.iter().map(entry_out).collect(),
    }
}

/// One recorded merge.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MergeRecordOut {
    /// The merge row id.
    pub id: String,
    /// The branch merged.
    pub branch_id: String,
    /// The merge base.
    pub base_storyboard_id: String,
    /// The branch head merged.
    pub source_storyboard_id: String,
    /// The version the caller named.
    pub target_storyboard_id: String,
    /// The draft the merge wrote.
    pub result_storyboard_id: String,
    /// `merged | conflicted`.
    pub status: String,
    /// The conflicting panels, when the merge was refused.
    pub conflicting_panels: Value,
    /// Who ran the merge.
    pub created_by: String,
    /// When it ran.
    pub created_at: DateTime<Utc>,
}

fn merge_record_out(record: &StoryboardMergeRecord) -> MergeRecordOut {
    MergeRecordOut {
        id: record.id.to_string(),
        branch_id: record.branch_id.to_string(),
        base_storyboard_id: record.base_storyboard_id.to_string(),
        source_storyboard_id: record.source_storyboard_id.to_string(),
        target_storyboard_id: record.target_storyboard_id.to_string(),
        result_storyboard_id: record.result_storyboard_id.to_string(),
        status: record.status.clone(),
        conflicting_panels: record.conflicting_panels.clone(),
        created_by: record.created_by.clone(),
        created_at: record.created_at,
    }
}

/// A merge that applied, with the draft it wrote.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MergeOut {
    /// The recorded merge.
    pub merge: MergeRecordOut,
    /// The draft the branch's changes landed in.
    pub target_storyboard_id: String,
    /// The target draft's new lock version.
    pub target_lock_version: i64,
}

/// Fork a storyboard version into a hidden child branch.
#[crate::action(
    name = "storyboards.fork",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_fork(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ForkIn,
) -> Result<HandlerOutput<BranchOut>, ActionError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let record = store::storyboard::fork_branch_tx(
        &mut *tx,
        ctx.tenant,
        input.storyboard_id,
        name,
        &ctx.actor_id.to_string(),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.fork"))?;
    Ok(HandlerOutput::created(branch_out(&record)))
}

/// The branches of one storyboard.
#[crate::action(
    name = "storyboards.branches",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_branches(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BranchesIn,
) -> Result<HandlerOutput<Vec<BranchOut>>, ActionError> {
    let rows = store::storyboard::list_branches_tx(&mut *tx, ctx.tenant, input.storyboard_id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.branches"))?;
    Ok(HandlerOutput::ok(rows.iter().map(branch_out).collect()))
}

/// Diff a branch against its base, the root's live head, or a sibling branch.
#[crate::action(
    name = "storyboards.diff",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_diff(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DiffIn,
) -> Result<HandlerOutput<BranchDiffOut>, ActionError> {
    let against = match input.against.as_deref().unwrap_or("base") {
        "base" => DiffAgainst::Base,
        "root" => DiffAgainst::Root,
        "sibling" => {
            let sibling = input.sibling_branch_id.ok_or_else(|| {
                invalid(
                    "sibling_branch_id",
                    "required",
                    "a sibling diff names the branch to compare with",
                )
            })?;
            DiffAgainst::Sibling(sibling)
        }
        _ => {
            return Err(invalid(
                "against",
                "invalid_value",
                "must be base, root or sibling",
            ));
        }
    };
    let diff = store::storyboard::diff_branch_tx(&mut *tx, ctx.tenant, input.branch_id, against)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.diff"))?;
    Ok(HandlerOutput::ok(diff_out(diff)))
}

/// Merge a branch into the root or a sibling; a conflicting panel refuses and names it.
#[crate::action(
    name = "storyboards.merge",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_merge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MergeIn,
) -> Result<HandlerOutput<MergeOut>, ActionError> {
    let outcome = store::storyboard::merge_branch_tx(
        &mut *tx,
        ctx.tenant,
        input.branch_id,
        input.target_storyboard_id,
        &ctx.actor_id.to_string(),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.merge"))?;
    let out = MergeOut {
        merge: merge_record_out(&outcome.merge),
        target_storyboard_id: outcome.target.id.to_string(),
        target_lock_version: outcome.target.lock_version,
    };
    // A conflicted merge is committed (so the row is auditable) but answered as `409` with the
    // same body shape; a clean merge is `201 Created`.
    let status = if out.merge.status == "conflicted" {
        409
    } else {
        201
    };
    Ok(HandlerOutput {
        value: out,
        status,
        etag: None,
    })
}
