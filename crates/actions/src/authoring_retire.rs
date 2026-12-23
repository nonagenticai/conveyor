#![forbid(unsafe_code)]
//! P2 (#3356, MECH.2.2) — retire an authoring asset: in-use check, terminal archived state,
//! one-transaction secret teardown and a hidden get.
//!
//! * [`authoring.retire`] — archives an unreferenced `authoring_asset`: the stored source
//!   secrets (the `authoring_asset_secret` link rows and `scope = authoring_asset:<id>`) are
//!   deleted in the same transaction, the row moves to `archived` with `meta.retirement`, and
//!   the invoke engine's `audit_event` commits beside it. A row still referenced by another
//!   live authoring asset is refused `409 in_use` naming `asset <id>`; a second retire is
//!   refused `409 invalid_state` (retirement is terminal).
//! * [`authoring.asset_get`] — the visible get read: an archived row reads as `404`.
//!
//! The SQL lives in [`conveyor_store::authoring_retire`]. There is no separate asset update
//! action in the authoring family: a later mutation (`authoring.review`) is refused `409
//! asset_not_draft` once the row is archived, and a second `authoring.retire` is refused
//! `409 invalid_state`.

use chrono::{DateTime, Utc};
use conveyor_store::authoring_retire::{
    AssetRow, AuthoringRetireError, RetiredAsset, asset_get_visible_tx, retire_asset_tx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{etag_of, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// A retirement store failure as the status and code the caller can act on.
fn retire_error(error: AuthoringRetireError, action: &str) -> ActionError {
    match error {
        AuthoringRetireError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        AuthoringRetireError::InUse {
            target,
            id,
            referrer,
        } => ActionError::new(
            409,
            "in_use",
            format!(
                "in_use: the {target} {id} is still referenced by {referrer}; retirement is refused"
            ),
        ),
        AuthoringRetireError::Terminal { target, id, status } => ActionError::new(
            409,
            "invalid_state",
            format!("invalid_state: the {target} {id} is {status}; retirement is terminal"),
        ),
        AuthoringRetireError::Secret(error) => {
            tracing::error!(%error, action, "authoring retire secret failure");
            ActionError::internal()
        }
        AuthoringRetireError::Database(error) => store_error(error, action),
    }
}

/// `authoring.retire` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthoringRetireIn {
    /// The authoring asset to archive.
    pub id: Uuid,
    /// Why the asset is retired; recorded in `meta.retirement`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `authoring.retire` output: the archived row's history and what was torn down.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthoringRetireOut {
    /// The archived row id.
    pub id: Uuid,
    /// The asset kind.
    pub kind: String,
    /// The tenant's identifier for the asset.
    pub key: String,
    /// Always `archived` on success.
    pub status: String,
    /// When the row was archived.
    pub archived_at: Option<DateTime<Utc>>,
    /// The retirement metadata (`meta.retirement`: reason, retired_by, retired_at,
    /// secrets_deleted).
    pub meta: Value,
    /// The row version after retirement.
    pub version: i64,
    /// How many secret rows were deleted in the same transaction.
    pub secrets_deleted: i64,
}

fn retire_out(retired: RetiredAsset) -> AuthoringRetireOut {
    let asset = retired.asset;
    AuthoringRetireOut {
        id: asset.id,
        kind: asset.kind,
        key: asset.key,
        status: asset.status,
        archived_at: asset.archived_at,
        meta: asset.meta,
        version: asset.version,
        secrets_deleted: retired.secrets_deleted,
    }
}

/// Archive an unreferenced authoring asset and tear down its stored source secrets.
#[crate::action(
    name = "authoring.retire",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authoring_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthoringRetireIn,
) -> Result<HandlerOutput<AuthoringRetireOut>, ActionError> {
    let retired = retire_asset_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.reason.as_deref(),
        ctx.actor_id,
    )
    .await
    .map_err(|error| retire_error(error, ctx.action))?;
    let version = retired.asset.version;
    Ok(HandlerOutput::ok(retire_out(retired)).with_etag(etag_of(version)))
}

/// `authoring.asset_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthoringAssetGetIn {
    /// The authoring asset id.
    pub id: Uuid,
}

/// `authoring.asset_get` output: one visible authoring asset.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuthoringAssetGetOut {
    /// The row id.
    pub id: Uuid,
    /// The intake the asset was drafted from.
    pub intake_id: Option<Uuid>,
    /// The asset kind.
    pub kind: String,
    /// The tenant's identifier for the asset.
    pub key: String,
    /// The asset's content document.
    pub payload: Value,
    /// The asset ids this asset cites.
    pub depends_on: Vec<Uuid>,
    /// The asset status.
    pub status: String,
    /// The approval row that decided the review.
    pub review_approval_id: Option<Uuid>,
    /// When the row was published.
    pub published_at: Option<DateTime<Utc>>,
    /// The change counter.
    pub version: i64,
    /// When the row was drafted.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
    /// Free metadata (including `retirement` once archived — but an archived row reads 404).
    pub meta: Value,
}

fn asset_out(asset: AssetRow) -> AuthoringAssetGetOut {
    AuthoringAssetGetOut {
        id: asset.id,
        intake_id: asset.intake_id,
        kind: asset.kind,
        key: asset.key,
        payload: asset.payload,
        depends_on: asset.depends_on,
        status: asset.status,
        review_approval_id: asset.review_approval_id,
        published_at: asset.published_at,
        version: asset.version,
        created_at: asset.created_at,
        updated_at: asset.updated_at,
        meta: asset.meta,
    }
}

/// Read one visible authoring asset; an archived row is `404`.
#[crate::action(
    name = "authoring.asset_get",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn authoring_asset_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AuthoringAssetGetIn,
) -> Result<AuthoringAssetGetOut, ActionError> {
    let row = asset_get_visible_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| retire_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such authoring asset"))?;
    Ok(asset_out(row))
}
