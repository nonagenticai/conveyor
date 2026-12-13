#![forbid(unsafe_code)]
//! Named snapshots of a board, and the restore that returns its row-set exactly (#2433 P4).
//!
//! A snapshot is taken from any version of a board key and stored under that key, so it remains
//! restorable into a later draft of the same board. Restoring replaces the draft's whole
//! scene/panel row-set with the captured one, approval stamps and panel images included; row ids
//! are re-minted because the snapshot captures content, never ids. A second snapshot is
//! untouched by a restore or by deleting its sibling.

use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::storyboard::{board_view, etag_of, invalid, storyboard_error, version_of, view_json};

/// `storyboards.snapshot_create` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotCreateIn {
    /// Any version of the board whose key owns the snapshot.
    pub id: Uuid,
    /// The snapshot name, unique within the board key.
    pub name: String,
}

/// `storyboards.snapshot_list` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotListIn {
    /// Any version of the board whose key's snapshots are listed.
    pub id: Uuid,
}

/// `storyboards.snapshot_delete` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotDeleteIn {
    /// Any version of the board whose key owns the snapshot.
    pub id: Uuid,
    /// The snapshot to delete.
    pub snapshot_id: Uuid,
}

/// `storyboards.snapshot_restore` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotRestoreIn {
    /// The draft version to restore into.
    pub id: Uuid,
    /// The snapshot to restore.
    pub snapshot_id: Uuid,
    /// The board lock version the caller read; a stale value refuses the restore.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_version: Option<i64>,
}

/// One snapshot as the list returns it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct SnapshotOut {
    /// The snapshot row id.
    pub id: String,
    /// The snapshot name.
    pub name: String,
    /// The board version it captured.
    pub board_version: i64,
    /// Who took the snapshot.
    pub created_by: String,
    /// Creation time.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl From<&store::storyboard::StoryboardSnapshotRecord> for SnapshotOut {
    fn from(record: &store::storyboard::StoryboardSnapshotRecord) -> Self {
        Self {
            id: record.id.to_string(),
            name: record.name.clone(),
            board_version: record.board_version,
            created_by: record.created_by.clone(),
            created_at: record.created_at,
        }
    }
}

impl From<&store::storyboard::StoryboardSnapshotSummary> for SnapshotOut {
    fn from(record: &store::storyboard::StoryboardSnapshotSummary) -> Self {
        Self {
            id: record.id.to_string(),
            name: record.name.clone(),
            board_version: record.board_version,
            created_by: record.created_by.clone(),
            created_at: record.created_at,
        }
    }
}

/// The board key the caller's version id resolves to.
async fn board_key(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    action: &str,
) -> Result<String, ActionError> {
    let header = store::storyboard::get_header_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| storyboard_error(error, action))?;
    Ok(header.key)
}

/// Take a named snapshot of the board.
#[crate::action(
    name = "storyboards.snapshot_create",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_snapshot_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SnapshotCreateIn,
) -> Result<HandlerOutput<SnapshotOut>, ActionError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if name.chars().count() > 128 {
        return Err(invalid(
            "name",
            "too_long",
            "must be at most 128 characters",
        ));
    }
    let record = store::storyboard::create_snapshot_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        name,
        &ctx.actor_id.to_string(),
    )
    .await
    .map_err(|error| storyboard_error(error, "storyboards.snapshot_create"))?;
    Ok(HandlerOutput::created(SnapshotOut::from(&record)))
}

/// List the board key's snapshots, newest first.
#[crate::action(
    name = "storyboards.snapshot_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_snapshot_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SnapshotListIn,
) -> Result<Vec<SnapshotOut>, ActionError> {
    let key = board_key(&mut *tx, &ctx, input.id, "storyboards.snapshot_list").await?;
    let rows = store::storyboard::list_snapshots_tx(&mut *tx, ctx.tenant, &key)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.snapshot_list"))?;
    Ok(rows.iter().map(SnapshotOut::from).collect())
}

/// Delete one snapshot of the board key.
#[crate::action(
    name = "storyboards.snapshot_delete",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_snapshot_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SnapshotDeleteIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let key = board_key(&mut *tx, &ctx, input.id, "storyboards.snapshot_delete").await?;
    store::storyboard::delete_snapshot_tx(&mut *tx, ctx.tenant, &key, input.snapshot_id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.snapshot_delete"))?;
    Ok(HandlerOutput::no_content(()))
}

/// Restore a snapshot into a draft, replacing its whole scene/panel row-set.
#[crate::action(
    name = "storyboards.snapshot_restore",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_snapshot_restore(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SnapshotRestoreIn,
) -> Result<HandlerOutput<super::BoardView>, ActionError> {
    let action = "storyboards.snapshot_restore";
    let expected = input.lock_version.map(version_of);
    match store::storyboard::restore_snapshot_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.snapshot_id,
        expected,
        &ctx.actor_id.to_string(),
    )
    .await
    {
        Ok(_) => {}
        Err(store::storyboard::StoryboardStoreError::VersionMismatch { current }) => {
            let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| storyboard_error(error, action))?
                .ok_or_else(super::not_found)?;
            return Err(ActionError::precondition_slug_with(
                "storyboard.version_mismatch",
                view_json(&board_view(&view)),
                format!("the storyboard moved to lock version {current} before this call"),
            ));
        }
        Err(other) => return Err(storyboard_error(other, action)),
    }
    let view = store::storyboard::get_version_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| storyboard_error(error, action))?
        .ok_or_else(super::not_found)?;
    store::storyboard::record_view_events_tx(
        &mut *tx,
        ctx.tenant,
        &view,
        "restored",
        &ctx.actor_id.to_string(),
        &serde_json::json!({"snapshot_id": input.snapshot_id.to_string()}),
    )
    .await
    .map_err(|error| storyboard_error(error, action))?;
    Ok(HandlerOutput::ok(board_view(&view)).with_etag(etag_of(view.storyboard.lock_version)))
}
