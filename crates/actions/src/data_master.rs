#![forbid(unsafe_code)]
//! The master-data family: `data.master_list`, `data.crosswalk_get` and `data.crosswalk_set`
//! (conveyor#2784, C2/H2-D1/H2-D2; the served surface #2796 reads).
//!
//! The register and source-of-truth matrix are global reference rows seeded by migration 0206;
//! the crosswalk is tenant-scoped with FORCE RLS and returns each entry's pinned source,
//! deterministic match rule and approval state. The two reads emit no events.
//!
//! `data.crosswalk_set` is an idempotent upsert on `(tenant, entity, record_id, system)` over a
//! pinned reference — never a copy of another system's row (the input is closed with
//! `deny_unknown_fields` and the table has no payload column). A new entry is always created
//! `pending` and must not carry approval fields or a merge; determining approval or a merge is a
//! separate human decision (`actor_kind = "user"`) carrying `approved_by` and `approved_at`.
//! The deterministic match rule must be one declared for the named system, and the entity must
//! exist in `master_entity`.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::master_data::{
    CrosswalkRecord, MasterDataStoreError, MasterEntityRecord, SetCrosswalk, SourceOfTruthRecord,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::EmptyIn;

/// The master entity register and source-of-truth matrix.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MasterDataOut {
    /// Every master entity with its canonical key, natural key, one system of record and owner.
    pub entities: Vec<MasterEntityOut>,
    /// The SPEC_V2 §10.1 ownership matrix as rows.
    pub source_of_truth: Vec<SourceOfTruthOut>,
}

/// One master entity register row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MasterEntityOut {
    /// Stable entity name.
    pub entity: String,
    /// Entity family.
    pub family: String,
    /// Record table holding the entity.
    pub record_table: String,
    /// Column carrying the canonical key.
    pub canonical_key: String,
    /// Column list carrying the natural key.
    pub natural_key: String,
    /// The single system of record.
    pub system_of_record: String,
    /// The accountable owner.
    pub owner: String,
    /// Authored description.
    pub description: String,
}

/// One source-of-truth matrix row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SourceOfTruthOut {
    /// The ownership concern.
    pub concern: String,
    /// The master entity this row governs, when it names one.
    pub entity: Option<String>,
    /// The system of record for this concern.
    pub system_of_record: String,
    /// Who consumes the record.
    pub consumer: String,
}

/// `data.crosswalk_get`'s input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct CrosswalkGetIn {
    /// Only this entity's entries, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
    /// Only this record ref's entries, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_id: Option<String>,
    /// Only this external system's entries, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
}

/// `data.crosswalk_get`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CrosswalkGetOut {
    /// The matching crosswalk entries.
    pub entries: Vec<CrosswalkEntryOut>,
}

/// `data.crosswalk_set`'s input.
///
/// Closed (`deny_unknown_fields`): a member the crosswalk does not carry — a copied external
/// `payload`, `row`, `snapshot` — is refused `422 unknown_field` before the handler runs.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CrosswalkSetIn {
    /// The master entity; must be in the master entity register.
    pub entity: String,
    /// The record ref inside the entity.
    pub record_id: String,
    /// The external system (`strata | inference_router | licensing | github | kubernetes`).
    pub system: String,
    /// The external identity (a pinned reference, never a copied row).
    pub external_id: String,
    /// The pinned source of the reference.
    pub source: String,
    /// The deterministic match rule declared for `system`.
    pub match_rule: String,
    /// `pending | approved | rejected`; a new entry must be pending (or omitted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_state: Option<String>,
    /// The approving human; required when `approval_state` is `approved` and never on create.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    /// When the entry was approved (RFC 3339); required with `approved_by` when approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_at: Option<DateTime<Utc>>,
    /// The canonical record ref this entry was merged into; requires an approved entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merged_into: Option<String>,
}

/// One crosswalk entry as the action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CrosswalkEntryOut {
    /// The master entity.
    pub entity: String,
    /// The record ref inside the entity.
    pub record_id: String,
    /// The external system.
    pub system: String,
    /// The external identity.
    pub external_id: String,
    /// The pinned source of the reference.
    pub source: String,
    /// The deterministic match rule that produced it.
    pub match_rule: String,
    /// `pending | approved | rejected`.
    pub approval_state: String,
    /// Who approved the entry, when approved.
    pub approved_by: Option<String>,
    /// When the entry was approved, when approved.
    pub approved_at: Option<String>,
    /// The canonical record ref this entry was merged into, when merged.
    pub merged_into: Option<String>,
}

fn entity_out(row: &MasterEntityRecord) -> MasterEntityOut {
    MasterEntityOut {
        entity: row.entity.clone(),
        family: row.family.clone(),
        record_table: row.record_table.clone(),
        canonical_key: row.canonical_key.clone(),
        natural_key: row.natural_key.clone(),
        system_of_record: row.system_of_record.clone(),
        owner: row.owner.clone(),
        description: row.description.clone(),
    }
}

fn matrix_out(row: &SourceOfTruthRecord) -> SourceOfTruthOut {
    SourceOfTruthOut {
        concern: row.concern.clone(),
        entity: row.entity.clone(),
        system_of_record: row.system_of_record.clone(),
        consumer: row.consumer.clone(),
    }
}

fn crosswalk_out(row: &CrosswalkRecord) -> CrosswalkEntryOut {
    CrosswalkEntryOut {
        entity: row.entity.clone(),
        record_id: row.record_id.clone(),
        system: row.system.clone(),
        external_id: row.external_id.clone(),
        source: row.source.clone(),
        match_rule: row.match_rule.clone(),
        approval_state: row.approval_state.clone(),
        approved_by: row.approved_by.clone(),
        approved_at: row.approved_at.map(|at| at.to_rfc3339()),
        merged_into: row.merged_into.clone(),
    }
}

/// Return the master entity register and the source-of-truth matrix.
#[crate::action(
    name = "data.master_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_master_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<HandlerOutput<MasterDataOut>, ActionError> {
    let entities = store::master_data::list_master_entities_tx(&mut *tx)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    let matrix = store::master_data::list_source_of_truth_tx(&mut *tx)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(MasterDataOut {
        entities: entities.iter().map(entity_out).collect(),
        source_of_truth: matrix.iter().map(matrix_out).collect(),
    }))
}

/// Return the tenant's crosswalk entries in the requested entity, record and system.
#[crate::action(
    name = "data.crosswalk_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_crosswalk_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CrosswalkGetIn,
) -> Result<HandlerOutput<CrosswalkGetOut>, ActionError> {
    let entity = input
        .entity
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let record_id = input
        .record_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let system = input
        .system
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let rows =
        store::master_data::list_crosswalk_tx(&mut *tx, ctx.tenant, entity, record_id, system)
            .await
            .map_err(|error| store_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(CrosswalkGetOut {
        entries: rows.iter().map(crosswalk_out).collect(),
    }))
}

fn required<'a>(field: &'static str, value: &'a str) -> Result<&'a str, ActionError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid(
            field,
            "invalid_value",
            format!("{field} must not be empty"),
        ));
    }
    Ok(trimmed)
}

fn optional_trimmed<'a>(
    field: &'static str,
    value: Option<&'a str>,
) -> Result<Option<&'a str>, ActionError> {
    match value {
        None => Ok(None),
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(invalid(
                    field,
                    "invalid_value",
                    format!("{field} must not be empty when present"),
                ));
            }
            Ok(Some(trimmed))
        }
    }
}

fn crosswalk_error(error: MasterDataStoreError, action: &'static str) -> ActionError {
    match error {
        MasterDataStoreError::UnknownEntity(entity) => invalid(
            "entity",
            "invalid_value",
            format!("master entity {entity:?} is not in the master entity register"),
        ),
        MasterDataStoreError::Invalid { field, detail } => invalid(field, "invalid_value", detail),
        MasterDataStoreError::Database(error) => store_error(error, action),
    }
}

/// Insert or update one tenant-scoped identity crosswalk entry.
///
/// Upserts on `(tenant, entity, record_id, system)`. A new entry is created `pending` with no
/// approval fields or merge; approval or merge is a separate human decision carrying
/// `approved_by` and `approved_at`. A copied payload is refused by the closed input schema.
#[crate::action(
    name = "data.crosswalk_set",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn data_crosswalk_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CrosswalkSetIn,
) -> Result<HandlerOutput<CrosswalkEntryOut>, ActionError> {
    let entity = required("entity", &input.entity)?;
    let record_id = required("record_id", &input.record_id)?;
    let system = required("system", &input.system)?;
    let external_id = required("external_id", &input.external_id)?;
    let source = required("source", &input.source)?;
    let match_rule = required("match_rule", &input.match_rule)?;
    let state = input
        .approval_state
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("pending");
    if !matches!(state, "pending" | "approved" | "rejected") {
        return Err(invalid(
            "approval_state",
            "invalid_value",
            "approval_state must be one of pending, approved or rejected",
        ));
    }
    let approved_by = optional_trimmed("approved_by", input.approved_by.as_deref())?;
    let merged_into = optional_trimmed("merged_into", input.merged_into.as_deref())?;
    let existing =
        store::master_data::get_crosswalk_entry_tx(&mut *tx, ctx.tenant, entity, record_id, system)
            .await
            .map_err(|error| store_error(error, ctx.action))?;
    let human = ctx.actor_kind == "user";
    match existing {
        None => {
            // A create is a deterministic proposal only: it never self-approves and never
            // merges; approval and merge belong to a separate human decision.
            if state != "pending" {
                return Err(invalid(
                    "approval_state",
                    "invalid_value",
                    "a new crosswalk entry is created pending; approval is a separate human \
                     decision",
                ));
            }
            if approved_by.is_some() || input.approved_at.is_some() {
                let field = if approved_by.is_some() {
                    "approved_by"
                } else {
                    "approved_at"
                };
                return Err(invalid(
                    field,
                    "invalid_value",
                    "a new crosswalk entry must not set approved_by or approved_at; approval is \
                     a separate human decision",
                ));
            }
            if merged_into.is_some() || input.merged_into.is_some() {
                return Err(invalid(
                    "merged_into",
                    "invalid_value",
                    "a new crosswalk entry cannot record a merge; a merge requires a recorded \
                     human approval",
                ));
            }
        }
        Some(previous) => {
            // A machine principal may only revise an undecided proposal. Approval, rejection, a
            // merge or touching a decided entry is a human decision.
            let decided = state != "pending"
                || previous.approval_state != "pending"
                || merged_into.is_some()
                || input.merged_into.is_some();
            if decided && !human {
                return Err(ActionError::new(
                    403,
                    "crosswalk_human_approval_required",
                    format!(
                        "{}: approving, rejecting, merging or changing a decided crosswalk \
                         entry is a human decision; a machine principal may only propose a \
                         pending reference",
                        ctx.action
                    ),
                ));
            }
            if state == "approved" {
                if approved_by.is_none() {
                    return Err(invalid(
                        "approved_by",
                        "invalid_value",
                        "an approved crosswalk entry requires approved_by and approved_at",
                    ));
                }
                if input.approved_at.is_none() {
                    return Err(invalid(
                        "approved_at",
                        "invalid_value",
                        "an approved crosswalk entry requires approved_by and approved_at",
                    ));
                }
            } else {
                if approved_by.is_some() || input.approved_at.is_some() {
                    let field = if approved_by.is_some() {
                        "approved_by"
                    } else {
                        "approved_at"
                    };
                    return Err(invalid(
                        field,
                        "invalid_value",
                        "approved_by and approved_at are only recorded when approval_state is \
                         approved",
                    ));
                }
                if merged_into.is_some() || input.merged_into.is_some() {
                    return Err(invalid(
                        "merged_into",
                        "invalid_value",
                        "a merge requires an approved crosswalk entry with a recorded approval",
                    ));
                }
            }
        }
    }
    let row = store::master_data::set_crosswalk_tx(
        &mut *tx,
        ctx.tenant,
        SetCrosswalk {
            entity,
            record_id,
            system,
            external_id,
            source,
            match_rule,
            approval_state: state,
            approved_by: if state == "approved" {
                approved_by
            } else {
                None
            },
            approved_at: if state == "approved" {
                input.approved_at
            } else {
                None
            },
            merged_into: if state == "approved" {
                merged_into
            } else {
                None
            },
        },
    )
    .await
    .map_err(|error| crosswalk_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(crosswalk_out(&row)))
}
