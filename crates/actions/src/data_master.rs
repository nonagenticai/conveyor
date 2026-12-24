#![forbid(unsafe_code)]
//! The master-data read family: `data.master_list` and `data.crosswalk_get` (conveyor#2784,
//! C2/H2-D1/H2-D2; the served surface #2796 reads).
//!
//! The register and source-of-truth matrix are global reference rows seeded by migration 0187;
//! the crosswalk is tenant-scoped with FORCE RLS and returns each entry's pinned source,
//! deterministic match rule and approval state. Both actions are reads and emit no events.

use conveyor_store as store;
use conveyor_store::master_data::{CrosswalkRecord, MasterEntityRecord, SourceOfTruthRecord};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::control::store_error;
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
