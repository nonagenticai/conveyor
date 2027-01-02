//! The governance & compliance action family (#2983).
//!
//! Compliance: obligations, controls and their mapping, assessments with control tests,
//! findings with CAPA actions linked to live cards/WBS work packages, and time-boxed exceptions
//! opened against an existing `approval` row (gate `compliance_exception`). Governance lifecycle
//! extensions: `governance.bodies_update` over `governance_body`, and `governance.policies_*`
//! over the review metadata on the existing policy tables. `architecture.waivers_close` and
//! `architecture.waivers_renew` live with the architecture family.
//!
//! Every mutation is `If-Match` version-guarded, returns the row read back from the database and
//! emits one outbox event in the same transaction. Refusals are typed 422/409 codes.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use conveyor_store as store;
use conveyor_store::compliance::{
    AssessmentRecord, CapaActionRecord, CapaPatch, ComplianceRule, ComplianceStoreError,
    ControlObligationLinkRecord, ControlPatch, ControlRecord, ControlTestRecord, ExceptionRecord,
    FindingPatch, FindingRecord, NewAssessment, NewCapaAction, NewControl, NewControlTest,
    NewException, NewFinding, NewObligation, ObligationPatch, ObligationRecord, PolicyRecord,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{approval_error, etag_of, invalid, require_precondition_with, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::Page;

// ── shared helpers ───────────────────────────────────────────────────────────────────────

async fn emit_compliance_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    event_type: &str,
    aggregate_type: &str,
    aggregate_id: Uuid,
    payload: Value,
) -> Result<(), ActionError> {
    let event = store::NewEvent {
        topic: format!("{aggregate_type}:{aggregate_id}"),
        event_type: event_type.to_owned(),
        aggregate_type: aggregate_type.to_owned(),
        aggregate_id,
        payload,
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *conn, ctx.tenant, &event)
        .await
        .map(|_row| ())
        .map_err(|error| {
            tracing::error!(%error, action = ctx.action, "compliance lifecycle event");
            ActionError::internal()
        })
}

fn compliance_error(error: ComplianceStoreError, action: &str) -> ActionError {
    match error {
        ComplianceStoreError::Database(error) => store_error(error, action),
        ComplianceStoreError::NotFound(what) => ActionError::resource_not_found(what),
        ComplianceStoreError::Stale(what) => ActionError::new(
            412,
            "version_mismatch",
            format!("the {what} changed since it was read"),
        ),
        ComplianceStoreError::Conflict { what, why } => {
            ActionError::new(409, "conflict", format!("the {what}: {why}"))
        }
        ComplianceStoreError::Illegal(rule) => {
            let detail = rule.to_string();
            match rule {
                ComplianceRule::ObligationIncomplete { missing } => {
                    invalid(missing, "compliance_obligation_incomplete", detail)
                }
                ComplianceRule::ControlIncomplete { missing } => {
                    invalid(missing, "compliance_control_incomplete", detail)
                }
                ComplianceRule::AssessmentIncomplete { missing } => {
                    invalid(missing, "compliance_assessment_incomplete", detail)
                }
                ComplianceRule::AssessmentPeriodInvalid => {
                    invalid("period_end", "invalid_value", detail)
                }
                ComplianceRule::AssessmentNotInProgress => {
                    ActionError::new(409, "assessment_not_in_progress", detail)
                }
                ComplianceRule::AssessmentHasNoTests => {
                    ActionError::new(409, "assessment_has_no_tests", detail)
                }
                ComplianceRule::TestIncomplete { missing } => {
                    invalid(missing, "compliance_test_incomplete", detail)
                }
                ComplianceRule::TestEvidenceRequired => {
                    invalid("evidence_ref", "test_evidence_required", detail)
                }
                ComplianceRule::FindingIncomplete { missing } => {
                    invalid(missing, "compliance_finding_incomplete", detail)
                }
                ComplianceRule::FindingAlreadyClosed => {
                    ActionError::new(409, "finding_already_closed", detail)
                }
                ComplianceRule::FindingCloseRequiresVerify => {
                    invalid("status", "finding_close_requires_verify", detail)
                }
                ComplianceRule::VerifierIsOwner => {
                    ActionError::new(409, "finding_owner_cannot_close", detail)
                }
                ComplianceRule::ClosureEvidenceRequired => {
                    invalid("closure_evidence", "closure_evidence_required", detail)
                }
                ComplianceRule::CapaWorkPackageRequired => {
                    ActionError::new(409, "capa_work_package_required", detail)
                }
                ComplianceRule::CapaIncomplete { missing } => {
                    invalid(missing, "compliance_capa_incomplete", detail)
                }
                ComplianceRule::CapaVerificationEvidenceRequired => {
                    invalid("evidence", "capa_verification_evidence_required", detail)
                }
                ComplianceRule::CapaVerifierNotDistinct => {
                    ActionError::new(409, "capa_verifier_not_distinct", detail)
                }
                ComplianceRule::ExceptionIncomplete { missing } => {
                    invalid(missing, "compliance_exception_incomplete", detail)
                }
                ComplianceRule::ExpiryNotFuture => {
                    invalid("expires_on", "expiry_not_future", detail)
                }
                ComplianceRule::ExceptionAlreadyClosed => {
                    ActionError::new(409, "exception_closed", detail)
                }
                ComplianceRule::ExceptionClosureEvidenceRequired => {
                    invalid("closure_evidence", "closure_evidence_required", detail)
                }
                ComplianceRule::ExceptionClosureSeparation => {
                    ActionError::new(409, "exception_closure_requires_distinct_actor", detail)
                }
            }
        }
    }
}

fn invalid_enum(field: &str, allowed: &str) -> ActionError {
    invalid(field, "invalid_value", format!("must be {allowed}"))
}

fn check_choice(
    field: &str,
    value: Option<&str>,
    allowed: &[&str],
    label: &str,
) -> Result<(), ActionError> {
    if let Some(value) = value
        && !allowed.contains(&value)
    {
        return Err(invalid_enum(field, label));
    }
    Ok(())
}

fn check_non_blank(field: &str, value: Option<&str>, code: &str) -> Result<(), ActionError> {
    if let Some(value) = value
        && value.trim().is_empty()
    {
        return Err(invalid(field, code, format!("{field} must not be blank")));
    }
    Ok(())
}

fn empty_array() -> Value {
    Value::Array(Vec::new())
}

/// One row addressed by id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ComplianceIdIn {
    /// The row id.
    pub id: Uuid,
}

// ── compliance.obligations_* ─────────────────────────────────────────────────────────────

/// One obligation as the actions return it, with its mapped controls.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObligationOut {
    /// Row id.
    pub id: String,
    /// The framework.
    pub framework: String,
    /// The clause.
    pub clause: String,
    /// The citation.
    pub source_ref: String,
    /// The title.
    pub title: String,
    /// The statement.
    pub statement: String,
    /// The owner.
    pub owner_user_id: String,
    /// Optional programme scope.
    pub programme_id: Option<String>,
    /// Optional project scope.
    pub project_id: Option<String>,
    /// The review date.
    pub review_at: NaiveDate,
    /// active | review_due | retired.
    pub status: String,
    /// The controls mapped to this obligation.
    pub control_ids: Vec<String>,
    /// The If-Match version.
    pub version: i64,
}

fn obligation_out(
    record: &ObligationRecord,
    links: &[ControlObligationLinkRecord],
) -> ObligationOut {
    ObligationOut {
        id: record.id.to_string(),
        framework: record.framework.clone(),
        clause: record.clause.clone(),
        source_ref: record.source_ref.clone(),
        title: record.title.clone(),
        statement: record.statement.clone(),
        owner_user_id: record.owner_user_id.to_string(),
        programme_id: record.programme_id.map(|id| id.to_string()),
        project_id: record.project_id.map(|id| id.to_string()),
        review_at: record.review_at,
        status: record.status.clone(),
        control_ids: links
            .iter()
            .filter(|link| link.obligation_id == record.id)
            .map(|link| link.control_id.to_string())
            .collect(),
        version: record.version,
    }
}

/// `compliance.obligations_create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObligationCreateIn {
    /// The framework.
    #[serde(default)]
    pub framework: Option<String>,
    /// The clause.
    #[serde(default)]
    pub clause: Option<String>,
    /// The citation.
    #[serde(default)]
    pub source_ref: String,
    /// The title.
    #[serde(default)]
    pub title: Option<String>,
    /// The obligation statement.
    #[serde(default)]
    pub statement: String,
    /// The accountable owner.
    #[serde(default)]
    pub owner_user_id: Option<Uuid>,
    /// Optional programme scope.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// Optional project scope.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The next review date.
    #[serde(default)]
    pub review_at: Option<NaiveDate>,
    /// active | review_due | retired.
    #[serde(default)]
    pub status: Option<String>,
}

#[crate::action(
    name = "compliance.obligations_create",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_obligations_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObligationCreateIn,
) -> Result<HandlerOutput<ObligationOut>, ActionError> {
    check_choice(
        "status",
        input.status.as_deref(),
        &["active", "review_due", "retired"],
        "active, review_due or retired",
    )?;
    let new = NewObligation {
        framework: input.framework,
        clause: input.clause,
        source_ref: input.source_ref,
        title: input.title,
        statement: input.statement,
        owner_user_id: input.owner_user_id,
        programme_id: input.programme_id,
        project_id: input.project_id,
        review_at: input.review_at,
        status: input.status,
    };
    let record = store::compliance::create_obligation_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_obligation.created",
        "compliance_obligation",
        record.id,
        json!({ "framework": &record.framework, "clause": &record.clause }),
    )
    .await?;
    Ok(HandlerOutput::created(obligation_out(&record, &[])).with_etag(etag_of(record.version)))
}

/// `compliance.obligations_update`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObligationUpdateIn {
    /// The obligation.
    pub id: Uuid,
    /// framework.
    #[serde(default)]
    pub framework: Option<String>,
    /// clause.
    #[serde(default)]
    pub clause: Option<String>,
    /// source_ref.
    #[serde(default)]
    pub source_ref: Option<String>,
    /// title.
    #[serde(default)]
    pub title: Option<String>,
    /// statement.
    #[serde(default)]
    pub statement: Option<String>,
    /// owner_user_id.
    #[serde(default)]
    pub owner_user_id: Option<Uuid>,
    /// programme_id.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// project_id.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// review_at.
    #[serde(default)]
    pub review_at: Option<NaiveDate>,
    /// status.
    #[serde(default)]
    pub status: Option<String>,
}

#[crate::action(
    name = "compliance.obligations_update",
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
async fn compliance_obligations_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObligationUpdateIn,
) -> Result<HandlerOutput<ObligationOut>, ActionError> {
    let current = store::compliance::get_obligation_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance obligation"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    check_choice(
        "status",
        input.status.as_deref(),
        &["active", "review_due", "retired"],
        "active, review_due or retired",
    )?;
    check_non_blank(
        "framework",
        input.framework.as_deref(),
        "compliance_obligation_incomplete",
    )?;
    check_non_blank(
        "clause",
        input.clause.as_deref(),
        "compliance_obligation_incomplete",
    )?;
    check_non_blank(
        "title",
        input.title.as_deref(),
        "compliance_obligation_incomplete",
    )?;
    let patch = ObligationPatch {
        framework: input.framework,
        clause: input.clause,
        source_ref: input.source_ref,
        title: input.title,
        statement: input.statement,
        owner_user_id: input.owner_user_id,
        programme_id: input.programme_id,
        project_id: input.project_id,
        review_at: input.review_at,
        status: input.status,
    };
    let record = store::compliance::update_obligation_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &patch,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let links = store::compliance::list_control_obligation_links_tx(
        &mut *tx,
        ctx.tenant,
        None,
        Some(record.id),
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_obligation.updated",
        "compliance_obligation",
        record.id,
        json!({ "status": &record.status }),
    )
    .await?;
    Ok(HandlerOutput::ok(obligation_out(&record, &links)).with_etag(etag_of(record.version)))
}

#[crate::action(
    name = "compliance.obligations_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_obligations_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComplianceIdIn,
) -> Result<HandlerOutput<ObligationOut>, ActionError> {
    let record = store::compliance::get_obligation_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance obligation"))?;
    let links = store::compliance::list_control_obligation_links_tx(
        &mut *tx,
        ctx.tenant,
        None,
        Some(record.id),
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(obligation_out(&record, &links)).with_etag(etag_of(record.version)))
}

/// `compliance.obligations_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObligationListIn {
    /// Filter by framework.
    #[serde(default)]
    pub framework: Option<String>,
    /// Filter by status.
    #[serde(default)]
    pub status: Option<String>,
    /// Filter by project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Filter by programme.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
}

#[crate::action(
    name = "compliance.obligations_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_obligations_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObligationListIn,
) -> Result<HandlerOutput<Page<ObligationOut>>, ActionError> {
    check_choice(
        "status",
        input.status.as_deref(),
        &["active", "review_due", "retired"],
        "active, review_due or retired",
    )?;
    let rows = store::compliance::list_obligations_tx(
        &mut *tx,
        ctx.tenant,
        input.framework.as_deref(),
        input.status.as_deref(),
        input.project_id,
        input.programme_id,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let links =
        store::compliance::list_control_obligation_links_tx(&mut *tx, ctx.tenant, None, None)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(Page {
        items: rows
            .iter()
            .map(|record| obligation_out(record, &links))
            .collect(),
        next_cursor: None,
    }))
}

// ── compliance.controls_* ────────────────────────────────────────────────────────────────

/// One control as the actions return it, with its mapped obligations.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlOut {
    /// Row id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Owner.
    pub owner_user_id: String,
    /// Test frequency.
    pub test_frequency: String,
    /// Implementation notes.
    pub implementation_notes: String,
    /// Implementation evidence.
    pub evidence: Value,
    /// draft | active | retired.
    pub status: String,
    /// The obligations this control maps to.
    pub obligation_ids: Vec<String>,
    /// The If-Match version.
    pub version: i64,
}

fn control_out(record: &ControlRecord, links: &[ControlObligationLinkRecord]) -> ControlOut {
    ControlOut {
        id: record.id.to_string(),
        title: record.title.clone(),
        description: record.description.clone(),
        owner_user_id: record.owner_user_id.to_string(),
        test_frequency: record.test_frequency.clone(),
        implementation_notes: record.implementation_notes.clone(),
        evidence: record.evidence.clone(),
        status: record.status.clone(),
        obligation_ids: links
            .iter()
            .filter(|link| link.control_id == record.id)
            .map(|link| link.obligation_id.to_string())
            .collect(),
        version: record.version,
    }
}

/// `compliance.controls_create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlCreateIn {
    /// Title.
    #[serde(default)]
    pub title: Option<String>,
    /// Description.
    #[serde(default)]
    pub description: String,
    /// Owner.
    #[serde(default)]
    pub owner_user_id: Option<Uuid>,
    /// Test frequency.
    #[serde(default)]
    pub test_frequency: Option<String>,
    /// Implementation notes.
    #[serde(default)]
    pub implementation_notes: String,
    /// Implementation evidence.
    #[serde(default = "empty_array")]
    pub evidence: Value,
    /// draft | active | retired.
    #[serde(default)]
    pub status: Option<String>,
}

#[crate::action(
    name = "compliance.controls_create",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_controls_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ControlCreateIn,
) -> Result<HandlerOutput<ControlOut>, ActionError> {
    check_choice(
        "status",
        input.status.as_deref(),
        &["draft", "active", "retired"],
        "draft, active or retired",
    )?;
    let new = NewControl {
        title: input.title,
        description: input.description,
        owner_user_id: input.owner_user_id,
        test_frequency: input.test_frequency,
        implementation_notes: input.implementation_notes,
        evidence: input.evidence,
        status: input.status,
    };
    let record = store::compliance::create_control_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_control.created",
        "compliance_control",
        record.id,
        json!({ "title": &record.title }),
    )
    .await?;
    Ok(HandlerOutput::created(control_out(&record, &[])).with_etag(etag_of(record.version)))
}

/// `compliance.controls_update`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlUpdateIn {
    /// The control.
    pub id: Uuid,
    /// title.
    #[serde(default)]
    pub title: Option<String>,
    /// description.
    #[serde(default)]
    pub description: Option<String>,
    /// owner_user_id.
    #[serde(default)]
    pub owner_user_id: Option<Uuid>,
    /// test_frequency.
    #[serde(default)]
    pub test_frequency: Option<String>,
    /// implementation_notes.
    #[serde(default)]
    pub implementation_notes: Option<String>,
    /// evidence.
    #[serde(default)]
    pub evidence: Option<Value>,
    /// status.
    #[serde(default)]
    pub status: Option<String>,
}

#[crate::action(
    name = "compliance.controls_update",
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
async fn compliance_controls_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ControlUpdateIn,
) -> Result<HandlerOutput<ControlOut>, ActionError> {
    let current = store::compliance::get_control_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance control"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    check_choice(
        "status",
        input.status.as_deref(),
        &["draft", "active", "retired"],
        "draft, active or retired",
    )?;
    check_non_blank(
        "title",
        input.title.as_deref(),
        "compliance_control_incomplete",
    )?;
    check_non_blank(
        "test_frequency",
        input.test_frequency.as_deref(),
        "compliance_control_incomplete",
    )?;
    let patch = ControlPatch {
        title: input.title,
        description: input.description,
        owner_user_id: input.owner_user_id,
        test_frequency: input.test_frequency,
        implementation_notes: input.implementation_notes,
        evidence: input.evidence,
        status: input.status,
    };
    let record = store::compliance::update_control_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &patch,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let links = store::compliance::list_control_obligation_links_tx(
        &mut *tx,
        ctx.tenant,
        Some(record.id),
        None,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_control.updated",
        "compliance_control",
        record.id,
        json!({ "status": &record.status }),
    )
    .await?;
    Ok(HandlerOutput::ok(control_out(&record, &links)).with_etag(etag_of(record.version)))
}

/// One control ↔ obligation mapping as returned.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlLinkOut {
    /// The link row.
    pub id: String,
    /// The control.
    pub control_id: String,
    /// The obligation.
    pub obligation_id: String,
    /// The row version.
    pub version: i64,
}

/// `compliance.controls_link`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlLinkIn {
    /// The control.
    pub control_id: Uuid,
    /// The obligation.
    pub obligation_id: Uuid,
}

#[crate::action(
    name = "compliance.controls_link",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_controls_link(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ControlLinkIn,
) -> Result<HandlerOutput<ControlLinkOut>, ActionError> {
    let record = store::compliance::link_control_obligation_tx(
        &mut *tx,
        ctx.tenant,
        input.control_id,
        input.obligation_id,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_control.linked",
        "compliance_control",
        record.control_id,
        json!({ "obligation_id": record.obligation_id.to_string() }),
    )
    .await?;
    Ok(HandlerOutput::ok(ControlLinkOut {
        id: record.id.to_string(),
        control_id: record.control_id.to_string(),
        obligation_id: record.obligation_id.to_string(),
        version: record.version,
    }))
}

#[crate::action(
    name = "compliance.controls_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_controls_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComplianceIdIn,
) -> Result<HandlerOutput<ControlOut>, ActionError> {
    let record = store::compliance::get_control_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance control"))?;
    let links = store::compliance::list_control_obligation_links_tx(
        &mut *tx,
        ctx.tenant,
        Some(record.id),
        None,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(control_out(&record, &links)).with_etag(etag_of(record.version)))
}

/// `compliance.controls_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlListIn {
    /// Filter by status.
    #[serde(default)]
    pub status: Option<String>,
    /// Filter to controls mapped to this obligation.
    #[serde(default)]
    pub obligation_id: Option<Uuid>,
}

#[crate::action(
    name = "compliance.controls_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_controls_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ControlListIn,
) -> Result<HandlerOutput<Page<ControlOut>>, ActionError> {
    check_choice(
        "status",
        input.status.as_deref(),
        &["draft", "active", "retired"],
        "draft, active or retired",
    )?;
    let rows = store::compliance::list_controls_tx(&mut *tx, ctx.tenant, input.status.as_deref())
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    let links = store::compliance::list_control_obligation_links_tx(
        &mut *tx,
        ctx.tenant,
        None,
        input.obligation_id,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let all_links = if input.obligation_id.is_some() {
        store::compliance::list_control_obligation_links_tx(&mut *tx, ctx.tenant, None, None)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?
    } else {
        links.clone()
    };
    let allowed_ids: Option<Vec<Uuid>> = input
        .obligation_id
        .map(|_| links.iter().map(|link| link.control_id).collect());
    let items = rows
        .iter()
        .filter(|record| {
            allowed_ids
                .as_ref()
                .is_none_or(|ids| ids.contains(&record.id))
        })
        .map(|record| control_out(record, &all_links))
        .collect();
    Ok(HandlerOutput::ok(Page {
        items,
        next_cursor: None,
    }))
}

// ── compliance.assessments_* ─────────────────────────────────────────────────────────────

/// One control test as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlTestOut {
    /// Row id.
    pub id: String,
    /// The assessment.
    pub assessment_id: String,
    /// The control.
    pub control_id: String,
    /// pass | fail | partial | not_tested | not_applicable | unmeasured.
    pub result: String,
    /// Evidence reference.
    pub evidence_ref: String,
    /// Evidence notes.
    pub evidence_notes: String,
    /// Who tested.
    pub tested_by: String,
    /// When tested.
    pub tested_at: DateTime<Utc>,
    /// The If-Match version.
    pub version: i64,
}

fn control_test_out(record: &ControlTestRecord) -> ControlTestOut {
    ControlTestOut {
        id: record.id.to_string(),
        assessment_id: record.assessment_id.to_string(),
        control_id: record.control_id.to_string(),
        result: record.result.clone(),
        evidence_ref: record.evidence_ref.clone(),
        evidence_notes: record.evidence_notes.clone(),
        tested_by: record.tested_by.to_string(),
        tested_at: record.tested_at,
        version: record.version,
    }
}

/// One assessment as the actions return it, with the tests recorded so far.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AssessmentOut {
    /// Row id.
    pub id: String,
    /// Optional programme scope.
    pub programme_id: Option<String>,
    /// Optional project scope.
    pub project_id: Option<String>,
    /// Period start.
    pub period_start: NaiveDate,
    /// Period end.
    pub period_end: NaiveDate,
    /// Criteria.
    pub criteria: String,
    /// in_progress | complete | closed.
    pub status: String,
    /// The assessor.
    pub assessor_user_id: String,
    /// When started.
    pub started_at: DateTime<Utc>,
    /// When completed.
    pub completed_at: Option<DateTime<Utc>>,
    /// The control tests recorded in this assessment, per control.
    pub tests: Vec<ControlTestOut>,
    /// The If-Match version.
    pub version: i64,
}

fn assessment_out(record: &AssessmentRecord, tests: &[ControlTestRecord]) -> AssessmentOut {
    AssessmentOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.map(|id| id.to_string()),
        project_id: record.project_id.map(|id| id.to_string()),
        period_start: record.period_start,
        period_end: record.period_end,
        criteria: record.criteria.clone(),
        status: record.status.clone(),
        assessor_user_id: record.assessor_user_id.to_string(),
        started_at: record.started_at,
        completed_at: record.completed_at,
        tests: tests.iter().map(control_test_out).collect(),
        version: record.version,
    }
}

const TEST_RESULTS: [&str; 6] = [
    "pass",
    "fail",
    "partial",
    "not_tested",
    "not_applicable",
    "unmeasured",
];

/// `compliance.assessments_start`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AssessmentStartIn {
    /// Programme scope.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// Project scope.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Period start.
    #[serde(default)]
    pub period_start: Option<NaiveDate>,
    /// Period end.
    #[serde(default)]
    pub period_end: Option<NaiveDate>,
    /// Criteria.
    #[serde(default)]
    pub criteria: Option<String>,
    /// The assessor; the caller when omitted.
    #[serde(default)]
    pub assessor_user_id: Option<Uuid>,
}

#[crate::action(
    name = "compliance.assessments_start",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_assessments_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AssessmentStartIn,
) -> Result<HandlerOutput<AssessmentOut>, ActionError> {
    let assessor = input.assessor_user_id.unwrap_or(ctx.actor_id);
    let new = NewAssessment {
        programme_id: input.programme_id,
        project_id: input.project_id,
        period_start: input.period_start,
        period_end: input.period_end,
        criteria: input.criteria,
        assessor_user_id: assessor,
    };
    let record = store::compliance::start_assessment_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_assessment.started",
        "compliance_assessment",
        record.id,
        json!({ "period_start": record.period_start.to_string(), "period_end": record.period_end.to_string() }),
    )
    .await?;
    Ok(HandlerOutput::created(assessment_out(&record, &[])).with_etag(etag_of(record.version)))
}

/// `compliance.assessments_record_test`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RecordTestIn {
    /// The assessment.
    pub assessment_id: Uuid,
    /// The control tested.
    pub control_id: Uuid,
    /// pass | fail | partial | not_tested | not_applicable | unmeasured.
    #[serde(default)]
    pub result: Option<String>,
    /// Evidence reference.
    #[serde(default)]
    pub evidence_ref: String,
    /// Evidence notes.
    #[serde(default)]
    pub evidence_notes: String,
}

#[crate::action(
    name = "compliance.assessments_record_test",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_assessments_record_test(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RecordTestIn,
) -> Result<HandlerOutput<ControlTestOut>, ActionError> {
    check_choice(
        "result",
        input.result.as_deref(),
        &TEST_RESULTS,
        "pass, fail, partial, not_tested, not_applicable or unmeasured",
    )?;
    let new = NewControlTest {
        assessment_id: input.assessment_id,
        control_id: input.control_id,
        result: input.result,
        evidence_ref: input.evidence_ref,
        evidence_notes: input.evidence_notes,
        tested_by: ctx.actor_id,
    };
    let record = store::compliance::record_control_test_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_control_test.recorded",
        "compliance_assessment",
        record.assessment_id,
        json!({ "control_id": record.control_id.to_string(), "result": &record.result }),
    )
    .await?;
    Ok(HandlerOutput::ok(control_test_out(&record)).with_etag(etag_of(record.version)))
}

#[crate::action(
    name = "compliance.assessments_complete",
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
async fn compliance_assessments_complete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComplianceIdIn,
) -> Result<HandlerOutput<AssessmentOut>, ActionError> {
    let current = store::compliance::get_assessment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance assessment"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    let record = store::compliance::complete_assessment_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let tests = store::compliance::list_control_tests_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_assessment.completed",
        "compliance_assessment",
        record.id,
        json!({ "status": &record.status }),
    )
    .await?;
    Ok(HandlerOutput::ok(assessment_out(&record, &tests)).with_etag(etag_of(record.version)))
}

#[crate::action(
    name = "compliance.assessments_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_assessments_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComplianceIdIn,
) -> Result<HandlerOutput<AssessmentOut>, ActionError> {
    let record = store::compliance::get_assessment_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance assessment"))?;
    let tests = store::compliance::list_control_tests_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(assessment_out(&record, &tests)).with_etag(etag_of(record.version)))
}

/// `compliance.assessments_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AssessmentListIn {
    /// Filter by status.
    #[serde(default)]
    pub status: Option<String>,
    /// Filter by project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Filter by programme.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
}

#[crate::action(
    name = "compliance.assessments_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_assessments_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AssessmentListIn,
) -> Result<HandlerOutput<Page<AssessmentOut>>, ActionError> {
    check_choice(
        "status",
        input.status.as_deref(),
        &["in_progress", "complete", "closed"],
        "in_progress, complete or closed",
    )?;
    let rows = store::compliance::list_assessments_tx(
        &mut *tx,
        ctx.tenant,
        input.status.as_deref(),
        input.project_id,
        input.programme_id,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let mut items = Vec::with_capacity(rows.len());
    for record in &rows {
        let tests = store::compliance::list_control_tests_tx(&mut *tx, ctx.tenant, record.id)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?;
        items.push(assessment_out(record, &tests));
    }
    Ok(HandlerOutput::ok(Page {
        items,
        next_cursor: None,
    }))
}

// ── compliance.findings_* ────────────────────────────────────────────────────────────────

/// One finding as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FindingOut {
    /// Row id.
    pub id: String,
    /// The assessment, if any.
    pub assessment_id: Option<String>,
    /// The control, if any.
    pub control_id: Option<String>,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// low | medium | high | critical.
    pub severity: String,
    /// open | in_remediation | closed.
    pub status: String,
    /// The owner.
    pub owner_user_id: String,
    /// Due date.
    pub due_on: NaiveDate,
    /// Root cause.
    pub root_cause: String,
    /// Closure evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closure_evidence: Option<Value>,
    /// Who closed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_by: Option<String>,
    /// When it closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
}

fn finding_out(record: &FindingRecord) -> FindingOut {
    FindingOut {
        id: record.id.to_string(),
        assessment_id: record.assessment_id.map(|id| id.to_string()),
        control_id: record.control_id.map(|id| id.to_string()),
        title: record.title.clone(),
        description: record.description.clone(),
        severity: record.severity.clone(),
        status: record.status.clone(),
        owner_user_id: record.owner_user_id.to_string(),
        due_on: record.due_on,
        root_cause: record.root_cause.clone(),
        closure_evidence: record.closure_evidence.clone(),
        closed_by: record.closed_by.map(|id| id.to_string()),
        closed_at: record.closed_at,
        version: record.version,
    }
}

const SEVERITIES: [&str; 4] = ["low", "medium", "high", "critical"];

/// `compliance.findings_create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FindingCreateIn {
    /// The assessment, if any.
    #[serde(default)]
    pub assessment_id: Option<Uuid>,
    /// The control, if any.
    #[serde(default)]
    pub control_id: Option<Uuid>,
    /// Title.
    #[serde(default)]
    pub title: Option<String>,
    /// Description.
    #[serde(default)]
    pub description: String,
    /// low | medium | high | critical.
    #[serde(default)]
    pub severity: Option<String>,
    /// The owner.
    #[serde(default)]
    pub owner_user_id: Option<Uuid>,
    /// Due date.
    #[serde(default)]
    pub due_on: Option<NaiveDate>,
    /// Root cause.
    #[serde(default)]
    pub root_cause: Option<String>,
}

#[crate::action(
    name = "compliance.findings_create",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_findings_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FindingCreateIn,
) -> Result<HandlerOutput<FindingOut>, ActionError> {
    check_choice(
        "severity",
        input.severity.as_deref(),
        &SEVERITIES,
        "low, medium, high or critical",
    )?;
    let new = NewFinding {
        assessment_id: input.assessment_id,
        control_id: input.control_id,
        title: input.title,
        description: input.description,
        severity: input.severity,
        owner_user_id: input.owner_user_id,
        due_on: input.due_on,
        root_cause: input.root_cause,
    };
    let record = store::compliance::create_finding_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_finding.created",
        "compliance_finding",
        record.id,
        json!({ "severity": &record.severity }),
    )
    .await?;
    Ok(HandlerOutput::created(finding_out(&record)).with_etag(etag_of(record.version)))
}

/// `compliance.findings_update`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FindingUpdateIn {
    /// The finding.
    pub id: Uuid,
    /// title.
    #[serde(default)]
    pub title: Option<String>,
    /// description.
    #[serde(default)]
    pub description: Option<String>,
    /// severity.
    #[serde(default)]
    pub severity: Option<String>,
    /// open | in_remediation (closure goes through verify_close).
    #[serde(default)]
    pub status: Option<String>,
    /// owner_user_id.
    #[serde(default)]
    pub owner_user_id: Option<Uuid>,
    /// due_on.
    #[serde(default)]
    pub due_on: Option<NaiveDate>,
    /// root_cause.
    #[serde(default)]
    pub root_cause: Option<String>,
}

#[crate::action(
    name = "compliance.findings_update",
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
async fn compliance_findings_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FindingUpdateIn,
) -> Result<HandlerOutput<FindingOut>, ActionError> {
    let current = store::compliance::get_finding_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance finding"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    if input.status.as_deref() == Some("closed") {
        return Err(invalid(
            "status",
            "finding_close_requires_verify",
            "a finding closes only through compliance.findings_verify_close",
        ));
    }
    check_choice(
        "status",
        input.status.as_deref(),
        &["open", "in_remediation"],
        "open or in_remediation",
    )?;
    check_choice(
        "severity",
        input.severity.as_deref(),
        &SEVERITIES,
        "low, medium, high or critical",
    )?;
    check_non_blank(
        "title",
        input.title.as_deref(),
        "compliance_finding_incomplete",
    )?;
    check_non_blank(
        "root_cause",
        input.root_cause.as_deref(),
        "compliance_finding_incomplete",
    )?;
    let patch = FindingPatch {
        title: input.title,
        description: input.description,
        severity: input.severity,
        status: input.status,
        owner_user_id: input.owner_user_id,
        due_on: input.due_on,
        root_cause: input.root_cause,
    };
    let record = store::compliance::update_finding_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &patch,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_finding.updated",
        "compliance_finding",
        record.id,
        json!({ "status": &record.status }),
    )
    .await?;
    Ok(HandlerOutput::ok(finding_out(&record)).with_etag(etag_of(record.version)))
}

/// `compliance.findings_verify_close`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FindingVerifyCloseIn {
    /// The finding.
    pub id: Uuid,
    /// The closure evidence.
    #[serde(default)]
    pub closure_evidence: Option<Value>,
}

#[crate::action(
    name = "compliance.findings_verify_close",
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
async fn compliance_findings_verify_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FindingVerifyCloseIn,
) -> Result<HandlerOutput<FindingOut>, ActionError> {
    let current = store::compliance::get_finding_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance finding"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    let evidence = input.closure_evidence.unwrap_or(Value::Null);
    let record = store::compliance::verify_close_finding_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &evidence,
        ctx.actor_id,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_finding.closed",
        "compliance_finding",
        record.id,
        json!({ "closed_by": ctx.actor_id.to_string() }),
    )
    .await?;
    Ok(HandlerOutput::ok(finding_out(&record)).with_etag(etag_of(record.version)))
}

#[crate::action(
    name = "compliance.findings_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_findings_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComplianceIdIn,
) -> Result<HandlerOutput<FindingOut>, ActionError> {
    let record = store::compliance::get_finding_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance finding"))?;
    Ok(HandlerOutput::ok(finding_out(&record)).with_etag(etag_of(record.version)))
}

/// `compliance.findings_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FindingListIn {
    /// Filter by status.
    #[serde(default)]
    pub status: Option<String>,
    /// Filter by severity.
    #[serde(default)]
    pub severity: Option<String>,
    /// Filter by assessment.
    #[serde(default)]
    pub assessment_id: Option<Uuid>,
}

#[crate::action(
    name = "compliance.findings_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_findings_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FindingListIn,
) -> Result<HandlerOutput<Page<FindingOut>>, ActionError> {
    check_choice(
        "status",
        input.status.as_deref(),
        &["open", "in_remediation", "closed"],
        "open, in_remediation or closed",
    )?;
    check_choice(
        "severity",
        input.severity.as_deref(),
        &SEVERITIES,
        "low, medium, high or critical",
    )?;
    let rows = store::compliance::list_findings_tx(
        &mut *tx,
        ctx.tenant,
        input.status.as_deref(),
        input.severity.as_deref(),
        input.assessment_id,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(Page {
        items: rows.iter().map(finding_out).collect(),
        next_cursor: None,
    }))
}

// ── compliance.capa_* ────────────────────────────────────────────────────────────────────

/// One CAPA action as returned.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapaActionOut {
    /// Row id.
    pub id: String,
    /// The finding.
    pub finding_id: String,
    /// Description.
    pub description: String,
    /// Owner.
    pub owner_user_id: String,
    /// Due date.
    pub due_on: NaiveDate,
    /// open | in_progress | done | verified.
    pub status: String,
    /// Linked WBS work package.
    pub work_package_id: Option<String>,
    /// Linked card.
    pub card_id: Option<String>,
    /// Evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Value>,
    /// Who verified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_by: Option<String>,
    /// When verified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
}

fn capa_out(record: &CapaActionRecord) -> CapaActionOut {
    CapaActionOut {
        id: record.id.to_string(),
        finding_id: record.finding_id.to_string(),
        description: record.description.clone(),
        owner_user_id: record.owner_user_id.to_string(),
        due_on: record.due_on,
        status: record.status.clone(),
        work_package_id: record.work_package_id.map(|id| id.to_string()),
        card_id: record.card_id.map(|id| id.to_string()),
        evidence: record.evidence.clone(),
        verified_by: record.verified_by.map(|id| id.to_string()),
        verified_at: record.verified_at,
        version: record.version,
    }
}

/// `compliance.capa_create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapaCreateIn {
    /// The finding.
    #[serde(default)]
    pub finding_id: Option<Uuid>,
    /// Description.
    #[serde(default)]
    pub description: Option<String>,
    /// Owner.
    #[serde(default)]
    pub owner_user_id: Option<Uuid>,
    /// Due date.
    #[serde(default)]
    pub due_on: Option<NaiveDate>,
    /// Linked WBS work package.
    #[serde(default)]
    pub work_package_id: Option<Uuid>,
    /// Linked card.
    #[serde(default)]
    pub card_id: Option<Uuid>,
    /// Evidence.
    #[serde(default)]
    pub evidence: Option<Value>,
}

#[crate::action(
    name = "compliance.capa_create",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_capa_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapaCreateIn,
) -> Result<HandlerOutput<CapaActionOut>, ActionError> {
    let new = NewCapaAction {
        finding_id: input.finding_id,
        description: input.description,
        owner_user_id: input.owner_user_id,
        due_on: input.due_on,
        work_package_id: input.work_package_id,
        card_id: input.card_id,
        evidence: input.evidence,
    };
    let record = store::compliance::create_capa_action_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_capa_action.created",
        "compliance_capa_action",
        record.id,
        json!({ "finding_id": record.finding_id.to_string() }),
    )
    .await?;
    Ok(HandlerOutput::created(capa_out(&record)).with_etag(etag_of(record.version)))
}

/// `compliance.capa_update`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapaUpdateIn {
    /// The CAPA action.
    pub id: Uuid,
    /// description.
    #[serde(default)]
    pub description: Option<String>,
    /// owner_user_id.
    #[serde(default)]
    pub owner_user_id: Option<Uuid>,
    /// due_on.
    #[serde(default)]
    pub due_on: Option<NaiveDate>,
    /// open | in_progress | done | verified.
    #[serde(default)]
    pub status: Option<String>,
    /// work_package_id.
    #[serde(default)]
    pub work_package_id: Option<Uuid>,
    /// card_id.
    #[serde(default)]
    pub card_id: Option<Uuid>,
    /// evidence.
    #[serde(default)]
    pub evidence: Option<Value>,
}

#[crate::action(
    name = "compliance.capa_update",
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
async fn compliance_capa_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapaUpdateIn,
) -> Result<HandlerOutput<CapaActionOut>, ActionError> {
    let current = store::compliance::get_capa_action_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("CAPA action"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    check_choice(
        "status",
        input.status.as_deref(),
        &["open", "in_progress", "done", "verified"],
        "open, in_progress, done or verified",
    )?;
    check_non_blank(
        "description",
        input.description.as_deref(),
        "compliance_capa_incomplete",
    )?;
    let patch = CapaPatch {
        description: input.description,
        owner_user_id: input.owner_user_id,
        due_on: input.due_on,
        status: input.status,
        work_package_id: input.work_package_id,
        card_id: input.card_id,
        evidence: input.evidence,
    };
    let record = store::compliance::update_capa_action_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        ctx.actor_id,
        &patch,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_capa_action.updated",
        "compliance_capa_action",
        record.id,
        json!({ "status": &record.status }),
    )
    .await?;
    Ok(HandlerOutput::ok(capa_out(&record)).with_etag(etag_of(record.version)))
}

#[crate::action(
    name = "compliance.capa_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_capa_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComplianceIdIn,
) -> Result<HandlerOutput<CapaActionOut>, ActionError> {
    let record = store::compliance::get_capa_action_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("CAPA action"))?;
    Ok(HandlerOutput::ok(capa_out(&record)).with_etag(etag_of(record.version)))
}

/// `compliance.capa_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapaListIn {
    /// Filter by finding.
    #[serde(default)]
    pub finding_id: Option<Uuid>,
    /// Filter by status.
    #[serde(default)]
    pub status: Option<String>,
}

#[crate::action(
    name = "compliance.capa_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_capa_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapaListIn,
) -> Result<HandlerOutput<Page<CapaActionOut>>, ActionError> {
    check_choice(
        "status",
        input.status.as_deref(),
        &["open", "in_progress", "done", "verified"],
        "open, in_progress, done or verified",
    )?;
    let rows = store::compliance::list_capa_actions_tx(
        &mut *tx,
        ctx.tenant,
        input.finding_id,
        input.status.as_deref(),
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(Page {
        items: rows.iter().map(capa_out).collect(),
        next_cursor: None,
    }))
}

// ── compliance.exceptions_* ──────────────────────────────────────────────────────────────

/// One exception as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExceptionOut {
    /// Row id.
    pub id: String,
    /// The project scope, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// The control, if any.
    pub control_id: Option<String>,
    /// The obligation, if any.
    pub obligation_id: Option<String>,
    /// The accepting owner.
    pub accepting_owner_user_id: String,
    /// Who requested.
    pub requested_by: String,
    /// Reason.
    pub reason: String,
    /// Compensating control.
    pub compensating_control: String,
    /// low | medium | high | critical.
    pub risk_level: String,
    /// Expiry date.
    pub expires_on: NaiveDate,
    /// Computed status: open | active | expiring | expired | rejected | closed.
    pub status: String,
    /// The approval row.
    pub approval_id: Option<String>,
    /// The approval's status.
    pub approval_status: Option<String>,
    /// Closure evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closure_evidence: Option<Value>,
    /// Who closed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_by: Option<String>,
    /// When closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
}

fn exception_out(record: &ExceptionRecord) -> ExceptionOut {
    ExceptionOut {
        id: record.id.to_string(),
        project_id: record.project_id.map(|id| id.to_string()),
        control_id: record.control_id.map(|id| id.to_string()),
        obligation_id: record.obligation_id.map(|id| id.to_string()),
        accepting_owner_user_id: record.accepting_owner_user_id.to_string(),
        requested_by: record.requested_by.to_string(),
        reason: record.reason.clone(),
        compensating_control: record.compensating_control.clone(),
        risk_level: record.risk_level.clone(),
        expires_on: record.expires_on,
        status: record.status.clone(),
        approval_id: record.approval_id.map(|id| id.to_string()),
        approval_status: record.approval_status.clone(),
        closure_evidence: record.closure_evidence.clone(),
        closed_by: record.closed_by.map(|id| id.to_string()),
        closed_at: record.closed_at,
        version: record.version,
    }
}

/// `compliance.exceptions_request`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExceptionRequestIn {
    /// The project scope; inherited from the obligation or control when omitted.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The control, if any.
    #[serde(default)]
    pub control_id: Option<Uuid>,
    /// The obligation, if any.
    #[serde(default)]
    pub obligation_id: Option<Uuid>,
    /// The accepting owner.
    #[serde(default)]
    pub accepting_owner_user_id: Option<Uuid>,
    /// Why the deviation is accepted.
    #[serde(default)]
    pub reason: Option<String>,
    /// The compensating control.
    #[serde(default)]
    pub compensating_control: Option<String>,
    /// low | medium | high | critical.
    #[serde(default)]
    pub risk_level: Option<String>,
    /// The expiry date (must be in the future).
    #[serde(default)]
    pub expires_on: Option<NaiveDate>,
    /// The approved board or gate decision for a high or critical risk exception. Required for
    /// `high` and `critical`; low and medium follow their policy-driven `compliance_exception`
    /// gate opened by this action.
    #[serde(default)]
    pub approval_id: Option<Uuid>,
}

/// Validate the approved board/gate decision named for a high or critical risk exception and
/// return its id. `previous` refuses reusing the same decision when a renewal needs a fresh one.
/// The decision must be admissible ([`store::approval::rests_on_admissible_decisions_tx`]): a
/// person's, one under a published delegation, or those of the seats in the board's sitting.
/// The decision is bound to the exception's scope: a project-scoped exception needs an approval
/// bound to that project or to another project of the same programme, and a tenant-level
/// exception needs a tenant-level approval.
async fn require_board_approval_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    approval_id: Option<Uuid>,
    previous: Option<Uuid>,
    exception_project: Option<Uuid>,
) -> Result<Uuid, ActionError> {
    let approval_id = approval_id.ok_or_else(|| {
        ActionError::new(
            409,
            "board_approval_required",
            "a high or critical risk exception needs an approved board or gate decision",
        )
    })?;
    let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| approval_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("board decision"))?;
    if !store::approval::BOARD_GATES.contains(&record.approval.gate.as_str())
        || record.approval.status != conveyor_domain::ApprovalStatus::Approved
    {
        return Err(ActionError::new(
            409,
            "board_approval_invalid",
            "the approval is not an approved board or gate decision",
        ));
    }
    let admissible =
        store::approval::rests_on_admissible_decisions_tx(&mut *tx, ctx.tenant, approval_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "compliance: read the decisions of the board's approval");
                ActionError::internal()
            })?;
    if !admissible {
        return Err(ActionError::new(
            409,
            "board_approval_invalid",
            "the approval carries no decision by a person, under a published delegation or by the \
             seats of the board's sitting",
        ));
    }
    if previous == Some(approval_id) {
        return Err(ActionError::new(
            409,
            "board_approval_invalid",
            "renewing a high or critical risk exception needs a fresh approved board or gate decision",
        ));
    }
    let approval_project = record.approval.project_id;
    let scope_matches = match (exception_project, approval_project) {
        (None, None) => true,
        (Some(exception_project), Some(approval_project)) => {
            exception_project == approval_project
                || store::compliance::projects_share_programme_tx(
                    &mut *tx,
                    ctx.tenant,
                    exception_project,
                    approval_project,
                )
                .await
                .map_err(|error| compliance_error(error, ctx.action))?
        }
        _ => false,
    };
    if !scope_matches {
        return Err(ActionError::new(
            409,
            "board_approval_invalid",
            "the approval is not scoped to the exception's project or programme",
        ));
    }
    Ok(approval_id)
}

/// The `required_decisions` floor for the `compliance_exception` gate from the tenant policy.
async fn exception_gate_quorum_tx(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
) -> Result<u16, ActionError> {
    match store::approval_policy::get(&mut *tx, tenant, "compliance_exception").await {
        Ok(Some(policy)) => Ok(policy.required_decisions),
        Ok(None) => Ok(1),
        Err(store::approval_policy::ApprovalPolicyStoreError::Database(error)) => {
            tracing::error!(%error, "compliance: read the exception gate policy");
            Err(ActionError::internal())
        }
        Err(other) => {
            tracing::error!(%other, "compliance: unreadable exception gate policy");
            Err(ActionError::internal())
        }
    }
}

#[crate::action(
    name = "compliance.exceptions_request",
    version = 1,
    kind = "internal",
    scopes = ["governance:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_exceptions_request(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExceptionRequestIn,
) -> Result<HandlerOutput<ExceptionOut>, ActionError> {
    check_choice(
        "risk_level",
        input.risk_level.as_deref(),
        &SEVERITIES,
        "low, medium, high or critical",
    )?;
    let high_risk = matches!(
        input.risk_level.as_deref().map(str::trim).unwrap_or(""),
        "high" | "critical"
    );
    // High or critical risk validates its board/gate decision before anything is written; the
    // exception's effective project scope (explicit, or inherited like the store will do) binds
    // which board decision can authorise it.
    let high_risk_project = if high_risk {
        store::compliance::resolve_exception_project_tx(
            &mut *tx,
            ctx.tenant,
            input.project_id,
            input.control_id,
            input.obligation_id,
        )
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
    } else {
        input.project_id
    };
    let board_approval = if high_risk {
        Some(
            require_board_approval_tx(&mut *tx, &ctx, input.approval_id, None, high_risk_project)
                .await?,
        )
    } else {
        None
    };
    let new = NewException {
        project_id: input.project_id,
        control_id: input.control_id,
        obligation_id: input.obligation_id,
        accepting_owner_user_id: input.accepting_owner_user_id,
        reason: input.reason,
        compensating_control: input.compensating_control,
        risk_level: input.risk_level,
        expires_on: input.expires_on,
    };
    let created = store::compliance::create_exception_tx(&mut *tx, ctx.tenant, ctx.actor_id, &new)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    let approval_id = if let Some(board_approval) = board_approval {
        // The board decision is attached to the exception as its governing approval so the
        // computed status is active against it.
        board_approval
    } else {
        let required_decisions = exception_gate_quorum_tx(&mut *tx, ctx.tenant).await?;
        let approval = store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: created.project_id,
            eval_id: None,
            gate: "compliance_exception".to_owned(),
            kind: "gate".to_owned(),
            required_decisions: required_decisions.max(1),
            requested_by: Some(ctx.actor_id),
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({
                "subject_kind": "compliance_exception",
                "subject_id": created.id.to_string(),
                "description": format!("Compliance exception: {}", created.reason),
            }),
        };
        store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &approval)
            .await
            .map_err(|error| approval_error(error, ctx.action))?
            .id
    };
    let record =
        store::compliance::set_exception_approval_tx(&mut *tx, ctx.tenant, created.id, approval_id)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_exception.requested",
        "compliance_exception",
        record.id,
        json!({ "approval_id": approval_id.to_string() }),
    )
    .await?;
    Ok(HandlerOutput::created(exception_out(&record)).with_etag(etag_of(record.version)))
}

/// `compliance.exceptions_close`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExceptionCloseIn {
    /// The exception.
    pub id: Uuid,
    /// The closure evidence.
    #[serde(default)]
    pub closure_evidence: Option<Value>,
}

#[crate::action(
    name = "compliance.exceptions_close",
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
async fn compliance_exceptions_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExceptionCloseIn,
) -> Result<HandlerOutput<ExceptionOut>, ActionError> {
    let current = store::compliance::get_exception_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance exception"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    let evidence = input.closure_evidence.unwrap_or(Value::Null);
    let record = store::compliance::close_exception_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        ctx.actor_id,
        &evidence,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_exception.closed",
        "compliance_exception",
        record.id,
        json!({ "closed_by": ctx.actor_id.to_string() }),
    )
    .await?;
    Ok(HandlerOutput::ok(exception_out(&record)).with_etag(etag_of(record.version)))
}

/// `compliance.exceptions_renew`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExceptionRenewIn {
    /// The exception.
    pub id: Uuid,
    /// The new future expiry date.
    #[serde(default)]
    pub expires_on: Option<NaiveDate>,
    /// The fresh approved board or gate decision for a high or critical risk exception.
    /// Required for `high` and `critical`; low and medium open a fresh `compliance_exception`
    /// approval row instead.
    #[serde(default)]
    pub approval_id: Option<Uuid>,
}

#[crate::action(
    name = "compliance.exceptions_renew",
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
async fn compliance_exceptions_renew(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExceptionRenewIn,
) -> Result<HandlerOutput<ExceptionOut>, ActionError> {
    let current = store::compliance::get_exception_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance exception"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    // Only the accepting owner or the requester may ask for an extension; the fresh approval
    // still decides whether the extension takes effect.
    if ctx.actor_id != current.accepting_owner_user_id && ctx.actor_id != current.requested_by {
        return Err(ActionError::new(
            409,
            "exception_renewal_not_authorized",
            "only the exception's accepting owner or requester may renew it",
        ));
    }
    if matches!(current.status.as_str(), "closed" | "rejected") {
        return Err(compliance_error(
            ComplianceRule::ExceptionAlreadyClosed.into(),
            ctx.action,
        ));
    }
    let expires_on = input.expires_on.ok_or_else(|| {
        invalid(
            "expires_on",
            "expires_on_required",
            "renewing an exception needs a new future expiry date",
        )
    })?;
    if expires_on <= Utc::now().date_naive() {
        return Err(invalid(
            "expires_on",
            "expiry_not_future",
            "the exception expiry must be in the future",
        ));
    }
    let approval_id = if matches!(current.risk_level.as_str(), "high" | "critical") {
        // A high or critical risk renewal requires a fresh approved board or gate decision; the
        // old decision cannot silently carry the extension.
        require_board_approval_tx(
            &mut *tx,
            &ctx,
            input.approval_id,
            current.approval_id,
            current.project_id,
        )
        .await?
    } else {
        let required_decisions = exception_gate_quorum_tx(&mut *tx, ctx.tenant).await?;
        let approval = store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: current.project_id,
            eval_id: None,
            gate: "compliance_exception".to_owned(),
            kind: "gate".to_owned(),
            required_decisions: required_decisions.max(1),
            requested_by: Some(ctx.actor_id),
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({
                "subject_kind": "compliance_exception",
                "subject_id": current.id.to_string(),
                "renewal": true,
                "description": format!("Compliance exception renewal: {}", current.reason),
            }),
        };
        store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &approval)
            .await
            .map_err(|error| approval_error(error, ctx.action))?
            .id
    };
    let record = store::compliance::renew_exception_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        expires_on,
        approval_id,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "compliance_exception.renewed",
        "compliance_exception",
        record.id,
        json!({
            "expires_on": record.expires_on.to_string(),
            "approval_id": approval_id.to_string(),
        }),
    )
    .await?;
    Ok(HandlerOutput::ok(exception_out(&record)).with_etag(etag_of(record.version)))
}

#[crate::action(
    name = "compliance.exceptions_get",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_exceptions_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComplianceIdIn,
) -> Result<HandlerOutput<ExceptionOut>, ActionError> {
    let record = store::compliance::get_exception_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("compliance exception"))?;
    Ok(HandlerOutput::ok(exception_out(&record)).with_etag(etag_of(record.version)))
}

/// `compliance.exceptions_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExceptionListIn {
    /// Filter by computed status: open | active | expiring | expired | closed.
    #[serde(default)]
    pub status: Option<String>,
    /// Filter by control.
    #[serde(default)]
    pub control_id: Option<Uuid>,
    /// Filter by obligation.
    #[serde(default)]
    pub obligation_id: Option<Uuid>,
}

#[crate::action(
    name = "compliance.exceptions_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_exceptions_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExceptionListIn,
) -> Result<HandlerOutput<Page<ExceptionOut>>, ActionError> {
    check_choice(
        "status",
        input.status.as_deref(),
        &[
            "open", "active", "expiring", "expired", "rejected", "closed",
        ],
        "open, active, expiring, expired, rejected or closed",
    )?;
    let rows = store::compliance::list_exceptions_tx(
        &mut *tx,
        ctx.tenant,
        input.status.as_deref(),
        input.control_id,
        input.obligation_id,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(Page {
        items: rows.iter().map(exception_out).collect(),
        next_cursor: None,
    }))
}

// ── governance lifecycle extensions ──────────────────────────────────────────────────────

/// A governance body as `governance.bodies_update` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GovernanceBodyOut {
    /// Row id.
    pub id: String,
    /// architecture_board | design_board | other.
    pub kind: String,
    /// Stable key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// The charter.
    pub charter: String,
    /// The commissioning authority.
    pub commissioning_authority: String,
    /// Decision limits.
    pub decision_limits: Value,
    /// Members.
    pub members: Value,
    /// The forum type the body's sittings use.
    pub meeting_type_key: Option<String>,
    /// draft | active | retired.
    pub status: String,
    /// The If-Match version.
    pub version: i64,
}

fn body_out(record: &store::architecture::GovernanceBodyRecord) -> GovernanceBodyOut {
    GovernanceBodyOut {
        id: record.id.to_string(),
        kind: record.kind.clone(),
        key: record.key.clone(),
        name: record.name.clone(),
        charter: record.charter.clone(),
        commissioning_authority: record.commissioning_authority.clone(),
        decision_limits: record.decision_limits.clone(),
        members: record.members.clone(),
        meeting_type_key: record.meeting_type_key.clone(),
        status: record.status.clone(),
        version: record.version,
    }
}

/// `governance.bodies_update`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BodyUpdateIn {
    /// The body.
    pub id: Uuid,
    /// Display name.
    #[serde(default)]
    pub name: Option<String>,
    /// The charter.
    #[serde(default)]
    pub charter: Option<String>,
    /// The commissioning authority.
    #[serde(default)]
    pub commissioning_authority: Option<String>,
    /// Decision limits.
    #[serde(default)]
    pub decision_limits: Option<Value>,
    /// Members.
    #[serde(default)]
    pub members: Option<Value>,
    /// The forum type the body's sittings use.
    #[serde(default)]
    pub meeting_type_key: Option<String>,
    /// draft | active | retired.
    #[serde(default)]
    pub status: Option<String>,
}

#[crate::action(
    name = "governance.bodies_update",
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
async fn governance_bodies_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BodyUpdateIn,
) -> Result<HandlerOutput<GovernanceBodyOut>, ActionError> {
    let current = store::architecture::get_body_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| crate::architecture::architecture_error_for_compliance(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("governance body"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    check_choice(
        "status",
        input.status.as_deref(),
        &["draft", "active", "retired"],
        "draft, active or retired",
    )?;
    check_non_blank("name", input.name.as_deref(), "invalid_value")?;
    check_non_blank(
        "meeting_type_key",
        input.meeting_type_key.as_deref(),
        "invalid_value",
    )?;
    let patch = store::architecture::BodyPatch {
        name: input.name,
        charter: input.charter,
        commissioning_authority: input.commissioning_authority,
        decision_limits: input.decision_limits,
        members: input.members,
        meeting_type_key: input.meeting_type_key,
        status: input.status,
    };
    let record = store::architecture::update_body_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &patch,
    )
    .await
    .map_err(|error| crate::architecture::architecture_error_for_compliance(error, ctx.action))?;
    emit_compliance_event(
        &mut *tx,
        &ctx,
        "governance_body.updated",
        "governance_body",
        record.id,
        json!({ "status": &record.status }),
    )
    .await?;
    Ok(HandlerOutput::ok(body_out(&record)).with_etag(etag_of(record.version)))
}

/// One policy row as `governance.policies_*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PolicyOut {
    /// `<kind>:<key>`.
    pub id: String,
    /// approval_policy | decision_policy | meeting_type.
    pub kind: String,
    /// The policy's stable key within its kind.
    pub key: String,
    /// Display name.
    pub name: String,
    /// Current status.
    pub status: String,
    /// The review date stored in `meta.review_at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_at: Option<NaiveDate>,
    /// The owner stored in `meta.owner`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The note stored in `meta.note`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether the review date is due or overdue.
    pub review_due: bool,
    /// The full metadata document.
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
}

fn policy_out(record: &PolicyRecord) -> PolicyOut {
    let review_at = record
        .meta
        .get("review_at")
        .and_then(Value::as_str)
        .and_then(|raw| NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok());
    let today = Utc::now().date_naive();
    PolicyOut {
        id: format!("{}:{}", record.kind, record.key),
        kind: record.kind.clone(),
        key: record.key.clone(),
        name: record.name.clone(),
        status: record.status.clone(),
        review_at,
        owner: record
            .meta
            .get("owner")
            .and_then(Value::as_str)
            .map(str::to_owned),
        note: record
            .meta
            .get("note")
            .and_then(Value::as_str)
            .map(str::to_owned),
        review_due: review_at.is_some_and(|date| date <= today),
        meta: record.meta.clone(),
        version: record.version,
    }
}

/// `governance.policies_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PolicyListIn {
    /// approval_policy | decision_policy | meeting_type; all kinds when omitted.
    #[serde(default)]
    pub kind: Option<String>,
}

#[crate::action(
    name = "governance.policies_list",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn governance_policies_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PolicyListIn,
) -> Result<HandlerOutput<Page<PolicyOut>>, ActionError> {
    check_choice(
        "kind",
        input.kind.as_deref(),
        &["approval_policy", "decision_policy", "meeting_type"],
        "approval_policy, decision_policy or meeting_type",
    )?;
    let rows = store::compliance::list_policies_tx(&mut *tx, ctx.tenant, input.kind.as_deref())
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(Page {
        items: rows.iter().map(policy_out).collect(),
        next_cursor: None,
    }))
}

/// `governance.policies_set_review`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PolicySetReviewIn {
    /// approval_policy | decision_policy | meeting_type.
    pub kind: String,
    /// The policy's key within its kind: approval action, decision_policy id, meeting_type key.
    pub key: String,
    /// The next review date.
    #[serde(default)]
    pub review_at: Option<NaiveDate>,
    /// The policy owner.
    #[serde(default)]
    pub owner: Option<String>,
    /// A review note.
    #[serde(default)]
    pub note: Option<String>,
}

#[crate::action(
    name = "governance.policies_set_review",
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
async fn governance_policies_set_review(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PolicySetReviewIn,
) -> Result<HandlerOutput<PolicyOut>, ActionError> {
    check_choice(
        "kind",
        Some(input.kind.as_str()),
        &["approval_policy", "decision_policy", "meeting_type"],
        "approval_policy, decision_policy or meeting_type",
    )?;
    let review_at = input.review_at.ok_or_else(|| {
        invalid(
            "review_at",
            "required",
            "setting a policy review needs its next review date",
        )
    })?;
    let rows = store::compliance::list_policies_tx(&mut *tx, ctx.tenant, Some(&input.kind))
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    let current = rows
        .iter()
        .find(|row| row.key == input.key)
        .ok_or_else(|| ActionError::resource_not_found("policy"))?;
    let expected =
        require_precondition_with(&ctx, ctx.action, json!({ "version": current.version }))?;
    let record = store::compliance::set_policy_review_tx(
        &mut *tx,
        ctx.tenant,
        &input.kind,
        &input.key,
        review_at,
        input.owner.as_deref(),
        input.note.as_deref(),
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(policy_out(&record)).with_etag(etag_of(record.version)))
}

// ── dashboards (#2983 slice B2) ──────────────────────────────────────────────────────────

/// The scope a governance or compliance dashboard read covers.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DashboardScopeOut {
    /// `tenant | programme | project`.
    pub kind: String,
    /// The programme id the read named, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<String>,
    /// The project id the read named, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
}

/// Metrics that could not be measured and row counts missing a field the metric needs.
/// `unmeasured` is never fabricated as 0.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct UnmeasuredOut {
    /// Metric name -> why it has no measured value (empty denominator or absent source).
    pub metrics: BTreeMap<String, String>,
    /// Count name -> number of rows missing a field the metric needs.
    pub counts: BTreeMap<String, i64>,
}

/// `governance.dashboard` input: optional programme and/or project scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GovernanceDashboardIn {
    /// Programme scope; rolls up its projects.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// Project scope; takes precedence when both are set.
    #[serde(default)]
    pub project_id: Option<Uuid>,
}

/// `compliance.dashboard` input: optional programme and/or project scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ComplianceDashboardIn {
    /// Programme scope; rolls up its projects.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// Project scope; takes precedence when both are set.
    #[serde(default)]
    pub project_id: Option<Uuid>,
}

/// The governance bodies by status and the rows missing their defining fields.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BodiesSectionOut {
    /// Every `governance_body` row.
    pub total: i64,
    /// draft | active | retired counts.
    pub by_status: BTreeMap<String, i64>,
    /// Bodies missing charter, commissioning authority or decision limits.
    pub incomplete: Vec<String>,
    /// The bodies themselves.
    pub items: Vec<GovernanceBodyOut>,
}

/// One board decision row (`approval` gated on a board) with its recorded decisions.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BoardDecisionOut {
    /// Approval id.
    pub id: String,
    /// architecture_board | design_board | board.
    pub gate: String,
    /// The approval kind.
    pub kind: String,
    /// pending | approved | rejected | expired | voided.
    pub status: String,
    /// Required approvals.
    pub required_decisions: i32,
    /// Who requested it.
    pub requested_by: Option<String>,
    /// When the gate expires.
    pub expires_at: Option<DateTime<Utc>>,
    /// The gate metadata.
    pub meta: Value,
    /// The row version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
    /// When last updated.
    pub updated_at: DateTime<Utc>,
    /// The recorded `approval_decision` rows.
    pub decisions: Value,
}

/// Approval counts for one gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalsByGateOut {
    /// The gate name.
    pub gate: String,
    /// Pending approvals at this gate.
    pub pending: i64,
    /// Approved approvals at this gate.
    pub approved: i64,
    /// Rejected approvals at this gate.
    pub rejected: i64,
    /// Expired approvals at this gate.
    pub expired: i64,
    /// Voided approvals at this gate.
    pub voided: i64,
    /// Approved + rejected (a decided approval).
    pub decided: i64,
    /// Every approval at this gate.
    pub total: i64,
}

/// One pending approval row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PendingApprovalOut {
    /// Approval id.
    pub id: String,
    /// The gate.
    pub gate: String,
    /// The approval kind.
    pub kind: String,
    /// Always `pending`.
    pub status: String,
    /// The project it belongs to, if any.
    pub project_id: Option<String>,
    /// Who requested it.
    pub requested_by: Option<String>,
    /// When it expires.
    pub expires_at: Option<DateTime<Utc>>,
    /// The gate metadata.
    pub meta: Value,
    /// The row version.
    pub version: i64,
    /// When created.
    pub created_at: DateTime<Utc>,
}

/// Policy rows by review state, read from the existing policy tables' `meta.review_at`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PoliciesSectionOut {
    /// Every policy row read (`approval_policy`, `decision_policy`, latest `meeting_type`).
    pub total: i64,
    /// `review_at` before today.
    pub overdue: i64,
    /// `review_at` in today..=today+30 days.
    pub due_soon: i64,
    /// `review_at` after today+30 days.
    pub current: i64,
    /// Rows with no `meta.review_at`.
    pub undated: i64,
    /// Rows with no `meta.owner`.
    pub missing_owner: i64,
    /// The policy rows.
    pub items: Vec<PolicyOut>,
}

/// One RACI subject missing an accountable ('A') assignment.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RaciGapOut {
    /// capability | department | programme | project | work_package.
    pub subject_kind: String,
    /// The subject row id.
    pub subject_id: String,
    /// The letters assigned to the subject.
    pub letters: Vec<String>,
}

/// RACI coverage over the tenant's assignments.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RaciSectionOut {
    /// Subjects carrying at least one letter.
    pub subjects: i64,
    /// Subjects carrying exactly one accountable letter.
    pub accountable: i64,
    /// accountable ÷ subjects; null when no subject carries an assignment (unmeasured).
    pub coverage: Option<f64>,
    /// Subjects without an 'A'.
    pub gaps: Vec<RaciGapOut>,
    /// Total assignment rows.
    pub assignments: i64,
}

/// One architecture waiver in dashboard scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GovernanceWaiverOut {
    /// Row id.
    pub id: String,
    /// The compliance review.
    pub review_id: String,
    /// The review's project.
    pub project_id: String,
    /// The accepting owner.
    pub owner_user_id: String,
    /// Why the waiver exists.
    pub reason: String,
    /// The reassessment date.
    pub reassessment_at: DateTime<Utc>,
    /// active | expiring | expired | closed, computed at read.
    pub status: String,
    /// The row version.
    pub version: i64,
}

/// Waivers by computed status.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WaiversSectionOut {
    /// Every waiver in scope.
    pub total: i64,
    /// Active waivers (reassessment beyond 30 days).
    pub active: i64,
    /// Waivers reassessed within 30 days.
    pub expiring: i64,
    /// Waivers past their reassessment date and not closed.
    pub expired: i64,
    /// Closed waivers.
    pub closed: i64,
    /// The waiver rows.
    pub items: Vec<GovernanceWaiverOut>,
}

/// Compliance exceptions by computed status.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExceptionsSectionOut {
    /// Every exception in scope.
    pub total: i64,
    /// Exceptions awaiting an approval decision.
    pub open: i64,
    /// Approved, expiring beyond 30 days.
    pub active: i64,
    /// Approved, expiring within 30 days.
    pub expiring: i64,
    /// Approved and past expiry.
    pub expired: i64,
    /// Exceptions whose approval was rejected or voided (terminal, not on the calendar).
    pub rejected: i64,
    /// Closed exceptions.
    pub closed: i64,
    /// The exception rows.
    pub items: Vec<ExceptionOut>,
}

/// One commitment on the governance and compliance calendar.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CommitmentOut {
    /// risk_review | waiver_reassessment | exception_expiry | obligation_review |
    /// finding_due | capa_due | tranche_review | meeting.
    pub kind: String,
    /// The row kind.
    pub subject_kind: String,
    /// The row id.
    pub subject_id: String,
    /// The row's title.
    pub title: String,
    /// The due date (UTC date).
    pub due_on: NaiveDate,
    /// overdue | due_soon (within 30 days) | upcoming | completed (a completed review-calendar
    /// row stays readable in the tenant).
    pub status: String,
}

/// The commitments calendar.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CommitmentsSectionOut {
    /// Every commitment in scope.
    pub total: i64,
    /// Commitments past their due date.
    pub overdue: i64,
    /// Commitments due today..=today+30 days.
    pub due_soon: i64,
    /// Commitments due after today+30 days.
    pub upcoming: i64,
    /// The commitments, ordered by due date.
    pub items: Vec<CommitmentOut>,
}

/// `governance.dashboard` — governance posture from live rows.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GovernanceDashboardOut {
    /// The scope read.
    pub scope: DashboardScopeOut,
    /// The action that produced the reading.
    pub source: String,
    /// The UTC date the dashboard was generated.
    pub generated_on: NaiveDate,
    /// Metrics or counts that could not be measured.
    pub unmeasured: UnmeasuredOut,
    /// Governance bodies and boards.
    pub bodies: BodiesSectionOut,
    /// Recent board decisions (`approval` rows gated on a board).
    pub board_decisions: Vec<BoardDecisionOut>,
    /// Approval counts by gate.
    pub approvals_by_gate: Vec<ApprovalsByGateOut>,
    /// Pending approvals.
    pub pending_approvals: Vec<PendingApprovalOut>,
    /// Policy review dates and due counts.
    pub policies: PoliciesSectionOut,
    /// RACI coverage and subjects without an accountable.
    pub raci: RaciSectionOut,
    /// Architecture waivers by computed status.
    pub waivers: WaiversSectionOut,
    /// Compliance exceptions by computed status.
    pub exceptions: ExceptionsSectionOut,
    /// The commitments calendar.
    pub commitments: CommitmentsSectionOut,
}

/// One obligation gap (a live obligation with no mapped active control).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObligationGapOut {
    /// Row id.
    pub id: String,
    /// Framework.
    pub framework: String,
    /// Clause.
    pub clause: String,
    /// Title.
    pub title: String,
    /// Review date.
    pub review_at: NaiveDate,
    /// Status.
    pub status: String,
}

/// A coverage ratio; null when the denominator is zero (unmeasured).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CoverageOut {
    /// Covered rows.
    pub numerator: i64,
    /// Rows in scope.
    pub denominator: i64,
    /// numerator ÷ denominator; null when the denominator is 0.
    pub ratio: Option<f64>,
    /// Whether the ratio is a measurement (denominator > 0).
    pub measured: bool,
}

/// Obligations in scope with their coverage.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObligationsSectionOut {
    /// Every obligation in scope.
    pub total: i64,
    /// Live obligations (not retired).
    pub live: i64,
    /// Status `active`.
    pub active: i64,
    /// Status `review_due`.
    pub review_due: i64,
    /// Status `retired`.
    pub retired: i64,
    /// Live obligations whose `review_at` is before today.
    pub overdue_review: i64,
    /// Live obligations with at least one mapped active control ÷ live obligations.
    pub coverage: CoverageOut,
    /// Live obligations with no mapped active control.
    pub gaps: Vec<ObligationGapOut>,
}

/// One control gap: a control missing a required part of its coverage evidence.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlGapOut {
    /// Row id.
    pub id: String,
    /// Title.
    pub title: String,
    /// The missing parts: `evidence`, `obligation`, `test_frequency` or `title`.
    pub missing: Vec<String>,
}

/// Controls in scope with their coverage.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ControlsSectionOut {
    /// Every control in scope.
    pub total: i64,
    /// Status `active`.
    pub active: i64,
    /// Status `draft`.
    pub draft: i64,
    /// Status `retired`.
    pub retired: i64,
    /// Controls with owner, test frequency, evidence and a mapped obligation ÷ controls.
    pub coverage: CoverageOut,
    /// Controls missing any of those four.
    pub gaps: Vec<ControlGapOut>,
    /// Active controls mapped to no live obligation.
    pub dormant: Vec<String>,
    /// Controls with no recorded test in scope.
    pub without_tests: i64,
}

/// Findings in scope by severity, status and age.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FindingsSectionOut {
    /// Every finding in scope.
    pub total: i64,
    /// Findings not closed.
    pub live: i64,
    /// Findings closed with verified evidence.
    pub closed: i64,
    /// Live findings by severity (low, medium, high, critical).
    pub by_severity: BTreeMap<String, i64>,
    /// All findings by stored status (open, in_remediation, closed).
    pub by_status: BTreeMap<String, i64>,
    /// Live findings whose due date is before today.
    pub overdue: i64,
    /// Live findings by age bucket (0-30, 31-60, 61-90, 90+).
    pub age_buckets: BTreeMap<String, i64>,
}

/// One overdue CAPA action.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapaOverdueOut {
    /// Row id.
    pub id: String,
    /// The finding.
    pub finding_id: String,
    /// Description.
    pub description: String,
    /// Due date.
    pub due_on: NaiveDate,
    /// Status.
    pub status: String,
    /// Linked WBS work package.
    pub work_package_id: Option<String>,
    /// Linked card.
    pub card_id: Option<String>,
}

/// CAPA actions in scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CapaSectionOut {
    /// Every CAPA action in scope.
    pub total: i64,
    /// Live CAPA actions (open or in progress).
    pub live: i64,
    /// All CAPA actions by status (open, in_progress, done, verified).
    pub by_status: BTreeMap<String, i64>,
    /// Live CAPA actions whose due date is before today.
    pub overdue: i64,
    /// The overdue actions.
    pub overdue_actions: Vec<CapaOverdueOut>,
    /// Live CAPA actions linked to no card or WBS work package.
    pub unlinked: i64,
}

/// One overdue in-progress assessment.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AssessmentOverdueOut {
    /// Row id.
    pub id: String,
    /// Period end.
    pub period_end: NaiveDate,
    /// Criteria.
    pub criteria: String,
    /// Assessor.
    pub assessor_user_id: String,
}

/// Assessments in scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AssessmentsSectionOut {
    /// Every assessment in scope.
    pub total: i64,
    /// Status `in_progress`.
    pub in_progress: i64,
    /// Status `complete`.
    pub complete: i64,
    /// Status `closed`.
    pub closed: i64,
    /// In-progress assessments whose period end is before today.
    pub overdue: i64,
    /// The overdue assessments.
    pub overdue_items: Vec<AssessmentOverdueOut>,
    /// In-progress assessments with no recorded control test.
    pub without_tests: i64,
}

/// `compliance.dashboard` — compliance posture from live rows.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ComplianceDashboardOut {
    /// The scope read.
    pub scope: DashboardScopeOut,
    /// The action that produced the reading.
    pub source: String,
    /// The UTC date the dashboard was generated.
    pub generated_on: NaiveDate,
    /// Metrics or counts that could not be measured.
    pub unmeasured: UnmeasuredOut,
    /// Obligations and their coverage.
    pub obligations: ObligationsSectionOut,
    /// Controls and their coverage.
    pub controls: ControlsSectionOut,
    /// Recorded control tests by the six-value result vocabulary.
    pub tests_by_result: BTreeMap<String, i64>,
    /// Findings by severity, status and age.
    pub findings: FindingsSectionOut,
    /// CAPA actions, overdue and unlinked.
    pub capa: CapaSectionOut,
    /// Exceptions by computed status.
    pub exceptions: ExceptionsSectionOut,
    /// Assessments in progress and overdue.
    pub assessments: AssessmentsSectionOut,
}

fn dashboard_scope(programme_id: Option<Uuid>, project_id: Option<Uuid>) -> DashboardScopeOut {
    let kind = if project_id.is_some() {
        "project"
    } else if programme_id.is_some() {
        "programme"
    } else {
        "tenant"
    };
    DashboardScopeOut {
        kind: kind.to_owned(),
        programme_id: programme_id.map(|id| id.to_string()),
        project_id: project_id.map(|id| id.to_string()),
    }
}

/// Project scope takes precedence over programme scope; absent both is tenant-wide.
fn dashboard_scope_filters(
    programme_id: Option<Uuid>,
    project_id: Option<Uuid>,
) -> (Option<Uuid>, Option<Uuid>) {
    if project_id.is_some() {
        (project_id, None)
    } else {
        (None, programme_id)
    }
}

fn commitment_state(due_on: NaiveDate, today: NaiveDate) -> &'static str {
    if due_on < today {
        "overdue"
    } else if due_on <= today + Duration::days(30) {
        "due_soon"
    } else {
        "upcoming"
    }
}

fn finding_is_live(status: &str) -> bool {
    !status.eq_ignore_ascii_case("closed")
}

fn capa_is_live(status: &str) -> bool {
    matches!(status, "open" | "in_progress")
}

fn risk_is_live(status: &str) -> bool {
    !matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "closed" | "archived" | "cancelled" | "deferred"
    )
}

fn empty_test_results() -> BTreeMap<String, i64> {
    TEST_RESULTS
        .iter()
        .map(|result| ((*result).to_owned(), 0))
        .collect()
}

fn linked_control_ids(
    links: &[ControlObligationLinkRecord],
    obligation_ids: &BTreeSet<Uuid>,
) -> BTreeSet<Uuid> {
    links
        .iter()
        .filter(|link| obligation_ids.contains(&link.obligation_id))
        .map(|link| link.control_id)
        .collect()
}

fn exception_is_live(status: &str) -> bool {
    !matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "closed" | "rejected"
    )
}

fn exception_in_scope(
    row: &ExceptionRecord,
    tenant_wide: bool,
    scope_project: Option<Uuid>,
    programme_project_ids: &BTreeSet<Uuid>,
    obligation_ids: &BTreeSet<Uuid>,
    control_ids: &BTreeSet<Uuid>,
) -> bool {
    if tenant_wide {
        return true;
    }
    // A project-scoped exception belongs to that project alone (or to its programme's roll-up).
    // It never leaks into another project's view through a shared control or obligation.
    if let Some(project) = row.project_id {
        return match scope_project {
            Some(scope_project) => project == scope_project,
            None => programme_project_ids.contains(&project),
        };
    }
    match (row.obligation_id, row.control_id) {
        (Some(obligation), _) if obligation_ids.contains(&obligation) => true,
        (_, Some(control)) if control_ids.contains(&control) => true,
        // A tenant-level exception (no project, control or obligation) stays in every scope.
        (None, None) => true,
        _ => false,
    }
}

fn finding_in_scope(
    row: &FindingRecord,
    tenant_wide: bool,
    assessment_ids: &BTreeSet<Uuid>,
    control_ids: &BTreeSet<Uuid>,
) -> bool {
    if tenant_wide {
        return true;
    }
    match (row.assessment_id, row.control_id) {
        (Some(assessment), _) if assessment_ids.contains(&assessment) => true,
        (_, Some(control)) if control_ids.contains(&control) => true,
        // A tenant-level finding (no assessment or control) stays in every scope.
        (None, None) => true,
        _ => false,
    }
}

fn exception_section(records: &[ExceptionRecord]) -> ExceptionsSectionOut {
    let mut open = 0i64;
    let mut active = 0i64;
    let mut expiring = 0i64;
    let mut expired = 0i64;
    let mut rejected = 0i64;
    let mut closed = 0i64;
    for record in records {
        match record.status.as_str() {
            "open" => open += 1,
            "active" => active += 1,
            "expiring" => expiring += 1,
            "expired" => expired += 1,
            "rejected" => rejected += 1,
            "closed" => closed += 1,
            _ => {}
        }
    }
    ExceptionsSectionOut {
        total: records.len() as i64,
        open,
        active,
        expiring,
        expired,
        rejected,
        closed,
        items: records.iter().map(exception_out).collect(),
    }
}

/// The governance dashboard over live governance, approval, policy, RACI, waiver, exception and
/// calendar rows (#2983, `@verify=GOV.2`).
#[crate::action(
    name = "governance.dashboard",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn governance_dashboard(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GovernanceDashboardIn,
) -> Result<HandlerOutput<GovernanceDashboardOut>, ActionError> {
    let (scope_project, scope_programme) =
        dashboard_scope_filters(input.programme_id, input.project_id);
    let tenant_wide = scope_project.is_none() && scope_programme.is_none();
    let today = Utc::now().date_naive();
    let mut unmeasured = UnmeasuredOut::default();

    // Bodies and boards. `governance_body` has no project or programme scope column, so a
    // scoped view omits the tenant-wide set and says so under `unmeasured` instead of mixing it.
    let body_records = if tenant_wide {
        store::architecture::list_bodies_tx(&mut *tx, ctx.tenant, None)
            .await
            .map_err(|error| {
                crate::architecture::architecture_error_for_compliance(error, ctx.action)
            })?
    } else {
        unmeasured.metrics.insert(
            "bodies".to_owned(),
            "governance bodies are tenant-scoped and have no project or programme scope column; \
             omitted from a scoped view"
                .to_owned(),
        );
        Vec::new()
    };
    let mut body_status: BTreeMap<String, i64> = BTreeMap::new();
    let mut incomplete_bodies = Vec::new();
    let mut body_items = Vec::with_capacity(body_records.len());
    for record in &body_records {
        *body_status.entry(record.status.clone()).or_insert(0) += 1;
        if record.charter.trim().is_empty()
            || record.commissioning_authority.trim().is_empty()
            || record
                .decision_limits
                .as_object()
                .is_none_or(|limits| limits.is_empty())
        {
            incomplete_bodies.push(record.id.to_string());
        }
        body_items.push(body_out(record));
    }
    let bodies = BodiesSectionOut {
        total: body_records.len() as i64,
        by_status: body_status,
        incomplete: incomplete_bodies,
        items: body_items,
    };
    if !bodies.incomplete.is_empty() {
        unmeasured.counts.insert(
            "bodies_incomplete".to_owned(),
            bodies.incomplete.len() as i64,
        );
    }

    // Board decisions: recent approval rows gated on a governance board, scoped to the view.
    let board_records = store::compliance::list_board_decisions_tx(
        &mut *tx,
        ctx.tenant,
        20,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let board_decisions: Vec<BoardDecisionOut> = board_records
        .iter()
        .map(|record| BoardDecisionOut {
            id: record.id.to_string(),
            gate: record.gate.clone(),
            kind: record.kind.clone(),
            status: record.status.clone(),
            required_decisions: record.required_decisions,
            requested_by: record.requested_by.map(|id| id.to_string()),
            expires_at: record.expires_at,
            meta: record.meta.clone(),
            version: record.version,
            created_at: record.created_at,
            updated_at: record.updated_at,
            decisions: record.decisions.clone(),
        })
        .collect();

    // Approvals by gate (counts) and pending list.
    let approval_counts = store::compliance::approval_counts_by_gate_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let mut gates: BTreeMap<String, [i64; 5]> = BTreeMap::new();
    for row in &approval_counts {
        let entry = gates.entry(row.gate.clone()).or_default();
        let slot = match row.status.as_str() {
            "pending" => 0,
            "approved" => 1,
            "rejected" => 2,
            "expired" => 3,
            _ => 4,
        };
        entry[slot] += row.count;
    }
    let approvals_by_gate: Vec<ApprovalsByGateOut> = gates
        .into_iter()
        .map(|(gate, counts)| ApprovalsByGateOut {
            gate,
            pending: counts[0],
            approved: counts[1],
            rejected: counts[2],
            expired: counts[3],
            voided: counts[4],
            decided: counts[1] + counts[2],
            total: counts.iter().sum(),
        })
        .collect();
    let pending_records = store::compliance::list_pending_approvals_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let pending_approvals: Vec<PendingApprovalOut> = pending_records
        .iter()
        .map(|record| PendingApprovalOut {
            id: record.id.to_string(),
            gate: record.gate.clone(),
            kind: record.kind.clone(),
            status: record.status.clone(),
            project_id: record.project_id.map(|id| id.to_string()),
            requested_by: record.requested_by.map(|id| id.to_string()),
            expires_at: record.expires_at,
            meta: record.meta.clone(),
            version: record.version,
            created_at: record.created_at,
        })
        .collect();

    // Policy review dates over the existing policy tables. Those tables have no project or
    // programme scope column; a scoped view omits them and reports the source unmeasured.
    let policy_records = if tenant_wide {
        store::compliance::list_policies_tx(&mut *tx, ctx.tenant, None)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?
    } else {
        unmeasured.metrics.insert(
            "policy_review".to_owned(),
            "policy rows are tenant-scoped and have no project or programme scope column; \
             omitted from a scoped view"
                .to_owned(),
        );
        Vec::new()
    };
    let mut policy_overdue = 0i64;
    let mut policy_due_soon = 0i64;
    let mut policy_current = 0i64;
    let mut policy_undated = 0i64;
    let mut policy_missing_owner = 0i64;
    let mut policy_items = Vec::with_capacity(policy_records.len());
    for record in &policy_records {
        let out = policy_out(record);
        match out.review_at {
            Some(review_at) if review_at < today => policy_overdue += 1,
            Some(review_at) if review_at <= today + Duration::days(30) => policy_due_soon += 1,
            Some(_) => policy_current += 1,
            None => policy_undated += 1,
        }
        if out
            .owner
            .as_deref()
            .is_none_or(|owner| owner.trim().is_empty())
        {
            policy_missing_owner += 1;
        }
        policy_items.push(out);
    }
    let policies = PoliciesSectionOut {
        total: policy_records.len() as i64,
        overdue: policy_overdue,
        due_soon: policy_due_soon,
        current: policy_current,
        undated: policy_undated,
        missing_owner: policy_missing_owner,
        items: policy_items,
    };
    if tenant_wide && policy_records.is_empty() {
        unmeasured.metrics.insert(
            "policy_review".to_owned(),
            "no policy rows in the tenant".to_owned(),
        );
    }
    if policy_undated > 0 {
        unmeasured
            .counts
            .insert("policies_undated".to_owned(), policy_undated);
    }
    if policy_missing_owner > 0 {
        unmeasured
            .counts
            .insert("policies_without_owner".to_owned(), policy_missing_owner);
    }

    // RACI coverage: subjects carrying assignments without an accountable, scoped to the view's
    // project/programme (capability and department subjects are tenant-wide and omitted when
    // scoped).
    let raci_rows =
        store::raci::raci_list_for_scope_tx(&mut *tx, ctx.tenant, scope_project, scope_programme)
            .await
            .map_err(|error| crate::raci::raci_error(error, ctx.action))?;
    let mut by_subject: BTreeMap<(String, Uuid), BTreeSet<String>> = BTreeMap::new();
    for row in &raci_rows {
        by_subject
            .entry((row.subject_kind.clone(), row.subject_id))
            .or_default()
            .insert(row.letter.clone());
    }
    let subjects = by_subject.len() as i64;
    let mut accountable = 0i64;
    let mut raci_gaps = Vec::new();
    for ((subject_kind, subject_id), letters) in &by_subject {
        if letters.contains("A") {
            accountable += 1;
        } else {
            raci_gaps.push(RaciGapOut {
                subject_kind: subject_kind.clone(),
                subject_id: subject_id.to_string(),
                letters: letters.iter().cloned().collect(),
            });
        }
    }
    let raci_coverage = if subjects == 0 {
        unmeasured.metrics.insert(
            "raci_coverage".to_owned(),
            "no subjects carry RACI assignments".to_owned(),
        );
        None
    } else {
        Some(accountable as f64 / subjects as f64)
    };
    let raci = RaciSectionOut {
        subjects,
        accountable,
        coverage: raci_coverage,
        gaps: raci_gaps,
        assignments: raci_rows.len() as i64,
    };

    // Shared scope sets.
    let scoped_obligations = store::compliance::list_obligations_for_scope_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let scoped_obligation_ids: BTreeSet<Uuid> =
        scoped_obligations.iter().map(|row| row.id).collect();
    let all_links =
        store::compliance::list_control_obligation_links_tx(&mut *tx, ctx.tenant, None, None)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?;
    let scoped_control_ids = if tenant_wide {
        BTreeSet::new()
    } else {
        linked_control_ids(&all_links, &scoped_obligation_ids)
    };
    let scoped_assessments = store::compliance::list_assessments_for_scope_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let scoped_assessment_ids: BTreeSet<Uuid> =
        scoped_assessments.iter().map(|row| row.id).collect();

    // Waivers.
    let waiver_records = store::compliance::list_waivers_for_scope_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    // The stored waiver/PDCA review calendar, in the same scope. A waiver that carries a
    // calendar row contributes its calendar entry to the commitments instead of the bare
    // reassessment date, so the calendar's PDCA stage is readable in the tenant.
    let calendar_records = store::architecture::list_review_calendar_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| crate::architecture::architecture_error_for_compliance(error, ctx.action))?;
    let calendar_waiver_ids: BTreeSet<Uuid> =
        calendar_records.iter().map(|row| row.waiver_id).collect();
    let mut waiver_active = 0i64;
    let mut waiver_expiring = 0i64;
    let mut waiver_expired = 0i64;
    let mut waiver_closed = 0i64;
    for record in &waiver_records {
        match record.status.as_str() {
            "active" => waiver_active += 1,
            "expiring" => waiver_expiring += 1,
            "expired" => waiver_expired += 1,
            "closed" => waiver_closed += 1,
            _ => {}
        }
    }
    let waivers = WaiversSectionOut {
        total: waiver_records.len() as i64,
        active: waiver_active,
        expiring: waiver_expiring,
        expired: waiver_expired,
        closed: waiver_closed,
        items: waiver_records
            .iter()
            .map(|record| GovernanceWaiverOut {
                id: record.id.to_string(),
                review_id: record.review_id.to_string(),
                project_id: record.project_id.to_string(),
                owner_user_id: record.owner_user_id.to_string(),
                reason: record.reason.clone(),
                reassessment_at: record.reassessment_at,
                status: record.status.clone(),
                version: record.version,
            })
            .collect(),
    };

    // Exceptions.
    let programme_project_ids: BTreeSet<Uuid> = match scope_programme {
        Some(programme) => {
            store::compliance::list_programme_project_ids_tx(&mut *tx, ctx.tenant, programme)
                .await
                .map_err(|error| compliance_error(error, ctx.action))?
                .into_iter()
                .collect()
        }
        None => BTreeSet::new(),
    };
    let all_exceptions =
        store::compliance::list_exceptions_tx(&mut *tx, ctx.tenant, None, None, None)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?;
    let exceptions: Vec<ExceptionRecord> = all_exceptions
        .into_iter()
        .filter(|row| {
            exception_in_scope(
                row,
                tenant_wide,
                scope_project,
                &programme_project_ids,
                &scoped_obligation_ids,
                &scoped_control_ids,
            )
        })
        .collect();
    let exceptions_section = exception_section(&exceptions);

    // Commitments calendar.
    let mut commitments: Vec<CommitmentOut> = Vec::new();
    for obligation in &scoped_obligations {
        if obligation.status != "retired" {
            commitments.push(CommitmentOut {
                kind: "obligation_review".to_owned(),
                subject_kind: "obligation".to_owned(),
                subject_id: obligation.id.to_string(),
                title: obligation.title.clone(),
                due_on: obligation.review_at,
                status: commitment_state(obligation.review_at, today).to_owned(),
            });
        }
    }
    for record in &waiver_records {
        if exception_is_live(&record.status) && !calendar_waiver_ids.contains(&record.id) {
            let due_on = record.reassessment_at.date_naive();
            commitments.push(CommitmentOut {
                kind: "waiver_reassessment".to_owned(),
                subject_kind: "waiver".to_owned(),
                subject_id: record.id.to_string(),
                title: record.reason.clone(),
                due_on,
                status: commitment_state(due_on, today).to_owned(),
            });
        }
    }
    for record in &calendar_records {
        let due_on = record.next_review_at.date_naive();
        // Completed rows stay readable in the tenant (the served review calendar); cancelled
        // rows are not commitments.
        let status = match record.status.as_str() {
            "scheduled" | "active" => commitment_state(due_on, today).to_owned(),
            "completed" => "completed".to_owned(),
            _ => continue,
        };
        commitments.push(CommitmentOut {
            kind: "waiver_reassessment".to_owned(),
            subject_kind: "review_calendar".to_owned(),
            subject_id: record.id.to_string(),
            title: format!("{} [{}]", record.reason, record.pdca_stage),
            due_on,
            status,
        });
    }
    for record in &exceptions {
        if exception_is_live(&record.status) {
            let due_on = record.expires_on;
            commitments.push(CommitmentOut {
                kind: "exception_expiry".to_owned(),
                subject_kind: "exception".to_owned(),
                subject_id: record.id.to_string(),
                title: record.reason.clone(),
                due_on,
                status: commitment_state(due_on, today).to_owned(),
            });
        }
    }
    let risk_records = store::compliance::list_commitment_risks_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    for record in &risk_records {
        let Some(review_at) = record.review_at else {
            continue;
        };
        if !risk_is_live(&record.status) {
            continue;
        }
        commitments.push(CommitmentOut {
            kind: "risk_review".to_owned(),
            subject_kind: "risk".to_owned(),
            subject_id: record.id.to_string(),
            title: if record.code.trim().is_empty() {
                record.title.clone()
            } else {
                format!("{} {}", record.code, record.title)
            },
            due_on: review_at,
            status: commitment_state(review_at, today).to_owned(),
        });
    }
    let all_findings = store::compliance::list_findings_tx(&mut *tx, ctx.tenant, None, None, None)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    let findings: Vec<FindingRecord> = all_findings
        .into_iter()
        .filter(|row| {
            finding_in_scope(
                row,
                tenant_wide,
                &scoped_assessment_ids,
                &scoped_control_ids,
            )
        })
        .collect();
    let finding_ids: BTreeSet<Uuid> = findings.iter().map(|row| row.id).collect();
    for record in &findings {
        if finding_is_live(&record.status) {
            let due_on = record.due_on;
            commitments.push(CommitmentOut {
                kind: "finding_due".to_owned(),
                subject_kind: "finding".to_owned(),
                subject_id: record.id.to_string(),
                title: record.title.clone(),
                due_on,
                status: commitment_state(due_on, today).to_owned(),
            });
        }
    }
    let all_capa = store::compliance::list_capa_actions_tx(&mut *tx, ctx.tenant, None, None)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    for record in &all_capa {
        if !tenant_wide && !finding_ids.contains(&record.finding_id) {
            continue;
        }
        if capa_is_live(&record.status) {
            let due_on = record.due_on;
            commitments.push(CommitmentOut {
                kind: "capa_due".to_owned(),
                subject_kind: "capa_action".to_owned(),
                subject_id: record.id.to_string(),
                title: record.description.clone(),
                due_on,
                status: commitment_state(due_on, today).to_owned(),
            });
        }
    }
    let tranche_records = store::compliance::list_tranche_commitments_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    for record in &tranche_records {
        let Some(at) = record.review_at else {
            continue;
        };
        let due_on = at.date_naive();
        commitments.push(CommitmentOut {
            kind: "tranche_review".to_owned(),
            subject_kind: "tranche".to_owned(),
            subject_id: record.id.to_string(),
            title: format!("Tranche {} review ({})", record.number, record.state),
            due_on,
            status: commitment_state(due_on, today).to_owned(),
        });
    }
    let meeting_records = store::compliance::list_scheduled_meetings_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    for record in &meeting_records {
        let Some(at) = record.opens_at else {
            continue;
        };
        let due_on = at.date_naive();
        commitments.push(CommitmentOut {
            kind: "meeting".to_owned(),
            subject_kind: "meeting".to_owned(),
            subject_id: record.id.to_string(),
            title: format!("{} ({})", record.title, record.meeting_type_key),
            due_on,
            status: commitment_state(due_on, today).to_owned(),
        });
    }
    commitments.sort_by(|left, right| {
        left.due_on
            .cmp(&right.due_on)
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.subject_id.cmp(&right.subject_id))
    });
    let mut commitment_overdue = 0i64;
    let mut commitment_due_soon = 0i64;
    let mut commitment_upcoming = 0i64;
    for item in &commitments {
        match item.status.as_str() {
            "overdue" => commitment_overdue += 1,
            "due_soon" => commitment_due_soon += 1,
            "upcoming" => commitment_upcoming += 1,
            _ => {}
        }
    }
    let commitments_section = CommitmentsSectionOut {
        total: commitments.len() as i64,
        overdue: commitment_overdue,
        due_soon: commitment_due_soon,
        upcoming: commitment_upcoming,
        items: commitments,
    };

    Ok(HandlerOutput::ok(GovernanceDashboardOut {
        scope: dashboard_scope(input.programme_id, input.project_id),
        source: "governance.dashboard".to_owned(),
        generated_on: today,
        unmeasured,
        bodies,
        board_decisions,
        approvals_by_gate,
        pending_approvals,
        policies,
        raci,
        waivers,
        exceptions: exceptions_section,
        commitments: commitments_section,
    }))
}

/// The compliance dashboard over live obligation, control, test, finding, CAPA, exception and
/// assessment rows (#2983, `@verify=COMP.5`).
#[crate::action(
    name = "compliance.dashboard",
    version = 1,
    kind = "internal",
    scopes = ["governance:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn compliance_dashboard(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ComplianceDashboardIn,
) -> Result<HandlerOutput<ComplianceDashboardOut>, ActionError> {
    let (scope_project, scope_programme) =
        dashboard_scope_filters(input.programme_id, input.project_id);
    let tenant_wide = scope_project.is_none() && scope_programme.is_none();
    let today = Utc::now().date_naive();
    let mut unmeasured = UnmeasuredOut::default();

    let scoped_obligations = store::compliance::list_obligations_for_scope_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let scoped_obligation_ids: BTreeSet<Uuid> =
        scoped_obligations.iter().map(|row| row.id).collect();
    let all_links =
        store::compliance::list_control_obligation_links_tx(&mut *tx, ctx.tenant, None, None)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?;
    let scoped_control_ids = if tenant_wide {
        BTreeSet::new()
    } else {
        linked_control_ids(&all_links, &scoped_obligation_ids)
    };
    let all_controls = store::compliance::list_controls_tx(&mut *tx, ctx.tenant, None)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    let controls_by_id: BTreeMap<Uuid, &ControlRecord> =
        all_controls.iter().map(|row| (row.id, row)).collect();
    let scoped_controls: Vec<&ControlRecord> = all_controls
        .iter()
        .filter(|row| tenant_wide || scoped_control_ids.contains(&row.id))
        .collect();
    let scoped_assessments = store::compliance::list_assessments_for_scope_tx(
        &mut *tx,
        ctx.tenant,
        scope_project,
        scope_programme,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let scoped_assessment_ids: BTreeSet<Uuid> =
        scoped_assessments.iter().map(|row| row.id).collect();
    let assessment_id_list: Vec<Uuid> = scoped_assessments.iter().map(|row| row.id).collect();
    let tests = store::compliance::list_control_tests_for_assessments_tx(
        &mut *tx,
        ctx.tenant,
        &assessment_id_list,
    )
    .await
    .map_err(|error| compliance_error(error, ctx.action))?;
    let tested_control_ids: BTreeSet<Uuid> = tests.iter().map(|test| test.control_id).collect();

    // Obligations and their coverage.
    let mut obligation_live = 0i64;
    let mut obligation_active = 0i64;
    let mut obligation_review_due = 0i64;
    let mut obligation_retired = 0i64;
    let mut obligation_overdue_review = 0i64;
    let mut obligation_covered = 0i64;
    let mut obligation_gaps = Vec::new();
    for record in &scoped_obligations {
        match record.status.as_str() {
            "active" => obligation_active += 1,
            "review_due" => obligation_review_due += 1,
            "retired" => obligation_retired += 1,
            _ => {}
        }
        if record.status == "retired" {
            continue;
        }
        obligation_live += 1;
        if record.review_at < today {
            obligation_overdue_review += 1;
        }
        let mapped = all_links.iter().any(|link| {
            link.obligation_id == record.id
                && controls_by_id
                    .get(&link.control_id)
                    .is_some_and(|control| control.status == "active")
        });
        if mapped {
            obligation_covered += 1;
        } else {
            obligation_gaps.push(ObligationGapOut {
                id: record.id.to_string(),
                framework: record.framework.clone(),
                clause: record.clause.clone(),
                title: record.title.clone(),
                review_at: record.review_at,
                status: record.status.clone(),
            });
        }
    }
    let obligation_coverage = CoverageOut {
        numerator: obligation_covered,
        denominator: obligation_live,
        ratio: (obligation_live > 0).then_some(obligation_covered as f64 / obligation_live as f64),
        measured: obligation_live > 0,
    };
    if obligation_live == 0 {
        unmeasured.metrics.insert(
            "obligation_coverage".to_owned(),
            "no live obligations in scope".to_owned(),
        );
    }
    let obligations = ObligationsSectionOut {
        total: scoped_obligations.len() as i64,
        live: obligation_live,
        active: obligation_active,
        review_due: obligation_review_due,
        retired: obligation_retired,
        overdue_review: obligation_overdue_review,
        coverage: obligation_coverage,
        gaps: obligation_gaps,
    };
    if obligations.gaps.len() as i64 > 0 {
        unmeasured.counts.insert(
            "obligations_without_controls".to_owned(),
            obligations.gaps.len() as i64,
        );
    }

    // Controls and their coverage.
    let mut control_active = 0i64;
    let mut control_draft = 0i64;
    let mut control_retired = 0i64;
    let mut control_covered = 0i64;
    let mut control_gaps = Vec::new();
    let mut dormant = Vec::new();
    let mut controls_without_tests = 0i64;
    let mut controls_without_evidence = 0i64;
    for record in &scoped_controls {
        match record.status.as_str() {
            "active" => control_active += 1,
            "draft" => control_draft += 1,
            "retired" => control_retired += 1,
            _ => {}
        }
        let mut missing: Vec<String> = Vec::new();
        if record.title.trim().is_empty() {
            missing.push("title".to_owned());
        }
        if record.test_frequency.trim().is_empty() {
            missing.push("test_frequency".to_owned());
        }
        if !store::compliance::evidence_present(&record.evidence) {
            missing.push("evidence".to_owned());
            controls_without_evidence += 1;
        }
        let mapped_obligations: Vec<Uuid> = all_links
            .iter()
            .filter(|link| {
                link.control_id == record.id && scoped_obligation_ids.contains(&link.obligation_id)
            })
            .map(|link| link.obligation_id)
            .collect();
        if mapped_obligations.is_empty() {
            missing.push("obligation".to_owned());
        }
        if missing.is_empty() {
            control_covered += 1;
        } else {
            control_gaps.push(ControlGapOut {
                id: record.id.to_string(),
                title: record.title.clone(),
                missing,
            });
        }
        if record.status == "active" {
            let mapped_live = mapped_obligations.iter().any(|obligation_id| {
                scoped_obligations
                    .iter()
                    .find(|row| row.id == *obligation_id)
                    .is_some_and(|row| row.status != "retired")
            });
            if !mapped_live {
                dormant.push(record.id.to_string());
            }
        }
        if !tested_control_ids.contains(&record.id) {
            controls_without_tests += 1;
        }
    }
    let control_coverage = CoverageOut {
        numerator: control_covered,
        denominator: scoped_controls.len() as i64,
        ratio: (!scoped_controls.is_empty())
            .then_some(control_covered as f64 / scoped_controls.len() as f64),
        measured: !scoped_controls.is_empty(),
    };
    if scoped_controls.is_empty() {
        unmeasured.metrics.insert(
            "control_coverage".to_owned(),
            "no controls in scope".to_owned(),
        );
    }
    if controls_without_tests > 0 {
        unmeasured
            .counts
            .insert("controls_without_tests".to_owned(), controls_without_tests);
    }
    if controls_without_evidence > 0 {
        unmeasured.counts.insert(
            "controls_without_evidence".to_owned(),
            controls_without_evidence,
        );
    }
    let controls = ControlsSectionOut {
        total: scoped_controls.len() as i64,
        active: control_active,
        draft: control_draft,
        retired: control_retired,
        coverage: control_coverage,
        gaps: control_gaps,
        dormant,
        without_tests: controls_without_tests,
    };

    // Tests by the six-value result vocabulary.
    let mut tests_by_result = empty_test_results();
    for test in &tests {
        let key = if TEST_RESULTS.contains(&test.result.as_str()) {
            test.result.clone()
        } else {
            "unmeasured".to_owned()
        };
        *tests_by_result.entry(key).or_insert(0) += 1;
    }

    // Findings by severity, status and age.
    let all_findings = store::compliance::list_findings_tx(&mut *tx, ctx.tenant, None, None, None)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    let findings: Vec<FindingRecord> = all_findings
        .into_iter()
        .filter(|row| {
            finding_in_scope(
                row,
                tenant_wide,
                &scoped_assessment_ids,
                &scoped_control_ids,
            )
        })
        .collect();
    let mut finding_live = 0i64;
    let mut finding_closed = 0i64;
    let mut finding_by_severity: BTreeMap<String, i64> = ["low", "medium", "high", "critical"]
        .into_iter()
        .map(|severity| (severity.to_owned(), 0))
        .collect();
    let mut finding_by_status: BTreeMap<String, i64> = ["open", "in_remediation", "closed"]
        .into_iter()
        .map(|status| (status.to_owned(), 0))
        .collect();
    let mut finding_overdue = 0i64;
    let mut finding_age: BTreeMap<String, i64> = ["0-30", "31-60", "61-90", "90+"]
        .into_iter()
        .map(|bucket| (bucket.to_owned(), 0))
        .collect();
    for record in &findings {
        *finding_by_status.entry(record.status.clone()).or_insert(0) += 1;
        if !finding_is_live(&record.status) {
            finding_closed += 1;
            continue;
        }
        finding_live += 1;
        *finding_by_severity
            .entry(record.severity.clone())
            .or_insert(0) += 1;
        if record.due_on < today {
            finding_overdue += 1;
        }
        let age_days = (today - record.created_at.date_naive()).num_days();
        let bucket = if age_days <= 30 {
            "0-30"
        } else if age_days <= 60 {
            "31-60"
        } else if age_days <= 90 {
            "61-90"
        } else {
            "90+"
        };
        *finding_age.entry(bucket.to_owned()).or_insert(0) += 1;
    }
    let finding_ids: BTreeSet<Uuid> = findings.iter().map(|row| row.id).collect();
    let findings_section = FindingsSectionOut {
        total: findings.len() as i64,
        live: finding_live,
        closed: finding_closed,
        by_severity: finding_by_severity,
        by_status: finding_by_status,
        overdue: finding_overdue,
        age_buckets: finding_age,
    };

    // CAPA actions.
    let all_capa = store::compliance::list_capa_actions_tx(&mut *tx, ctx.tenant, None, None)
        .await
        .map_err(|error| compliance_error(error, ctx.action))?;
    let capa: Vec<&CapaActionRecord> = all_capa
        .iter()
        .filter(|row| tenant_wide || finding_ids.contains(&row.finding_id))
        .collect();
    let mut capa_live = 0i64;
    let mut capa_by_status: BTreeMap<String, i64> = ["open", "in_progress", "done", "verified"]
        .into_iter()
        .map(|status| (status.to_owned(), 0))
        .collect();
    let mut capa_overdue = 0i64;
    let mut capa_overdue_actions = Vec::new();
    let mut capa_unlinked = 0i64;
    for record in &capa {
        *capa_by_status.entry(record.status.clone()).or_insert(0) += 1;
        if !capa_is_live(&record.status) {
            continue;
        }
        capa_live += 1;
        if record.due_on < today {
            capa_overdue += 1;
            capa_overdue_actions.push(CapaOverdueOut {
                id: record.id.to_string(),
                finding_id: record.finding_id.to_string(),
                description: record.description.clone(),
                due_on: record.due_on,
                status: record.status.clone(),
                work_package_id: record.work_package_id.map(|id| id.to_string()),
                card_id: record.card_id.map(|id| id.to_string()),
            });
        }
        if record.work_package_id.is_none() && record.card_id.is_none() {
            capa_unlinked += 1;
        }
    }
    capa_overdue_actions.sort_by(|left, right| {
        left.due_on
            .cmp(&right.due_on)
            .then_with(|| left.id.cmp(&right.id))
    });
    let capa_section = CapaSectionOut {
        total: capa.len() as i64,
        live: capa_live,
        by_status: capa_by_status,
        overdue: capa_overdue,
        overdue_actions: capa_overdue_actions,
        unlinked: capa_unlinked,
    };

    // Exceptions in scope.
    let programme_project_ids: BTreeSet<Uuid> = match scope_programme {
        Some(programme) => {
            store::compliance::list_programme_project_ids_tx(&mut *tx, ctx.tenant, programme)
                .await
                .map_err(|error| compliance_error(error, ctx.action))?
                .into_iter()
                .collect()
        }
        None => BTreeSet::new(),
    };
    let all_exceptions =
        store::compliance::list_exceptions_tx(&mut *tx, ctx.tenant, None, None, None)
            .await
            .map_err(|error| compliance_error(error, ctx.action))?;
    let exceptions: Vec<ExceptionRecord> = all_exceptions
        .into_iter()
        .filter(|row| {
            exception_in_scope(
                row,
                tenant_wide,
                scope_project,
                &programme_project_ids,
                &scoped_obligation_ids,
                &scoped_control_ids,
            )
        })
        .collect();
    let exceptions_section = exception_section(&exceptions);

    // Assessments.
    let mut assessment_in_progress = 0i64;
    let mut assessment_complete = 0i64;
    let mut assessment_closed = 0i64;
    let mut assessment_overdue = 0i64;
    let mut assessment_overdue_items = Vec::new();
    let mut assessments_without_tests = 0i64;
    for record in &scoped_assessments {
        match record.status.as_str() {
            "in_progress" => assessment_in_progress += 1,
            "complete" => assessment_complete += 1,
            "closed" => assessment_closed += 1,
            _ => {}
        }
        if record.status == "in_progress" {
            if record.period_end < today {
                assessment_overdue += 1;
                assessment_overdue_items.push(AssessmentOverdueOut {
                    id: record.id.to_string(),
                    period_end: record.period_end,
                    criteria: record.criteria.clone(),
                    assessor_user_id: record.assessor_user_id.to_string(),
                });
            }
            if !tests.iter().any(|test| test.assessment_id == record.id) {
                assessments_without_tests += 1;
            }
        }
    }
    if assessments_without_tests > 0 {
        unmeasured.counts.insert(
            "assessments_without_tests".to_owned(),
            assessments_without_tests,
        );
    }
    let assessments_section = AssessmentsSectionOut {
        total: scoped_assessments.len() as i64,
        in_progress: assessment_in_progress,
        complete: assessment_complete,
        closed: assessment_closed,
        overdue: assessment_overdue,
        overdue_items: assessment_overdue_items,
        without_tests: assessments_without_tests,
    };

    Ok(HandlerOutput::ok(ComplianceDashboardOut {
        scope: dashboard_scope(input.programme_id, input.project_id),
        source: "compliance.dashboard".to_owned(),
        generated_on: today,
        unmeasured,
        obligations,
        controls,
        tests_by_result,
        findings: findings_section,
        capa: capa_section,
        exceptions: exceptions_section,
        assessments: assessments_section,
    }))
}
