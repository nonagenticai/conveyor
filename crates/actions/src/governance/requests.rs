#![forbid(unsafe_code)]
//! `project_requests.*` — the CP→conveyor intake (S07 §5.4).
//!
//! Create is idempotent on `(tenant, external_ref)`: a re-post of a `draft` or `rejected`
//! request absorbs the new body in place (a rejected one re-opens as `draft`), while a
//! re-post of a `promoted` request is a `409` naming the project it became — the bridge must
//! learn that the request it is replaying already shipped.
//!
//! `promote` creates the target (a project or a programme, per `scope_kind`; NULL defaults to
//! `project`) in the **same transaction**, through the store's `promote_project_request_tx`
//! or `promote_project_request_to_programme_tx`, never by re-calling `projects.create` or
//! `programmes.create` (S07 §5.7; D91). The promotion therefore cannot half-succeed: either
//! the scope and the request's `status='promoted'`/`scope_kind`/`scope_id` (and `project_id`
//! for a project) commit together, or neither does.
//!
//! **Intake lifecycle (D91).** `approve` requires a non-blank objective, non-empty outputs,
//! size/complexity/autonomy and `stage = 'proposed'`, and sets `status = 'approved'` /
//! `stage = 'accepted'`; `reject` sets `status = 'rejected'` / `stage = 'declined'`. Only
//! `draft`/`rejected` requests are editable: `update` refuses every other stored status with
//! `409 request_not_editable` before the version comparison. A clarification question is a
//! `kind = 'project_request.clarify'` approval (see
//! `conveyor_store::project_request::ensure_project_request_clarification_tx`); at most one is
//! pending per request.
//!
//! Every mutation writes exactly one `project_request.<verb>` event on
//! `project_request:<id>` in that same transaction (CONTRACT §7), so a committed change is
//! always announced and a rolled-back one never is.

use conveyor_domain::{CatalogueKind, Code, TenantId};
use conveyor_store as store;
use conveyor_store::portfolio::NewProgrammeRow;
use conveyor_store::project::NewProject;
use conveyor_store::project_request::{
    ClarificationOpenError, DEFAULT_SCOPE_KIND, NewProjectRequest, ProjectRequestRecord,
    ProjectRequestStoreError, ProjectRequestUpdate, SCOPE_KINDS,
};
use conveyor_store::type_question::Subject;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::board::events::{RawEvent, append_raw_event};
use crate::control::approval_error;
use crate::control::approvals::approval_out;
use crate::control::views::ApprovalOut;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};
use crate::type_question;

use super::{
    IdIn, Page, ProjectRequestCreateIn, ProjectRequestListIn, ProjectRequestMappingIn,
    ProjectRequestMappingOut, ProjectRequestOut, ProjectRequestRejectIn, ProjectRequestUpdateIn,
    etag_of, invalid, parent_error, require_precondition_with, store_error,
};

/// One project request as every request action returns it.
fn project_request_out(record: &ProjectRequestRecord) -> ProjectRequestOut {
    ProjectRequestOut {
        id: record.id.to_string(),
        external_ref: record.external_ref.clone(),
        external_origin: record.external_origin.clone(),
        payload: record.payload.clone(),
        status: record.status.clone(),
        project_id: record.project_id.map(|id| id.to_string()),
        repository_url: record.repository_url.clone(),
        conversation_id: record.conversation_id.map(|id| id.to_string()),
        requested_by: record.requested_by.map(|id| id.to_string()),
        objective: record.objective.clone(),
        size_estimate: record.size_estimate.clone(),
        complexity: record.complexity.clone(),
        autonomy: record.autonomy.clone(),
        outputs: record.outputs.clone(),
        stage: record.stage.clone(),
        scope_kind: record.scope_kind.clone(),
        scope_id: record.scope_id.map(|id| id.to_string()),
        version: i64::try_from(record.version.get()).unwrap_or(i64::MAX),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// The representation a `412` hands back, so the caller re-reads without a second GET.
fn request_json(record: &ProjectRequestRecord) -> Value {
    serde_json::to_value(project_request_out(record)).unwrap_or(Value::Null)
}

/// A project failure as the status the caller can act on.
fn project_error(error: store::project::ProjectStoreError, action: &str) -> ActionError {
    match error {
        store::project::ProjectStoreError::Parent(parent) => parent_error(parent, action),
        store::project::ProjectStoreError::KeyExhausted { .. } => ActionError::new(
            409,
            "conflict",
            "every derived key for this title is taken; supply an explicit `key`",
        ),
        store::project::ProjectStoreError::NotFound => ActionError::resource_not_found("project"),
        store::project::ProjectStoreError::VersionMismatch { current } => {
            ActionError::precondition(format!(
                "{action}: the project is at version {}, not the version the caller supplied",
                current.get()
            ))
        }
        store::project::ProjectStoreError::PortfolioMismatch {
            explicit,
            programme,
        } => invalid(
            "portfolio_id",
            "invalid_value",
            format!("portfolio {explicit} is not the programme's portfolio {programme}"),
        ),
        store::project::ProjectStoreError::Portfolio(error) => {
            crate::portfolio::portfolio_error(error, action)
        }
        store::project::ProjectStoreError::TrancheWithoutProgramme => invalid(
            "tranche_id",
            "invalid_value",
            "a tranche belongs to a programme; name the programme too",
        ),
        store::project::ProjectStoreError::TrancheNotInProgramme { .. } => invalid(
            "tranche_id",
            "invalid_value",
            "the tranche is not a tranche of the named programme",
        ),
        store::project::ProjectStoreError::ParentCycle => ActionError::new(
            409,
            "parent_cycle",
            "the parent assignment would form a cycle among projects",
        ),
        store::project::ProjectStoreError::ChildSetMismatch(detail) => {
            invalid("child_ids", "invalid_value", detail)
        }
        store::project::ProjectStoreError::Database(error) => store_error(error, action),
    }
}

/// A project-request store failure as the status the caller can act on.
///
/// A request that already shipped is a `409` naming the project, a status that refuses the
/// transition is a `409` naming both statuses, and only a database refusal is a `500`.
fn request_error(error: ProjectRequestStoreError, action: &str) -> ActionError {
    match error {
        ProjectRequestStoreError::NotFound => ActionError::resource_not_found("project request"),
        ProjectRequestStoreError::Promoted { scope, .. } => ActionError::new(
            409,
            "conflict",
            format!("the project request was already promoted to {scope}"),
        ),
        ProjectRequestStoreError::Stale { current } => ActionError::precondition(format!(
            "{action}: the project request moved to version {current}"
        )),
        ProjectRequestStoreError::Locked { status } => ActionError::new(
            409,
            "conflict",
            format!("the project request is {status} and cannot be edited in its current status"),
        ),
        ProjectRequestStoreError::Illegal { from, to } => ActionError::new(
            409,
            "conflict",
            format!("cannot move the project request from {from} to {to}"),
        ),
        ProjectRequestStoreError::UnknownStatus(status) => invalid(
            "status",
            "invalid_value",
            format!("{status:?} is not one of draft, approved, rejected, promoted, expired"),
        ),
        ProjectRequestStoreError::NotAccepted { status, stage } => ActionError::new(
            409,
            "conflict",
            format!(
                "cannot promote the project request: expected status approved and stage \
                 accepted, got status {status} and stage {stage}"
            ),
        ),
        ProjectRequestStoreError::DefinitionPending => ActionError::new(
            409,
            "definition_pending",
            "the project request's definition approval is pending; approve the definition before \
             approving or promoting the request",
        ),
        ProjectRequestStoreError::DefinitionNotApproved { status } => ActionError::new(
            409,
            "definition_not_approved",
            format!(
                "the project request's definition approval is {status}, not approved; the \
                 definition must be approved before approving or promoting the request"
            ),
        ),
        ProjectRequestStoreError::Invalid(issues) => ActionError::invalid_input(
            issues
                .into_iter()
                .map(|issue| FieldError {
                    field: issue.field,
                    code: issue.code,
                    detail: issue.detail,
                })
                .collect(),
        ),
        ProjectRequestStoreError::Project(error) => project_error(error, action),
        ProjectRequestStoreError::Portfolio(error) => {
            crate::portfolio::portfolio_error(error, action)
        }
        ProjectRequestStoreError::Deliverable(error) => match error {
            store::project_deliverable::DeliverableStoreError::Parent(parent) => {
                parent_error(parent, action)
            }
            store::project_deliverable::DeliverableStoreError::NotFound => {
                ActionError::resource_not_found("deliverable")
            }
            store::project_deliverable::DeliverableStoreError::NameConflict => ActionError::new(
                409,
                "conflict",
                "this project already has a deliverable with this name",
            ),
            store::project_deliverable::DeliverableStoreError::CapReached { limit } => invalid(
                "outputs",
                "invalid_value",
                format!("a project holds at most {limit} deliverables"),
            ),
            store::project_deliverable::DeliverableStoreError::VersionMismatch { .. } => {
                ActionError::internal()
            }
            store::project_deliverable::DeliverableStoreError::Database(error) => {
                store_error(error, action)
            }
        },
        ProjectRequestStoreError::Approval(error) => crate::control::approval_error(error, action),
        ProjectRequestStoreError::Database(error) => store_error(error, action),
    }
}

/// Append one request event, in the caller's transaction. The aggregate is the request, so
/// the topic is `project_request:<id>` and no board subscription can select it.
async fn emit_request_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    request_id: Uuid,
    event_type: &'static str,
    payload: Value,
    data: Value,
) -> Result<(), ActionError> {
    append_raw_event(
        conn,
        ctx,
        &RawEvent {
            topic: format!("project_request:{request_id}"),
            board_id: None,
            aggregate_type: "project_request",
            aggregate_id: request_id,
            event_type,
            payload,
            data,
            prev_data: Value::Null,
        },
    )
    .await
}

/// Expire every draft request that nobody settled within its window (`project_request.timeout`, in
/// the worker). An expired request takes no answer, so the open question about its type goes with it.
pub async fn expire_stale(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
) -> Result<(), ActionError> {
    let action = "project_request.timeout";
    let ctx = crate::executor::service_ctx(tenant, None, app_key, action);
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| store_error(error, action))?;
    let cutoff =
        chrono::Utc::now() - chrono::Duration::hours(store::project_request::TIMEOUT_HOURS);
    let expired = store::project_request::expire_stale_project_requests_tx(&mut tx, tenant, cutoff)
        .await
        .map_err(|error| store_error(error, action))?;
    for record in expired {
        store::outbox::append(
            &mut tx,
            tenant,
            &store::outbox::NewEvent {
                topic: format!("project_request:{}", record.id),
                event_type: "project_request.expired".to_owned(),
                aggregate_type: "project_request".to_owned(),
                aggregate_id: record.id,
                payload: serde_json::json!({
                    "id": record.id,
                    "external_ref": record.external_ref,
                    "status": record.status,
                }),
                correlation_id: None,
                causation_id: None,
            },
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "project_request.timeout: append the expiry event");
            ActionError::internal()
        })?;
        type_question::withdraw_tx(&mut tx, &ctx, Subject::Request(record.id)).await?;
    }
    tx.commit()
        .await
        .map_err(|error| store_error(error, action))
}

/// Read one request, or `404` when it does not exist in this tenant.
async fn read_request(
    tx: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<ProjectRequestRecord, ActionError> {
    store::project_request::get_project_request_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| request_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("project request"))
}

/// A zero-row edit is a vanished request (`404`) or a stale version (`412` carrying the
/// current representation, CONTRACT §3).
async fn stale_request(
    tx: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<ActionError, ActionError> {
    match store::project_request::get_project_request_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| request_error(error, action))?
    {
        Some(record) => Ok(ActionError::precondition_with(
            request_json(&record),
            format!(
                "the project request moved to version {}",
                record.version.get()
            ),
        )),
        None => Ok(ActionError::resource_not_found("project request")),
    }
}

/// The `409 request_not_editable` refusal for a request that has left the editable statuses
/// (`draft` and `rejected`), the same RFC 9457 semantics the intake surface dispatch uses.
fn request_not_editable(status: &str) -> ActionError {
    ActionError::new(
        409,
        "request_not_editable",
        format!(
            "the project request is {status} and can no longer be edited; only draft or \
             rejected requests accept edits"
        ),
    )
}

/// A trimmed, non-empty string member of the request's forwarded body.
fn payload_str<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// A project key is what a human types: short, uppercase and URL-shaped (the rule
/// `projects.create` applies to an explicit key).
fn validate_key(raw: &str) -> Result<String, ActionError> {
    let key = raw.trim().to_ascii_uppercase();
    let valid = !key.is_empty()
        && key.len() <= 64
        && key
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if !valid {
        return Err(invalid(
            "key",
            "invalid_value",
            "must be 1–64 characters of A-Z, 0-9, '_' or '-'",
        ));
    }
    Ok(key)
}

/// Refuse a code that names no live catalogue row of `kind`, exactly as `projects.create`
/// refuses a `project_type_code` that would make every later move deny.
async fn ensure_catalogue_row(
    tx: &mut PgConnection,
    tenant: TenantId,
    kind: CatalogueKind,
    field: &str,
    raw: &str,
) -> Result<(), ActionError> {
    let code =
        Code::parse(raw).map_err(|error| invalid(field, "invalid_value", error.to_string()))?;
    let entry = store::catalogue::get_catalogue_entry_tx(&mut *tx, tenant, kind, &code)
        .await
        .map_err(|error| {
            tracing::error!(%error, field, "read a catalogue row");
            ActionError::internal()
        })?;
    if entry.is_none_or(|entry| !entry.is_active) {
        return Err(invalid(
            field,
            "invalid_value",
            format!(
                "no active {} catalogue row has this code in this tenant",
                kind.as_str()
            ),
        ));
    }
    Ok(())
}

/// Accept an intake, idempotent on `(tenant, external_ref)`.
///
/// The first insert wins; a re-post of a `draft`/`rejected` row updates it in place, and a
/// re-post of a `promoted` one is the `409` that tells the bridge the request already
/// shipped. `external_ref` is the identity key, so it is trimmed and must not be empty —
/// an empty one would make every unkeyed intake the same request.
#[crate::action(
    name = "project_requests.create",
    version = 1,
    kind = "internal",
    scopes = ["requests:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectRequestCreateIn,
) -> Result<HandlerOutput<ProjectRequestOut>, ActionError> {
    let action = "project_requests.create";
    let external_ref = input.external_ref.trim();
    if external_ref.is_empty() {
        return Err(invalid(
            "external_ref",
            "required",
            "must not be empty: it is this request's identity",
        ));
    }
    let external_origin = input.external_origin.trim();
    if external_origin.is_empty() {
        return Err(invalid("external_origin", "required", "must not be empty"));
    }
    if input.scope_id.is_some() {
        return Err(invalid(
            "scope_id",
            "invalid_value",
            "scope_id is stamped by promote; supply only scope_kind",
        ));
    }

    // SPEC_V2 §7.3: request classification is a laya decision over the closed option set
    // when the tenant has an effective `request.classify` policy. Its fail policy is open →
    // human (handover): an unavailable or low-confidence answer is recorded as escalated and
    // the request still opens for a person to classify.
    let classification_facts = serde_json::json!({
        "external_ref": external_ref,
        "external_origin": external_origin,
        "objective": &input.objective,
        "size_estimate": &input.size_estimate,
        "complexity": &input.complexity,
        "autonomy": &input.autonomy,
        "payload": &input.payload,
    });
    // An answer a person already gave for this request stands; the model is not asked again.
    let mut classification =
        store::type_question::answered_request_type_tx(&mut *tx, ctx.tenant, external_ref)
            .await
            .map_err(|error| store_error(error, action))?;
    let mut unsure = None;
    if classification.is_none()
        && let Some(decision) = crate::decision_case::decide(
            &mut *tx,
            &ctx,
            crate::decision_case::CaseInput {
                kind: "request.classify",
                gate: None,
                question: "What kind of request is this?",
                facts: &classification_facts,
                project_id: None,
                card_id: None,
                meta: Some(serde_json::json!({
                    "external_ref": external_ref,
                    "external_origin": external_origin,
                })),
            },
        )
        .await?
    {
        if decision.accepted() {
            classification = Some(decision.answer.clone());
        } else if type_question::is_unsure(&decision) {
            unsure = Some(decision.decision_id);
        } else {
            // An outage asks nobody: the request opens without a kind, as its open policy says.
            tracing::warn!(
                outcome = %decision.outcome,
                external_ref,
                "project_requests.create: the decision model did not answer; the request has no kind"
            );
        }
    }
    // The answer may be given while the model was asked; it wins, and is not overwritten below.
    store::type_question::lock_request_by_ref_tx(&mut *tx, ctx.tenant, external_ref)
        .await
        .map_err(|error| store_error(error, action))?;
    let answered =
        store::type_question::answered_request_type_tx(&mut *tx, ctx.tenant, external_ref)
            .await
            .map_err(|error| store_error(error, action))?;
    let mut payload = input
        .payload
        .unwrap_or_else(|| Value::Object(serde_json::Map::new()));
    if let Some(answer) = answered {
        if let Some(map) = payload.as_object_mut() {
            map.insert("classification".to_owned(), Value::String(answer.clone()));
        }
        classification = Some(answer);
        unsure = None;
    }

    let record = store::project_request::create_project_request_tx(
        &mut *tx,
        ctx.tenant,
        &NewProjectRequest {
            external_ref: external_ref.to_owned(),
            external_origin: external_origin.to_owned(),
            payload,
            repository_url: input
                .repository_url
                .map(|url| url.trim().to_owned())
                .filter(|url| !url.is_empty()),
            conversation_id: input.conversation_id,
            requested_by: input.requested_by,
            objective: input
                .objective
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            size_estimate: input
                .size_estimate
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            complexity: input
                .complexity
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            autonomy: input
                .autonomy
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            outputs: input.outputs.unwrap_or_else(|| Value::Array(Vec::new())),
            stage: input
                .stage
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| "opened".to_owned()),
            scope_kind: input
                .scope_kind
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            scope_id: None,
        },
    )
    .await
    .map_err(|error| request_error(error, action))?;

    let out = project_request_out(&record);
    let data = serde_json::to_value(&out).unwrap_or(Value::Null);
    let mut event_payload = serde_json::json!({
        "id": record.id,
        "external_ref": record.external_ref,
        "status": record.status,
        "stage": record.stage,
        "scope_kind": record.scope_kind,
        "scope_id": record.scope_id,
    });
    if let Some(classification) = &classification
        && let Some(map) = event_payload.as_object_mut()
    {
        map.insert(
            "classification".to_owned(),
            serde_json::Value::String(classification.clone()),
        );
    }
    emit_request_event(
        &mut *tx,
        &ctx,
        record.id,
        "project_request.created",
        event_payload,
        data,
    )
    .await?;

    if let Some(decision_id) = unsure {
        type_question::ask_request_tx(&mut *tx, &ctx, &record, decision_id).await?;
    } else if classification.is_some() {
        type_question::withdraw_tx(&mut *tx, &ctx, Subject::Request(record.id)).await?;
    }

    let etag = etag_of(out.version);
    Ok(HandlerOutput::created(out).with_etag(etag))
}

/// Read one intake. This is where the bridge (and the review screen) learns the status and,
/// once promoted, the project.
#[crate::action(
    name = "project_requests.get",
    version = 1,
    kind = "internal",
    scopes = ["requests:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<ProjectRequestOut>, ActionError> {
    let record = read_request(tx, ctx.tenant, input.id, "project_requests.get").await?;
    let out = project_request_out(&record);
    let etag = etag_of(out.version);
    Ok(HandlerOutput::ok(out).with_etag(etag))
}

/// Edit an intake, guarded by its status and `If-Match`.
///
/// The row is read first so a missing `If-Match` is a `412` carrying the current
/// representation rather than a blind write (CONTRACT §3). Only `draft` and `rejected`
/// requests are editable: any other stored status is a `409 request_not_editable` checked
/// before the version comparison, so no version on a locked request yields a `412`.
/// `external_ref` is the identity key and is never editable.
#[crate::action(
    name = "project_requests.update",
    version = 1,
    kind = "internal",
    scopes = ["requests:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectRequestUpdateIn,
) -> Result<HandlerOutput<ProjectRequestOut>, ActionError> {
    let action = "project_requests.update";
    let current = read_request(tx, ctx.tenant, input.id, action).await?;
    if !matches!(current.status.as_str(), "draft" | "rejected") {
        return Err(request_not_editable(&current.status));
    }
    let expected = require_precondition_with(&ctx, action, request_json(&current))?;

    // An explicit-but-blank origin is refused rather than ignored: the column is NOT NULL,
    // and an empty string is a caller defect, not a request to leave it alone.
    let external_origin = match input.external_origin.as_deref() {
        None => None,
        Some(raw) => {
            let origin = raw.trim();
            if origin.is_empty() {
                return Err(invalid(
                    "external_origin",
                    "required",
                    "must not be empty; omit the field to leave it unchanged",
                ));
            }
            Some(origin.to_owned())
        }
    };

    let nullable_text = |value: Option<String>| {
        value.map(|raw| {
            let trimmed = raw.trim().to_owned();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        })
    };
    if input.scope_id.is_some() {
        return Err(invalid(
            "scope_id",
            "invalid_value",
            "scope_id is stamped by promote; supply only scope_kind",
        ));
    }
    let scope_kind = match input.scope_kind.as_deref() {
        None => None,
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                Some(None)
            } else if !SCOPE_KINDS.contains(&trimmed) {
                return Err(invalid(
                    "scope_kind",
                    "invalid_value",
                    "scope_kind must be programme or project",
                ));
            } else {
                Some(Some(trimmed.to_owned()))
            }
        }
    };
    let patch = ProjectRequestUpdate {
        external_origin,
        payload: input.payload,
        // The wire cannot express `null` for the nullable column (the view's deliberate
        // three-state gap): `Some(url)` sets it, an absent one leaves it alone, and an empty
        // string — the only spelling of "no repository" this input has — clears it.
        repository_url: input.repository_url.map(|url| {
            let url = url.trim().to_owned();
            if url.is_empty() { None } else { Some(url) }
        }),
        conversation_id: input.conversation_id,
        requested_by: input.requested_by,
        objective: nullable_text(input.objective),
        size_estimate: nullable_text(input.size_estimate),
        complexity: nullable_text(input.complexity),
        autonomy: nullable_text(input.autonomy),
        outputs: input.outputs,
        stage: input.stage.map(|raw| raw.trim().to_owned()),
        scope_kind,
        scope_id: None,
    };

    match store::project_request::update_project_request_tx(
        &mut *tx, ctx.tenant, input.id, &patch, expected,
    )
    .await
    .map_err(|error| match error {
        // A concurrent transition locked the row between the read above and the store's
        // `FOR UPDATE`: the status refusal wins over the version comparison.
        ProjectRequestStoreError::Locked { status } => request_not_editable(&status),
        other => request_error(other, action),
    })? {
        Some(record) => {
            let out = project_request_out(&record);
            let data = serde_json::to_value(&out).unwrap_or(Value::Null);
            emit_request_event(
                &mut *tx,
                &ctx,
                record.id,
                "project_request.updated",
                serde_json::json!({
                    "id": record.id,
                    "status": record.status,
                    "stage": record.stage,
                    "scope_kind": record.scope_kind,
                    "scope_id": record.scope_id,
                }),
                data,
            )
            .await?;
            let etag = etag_of(out.version);
            Ok(HandlerOutput::ok(out).with_etag(etag))
        }
        None => Err(stale_request(tx, ctx.tenant, input.id, action).await?),
    }
}

/// One page of intakes, newest first, keyset on `(created_at, id)`.
#[crate::action(
    name = "project_requests.list",
    version = 1,
    kind = "internal",
    scopes = ["requests:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectRequestListIn,
) -> Result<Page<ProjectRequestOut>, ActionError> {
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_value",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::project_request::list_project_requests_tx(
        &mut *tx,
        ctx.tenant,
        input.status.as_deref(),
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| request_error(error, "project_requests.list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|record| store::actions::encode_time_cursor(record.created_at, record.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.iter().map(project_request_out).collect(),
        next_cursor,
    })
}

/// `project_requests.clarify` — the approve fields still missing and an optional question.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectRequestClarifyIn {
    /// The request to clarify.
    pub id: Uuid,
    /// The approve fields still missing (see `project_requests.approve`).
    pub missing_fields: Vec<String>,
    /// The question the requester answers; a default describes the missing fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
}

/// Raise — or reuse — a `project_request.clarify` question approval on a draft or rejected
/// request.
///
/// Clarification is a question and therefore an approval (§6.6 rule 3): the approval carries
/// `meta.requires_answer = true`, `meta.project_request_id`, `meta.missing_fields`,
/// `meta.description` and `meta.target = "project_request:<id>"`, and its answer is applied to
/// the request by `approvals.decide` in the same transaction. Its `requested_by` is the
/// principal who raises the question (the caller), never the request's owner — the owner is
/// the intended answerer and the separation rule refuses the approval requester from deciding
/// it. A request that already left the editable statuses (`approved`, `promoted`, `expired`)
/// is refused with a `409`.
///
/// At most one question is pending per request: an identical repeat returns the existing
/// pending approval with no new approval row and no new event; differing `missing_fields` or
/// `question` while one is pending is a `409 conflict` naming the pending approval; once the
/// pending approval is terminal (`approved`, `rejected`, `voided`, `expired`) a fresh question
/// may open.
#[crate::action(
    name = "project_requests.clarify",
    version = 1,
    kind = "internal",
    scopes = ["requests:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_clarify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectRequestClarifyIn,
) -> Result<HandlerOutput<ApprovalOut>, ActionError> {
    let action = "project_requests.clarify";
    // Lock the request row so the status check, the pending-question lookup and the insert
    // serialise against a concurrent approve/promote or a second clarify call.
    let record = store::project_request::lock_project_request_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| request_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("project request"))?;
    if !matches!(record.status.as_str(), "draft" | "rejected") {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "the project request is {} and cannot be clarified; only draft or rejected \
                 requests accept a clarification question",
                record.status
            ),
        ));
    }
    // The approval's `requested_by` is the principal who raises the question (the caller —
    // manager/agent/human), never the request's owner: the owner is the intended answerer and
    // `decide_separation` refuses the approval's requester from deciding it. The request owner
    // stays on `project_request.requested_by`.
    let requested_by = Some(ctx.actor_id);
    let opened = store::project_request::ensure_project_request_clarification_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        requested_by,
        &input.missing_fields,
        input.question.as_deref(),
    )
    .await
    .map_err(|error| match error {
        ClarificationOpenError::Store(error) => request_error(error, action),
        ClarificationOpenError::Conflict { approval_id } => ActionError::new(
            409,
            "conflict",
            format!(
                "the project request already has a pending clarification approval {approval_id} \
                 with different content; decide or void it before opening another question"
            ),
        ),
    })?;
    let stored = store::approval::get_approval_tx(&mut *tx, ctx.tenant, opened.approval.id)
        .await
        .map_err(|error| approval_error(error, action))?
        .ok_or_else(ActionError::internal)?;
    let out = approval_out(&stored);
    // An identical repeat returns the existing pending approval: no new row and no new event.
    if opened.created {
        let missing_fields = stored
            .meta
            .get("missing_fields")
            .cloned()
            .unwrap_or_else(|| serde_json::json!(input.missing_fields));
        let data = serde_json::to_value(&out).unwrap_or(Value::Null);
        emit_request_event(
            &mut *tx,
            &ctx,
            record.id,
            "project_request.clarify_requested",
            serde_json::json!({
                "id": record.id,
                "approval_id": opened.approval.id,
                "missing_fields": missing_fields,
            }),
            data,
        )
        .await?;
    }
    Ok(HandlerOutput::ok(out))
}

/// Approve a `draft`/`rejected` intake so it can be promoted.
#[crate::action(
    name = "project_requests.approve",
    version = 1,
    kind = "internal",
    scopes = ["requests:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_approve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<ProjectRequestOut>, ActionError> {
    type_question::withdraw_tx(&mut *tx, &ctx, Subject::Request(input.id)).await?;
    let record = store::project_request::approve_project_request_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| request_error(error, "project_requests.approve"))?;

    let out = project_request_out(&record);
    let data = serde_json::to_value(&out).unwrap_or(Value::Null);
    emit_request_event(
        &mut *tx,
        &ctx,
        record.id,
        "project_request.approved",
        serde_json::json!({
            "id": record.id,
            "project_id": record.project_id,
            "status": record.status,
            "stage": record.stage,
            "scope_kind": record.scope_kind,
            "scope_id": record.scope_id,
        }),
        data,
    )
    .await?;

    let etag = etag_of(out.version);
    Ok(HandlerOutput::ok(out).with_etag(etag))
}

/// Reject an intake. The reason is carried on the event, which is the record of the refusal;
/// a rejected request stays re-postable (a re-post re-opens it as `draft`).
#[crate::action(
    name = "project_requests.reject",
    version = 1,
    kind = "internal",
    scopes = ["requests:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_reject(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectRequestRejectIn,
) -> Result<HandlerOutput<ProjectRequestOut>, ActionError> {
    type_question::withdraw_tx(&mut *tx, &ctx, Subject::Request(input.id)).await?;
    let record = store::project_request::reject_project_request_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| request_error(error, "project_requests.reject"))?;

    let out = project_request_out(&record);
    let data = serde_json::to_value(&out).unwrap_or(Value::Null);
    emit_request_event(
        &mut *tx,
        &ctx,
        record.id,
        "project_request.rejected",
        serde_json::json!({
            "id": record.id,
            "reason": input.reason,
            "status": record.status,
            "stage": record.stage,
            "scope_kind": record.scope_kind,
            "scope_id": record.scope_id,
        }),
        data,
    )
    .await?;

    let etag = etag_of(out.version);
    Ok(HandlerOutput::ok(out).with_etag(etag))
}

/// Promote an `approved`/`accepted` intake: create its **project or programme** and stamp the
/// request `promoted`, in one transaction (D91).
///
/// `scope_kind` selects the target: the input's `scope_kind` wins when supplied (and must
/// agree with a stored one), otherwise the request's stored `scope_kind` is used, and a NULL
/// `scope_kind` defaults to `project` (the pre-0224 behaviour). A request whose stored
/// `scope_kind` disagrees with the requested target is a `422`.
///
/// **Project** promotion creates the project (and its board, lanes and start card, exactly as
/// `projects.create` does), writes `project.autonomy_ceiling`, turns `outputs` into
/// `project_deliverable` rows, and stamps `status='promoted'`, `project_id`, `scope_kind =
/// 'project'` and `scope_id = project_id`. Only the fields the bridge does not already carry
/// are inputs — `title`, `description` and `project_type_code` fall back to the request's
/// `payload` (keys `title`/`name`, `description`, `project_type_code`), and the key falls back
/// to the derived one. The request's `repository_url` becomes the project's `repo_url` inside
/// the store; `owner_user_id` falls back to the caller.
///
/// **Programme** promotion creates the programme through the `programmes.create` store path
/// (`create_programme_tx`), writes `programme.autonomy_ceiling`, keeps `outputs` on the
/// request, and stamps `status='promoted'`, `scope_kind = 'programme'` and `scope_id =
/// programme_id` (`project_id` stays NULL).
///
/// `board_template_code` selects the project's board template (default `standard`) and the
/// board and its lanes are built in this same transaction through
/// [`crate::board::projects::insert_board_from_template`] — the one helper `projects.create`
/// also uses. A project without a board is unusable (S5-D5), so a promotion that could not
/// build one rolls back rather than committing a project nobody can put a card on.
#[crate::action(
    name = "project_requests.promote",
    version = 1,
    kind = "internal",
    scopes = ["requests:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_promote(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectRequestMappingIn,
) -> Result<HandlerOutput<ProjectRequestMappingOut>, ActionError> {
    let action = "project_requests.promote";
    let current = read_request(tx, ctx.tenant, input.id, action).await?;
    if current.status != "approved" {
        // The store refuses this too (its status-guarded `Illegal`); checking here keeps the
        // refusal from depending on work done first and names the stored status.
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "cannot move the project request from {} to promoted",
                current.status
            ),
        ));
    }

    let requested_kind = input
        .scope_kind
        .as_deref()
        .map(str::trim)
        .filter(|kind| !kind.is_empty());
    if let Some(kind) = requested_kind
        && !SCOPE_KINDS.contains(&kind)
    {
        return Err(invalid(
            "scope_kind",
            "invalid_value",
            "scope_kind must be programme or project",
        ));
    }
    let scope_kind = match (requested_kind, current.scope_kind.as_deref()) {
        (Some(kind), Some(stored)) if kind != stored => {
            return Err(invalid(
                "scope_kind",
                "invalid_value",
                format!(
                    "the request's scope_kind is {stored:?}; promote it to that target or clear \
                     it first"
                ),
            ));
        }
        (Some(kind), _) => kind,
        (None, Some(stored)) => stored,
        (None, None) => DEFAULT_SCOPE_KIND,
    };

    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
        .or_else(|| payload_str(&current.payload, "title").map(str::to_owned))
        .or_else(|| payload_str(&current.payload, "name").map(str::to_owned))
        .unwrap_or_else(|| current.external_ref.clone());

    let (record, out, event_payload) = if scope_kind == "programme" {
        let record = store::project_request::promote_project_request_to_programme_tx(
            &mut *tx,
            ctx.tenant,
            input.id,
            &NewProgrammeRow {
                name: title,
                status: None,
                owner_user_id: None,
                portfolio_id: None,
                value_stream_id: None,
                shared_config: serde_json::json!({}),
            },
            Some(ctx.actor_id),
        )
        .await
        .map_err(|error| request_error(error, action))?;
        let scope_id = record.scope_id.ok_or_else(|| {
            tracing::error!(request = %record.id, "a promoted programme request carries no scope id");
            ActionError::internal()
        })?;
        let out = ProjectRequestMappingOut {
            request: project_request_out(&record),
            project_id: None,
            project_key: None,
            scope_kind: "programme".to_owned(),
            scope_id: scope_id.to_string(),
        };
        let payload = serde_json::json!({
            "id": record.id,
            "status": record.status,
            "stage": record.stage,
            "scope_kind": "programme",
            "scope_id": scope_id,
            "project_id": Value::Null,
        });
        (record, out, payload)
    } else {
        let key = match input.key.as_deref() {
            Some(raw) => validate_key(raw)?,
            None => store::project::derive_project_key_tx(&mut *tx, ctx.tenant, &title)
                .await
                .map_err(|error| project_error(error, action))?,
        };

        let project_type_code = input
            .project_type_code
            .as_deref()
            .map(str::trim)
            .filter(|code| !code.is_empty())
            .map(str::to_owned)
            .or_else(|| payload_str(&current.payload, "project_type_code").map(str::to_owned));
        if let Some(code) = project_type_code.as_deref() {
            ensure_catalogue_row(
                &mut *tx,
                ctx.tenant,
                CatalogueKind::ProjectType,
                "project_type_code",
                code,
            )
            .await?;
        }

        let board_template_code = input
            .board_template_code
            .as_deref()
            .map(str::trim)
            .filter(|code| !code.is_empty())
            .map(str::to_owned);
        if let Some(code) = board_template_code.as_deref() {
            ensure_catalogue_row(
                &mut *tx,
                ctx.tenant,
                CatalogueKind::BoardTemplate,
                "board_template_code",
                code,
            )
            .await?;
        }

        let description = input
            .description
            .or_else(|| payload_str(&current.payload, "description").map(str::to_owned))
            .unwrap_or_default();

        let mut meta = serde_json::Map::new();
        if let Some(code) = board_template_code.clone() {
            meta.insert("board_template_code".to_owned(), Value::String(code));
        }

        let record = store::project_request::promote_project_request_tx(
            &mut *tx,
            ctx.tenant,
            input.id,
            &NewProject {
                key,
                name: title,
                description,
                status: None,
                programme_id: None,
                portfolio_id: None,
                tranche_id: None,
                project_type_code,
                phase_code: None,
                owner_user_id: None,
                repo_url: None,
                meta: Value::Object(meta),
            },
            Some(ctx.actor_id),
        )
        .await
        .map_err(|error| request_error(error, action))?;

        let project_id = record.project_id.ok_or_else(|| {
            tracing::error!(request = %record.id, "a promoted request carries no project id");
            ActionError::internal()
        })?;
        // A project without a board is unusable (S5-D5), so the promotion builds the same
        // board and lanes `projects.create` does — through the ONE helper, in this same
        // transaction, so a request can never commit as a promoted project nobody can put a
        // card on.
        crate::board::projects::insert_board_from_template(
            &mut *tx,
            &ctx,
            project_id,
            board_template_code.as_deref(),
        )
        .await?;
        // The start card and its pending/started start state are part of BIRTH, exactly as
        // `projects.create` records them (#2609, #2654 P3): a promoted project must carry the
        // same start authority, never a board without a start card.
        crate::board::projects::insert_start_card_and_run(&mut *tx, &ctx, project_id).await?;
        let project = store::project::get_project_tx(&mut *tx, ctx.tenant, project_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                tracing::error!(%project_id, "the promoted project did not resolve");
                ActionError::internal()
            })?;

        let out = ProjectRequestMappingOut {
            request: project_request_out(&record),
            project_id: Some(project_id.to_string()),
            project_key: Some(project.key.clone()),
            scope_kind: "project".to_owned(),
            scope_id: project_id.to_string(),
        };
        let payload = serde_json::json!({
            "id": record.id,
            "status": record.status,
            "stage": record.stage,
            "scope_kind": "project",
            "scope_id": project_id,
            "project_id": project_id,
        });
        (record, out, payload)
    };

    let etag = etag_of(out.request.version);
    let data = serde_json::to_value(&out).unwrap_or(Value::Null);
    emit_request_event(
        &mut *tx,
        &ctx,
        record.id,
        "project_request.promoted",
        event_payload,
        data,
    )
    .await?;

    Ok(HandlerOutput::ok(out).with_etag(etag))
}
