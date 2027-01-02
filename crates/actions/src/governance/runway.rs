#![forbid(unsafe_code)]
//! `nonfunctional_requirements.*` — SAFe 6.0's architectural runway (#1595 P9; SPEC_V2 §8.2
//! D79, proposed).
//!
//! A non-functional requirement is a measurable quality constraint on exactly one scope — a
//! programme, a project or a feature (an enabler is a feature with `enabler_kind` set). The
//! quality attribute is ISO/IEC 25010; target and measurement are required. An enabler traces
//! to the architecture artefacts it builds through the existing `trace_links.create` edge,
//! whose vocabulary now admits the `feature` and `architecture_artifact` ends.
//!
//! The family has no delete: an NFR is retired. Every mutation emits one
//! `nonfunctional_requirement.changed` outbox row through [`emit_nfr_event`] in the same
//! transaction; reads emit nothing. Every update is `If-Match`-guarded.

use conveyor_store as store;
use conveyor_store::runway::{
    NFR_STATUSES, NewNonfunctionalRequirementRow, NonfunctionalRequirementFilter,
    NonfunctionalRequirementPatch, NonfunctionalRequirementRecord, QUALITY_ATTRIBUTES,
    RunwayStoreError, create_nonfunctional_requirement_tx, get_nonfunctional_requirement_tx,
    list_nonfunctional_requirements_tx, update_nonfunctional_requirement_tx,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, NonfunctionalRequirementCreateIn, NonfunctionalRequirementListIn,
    NonfunctionalRequirementOut, NonfunctionalRequirementUpdateIn, Page, etag_of, invalid,
    require_precondition_with, store_error,
};

/// The one event type every NFR mutation emits.
const NONFUNCTIONAL_REQUIREMENT_CHANGED: &str = "nonfunctional_requirement.changed";

/// The row's `version` as the `i64` an output document carries.
fn version_i64(version: conveyor_domain::Version) -> i64 {
    i64::try_from(version.get()).unwrap_or(i64::MAX)
}

/// A trimmed optional string: absent stays absent, blank becomes absent.
fn trimmed(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// An NFR store failure as the status the caller can act on.
fn runway_error(error: RunwayStoreError, action: &str) -> ActionError {
    match error {
        RunwayStoreError::NotFound(what) => ActionError::resource_not_found(what),
        RunwayStoreError::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the row is at version {}, not the version the caller supplied",
            current.get()
        )),
        RunwayStoreError::Database(error) => store_error(error, action),
    }
}

/// One non-functional requirement as this family returns it.
fn nfr_out(record: &NonfunctionalRequirementRecord) -> NonfunctionalRequirementOut {
    NonfunctionalRequirementOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.map(|id| id.to_string()),
        project_id: record.project_id.map(|id| id.to_string()),
        feature_id: record.feature_id.map(|id| id.to_string()),
        key: record.key.clone(),
        name: record.name.clone(),
        description: record.description.clone(),
        quality_attribute: record.quality_attribute.clone(),
        target: record.target.clone(),
        measurement: record.measurement.clone(),
        status: record.status.clone(),
        meta: record.meta.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The representation a `412` carries.
fn nfr_json(record: &NonfunctionalRequirementRecord) -> Value {
    serde_json::to_value(nfr_out(record)).unwrap_or(Value::Null)
}

/// Read one non-functional requirement or `404`.
async fn read_nfr(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
) -> Result<NonfunctionalRequirementRecord, ActionError> {
    get_nonfunctional_requirement_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| runway_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such non-functional requirement"))
}

/// Refuse a quality attribute outside the ISO/IEC 25010 vocabulary, naming the field.
fn check_attribute(value: &str) -> Result<(), ActionError> {
    if QUALITY_ATTRIBUTES.contains(&value) {
        return Ok(());
    }
    Err(invalid(
        "quality_attribute",
        "invalid_value",
        format!(
            "{value:?} is not a quality attribute; expected one of {}",
            QUALITY_ATTRIBUTES.join(", ")
        ),
    ))
}

/// Refuse a status outside `proposed | accepted | retired`, naming the field.
fn check_status(value: &str) -> Result<(), ActionError> {
    if NFR_STATUSES.contains(&value) {
        return Ok(());
    }
    Err(invalid(
        "status",
        "invalid_value",
        format!(
            "{value:?} is not a status; expected one of {}",
            NFR_STATUSES.join(", ")
        ),
    ))
}

/// Append one `nonfunctional_requirement.changed` row in the caller's transaction.
async fn emit_nfr_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    op: &'static str,
) -> Result<(), ActionError> {
    let row = store::NewEvent {
        topic: format!("nonfunctional_requirement:{id}"),
        event_type: NONFUNCTIONAL_REQUIREMENT_CHANGED.to_owned(),
        aggregate_type: "nonfunctional_requirement".to_owned(),
        aggregate_id: id,
        payload: serde_json::json!({
            "entity": "nonfunctional_requirement",
            "id": id,
            "op": op,
        }),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *conn, ctx.tenant, &row)
        .await
        .map_err(|error| {
            tracing::error!(
                %error,
                op,
                action = ctx.action,
                "append the nonfunctional_requirement.changed event"
            );
            ActionError::internal()
        })?;
    Ok(())
}

/// Create a non-functional requirement on exactly one scope.
#[crate::action(
    name = "nonfunctional_requirements.create",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn nonfunctional_requirements_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: NonfunctionalRequirementCreateIn,
) -> Result<HandlerOutput<NonfunctionalRequirementOut>, ActionError> {
    let action = ctx.action;
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "must not be empty"));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let target = input.target.trim();
    if target.is_empty() {
        return Err(invalid("target", "required", "must not be empty"));
    }
    let measurement = input.measurement.trim();
    if measurement.is_empty() {
        return Err(invalid("measurement", "required", "must not be empty"));
    }
    check_attribute(&input.quality_attribute)?;
    let status = trimmed(input.status);
    if let Some(status) = status.as_deref() {
        check_status(status)?;
    }
    let scopes = [input.programme_id, input.project_id, input.feature_id]
        .iter()
        .filter(|scope| scope.is_some())
        .count();
    if scopes != 1 {
        return Err(invalid(
            "scope",
            "required",
            "name exactly one of programme_id, project_id or feature_id",
        ));
    }
    let record = create_nonfunctional_requirement_tx(
        &mut *tx,
        ctx.tenant,
        &NewNonfunctionalRequirementRow {
            programme_id: input.programme_id,
            project_id: input.project_id,
            feature_id: input.feature_id,
            key: key.to_owned(),
            name: name.to_owned(),
            description: input.description.unwrap_or_default(),
            quality_attribute: input.quality_attribute,
            target: target.to_owned(),
            measurement: measurement.to_owned(),
            status,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| runway_error(error, action))?;
    emit_nfr_event(&mut *tx, &ctx, record.id, "created").await?;

    Ok(HandlerOutput::created(nfr_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Read one non-functional requirement.
#[crate::action(
    name = "nonfunctional_requirements.get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn nonfunctional_requirements_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<NonfunctionalRequirementOut>, ActionError> {
    let record = read_nfr(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(nfr_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit a non-functional requirement; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "nonfunctional_requirements.update",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn nonfunctional_requirements_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: NonfunctionalRequirementUpdateIn,
) -> Result<HandlerOutput<NonfunctionalRequirementOut>, ActionError> {
    let action = ctx.action;
    let before = read_nfr(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, nfr_json(&before))?;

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
    let target = match input.target {
        Some(target) => {
            let target = target.trim();
            if target.is_empty() {
                return Err(invalid("target", "required", "must not be empty"));
            }
            Some(target.to_owned())
        }
        None => None,
    };
    let measurement = match input.measurement {
        Some(measurement) => {
            let measurement = measurement.trim();
            if measurement.is_empty() {
                return Err(invalid("measurement", "required", "must not be empty"));
            }
            Some(measurement.to_owned())
        }
        None => None,
    };
    if let Some(attribute) = input.quality_attribute.as_deref() {
        check_attribute(attribute)?;
    }
    let status = trimmed(input.status);
    if let Some(status) = status.as_deref() {
        check_status(status)?;
    }
    let patch = NonfunctionalRequirementPatch {
        name,
        description: input.description,
        quality_attribute: input.quality_attribute,
        target,
        measurement,
        status,
        meta: input.meta,
    };

    let after =
        match update_nonfunctional_requirement_tx(&mut *tx, ctx.tenant, input.id, expected, &patch)
            .await
        {
            Ok(record) => record,
            Err(RunwayStoreError::VersionMismatch { current }) => {
                return match get_nonfunctional_requirement_tx(&mut *tx, ctx.tenant, input.id)
                    .await
                    .map_err(|error| runway_error(error, action))?
                {
                    Some(latest) => Err(ActionError::precondition_with(
                        nfr_json(&latest),
                        format!(
                            "{action}: the non-functional requirement is at version {}, not the \
                             version the caller supplied",
                            current.get()
                        ),
                    )),
                    None => Err(ActionError::resource_not_found(
                        "such non-functional requirement",
                    )),
                };
            }
            Err(error) => return Err(runway_error(error, action)),
        };
    emit_nfr_event(&mut *tx, &ctx, after.id, "updated").await?;

    Ok(HandlerOutput::ok(nfr_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// Every non-functional requirement of the tenant, narrowed by the predicates.
#[crate::action(
    name = "nonfunctional_requirements.list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn nonfunctional_requirements_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: NonfunctionalRequirementListIn,
) -> Result<Page<NonfunctionalRequirementOut>, ActionError> {
    let filter = NonfunctionalRequirementFilter {
        programme_id: input.programme_id,
        project_id: input.project_id,
        feature_id: input.feature_id,
        quality_attribute: input.quality_attribute,
        status: input.status,
    };
    let records = list_nonfunctional_requirements_tx(&mut *tx, ctx.tenant, &filter)
        .await
        .map_err(|error| runway_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(nfr_out).collect(),
        next_cursor: None,
    })
}
