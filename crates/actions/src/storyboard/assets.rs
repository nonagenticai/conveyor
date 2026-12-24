#![forbid(unsafe_code)]
//! Storyboard asset CRUD scoped to the owning board (#2433 P3).
//!
//! An asset (character, location or prop) belongs to one **board** — the version family keyed
//! by `storyboard.key` — so every version of the board resolves the same cast while another
//! board's assets are invisible. The id the caller names is a board version; the store resolves
//! its key and every asset operation is scoped by it.
//!
//! Asset calls never touch scenes or panels: a panel stores the asset id and a delete that a
//! panel still references is refused rather than silently stranding the reference.

use conveyor_store as store;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::storyboard::{AssetIn, AssetOut, asset_input, asset_out, invalid, storyboard_error};

/// `storyboards.asset_create` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetCreateIn {
    /// The board version whose key owns the asset.
    pub id: Uuid,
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

/// `storyboards.asset_list` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetListIn {
    /// The board version whose key's assets are listed.
    pub id: Uuid,
}

/// `storyboards.asset_update` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetUpdateIn {
    /// The board version whose key owns the asset.
    pub id: Uuid,
    /// The asset to change.
    pub asset_id: Uuid,
    /// A new stable key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A new description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// `storyboards.asset_delete` input.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetDeleteIn {
    /// The board version whose key owns the asset.
    pub id: Uuid,
    /// The asset to delete.
    pub asset_id: Uuid,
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

/// Create one asset on the board.
#[crate::action(
    name = "storyboards.asset_create",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_asset_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AssetCreateIn,
) -> Result<HandlerOutput<AssetOut>, ActionError> {
    let key = board_key(&mut *tx, &ctx, input.id, "storyboards.asset_create").await?;
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let asset = asset_input(&AssetIn {
        kind: input.kind,
        key: input.key,
        name: name.to_owned(),
        description: input.description,
    })?;
    let record = store::storyboard::create_asset_tx(&mut *tx, ctx.tenant, &key, &asset)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.asset_create"))?;
    Ok(HandlerOutput::created(asset_out(&record)))
}

/// List the board's assets.
#[crate::action(
    name = "storyboards.asset_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_asset_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AssetListIn,
) -> Result<Vec<AssetOut>, ActionError> {
    let key = board_key(&mut *tx, &ctx, input.id, "storyboards.asset_list").await?;
    let records = store::storyboard::list_assets_tx(&mut *tx, ctx.tenant, &key)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.asset_list"))?;
    Ok(records.iter().map(asset_out).collect())
}

/// Update one asset the board owns.
#[crate::action(
    name = "storyboards.asset_update",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_asset_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AssetUpdateIn,
) -> Result<HandlerOutput<AssetOut>, ActionError> {
    let key = board_key(&mut *tx, &ctx, input.id, "storyboards.asset_update").await?;
    if input.key.is_none() && input.name.is_none() && input.description.is_none() {
        return Err(invalid(
            "name",
            "required",
            "name one of key, name or description to change",
        ));
    }
    let key_patch = match input.key.as_deref() {
        Some(value) if value.trim().is_empty() => {
            return Err(invalid("key", "required", "must not be empty"));
        }
        Some(value) => Some(value.trim().to_owned()),
        None => None,
    };
    let name_patch = match input.name.as_deref() {
        Some(value) if value.trim().is_empty() => {
            return Err(invalid("name", "required", "must not be empty"));
        }
        Some(value) => Some(value.trim().to_owned()),
        None => None,
    };
    let patch = store::storyboard::StoryboardAssetPatch {
        key: key_patch.as_deref(),
        name: name_patch.as_deref(),
        description: input.description.as_deref(),
    };
    let record =
        store::storyboard::update_asset_tx(&mut *tx, ctx.tenant, &key, input.asset_id, &patch)
            .await
            .map_err(|error| storyboard_error(error, "storyboards.asset_update"))?;
    Ok(HandlerOutput::ok(asset_out(&record)))
}

/// Delete one asset the board owns, refusing while a panel still references it.
#[crate::action(
    name = "storyboards.asset_delete",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn storyboards_asset_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AssetDeleteIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let key = board_key(&mut *tx, &ctx, input.id, "storyboards.asset_delete").await?;
    store::storyboard::delete_asset_tx(&mut *tx, ctx.tenant, &key, input.asset_id)
        .await
        .map_err(|error| storyboard_error(error, "storyboards.asset_delete"))?;
    Ok(HandlerOutput::no_content(()))
}
