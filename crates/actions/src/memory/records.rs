#![forbid(unsafe_code)]
//! `memory.records_list`, `memory.record_get`, `memory.record_supersede`, `memory.record_exclude`,
//! `memory.record_expire` — the memory-record read model and its append-only lifecycle (except
//! the in-place validity-window update) (conveyor#2671; `docs/design/STUDIO-SPEC.md` § Memory).
//!
//! Reads span both `work_package_memory` and `lesson` with the taxonomy, status, origin, validity
//! and supersession. A correction adds a successor with a reason (the original row stays) and an
//! exclusion adds an append-only row with a required reason (the original stays and recall
//! honours the exclusion).

use chrono::{DateTime, Utc};
use conveyor_domain::memory::{MemoryKind, validate_remember};
use conveyor_store as store;
use conveyor_store::memory::{
    MemoryStoreError, NewMemory, enqueue_consolidation_tx, insert_memory_tx,
};
use conveyor_store::memory_records::{
    MemoryRecordError, MemoryRecordFilter, MemoryRecordRow, exclude_record_tx, expire_record_tx,
    get_record_tx, list_records_tx, successors_of_tx, work_package_record_tx,
};
use conveyor_store::parent::ParentError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::events::{MEMORY_RECORDED, RawEvent, append_raw_event};
use crate::control::invalid;
use crate::invoke::{ActionError, HandlerCtx};
use crate::memory::{meta_or_empty, parse_kind, parse_source, source_from_actor};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// The taxonomies the read model exposes.
pub const TAXONOMIES: [&str; 7] = [
    "observation",
    "claim",
    "verdict",
    "decision",
    "blocker",
    "summary",
    "lesson_candidate",
];

/// The record kinds the read model spans.
pub const RECORD_KINDS: [&str; 2] = ["work_package_memory", "lesson"];

/// The closed lifecycle vocabulary `memory.records_list` filters on: the derived work-package
/// statuses plus the lesson lifecycle states.
const RECORD_STATUSES: &[&str] = &[
    "active",
    "superseded",
    "excluded",
    "expired",
    "not_yet_valid",
    "proposed",
    "reviewed",
    "promoted",
    "rejected",
];

/// One exclusion as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryExclusionOut {
    /// Exclusion row id.
    pub id: Uuid,
    /// `work_package_memory | lesson`.
    pub record_kind: String,
    /// The excluded record.
    pub record_id: Uuid,
    /// The required reason.
    pub reason: String,
    /// The principal that excluded it, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub excluded_by: Option<Uuid>,
    /// When the exclusion was recorded.
    pub excluded_at: DateTime<Utc>,
}

/// The validity period of a record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryValidityOut {
    /// When the record was first recorded.
    pub recorded_at: DateTime<Utc>,
    /// When it became valid.
    pub valid_from: DateTime<Utc>,
    /// When its validity ends, when limited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_until: Option<DateTime<Utc>>,
}

/// The supersession relation of a record.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemorySupersessionOut {
    /// The record this one supersedes, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes_id: Option<Uuid>,
    /// Why this successor superseded the original.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes_reason: Option<String>,
    /// The latest record that supersedes this one, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<Uuid>,
}

/// One memory or lesson record in the read model.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryRecordOut {
    /// Record id.
    pub id: Uuid,
    /// `work_package_memory | lesson`.
    pub record_kind: String,
    /// The taxonomy (`observation | claim | verdict | decision | blocker | summary |
    /// lesson_candidate`).
    pub taxonomy: String,
    /// The lifecycle status.
    pub status: String,
    /// The text (memory body or lesson statement).
    pub body: String,
    /// Structured provenance (card, run, capability, actor/source).
    pub origin: Value,
    /// Validity period.
    pub validity: MemoryValidityOut,
    /// Supersession relation.
    pub supersession: MemorySupersessionOut,
    /// The latest exclusion, when excluded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclusion: Option<MemoryExclusionOut>,
    /// The card, when a work-package memory row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The project, when a work-package memory row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The run, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The capability, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
    /// The raw memory kind, when a work-package memory row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The raw source/actor kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The lesson evidence refs, when a lesson.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Value>,
    /// Stored metadata.
    pub meta: Value,
    /// The lesson version, when a lesson.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// When recorded.
    pub created_at: DateTime<Utc>,
    /// When last changed.
    pub updated_at: DateTime<Utc>,
}

fn exclusion_out(row: store::memory_records::ExclusionRow) -> MemoryExclusionOut {
    MemoryExclusionOut {
        id: row.id,
        record_kind: row.record_kind,
        record_id: row.record_id,
        reason: row.reason,
        excluded_by: row.excluded_by,
        excluded_at: row.excluded_at,
    }
}

fn record_out(row: MemoryRecordRow) -> MemoryRecordOut {
    MemoryRecordOut {
        id: row.id,
        record_kind: row.record_kind,
        taxonomy: row.taxonomy,
        status: row.status,
        body: row.body,
        origin: row.origin,
        validity: MemoryValidityOut {
            recorded_at: row.created_at,
            valid_from: row.valid_from,
            valid_until: row.valid_until,
        },
        supersession: MemorySupersessionOut {
            supersedes_id: row.supersedes_id,
            supersedes_reason: row.supersedes_reason,
            superseded_by: row.superseded_by,
        },
        exclusion: row.exclusion.map(exclusion_out),
        card_id: row.card_id,
        project_id: row.project_id,
        run_id: row.run_id,
        capability_id: row.capability_id,
        kind: row.kind,
        source: row.source,
        evidence: row.evidence,
        meta: row.meta,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn record_error(error: MemoryRecordError, action: &str) -> ActionError {
    match error {
        MemoryRecordError::NotFound(_) => ActionError::resource_not_found("such memory record"),
        MemoryRecordError::NotAWorkPackageRecord(id) => ActionError::new(
            422,
            "invalid_input",
            format!(
                "{action}: record {id} is a lesson; lessons use the lesson lifecycle, not \
                 work-package memory supersession"
            ),
        ),
        MemoryRecordError::DerivedDigest(id) => ActionError::new(
            422,
            "invalid_input",
            format!(
                "{action}: record {id} is a derived digest; digest rows are rebuilt, not expired"
            ),
        ),
        MemoryRecordError::InvalidValidityWindow(_) => invalid(
            "valid_from",
            "invalid_value",
            "valid_from must be before valid_until",
        ),
        MemoryRecordError::Database(error) => {
            tracing::error!(%error, action, "memory record store failed");
            ActionError::internal()
        }
    }
}

fn memory_error(error: MemoryStoreError, action: &str) -> ActionError {
    match error {
        MemoryStoreError::NotFound => ActionError::resource_not_found("such memory row"),
        MemoryStoreError::SupersedesOtherCard => ActionError::new(
            422,
            "invalid_input",
            format!("{action}: a memory row can only supersede a row of the same card"),
        ),
        MemoryStoreError::Parent(ParentError::NotFound { .. }) => {
            ActionError::resource_not_found("such card or capability")
        }
        other @ (MemoryStoreError::RunNotFound(_)
        | MemoryStoreError::RunOtherCard { .. }
        | MemoryStoreError::RunOtherProject { .. }
        | MemoryStoreError::ClientKeyBlank
        | MemoryStoreError::ClientKeyTaken(_)
        | MemoryStoreError::SupersedesDigest) => {
            ActionError::new(422, "invalid_input", format!("{action}: {other}"))
        }
        MemoryStoreError::Database(error) => {
            tracing::error!(%error, action, "memory record write failed");
            ActionError::internal()
        }
        other => ActionError::new(500, "internal", format!("{action}: {other}")),
    }
}

/// Enqueue a digest rebuild for the card from one lifecycle trigger row. The job is keyed by
/// the trigger row id so a new event arriving mid-flight is not swallowed.
async fn enqueue_digest_rebuild_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    trigger_id: Uuid,
    run_id: Option<Uuid>,
    action: &str,
) -> Result<Option<Uuid>, ActionError> {
    enqueue_consolidation_tx(tx, ctx.tenant, card_id, trigger_id, run_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "memory digest rebuild enqueue failed");
            ActionError::internal()
        })
}

/// `memory.records_list`'s input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct MemoryRecordsListIn {
    /// Restrict to one card's work-package records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// `work_package_memory | lesson`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_kind: Option<String>,
    /// The taxonomy filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taxonomy: Option<String>,
    /// The status filter: one of `active | superseded | excluded | expired | not_yet_valid |
    /// proposed | reviewed | promoted | rejected`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Whether excluded records are returned (default true, with their exclusion detail).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_excluded: Option<bool>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `memory.record_get`'s input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MemoryRecordGetIn {
    /// The record id.
    pub record_id: Uuid,
}

/// `memory.record_get`'s output: the record, its successor(s) and its exclusion reason.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryRecordGetOut {
    /// The requested record (original retained, never rewritten).
    pub record: MemoryRecordOut,
    /// The latest successor, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successor: Option<MemoryRecordOut>,
    /// Every direct successor, newest first.
    pub successors: Vec<MemoryRecordOut>,
    /// The latest exclusion reason, when excluded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclusion_reason: Option<String>,
    /// The latest exclusion, when excluded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclusion: Option<MemoryExclusionOut>,
}

/// `memory.record_supersede`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryRecordSupersedeIn {
    /// The record being corrected.
    pub record_id: Uuid,
    /// The successor's text.
    pub body: String,
    /// Why the successor is added (required).
    pub reason: String,
    /// `fact | attempt | decision | blocker` (default: the original's kind).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// `agent | human | system` (default: the caller's actor kind).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Free structured detail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `memory.record_exclude`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryRecordExcludeIn {
    /// The record to exclude from recall.
    pub record_id: Uuid,
    /// Why the record is excluded (required; history is kept).
    pub reason: String,
}

/// `memory.record_expire`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MemoryRecordExpireIn {
    /// The work-package memory record whose validity window is being updated.
    pub record_id: Uuid,
    /// When its validity ends (exclusive: the window is `[valid_from, valid_until)`; a past
    /// `valid_until` relative to the caller clock = expired).
    pub valid_until: DateTime<Utc>,
    /// When its validity starts, when being adjusted too; must be before `valid_until`.
    ///
    /// When omitted the stored `valid_from` is kept; on a row that has no stored validity window
    /// yet, a first retroactive expiry (a `valid_until` already in the past) sets the persisted
    /// `valid_from` to `valid_until` so the persisted window is never inverted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<DateTime<Utc>>,
    /// Why the validity window is updated (required; history is kept).
    pub reason: String,
}

/// List memory and lesson records.
#[crate::action(
    name = "memory.records_list",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn memory_records_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MemoryRecordsListIn,
) -> Result<Page<MemoryRecordOut>, ActionError> {
    const ACTION: &str = "memory.records_list";
    if let Some(kind) = input.record_kind.as_deref()
        && !RECORD_KINDS.contains(&kind)
    {
        return Err(invalid(
            "record_kind",
            "invalid_value",
            format!("{kind:?} is not one of {}", RECORD_KINDS.join(", ")),
        ));
    }
    if let Some(taxonomy) = input.taxonomy.as_deref()
        && !TAXONOMIES.contains(&taxonomy)
    {
        return Err(invalid(
            "taxonomy",
            "invalid_value",
            format!("{taxonomy:?} is not one of {}", TAXONOMIES.join(", ")),
        ));
    }
    if let Some(status) = input.status.as_deref()
        && !RECORD_STATUSES.contains(&status)
    {
        return Err(invalid(
            "status",
            "invalid_value",
            format!("{status:?} is not one of {}", RECORD_STATUSES.join(", ")),
        ));
    }
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let filter = MemoryRecordFilter {
        card_id: input.card_id,
        record_kind: input.record_kind,
        taxonomy: input.taxonomy,
        status: input.status,
        include_excluded: input.include_excluded.unwrap_or(true),
    };
    let mut rows = list_records_tx(&mut *tx, ctx.tenant, &filter, cursor, limit + 1)
        .await
        .map_err(|error| {
            tracing::error!(%error, ACTION, "list memory records");
            ActionError::internal()
        })?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(record_out).collect(),
        next_cursor,
    })
}

/// Read one memory or lesson record with its successor and exclusion.
#[crate::action(
    name = "memory.record_get",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn memory_record_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MemoryRecordGetIn,
) -> Result<HandlerOutput<MemoryRecordGetOut>, ActionError> {
    const ACTION: &str = "memory.record_get";
    let row = get_record_tx(&mut *tx, ctx.tenant, input.record_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, ACTION, "read memory record");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such memory record"))?;
    let record = record_out(row);
    let successors: Vec<MemoryRecordOut> = if record.record_kind == "work_package_memory" {
        successors_of_tx(&mut *tx, ctx.tenant, input.record_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, ACTION, "read memory record successors");
                ActionError::internal()
            })?
            .into_iter()
            .map(record_out)
            .collect()
    } else {
        Vec::new()
    };
    let successor = successors.first().cloned();
    let exclusion_reason = record.exclusion.as_ref().map(|item| item.reason.clone());
    let exclusion = record.exclusion.clone();
    Ok(HandlerOutput::ok(MemoryRecordGetOut {
        record,
        successor,
        successors,
        exclusion_reason,
        exclusion,
    }))
}

/// Add a successor record with a reason; the original row stays unchanged.
#[crate::action(
    name = "memory.record_supersede",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 15000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn memory_record_supersede(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MemoryRecordSupersedeIn,
) -> Result<HandlerOutput<MemoryRecordOut>, ActionError> {
    const ACTION: &str = "memory.record_supersede";
    if input.reason.trim().is_empty() {
        return Err(invalid(
            "reason",
            "invalid_value",
            "a successor needs a non-blank reason",
        ));
    }
    let original = work_package_record_tx(&mut *tx, ctx.tenant, input.record_id)
        .await
        .map_err(|error| record_error(error, ACTION))?;
    if original.kind.as_deref() == Some("digest") {
        return Err(ActionError::new(
            422,
            "invalid_input",
            format!(
                "{ACTION}: record {} is a derived digest; digest rows are rebuilt, not superseded",
                input.record_id
            ),
        ));
    }
    let default_kind = original
        .kind
        .as_deref()
        .and_then(MemoryKind::parse)
        .unwrap_or(MemoryKind::Fact);
    let kind = parse_kind(input.kind.as_deref())
        .map_err(|detail| ActionError::new(422, "invalid_input", format!("{ACTION}: {detail}")))?
        .unwrap_or(default_kind);
    let source = parse_source(input.source.as_deref())
        .map_err(|detail| ActionError::new(422, "invalid_input", format!("{ACTION}: {detail}")))?
        .unwrap_or_else(|| source_from_actor(&ctx.actor_kind));
    validate_remember(kind, source, &input.body)
        .map_err(|error| ActionError::new(422, "invalid_input", format!("{ACTION}: {error}")))?;
    let card_id = original.card_id.ok_or_else(ActionError::internal)?;
    let meta = meta_or_empty(input.meta)
        .map_err(|detail| ActionError::new(422, "invalid_input", format!("{ACTION}: {detail}")))?;
    let inserted = insert_memory_tx(
        &mut *tx,
        ctx.tenant,
        &NewMemory {
            card_id,
            run_id: original.run_id,
            capability_id: original.capability_id,
            kind,
            source,
            body: &input.body,
            supersedes_id: Some(input.record_id),
            supersedes_reason: Some(input.reason.trim()),
            meta,
            client_key: None,
        },
    )
    .await
    .map_err(|error| memory_error(error, ACTION))?;
    let inserted_id = inserted.id;
    let _ = enqueue_digest_rebuild_tx(
        &mut *tx,
        &ctx,
        card_id,
        inserted_id,
        original.run_id,
        ACTION,
    )
    .await?;
    let kind_label = inserted.kind.as_str().to_owned();
    let source_label = inserted.source.as_str().to_owned();
    let data =
        serde_json::to_value(crate::memory::MemoryOut::from(inserted)).unwrap_or(Value::Null);
    append_raw_event(
        &mut *tx,
        &ctx,
        &RawEvent {
            topic: format!("card:{card_id}"),
            board_id: None,
            aggregate_type: "work_package_memory",
            aggregate_id: inserted_id,
            event_type: MEMORY_RECORDED,
            payload: json!({
                "memory_id": inserted_id,
                "card_id": card_id,
                "kind": kind_label,
                "source": source_label,
                "supersedes_id": input.record_id,
                "reason": input.reason.trim(),
            }),
            data,
            prev_data: Value::Null,
        },
    )
    .await?;
    let view = get_record_tx(&mut *tx, ctx.tenant, inserted_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, ACTION, "read the successor record");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    Ok(HandlerOutput::created(record_out(view)))
}

/// Exclude a record from recall with a required reason; the record and history stay.
#[crate::action(
    name = "memory.record_exclude",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 15000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn memory_record_exclude(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MemoryRecordExcludeIn,
) -> Result<HandlerOutput<MemoryExclusionOut>, ActionError> {
    const ACTION: &str = "memory.record_exclude";
    if input.reason.trim().is_empty() {
        return Err(invalid(
            "reason",
            "invalid_value",
            "an exclusion needs a non-blank reason",
        ));
    }
    let excluded_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    let row = exclude_record_tx(
        &mut *tx,
        ctx.tenant,
        input.record_id,
        &input.reason,
        excluded_by,
    )
    .await
    .map_err(|error| record_error(error, ACTION))?;
    if row.record_kind == "work_package_memory"
        && let Some(record) = get_record_tx(&mut *tx, ctx.tenant, row.record_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, ACTION, "read the excluded record for rebuild");
                ActionError::internal()
            })?
        && let Some(card_id) = record.card_id
    {
        let _ = enqueue_digest_rebuild_tx(&mut *tx, &ctx, card_id, row.id, record.run_id, ACTION)
            .await?;
    }
    Ok(HandlerOutput::created(exclusion_out(row)))
}

/// Update a record's validity window; the body and supersession history stay untouched.
#[crate::action(
    name = "memory.record_expire",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = false,
    timeout_ms = 15000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn memory_record_expire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MemoryRecordExpireIn,
) -> Result<HandlerOutput<MemoryRecordOut>, ActionError> {
    const ACTION: &str = "memory.record_expire";
    if input.reason.trim().is_empty() {
        return Err(invalid(
            "reason",
            "invalid_value",
            "an expiry needs a non-blank reason",
        ));
    }
    if let Some(from) = input.valid_from
        && from >= input.valid_until
    {
        return Err(invalid(
            "valid_from",
            "invalid_value",
            "valid_from must be before valid_until",
        ));
    }
    let original = work_package_record_tx(&mut *tx, ctx.tenant, input.record_id)
        .await
        .map_err(|error| record_error(error, ACTION))?;
    if original.kind.as_deref() == Some("digest") {
        return Err(ActionError::new(
            422,
            "invalid_input",
            format!(
                "{ACTION}: record {} is a derived digest; digest rows are rebuilt, not expired",
                input.record_id
            ),
        ));
    }
    let updated = expire_record_tx(
        &mut *tx,
        ctx.tenant,
        input.record_id,
        input.valid_until,
        input.valid_from,
        &input.reason,
    )
    .await
    .map_err(|error| record_error(error, ACTION))?;
    let card_id = updated.card_id;
    let resulting_valid_from = updated.valid_from;
    if let Some(card_id) = card_id {
        let enqueued =
            enqueue_digest_rebuild_tx(&mut *tx, &ctx, card_id, updated.id, updated.run_id, ACTION)
                .await?;
        if enqueued.is_none() {
            // Another job already holds this row-id key — a second memory.record_expire on the
            // same record while the first trigger is pending: give this event its own trigger
            // identity rather than swallow it.
            let _ = enqueue_digest_rebuild_tx(
                &mut *tx,
                &ctx,
                card_id,
                Uuid::now_v7(),
                updated.run_id,
                ACTION,
            )
            .await?;
        }
    }
    let view = record_out(updated);
    let data = serde_json::to_value(&view).unwrap_or(Value::Null);
    append_raw_event(
        &mut *tx,
        &ctx,
        &RawEvent {
            topic: card_id
                .map(|card_id| format!("card:{card_id}"))
                .unwrap_or_else(|| format!("memory:{}", input.record_id)),
            board_id: None,
            aggregate_type: "work_package_memory",
            aggregate_id: input.record_id,
            event_type: MEMORY_RECORDED,
            payload: json!({
                "action": ACTION,
                "memory_id": input.record_id,
                "card_id": card_id,
                "valid_from": resulting_valid_from,
                "valid_until": input.valid_until,
                "reason": input.reason.trim(),
            }),
            data,
            prev_data: Value::Null,
        },
    )
    .await?;
    Ok(HandlerOutput::ok(view))
}
