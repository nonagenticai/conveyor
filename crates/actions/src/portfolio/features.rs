#![forbid(unsafe_code)]
//! `features.*` — the SAFe feature, tranche-scoped (the tranche is the ART) (#1595 P3;
//! SPEC_V2 §8.2 D79, proposed).
//!
//! A feature names its epic, its team and whether it is an enabler. The store resolves the
//! tranche's portfolio and refuses an epic outside it, and refuses a team that is not a member
//! of the tranche — the exact rule a raw writer meets again in the `feature_team_membership`
//! trigger. Every mutation emits one `portfolio.changed` row through [`emit_portfolio_event`] in
//! the same transaction; reads emit nothing. Every update is `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::safe_work_items::{
    FeaturePatch, FeatureRecord, NewFeatureRow, create_feature_tx, get_feature_tx,
    list_features_tx, update_feature_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    FeatureCreateIn, FeatureListIn, FeatureOut, FeatureUpdateIn, IdIn, Page, emit_portfolio_event,
    etag_of, invalid, require_precondition_with, safe_work_item_error, trimmed,
    validate_active_retired, version_i64,
};

/// The enabler kinds SAFe 6.0 names.
pub const ENABLER_KINDS: [&str; 4] = [
    "exploration",
    "architecture",
    "infrastructure",
    "compliance",
];

/// Refuse an unknown enabler kind before the database CHECK turns it into a 500.
fn validate_enabler_kind(kind: &str) -> Result<(), ActionError> {
    if ENABLER_KINDS.contains(&kind) {
        Ok(())
    } else {
        Err(invalid(
            "enabler_kind",
            "unknown_value",
            "enabler_kind must be exploration, architecture, infrastructure or compliance",
        ))
    }
}

/// One feature as this family returns it.
fn feature_out(record: &FeatureRecord) -> FeatureOut {
    FeatureOut {
        id: record.id.to_string(),
        tranche_id: record.tranche_id.to_string(),
        epic_id: record.epic_id.map(|id| id.to_string()),
        team_id: record.team_id.map(|id| id.to_string()),
        key: record.key.clone(),
        name: record.name.clone(),
        description: record.description.clone(),
        enabler_kind: record.enabler_kind.clone(),
        status: record.status.clone(),
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The representation a `412` carries.
fn feature_json(record: &FeatureRecord) -> Value {
    serde_json::to_value(feature_out(record)).unwrap_or(Value::Null)
}

/// Read one feature or `404`.
async fn read_feature(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<FeatureRecord, ActionError> {
    get_feature_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| safe_work_item_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such feature"))
}

/// Create a feature in a tranche (the ART).
#[crate::action(
    name = "features.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn features_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FeatureCreateIn,
) -> Result<HandlerOutput<FeatureOut>, ActionError> {
    let action = ctx.action;
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if let Some(kind) = input.enabler_kind.as_deref() {
        validate_enabler_kind(kind)?;
    }
    let status = trimmed(input.status);
    if let Some(status) = status.as_deref() {
        validate_active_retired(status)?;
    }
    let record = create_feature_tx(
        &mut *tx,
        ctx.tenant,
        &NewFeatureRow {
            tranche_id: input.tranche_id,
            epic_id: input.epic_id,
            team_id: input.team_id,
            key: key.to_owned(),
            name: name.to_owned(),
            description: input.description.unwrap_or_default(),
            enabler_kind: input.enabler_kind,
            status,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| safe_work_item_error(error, action))?;
    emit_portfolio_event(&mut *tx, &ctx, "feature", "feature", record.id, "created").await?;

    Ok(
        HandlerOutput::created(feature_out(&record))
            .with_etag(etag_of(version_i64(record.version))),
    )
}

/// Read one feature.
#[crate::action(
    name = "features.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn features_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<FeatureOut>, ActionError> {
    let record = read_feature(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(feature_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit a feature; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "features.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn features_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FeatureUpdateIn,
) -> Result<HandlerOutput<FeatureOut>, ActionError> {
    let action = ctx.action;
    let before = read_feature(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, feature_json(&before))?;

    let name = match input.name {
        Some(name) => {
            let name = name.trim();
            if name.is_empty() {
                return Err(invalid("name", "required", "must not be empty"));
            }
            Some(name.to_owned())
        }
        None => None,
    };
    if let Some(kind) = input.enabler_kind.as_deref() {
        validate_enabler_kind(kind)?;
    }
    let status = trimmed(input.status);
    if let Some(status) = status.as_deref() {
        validate_active_retired(status)?;
    }
    let patch = FeaturePatch {
        epic_id: input.epic_id,
        team_id: input.team_id,
        name,
        description: input.description,
        enabler_kind: input.enabler_kind,
        status,
        meta: input.meta,
    };

    let after = match update_feature_tx(&mut *tx, ctx.tenant, input.id, expected, &patch).await {
        Ok(record) => record,
        Err(store::safe_work_items::SafeWorkItemStoreError::VersionMismatch { current }) => {
            return match get_feature_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| safe_work_item_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    feature_json(&latest),
                    format!(
                        "{action}: the feature is at version {}, not the version the caller \
                         supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such feature")),
            };
        }
        Err(error) => return Err(safe_work_item_error(error, action)),
    };
    emit_portfolio_event(&mut *tx, &ctx, "feature", "feature", after.id, "updated").await?;

    Ok(HandlerOutput::ok(feature_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// Every feature of the tenant, optionally narrowed to one tranche, epic or team.
#[crate::action(
    name = "features.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn features_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FeatureListIn,
) -> Result<Page<FeatureOut>, ActionError> {
    let records = list_features_tx(
        &mut *tx,
        ctx.tenant,
        input.tranche_id,
        input.epic_id,
        input.team_id,
    )
    .await
    .map_err(|error| safe_work_item_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(feature_out).collect(),
        next_cursor: None,
    })
}
