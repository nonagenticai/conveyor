#![forbid(unsafe_code)]
//! S15's work-package memory actions and the memory-record lifecycle.
//!
//! [`remember`] writes a new hot row; [`records`] serves the read model and the curation
//! lifecycle — `memory.records_list`, `memory.record_get`, `memory.record_supersede` (append a
//! successor), `memory.record_exclude` (append an exclusion) and `memory.record_expire` (update a
//! work-package row's validity window). [`digest_rebuild`] rebuilds the derived digest (dry run,
//! then explicit confirmation); it and the `memory.consolidate` job (`apps/server/src/
//! memory_consolidate.rs`) append a `kind='digest'` row superseding the previous digest, so
//! consolidation runs as a job, not as an action. [`recall`] returns the hot rows (the record)
//! first, then the semantic digest hits derived from them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use chrono::{DateTime, Utc};
use conveyor_domain::memory::{MemoryKind, MemorySource};
use conveyor_store::memory::MemoryRecord;

pub mod digest_rebuild;
pub mod recall;
pub mod records;
pub mod remember;
pub mod store;

/// One memory row as an action returns it. Never carries a digest body: that is read from strata.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryOut {
    /// The row id.
    pub id: Uuid,
    /// The work package.
    pub card_id: Uuid,
    /// The run that learned it, when any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The capability the run executed under, when any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
    /// `fact | attempt | decision | blocker | digest`.
    pub kind: String,
    /// `agent | human | system`.
    pub source: String,
    /// The text.
    pub body: String,
    /// The free-form structured detail the row was written with.
    pub meta: Value,
    /// The row this one supersedes, when any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supersedes_id: Option<Uuid>,
    /// When a consolidation covered it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consolidated_at: Option<DateTime<Utc>>,
    /// When it was written.
    pub created_at: DateTime<Utc>,
}

impl From<MemoryRecord> for MemoryOut {
    fn from(record: MemoryRecord) -> Self {
        Self {
            id: record.id,
            card_id: record.card_id,
            run_id: record.run_id,
            capability_id: record.capability_id,
            kind: record.kind.as_str().to_owned(),
            source: record.source.as_str().to_owned(),
            body: record.body,
            meta: record.meta,
            supersedes_id: record.supersedes_id,
            consolidated_at: record.consolidated_at,
            created_at: record.created_at,
        }
    }
}

/// The source a row records when the caller names none: the principal's kind, not a guess.
pub fn source_from_actor(actor_kind: &str) -> MemorySource {
    match actor_kind {
        "agent" => MemorySource::Agent,
        "service" => MemorySource::System,
        _ => MemorySource::Human,
    }
}

/// Parse an explicitly supplied kind. `None` is the caller's default, handled by the action.
pub fn parse_kind(value: Option<&str>) -> Result<Option<MemoryKind>, String> {
    value
        .map(|text| {
            MemoryKind::parse(text).ok_or_else(|| {
                format!("unknown memory kind {text:?}; expected fact|attempt|decision|blocker")
            })
        })
        .transpose()
}

/// Parse an explicitly supplied source.
pub fn parse_source(value: Option<&str>) -> Result<Option<MemorySource>, String> {
    value
        .map(|text| {
            MemorySource::parse(text).ok_or_else(|| {
                format!("unknown memory source {text:?}; expected agent|human|system")
            })
        })
        .transpose()
}

/// A free-form metadata object, or `{}`. Explicit null is treated as absent (`{}`); a non-null
/// non-object value (an array, string, number or bool) is refused rather than silently dropped.
pub fn meta_or_empty(meta: Option<Value>) -> Result<Value, String> {
    match meta {
        None => Ok(Value::Object(serde_json::Map::new())),
        Some(value) if value.is_object() => Ok(value),
        Some(_) => Err("meta must be a JSON object".to_owned()),
    }
}
