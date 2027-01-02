#![forbid(unsafe_code)]
//! T1 — the plan spine and the MSP rows (SPEC_V2 §5.1, §5.3–§5.5, §8.2, §8.3; issue #72).
//!
//! One declaration per action; the registry, the OpenAPI operation, the MCP tool and the
//! invocation route are projections of it (S04 §5.1). Nothing here speaks SQL directly — the
//! queries live [`conveyor_store::spine`] (CONTRACT §1).
//!
//! **The WSJF score never enters the database.** [`WbsOut::wsjf`] is computed on every read
//! from the four stored inputs (D-T1-4), so a score cannot go stale.
//!
//! **The one cross-cutting rule** is not here: the requester/executor exclusion lives in
//! `store::approval::record_decision_tx`, the one writer every decision path traverses
//! (D-T1-8). This module consumes it.
//!
//! Events: every mutation appends one `spine.changed` row in its own transaction, with the
//! payload `{entity, id, op}` and the topic `<entity>:<id>` — the same shape the portfolio
//! surface uses, so a subscriber watches one row or a family.

use std::collections::BTreeMap;

use crate::board::cards::cards_create;
use crate::board::{CardCreateIn, CardCreateTraceIn};
use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::spine::{
    ISSUE_CATEGORIES, ISSUE_SEVERITIES, PlanError, RESPONSE_CATEGORIES, WbsKind, WsjfInputs,
    tranche_review_has_evidence, wsjf,
};
use conveyor_domain::work_package_identity::read_work_packages;
use conveyor_domain::work_package_spec::parse_feature;
use conveyor_domain::{ApprovalError, DeciderKind, Decision, DecisionKind, ListKind, TenantId};
use conveyor_store as store;
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{etag_of, invalid, parent_error, require_precondition_with, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

pub use crate::board::views::IdIn;
pub use store::spine::{
    BaselineRecord, BenefitLinkRecord, BenefitPatch, BenefitRecord, CadencePatch, CadenceRecord,
    DemoCreditRecord, DependencyRecord, InFlightRecord, LessonRecord, NewBenefitLink,
    NewBenefitProfile, NewRegisterItem, NewStakeholderProfile, NewWbsNode, PlanStoreError,
    RegisterMspFields, RegisterRecord, StakeholderPatch, StakeholderRecord, TranchePatch,
    TrancheRecord, TrancheReviewRecord, TransitionPatch, TransitionRecord, WbsPatch, WbsRecord,
};
pub use store::work_package_lineage::WbsDependencyRecord;

/// The one event every spine mutation emits.
pub const SPINE_CHANGED: &str = "spine.changed";

/// Append one `spine.changed` row in the caller's transaction.
async fn emit_spine_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    entity: &'static str,
    id: Uuid,
    op: &'static str,
) -> Result<(), ActionError> {
    let row = store::NewEvent {
        topic: format!("{entity}:{id}"),
        event_type: SPINE_CHANGED.to_owned(),
        aggregate_type: entity.to_owned(),
        aggregate_id: id,
        payload: serde_json::json!({ "entity": entity, "id": id, "op": op }),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *conn, ctx.tenant, &row)
        .await
        .map_err(|error| {
            tracing::error!(%error, entity, op, action = ctx.action, "append the spine.changed event");
            ActionError::internal()
        })?;
    Ok(())
}

/// Advance the served record version in the caller's transaction (#1212).
///
/// A register row is part of the public standards record the snapshot worker derives (the MSP
/// registers and the gap analysis read them), so a create/edit/delete is a record-changing
/// mutation. The version and its durable refresh commit with the row itself.
async fn bump_record(conn: &mut PgConnection, ctx: &HandlerCtx) -> Result<(), ActionError> {
    store::record::bump_tx(&mut *conn, ctx.tenant)
        .await
        .map(|_version| ())
        .map_err(|error| {
            tracing::error!(%error, action = ctx.action, "record version");
            ActionError::internal()
        })
}

/// A plan store failure as the status the caller can act on.
pub(crate) fn spine_error(error: PlanStoreError, action: &str) -> ActionError {
    match error {
        PlanStoreError::NotFound { what } => ActionError::resource_not_found(what),
        PlanStoreError::Stale { what } => ActionError::new(
            412,
            "version_mismatch",
            format!("the {what} changed since it was read"),
        ),
        PlanStoreError::Parent(parent) => parent_error(parent, action),
        // v1-p5-5 (SPEC_V2 §5.1): a work package without a card has no path to the work.
        PlanStoreError::CardRequired => invalid(
            "card_id",
            "card_required",
            "a work package must name the card that executes it",
        ),
        PlanStoreError::Illegal(PlanError::CadenceWrongKind { expected, actual }) => invalid(
            "cadence_id",
            "cadence_wrong_kind",
            format!("the cadence is {actual}; a credit needs a {expected} cadence"),
        ),
        PlanStoreError::Illegal(PlanError::CadenceIllegalTransition { from, to }) => {
            ActionError::new(
                409,
                "cadence_illegal_transition",
                format!("the cadence is {from}; it cannot move to {to}"),
            )
        }
        PlanStoreError::Illegal(PlanError::DemoDeliverableNotComplete) => invalid(
            "deliverable_id",
            "deliverable_not_accepted",
            "a credit needs an accepted deliverable",
        ),
        PlanStoreError::Illegal(PlanError::DemoEvidenceMissing) => invalid(
            "deliverable_id",
            "evidence_missing",
            "a credit needs a deliverable with at least one evidence ref",
        ),
        PlanStoreError::Illegal(PlanError::DemoEvidenceUntyped) => invalid(
            "deliverable_id",
            "evidence_untyped",
            "a credit needs typed evidence refs: a non-empty string or an object with a value",
        ),
        PlanStoreError::Illegal(PlanError::RetroFindingIncomplete(key)) => invalid(
            "cadence_id",
            "finding_incomplete",
            format!(
                "the retro finding {key:?} needs a statement, evidence and, when systemic, a kata block"
            ),
        ),
        PlanStoreError::Illegal(PlanError::DependencyCycle { from, to }) => ActionError::new(
            409,
            "dependency_cycle",
            format!("{from} -> {to} would close a dependency cycle"),
        ),
        PlanStoreError::Illegal(PlanError::SelfDependency) => invalid(
            "to_project",
            "self_dependency",
            "a project cannot depend on itself",
        ),
        PlanStoreError::Illegal(PlanError::WbsSelfDependency) => invalid(
            "edges",
            "self_dependency",
            "a WBS node cannot depend on itself",
        ),
        PlanStoreError::Illegal(PlanError::WbsDependencyCycle { from, to }) => ActionError::new(
            409,
            "dependency_cycle",
            format!("WBS dependency {from} -> {to} would close a dependency cycle"),
        ),
        PlanStoreError::Illegal(PlanError::WbsDependencyUnresolved { node }) => invalid(
            "edges",
            "wbs_dependency_unresolved",
            format!("WBS node {node} does not exist in this tenant"),
        ),
        PlanStoreError::Illegal(PlanError::WbsDependencyDuplicate { to, kind }) => invalid(
            "edges",
            "duplicate_dependency",
            format!("the WBS dependency {to} ({kind}) is named more than once"),
        ),
        PlanStoreError::Illegal(PlanError::BenefitDependencyCycle { from, to }) => invalid(
            "benefit_id",
            "benefit_dependency_cycle",
            format!("{from} -> {to} would close a benefit dependency cycle"),
        ),
        PlanStoreError::Illegal(PlanError::BenefitNotInProgramme { benefit_id }) => invalid(
            "benefit_id",
            "benefit_not_in_programme",
            format!("benefit {benefit_id} is not in the programme"),
        ),
        PlanStoreError::Illegal(PlanError::SelfBenefitDependency) => invalid(
            "depends_on_id",
            "self_dependency",
            "a benefit cannot depend on itself",
        ),
        PlanStoreError::Illegal(PlanError::ChangeImpactMissing) => invalid(
            "impact",
            "change_impact_missing",
            "a change needs an impact block and the baseline it changes",
        ),
        PlanStoreError::Illegal(PlanError::BenefitProfileIncomplete { missing }) => invalid(
            "baseline",
            "benefit_profile_incomplete",
            format!("a benefit profile is missing: {missing:?}"),
        ),
        PlanStoreError::Illegal(PlanError::BenefitProfileApprovalRequired { status }) => {
            ActionError::new(
                409,
                "benefit_profile_approval_required",
                format!(
                    "benefit status {status:?} needs an approved benefit_profile gate naming this profile"
                ),
            )
        }
        PlanStoreError::Illegal(PlanError::WbsOutsideProgramme { item_id }) => invalid(
            "item_ids",
            "wbs_outside_programme",
            format!("item {item_id} does not belong to the cadence's programme"),
        ),
        PlanStoreError::Illegal(PlanError::BenefitMapIncomplete { missing }) => invalid(
            "output_ref",
            "benefit_map_incomplete",
            format!("a benefits-map edge is missing: {missing:?}"),
        ),
        PlanStoreError::Illegal(PlanError::BenefitOutputUnresolved { output_ref }) => invalid(
            "output_ref",
            "benefit_output_unresolved",
            format!(
                "output_ref {output_ref:?} names no wbs_node of this programme; pass the \
                 node's id"
            ),
        ),
        PlanStoreError::Illegal(PlanError::TrancheReviewEvidenceMissing) => invalid(
            "evidence",
            "tranche_evidence_missing",
            "a tranche review needs baselines, benefit status, the risk register and blueprint \
             alignment",
        ),
        PlanStoreError::Illegal(PlanError::TrancheReviewEvidenceUnresolved { class }) => invalid(
            "evidence",
            "tranche_review_evidence_unresolved",
            format!("the tranche review cites {class} ids that name no row of this programme"),
        ),
        PlanStoreError::Illegal(PlanError::TrancheBaselineNotApproved { kind }) => invalid(
            "evidence",
            "tranche_baseline_not_approved",
            format!(
                "a {kind} baseline is not approved; cite an approved management, governance or \
                 boundary baseline"
            ),
        ),
        PlanStoreError::Illegal(PlanError::TrancheReviewNotContinue) => ActionError::new(
            409,
            "tranche_review_not_continue",
            "only a continue review authorises the next tranche",
        ),
        PlanStoreError::Illegal(PlanError::TrancheNotReviewable { state }) => ActionError::new(
            409,
            "tranche_not_reviewable",
            format!("the tranche is {state}; a closed or retired tranche cannot be reviewed"),
        ),
        PlanStoreError::Illegal(PlanError::TrancheAlreadyReviewed) => ActionError::new(
            409,
            "tranche_already_reviewed",
            "the tranche close already has its one review",
        ),
        PlanStoreError::Illegal(PlanError::NextTrancheMissing) => ActionError::new(
            409,
            "next_tranche_missing",
            "a continue review needs the next tranche in the plan",
        ),
        PlanStoreError::Illegal(PlanError::NextTrancheNotPlanned { state }) => ActionError::new(
            409,
            "next_tranche_not_planned",
            format!("the next tranche is {state}; only a planned tranche can be authorised"),
        ),
        PlanStoreError::Illegal(PlanError::TrancheCloseNotTerminal) => ActionError::new(
            409,
            "tranche_close_not_terminal",
            "the tranche has a later tranche; only the last live tranche can close terminally",
        ),
        PlanStoreError::Illegal(PlanError::TrancheDependencyOpen { number, detail }) => {
            ActionError::new(
                409,
                "tranche_dependency_open",
                format!("tranche {number} depends on unfinished work: {detail}"),
            )
        }
        PlanStoreError::Illegal(PlanError::TrancheExitGateRefused { detail }) => ActionError::new(
            409,
            "tranche_exit_gate_refused",
            format!("the tranche cannot end: {detail}"),
        ),
        PlanStoreError::Illegal(PlanError::StandingDeclarationRefused { detail }) => {
            ActionError::new(409, "standing_declaration_refused", detail)
        }
        PlanStoreError::Illegal(PlanError::TrancheExitSetUnmet { criterion }) => invalid(
            "evidence",
            "tranche_exit_set_unmet",
            format!("the tranche exit criterion {criterion:?} is not assessed met"),
        ),
        PlanStoreError::Illegal(PlanError::BenefitBaselineMissing) => invalid(
            "baseline",
            "benefit_baseline_missing",
            "a benefit with no measured baseline cannot record a post-transition measurement",
        ),
        PlanStoreError::Illegal(PlanError::BenefitMeasurementInvalid { field }) => invalid(
            field,
            "benefit_measurement_invalid",
            "a baseline or post reading is a number and a unit; a missing value, a blank unit \
             and a placeholder unit are not measurements",
        ),
        PlanStoreError::Illegal(PlanError::BenefitMeasurementEvidenceMissing) => invalid(
            "evidence",
            "benefit_measurement_evidence_missing",
            "the readings a realized claim cites must each carry the evidence behind them",
        ),
        PlanStoreError::Illegal(PlanError::BenefitPostMeasurementMissing) => invalid(
            "post_measured_at",
            "benefit_post_measurement_missing",
            "a benefit is realised only by a post measurement taken after the transition was \
             enacted",
        ),
        PlanStoreError::Illegal(PlanError::BenefitChangeRequired) => ActionError::new(
            409,
            "benefit_change_required",
            "an approved profile's measurement fields change only through an approved change \
             request",
        ),
        PlanStoreError::Illegal(PlanError::ChangeNotApproved) => ActionError::new(
            409,
            "change_not_approved",
            "the cited change is not an approved change request of this project",
        ),
        PlanStoreError::Illegal(PlanError::BenefitInTransition) => ActionError::new(
            409,
            "benefit_in_transition",
            "the benefit is in an open transition",
        ),
        PlanStoreError::Illegal(PlanError::BenefitRetired) => {
            ActionError::new(409, "benefit_retired", "the benefit profile is retired")
        }
        PlanStoreError::Illegal(PlanError::TrancheUnderReview) => {
            ActionError::new(409, "tranche_under_review", "the tranche is under review")
        }
        PlanStoreError::Illegal(PlanError::TrancheRetired) => {
            ActionError::new(409, "tranche_retired", "the tranche is retired")
        }
        PlanStoreError::Illegal(PlanError::TrancheNotPaused { state }) => ActionError::new(
            409,
            "tranche_not_paused",
            format!("the tranche is {state}; only a paused tranche can be resumed"),
        ),
        PlanStoreError::Illegal(PlanError::TrancheResumeApprovalMissing { approval_id }) => {
            invalid(
                "approval_id",
                "approval_missing",
                format!(
                    "approval {approval_id} is not an approved tranche.resume gate naming this \
                 tranche"
                ),
            )
        }
        PlanStoreError::Illegal(PlanError::TrancheNotReopenable { state }) => ActionError::new(
            409,
            "tranche_not_reopenable",
            format!(
                "the tranche is {state}; only a closed or authorised tranche (or a planned \
                 genesis tranche being authorised) can be reopened"
            ),
        ),
        PlanStoreError::Illegal(PlanError::TrancheReopenApprovalMissing { approval_id }) => {
            invalid(
                "approval_id",
                "approval_missing",
                format!(
                    "approval {approval_id} is not an approved tranche.reopen gate naming this \
                 tranche"
                ),
            )
        }
        PlanStoreError::Illegal(PlanError::TrancheReopenNotGenesis { number }) => ActionError::new(
            409,
            "tranche_reopen_not_genesis",
            format!(
                "tranche {number} cannot be re-authorised by reopen; only the programme's \
                 genesis tranche can be reopened to authorised"
            ),
        ),
        PlanStoreError::Illegal(PlanError::TrancheReopenDecisionInvalid { decision_ref }) => {
            invalid(
                "decision_ref",
                "decision_ref_invalid",
                format!(
                    "decision {decision_ref} is not a published decision document in this tenant"
                ),
            )
        }
        PlanStoreError::Illegal(PlanError::RetroFindingWithoutLesson(key)) => invalid(
            "cadence_id",
            "retro_finding_without_lesson",
            format!("the retro finding {key:?} has no lesson; propose one before closing"),
        ),
        PlanStoreError::Illegal(PlanError::ClosureAssetMissing) => ActionError::new(
            409,
            "programme_closure_asset_missing",
            "the programme has no approved closure asset; decide its closure first",
        ),
        PlanStoreError::Illegal(PlanError::RealizationPlanMissing) => ActionError::new(
            409,
            "programme_realization_plan_missing",
            "the programme has no approved or published benefits realization plan",
        ),
        PlanStoreError::Illegal(PlanError::PostClosureOwnerMissing) => ActionError::new(
            409,
            "programme_post_closure_owner_missing",
            "the realization plan's post_closure_owner must name a job id in this tenant",
        ),
        PlanStoreError::Illegal(PlanError::LessonEvidenceMissing) => invalid(
            "evidence",
            "required",
            "a lesson needs at least one evidence reference",
        ),
        PlanStoreError::PiPlanNotApproved => ActionError::new(
            409,
            "pi_plan_not_approved",
            "the PI plan has no approved human decision: a person must approve it with \
             cadences.approve_plan before any card is drafted",
        ),
        PlanStoreError::Approval(error) => plan_approval_error(error, action),
        PlanStoreError::Illegal(other) => invalid("input", "plan_refused", other.to_string()),
        PlanStoreError::Conflict { what, why } => {
            ActionError::new(409, "conflict", format!("the {what} was refused: {why}"))
        }
        PlanStoreError::Vocabulary { what, value } => {
            tracing::error!(what, value = %value, "a stored spine value is outside the domain");
            ActionError::internal()
        }
        PlanStoreError::Database(error) => store_error(error, action),
    }
}

/// A gate or decision refusal on the PI-plan approval path.
fn plan_approval_error(error: store::ApprovalStoreError, action: &str) -> ActionError {
    match error {
        store::ApprovalStoreError::NotFound => ActionError::resource_not_found("such approval"),
        store::ApprovalStoreError::Conflict => ActionError::new(
            409,
            "conflict",
            format!("{action:?}: a pending approval already gates this plan"),
        ),
        store::ApprovalStoreError::AlreadyDecided => ActionError::new(
            409,
            "conflict",
            format!("{action:?}: this approver already decided the gate"),
        ),
        store::ApprovalStoreError::Illegal(ApprovalError::RequesterCannotDecide) => {
            ActionError::new(
                409,
                "requester_cannot_decide",
                format!("{action:?}: the person who opened the plan's gate cannot decide it"),
            )
        }
        store::ApprovalStoreError::Illegal(error) => {
            ActionError::new(409, "conflict", error.to_string())
        }
        store::ApprovalStoreError::Vocabulary { what, value } => {
            tracing::error!(what, value = %value, "a stored approval value is outside the domain");
            ActionError::internal()
        }
        store::ApprovalStoreError::Parent(error) => parent_error(error, action),
        store::ApprovalStoreError::Run(error) => {
            tracing::error!(%error, action, "decide a PI plan gate");
            ActionError::internal()
        }
        store::ApprovalStoreError::HumanOnlyGate { .. } => ActionError::new(
            403,
            "human_only",
            format!("{action:?}: a PI plan is approved by a person"),
        ),
        store::ApprovalStoreError::ExecutorGateHumanOnly => ActionError::new(
            403,
            "executor_gate_requires_human",
            format!("{action:?}: an executor gate must be decided by a person"),
        ),
        store::ApprovalStoreError::EvalScopeRequired => ActionError::new(
            403,
            "eval_scope_required",
            format!("{action:?}: an eval sign-off needs evals:approve"),
        ),
        store::ApprovalStoreError::AnswerMissing => crate::control::invalid(
            "note",
            "missing",
            format!(
                "{action:?}: this gate requires an answer; a decision with no note answers nothing"
            ),
        ),
        store::ApprovalStoreError::ImplementerCannotDecide => ActionError::new(
            403,
            "implementer_cannot_decide",
            format!(
                "{action:?}: the implementing principal of a development project cannot decide \
                 the gate that judges its own work (SPEC_V2 §5.4); the gate stays pending for a \
                 different principal"
            ),
        ),
        store::ApprovalStoreError::Database(error) => store_error(error, action),
        other => crate::control::approval_error(other, action),
    }
}

fn trimmed(value: Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

// ── views ───────────────────────────────────────────────────────────────────────────────

/// A WBS node as every `wbs.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsOut {
    /// The row id.
    pub id: String,
    /// The owning project.
    pub project_id: String,
    /// The parent node.
    pub parent_id: Option<String>,
    /// Sibling order.
    pub position: f64,
    /// The kind.
    pub kind: String,
    /// The title.
    pub title: String,
    /// The body.
    pub body: String,
    /// The status.
    pub status: String,
    /// The acceptance criteria.
    pub acceptance: Value,
    /// The evidence.
    pub evidence: Value,
    /// The card, if any.
    pub card_id: Option<String>,
    /// WSJF business value.
    pub business_value: i32,
    /// WSJF time criticality.
    pub time_criticality: i32,
    /// WSJF risk reduction.
    pub risk_reduction: i32,
    /// WSJF job size.
    pub job_size: i32,
    /// The computed score; never stored.
    pub wsjf: f64,
    /// Free-form metadata.
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

fn wbs_out(record: &WbsRecord) -> Result<WbsOut, ActionError> {
    let score = wsjf(record.inputs()).map_err(|error| spine_error(error.into(), "wbs.read"))?;
    Ok(WbsOut {
        id: record.id.to_string(),
        project_id: record.project_id.to_string(),
        parent_id: record.parent_id.map(|id| id.to_string()),
        position: record.position,
        kind: record.kind.clone(),
        title: record.title.clone(),
        body: record.body.clone(),
        status: record.status.clone(),
        acceptance: record.acceptance.clone(),
        evidence: record.evidence.clone(),
        card_id: record.card_id.map(|id| id.to_string()),
        business_value: record.business_value,
        time_criticality: record.time_criticality,
        risk_reduction: record.risk_reduction,
        job_size: record.job_size,
        wsjf: score,
        meta: record.meta.clone(),
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    })
}

/// `wbs.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsCreateIn {
    /// The owning project.
    pub project_id: Uuid,
    /// The parent node.
    pub parent_id: Option<Uuid>,
    /// Sibling order; absent appends.
    pub position: Option<f64>,
    /// `phase | deliverable | work_package | milestone`.
    pub kind: String,
    /// The title.
    pub title: String,
    /// The body.
    pub body: Option<String>,
    /// The acceptance criteria.
    pub acceptance: Option<Value>,
    /// The card that executes this node. Required — and stored — for a `work_package` node, whose
    /// card is the path from the plan to the work; ignored for every other kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// WSJF business value.
    pub business_value: Option<i32>,
    /// WSJF time criticality.
    pub time_criticality: Option<i32>,
    /// WSJF risk reduction.
    pub risk_reduction: Option<i32>,
    /// WSJF job size; defaults to 1.
    pub job_size: Option<i32>,
    /// Free-form metadata.
    pub meta: Option<Value>,
    /// The approved change request that authorises this mutation under the project's approved
    /// scope baseline. Required once such a baseline exists (`409 rebaseline_requires_change`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
}

/// `wbs.update`; every field is optional and `If-Match` is required.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsUpdateIn {
    /// The node to edit.
    pub id: Uuid,
    /// A new title.
    pub title: Option<String>,
    /// A new body.
    pub body: Option<String>,
    /// A new status.
    pub status: Option<String>,
    /// New acceptance criteria.
    pub acceptance: Option<Value>,
    /// New evidence.
    pub evidence: Option<Value>,
    /// A new card.
    pub card_id: Option<Uuid>,
    /// WSJF business value; all four inputs together.
    pub business_value: Option<i32>,
    /// WSJF time criticality.
    pub time_criticality: Option<i32>,
    /// WSJF risk reduction.
    pub risk_reduction: Option<i32>,
    /// WSJF job size.
    pub job_size: Option<i32>,
    /// A new sibling order.
    pub position: Option<f64>,
    /// A new parent.
    pub parent_id: Option<Uuid>,
    /// The approved change request that authorises this mutation under the project's approved
    /// scope baseline. Required once such a baseline exists (`409 rebaseline_requires_change`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
}

/// `wbs.delete`; `If-Match` is required.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsDeleteIn {
    /// The node to remove.
    pub id: Uuid,
    /// The approved change request that authorises this mutation under the project's approved
    /// scope baseline. Required once such a baseline exists (`409 rebaseline_requires_change`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
}

/// `wbs.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsListIn {
    /// The project whose tree is read.
    pub project_id: Uuid,
}

/// `wbs.cards_backfill` — the governed bulk backfill of work-package cards.
///
/// Every `work_package` WBS node of the named project (or of every project when neither id
/// nor key is given) that carries no `card_id` gets a card on its project's first board's
/// intake lane, carrying `meta.wbs_node_id`, and the node records the card id. A node that
/// already carries a card is skipped, so a re-run creates nothing; `dry_run` computes the
/// same plan and writes nothing.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsCardsBackfillIn {
    /// Restrict the backfill to one project by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Restrict the backfill to one project by its tenant-unique key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_key: Option<String>,
    /// Compute the plan and write nothing when true (default false).
    #[serde(default)]
    pub dry_run: bool,
    /// The card type the created cards carry. Absent resolves `feature`, then
    /// `development_feature_new`, then `delivery`, and refuses `422 card_type_required` when
    /// the tenant carries none of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_type_code: Option<String>,
    /// The trace edge an architecture-governed card is born with (the same contract as
    /// `cards.create`); a governed board or ADM-phase node with no link is refused
    /// `409 card_trace_link_required`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_link: Option<CardCreateTraceIn>,
    /// The approved change request that authorises the card link under an approved scope
    /// baseline (`409 rebaseline_requires_change` when one exists and this is absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
}

/// One work-package node the backfill examined.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsCardsBackfillNodeOut {
    /// The WBS node id.
    pub node_id: String,
    /// The node's title (the card name).
    pub title: String,
    /// The card linked to the node, when it has one (created or already carried).
    pub card_id: Option<String>,
    /// `created | already_carded | would_create`.
    pub status: String,
}

/// `wbs.cards_backfill` result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsCardsBackfillOut {
    /// Whether the run was a dry run.
    pub dry_run: bool,
    /// Cards created by this run (0 on a dry run).
    pub created: usize,
    /// Work-package nodes skipped because they already carried a card.
    pub skipped: usize,
    /// One row per work-package node examined, in the project's node order.
    pub nodes: Vec<WbsCardsBackfillNodeOut>,
}

/// One typed WBS dependency edge in `wbs.dependencies_set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsDependencyEdgeIn {
    /// The prerequisite WBS node.
    pub to: Uuid,
    /// `needs | blocks | supersedes | informs`; `needs` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// `wbs.dependencies_set` — replace one WBS node's outgoing dependency edges.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsDependenciesSetIn {
    /// The dependent WBS node.
    pub id: Uuid,
    /// The typed outgoing edges; replaces the node's existing outgoing edges.
    #[serde(default)]
    pub edges: Vec<WbsDependencyEdgeIn>,
    /// The approved change request that authorises this mutation under the project's approved
    /// scope baseline (same guard as `wbs.update`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
}

/// One WBS dependency edge as `wbs.dependencies_*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WbsDependencyOut {
    /// The row id.
    pub id: String,
    /// The dependent node.
    pub from_node: String,
    /// The prerequisite node.
    pub to_node: String,
    /// `blocks | needs | supersedes | informs`.
    pub kind: String,
    /// Free-form metadata.
    pub meta: Value,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

fn wbs_dependency_out(record: &WbsDependencyRecord) -> WbsDependencyOut {
    WbsDependencyOut {
        id: record.id.to_string(),
        from_node: record.from_node.to_string(),
        to_node: record.to_node.to_string(),
        kind: record.kind.clone(),
        meta: record.meta.clone(),
        created_at: record.created_at,
    }
}

/// A baseline as `baselines.*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BaselineOut {
    /// The row id.
    pub id: String,
    /// The owning project.
    pub project_id: String,
    /// `scope | schedule | cost`.
    pub kind: String,
    /// The frozen snapshot.
    pub snapshot: Value,
    /// When it was taken.
    pub taken_at: DateTime<Utc>,
    /// Who took it.
    pub taken_by: String,
    /// Who approved it.
    pub approved_by: Option<String>,
    /// The If-Match version.
    pub version: i64,
}

fn baseline_out(record: &BaselineRecord) -> BaselineOut {
    BaselineOut {
        id: record.id.to_string(),
        project_id: record.project_id.to_string(),
        kind: record.kind.clone(),
        snapshot: record.snapshot.clone(),
        taken_at: record.taken_at,
        taken_by: record.taken_by.to_string(),
        approved_by: record.approved_by.map(|id| id.to_string()),
        version: record.version,
    }
}

/// `baselines.take`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BaselineTakeIn {
    /// The project to baseline.
    pub project_id: Uuid,
    /// `scope | schedule | cost`; `scope` when absent.
    pub kind: Option<String>,
    /// The approved change request that authorises advancing past an approved baseline
    /// (T3, #74). Required when an approved baseline of this `kind` already exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
}

/// `baselines.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BaselineListIn {
    /// The project whose baselines are read.
    pub project_id: Uuid,
}

/// A register row as `registers.*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RegisterOut {
    /// The row id.
    pub id: String,
    /// The owning project; null for a programme-level row.
    pub project_id: Option<String>,
    /// The owning programme; null for a project-level row.
    pub programme_id: Option<String>,
    /// The kind.
    pub kind: String,
    /// The human code.
    pub code: String,
    /// The title.
    pub title: String,
    /// The body.
    pub body: String,
    /// The owning job.
    pub owner_job_id: Option<String>,
    /// The status.
    pub status: String,
    /// The severity.
    pub severity: Option<String>,
    /// The probability.
    pub probability: Option<String>,
    /// The impact.
    pub impact: Option<i32>,
    /// Related links.
    pub links: Value,
    /// The baseline a change changes.
    pub baseline_ref: Option<String>,
    /// When the row is next reviewed.
    pub review_at: Option<NaiveDate>,
    /// The recorded response.
    pub response: Option<String>,
    /// The probability after the response is implemented (0135, #1590).
    pub probability_after: Option<String>,
    /// The impact after the response is implemented (0135, #1590).
    pub impact_after: Option<i32>,
    /// When the risk might materialise (0135, #1590).
    pub proximity_on: Option<NaiveDate>,
    /// The expected value the response is judged against (0135, #1590).
    pub expected_value: Option<f64>,
    /// The guide's response category (0135, #1590).
    pub response_category: Option<String>,
    /// The residual risk once the response is implemented (0135, #1590).
    pub residual_note: Option<String>,
    /// The person assigned to carry out the response (0135, #1590).
    pub action_owner_job_id: Option<String>,
    /// When an issue was raised (0135, #1590).
    pub raised_on: Option<NaiveDate>,
    /// When an issue was resolved (0135, #1590).
    pub resolved_on: Option<NaiveDate>,
    /// Who raised an issue (0135, #1590).
    pub raised_by_job_id: Option<String>,
    /// The guide's issue category (0135, #1590).
    pub category: Option<String>,
    /// The change-control row an issue cites (0135, #1590).
    pub change_item_id: Option<String>,
    /// How an issue was resolved (0135, #1590).
    pub resolution: Option<String>,
    /// The lessons learned from the response (0135, #1590).
    pub lessons: Option<String>,
    /// Metadata; a change's impact block lives here.
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

fn register_out(record: &RegisterRecord) -> RegisterOut {
    RegisterOut {
        id: record.id.to_string(),
        project_id: record.project_id.map(|id| id.to_string()),
        programme_id: record.programme_id.map(|id| id.to_string()),
        kind: record.kind.clone(),
        code: record.code.clone(),
        title: record.title.clone(),
        body: record.body.clone(),
        owner_job_id: record.owner_job_id.map(|id| id.to_string()),
        status: record.status.clone(),
        severity: record.severity.clone(),
        probability: record.probability.clone(),
        impact: record.impact,
        links: record.links.clone(),
        baseline_ref: record.baseline_ref.map(|id| id.to_string()),
        review_at: record.review_at,
        response: record.response.clone(),
        probability_after: record.probability_after.clone(),
        impact_after: record.impact_after,
        proximity_on: record.proximity_on,
        expected_value: record.expected_value.and_then(|value| value.to_f64()),
        response_category: record.response_category.clone(),
        residual_note: record.residual_note.clone(),
        action_owner_job_id: record.action_owner_job_id.map(|id| id.to_string()),
        raised_on: record.raised_on,
        resolved_on: record.resolved_on,
        raised_by_job_id: record.raised_by_job_id.map(|id| id.to_string()),
        category: record.category.clone(),
        change_item_id: record.change_item_id.map(|id| id.to_string()),
        resolution: record.resolution.clone(),
        lessons: record.lessons.clone(),
        meta: record.meta.clone(),
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// `registers.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RegisterCreateIn {
    /// The owning project; exactly one of this and `programme_id` is set.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The owning programme; exactly one of this and `project_id` is set.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// `risk | issue | assumption | dependency | benefit | change`.
    pub kind: String,
    /// The human code.
    #[serde(default)]
    pub code: Option<String>,
    /// The title.
    pub title: String,
    /// The body.
    #[serde(default)]
    pub body: Option<String>,
    /// The owning job.
    #[serde(default)]
    pub owner_job_id: Option<Uuid>,
    /// The status.
    #[serde(default)]
    pub status: Option<String>,
    /// The severity.
    #[serde(default)]
    pub severity: Option<String>,
    /// The probability.
    #[serde(default)]
    pub probability: Option<String>,
    /// The impact.
    #[serde(default)]
    pub impact: Option<i32>,
    /// Related links.
    #[serde(default)]
    pub links: Option<Value>,
    /// The baseline a change changes.
    #[serde(default)]
    pub baseline_ref: Option<Uuid>,
    /// When the row is next reviewed (required for an open risk or issue).
    #[serde(default)]
    pub review_at: Option<NaiveDate>,
    /// The recorded response.
    #[serde(default)]
    pub response: Option<String>,
    /// The probability after the response is implemented (0135, #1590).
    #[serde(default)]
    pub probability_after: Option<String>,
    /// The impact after the response is implemented (0135, #1590).
    #[serde(default)]
    pub impact_after: Option<i32>,
    /// When the risk might materialise (0135, #1590).
    #[serde(default)]
    pub proximity_on: Option<NaiveDate>,
    /// The expected value the response is judged against (0135, #1590).
    #[serde(default)]
    pub expected_value: Option<f64>,
    /// The guide's response category (0135, #1590).
    #[serde(default)]
    pub response_category: Option<String>,
    /// The residual risk once the response is implemented (0135, #1590).
    #[serde(default)]
    pub residual_note: Option<String>,
    /// The person assigned to carry out the response (0135, #1590).
    #[serde(default)]
    pub action_owner_job_id: Option<Uuid>,
    /// When an issue was raised (0135, #1590).
    #[serde(default)]
    pub raised_on: Option<NaiveDate>,
    /// When an issue was resolved (0135, #1590).
    #[serde(default)]
    pub resolved_on: Option<NaiveDate>,
    /// Who raised an issue (0135, #1590).
    #[serde(default)]
    pub raised_by_job_id: Option<Uuid>,
    /// The guide's issue category (0135, #1590).
    #[serde(default)]
    pub category: Option<String>,
    /// The change-control row an issue cites (0135, #1590).
    #[serde(default)]
    pub change_item_id: Option<Uuid>,
    /// How an issue was resolved (0135, #1590).
    #[serde(default)]
    pub resolution: Option<String>,
    /// The lessons learned from the response (0135, #1590).
    #[serde(default)]
    pub lessons: Option<String>,
    /// Metadata; a change's impact block lives here.
    #[serde(default)]
    pub meta: Option<Value>,
}

/// `registers.update`; `If-Match` is required.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RegisterUpdateIn {
    /// The row to edit.
    pub id: Uuid,
    /// Move the row to a programme (a project-scoped row cannot gain one).
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// The new status.
    #[serde(default)]
    pub status: Option<String>,
    /// The new title.
    #[serde(default)]
    pub title: Option<String>,
    /// The new human code.
    #[serde(default)]
    pub code: Option<String>,
    /// The new body.
    #[serde(default)]
    pub body: Option<String>,
    /// The new severity.
    #[serde(default)]
    pub severity: Option<String>,
    /// The new probability.
    #[serde(default)]
    pub probability: Option<String>,
    /// The new owning job.
    #[serde(default)]
    pub owner_job_id: Option<Uuid>,
    /// The new impact.
    #[serde(default)]
    pub impact: Option<i32>,
    /// New related links (a risk must keep at least one).
    #[serde(default)]
    pub links: Option<Value>,
    /// The new review date (an open risk or issue must keep one).
    #[serde(default)]
    pub review_at: Option<NaiveDate>,
    /// The recorded response.
    #[serde(default)]
    pub response: Option<String>,
    /// The probability after the response is implemented (0135, #1590).
    #[serde(default)]
    pub probability_after: Option<String>,
    /// The impact after the response is implemented (0135, #1590).
    #[serde(default)]
    pub impact_after: Option<i32>,
    /// When the risk might materialise (0135, #1590).
    #[serde(default)]
    pub proximity_on: Option<NaiveDate>,
    /// The expected value the response is judged against (0135, #1590).
    #[serde(default)]
    pub expected_value: Option<f64>,
    /// The guide's response category (0135, #1590).
    #[serde(default)]
    pub response_category: Option<String>,
    /// The residual risk once the response is implemented (0135, #1590).
    #[serde(default)]
    pub residual_note: Option<String>,
    /// The person assigned to carry out the response (0135, #1590).
    #[serde(default)]
    pub action_owner_job_id: Option<Uuid>,
    /// When an issue was raised (0135, #1590).
    #[serde(default)]
    pub raised_on: Option<NaiveDate>,
    /// When an issue was resolved (0135, #1590).
    #[serde(default)]
    pub resolved_on: Option<NaiveDate>,
    /// Who raised an issue (0135, #1590).
    #[serde(default)]
    pub raised_by_job_id: Option<Uuid>,
    /// The guide's issue category (0135, #1590).
    #[serde(default)]
    pub category: Option<String>,
    /// The change-control row an issue cites (0135, #1590).
    #[serde(default)]
    pub change_item_id: Option<Uuid>,
    /// How an issue was resolved (0135, #1590).
    #[serde(default)]
    pub resolution: Option<String>,
    /// The lessons learned from the response (0135, #1590).
    #[serde(default)]
    pub lessons: Option<String>,
    /// New metadata.
    #[serde(default)]
    pub meta: Option<Value>,
}

/// `registers.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("oneOf" = [
    {
        "required": ["project_id"],
        "properties": {"programme_id": {"type": "null"}}
    },
    {
        "required": ["programme_id"],
        "properties": {"project_id": {"type": "null"}}
    }
]))]
pub struct RegisterListIn {
    /// The project whose register is read; exactly one of this and `programme_id` is set.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The programme whose register is read (the programme-level rows).
    #[serde(default)]
    pub programme_id: Option<Uuid>,
    /// Narrow the page to one `kind` (`risk | issue | assumption | dependency | benefit |
    /// change`).
    #[serde(default)]
    pub kind: Option<String>,
}

/// A dependency edge as `project_dependencies.*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DependencyOut {
    /// The row id.
    pub id: String,
    /// The programme, when the edge belongs to one.
    pub programme_id: Option<String>,
    /// The source project.
    pub from_project: String,
    /// The target project.
    pub to_project: String,
    /// `blocks | needs | supersedes | informs`.
    pub kind: String,
    /// The status.
    pub status: String,
    /// Free-form metadata.
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
}

fn dependency_out(record: &DependencyRecord) -> DependencyOut {
    DependencyOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.map(|id| id.to_string()),
        from_project: record.from_project.to_string(),
        to_project: record.to_project.to_string(),
        kind: record.kind.clone(),
        status: record.status.clone(),
        meta: record.meta.clone(),
        version: record.version,
    }
}

/// `project_dependencies.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DependencyCreateIn {
    /// The programme, when the edge belongs to one.
    pub programme_id: Option<Uuid>,
    /// The source project.
    pub from_project: Uuid,
    /// The target project.
    pub to_project: Uuid,
    /// `blocks | needs | supersedes | informs`; `blocks` when absent.
    pub kind: Option<String>,
    /// Free-form metadata.
    pub meta: Option<Value>,
}

/// `project_dependencies.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DependencyListIn {
    /// The project whose edges are read.
    pub project_id: Uuid,
}

/// One in-flight project.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct InFlightOut {
    /// The project id.
    pub id: String,
    /// The key.
    pub key: String,
    /// The name.
    pub name: String,
    /// The status.
    pub status: String,
    /// The programme, if any.
    pub programme_id: Option<String>,
    /// The If-Match version.
    pub version: i64,
}

/// One in-flight programme. A programme with no projects is still in flight.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct InFlightProgrammeOut {
    /// The programme id.
    pub id: String,
    /// The name.
    pub name: String,
    /// The status.
    pub status: String,
    /// The If-Match version.
    pub version: i64,
}

/// `portfolio.in_flight`'s output: the project page plus the in-flight programmes, the derived
/// `work.progress` document and each project's observed activity window.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct InFlightPageOut {
    /// The in-flight projects — the page envelope's rows, unchanged.
    pub items: Vec<InFlightOut>,
    /// The programmes in the in-flight set; a programme with no projects still appears.
    pub programmes: Vec<InFlightProgrammeOut>,
    /// The cursor for the next page, if there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// The tenant's derived `work.progress` (SPEC_V2 §10.5.9): `portfolio`, and maps keyed by id
    /// for `programme`, `tranche`, `project` and `card`. Computed by the same store read the
    /// snapshot publishes; no client authors a percentage or derives these counts.
    #[serde(default)]
    pub progress: Value,
    /// Each project's observed activity window (`work.project_activity`): `started_at` and
    /// `last_activity_at` over its cards and runs. A project with no event is absent.
    #[serde(default)]
    pub project_activity: Value,
}

/// `portfolio.in_flight` — the shared page envelope and the portfolio to read.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct InFlightIn {
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
    /// The portfolio whose members are read; absent means the tenant's default portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
}

/// A tranche as `tranches.*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheOut {
    /// The row id.
    pub id: String,
    /// The programme.
    pub programme_id: String,
    /// The tranche number.
    pub number: i32,
    /// The ART's name/topic (#1595 P2).
    pub name: String,
    /// The state.
    pub state: String,
    /// Entry criteria.
    pub entry_criteria: Value,
    /// Exit criteria.
    pub exit_criteria: Value,
    /// The baseline it is managed against.
    pub baseline_ref: Option<String>,
    /// The review date.
    pub review_at: Option<DateTime<Utc>>,
    /// Why the tranche was retired; empty unless `state='retired'`.
    pub retired_reason: String,
    /// When the tranche was authorised, if it has been.
    pub authorised_at: Option<DateTime<Utc>>,
    /// The review that authorised it.
    pub authorisation_review_id: Option<String>,
    /// The approved `tranche.reopen` gate that re-authorised it, when a reopen set it.
    pub authorisation_approval_id: Option<String>,
    /// The If-Match version.
    pub version: i64,
}

fn tranche_out(record: &TrancheRecord) -> TrancheOut {
    TrancheOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        number: record.number,
        name: record.name.clone(),
        state: record.state.clone(),
        entry_criteria: record.entry_criteria.clone(),
        exit_criteria: record.exit_criteria.clone(),
        baseline_ref: record.baseline_ref.map(|id| id.to_string()),
        review_at: record.review_at,
        retired_reason: record.retired_reason.clone(),
        authorised_at: record.authorised_at,
        authorisation_review_id: record.authorisation_review_id.map(|id| id.to_string()),
        authorisation_approval_id: record.authorisation_approval_id.map(|id| id.to_string()),
        version: record.version,
    }
}

/// `tranches.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheCreateIn {
    /// The programme.
    pub programme_id: Uuid,
    /// The tranche number.
    pub number: i32,
    /// The ART's name/topic; absent is `Tranche <number>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Entry criteria.
    pub entry_criteria: Option<Value>,
    /// Exit criteria.
    pub exit_criteria: Option<Value>,
    /// The review date.
    pub review_at: Option<DateTime<Utc>>,
}

/// `tranches.review`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheReviewIn {
    /// The tranche.
    pub id: Uuid,
    /// `continue | pause | stop | close`.
    pub decision: String,
    /// The evidence: baselines, benefit status, the risk register and blueprint alignment.
    pub evidence: Value,
    /// The published `tranche-review` document the decision is recorded against.
    ///
    /// Optional in the schema, and refused by the handler when absent: the journal's recorded
    /// inputs from before conveyor#1460 never carried the field and must still validate against
    /// the action's contract (`registry::journal_inputs_match_their_action_schemas`), while every
    /// new review is required to name its document.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// The published P0 standing-delegation decision output the reviewer acts under.
    pub delegation_ref: Uuid,
}

/// The gate a tranche review is decided under (`tranches.review`).
pub const TRANCHE_REVIEW_GATE: &str = "tranches.review";

/// The part every approval target of a tranche review starts with: the tranche.
///
/// The tranche driver (`apps/server/src/tranche_driver.rs`) asks for a review under this text alone.
/// It names no outcome, so an approval of it authorises no review.
pub fn tranche_review_target(tranche_id: Uuid) -> String {
    format!("tranche/{tranche_id}/review")
}

/// `tranches.review`'s approval target: what the gate authorises, computed from the input alone.
///
/// The person deciding reads the outcome here and, for a review that ends the tranche, the commit
/// it is judged at. The approval authorises that outcome at that commit and nothing else, so an
/// input that ends the tranche without naming a commit has no target.
fn target_tranches_review(input: &TrancheReviewIn) -> Result<String, String> {
    tranche_review_approval_target(
        input.id,
        &input.decision,
        review_snapshot_sha(&input.evidence).as_deref(),
    )
}

/// The target of an approval for one review outcome of a tranche: `continue` and `close` with the
/// full commit they are judged at, `pause` and `stop` without one.
pub fn tranche_review_approval_target(
    tranche_id: Uuid,
    decision: &str,
    sha: Option<&str>,
) -> Result<String, String> {
    let target = tranche_outcome_target(tranche_id, decision);
    if !ends_tranche(decision) {
        return Ok(target);
    }
    let sha = sha.filter(|sha| is_git_sha(sha)).ok_or_else(|| {
        "a review that continues or closes a tranche names the commit it is judged at in \
         evidence.snapshot_sha (40 hex characters)"
            .to_owned()
    })?;
    Ok(format!("{target} at commit {}", sha.to_ascii_lowercase()))
}

/// The key of an approval's `meta` under which the engine records that it judged the request.
pub const REVIEW_REQUEST_JUDGED: &str = "tranche_review_judged";
const REVIEW_REQUEST_SCHEMA: &str = "tranche-review-request/v1";

/// A request to end a tranche that the exit gate passed.
pub struct JudgedReviewRequest {
    /// The line about the judged commit, for the person deciding.
    pub note: String,
    /// What the approval's `meta` carries under [`REVIEW_REQUEST_JUDGED`].
    pub mark: Value,
}

/// Judge a request for an approval of `action` with this `input`. A request to continue or close a
/// tranche is refused with the exit gate's reasons unless the tranche passes at the named commit;
/// `None` for any other request.
///
/// Whatever opens a [`TRANCHE_REVIEW_GATE`] approval calls this and stores the mark: a review does
/// not accept an approval without it.
pub async fn judge_review_request_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    action: Option<&str>,
    input: Option<&Value>,
) -> Result<Option<JudgedReviewRequest>, ActionError> {
    let (Some(TRANCHE_REVIEW_GATE), Some(input)) = (action, input) else {
        return Ok(None);
    };
    let input: TrancheReviewIn = serde_json::from_value(input.clone())
        .map_err(|error| invalid("input", "invalid_value", error.to_string()))?;
    if !ends_tranche(&input.decision) {
        return Ok(None);
    }
    // A continue or close that names no commit is the same refusal the review action gives: the
    // person deciding sees the reason, not a generic schema error.
    let target = target_tranches_review(&input).map_err(|_| tranche_review_unpinned())?;
    let sha = review_snapshot_sha(&input.evidence).unwrap_or_default();
    let refused = |error| spine_error(error, TRANCHE_REVIEW_GATE);
    let tranche = store::spine::get_tranche_tx(&mut *tx, tenant, input.id)
        .await
        .map_err(refused)?
        .ok_or_else(|| ActionError::resource_not_found("tranche"))?;
    let mut evidence = input.evidence;
    evidence["snapshot_sha"] = Value::String(sha.clone());
    store::tranche_exit::tranche_request_gate_tx(&mut *tx, tenant, &tranche, &evidence)
        .await
        .map_err(refused)?;
    let note = store::tranche_exit::describe_snapshot_tx(&mut *tx, tenant, &tranche, &sha)
        .await
        .map_err(refused)?;
    let mark = review_request_mark(&target, &sha);
    Ok(Some(JudgedReviewRequest { note, mark }))
}

fn review_request_mark(target: &str, sha: &str) -> Value {
    serde_json::json!({
        "schema": REVIEW_REQUEST_SCHEMA,
        "target": target,
        "snapshot_sha": sha,
    })
}

/// The approval target of one review outcome, without its commit.
fn tranche_outcome_target(tranche_id: Uuid, decision: &str) -> String {
    format!("{} {}", tranche_review_target(tranche_id), decision.trim())
}

/// Whether a review decision ends the tranche, and so passes the exit gate.
fn ends_tranche(decision: &str) -> bool {
    matches!(decision.trim(), "continue" | "close")
}

/// The commit a review names: `snapshot_sha`, or the nested `snapshot.git_sha` when that is absent.
fn review_snapshot_sha(evidence: &Value) -> Option<String> {
    evidence
        .get("snapshot_sha")
        .or_else(|| evidence.pointer("/snapshot/git_sha"))
        .and_then(Value::as_str)
        .filter(|sha| is_git_sha(sha))
        .map(str::to_ascii_lowercase)
}

/// `tranches.update`; `If-Match` is required.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheUpdateIn {
    /// The tranche.
    pub id: Uuid,
    /// The ART's name/topic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Entry criteria.
    pub entry_criteria: Option<Value>,
    /// Exit criteria.
    pub exit_criteria: Option<Value>,
    /// The programme baseline it is managed against.
    pub baseline_ref: Option<Uuid>,
    /// The review date.
    pub review_at: Option<DateTime<Utc>>,
    /// The approved change request that authorises a baseline change, if one is being made.
    #[serde(default)]
    pub change_ref: Option<Uuid>,
}

/// `tranches.review_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheReviewListIn {
    /// The programme whose reviews are read.
    pub programme_id: Uuid,
}

/// A recorded tranche review as `tranches.review_list` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheReviewOut {
    /// The row id.
    pub id: String,
    /// The reviewed tranche.
    pub tranche_id: String,
    /// `continue | pause | stop | close`.
    pub decision: String,
    /// The evidence the decision was taken on.
    pub evidence: Value,
    /// The published review document, when one is linked.
    pub document_id: Option<String>,
    /// The acting user.
    pub reviewed_by: String,
    /// When the review was recorded.
    pub reviewed_at: DateTime<Utc>,
    /// The If-Match version.
    pub version: i64,
}

fn tranche_review_out(record: &TrancheReviewRecord) -> TrancheReviewOut {
    TrancheReviewOut {
        id: record.id.to_string(),
        tranche_id: record.tranche_id.to_string(),
        decision: record.decision.clone(),
        evidence: record.evidence.clone(),
        document_id: record.document_id.map(|id| id.to_string()),
        reviewed_by: record.reviewed_by.to_string(),
        reviewed_at: record.reviewed_at,
        version: record.version,
    }
}

/// `tranches.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheListIn {
    /// The programme whose tranches are read.
    pub programme_id: Uuid,
    /// Include retired tranches; false (the default) is the plan view.
    #[serde(default)]
    pub include_retired: bool,
}

/// A benefit profile as `benefits.*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitOut {
    /// The row id.
    pub id: String,
    /// The programme.
    pub programme_id: String,
    /// The project, if any.
    pub project_id: Option<String>,
    /// The benefit register row that indexes this profile, when linked.
    pub register_item_id: Option<String>,
    /// The reference.
    pub reference: String,
    /// The description.
    pub description: String,
    /// The category.
    pub category: String,
    /// The objectives.
    pub objectives: Value,
    /// The observable outcome.
    pub observable_outcome: String,
    /// The KPIs.
    pub kpis: Value,
    /// The measured baseline.
    pub baseline: Option<Value>,
    /// The target.
    pub target: Option<Value>,
    /// The measurement method.
    pub measurement_method: String,
    /// The financial value.
    pub financial_value: String,
    /// The cost.
    pub cost: Value,
    /// Required capabilities.
    pub capabilities: Value,
    /// Preconditions.
    pub preconditions: Value,
    /// Risks.
    pub risks: Value,
    /// The owning job.
    pub owner_job_id: Option<String>,
    /// The BCM job.
    pub benefit_owner_job_id: Option<String>,
    /// The operational area.
    pub operational_area: String,
    /// The status.
    pub status: String,
    /// Why the profile was retired; empty unless `status='retired'`.
    pub retired_reason: String,
    /// The approved change request that last advanced the measurement.
    pub change_ref: Option<String>,
    /// The If-Match version.
    pub version: i64,
}

fn benefit_out(record: &BenefitRecord) -> BenefitOut {
    BenefitOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        project_id: record.project_id.map(|id| id.to_string()),
        register_item_id: record.register_item_id.map(|id| id.to_string()),
        reference: record.reference.clone(),
        description: record.description.clone(),
        category: record.category.clone(),
        objectives: record.objectives.clone(),
        observable_outcome: record.observable_outcome.clone(),
        kpis: record.kpis.clone(),
        baseline: record.baseline.clone(),
        target: record.target.clone(),
        measurement_method: record.measurement_method.clone(),
        financial_value: record.financial_value.clone(),
        cost: record.cost.clone(),
        capabilities: record.capabilities.clone(),
        preconditions: record.preconditions.clone(),
        risks: record.risks.clone(),
        owner_job_id: record.owner_job_id.map(|id| id.to_string()),
        benefit_owner_job_id: record.benefit_owner_job_id.map(|id| id.to_string()),
        operational_area: record.operational_area.clone(),
        status: record.status.clone(),
        retired_reason: record.retired_reason.clone(),
        change_ref: record.change_ref.map(|id| id.to_string()),
        version: record.version,
    }
}

/// A benefit's accountable seat as `benefits.accountable_seat` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AccountableSeatOut {
    /// The resolved seat.
    pub position_id: String,
    /// The seat's holder.
    pub holder_user_id: String,
    /// The seat's scope kind.
    pub scope_kind: String,
    /// The scope row; absent for a tenant seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_id: Option<String>,
    /// The seat's title.
    pub title: String,
    /// `raci | chain`.
    pub via: String,
    /// The escalation depth (`chain` only): 0 is the governing subject's own seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<i32>,
}

/// `benefits.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitCreateIn {
    /// The programme.
    pub programme_id: Uuid,
    /// The project.
    pub project_id: Option<Uuid>,
    /// The register row that indexes the benefit.
    pub register_item_id: Option<Uuid>,
    /// The reference.
    pub reference: String,
    /// The description.
    pub description: Option<String>,
    /// The category.
    pub category: Option<String>,
    /// The objectives.
    pub objectives: Option<Value>,
    /// The observable outcome.
    pub observable_outcome: Option<String>,
    /// The KPIs.
    pub kpis: Option<Value>,
    /// The measured baseline.
    pub baseline: Option<Value>,
    /// The target.
    pub target: Option<Value>,
    /// The measurement method.
    pub measurement_method: Option<String>,
    /// The financial value.
    pub financial_value: Option<String>,
    /// The cost.
    pub cost: Option<Value>,
    /// Required capabilities.
    pub capabilities: Option<Value>,
    /// Preconditions.
    pub preconditions: Option<Value>,
    /// Risks.
    pub risks: Option<Value>,
    /// The owning job.
    pub owner_job_id: Option<Uuid>,
    /// The BCM job.
    pub benefit_owner_job_id: Option<Uuid>,
    /// The operational area.
    pub operational_area: Option<String>,
    /// The status.
    pub status: Option<String>,
}

/// `benefits.link`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitLinkIn {
    /// The programme.
    pub programme_id: Uuid,
    /// The benefit.
    pub benefit_id: Uuid,
    /// The output level: a `wbs_node` id of a project in the same programme.
    #[serde(default)]
    pub output_ref: String,
    /// The capability level.
    #[serde(default)]
    pub capability_ref: String,
    /// The operational outcome level.
    #[serde(default)]
    pub operational_outcome: String,
    /// The strategic objective level.
    #[serde(default)]
    pub strategic_objective: String,
    /// `benefit | disbenefit`.
    pub kind: Option<String>,
}

/// A benefits-map edge as `benefits.link` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitLinkOut {
    /// The row id.
    pub id: String,
    /// The programme.
    pub programme_id: String,
    /// The output.
    pub output_ref: String,
    /// The capability.
    pub capability_ref: String,
    /// The operational outcome.
    pub operational_outcome: String,
    /// The benefit.
    pub benefit_id: String,
    /// The strategic objective.
    pub strategic_objective: String,
    /// `benefit | disbenefit`.
    pub kind: String,
    /// The If-Match version.
    pub version: i64,
}

/// `benefits.dependency_add` — record that one benefit depends on another.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitDependencyIn {
    /// The programme both profiles belong to.
    pub programme_id: Uuid,
    /// The dependent benefit.
    pub benefit_id: Uuid,
    /// The benefit it depends on.
    pub depends_on_id: Uuid,
}

/// `benefits.dependency_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitDependencyListIn {
    /// The programme whose dependencies are read.
    pub programme_id: Uuid,
    /// Narrow to the edges either end of which is this profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub benefit_id: Option<Uuid>,
}

/// One benefit-on-benefit dependency edge.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitDependencyOut {
    /// The row id.
    pub id: String,
    /// The programme both profiles belong to.
    pub programme_id: String,
    /// The dependent benefit.
    pub benefit_id: String,
    /// The benefit it depends on.
    pub depends_on_id: String,
}

/// `benefits.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitListIn {
    /// The programme whose benefits are read.
    pub programme_id: Uuid,
    /// Include retired profiles; false (the default) is the benefits map.
    #[serde(default)]
    pub include_retired: bool,
}

/// `benefits.update`; `If-Match` is required.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitUpdateIn {
    /// The profile to edit.
    pub id: Uuid,
    /// The project.
    pub project_id: Option<Uuid>,
    /// The register row that indexes the benefit.
    pub register_item_id: Option<Uuid>,
    /// The reference.
    pub reference: Option<String>,
    /// The description.
    pub description: Option<String>,
    /// The category.
    pub category: Option<String>,
    /// The objectives.
    pub objectives: Option<Value>,
    /// The observable outcome.
    pub observable_outcome: Option<String>,
    /// The KPIs.
    pub kpis: Option<Value>,
    /// The measured baseline.
    pub baseline: Option<Value>,
    /// The target.
    pub target: Option<Value>,
    /// The measurement method.
    pub measurement_method: Option<String>,
    /// The financial value.
    pub financial_value: Option<String>,
    /// The cost.
    pub cost: Option<Value>,
    /// Required capabilities.
    pub capabilities: Option<Value>,
    /// Preconditions.
    pub preconditions: Option<Value>,
    /// Risks.
    pub risks: Option<Value>,
    /// The owning job.
    pub owner_job_id: Option<Uuid>,
    /// The BCM job.
    pub benefit_owner_job_id: Option<Uuid>,
    /// The operational area.
    pub operational_area: Option<String>,
    /// `draft | active | realized | disbenefit | closed`.
    pub status: Option<String>,
    /// The approved change request that authorises a measurement change.
    pub change_id: Option<Uuid>,
}

/// `benefits.link_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitLinkListIn {
    /// The programme whose edges are read.
    pub programme_id: Uuid,
}

/// `benefits.transition_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTransitionListIn {
    /// The programme whose realization records are read.
    pub programme_id: Uuid,
}

/// `benefits.transition_upsert`; `If-Match` is required when the record exists.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTransitionUpsertIn {
    /// The benefit.
    pub benefit_id: Uuid,
    /// When the baseline was measured.
    pub baseline_measured_at: Option<DateTime<Utc>>,
    /// The readiness assessment.
    pub readiness: Option<Value>,
    /// When the transition was enacted.
    pub enacted_at: Option<DateTime<Utc>>,
    /// When the post-transition measurement was taken.
    pub post_measured_at: Option<DateTime<Utc>>,
    /// When the legacy practice was retired.
    pub retired_at: Option<DateTime<Utc>>,
    /// The evidence.
    pub evidence: Option<Value>,
}

/// A realization record as `benefits.transition_*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitTransitionOut {
    /// The row id.
    pub id: String,
    /// The benefit.
    pub benefit_id: String,
    /// When the baseline was measured.
    pub baseline_measured_at: Option<DateTime<Utc>>,
    /// The readiness assessment.
    pub readiness: Value,
    /// When the transition was enacted.
    pub enacted_at: Option<DateTime<Utc>>,
    /// When the post-transition measurement was taken.
    pub post_measured_at: Option<DateTime<Utc>>,
    /// When the legacy practice was retired.
    pub retired_at: Option<DateTime<Utc>>,
    /// The evidence.
    pub evidence: Value,
    /// The If-Match version.
    pub version: i64,
}

/// `benefits.measure`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitMeasureIn {
    /// The benefit measured.
    pub benefit_id: Uuid,
    /// The tranche the reading is attributed to, if any.
    pub tranche_id: Option<Uuid>,
    /// `baseline | interim | post`.
    pub kind: String,
    /// The target this reading is compared with.
    pub target_value: Option<f64>,
    /// The value actually observed.
    pub actual_value: Option<f64>,
    /// The unit of the values.
    pub unit: Option<String>,
    /// How the reading was taken.
    pub method: Option<String>,
    /// When the reading was taken.
    pub measured_at: DateTime<Utc>,
    /// The evidence behind the reading.
    pub evidence: Option<Value>,
}

/// A benefit measurement as `benefits.measure` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitMeasurementOut {
    /// The row id.
    pub id: String,
    /// The benefit measured.
    pub benefit_id: String,
    /// The programme the benefit belongs to.
    pub programme_id: String,
    /// The tranche the reading is attributed to, if any.
    pub tranche_id: Option<String>,
    /// `baseline | interim | post`.
    pub kind: String,
    /// The target the reading is compared with.
    pub target_value: Option<f64>,
    /// The value actually observed.
    pub actual_value: Option<f64>,
    /// The unit of the values.
    pub unit: String,
    /// How the reading was taken.
    pub method: String,
    /// When the reading was taken.
    pub measured_at: DateTime<Utc>,
    /// The evidence behind the reading.
    pub evidence: Value,
}

/// `benefits.measurement_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("anyOf" = [
    {"required": ["benefit_id"]},
    {"required": ["programme_id"]}
]))]
pub struct BenefitMeasurementListIn {
    /// The benefit whose readings are read; a programme read may narrow to one benefit.
    pub benefit_id: Option<Uuid>,
    /// The programme whose readings are read.
    pub programme_id: Option<Uuid>,
}

fn benefit_measurement_out(
    record: &store::spine::BenefitMeasurementRecord,
) -> BenefitMeasurementOut {
    BenefitMeasurementOut {
        id: record.id.to_string(),
        benefit_id: record.benefit_id.to_string(),
        programme_id: record.programme_id.to_string(),
        tranche_id: record.tranche_id.map(|id| id.to_string()),
        kind: record.kind.clone(),
        target_value: record.target_value,
        actual_value: record.actual_value,
        unit: record.unit.clone(),
        method: record.method.clone(),
        measured_at: record.measured_at,
        evidence: record.evidence.clone(),
    }
}

fn benefit_link_out(record: &BenefitLinkRecord) -> BenefitLinkOut {
    BenefitLinkOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        output_ref: record.output_ref.clone(),
        capability_ref: record.capability_ref.clone(),
        operational_outcome: record.operational_outcome.clone(),
        benefit_id: record.benefit_id.to_string(),
        strategic_objective: record.strategic_objective.clone(),
        kind: record.kind.clone(),
        version: record.version,
    }
}

fn benefit_dependency_out(record: &store::spine::BenefitDependencyRecord) -> BenefitDependencyOut {
    BenefitDependencyOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        benefit_id: record.benefit_id.to_string(),
        depends_on_id: record.depends_on_id.to_string(),
    }
}

fn benefit_transition_out(record: &TransitionRecord) -> BenefitTransitionOut {
    BenefitTransitionOut {
        id: record.id.to_string(),
        benefit_id: record.benefit_id.to_string(),
        baseline_measured_at: record.baseline_measured_at,
        readiness: record.readiness.clone(),
        enacted_at: record.enacted_at,
        post_measured_at: record.post_measured_at,
        retired_at: record.retired_at,
        evidence: record.evidence.clone(),
        version: record.version,
    }
}

// ── WBS actions ─────────────────────────────────────────────────────────────────────────

/// Refuse a direct WBS mutation under an approved scope baseline unless the caller cites the
/// approved change request that names that baseline (v1-p5-4, T3's change guard).
///
/// `take_baseline_guarded` guards the baseline itself; without this guard a `wbs.*` call
/// would edit the scope a frozen, approved baseline records without the change control the
/// baseline exists to impose. A project with no approved scope baseline is untouched.
async fn wbs_change_guard(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    change_id: Option<Uuid>,
) -> Result<(), ActionError> {
    let Some(baseline) =
        store::spine::latest_approved_baseline_tx(&mut *tx, ctx.tenant, project_id, "scope")
            .await
            .map_err(|error| spine_error(error, ctx.action))?
    else {
        return Ok(());
    };
    let refusal = |detail: String| ActionError::new(409, "rebaseline_requires_change", detail);
    let Some(change_id) = change_id else {
        return Err(refusal(format!(
            "project {project_id} already holds an approved scope baseline ({}); a WBS mutation \
             needs the approved change request that cites it in `change_id`",
            baseline.id
        )));
    };
    let approved =
        store::spine::approved_change_for_baseline_tx(&mut *tx, ctx.tenant, change_id, baseline.id)
            .await
            .map_err(|error| store_error(error, ctx.action))?;
    if !approved {
        return Err(refusal(format!(
            "`change_id` {change_id} is not an approved change request whose `baseline_ref` is \
             the approved scope baseline {}",
            baseline.id
        )));
    }
    Ok(())
}

/// Refuse a work package whose card has already finished (SPEC_V2 §5.8, D69).
///
/// A card enters `done` only through its approved `card_done` gate and sits in `archive` only
/// once stamped. A work package made after the fact would put delivered work back into the plan
/// with its Definition of Done never judged, so the link is refused and the card must be moved
/// through the gate first. A card in `intake`, `active` or `waiting` is still live.
async fn ensure_card_linkable_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
) -> Result<(), ActionError> {
    let card = store::card::get_card_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such card"))?;
    let lane = store::list::get_list_tx(&mut *tx, ctx.tenant, card.list_id)
        .await
        .map_err(|error| crate::board::list_error(error, ctx.action))?
        .ok_or_else(ActionError::internal)?;
    if matches!(lane.kind, ListKind::Done | ListKind::Archive) {
        return Err(ActionError::new(
            422,
            "work_package_link_done",
            format!(
                "card {card_id} sits in a `{}` lane; a card in a done lane cannot become a work \
                 package after the fact; move it through the card_done gate",
                lane.kind
            ),
        ));
    }
    Ok(())
}

/// Create a WBS node.
#[crate::action(
    name = "wbs.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn wbs_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WbsCreateIn,
) -> Result<HandlerOutput<WbsOut>, ActionError> {
    let kind = input.kind.trim().to_owned();
    let Some(parsed_kind) = WbsKind::parse(&kind) else {
        return Err(invalid(
            "kind",
            "unknown_kind",
            "kind must be phase, deliverable, work_package or milestone",
        ));
    };
    // v1-p5-5 (SPEC_V2 §5.1): a work package's card is the path from the plan to the work, so the
    // node owes one; every other kind has no executor and stores none.
    let card_id = if parsed_kind == WbsKind::WorkPackage {
        let card_id = input
            .card_id
            .ok_or_else(|| spine_error(PlanStoreError::CardRequired, ctx.action))?;
        // D69: a card already in `done`/`archive` has finished; it cannot be re-labelled a
        // work package after the fact, which would skip the `card_done` gate.
        ensure_card_linkable_tx(&mut *tx, &ctx, card_id).await?;
        Some(card_id)
    } else {
        None
    };
    let title = input.title.trim().to_owned();
    if title.is_empty() {
        return Err(invalid("title", "required", "a title is required"));
    }
    let inputs = WsjfInputs {
        business_value: input.business_value.unwrap_or(0),
        time_criticality: input.time_criticality.unwrap_or(0),
        risk_reduction: input.risk_reduction.unwrap_or(0),
        job_size: input.job_size.unwrap_or(1),
    };
    wsjf(inputs).map_err(|error| spine_error(error.into(), ctx.action))?;
    wbs_change_guard(&mut *tx, &ctx, input.project_id, input.change_id).await?;
    let record = store::spine::insert_wbs_tx(
        &mut *tx,
        ctx.tenant,
        &NewWbsNode {
            project_id: input.project_id,
            parent_id: input.parent_id,
            position: input.position,
            kind,
            title,
            body: input.body.unwrap_or_default(),
            acceptance: input.acceptance.unwrap_or_else(|| serde_json::json!([])),
            card_id,
            inputs,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "wbs_node", record.id, "created").await?;
    Ok(HandlerOutput::created(wbs_out(&record)?).with_etag(etag_of(record.version)))
}

/// The typed evidence record `work_package_acceptance/v1` the `wbs.update` accepted transition
/// requires on a `work_package` node.
struct WorkPackageAcceptance {
    pr_number: i64,
    merge_sha: String,
    scenario_ids: Vec<String>,
}

/// A git merge/commit SHA as the acceptance record and the synced facts carry it.
fn is_merge_sha(raw: &str) -> bool {
    (7..=64).contains(&raw.len()) && raw.chars().all(|character| character.is_ascii_hexdigit())
}

/// Every `@verify=<id>` id named by a work-package PR body, in first-seen order.
fn verify_scenario_ids(body: &str) -> Vec<String> {
    const MARKER: &str = "@verify=";
    let mut ids: Vec<String> = Vec::new();
    let mut rest = body;
    while let Some(index) = rest.find(MARKER) {
        rest = &rest[index + MARKER.len()..];
        let id: String = rest
            .chars()
            .take_while(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | ':')
            })
            .collect();
        if !id.is_empty() && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// Parse and shape-check a `work_package_acceptance/v1` record against the node it accepts.
fn parse_work_package_acceptance(
    node_id: Uuid,
    evidence: Option<&Value>,
) -> Result<WorkPackageAcceptance, ActionError> {
    let refusal = |code: &str, detail: String| invalid("evidence", code, detail);
    let Some(Value::Object(record)) = evidence else {
        return Err(refusal(
            "work_package_acceptance_required",
            "accepting a work package requires a typed `work_package_acceptance/v1` evidence \
             record {work_package_id, status, evidence: {pr_number, merge_sha, scenarios}}"
                .to_owned(),
        ));
    };
    if let Some(schema) = record.get("schema") {
        let schema = schema.as_str().unwrap_or("");
        if schema != "work_package_acceptance/v1" {
            return Err(refusal(
                "work_package_acceptance_required",
                format!("the evidence schema is {schema:?}, not `work_package_acceptance/v1`"),
            ));
        }
    }
    if !record.contains_key("work_package_id")
        || !record.contains_key("status")
        || !record.contains_key("evidence")
    {
        return Err(refusal(
            "work_package_acceptance_required",
            "accepting a work package requires the typed `work_package_acceptance/v1` record \
             {work_package_id, status, evidence: {pr_number, merge_sha, scenarios}}"
                .to_owned(),
        ));
    }
    let named_id = record
        .get("work_package_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    if named_id != Some(node_id) {
        return Err(refusal(
            "acceptance_wrong_work_package",
            format!("the acceptance names work package {named_id:?}, not {node_id}"),
        ));
    }
    let status = record.get("status").and_then(Value::as_str).unwrap_or("");
    if !status.eq_ignore_ascii_case("accepted") {
        return Err(refusal(
            "acceptance_status_not_accepted",
            format!("the acceptance status is {status:?}, not accepted"),
        ));
    }
    let Some(Value::Object(inner)) = record.get("evidence") else {
        return Err(refusal(
            "acceptance_evidence_missing",
            "acceptance requires typed evidence {pr_number, merge_sha, scenarios}".to_owned(),
        ));
    };
    let pr_number = match inner.get("pr_number") {
        Some(Value::Number(number)) => number.as_i64(),
        Some(Value::String(text)) => text.trim().parse::<i64>().ok(),
        _ => None,
    }
    .filter(|number| *number > 0);
    let Some(pr_number) = pr_number else {
        return Err(refusal(
            "acceptance_pr_missing",
            "acceptance evidence names no merged work-package PR number".to_owned(),
        ));
    };
    let merge_sha = inner
        .get("merge_sha")
        .and_then(Value::as_str)
        .map(|sha| sha.trim().to_ascii_lowercase())
        .unwrap_or_default();
    if !is_merge_sha(&merge_sha) {
        return Err(refusal(
            "acceptance_merge_sha_missing",
            "acceptance evidence names no valid merge SHA".to_owned(),
        ));
    }
    let Some(Value::Object(scenarios_raw)) = inner.get("scenarios") else {
        return Err(refusal(
            "acceptance_scenarios_missing",
            "acceptance evidence carries no per-scenario receipts".to_owned(),
        ));
    };
    if scenarios_raw.is_empty() {
        return Err(refusal(
            "acceptance_scenarios_missing",
            "acceptance evidence carries no per-scenario receipts".to_owned(),
        ));
    }
    let mut scenario_ids: Vec<String> = Vec::with_capacity(scenarios_raw.len());
    for (verify_id, receipt) in scenarios_raw {
        let verify_id = verify_id.trim();
        if verify_id.is_empty() {
            return Err(refusal(
                "acceptance_scenarios_missing",
                "a scenario receipt has an empty @verify id".to_owned(),
            ));
        }
        let Value::Object(receipt) = receipt else {
            return Err(refusal(
                "scenario_receipt_missing",
                format!("the receipt for scenario `{verify_id}` is not an object"),
            ));
        };
        let result = receipt
            .get("result")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if !matches!(result.as_str(), "pass" | "passed" | "success" | "ok") {
            return Err(refusal(
                "scenario_receipt_failed",
                format!("the receipt for scenario `{verify_id}` records {result:?}, not pass"),
            ));
        }
        let sha = receipt
            .get("sha")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if sha != merge_sha {
            return Err(refusal(
                "scenario_receipt_sha_mismatch",
                format!(
                    "the receipt for scenario `{verify_id}` names sha {sha:?}, not {merge_sha}"
                ),
            ));
        }
        if !scenario_ids
            .iter()
            .any(|existing| existing.as_str() == verify_id)
        {
            scenario_ids.push(verify_id.to_owned());
        }
    }
    Ok(WorkPackageAcceptance {
        pr_number,
        merge_sha,
        scenario_ids,
    })
}

/// Verify the acceptance against the tenant's synced GitHub PR facts: a merged PR at the merge
/// SHA that names this work package by its full id, with a receipt for each scenario that counts,
/// and no open sibling PR still delivering the work package.
///
/// Answers which scenarios counted.
async fn check_work_package_acceptance_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    node_id: Uuid,
    card_id: Option<Uuid>,
    acceptance: &WorkPackageAcceptance,
) -> Result<ScenarioRule, ActionError> {
    let refusal = |code: &str, detail: String| invalid("evidence", code, detail);
    let facts = store::work_package_lineage::pull_request_facts_by_number_tx(
        &mut *tx,
        ctx.tenant,
        acceptance.pr_number,
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    if facts.is_empty() {
        return Err(refusal(
            "acceptance_pr_not_found",
            format!(
                "PR #{} is not among the tenant's synced GitHub pull requests",
                acceptance.pr_number
            ),
        ));
    }
    let id_text = node_id.to_string();
    let first8 = &id_text[..8];
    let last8 = &id_text[id_text.len() - 8..];
    // The branch carries only a short hint of the id (the last 8, or the older first 8), which
    // other work packages may share. It raises the question which work package the PR delivers;
    // it never answers it.
    let has_wp8 = |fact: &store::work_package_lineage::PullRequestFact| {
        let head = fact.head_ref.to_ascii_lowercase();
        head.contains(format!("-{first8}-").as_str())
            || head.contains(format!("-{last8}-").as_str())
    };
    let merged = facts.iter().find(|fact| {
        fact.merged
            && fact
                .merge_commit_sha
                .as_deref()
                .is_some_and(|sha| sha.eq_ignore_ascii_case(&acceptance.merge_sha))
    });
    let Some(fact) = merged else {
        if let Some(any_merged) = facts.iter().find(|fact| fact.merged) {
            let actual_merge = any_merged
                .merge_commit_sha
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase();
            if !actual_merge.is_empty() {
                return Err(refusal(
                    "acceptance_merge_sha_mismatch",
                    format!(
                        "acceptance names merge SHA {}, but PR #{} merged at {actual_merge}",
                        acceptance.merge_sha, acceptance.pr_number
                    ),
                ));
            }
        }
        return Err(refusal(
            "acceptance_pr_not_merged",
            format!(
                "PR #{} is not merged with a merge commit SHA",
                acceptance.pr_number
            ),
        ));
    };
    let body = read_work_packages(&fact.body);
    if !body.named.contains(&node_id) {
        if body.unclear.contains(&node_id)
            || (has_wp8(fact)
                && !store::work_package_lineage::any_work_package_tx(
                    &mut *tx,
                    ctx.tenant,
                    &body.named,
                )
                .await
                .map_err(|error| store_error(error, ctx.action))?)
        {
            return Err(refusal(
                "acceptance_pr_id_missing",
                format!(
                    "PR #{} does not name work package {node_id} clearly: only its branch fits, or \
                     the id stands beside other text. It counts alone in the `Work package` row \
                     directly under `## Programme`, or in a `## Work packages` section that holds \
                     nothing but tables",
                    acceptance.pr_number
                ),
            ));
        }
        return Err(refusal(
            "acceptance_pr_wrong_wp",
            format!(
                "PR #{} does not name work package {node_id} by its full id: it counts alone in the \
                 `Work package` row directly under `## Programme`, or in a `## Work packages` \
                 section that holds nothing but tables",
                acceptance.pr_number
            ),
        ));
    }
    let rule =
        check_acceptance_scenarios_tx(&mut *tx, ctx, node_id, card_id, acceptance, fact).await?;
    let open = store::work_package_lineage::open_pull_request_facts_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    for other in open {
        if other.number == acceptance.pr_number {
            continue;
        }
        let body = read_work_packages(&other.body);
        if body.named.contains(&node_id) {
            return Err(refusal(
                "acceptance_open_work_package_pr",
                format!(
                    "open PR #{} still delivers work package {node_id}; close or land it before \
                     acceptance",
                    other.number
                ),
            ));
        }
        if body.unclear.contains(&node_id)
            || (has_wp8(&other)
                && !store::work_package_lineage::any_work_package_tx(
                    &mut *tx,
                    ctx.tenant,
                    &body.named,
                )
                .await
                .map_err(|error| store_error(error, ctx.action))?)
        {
            return Err(refusal(
                "acceptance_open_pr_id_missing",
                format!(
                    "open PR #{} may deliver work package {node_id}: its body lists the id where \
                     it does not count, or only its branch fits and it names no work package by \
                     its full id",
                    other.number
                ),
            ));
        }
    }
    Ok(rule)
}

/// Which scenarios an acceptance needs a receipt for. It is stored with the acceptance, so a card
/// without scenarios does not go unnoticed.
#[derive(Clone, Copy, Debug)]
enum ScenarioRule {
    /// The card of the work package carries scenarios: exactly those.
    Card,
    /// It carries none: every scenario of the PR.
    PullRequest,
}

impl ScenarioRule {
    fn as_str(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::PullRequest => "pull_request",
        }
    }
}

/// Check the receipts against the scenarios that count for this work package.
async fn check_acceptance_scenarios_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    node_id: Uuid,
    card_id: Option<Uuid>,
    acceptance: &WorkPackageAcceptance,
    fact: &store::work_package_lineage::PullRequestFact,
) -> Result<ScenarioRule, ActionError> {
    let refusal = |code: &str, detail: String| invalid("evidence", code, detail);
    let carried = verify_scenario_ids(&fact.body);
    if carried.is_empty() {
        return Err(refusal(
            "acceptance_scenarios_absent",
            format!(
                "PR #{} carries no @verify scenarios to receipt",
                acceptance.pr_number
            ),
        ));
    }
    let own = card_scenario_ids_tx(&mut *tx, ctx, node_id, card_id).await?;
    let (rule, wanted) = if own.is_empty() {
        (ScenarioRule::PullRequest, &carried)
    } else {
        (ScenarioRule::Card, &own)
    };
    if let Some(verify_id) = wanted.iter().find(|id| !carried.contains(id)) {
        return Err(refusal(
            "acceptance_scenario_not_in_pr",
            format!(
                "PR #{} does not carry scenario `{verify_id}` of work package {node_id}",
                acceptance.pr_number
            ),
        ));
    }
    if let Some(verify_id) = wanted
        .iter()
        .find(|id| !acceptance.scenario_ids.contains(id))
    {
        return Err(refusal(
            "scenario_receipt_missing",
            format!("no acceptance receipt for scenario `{verify_id}`"),
        ));
    }
    if matches!(rule, ScenarioRule::Card)
        && let Some(verify_id) = acceptance.scenario_ids.iter().find(|id| !own.contains(id))
    {
        return Err(refusal(
            "acceptance_scenario_not_own",
            format!("scenario `{verify_id}` is not on the card of work package {node_id}"),
        ));
    }
    Ok(rule)
}

/// The `@verify` ids on the work package's card; empty when it carries no scenarios. A card whose
/// scenarios cannot be read is refused: it does not count as a card without them.
async fn card_scenario_ids_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    node_id: Uuid,
    card_id: Option<Uuid>,
) -> Result<Vec<String>, ActionError> {
    let Some(card_id) = card_id else {
        return Ok(Vec::new());
    };
    let spec = store::work_package_spec::get_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %card_id, "read the work package's scenarios");
            ActionError::internal()
        })?;
    let Some(spec) = spec.filter(|spec| !spec.feature.trim().is_empty()) else {
        return Ok(Vec::new());
    };
    let scenarios = parse_feature(&spec.feature).map_err(|error| {
        invalid(
            "evidence",
            "acceptance_card_unreadable",
            format!("the scenarios on the card of work package {node_id} cannot be read: {error}"),
        )
    })?;
    let mut ids: Vec<String> = Vec::with_capacity(scenarios.len());
    for scenario in scenarios {
        // The rows of a scenario outline share one id.
        if !ids.contains(&scenario.verify) {
            ids.push(scenario.verify);
        }
    }
    Ok(ids)
}

/// Edit a WBS node; `If-Match` is required.
#[crate::action(
    name = "wbs.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn wbs_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    mut input: WbsUpdateIn,
) -> Result<HandlerOutput<WbsOut>, ActionError> {
    let current = store::spine::get_wbs_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such WBS node"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    wbs_change_guard(&mut *tx, &ctx, current.project_id, input.change_id).await?;
    // The patch cannot make a node a work package (`kind` is not in it), but it can re-point a
    // work package's card; the replacement passes the same done-state guard as `wbs.create`.
    if let Some(card_id) = input.card_id
        && current.kind == WbsKind::WorkPackage.as_str()
        && Some(card_id) != current.card_id
    {
        ensure_card_linkable_tx(&mut *tx, &ctx, card_id).await?;
    }
    let inputs = match (
        input.business_value,
        input.time_criticality,
        input.risk_reduction,
        input.job_size,
    ) {
        (None, None, None, None) => None,
        (business_value, time_criticality, risk_reduction, job_size) => Some(WsjfInputs {
            business_value: business_value.ok_or_else(|| {
                invalid(
                    "business_value",
                    "required",
                    "all four WSJF inputs together",
                )
            })?,
            time_criticality: time_criticality.ok_or_else(|| {
                invalid(
                    "time_criticality",
                    "required",
                    "all four WSJF inputs together",
                )
            })?,
            risk_reduction: risk_reduction.ok_or_else(|| {
                invalid(
                    "risk_reduction",
                    "required",
                    "all four WSJF inputs together",
                )
            })?,
            job_size: job_size
                .ok_or_else(|| invalid("job_size", "required", "all four WSJF inputs together"))?,
        }),
    };
    if let Some(inputs) = inputs {
        wsjf(inputs).map_err(|error| spine_error(error.into(), ctx.action))?;
    }
    if let Some(status) = input.status.as_deref()
        && !matches!(status, "open" | "accepted" | "cancelled")
    {
        return Err(invalid(
            "status",
            "unknown_status",
            "status must be open, accepted or cancelled",
        ));
    }
    if input.status.as_deref() == Some("accepted") && current.kind == WbsKind::WorkPackage.as_str()
    {
        if current.status == "accepted" {
            return Err(ActionError::new(
                409,
                "work_package_already_accepted",
                format!(
                    "work package {} is already accepted; an accepted status may not be re-applied",
                    current.id
                ),
            ));
        }
        let acceptance = parse_work_package_acceptance(current.id, input.evidence.as_ref())?;
        // The card decides which scenarios count, so the accepting call cannot replace it.
        if let (Some(new), Some(held)) = (input.card_id, current.card_id)
            && new != held
        {
            return Err(invalid(
                "card_id",
                "acceptance_card_changed",
                "a work package is accepted on the card it has; change the card in another call",
            ));
        }
        let card_id = current.card_id.or(input.card_id);
        let rule =
            check_work_package_acceptance_tx(&mut *tx, &ctx, current.id, card_id, &acceptance)
                .await?;
        if let Some(Value::Object(record)) = input.evidence.as_mut() {
            record.insert("scenario_rule".to_owned(), rule.as_str().into());
        }
    } else if input.status.as_deref() == Some("accepted")
        && !input.evidence.as_ref().is_some_and(carries_evidence)
        && !carries_evidence(&current.evidence)
    {
        return Err(invalid(
            "evidence",
            "required",
            "an accepted deliverable must carry the evidence that met its acceptance",
        ));
    }
    let patch = WbsPatch {
        title: trimmed(input.title),
        body: input.body,
        status: input.status,
        acceptance: input.acceptance,
        evidence: input.evidence,
        card_id: input.card_id,
        inputs,
        position: input.position,
        parent_id: input.parent_id,
    };
    let record = store::spine::update_wbs_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &patch,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "wbs_node", record.id, "updated").await?;
    Ok(HandlerOutput::ok(wbs_out(&record)?).with_etag(etag_of(record.version)))
}

/// Backfill the missing work-package cards of one project, or of every project.
///
/// For each `work_package` WBS node with no `card_id` the action creates a card on the
/// project's first board's intake lane (title = the node title, `meta.wbs_node_id` = the node
/// id) and records `card_id` on the node, so a work package always names the card that
/// executes it (SPEC_V2 §5.1, v1-p5-5) and `projects.baseline`'s `card_id` prerequisite can be
/// met. It is idempotent: a node that already carries a card is skipped and a re-run creates
/// nothing. `dry_run` resolves the same board, lane and card type and writes nothing.
///
/// Each created card goes through `cards.create`, so the card type, lane, architecture trace
/// edge and card event are the same rules the single-card path enforces. Linking the node
/// runs the same re-baseline guard as `wbs.update`.
#[crate::action(
    name = "wbs.cards_backfill",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write", "cards:write"],
    idempotent = true,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn wbs_cards_backfill(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WbsCardsBackfillIn,
) -> Result<HandlerOutput<WbsCardsBackfillOut>, ActionError> {
    let action = "wbs.cards_backfill";
    let projects = backfill_projects(&mut *tx, ctx.tenant, &input).await?;
    let requested_card_type = input.card_type_code.as_deref();
    let mut out = WbsCardsBackfillOut {
        dry_run: input.dry_run,
        created: 0,
        skipped: 0,
        nodes: Vec::new(),
    };
    for project in &projects {
        let records = store::spine::list_wbs_tx(&mut *tx, ctx.tenant, project.id)
            .await
            .map_err(|error| spine_error(error, action))?;
        let work_packages: Vec<&WbsRecord> = records
            .iter()
            .filter(|node| node.kind == WbsKind::WorkPackage.as_str())
            .collect();
        if work_packages.is_empty() {
            continue;
        }
        let cardless = work_packages
            .iter()
            .filter(|node| node.card_id.is_none())
            .count();
        // Resolve the target (board, intake lane, card type, re-baseline guard) only when there
        // is a card-less work package to create a card for.
        let target = if cardless > 0 {
            Some(
                backfill_target(
                    &mut *tx,
                    &ctx,
                    project,
                    requested_card_type,
                    input.change_id,
                )
                .await?,
            )
        } else {
            None
        };
        for node in work_packages {
            if let Some(card_id) = node.card_id {
                out.skipped += 1;
                out.nodes.push(WbsCardsBackfillNodeOut {
                    node_id: node.id.to_string(),
                    title: node.title.clone(),
                    card_id: Some(card_id.to_string()),
                    status: "already_carded".to_owned(),
                });
                continue;
            }
            let Some((board_id, list_id, card_type_code)) = target.as_ref() else {
                return Err(ActionError::internal());
            };
            if input.dry_run {
                out.nodes.push(WbsCardsBackfillNodeOut {
                    node_id: node.id.to_string(),
                    title: node.title.clone(),
                    card_id: None,
                    status: "would_create".to_owned(),
                });
                continue;
            }
            let created = cards_create(
                &mut *tx,
                ctx.clone(),
                CardCreateIn {
                    board_id: *board_id,
                    list_id: *list_id,
                    name: node.title.clone(),
                    description: None,
                    card_type_code: card_type_code.clone(),
                    due_at: None,
                    start_at: None,
                    parent_card_id: None,
                    job_binding_id: None,
                    feature_id: None,
                    meta: Some(serde_json::json!({ "wbs_node_id": node.id.to_string() })),
                    trace_link: input.trace_link.clone(),
                    internal_coach_card: false,
                    internal_system_card: false,
                },
            )
            .await?
            .value;
            let card_id = Uuid::parse_str(&created.id).map_err(|error| {
                tracing::error!(%error, node = %node.id, "wbs.cards_backfill: the created card id is not a uuid");
                ActionError::internal()
            })?;
            let patch = WbsPatch {
                title: None,
                body: None,
                status: None,
                acceptance: None,
                evidence: None,
                card_id: Some(card_id),
                inputs: None,
                position: None,
                parent_id: None,
            };
            store::spine::update_wbs_tx(&mut *tx, ctx.tenant, node.id, node.version, &patch)
                .await
                .map_err(|error| spine_error(error, action))?;
            emit_spine_event(&mut *tx, &ctx, "wbs_node", node.id, "updated").await?;
            out.created += 1;
            out.nodes.push(WbsCardsBackfillNodeOut {
                node_id: node.id.to_string(),
                title: node.title.clone(),
                card_id: Some(card_id.to_string()),
                status: "created".to_owned(),
            });
        }
    }
    Ok(HandlerOutput::ok(out))
}

/// Resolve the projects the backfill covers: one by id, one by key, or every project in the
/// tenant when neither is given.
async fn backfill_projects(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    input: &WbsCardsBackfillIn,
) -> Result<Vec<conveyor_domain::Project>, ActionError> {
    let action = "wbs.cards_backfill";
    let key = input
        .project_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty());
    if let Some(id) = input.project_id {
        let project = store::project::get_project_tx(&mut *tx, tenant, id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such project"))?;
        if let Some(key) = key
            && project.key != key
        {
            return Err(invalid(
                "project_key",
                "invalid_value",
                "project_id and project_key name different projects",
            ));
        }
        return Ok(vec![project]);
    }
    if let Some(key) = key {
        let project = store::project::get_project_by_key_tx(&mut *tx, tenant, key)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such project"))?;
        return Ok(vec![project]);
    }
    let mut projects = Vec::new();
    let mut after: Option<(String, Uuid)> = None;
    loop {
        let page = store::project::list_projects_tx(
            &mut *tx,
            tenant,
            after.as_ref().map(|(key, id)| (key.as_str(), *id)),
            200,
        )
        .await
        .map_err(|error| store_error(error, action))?;
        let Some(last) = page.last().map(|project| (project.key.clone(), project.id)) else {
            break;
        };
        projects.extend(page);
        after = Some(last);
    }
    Ok(projects)
}

/// Resolve the board, intake lane and card type a project's work-package cards are created on,
/// and run the re-baseline guard before any node is linked.
async fn backfill_target(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project: &conveyor_domain::Project,
    requested_card_type: Option<&str>,
    change_id: Option<Uuid>,
) -> Result<(Uuid, Uuid, String), ActionError> {
    let action = "wbs.cards_backfill";
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let board = boards.into_iter().next().ok_or_else(|| {
        ActionError::new(
            409,
            "project_board_missing",
            format!(
                "project {} has no board to create a work-package card on",
                project.key
            ),
        )
    })?;
    let list_id = store::list::list_id_of_kind_tx(&mut *tx, ctx.tenant, board.id, ListKind::Intake)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "project_intake_lane_missing",
                format!(
                    "board {} of project {} has no intake lane to create a work-package card in",
                    board.id, project.key
                ),
            )
        })?;
    let card_type_code = backfill_card_type_code(&mut *tx, ctx.tenant, requested_card_type).await?;
    wbs_change_guard(&mut *tx, ctx, project.id, change_id).await?;
    Ok((board.id, list_id, card_type_code))
}

/// The card type the backfilled cards carry: the caller's code when named, else the first
/// common work-package card type the tenant carries.
async fn backfill_card_type_code(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    requested: Option<&str>,
) -> Result<String, ActionError> {
    let action = "wbs.cards_backfill";
    if let Some(raw) = requested {
        let code = raw.trim();
        if code.is_empty() {
            return Err(invalid("card_type_code", "required", "must not be blank"));
        }
        let present = store::board::get_card_type_by_code_tx(&mut *tx, tenant, code)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the requested card type");
                ActionError::internal()
            })?
            .is_some();
        if !present {
            return Err(invalid(
                "card_type_code",
                "invalid_value",
                format!("no card type with code {code:?} exists in this tenant"),
            ));
        }
        return Ok(code.to_owned());
    }
    for code in ["feature", "development_feature_new", "delivery"] {
        let present = store::board::get_card_type_by_code_tx(&mut *tx, tenant, code)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the default card type");
                ActionError::internal()
            })?
            .is_some();
        if present {
            return Ok(code.to_owned());
        }
    }
    Err(invalid(
        "card_type_code",
        "card_type_required",
        "the tenant carries none of feature, development_feature_new or delivery; name the card type in card_type_code",
    ))
}

/// Read one WBS node.
#[crate::action(
    name = "wbs.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn wbs_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<WbsOut>, ActionError> {
    let record = store::spine::get_wbs_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such WBS node"))?;
    Ok(HandlerOutput::ok(wbs_out(&record)?).with_etag(etag_of(record.version)))
}

/// List a project's WBS nodes.
#[crate::action(
    name = "wbs.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn wbs_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WbsListIn,
) -> Result<Page<WbsOut>, ActionError> {
    let records = store::spine::list_wbs_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    let items = records.iter().map(wbs_out).collect::<Result<Vec<_>, _>>()?;
    Ok(Page {
        items,
        next_cursor: None,
    })
}

/// Replace one WBS node's typed outgoing dependency edges; self, duplicate, unknown, unresolved
/// and cyclic edges are refused atomically.
#[crate::action(
    name = "wbs.dependencies_set",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn wbs_dependencies_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WbsDependenciesSetIn,
) -> Result<HandlerOutput<Vec<WbsDependencyOut>>, ActionError> {
    let current = store::spine::get_wbs_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such WBS node"))?;
    wbs_change_guard(&mut *tx, &ctx, current.project_id, input.change_id).await?;
    let mut edges: Vec<(Uuid, String)> = Vec::with_capacity(input.edges.len());
    for edge in &input.edges {
        let kind = edge.kind.as_deref().unwrap_or("needs").trim().to_owned();
        if !matches!(kind.as_str(), "blocks" | "needs" | "supersedes" | "informs") {
            return Err(invalid(
                "edges",
                "unknown_kind",
                "edge kind must be blocks, needs, supersedes or informs",
            ));
        }
        edges.push((edge.to, kind));
    }
    let records = store::work_package_lineage::set_wbs_dependencies_tx(
        &mut *tx, ctx.tenant, input.id, &edges,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "wbs_node", current.id, "dependencies_set").await?;
    Ok(HandlerOutput::ok(
        records.iter().map(wbs_dependency_out).collect(),
    ))
}

/// List the dependency edges touching one WBS node.
#[crate::action(
    name = "wbs.dependencies_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn wbs_dependencies_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<Page<WbsDependencyOut>, ActionError> {
    let records =
        store::work_package_lineage::list_wbs_dependencies_tx(&mut *tx, ctx.tenant, input.id)
            .await
            .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(wbs_dependency_out).collect(),
        next_cursor: None,
    })
}

/// `wbs.delete`'s approval target: what the gate authorises, computed from the input alone.
fn target_wbs_delete(input: &WbsDeleteIn) -> Result<String, String> {
    Ok(format!("wbs/{}", input.id))
}

/// Remove a WBS node; a node with children is refused.
#[crate::action(
    name = "wbs.delete",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_wbs_delete",
)]
async fn wbs_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WbsDeleteIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let current = store::spine::get_wbs_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such WBS node"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    wbs_change_guard(&mut *tx, &ctx, current.project_id, input.change_id).await?;
    store::spine::delete_wbs_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "wbs_node", input.id, "deleted").await?;
    Ok(HandlerOutput::no_content(()))
}

// ── baseline actions ────────────────────────────────────────────────────────────────────

/// Take a baseline.
#[crate::action(
    name = "baselines.take",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn baselines_take(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BaselineTakeIn,
) -> Result<HandlerOutput<BaselineOut>, ActionError> {
    let kind = input.kind.unwrap_or_else(|| "scope".to_owned());
    if !matches!(kind.as_str(), "scope" | "schedule" | "cost") {
        return Err(invalid(
            "kind",
            "unknown_kind",
            "kind must be scope, schedule or cost",
        ));
    }
    baseline_change_guard(&mut *tx, &ctx, input.project_id, &kind, input.change_id).await?;
    let record =
        take_baseline_linked(&mut *tx, &ctx, input.project_id, &kind, input.change_id).await?;
    emit_spine_event(&mut *tx, &ctx, "project_baseline", record.id, "created").await?;
    Ok(HandlerOutput::created(baseline_out(&record)).with_etag(etag_of(record.version)))
}

/// Refuse a new baseline of `kind` under T3's change guard: an approved baseline of the same
/// kind advances only through a change request whose `change` gate an approver has decided.
///
/// This is the guard half of a re-baseline, split out because a caller with its own writes
/// (`pm.plan`'s WBS rows) must run it BEFORE those writes: a refusal after the inserts would
/// leave a plan without a baseline. Take the baseline with [`take_baseline_linked`] in the
/// same transaction once the guard passes.
///
/// The approval is the second principal's decision, NEVER the row's self-declared `status`:
/// `registers.create`/`update` write any status, so a status read would let any
/// `portfolio:write` caller approve its own change and re-baseline (§8.4). The guard reads
/// [`store::spine::change_is_approved_tx`], the same approval the decide path writes.
pub(crate) async fn baseline_change_guard(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    kind: &str,
    change_id: Option<Uuid>,
) -> Result<(), ActionError> {
    let action = ctx.action;
    if let Some(previous) =
        store::spine::latest_approved_baseline_tx(tx, ctx.tenant, project_id, kind)
            .await
            .map_err(|error| spine_error(error, action))?
    {
        let Some(change_id) = change_id else {
            return Err(ActionError::new(
                409,
                "change_request_required",
                format!(
                    "project {project_id} already holds an approved {kind} baseline ({}); a new \
                     baseline needs an approved change request in `change_id`",
                    previous.id
                ),
            ));
        };
        let change = store::spine::get_register_tx(tx, ctx.tenant, change_id)
            .await
            .map_err(|error| spine_error(error, action))?
            .ok_or_else(|| invalid("change_id", "not_found", "no such change request"))?;
        let approved =
            store::spine::change_is_approved_tx(tx, ctx.tenant, change_id, Some(project_id))
                .await
                .map_err(|error| store_error(error, action))?;
        if change.kind != "change" || !approved || change.baseline_ref != Some(previous.id) {
            return Err(ActionError::new(
                409,
                "change_request_invalid",
                format!(
                    "change {change_id} must be a change whose `change` gate is approved and \
                     whose baseline_ref is the approved baseline {}",
                    previous.id
                ),
            ));
        }
    } else if change_id.is_some() {
        return Err(invalid(
            "change_id",
            "not_applicable",
            "there is no approved baseline of this kind to change",
        ));
    }
    Ok(())
}

/// Take a baseline and, when the caller cites one, link the change request to the new row
/// (`change_id` on the baseline, `meta.baseline_id` on the change). The take half of a
/// re-baseline; [`baseline_change_guard`] must have passed in the same transaction.
pub(crate) async fn take_baseline_linked(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    kind: &str,
    change_id: Option<Uuid>,
) -> Result<store::spine::BaselineRecord, ActionError> {
    let action = ctx.action;
    let record =
        store::spine::take_baseline_tx(tx, ctx.tenant, project_id, kind, ctx.actor_id, change_id)
            .await
            .map_err(|error| spine_error(error, action))?;
    if let Some(change_id) = change_id {
        store::spine::link_change_to_baseline_tx(tx, ctx.tenant, change_id, record.id)
            .await
            .map_err(|error| spine_error(error, action))?;
    }
    Ok(record)
}

/// Read one baseline.
#[crate::action(
    name = "baselines.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn baselines_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<BaselineOut>, ActionError> {
    let record = store::spine::get_baseline_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such baseline"))?;
    Ok(HandlerOutput::ok(baseline_out(&record)).with_etag(etag_of(record.version)))
}

/// List a project's baselines.
#[crate::action(
    name = "baselines.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn baselines_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BaselineListIn,
) -> Result<Page<BaselineOut>, ActionError> {
    let records = store::spine::list_baselines_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(baseline_out).collect(),
        next_cursor: None,
    })
}

// ── register actions ────────────────────────────────────────────────────────────────────

/// A register row belongs to exactly one parent: a project or a programme (0070's CHECK).
fn register_scope(project_id: Option<Uuid>, programme_id: Option<Uuid>) -> Result<(), ActionError> {
    match (project_id, programme_id) {
        (Some(_), Some(_)) => Err(invalid(
            "programme_id",
            "register_scope_invalid",
            "a register row belongs to a project or a programme, never both",
        )),
        (None, None) => Err(invalid(
            "project_id",
            "register_scope_required",
            "a register row needs a project_id or a programme_id",
        )),
        _ => Ok(()),
    }
}

/// §5.5's declared link document: `{cards[], requirements[], decisions[]}`. The actions are the
/// client boundary, so a bare array (the pre-0098 default) or any other JSON is a 422 on
/// `links`; the column's CHECK is the second door for a raw writer.
fn validate_links(links: &Value) -> Result<(), ActionError> {
    let declared = links.as_object().is_some_and(|map| {
        map.len() == 3
            && ["cards", "requirements", "decisions"]
                .iter()
                .all(|key| map.get(*key).is_some_and(Value::is_array))
    });
    if declared {
        return Ok(());
    }
    Err(invalid(
        "links",
        "links_invalid",
        "links must be an object with `cards`, `requirements` and `decisions` arrays",
    ))
}

/// §8.4's risk register rule: a risk is probability, impact, owner, review date and at least
/// one link. A row missing one is a note, not a managed risk. The owner is a job when the
/// work runs as one; in a record whose projects are not queue jobs it is a named role in
/// `meta.owner` (owner's 2026-11-25 decision: backfill and keep the rule, never a bare risk).
fn risk_missing(
    probability: Option<&str>,
    impact: Option<i32>,
    owner_job_id: Option<Uuid>,
    owner_role: Option<&str>,
    review_at: Option<NaiveDate>,
    links: &Value,
) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if probability.is_none_or(|value| value.trim().is_empty()) {
        missing.push("probability");
    }
    if impact.is_none() {
        missing.push("impact");
    }
    if owner_job_id.is_none() && owner_role.is_none_or(|value| value.trim().is_empty()) {
        missing.push("owner_job_id or meta.owner");
    }
    if review_at.is_none() {
        missing.push("review_at");
    }
    let linked = match links {
        Value::Object(map) => ["cards", "requirements", "decisions"].iter().any(|key| {
            map.get(*key)
                .and_then(Value::as_array)
                .is_some_and(|items| !items.is_empty())
        }),
        _ => false,
    };
    if !linked {
        missing.push("links");
    }
    missing
}

/// The issue register's only open state. `accepted` is a closure record (a retrospective
/// exception), not work; `closed`/`cancelled` are terminal. The check and the action must agree
/// on this set.
const OPEN_ISSUE_STATE: &str = "open";

/// The issue register's closed status vocabulary (#1157). `project_register_item.status` is
/// free text (0044 carries no CHECK), so a typo (`Open`) or an invented `in_progress` would
/// bypass the open-issue rule on both paths: the action accepts only these four, and the checker
/// reports any other value.
const ISSUE_STATES: [&str; 4] = ["open", "accepted", "cancelled", "closed"];

/// The issue rule (#1157): an open issue is an owned, dated record — the same shape a risk has,
/// without the probability/impact/link requirements. The owner is a job when the work runs as
/// one; otherwise it is a named role in `meta.owner` (the owner's 2026-11-25 decision the risk
/// rule records). A terminal row is exempt, so closing is always possible.
fn issue_missing(
    owner_job_id: Option<Uuid>,
    owner_role: Option<&str>,
    review_at: Option<NaiveDate>,
) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if owner_job_id.is_none() && owner_role.is_none_or(|value| value.trim().is_empty()) {
        missing.push("owner_job_id or meta.owner");
    }
    if review_at.is_none() {
        missing.push("review_at");
    }
    missing
}

/// The 14 guide fields a register write may carry (0135, #1590).
///
/// Borrowed so create and update share one validator without cloning every string twice.
struct RegisterMspInput<'a> {
    probability_after: Option<&'a str>,
    impact_after: Option<i32>,
    proximity_on: Option<NaiveDate>,
    expected_value: Option<f64>,
    response_category: Option<&'a str>,
    residual_note: Option<&'a str>,
    action_owner_job_id: Option<Uuid>,
    raised_on: Option<NaiveDate>,
    resolved_on: Option<NaiveDate>,
    raised_by_job_id: Option<Uuid>,
    category: Option<&'a str>,
    change_item_id: Option<Uuid>,
    resolution: Option<&'a str>,
    lessons: Option<&'a str>,
}

/// Trim a supplied string, treating blank as absent.
fn trimmed_owned(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Validate the guide's risk/issue fields and build the store payload (0135, #1590).
///
/// The pairings are checked against the row the write will LEAVE: on an update the stored value
/// fills a field the input omits, so a title-only edit cannot leave `resolved_on < raised_on` or
/// a resolved issue with no resolution. The vocabularies are checked here first; the migration's
/// CHECKs are the second lock. `current` is `None` on create. The returned struct carries only
/// the input's values: `None` means "leave the stored value" for the store's COALESCE.
#[allow(clippy::too_many_arguments)]
async fn register_msp_fields(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    action: &str,
    kind: &str,
    severity: Option<&str>,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
    input: RegisterMspInput<'_>,
    current: Option<&RegisterRecord>,
) -> Result<RegisterMspFields, ActionError> {
    let response_category = trimmed_owned(input.response_category);
    if let Some(value) = response_category.as_deref()
        && !RESPONSE_CATEGORIES.contains(&value)
    {
        return Err(invalid(
            "response_category",
            "unknown_response_category",
            format!("response_category must be one of {RESPONSE_CATEGORIES:?}"),
        ));
    }
    let category = trimmed_owned(input.category);
    if let Some(value) = category.as_deref()
        && !ISSUE_CATEGORIES.contains(&value)
    {
        return Err(invalid(
            "category",
            "unknown_issue_category",
            format!("category must be one of {ISSUE_CATEGORIES:?}"),
        ));
    }
    // The guide's four issue levels are checked when a value is supplied; legacy rows keep their
    // free text (the column has no CHECK) and a write that omits severity never trips this.
    if kind == "issue"
        && let Some(value) = severity.map(str::trim).filter(|value| !value.is_empty())
        && !ISSUE_SEVERITIES.contains(&value)
    {
        return Err(invalid(
            "severity",
            "unknown_issue_severity",
            format!("an issue severity must be one of {ISSUE_SEVERITIES:?}"),
        ));
    }
    if let Some(value) = input.impact_after
        && value < 0
    {
        return Err(invalid(
            "impact_after",
            "impact_after_invalid",
            "impact_after must not be negative",
        ));
    }
    let expected_value = match input.expected_value {
        None => None,
        Some(raw) if !raw.is_finite() || raw < 0.0 => {
            return Err(invalid(
                "expected_value",
                "expected_value_invalid",
                "expected_value must be a finite, non-negative number",
            ));
        }
        Some(raw) => Some(
            Decimal::try_from(raw)
                .map_err(|_| {
                    invalid(
                        "expected_value",
                        "expected_value_invalid",
                        "expected_value is not a valid decimal",
                    )
                })?
                .round_dp(2),
        ),
    };
    let raised_on = input
        .raised_on
        .or_else(|| current.and_then(|row| row.raised_on));
    let resolved_on = input
        .resolved_on
        .or_else(|| current.and_then(|row| row.resolved_on));
    if let (Some(raised), Some(resolved)) = (raised_on, resolved_on)
        && resolved < raised
    {
        return Err(invalid(
            "resolved_on",
            "issue_date_order_invalid",
            "resolved_on must not precede raised_on",
        ));
    }
    let resolution = trimmed_owned(input.resolution);
    if kind == "issue" && resolved_on.is_some() {
        let merged = resolution.as_deref().or_else(|| {
            current
                .and_then(|row| row.resolution.as_deref())
                .map(str::trim)
                .filter(|value| !value.is_empty())
        });
        if merged.is_none() {
            return Err(invalid(
                "resolution",
                "resolution_required",
                "resolving an issue records its resolution",
            ));
        }
    }
    if let Some(change_id) = input.change_item_id {
        let change = store::spine::get_register_tx(&mut *conn, tenant, change_id)
            .await
            .map_err(|error| spine_error(error, action))?
            .ok_or_else(|| {
                invalid(
                    "change_item_id",
                    "change_reference_invalid",
                    "change_item_id names no register row of this tenant",
                )
            })?;
        if change.kind != "change"
            || change.project_id != project_id
            || change.programme_id != programme_id
        {
            return Err(invalid(
                "change_item_id",
                "change_reference_invalid",
                "change_item_id must name a change row in the same project or programme",
            ));
        }
    }
    Ok(RegisterMspFields {
        probability_after: trimmed_owned(input.probability_after),
        impact_after: input.impact_after,
        proximity_on: input.proximity_on,
        expected_value,
        response_category,
        residual_note: trimmed_owned(input.residual_note),
        action_owner_job_id: input.action_owner_job_id,
        raised_on: input.raised_on,
        resolved_on: input.resolved_on,
        raised_by_job_id: input.raised_by_job_id,
        category,
        change_item_id: input.change_item_id,
        resolution,
        lessons: trimmed_owned(input.lessons),
    })
}

/// Refuse a change's `meta.covers_node_ids` unless it is a list of node ids: the change's gate
/// shows them to its approver (anchor #4725). A value the row already holds is left alone, so a
/// row written before this check can still be edited; its gate reads only the ids in it.
fn validate_change_coverage(
    meta: Option<&Value>,
    stored: Option<&Value>,
) -> Result<(), ActionError> {
    let Some(covers) = meta.and_then(|meta| meta.get("covers_node_ids")) else {
        return Ok(());
    };
    if covers.is_null() || stored.and_then(|meta| meta.get("covers_node_ids")) == Some(covers) {
        return Ok(());
    }
    let only_ids = covers.as_array().is_some_and(|ids| {
        ids.iter()
            .all(|id| id.as_str().is_some_and(|raw| raw.parse::<Uuid>().is_ok()))
    });
    if only_ids {
        return Ok(());
    }
    Err(invalid(
        "meta.covers_node_ids",
        "node_id_invalid",
        "covers_node_ids must be a list of work package and deliverable ids, each a UUID",
    ))
}

/// Create a register row.
#[crate::action(
    name = "registers.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn registers_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RegisterCreateIn,
) -> Result<HandlerOutput<RegisterOut>, ActionError> {
    let kind = input.kind.trim().to_owned();
    if !matches!(
        kind.as_str(),
        "risk" | "issue" | "assumption" | "dependency" | "benefit" | "change"
    ) {
        return Err(invalid(
            "kind",
            "unknown_kind",
            "kind must be risk, issue, assumption, dependency, benefit or change",
        ));
    }
    register_scope(input.project_id, input.programme_id)?;
    let links = input
        .links
        .unwrap_or_else(store::spine::empty_register_links);
    validate_links(&links)?;
    if kind == "risk" {
        let owner_role = input
            .meta
            .as_ref()
            .and_then(|meta| meta.get("owner"))
            .and_then(Value::as_str);
        let missing = risk_missing(
            input.probability.as_deref(),
            input.impact,
            input.owner_job_id,
            owner_role,
            input.review_at,
            &links,
        );
        if !missing.is_empty() {
            return Err(invalid(
                "review_at",
                "risk_incomplete",
                format!("a risk is missing: {missing:?}"),
            ));
        }
    }
    // The same shape for an open issue, judged against the status the insert will store (an
    // omitted status is `open`). A terminal row — closed, cancelled, accepted — is exempt. An
    // unknown status is refused first: the column is free text, so `Open` or `in_progress`
    // would otherwise store an unowned, undated issue outside both this rule and the checker.
    if kind == "issue" {
        let status = input.status.as_deref().unwrap_or(OPEN_ISSUE_STATE);
        if !ISSUE_STATES.contains(&status) {
            return Err(invalid(
                "status",
                "issue_status_invalid",
                "an issue status must be open, accepted, cancelled or closed",
            ));
        }
        if status == OPEN_ISSUE_STATE {
            let owner_role = input
                .meta
                .as_ref()
                .and_then(|meta| meta.get("owner"))
                .and_then(Value::as_str);
            let missing = issue_missing(input.owner_job_id, owner_role, input.review_at);
            if !missing.is_empty() {
                return Err(invalid(
                    "review_at",
                    "issue_incomplete",
                    format!("an open issue is missing: {missing:?}"),
                ));
            }
        }
    }
    // §8.4: approval is a gate effect, never a row write. A change is approved by its `change`
    // gate's decision (the read `baselines.take` uses); a create that self-declares `approved`
    // would be the bypass that guard exists to close.
    if kind == "change" && input.status.as_deref() == Some("approved") {
        return Err(invalid(
            "status",
            "approval_gate_only",
            "a change is approved by its `change` gate decision, not by a status write",
        ));
    }
    if kind == "change" {
        validate_change_coverage(input.meta.as_ref(), None)?;
    }
    let msp = register_msp_fields(
        &mut *tx,
        ctx.tenant,
        ctx.action,
        &kind,
        input.severity.as_deref(),
        input.project_id,
        input.programme_id,
        RegisterMspInput {
            probability_after: input.probability_after.as_deref(),
            impact_after: input.impact_after,
            proximity_on: input.proximity_on,
            expected_value: input.expected_value,
            response_category: input.response_category.as_deref(),
            residual_note: input.residual_note.as_deref(),
            action_owner_job_id: input.action_owner_job_id,
            raised_on: input.raised_on,
            resolved_on: input.resolved_on,
            raised_by_job_id: input.raised_by_job_id,
            category: input.category.as_deref(),
            change_item_id: input.change_item_id,
            resolution: input.resolution.as_deref(),
            lessons: input.lessons.as_deref(),
        },
        None,
    )
    .await?;
    let record = store::spine::insert_register_tx(
        &mut *tx,
        ctx.tenant,
        &NewRegisterItem {
            project_id: input.project_id,
            programme_id: input.programme_id,
            kind,
            code: input.code.unwrap_or_default(),
            title: input.title,
            body: input.body.unwrap_or_default(),
            owner_job_id: input.owner_job_id,
            status: input.status.unwrap_or_else(|| "open".to_owned()),
            severity: input.severity,
            probability: input.probability,
            impact: input.impact,
            links,
            baseline_ref: input.baseline_ref,
            review_at: input.review_at,
            response: input.response,
            msp,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(
        &mut *tx,
        &ctx,
        "project_register_item",
        record.id,
        "created",
    )
    .await?;
    bump_record(&mut *tx, &ctx).await?;
    Ok(HandlerOutput::created(register_out(&record)).with_etag(etag_of(record.version)))
}

/// Edit a register row; `If-Match` is required.
#[crate::action(
    name = "registers.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn registers_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RegisterUpdateIn,
) -> Result<HandlerOutput<RegisterOut>, ActionError> {
    let current = store::spine::get_register_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such register item"))?;
    if let Some(links) = input.links.as_ref() {
        validate_links(links)?;
    }
    // The same rule as `registers.create`: a change's approval is the `change` gate's decision,
    // so a status edit cannot manufacture one.
    if current.kind == "change" && input.status.as_deref() == Some("approved") {
        return Err(invalid(
            "status",
            "approval_gate_only",
            "a change is approved by its `change` gate decision, not by a status write",
        ));
    }
    if current.kind == "change" {
        validate_change_coverage(input.meta.as_ref(), Some(&current.meta))?;
    }
    // Scope is not an editable field that can make a row parentless or doubly-parented: a row
    // already owned by a project cannot gain a programme (0070's CHECK would refuse it, and the
    // refusal is a 422 here rather than a database error).
    if input.programme_id.is_some() && current.project_id.is_some() {
        return Err(invalid(
            "programme_id",
            "register_scope_invalid",
            "a project-scoped register row cannot also name a programme",
        ));
    }
    // The create rule is not a one-time admission: an update must leave a risk complete, and
    // the check runs against the merged row (the fields the update leaves alone keep their
    // stored values).
    if current.kind == "risk" {
        let owner_role = input
            .meta
            .as_ref()
            .unwrap_or(&current.meta)
            .get("owner")
            .and_then(Value::as_str);
        let missing = risk_missing(
            input
                .probability
                .as_deref()
                .or(current.probability.as_deref()),
            input.impact.or(current.impact),
            input.owner_job_id.or(current.owner_job_id),
            owner_role,
            input.review_at.or(current.review_at),
            input.links.as_ref().unwrap_or(&current.links),
        );
        if !missing.is_empty() {
            return Err(invalid(
                "review_at",
                "risk_incomplete",
                format!("a risk is missing: {missing:?}"),
            ));
        }
    }
    // The create rule on the edit path, against the merged row: an issue left open must still
    // carry an owner and a review date (the fields the update leaves alone keep their stored
    // values). Closing is always allowed, so a stale row can be resolved without inventing an
    // owner for it.
    if current.kind == "issue" {
        let status = input.status.as_deref().unwrap_or(&current.status);
        if !ISSUE_STATES.contains(&status) {
            return Err(invalid(
                "status",
                "issue_status_invalid",
                "an issue status must be open, accepted, cancelled or closed",
            ));
        }
        if status == OPEN_ISSUE_STATE {
            let owner_role = input
                .meta
                .as_ref()
                .unwrap_or(&current.meta)
                .get("owner")
                .and_then(Value::as_str);
            let missing = issue_missing(
                input.owner_job_id.or(current.owner_job_id),
                owner_role,
                input.review_at.or(current.review_at),
            );
            if !missing.is_empty() {
                return Err(invalid(
                    "review_at",
                    "issue_incomplete",
                    format!("an open issue is missing: {missing:?}"),
                ));
            }
        }
    }
    let msp = register_msp_fields(
        &mut *tx,
        ctx.tenant,
        ctx.action,
        &current.kind,
        input.severity.as_deref(),
        current.project_id,
        input.programme_id.or(current.programme_id),
        RegisterMspInput {
            probability_after: input.probability_after.as_deref(),
            impact_after: input.impact_after,
            proximity_on: input.proximity_on,
            expected_value: input.expected_value,
            response_category: input.response_category.as_deref(),
            residual_note: input.residual_note.as_deref(),
            action_owner_job_id: input.action_owner_job_id,
            raised_on: input.raised_on,
            resolved_on: input.resolved_on,
            raised_by_job_id: input.raised_by_job_id,
            category: input.category.as_deref(),
            change_item_id: input.change_item_id,
            resolution: input.resolution.as_deref(),
            lessons: input.lessons.as_deref(),
        },
        Some(&current),
    )
    .await?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    // The same rule on the edit path: an open change row cannot be patched to `approved`.
    // Its gate decides that, and the gate's effect writes the status.
    if current.kind == "change" && input.status.as_deref() == Some("approved") {
        return Err(invalid(
            "status",
            "approval_is_a_gate_effect",
            "a change row is approved by its change gate, never by update",
        ));
    }
    let record = store::spine::update_register_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        input.programme_id,
        input.status.as_deref(),
        trimmed(input.title).as_deref(),
        input.body.as_deref(),
        input.severity.as_deref(),
        trimmed(input.probability).as_deref(),
        input.owner_job_id,
        input.impact,
        input.links.as_ref(),
        input.review_at,
        trimmed(input.response).as_deref(),
        input.meta.as_ref(),
        trimmed(input.code).as_deref(),
        &msp,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(
        &mut *tx,
        &ctx,
        "project_register_item",
        record.id,
        "updated",
    )
    .await?;
    bump_record(&mut *tx, &ctx).await?;
    Ok(HandlerOutput::ok(register_out(&record)).with_etag(etag_of(record.version)))
}

/// Read one register row.
#[crate::action(
    name = "registers.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn registers_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<RegisterOut>, ActionError> {
    let record = store::spine::get_register_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such register item"))?;
    Ok(HandlerOutput::ok(register_out(&record)).with_etag(etag_of(record.version)))
}

/// List a project's register.
#[crate::action(
    name = "registers.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn registers_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RegisterListIn,
) -> Result<Page<RegisterOut>, ActionError> {
    let kind = input
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|kind| !kind.is_empty());
    let records = match (input.project_id, input.programme_id) {
        (Some(_), Some(_)) => {
            return Err(invalid(
                "programme_id",
                "register_scope_invalid",
                "read a project's register or a programme's register, not both",
            ));
        }
        (Some(project_id), None) => {
            store::spine::list_register_tx(&mut *tx, ctx.tenant, project_id, kind)
                .await
                .map_err(|error| spine_error(error, ctx.action))?
        }
        (None, Some(programme_id)) => {
            store::spine::list_programme_register_tx(&mut *tx, ctx.tenant, programme_id, kind)
                .await
                .map_err(|error| spine_error(error, ctx.action))?
        }
        (None, None) => {
            return Err(invalid(
                "project_id",
                "register_scope_required",
                "name a project_id or a programme_id",
            ));
        }
    };
    Ok(Page {
        items: records.iter().map(register_out).collect(),
        next_cursor: None,
    })
}

// ── risk dashboard (#2965) ───────────────────────────────────────────────────────────────

/// `risks.dashboard`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("oneOf" = [
    {
        "required": ["project_id"],
        "properties": {"programme_id": {"type": "null"}}
    },
    {
        "required": ["programme_id"],
        "properties": {"project_id": {"type": "null"}}
    }
]))]
pub struct RiskDashboardIn {
    /// The project whose risks are read; exactly one of this and `programme_id` is set.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The programme whose risks (and its projects' risks) are read.
    #[serde(default)]
    pub programme_id: Option<Uuid>,
}

/// Dashboard totals across the risks in scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
pub struct RiskTotalsOut {
    /// Every risk row in scope.
    pub total: i64,
    /// Risks in the `open` status.
    pub open: i64,
    /// Risks with a live status whose review date has passed.
    pub overdue_reviews: i64,
    /// Risks in the `accepted` status.
    pub accepted: i64,
    /// Risks in the `mitigated` status.
    pub mitigated: i64,
}

/// The count of risks per exposure band.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
pub struct RiskBandCountsOut {
    pub low: i64,
    pub medium: i64,
    pub high: i64,
    pub critical: i64,
    pub unscored: i64,
}

/// One cell of the 5×5 probability × impact heatmap.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
pub struct RiskHeatmapCellOut {
    /// 1..5.
    pub probability: i32,
    /// 1..5.
    pub impact: i32,
    /// Risks in this cell.
    pub count: i64,
}

/// The rollup of the mitigation work packages linked to a risk.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
pub struct MitigationWorkPackagesOut {
    pub total: i64,
    pub done: i64,
    pub active: i64,
    pub card_ids: Vec<String>,
}

/// One risk row with its inherent/residual exposure and mitigation rollup.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
pub struct RiskDashboardRiskOut {
    pub id: String,
    pub code: String,
    pub title: String,
    pub status: String,
    /// The stored probability mapped onto 1..5; null when unscored.
    pub probability: Option<i32>,
    /// The stored impact when it is on the 1..5 scale; null otherwise.
    pub impact: Option<i32>,
    pub score: Option<i32>,
    /// `low | medium | high | critical | unscored`.
    pub band: String,
    /// The residual probability mapped onto 1..5; null when unscored.
    pub residual_probability: Option<i32>,
    /// The residual impact when it is on the 1..5 scale; null otherwise.
    pub residual_impact: Option<i32>,
    pub residual_score: Option<i32>,
    /// `low | medium | high | critical | unscored`.
    pub residual_band: String,
    pub owner_job_id: Option<String>,
    /// The owning job id, falling back to `meta.owner`.
    pub owner: Option<String>,
    pub review_at: Option<NaiveDate>,
    pub overdue: bool,
    pub response: Option<String>,
    pub response_category: Option<String>,
    pub action_owner_job_id: Option<String>,
    pub residual_note: Option<String>,
    pub links: Value,
    pub mitigation_work_packages: MitigationWorkPackagesOut,
    pub version: i64,
}

/// Risk count per owner.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
pub struct OwnerLoadOut {
    pub owner: String,
    pub count: i64,
    pub high_critical: i64,
}

/// `risks.dashboard`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
pub struct RiskDashboardOut {
    /// `project | programme`.
    pub scope_kind: String,
    /// The project or programme id.
    pub scope_id: String,
    /// The UTC date the dashboard was generated.
    pub generated_on: NaiveDate,
    pub totals: RiskTotalsOut,
    pub by_band: RiskBandCountsOut,
    /// 25 cells: probability 1..5 by impact 1..5.
    pub inherent_heatmap: Vec<RiskHeatmapCellOut>,
    /// 25 cells: residual probability 1..5 by residual impact 1..5.
    pub residual_heatmap: Vec<RiskHeatmapCellOut>,
    /// The top 10 risks by score desc, then review date ascending.
    pub top_risks: Vec<RiskDashboardRiskOut>,
    /// Every risk row in scope.
    pub risks: Vec<RiskDashboardRiskOut>,
    pub owner_load: Vec<OwnerLoadOut>,
}

/// Map a stored probability onto the 1..5 scale; free text is unscored, never an error.
fn probability_rank(raw: Option<&str>) -> Option<i32> {
    let value = raw?.trim().to_ascii_lowercase();
    if value.is_empty() {
        return None;
    }
    if let Ok(rank) = value.parse::<i32>() {
        return (1..=5).contains(&rank).then_some(rank);
    }
    let normalised = value.replace(['_', '-'], " ");
    let word = normalised.split_whitespace().collect::<Vec<_>>().join(" ");
    match word.as_str() {
        "rare" | "improbable" | "remote" | "very low" => Some(1),
        "unlikely" | "low" => Some(2),
        "possible" | "medium" | "moderate" | "occasional" => Some(3),
        "likely" | "high" | "probable" => Some(4),
        "almost certain" | "very high" | "frequent" => Some(5),
        _ => None,
    }
}

/// The impact rank when the stored impact is on the 1..5 scale.
fn impact_rank(raw: Option<i32>) -> Option<i32> {
    raw.filter(|impact| (1..=5).contains(impact))
}

/// Probability × impact; either side unscored makes the score null.
fn risk_score(probability: Option<i32>, impact: Option<i32>) -> Option<i32> {
    Some(probability? * impact?)
}

/// `critical` ≥ 20, `high` 12..19, `medium` 6..11, `low` ≤ 5, else `unscored`.
fn risk_band(score: Option<i32>) -> &'static str {
    match score {
        None => "unscored",
        Some(score) if score >= 20 => "critical",
        Some(score) if score >= 12 => "high",
        Some(score) if score >= 6 => "medium",
        Some(_) => "low",
    }
}

/// The 25-cell 5×5 heatmap over the scored `(probability, impact)` pairs.
fn risk_heatmap(pairs: &[(Option<i32>, Option<i32>)]) -> Vec<RiskHeatmapCellOut> {
    let mut counts = [[0i64; 5]; 5];
    for &(probability, impact) in pairs {
        if let (Some(probability), Some(impact)) = (probability, impact)
            && (1..=5).contains(&probability)
            && (1..=5).contains(&impact)
        {
            counts[(probability - 1) as usize][(impact - 1) as usize] += 1;
        }
    }
    let mut cells = Vec::with_capacity(25);
    for probability in 1..=5 {
        for impact in 1..=5 {
            cells.push(RiskHeatmapCellOut {
                probability,
                impact,
                count: counts[(probability - 1) as usize][(impact - 1) as usize],
            });
        }
    }
    cells
}

/// The card ids a risk links in `links.cards`, each a string or an object with an `id`.
fn linked_card_ids(links: &Value) -> Vec<Uuid> {
    let Some(cards) = links.get("cards").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    for entry in cards {
        let raw = entry
            .as_str()
            .or_else(|| entry.get("id").and_then(Value::as_str));
        let Some(raw) = raw else {
            continue;
        };
        if let Ok(id) = Uuid::parse_str(raw.trim())
            && !ids.contains(&id)
        {
            ids.push(id);
        }
    }
    ids
}

/// Map a WBS work-package status onto the dashboard's `done | active | open` classes.
fn work_package_status_class(status: &str) -> &'static str {
    match status.trim().to_ascii_lowercase().as_str() {
        "done" | "complete" | "completed" | "accepted" | "closed" => "done",
        "in_progress" | "active" | "started" | "in-progress" => "active",
        _ => "open",
    }
}

/// Whether a risk status is live (a closed or archived row is history, never overdue).
fn risk_status_is_live(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "open" | "assessed" | "mitigating" | "accepted"
    )
}

/// Review dates ascending with absent dates last.
fn review_order(left: Option<NaiveDate>, right: Option<NaiveDate>) -> std::cmp::Ordering {
    match (left, right) {
        (Some(left), Some(right)) => left.cmp(&right),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

/// The risk dashboard over a project or a programme (#2965).
#[crate::action(
    name = "risks.dashboard",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn risks_dashboard(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RiskDashboardIn,
) -> Result<RiskDashboardOut, ActionError> {
    let (scope_kind, scope_id, project_scope, programme_scope) =
        match (input.project_id, input.programme_id) {
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "programme_id",
                    "register_scope_invalid",
                    "read a project's risk dashboard or a programme's, not both",
                ));
            }
            (None, None) => {
                return Err(invalid(
                    "project_id",
                    "register_scope_required",
                    "name a project_id or a programme_id",
                ));
            }
            (Some(project_id), None) => ("project", project_id.to_string(), Some(project_id), None),
            (None, Some(programme_id)) => (
                "programme",
                programme_id.to_string(),
                None,
                Some(programme_id),
            ),
        };
    let records = store::spine::list_risk_dashboard_risks_tx(
        &mut *tx,
        ctx.tenant,
        project_scope,
        programme_scope,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;

    let mut risk_cards: Vec<Vec<Uuid>> = Vec::with_capacity(records.len());
    let mut all_cards: Vec<Uuid> = Vec::new();
    for record in &records {
        let ids = if record.project_id.is_some() {
            linked_card_ids(&record.links)
        } else {
            Vec::new()
        };
        for id in &ids {
            if !all_cards.contains(id) {
                all_cards.push(*id);
            }
        }
        risk_cards.push(ids);
    }
    let work_packages =
        store::spine::list_work_packages_by_cards_tx(&mut *tx, ctx.tenant, &all_cards)
            .await
            .map_err(|error| spine_error(error, ctx.action))?;

    let today = Utc::now().date_naive();
    let mut rows = Vec::with_capacity(records.len());
    let mut inherent_pairs = Vec::with_capacity(records.len());
    let mut residual_pairs = Vec::with_capacity(records.len());
    let mut by_band = [0i64; 5]; // low, medium, high, critical, unscored
    let mut owner_load: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut overdue_reviews = 0i64;

    for (index, record) in records.iter().enumerate() {
        let probability = probability_rank(record.probability.as_deref());
        let impact = impact_rank(record.impact);
        let score = risk_score(probability, impact);
        let band = risk_band(score);
        let residual_probability_rank = probability_rank(record.probability_after.as_deref());
        let residual_impact_rank = impact_rank(record.impact_after);
        let residual_score = risk_score(residual_probability_rank, residual_impact_rank);
        let residual_band = risk_band(residual_score);
        inherent_pairs.push((probability, impact));
        residual_pairs.push((residual_probability_rank, residual_impact_rank));

        match band {
            "low" => by_band[0] += 1,
            "medium" => by_band[1] += 1,
            "high" => by_band[2] += 1,
            "critical" => by_band[3] += 1,
            _ => by_band[4] += 1,
        }
        let live = risk_status_is_live(&record.status);
        let overdue = live && record.review_at.is_some_and(|review_at| review_at < today);
        if overdue {
            overdue_reviews += 1;
        }
        let owner = record.owner_job_id.map(|id| id.to_string()).or_else(|| {
            record
                .meta
                .get("owner")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|owner| !owner.is_empty())
                .map(str::to_owned)
        });
        if let Some(owner) = owner.as_deref() {
            let entry = owner_load.entry(owner.to_owned()).or_insert((0, 0));
            entry.0 += 1;
            if matches!(band, "high" | "critical") {
                entry.1 += 1;
            }
        }

        let mut mitigation_work_packages = MitigationWorkPackagesOut::default();
        if let Some(project_id) = record.project_id {
            let card_ids = &risk_cards[index];
            let mut card_strings: Vec<String> = Vec::new();
            for node in work_packages.iter().filter(|node| {
                node.project_id == project_id
                    && node
                        .card_id
                        .is_some_and(|card_id| card_ids.contains(&card_id))
            }) {
                mitigation_work_packages.total += 1;
                match work_package_status_class(&node.status) {
                    "done" => mitigation_work_packages.done += 1,
                    "active" => mitigation_work_packages.active += 1,
                    _ => {}
                }
                if let Some(card_id) = node.card_id {
                    let card = card_id.to_string();
                    if !card_strings.contains(&card) {
                        card_strings.push(card);
                    }
                }
            }
            card_strings.sort();
            mitigation_work_packages.card_ids = card_strings;
        }

        rows.push(RiskDashboardRiskOut {
            id: record.id.to_string(),
            code: record.code.clone(),
            title: record.title.clone(),
            status: record.status.clone(),
            probability,
            impact,
            score,
            band: band.to_owned(),
            residual_probability: residual_probability_rank,
            residual_impact: residual_impact_rank,
            residual_score,
            residual_band: residual_band.to_owned(),
            owner_job_id: record.owner_job_id.map(|id| id.to_string()),
            owner,
            review_at: record.review_at,
            overdue,
            response: record.response.clone(),
            response_category: record.response_category.clone(),
            action_owner_job_id: record.action_owner_job_id.map(|id| id.to_string()),
            residual_note: record.residual_note.clone(),
            links: record.links.clone(),
            mitigation_work_packages,
            version: record.version,
        });
    }

    rows.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| review_order(left.review_at, right.review_at))
            .then_with(|| left.id.cmp(&right.id))
    });
    let top_risks = rows.iter().take(10).cloned().collect();
    let total = records.len() as i64;
    let open = records
        .iter()
        .filter(|record| record.status.trim().eq_ignore_ascii_case("open"))
        .count() as i64;
    let accepted = records
        .iter()
        .filter(|record| record.status.trim().eq_ignore_ascii_case("accepted"))
        .count() as i64;
    let mitigated = records
        .iter()
        .filter(|record| record.status.trim().eq_ignore_ascii_case("mitigated"))
        .count() as i64;
    let mut owner_load = owner_load
        .into_iter()
        .map(|(owner, (count, high_critical))| OwnerLoadOut {
            owner,
            count,
            high_critical,
        })
        .collect::<Vec<_>>();
    owner_load.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.owner.cmp(&right.owner))
    });

    Ok(RiskDashboardOut {
        scope_kind: scope_kind.to_owned(),
        scope_id,
        generated_on: today,
        totals: RiskTotalsOut {
            total,
            open,
            overdue_reviews,
            accepted,
            mitigated,
        },
        by_band: RiskBandCountsOut {
            low: by_band[0],
            medium: by_band[1],
            high: by_band[2],
            critical: by_band[3],
            unscored: by_band[4],
        },
        inherent_heatmap: risk_heatmap(&inherent_pairs),
        residual_heatmap: risk_heatmap(&residual_pairs),
        top_risks,
        risks: rows,
        owner_load,
    })
}

/// `registers.delete`'s approval target: what the gate authorises, computed from the input alone.
fn target_registers_delete(input: &IdIn) -> Result<String, String> {
    Ok(format!("register/{}", input.id))
}

/// Remove a register item; an item a benefit profile indexes is refused.
#[crate::action(
    name = "registers.delete",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_registers_delete",
)]
async fn registers_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let current = store::spine::get_register_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such register item"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    store::spine::delete_register_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "project_register_item", input.id, "deleted").await?;
    bump_record(&mut *tx, &ctx).await?;
    Ok(HandlerOutput::no_content(()))
}

// ── dependency actions ─────────────────────────────────────────────────────────────────

/// Create a dependency edge; a cycle is refused in the same transaction.
#[crate::action(
    name = "project_dependencies.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_dependencies_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DependencyCreateIn,
) -> Result<HandlerOutput<DependencyOut>, ActionError> {
    let kind = input.kind.unwrap_or_else(|| "blocks".to_owned());
    if !matches!(kind.as_str(), "blocks" | "needs" | "supersedes" | "informs") {
        return Err(invalid(
            "kind",
            "unknown_kind",
            "kind must be blocks, needs, supersedes or informs",
        ));
    }
    let record = store::spine::insert_dependency_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.from_project,
        input.to_project,
        &kind,
        &input.meta.unwrap_or_else(|| serde_json::json!({})),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "project_dependency", record.id, "created").await?;
    Ok(HandlerOutput::created(dependency_out(&record)).with_etag(etag_of(record.version)))
}

/// `project_dependencies.delete`'s approval target: what the gate authorises, computed from the input alone.
fn target_project_dependencies_delete(input: &IdIn) -> Result<String, String> {
    Ok(format!("project_dependency/{}", input.id))
}

/// Delete a dependency edge.
#[crate::action(
    name = "project_dependencies.delete",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_project_dependencies_delete",
)]
async fn project_dependencies_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<Value>, ActionError> {
    store::spine::delete_dependency_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "project_dependency", input.id, "deleted").await?;
    Ok(HandlerOutput::ok(
        serde_json::json!({ "deleted": input.id }),
    ))
}

/// List a project's dependency edges.
#[crate::action(
    name = "project_dependencies.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_dependencies_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DependencyListIn,
) -> Result<Page<DependencyOut>, ActionError> {
    let records = store::spine::list_dependencies_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(dependency_out).collect(),
        next_cursor: None,
    })
}

// ── portfolio.in_flight ────────────────────────────────────────────────────────────────

/// The computed in-flight set; no portfolio row exists.
#[crate::action(
    name = "portfolio.in_flight",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn portfolio_in_flight(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: InFlightIn,
) -> Result<InFlightPageOut, ActionError> {
    let in_flight = store::spine::in_flight_tx(&mut *tx, ctx.tenant, input.portfolio_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    // The delivery view's derived counts and activity windows (SPEC_V2 §10.5.9): the same store
    // read the public snapshot publishes, exposed here for the signed-in tenant's own rows.
    let progress = store::progress::work_progress_tenant_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "portfolio.in_flight: derive work.progress");
            ActionError::internal()
        })?;
    let project_activity = store::progress::project_activity_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "portfolio.in_flight: read project activity");
            ActionError::internal()
        })?;
    Ok(InFlightPageOut {
        items: in_flight
            .projects
            .iter()
            .map(|record: &InFlightRecord| InFlightOut {
                id: record.id.to_string(),
                key: record.key.clone(),
                name: record.name.clone(),
                status: record.status.clone(),
                programme_id: record.programme_id.map(|id| id.to_string()),
                version: record.version,
            })
            .collect(),
        programmes: in_flight
            .programmes
            .iter()
            .map(|record| InFlightProgrammeOut {
                id: record.id.to_string(),
                name: record.name.clone(),
                status: record.status.clone(),
                version: record.version,
            })
            .collect(),
        next_cursor: None,
        progress,
        project_activity,
    })
}

// ── tranche actions ────────────────────────────────────────────────────────────────────

/// Create a tranche.
#[crate::action(
    name = "tranches.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheCreateIn,
) -> Result<HandlerOutput<TrancheOut>, ActionError> {
    let name = input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty());
    let record = store::spine::insert_tranche_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.number,
        name,
        &input
            .entry_criteria
            .unwrap_or_else(|| serde_json::json!([])),
        &input.exit_criteria.unwrap_or_else(|| serde_json::json!([])),
        input.review_at,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_tranche", record.id, "created").await?;
    Ok(HandlerOutput::created(tranche_out(&record)).with_etag(etag_of(record.version)))
}

/// A git commit id as review evidence names it: exactly 40 hexadecimal characters, either case.
fn is_git_sha(raw: &str) -> bool {
    raw.len() == 40 && raw.chars().all(|character| character.is_ascii_hexdigit())
}

/// The refusal for a review whose evidence does not name the revision it judged (v1-tr2-2).
fn tranche_review_unpinned() -> ActionError {
    ActionError::new(
        422,
        "tranche_review_unpinned",
        "a tranche review must name the revision it judged: evidence.snapshot_sha must be a \
         40-character hex commit id; evidence.snapshot.git_sha is accepted and recorded as \
         snapshot_sha",
    )
}

/// Refuse a review gate that was requested before the tranche's current round (conveyor#4617).
///
/// `require_approval_tx` has proved that the gate is approved for this tranche, and it stays
/// approved after the review it was requested for.
async fn assert_review_gate_current(
    tx: &mut PgConnection,
    tenant: TenantId,
    tranche: &store::spine::TrancheRecord,
    ends_tranche: bool,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    let floor = store::spine::tranche_gate_floor_tx(&mut *tx, tenant, tranche.id)
        .await
        .map_err(|error| spine_error(error, TRANCHE_REVIEW_GATE))?;
    let requested_at: DateTime<Utc> =
        sqlx::query_scalar("SELECT created_at FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(approval_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|error| {
                tracing::error!(%error, "tranches.review: read the gate's request time");
                ActionError::internal()
            })?;
    if let Some(floor) = floor
        && requested_at < floor
    {
        return Err(ActionError::new(
            409,
            "tranche_review_approval_stale",
            format!(
                "approval {approval_id} was requested at {}, before the tranche was last \
                 authorised, reopened, paused or stopped at {}; request a new {TRANCHE_REVIEW_GATE} approval",
                requested_at.to_rfc3339(),
                floor.to_rfc3339(),
            ),
        ));
    }
    // A standing declaration made after the request changes what the decider was asked.
    if ends_tranche
        && store::tranche_exit::standing_declaration_newer_than_tx(
            &mut *tx,
            tenant,
            tranche,
            requested_at,
        )
        .await
        .map_err(|error| spine_error(error, TRANCHE_REVIEW_GATE))?
    {
        return Err(ActionError::new(
            409,
            "tranche_review_approval_stale",
            format!(
                "a member project was declared standing after approval {approval_id} was \
                 requested; request a new {TRANCHE_REVIEW_GATE} approval"
            ),
        ));
    }
    Ok(())
}

/// Record an end-of-tranche review; evidence is mandatory.
#[crate::action(
    name = "tranches.review",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_tranches_review"
)]
async fn tranches_review(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheReviewIn,
) -> Result<HandlerOutput<TrancheOut>, ActionError> {
    // The MSP decision is dual-controlled: the executor requests the gate, a distinct delegate
    // decides it, and this action records the delegate's decision. The approval target is the
    // exact tranche review the gate authorises.
    let ends_tranche = ends_tranche(&input.decision);
    // No approval can name the commit of a review that names none. The gate itself is still judged
    // first, so a review under a pending gate is refused for that.
    let sha = review_snapshot_sha(&input.evidence);
    let approval_id = match require_review_approval_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        &input.decision,
        sha.as_deref(),
        ctx.approval_id,
    )
    .await
    {
        Ok(approval_id) => approval_id,
        // The approval is for this tranche, and the review itself names no commit.
        Err(refused)
            if ends_tranche
                && sha.is_none()
                && matches!(
                    refused.code,
                    "tranche_review_outcome_not_approved" | "tranche_review_commit_not_approved"
                ) =>
        {
            return Err(if tranche_review_has_evidence(&input.evidence) {
                tranche_review_unpinned()
            } else {
                spine_error(
                    PlanStoreError::Illegal(PlanError::TrancheReviewEvidenceMissing),
                    ctx.action,
                )
            });
        }
        Err(refused) => return Err(refused),
    };
    // Who may end a tranche is the tenant's approval policy, a person by default (#4597).
    let deciders = if ends_tranche {
        policy_deciders_tx(&mut *tx, ctx.tenant, TRANCHE_REVIEW_GATE, approval_id).await?
    } else {
        Vec::new()
    };
    crate::programme::assert_delegation_ref(&mut *tx, ctx.tenant, input.delegation_ref).await?;
    // SPEC_V2 §8.3 and the programme-manager procedure: a review row without its document is
    // incomplete. The field is optional in the schema only so recorded journal inputs from
    // before #1460 still replay; every new review must name its document. The document must be
    // an active, published `tranche-review` output, and when it belongs to a project that
    // project must be in the reviewed tranche's programme.
    let document_id = input.document_id.ok_or_else(|| {
        invalid(
            "document_id",
            "tranche_review_document_required",
            "a tranche review must name its published `tranche-review` document",
        )
    })?;
    let tranche = store::spine::get_tranche_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("tranche"))?;
    assert_review_gate_current(&mut *tx, ctx.tenant, &tranche, ends_tranche, approval_id).await?;
    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "tranches.review: read the review document");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            invalid(
                "document_id",
                "tranche_review_document_missing",
                "the review document does not exist in this tenant",
            )
        })?;
    if document.status != "active"
        || document.published_at.is_none()
        || document.category.as_deref() != Some("tranche-review")
    {
        return Err(invalid(
            "document_id",
            "tranche_review_document_not_published",
            "the review document must be an active, published `tranche-review` output",
        ));
    }
    if let Some(project_id) = document.project_id {
        let programme: Option<Uuid> =
            sqlx::query_scalar("SELECT programme_id FROM project WHERE tenant_id = $1 AND id = $2")
                .bind(ctx.tenant.as_uuid())
                .bind(project_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "tranches.review: read the document's project");
                    ActionError::internal()
                })?;
        if programme != Some(tranche.programme_id) {
            return Err(invalid(
                "document_id",
                "tranche_review_document_not_in_programme",
                "the review document belongs to a project outside the reviewed tranche's \
                 programme",
            ));
        }
    }
    // An agent role decided on the document its gate names: the review is recorded with that one, and
    // it is the only review the document carries. `assert_review_gate_current` locked the tranche.
    let used = store::approval::agent_review_document_used_tx(
        &mut *tx,
        ctx.tenant,
        approval_id,
        input.id,
        document_id,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "tranches.review: read who uses the review document");
        ActionError::internal()
    })?;
    if used {
        return Err(ActionError::new(
            409,
            "tranche_review_document_used",
            format!(
                "approval {approval_id} was decided by an agent role on review document \
                 {document_id}, and a recorded tranche review has that document already; publish a \
                 review of this tranche and request a new {TRANCHE_REVIEW_GATE} approval"
            ),
        ));
    }
    let changed = store::approval::agent_review_changed_tx(
        &mut *tx,
        ctx.tenant,
        approval_id,
        Some(document_id),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "tranches.review: read the review an agent role judged");
        ActionError::internal()
    })?;
    if let Some(detail) = changed {
        return Err(ActionError::new(
            409,
            "tranche_review_document_changed",
            detail,
        ));
    }
    let reviewer = store::approval::deciding_approver_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "tranche_review_not_approved",
                "the tranche review gate has no approving decision",
            )
        })?;
    let mut evidence = match input.evidence {
        Value::Object(mut map) => {
            map.insert(
                "delegation_ref".to_owned(),
                Value::String(input.delegation_ref.to_string()),
            );
            map.remove("decided_by");
            Value::Object(map)
        }
        Value::Null => serde_json::json!({
            "delegation_ref": input.delegation_ref.to_string(),
        }),
        _ => {
            return Err(invalid(
                "evidence",
                "evidence_object_required",
                "the review evidence must be a JSON object",
            ));
        }
    };
    if ends_tranche {
        evidence["decided_by"] = Value::Array(deciders);
    }
    // v1-tr2-2 — once the evidence is complete enough for the §8.3 check to pass, it must also
    // name the revision it judged, or the review is not pinned to anything reproducible. The
    // flat `snapshot_sha` is canonical; the nested `snapshot.git_sha` the pack emits is accepted
    // and normalised into it, so every stored review carries the same key. The pin is checked
    // only after the completeness predicate, so an empty evidence object still reports the more
    // fundamental `tranche_evidence_missing` from the store.
    if tranche_review_has_evidence(&evidence) {
        let flat = evidence.get("snapshot_sha").cloned();
        let nested = evidence
            .pointer("/snapshot/git_sha")
            .and_then(Value::as_str)
            .map(str::to_owned);
        match flat {
            Some(Value::String(sha)) if is_git_sha(&sha) => {}
            Some(_) => return Err(tranche_review_unpinned()),
            None => match nested {
                Some(sha) if is_git_sha(&sha) => {
                    evidence["snapshot_sha"] = Value::String(sha);
                }
                _ => return Err(tranche_review_unpinned()),
            },
        }
    }
    let record = store::spine::review_tranche_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.decision.trim(),
        &evidence,
        Some(document_id),
        reviewer,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_tranche", record.id, "reviewed").await?;
    Ok(HandlerOutput::ok(tranche_out(&record)).with_etag(etag_of(record.version)))
}

/// Prove that `approval_id` was decided the way the tenant's approval policy asks, and return who
/// decided it and of what kind.
///
/// `require_approval_tx` has proved that the gate is approved for this target. The decision writer
/// also admits a decision that only cites a published delegation; such a decision does not count
/// here, because a delegation is not the tenant's setting for this action. A closing gate is read
/// through `approval::counts_as_authorised_tx`, every other one through
/// `approval_policy::allows_approver_kind`; the default of both is a person. The requester never
/// counts as the decider.
async fn policy_deciders_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    gate: &'static str,
    approval_id: Uuid,
) -> Result<Vec<Value>, ActionError> {
    let internal = |error: &dyn std::fmt::Display| {
        tracing::error!(%error, gate, "read the gate's deciders");
        ActionError::internal()
    };
    let record = store::approval::get_approval_tx(&mut *tx, tenant, approval_id)
        .await
        .map_err(|error| internal(&error))?
        .ok_or_else(|| ActionError::resource_not_found("approval"))?;
    let decisions =
        store::approval::list_decisions_for_approvals_tx(&mut *tx, tenant, &[approval_id])
            .await
            .map_err(|error| internal(&error))?;
    let mut deciders = Vec::new();
    let mut refused = Vec::new();
    for decision in decisions
        .iter()
        .filter(|decision| decision.decision == "approve")
    {
        if record.requested_by == Some(decision.approver_id) {
            return Err(ActionError::new(
                409,
                "requester_cannot_decide",
                format!("approval {approval_id} was decided by whoever requested it"),
            ));
        }
        let kind = DeciderKind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == decision.decided_by_kind);
        let allowed = match kind {
            // The one reader of the closing gates (conveyor#4616, conveyor#4717).
            Some(_) if store::approval::is_closure_gate(gate) => {
                store::approval::counts_as_authorised_tx(
                    &mut *tx,
                    tenant,
                    gate,
                    decision.approver_id,
                    &decision.decided_by_kind,
                    decision.via.as_ref(),
                )
                .await
                .map_err(|error| internal(&error))?
            }
            Some(kind) => {
                store::approval_policy::allows_approver_kind(&mut *tx, tenant, gate, kind)
                    .await
                    .map_err(|error| internal(&error))?
            }
            None => false,
        };
        if allowed {
            deciders.push(serde_json::json!({
                "approver_id": decision.approver_id,
                "kind": decision.decided_by_kind,
            }));
        } else {
            refused.push(decision.decided_by_kind.as_str());
        }
    }
    if deciders.is_empty() || deciders.len() < usize::from(record.approval.required_decisions) {
        return Err(ActionError::new(
            409,
            "decider_not_allowed",
            format!(
                "the tenant's approval policy for {gate} does not allow the deciders of approval \
                 {approval_id} (not counted: {refused:?}); a delegation does not change the policy"
            ),
        ));
    }
    Ok(deciders)
}

/// Whether `approval_id` would still authorise the review `decision` of a tranche at commit `sha`,
/// with the reason when it does not. It writes nothing.
///
/// This is every check `tranches.review` makes on its approval, through the same functions: the
/// approval is approved for this outcome at this commit, was decided the way the tenant's policy
/// asks, and is from the current review round. It does not judge the tranche itself; that is
/// `store::tranche_exit::tranche_exit_gate_tx`. A refusal with status 500 means a read failed, so
/// it says nothing about the approval.
pub async fn tranche_review_approval_holds_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    tranche: &store::spine::TrancheRecord,
    decision: &str,
    sha: Option<&str>,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    tranche_review_approval_target(tranche.id, decision, sha)
        .map_err(|detail| invalid("sha", "invalid_value", &detail))?;
    require_review_approval_tx(
        &mut *tx,
        tenant,
        tranche.id,
        decision,
        sha,
        Some(approval_id),
    )
    .await?;
    if ends_tranche(decision) {
        policy_deciders_tx(&mut *tx, tenant, TRANCHE_REVIEW_GATE, approval_id).await?;
    }
    tranche_review_request_current_tx(&mut *tx, tenant, tranche, decision, sha, approval_id).await
}

/// Whether the request `approval_id`, whatever its status, is still the one for the review
/// `decision` of a tranche at commit `sha`, with the reason when it is not. It writes nothing.
///
/// Current means: it names this outcome at this commit, the engine judged it when it was made, it
/// was made in the current review round, and no member was declared standing after it. Whether it was approved, and by whom, is what
/// [`tranche_review_approval_holds_tx`] adds. A refusal with status 500 means a read failed.
pub async fn tranche_review_request_current_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    tranche: &store::spine::TrancheRecord,
    decision: &str,
    sha: Option<&str>,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    let target = tranche_review_approval_target(tranche.id, decision, sha)
        .map_err(|detail| invalid("sha", "invalid_value", &detail))?;
    if let Err(refused) = crate::control::approvals::requested_for_target_tx(
        &mut *tx,
        tenant,
        TRANCHE_REVIEW_GATE,
        &target,
        approval_id,
    )
    .await
    {
        return Err(explain_review_target_tx(
            &mut *tx,
            tenant,
            tranche.id,
            decision,
            &target,
            Some(approval_id),
            refused,
        )
        .await
        .unwrap_or_else(|other| other));
    }
    assert_request_was_judged(&mut *tx, tenant, approval_id, decision, &target, sha).await?;
    let ends_tranche = ends_tranche(decision);
    assert_review_gate_current(&mut *tx, tenant, tranche, ends_tranche, approval_id).await
}

/// Require an approved gate for exactly this review. An approval of this tranche's review that
/// does not carry it is refused by the real reason: it is from an earlier round, or for another
/// outcome, or for another commit.
async fn require_review_approval_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Uuid,
    decision: &str,
    sha: Option<&str>,
    approval_id: Option<Uuid>,
) -> Result<Uuid, ActionError> {
    let outcome = tranche_outcome_target(tranche_id, decision);
    let target = tranche_review_approval_target(tranche_id, decision, sha)
        .unwrap_or_else(|_| outcome.clone());
    let refused = match crate::control::approvals::approved_for_target_tx(
        &mut *tx,
        tenant,
        TRANCHE_REVIEW_GATE,
        &target,
        approval_id,
    )
    .await
    {
        Ok(approval_id) => {
            assert_request_was_judged(&mut *tx, tenant, approval_id, decision, &target, sha)
                .await?;
            return Ok(approval_id);
        }
        Err(refused) => refused,
    };
    Err(explain_review_target_tx(
        &mut *tx,
        tenant,
        tranche_id,
        decision,
        &target,
        approval_id,
        refused,
    )
    .await
    .unwrap_or_else(|other| other))
}

/// Turn the refusal of an approval that names another target into the real reason. Any other
/// refusal is returned as it is; the error side is a failed read or an approval that is not
/// current.
async fn explain_review_target_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Uuid,
    decision: &str,
    target: &str,
    approval_id: Option<Uuid>,
    refused: ActionError,
) -> Result<ActionError, ActionError> {
    let (Some(approval_id), "approval_wrong_target") = (approval_id, refused.code) else {
        return Ok(refused);
    };
    let outcome = tranche_outcome_target(tranche_id, decision);
    let approved = store::approval::approval_meta_tx(&mut *tx, tenant, approval_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "tranches.review: read the approved review");
            ActionError::internal()
        })?
        .as_ref()
        .and_then(|meta| meta.get("target"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    if !approved.starts_with(&tranche_review_target(tranche_id)) {
        return Ok(refused);
    }
    let tranche = store::spine::get_tranche_tx(&mut *tx, tenant, tranche_id)
        .await
        .map_err(|error| spine_error(error, TRANCHE_REVIEW_GATE))?
        .ok_or_else(|| ActionError::resource_not_found("tranche"))?;
    assert_review_gate_current(
        &mut *tx,
        tenant,
        &tranche,
        ends_tranche(decision),
        approval_id,
    )
    .await?;
    let (code, what) = if approved == outcome || approved.starts_with(&format!("{outcome} at ")) {
        ("tranche_review_commit_not_approved", "commit")
    } else {
        ("tranche_review_outcome_not_approved", "outcome")
    };
    Ok(ActionError::new(
        409,
        code,
        format!(
            "approval {approval_id} is for {approved:?} and this review is for {target:?}; a \
             review needs a {TRANCHE_REVIEW_GATE} approval that names the same {what}"
        ),
    ))
}

/// Refuse the approval of a tranche's end whose request the exit gate did not judge.
async fn assert_request_was_judged(
    tx: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    decision: &str,
    target: &str,
    sha: Option<&str>,
) -> Result<(), ActionError> {
    let Some(sha) = sha.filter(|_| ends_tranche(decision)) else {
        return Ok(());
    };
    let mark = review_request_mark(target, &sha.to_ascii_lowercase());
    let meta = store::approval::approval_meta_tx(&mut *tx, tenant, approval_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "tranches.review: read the approved request");
            ActionError::internal()
        })?;
    if meta
        .as_ref()
        .and_then(|meta| meta.get(REVIEW_REQUEST_JUDGED))
        == Some(&mark)
    {
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "tranche_review_request_not_judged",
        format!(
            "approval {approval_id} was requested without the engine judging the tranche; request \
             it again with approvals.request"
        ),
    ))
}

/// The gate a standing-project declaration is set or retired under.
pub const STANDING_PROJECT_GATE: &str = "tranches.standing_project_set";

/// One open work package named in a standing declaration.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StandingNodeIn {
    /// The work package.
    pub id: Uuid,
    /// Its current title.
    pub title: String,
}

/// `tranches.standing_project_set` — declare a project standing, or retire its declaration.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StandingProjectSetIn {
    /// The project.
    pub project_id: Uuid,
    /// `declare | retire`.
    pub operation: String,
    /// Why.
    pub reason: String,
    /// `declare`: the open work packages that run on and never block a tranche's end.
    #[serde(default)]
    pub ongoing_nodes: Vec<StandingNodeIn>,
    /// `declare`: every other open work package; each still blocks a tranche's end.
    #[serde(default)]
    pub open_nodes: Vec<StandingNodeIn>,
    /// `retire`: the declaration to retire.
    #[serde(default)]
    pub declaration_id: Option<Uuid>,
}

/// The approval target of `tranches.standing_project_set`: everything the approver decides on,
/// with the open work packages by title and id.
fn target_standing_project_set(input: &StandingProjectSetIn) -> Result<String, String> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err("a standing declaration is set or retired with a reason".to_owned());
    }
    let project = input.project_id;
    match (input.operation.trim(), input.declaration_id) {
        ("declare", None) => {
            let list = |nodes: &[StandingNodeIn]| {
                if nodes.is_empty() {
                    return "none".to_owned();
                }
                let mut nodes: Vec<&StandingNodeIn> = nodes.iter().collect();
                nodes.sort_by_key(|node| node.id);
                nodes
                    .iter()
                    .map(|node| format!("{:?} ({})", node.title, node.id))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            Ok(format!(
                "project/{project}/standing/declare; runs on and never blocks: {}; open and still \
                 blocks: {}; reason: {reason}",
                list(&input.ongoing_nodes),
                list(&input.open_nodes),
            ))
        }
        ("declare", Some(_)) => Err("declare names no declaration_id".to_owned()),
        ("retire", Some(declaration))
            if input.ongoing_nodes.is_empty() && input.open_nodes.is_empty() =>
        {
            Ok(format!(
                "project/{project}/standing/retire/{declaration}; reason: {reason}"
            ))
        }
        ("retire", _) => Err("retire names the declaration_id and no work packages".to_owned()),
        (other, _) => Err(format!("operation is declare or retire, not {other:?}")),
    }
}

/// A standing-project declaration as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StandingDeclarationOut {
    /// The declaration.
    pub id: Uuid,
    /// The programme.
    pub programme_id: Uuid,
    /// The standing project.
    pub project_id: Uuid,
    /// `active | retired`.
    pub status: String,
    /// Why the project is standing.
    pub reason: String,
    /// The open work packages that run on, `[{id, title}]`.
    pub ongoing_nodes: Value,
    /// The other open work packages the approver was shown, `[{id, title}]`.
    pub open_nodes: Value,
    /// The gate that approved it.
    pub approval_id: Uuid,
    /// Who decided it.
    pub declared_by: Uuid,
    /// When it was declared.
    pub declared_at: DateTime<Utc>,
    /// Why it was retired.
    pub retired_reason: Option<String>,
    /// The gate that approved the retirement.
    pub retired_approval_id: Option<Uuid>,
    /// Who decided the retirement.
    pub retired_by: Option<Uuid>,
    /// When it was retired.
    pub retired_at: Option<DateTime<Utc>>,
    /// The version a tranche review names.
    pub version: i64,
}

fn standing_declaration_out(
    record: store::spine::StandingDeclarationRecord,
) -> StandingDeclarationOut {
    StandingDeclarationOut {
        id: record.id,
        programme_id: record.programme_id,
        project_id: record.project_id,
        status: record.status,
        reason: record.reason,
        ongoing_nodes: record.ongoing_nodes,
        open_nodes: record.open_nodes,
        approval_id: record.approval_id,
        declared_by: record.declared_by,
        declared_at: record.declared_at,
        retired_reason: record.retired_reason,
        retired_approval_id: record.retired_approval_id,
        retired_by: record.retired_by,
        retired_at: record.retired_at,
        version: record.version,
    }
}

/// Declare a project standing, or retire its declaration, under an approval that names exactly
/// that.
#[crate::action(
    name = "tranches.standing_project_set",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_standing_project_set"
)]
async fn tranches_standing_project_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StandingProjectSetIn,
) -> Result<HandlerOutput<StandingDeclarationOut>, ActionError> {
    let target = target_standing_project_set(&input)
        .map_err(|detail| invalid("input", "invalid_value", &detail))?;
    let approval_id = crate::control::approvals::require_approval_tx(
        &mut *tx,
        &ctx,
        STANDING_PROJECT_GATE,
        &target,
        ctx.approval_id,
    )
    .await?;
    policy_deciders_tx(&mut *tx, ctx.tenant, STANDING_PROJECT_GATE, approval_id).await?;
    let decider = store::approval::deciding_approver_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("approving decision"))?;
    let (record, op) = if let Some(declaration_id) = input.declaration_id {
        let record = store::spine::retire_standing_project_tx(
            &mut *tx,
            ctx.tenant,
            input.project_id,
            declaration_id,
            input.reason.trim(),
            approval_id,
            decider,
        )
        .await;
        (record, "retired")
    } else {
        let nodes = |nodes: Vec<StandingNodeIn>| {
            nodes
                .into_iter()
                .map(|node| store::spine::StandingNode {
                    id: node.id,
                    title: node.title,
                })
                .collect()
        };
        let record = store::spine::declare_standing_project_tx(
            &mut *tx,
            ctx.tenant,
            input.project_id,
            input.reason.trim(),
            &store::spine::StandingNodes {
                ongoing: nodes(input.ongoing_nodes),
                other_open: nodes(input.open_nodes),
            },
            approval_id,
            decider,
        )
        .await;
        (record, "declared")
    };
    let record = record.map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(
        &mut *tx,
        &ctx,
        "programme_standing_declaration",
        record.id,
        op,
    )
    .await?;
    let etag = etag_of(record.version);
    Ok(HandlerOutput::ok(standing_declaration_out(record)).with_etag(etag))
}

/// List a programme's standing-project declarations, retired ones included.
#[crate::action(
    name = "tranches.standing_project_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_standing_project_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheReviewListIn,
) -> Result<Page<StandingDeclarationOut>, ActionError> {
    let records =
        store::spine::list_standing_declarations_tx(&mut *tx, ctx.tenant, input.programme_id)
            .await
            .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.into_iter().map(standing_declaration_out).collect(),
        next_cursor: None,
    })
}

/// The gate a paused tranche's resume is authorised under.
pub const TRANCHE_RESUME_GATE: &str = "tranche.resume";

/// `tranches.resume` — move a paused tranche back to `in_review` under its approved gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheResumeIn {
    /// The paused tranche.
    pub tranche_id: Uuid,
    /// The approved `tranche.resume` gate naming this tranche.
    pub approval_id: Uuid,
    /// Why the tranche resumes; recorded with the resume.
    #[serde(default)]
    pub note: Option<String>,
}

#[crate::action(
    name = "tranches.resume",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_resume(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheResumeIn,
) -> Result<HandlerOutput<TrancheOut>, ActionError> {
    let record = store::spine::resume_tranche_tx(
        &mut *tx,
        ctx.tenant,
        input.tranche_id,
        input.approval_id,
        input.note.as_deref(),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_tranche", record.id, "resumed").await?;
    Ok(HandlerOutput::ok(tranche_out(&record)).with_etag(etag_of(record.version)))
}

/// The gate a tranche reopen is authorised under.
pub const TRANCHE_REOPEN_GATE: &str = "tranche.reopen";

/// `tranches.reopen` — return a closed or authorised tranche to the remediation sequence, or
/// re-authorise the programme's genesis tranche, under its approved gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheReopenIn {
    /// The closed or authorised tranche.
    pub tranche_id: Uuid,
    /// The approved `tranche.reopen` gate naming this tranche.
    pub approval_id: Uuid,
    /// The state to move to: `planned` (default) or `authorised` (genesis tranche only).
    #[serde(default)]
    pub to_state: Option<String>,
    /// Why the tranche reopens; recorded with the reopen.
    pub reason: String,
    /// The decision document the reopen cites, if any.
    #[serde(default)]
    pub decision_ref: Option<Uuid>,
}

#[crate::action(
    name = "tranches.reopen",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_reopen(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheReopenIn,
) -> Result<HandlerOutput<TrancheOut>, ActionError> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(invalid(
            "reason",
            "invalid_value",
            "a tranche reopen must state why the tranche reopens",
        ));
    }
    let to_state = input.to_state.as_deref().unwrap_or("planned").trim();
    if !matches!(to_state, "planned" | "authorised") {
        return Err(invalid(
            "to_state",
            "invalid_value",
            "to_state must be planned or authorised",
        ));
    }
    let record = store::spine::reopen_tranche_tx(
        &mut *tx,
        ctx.tenant,
        input.tranche_id,
        input.approval_id,
        to_state,
        reason,
        input.decision_ref,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_tranche", record.id, "reopened").await?;
    Ok(HandlerOutput::ok(tranche_out(&record)).with_etag(etag_of(record.version)))
}

/// `tranches.authorise` — repair a `continue` review whose next-tranche authorisation never
/// landed, linking the existing review. It cannot manufacture a review.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheAuthoriseIn {
    /// The `continue` review whose next-tranche authorisation never landed.
    pub review_id: Uuid,
}

#[crate::action(
    name = "tranches.authorise",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_authorise(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheAuthoriseIn,
) -> Result<HandlerOutput<TrancheOut>, ActionError> {
    let record =
        store::spine::authorise_tranche_from_review_tx(&mut *tx, ctx.tenant, input.review_id)
            .await
            .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_tranche", record.id, "authorised").await?;
    Ok(HandlerOutput::ok(tranche_out(&record)).with_etag(etag_of(record.version)))
}

/// List a programme's tranches.
#[crate::action(
    name = "tranches.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheListIn,
) -> Result<Page<TrancheOut>, ActionError> {
    let records = store::spine::list_tranches_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.include_retired,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(tranche_out).collect(),
        next_cursor: None,
    })
}

/// Edit a tranche's plan fields; the state changes only through the review.
#[crate::action(
    name = "tranches.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheUpdateIn,
) -> Result<HandlerOutput<TrancheOut>, ActionError> {
    let current = store::spine::get_tranche_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such tranche"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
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
    let record = store::spine::update_tranche_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &TranchePatch {
            name,
            entry_criteria: input.entry_criteria,
            exit_criteria: input.exit_criteria,
            baseline_ref: input.baseline_ref,
            review_at: input.review_at,
            change_ref: input.change_ref,
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_tranche", record.id, "updated").await?;
    Ok(HandlerOutput::ok(tranche_out(&record)).with_etag(etag_of(record.version)))
}

/// `tranches.delete`'s approval target: what the gate authorises, computed from the input alone.
fn target_tranches_delete(input: &IdIn) -> Result<String, String> {
    Ok(format!("tranche/{}", input.id))
}

/// Remove a tranche. A reviewed tranche is refused: the review is history.
#[crate::action(
    name = "tranches.delete",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_tranches_delete",
)]
async fn tranches_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let current = store::spine::get_tranche_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such tranche"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    store::spine::delete_tranche_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_tranche", input.id, "deleted").await?;
    Ok(HandlerOutput::no_content(()))
}

/// List a programme's recorded tranche reviews.
#[crate::action(
    name = "tranches.review_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_review_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheReviewListIn,
) -> Result<Page<TrancheReviewOut>, ActionError> {
    let records = store::spine::list_tranche_reviews_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(tranche_review_out).collect(),
        next_cursor: None,
    })
}

// ── benefit actions ────────────────────────────────────────────────────────────────────

/// Create a benefit profile; a missing baseline, target, method or owner is refused.
#[crate::action(
    name = "benefits.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitCreateIn,
) -> Result<HandlerOutput<BenefitOut>, ActionError> {
    let reference = input.reference.trim().to_owned();
    if reference.is_empty() {
        return Err(invalid(
            "reference",
            "required",
            "a benefit reference is required",
        ));
    }
    let record = store::spine::insert_benefit_tx(
        &mut *tx,
        ctx.tenant,
        &NewBenefitProfile {
            programme_id: input.programme_id,
            project_id: input.project_id,
            register_item_id: input.register_item_id,
            reference,
            description: input.description.unwrap_or_default(),
            category: input.category.unwrap_or_default(),
            objectives: input.objectives.unwrap_or_else(|| serde_json::json!([])),
            observable_outcome: input.observable_outcome.unwrap_or_default(),
            kpis: input.kpis.unwrap_or_else(|| serde_json::json!([])),
            baseline: input.baseline,
            target: input.target,
            measurement_method: input.measurement_method.unwrap_or_default(),
            financial_value: input.financial_value.unwrap_or_default(),
            cost: input.cost.unwrap_or_else(|| serde_json::json!({})),
            capabilities: input.capabilities.unwrap_or_else(|| serde_json::json!([])),
            preconditions: input.preconditions.unwrap_or_else(|| serde_json::json!([])),
            risks: input.risks.unwrap_or_else(|| serde_json::json!([])),
            owner_job_id: input.owner_job_id,
            benefit_owner_job_id: input.benefit_owner_job_id,
            operational_area: input.operational_area.unwrap_or_default(),
            status: input.status.unwrap_or_else(|| "draft".to_owned()),
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "benefit_profile", record.id, "created").await?;
    Ok(HandlerOutput::created(benefit_out(&record)).with_etag(etag_of(record.version)))
}

/// Read one benefit profile.
#[crate::action(
    name = "benefits.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<BenefitOut>, ActionError> {
    let record = store::spine::get_benefit_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such benefit profile"))?;
    Ok(HandlerOutput::ok(benefit_out(&record)).with_etag(etag_of(record.version)))
}

/// Map the accountable-seat read's refusals to their wire codes.
fn accountable_seat_error(error: store::spine::AccountableSeatError, action: &str) -> ActionError {
    match error {
        store::spine::AccountableSeatError::Plan(error) => spine_error(error, action),
        store::spine::AccountableSeatError::Position(error) => {
            crate::positions::position_error(error, action)
        }
        store::spine::AccountableSeatError::Raci(error) => crate::raci::raci_error(error, action),
        store::spine::AccountableSeatError::Vacant => {
            ActionError::new(409, "position_vacant", "the resolved seat has no holder")
        }
        store::spine::AccountableSeatError::NoAuthorityInChain {
            decision_class,
            root,
        } => {
            let detail = match root {
                Some(root) => format!(
                    "decision class {decision_class} has no holder in the chain whose root is \
                     {root}"
                ),
                None => format!(
                    "decision class {decision_class} has no holder: the benefit's governing \
                     subject has no change-chain seat"
                ),
            };
            ActionError::new(409, "no_authority_in_chain", detail)
        }
        store::spine::AccountableSeatError::Ambiguous => ActionError::new(
            422,
            "position_ambiguous",
            "several change-chain roots resolve to different seats",
        ),
    }
}

/// Resolve one benefit to its accountable seat: the RACI `A` over the governing subject, else the
/// change chain's lowest seat holding the `approve` class (SPEC_V2 §4.7; T20 U7).
#[crate::action(
    name = "benefits.accountable_seat",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_accountable_seat(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<AccountableSeatOut, ActionError> {
    let seat = store::spine::benefit_accountable_seat_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| accountable_seat_error(error, ctx.action))?;
    Ok(AccountableSeatOut {
        position_id: seat.position_id.to_string(),
        holder_user_id: seat.holder_user_id.to_string(),
        scope_kind: seat.scope_kind,
        scope_id: seat.scope_id.map(|id| id.to_string()),
        title: seat.title,
        via: seat.via.to_owned(),
        depth: seat.depth,
    })
}

/// Record one measurement of a benefit: the baseline, an interim reading or the post-transition
/// reading (SPEC_V2 §8.3).
#[crate::action(
    name = "benefits.measure",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_measure(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitMeasureIn,
) -> Result<HandlerOutput<BenefitMeasurementOut>, ActionError> {
    let kind = input.kind.trim().to_owned();
    if !matches!(kind.as_str(), "baseline" | "interim" | "post") {
        return Err(invalid(
            "kind",
            "unknown_kind",
            "kind must be baseline, interim or post",
        ));
    }
    let benefit_id = input.benefit_id;
    let record = store::spine::insert_benefit_measurement_tx(
        &mut *tx,
        ctx.tenant,
        &store::spine::NewBenefitMeasurement {
            benefit_id: input.benefit_id,
            tranche_id: input.tranche_id,
            kind,
            target_value: input.target_value,
            actual_value: input.actual_value,
            unit: input.unit.unwrap_or_default(),
            method: input.method.unwrap_or_default(),
            measured_at: input.measured_at,
            evidence: input.evidence.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    // §8.3: the profile is the measurement record, so a baseline reading writes both the reading
    // and the profile, in this transaction. A baseline with no evidence is a slot, not a
    // measurement; an approved profile's complete baseline changes only through a change request.
    if record.kind == "baseline" {
        if !conveyor_domain::spine::evidence_present(&record.evidence) {
            return Err(invalid(
                "evidence",
                "benefit_measurement_evidence_missing",
                "a baseline reading must carry the evidence behind it",
            ));
        }
        store::spine::record_measured_baseline_tx(&mut *tx, ctx.tenant, benefit_id, &record)
            .await
            .map_err(|error| spine_error(error, ctx.action))?;
    }
    emit_spine_event(&mut *tx, &ctx, "benefit_measurement", record.id, "created").await?;
    Ok(HandlerOutput::created(benefit_measurement_out(&record)))
}

/// Read benefit measurements: one benefit's readings, or a programme's readings optionally
/// narrowed to one benefit.
#[crate::action(
    name = "benefits.measurement_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_measurement_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitMeasurementListIn,
) -> Result<Page<BenefitMeasurementOut>, ActionError> {
    let records = match (input.benefit_id, input.programme_id) {
        (Some(benefit_id), None) => {
            store::spine::list_benefit_measurements_tx(&mut *tx, ctx.tenant, benefit_id)
                .await
                .map_err(|error| spine_error(error, ctx.action))?
        }
        (benefit_id, Some(programme_id)) => store::spine::list_programme_benefit_measurements_tx(
            &mut *tx,
            ctx.tenant,
            programme_id,
            benefit_id,
        )
        .await
        .map_err(|error| spine_error(error, ctx.action))?,
        (None, None) => {
            return Err(invalid(
                "benefit_id",
                "benefit_scope_required",
                "name a benefit_id or a programme_id",
            ));
        }
    };
    Ok(Page {
        items: records.iter().map(benefit_measurement_out).collect(),
        next_cursor: None,
    })
}

/// List a programme's benefit profiles.
#[crate::action(
    name = "benefits.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitListIn,
) -> Result<Page<BenefitOut>, ActionError> {
    let records = store::spine::list_benefits_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.include_retired,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(benefit_out).collect(),
        next_cursor: None,
    })
}

/// Link a benefit into the benefits map; all five levels are mandatory.
#[crate::action(
    name = "benefits.link",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_link(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitLinkIn,
) -> Result<HandlerOutput<BenefitLinkOut>, ActionError> {
    let kind = input.kind.unwrap_or_else(|| "benefit".to_owned());
    if !matches!(kind.as_str(), "benefit" | "disbenefit") {
        return Err(invalid(
            "kind",
            "unknown_kind",
            "kind must be benefit or disbenefit",
        ));
    }
    let record = store::spine::insert_benefit_link_tx(
        &mut *tx,
        ctx.tenant,
        &NewBenefitLink {
            programme_id: input.programme_id,
            output_ref: input.output_ref,
            capability_ref: input.capability_ref,
            operational_outcome: input.operational_outcome,
            benefit_id: input.benefit_id,
            strategic_objective: input.strategic_objective,
            kind,
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "benefit_link", record.id, "created").await?;
    Ok(HandlerOutput::created(BenefitLinkOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        output_ref: record.output_ref,
        capability_ref: record.capability_ref,
        operational_outcome: record.operational_outcome,
        benefit_id: record.benefit_id.to_string(),
        strategic_objective: record.strategic_objective,
        kind: record.kind,
        version: record.version,
    })
    .with_etag(etag_of(record.version)))
}

/// Edit a benefit profile; the merged measurement record is re-validated.
#[crate::action(
    name = "benefits.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitUpdateIn,
) -> Result<HandlerOutput<BenefitOut>, ActionError> {
    if let Some(status) = input.status.as_deref()
        && !matches!(
            status,
            "draft" | "active" | "realized" | "disbenefit" | "closed"
        )
    {
        return Err(invalid(
            "status",
            "unknown_status",
            "status must be draft, active, realized, disbenefit or closed",
        ));
    }
    let reference = match input.reference {
        Some(reference) => {
            let trimmed = reference.trim().to_owned();
            if trimmed.is_empty() {
                return Err(invalid("reference", "required", "a reference is required"));
            }
            Some(trimmed)
        }
        None => None,
    };
    let current = store::spine::get_benefit_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such benefit profile"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    let patch = store::spine::BenefitPatch {
        project_id: input.project_id,
        register_item_id: input.register_item_id,
        reference,
        description: trimmed(input.description),
        category: trimmed(input.category),
        objectives: input.objectives,
        observable_outcome: trimmed(input.observable_outcome),
        kpis: input.kpis,
        baseline: input.baseline,
        target: input.target,
        measurement_method: trimmed(input.measurement_method),
        financial_value: trimmed(input.financial_value),
        cost: input.cost,
        capabilities: input.capabilities,
        preconditions: input.preconditions,
        risks: input.risks,
        owner_job_id: input.owner_job_id,
        benefit_owner_job_id: input.benefit_owner_job_id,
        operational_area: trimmed(input.operational_area),
        status: input.status,
    };
    if patch.is_empty() && input.change_id.is_none() {
        return Err(invalid(
            "description",
            "invalid_value",
            "nothing to update: supply a field or a change_id",
        ));
    }
    let record = store::spine::update_benefit_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &patch,
        input.change_id,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "benefit_profile", record.id, "updated").await?;
    Ok(HandlerOutput::ok(benefit_out(&record)).with_etag(etag_of(record.version)))
}

/// `benefits.delete`'s approval target: what the gate authorises, computed from the input alone.
fn target_benefits_delete(input: &IdIn) -> Result<String, String> {
    Ok(format!("benefit/{}", input.id))
}

/// Remove a benefit profile; its links and transition cascade.
#[crate::action(
    name = "benefits.delete",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_benefits_delete",
)]
async fn benefits_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let current = store::spine::get_benefit_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such benefit profile"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    store::spine::delete_benefit_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "benefit_profile", input.id, "deleted").await?;
    Ok(HandlerOutput::no_content(()))
}

/// List a programme's benefits-map edges.
#[crate::action(
    name = "benefits.link_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_link_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitLinkListIn,
) -> Result<Page<BenefitLinkOut>, ActionError> {
    let records = store::spine::list_benefit_links_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(benefit_link_out).collect(),
        next_cursor: None,
    })
}

/// Record that one benefit depends on another; a cycle is refused in the same transaction.
#[crate::action(
    name = "benefits.dependency_add",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_dependency_add(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitDependencyIn,
) -> Result<HandlerOutput<BenefitDependencyOut>, ActionError> {
    let record = store::spine::insert_benefit_dependency_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.benefit_id,
        input.depends_on_id,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "benefit_dependency", record.id, "created").await?;
    Ok(HandlerOutput::created(benefit_dependency_out(&record)))
}

/// List a programme's benefit-on-benefit dependencies.
#[crate::action(
    name = "benefits.dependency_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_dependency_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitDependencyListIn,
) -> Result<Page<BenefitDependencyOut>, ActionError> {
    let records = store::spine::list_benefit_dependencies_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.benefit_id,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(benefit_dependency_out).collect(),
        next_cursor: None,
    })
}

/// `benefits.unlink`'s approval target: what the gate authorises, computed from the input alone.
fn target_benefits_unlink(input: &IdIn) -> Result<String, String> {
    Ok(format!("benefit/{}/unlink", input.id))
}

/// Remove one benefits-map edge.
#[crate::action(
    name = "benefits.unlink",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_benefits_unlink",
)]
async fn benefits_unlink(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let current = store::spine::get_benefit_link_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such benefits-map edge"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    store::spine::delete_benefit_link_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "benefit_link", input.id, "deleted").await?;
    Ok(HandlerOutput::no_content(()))
}

/// List a programme's benefit realization records.
#[crate::action(
    name = "benefits.transition_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_transition_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitTransitionListIn,
) -> Result<Page<BenefitTransitionOut>, ActionError> {
    let records = store::spine::list_transitions_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(benefit_transition_out).collect(),
        next_cursor: None,
    })
}

/// Create or correct a benefit's realization record.
#[crate::action(
    name = "benefits.transition_upsert",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_transition_upsert(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitTransitionUpsertIn,
) -> Result<HandlerOutput<BenefitTransitionOut>, ActionError> {
    let current = store::spine::get_transition_tx(&mut *tx, ctx.tenant, input.benefit_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    let expected = match &current {
        Some(current) => {
            let expected = require_precondition_with(
                &ctx,
                ctx.action,
                serde_json::json!({ "version": current.version }),
            )?;
            Some(i64::try_from(expected.get()).unwrap_or(i64::MAX))
        }
        None => None,
    };
    let record = store::spine::upsert_transition_tx(
        &mut *tx,
        ctx.tenant,
        input.benefit_id,
        expected,
        &TransitionPatch {
            baseline_measured_at: input.baseline_measured_at,
            readiness: input.readiness,
            enacted_at: input.enacted_at,
            post_measured_at: input.post_measured_at,
            retired_at: input.retired_at,
            evidence: input.evidence,
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(
        &mut *tx,
        &ctx,
        "benefit_transition",
        record.id,
        if current.is_some() {
            "updated"
        } else {
            "created"
        },
    )
    .await?;
    Ok(HandlerOutput::ok(benefit_transition_out(&record)).with_etag(etag_of(record.version)))
}

// ── the §10.4 named benefit verbs (#2331) ───────────────────────────────────────────────
//
// §10.4's benefits row names `benefits.baseline|transition|measure|close`. The family's
// implementation is `benefits.measure` (the baseline leg), `benefits.transition_upsert` (the
// realization record) and the profile's status writer; these three actions carry the spec's
// names over those one store paths — one measurement record, one realization record, one
// terminal transition.

/// `benefits.baseline` — the baseline leg of `benefits.measure`: one baseline reading with its
/// evidence, written through the one measurement insert and merged into the profile by
/// `record_measured_baseline_tx`. A baseline without evidence stays refused.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitBaselineIn {
    /// The benefit measured.
    pub benefit_id: Uuid,
    /// The tranche the reading is attributed to, if any.
    pub tranche_id: Option<Uuid>,
    /// The target this reading is compared with.
    pub target_value: Option<f64>,
    /// The value actually observed.
    pub actual_value: Option<f64>,
    /// The unit of the values.
    pub unit: Option<String>,
    /// How the reading was taken.
    pub method: Option<String>,
    /// When the reading was taken.
    pub measured_at: DateTime<Utc>,
    /// The evidence behind the reading; a baseline without it is refused.
    pub evidence: Option<Value>,
}

#[crate::action(
    name = "benefits.baseline",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_baseline(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitBaselineIn,
) -> Result<HandlerOutput<BenefitMeasurementOut>, ActionError> {
    benefits_measure(
        tx,
        ctx,
        BenefitMeasureIn {
            benefit_id: input.benefit_id,
            tranche_id: input.tranche_id,
            kind: "baseline".to_owned(),
            target_value: input.target_value,
            actual_value: input.actual_value,
            unit: input.unit,
            method: input.method,
            measured_at: input.measured_at,
            evidence: input.evidence,
        },
    )
    .await
}

/// `benefits.transition` — §10.4's name over `benefits.transition_upsert`'s realization record:
/// the same store validator, the same If-Match discipline, the same typed refusals.
#[crate::action(
    name = "benefits.transition",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_transition(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitTransitionUpsertIn,
) -> Result<HandlerOutput<BenefitTransitionOut>, ActionError> {
    benefits_transition_upsert(tx, ctx, input).await
}

/// `benefits.close` — the benefit's terminal success state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitCloseIn {
    /// The profile.
    pub id: Uuid,
}

/// Close a benefit profile (#2331): the end of measurement after the realization is proved.
///
/// An open transition is refused (close is never a cut across an in-flight change — the same
/// guard `benefits.retire` applies), a retired profile is refused (retirement is its own
/// terminal path), and a repeated close returns the same closed profile rather than a second
/// write. The If-Match is the profile's version, exactly the family's write discipline.
#[crate::action(
    name = "benefits.close",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitCloseIn,
) -> Result<HandlerOutput<BenefitOut>, ActionError> {
    let current = store::spine::get_benefit_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such benefit profile"))?;
    if current.status == "closed" {
        return Ok(HandlerOutput::ok(benefit_out(&current)).with_etag(etag_of(current.version)));
    }
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    let record = store::spine::close_benefit_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "benefit_profile", record.id, "closed").await?;
    Ok(HandlerOutput::ok(benefit_out(&record)).with_etag(etag_of(record.version)))
}

/// `benefits.retire`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitRetireIn {
    /// The profile.
    pub id: Uuid,
    /// Why it left the map. Required; retirement is never a delete.
    pub reason: String,
}

#[crate::action(
    name = "benefits.retire",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitRetireIn,
) -> Result<HandlerOutput<BenefitOut>, ActionError> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(invalid("reason", "required", "a retirement needs a reason"));
    }
    let current = store::spine::get_benefit_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such benefit profile"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    let record = store::spine::retire_benefit_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        reason,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "benefit_profile", record.id, "retired").await?;
    Ok(HandlerOutput::ok(benefit_out(&record)).with_etag(etag_of(record.version)))
}

/// `tranches.retire`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheRetireIn {
    /// The tranche.
    pub id: Uuid,
    /// Why it left the plan. Required; retirement is never a delete.
    pub reason: String,
}

#[crate::action(
    name = "tranches.retire",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tranches_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheRetireIn,
) -> Result<HandlerOutput<TrancheOut>, ActionError> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(invalid("reason", "required", "a retirement needs a reason"));
    }
    let current = store::spine::get_tranche_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such tranche"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    let record = store::spine::retire_tranche_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        reason,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_tranche", record.id, "retired").await?;
    Ok(HandlerOutput::ok(tranche_out(&record)).with_etag(etag_of(record.version)))
}

// ── the MSP benefit track: strategy, realization plan, report (conveyor#2276) ─────────────
//
// SPEC_V2 §8.3: the benefit profile is the measurement record, the benefits map is the
// `benefit_link` edges, and realization is the transition plus its readings. These three
// verbs read those existing rows and never write a realized claim.

/// `benefits.strategy` — a profile's place in the programme benefits map.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitStrategyIn {
    /// The benefit profile.
    pub benefit_id: Uuid,
}

/// One benefits-map edge as the strategy read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StrategyLinkOut {
    /// The edge.
    pub id: String,
    /// The output.
    pub output_ref: String,
    /// The capability.
    pub capability_ref: String,
    /// The operational outcome.
    pub operational_outcome: String,
    /// The strategic objective.
    pub strategic_objective: String,
    /// `benefit | disbenefit`.
    pub kind: String,
}

/// A profile's strategy with the programme rows it is mapped to.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitStrategyOut {
    /// The profile.
    pub benefit_id: String,
    /// The programme.
    pub programme_id: String,
    /// The reference.
    pub reference: String,
    /// The category.
    pub category: String,
    /// The objectives.
    pub objectives: Value,
    /// The observable outcome.
    pub observable_outcome: String,
    /// The status.
    pub status: String,
    /// The benefits-map edges that place this profile.
    pub links: Vec<StrategyLinkOut>,
}

#[crate::action(
    name = "benefits.strategy",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_strategy(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitStrategyIn,
) -> Result<BenefitStrategyOut, ActionError> {
    let profile = store::spine::get_benefit_tx(&mut *tx, ctx.tenant, input.benefit_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such benefit profile"))?;
    let links = store::spine::list_benefit_links_tx(&mut *tx, ctx.tenant, profile.programme_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .into_iter()
        .filter(|link| link.benefit_id == input.benefit_id)
        .map(|link| StrategyLinkOut {
            id: link.id.to_string(),
            output_ref: link.output_ref,
            capability_ref: link.capability_ref,
            operational_outcome: link.operational_outcome,
            strategic_objective: link.strategic_objective,
            kind: link.kind,
        })
        .collect();
    Ok(BenefitStrategyOut {
        benefit_id: profile.id.to_string(),
        programme_id: profile.programme_id.to_string(),
        reference: profile.reference,
        category: profile.category,
        objectives: profile.objectives,
        observable_outcome: profile.observable_outcome,
        status: profile.status,
        links,
    })
}

/// `benefits.realization_plan` — baseline and post target per transition. Naming both
/// `governed_asset_id` and `post_closure_owner` also records the plan's post-closure owner.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitRealizationPlanIn {
    /// The benefit profile.
    pub benefit_id: Uuid,
    /// The `benefits_realization_plan` governed asset to update with its post-closure owner.
    #[serde(default)]
    pub governed_asset_id: Option<Uuid>,
    /// The tenant job that continues measurement after programme closure.
    #[serde(default)]
    pub post_closure_owner: Option<Uuid>,
}

/// One realization record as the plan read carries it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RealizationTransitionOut {
    /// The transition row.
    pub id: String,
    /// `measured` when a baseline reading exists, else `missing`.
    pub baseline_state: String,
    /// The typed baseline value, when it was measured.
    pub baseline_value: Option<f64>,
    /// When the baseline was measured.
    pub baseline_measured_at: Option<DateTime<Utc>>,
    /// The post-transition value, when it was measured.
    pub post_value: Option<f64>,
    /// When the post-transition measurement was taken.
    pub post_measured_at: Option<DateTime<Utc>>,
    /// When the transition was enacted.
    pub enacted_at: Option<DateTime<Utc>>,
    /// When the legacy practice was retired.
    pub retired_at: Option<DateTime<Utc>>,
    /// The profile's target this transition is judged against.
    pub target: Option<Value>,
    /// The transition's evidence.
    pub evidence: Value,
    /// The If-Match version.
    pub version: i64,
}

/// A profile's realization plan.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitRealizationPlanOut {
    /// The profile.
    pub benefit_id: String,
    /// The reference.
    pub reference: String,
    /// The profile's target.
    pub target: Option<Value>,
    /// The transitions, with their measured values or the missing baseline named as such.
    pub transitions: Vec<RealizationTransitionOut>,
}

#[crate::action(
    name = "benefits.realization_plan",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_realization_plan(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitRealizationPlanIn,
) -> Result<BenefitRealizationPlanOut, ActionError> {
    let profile = store::spine::get_benefit_tx(&mut *tx, ctx.tenant, input.benefit_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such benefit profile"))?;
    match (input.governed_asset_id, input.post_closure_owner) {
        (Some(plan_id), Some(owner_job_id)) => {
            store::spine::set_realization_plan_post_closure_owner_tx(
                &mut *tx,
                ctx.tenant,
                plan_id,
                owner_job_id,
            )
            .await
            .map_err(|error| spine_error(error, ctx.action))?;
            emit_spine_event(&mut *tx, &ctx, "governed_asset", plan_id, "updated").await?;
        }
        (Some(_), None) => {
            return Err(invalid(
                "post_closure_owner",
                "required",
                "name the tenant job that continues measurement after closure",
            ));
        }
        (None, Some(_)) => {
            return Err(invalid(
                "governed_asset_id",
                "required",
                "name the benefits_realization_plan governed asset to update",
            ));
        }
        (None, None) => {}
    }
    let transitions = store::spine::get_transition_tx(&mut *tx, ctx.tenant, input.benefit_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .into_iter()
        .map(|record| {
            let measured = record.baseline_value.is_some() || record.baseline_measured_at.is_some();
            RealizationTransitionOut {
                id: record.id.to_string(),
                baseline_state: if measured { "measured" } else { "missing" }.to_owned(),
                baseline_value: record.baseline_value,
                baseline_measured_at: record.baseline_measured_at,
                post_value: record.post_value,
                post_measured_at: record.post_measured_at,
                enacted_at: record.enacted_at,
                retired_at: record.retired_at,
                target: profile.target.clone(),
                evidence: record.evidence,
                version: record.version,
            }
        })
        .collect();
    Ok(BenefitRealizationPlanOut {
        benefit_id: profile.id.to_string(),
        reference: profile.reference,
        target: profile.target,
        transitions,
    })
}

/// `benefits.report` — the programme's benefit realization, from measurements only.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitReportIn {
    /// The programme reported.
    pub programme_id: Uuid,
}

/// One benefit in the report.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitReportRowOut {
    /// The profile.
    pub benefit_id: String,
    /// The reference.
    pub reference: String,
    /// The profile's status.
    pub status: String,
    /// The planned value: the latest reading's target. Null when nothing was planned.
    pub planned: Option<f64>,
    /// The realized value: the post-transition reading's actual value, null unless realized.
    pub realized: Option<f64>,
    /// Whether a post measurement after enactment realizes the benefit.
    pub is_realized: bool,
    /// `unmeasured | realised | on_track | at_risk`, the one evaluation rule.
    pub evaluation: String,
}

/// The programme's benefit report.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BenefitReportOut {
    /// The programme.
    pub programme_id: String,
    /// Rows whose post-transition reading realizes the benefit.
    pub realized: i64,
    /// Rows carrying a measured target.
    pub planned: i64,
    /// One row per profile.
    pub benefits: Vec<BenefitReportRowOut>,
}

#[crate::action(
    name = "benefits.report",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benefits_report(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BenefitReportIn,
) -> Result<BenefitReportOut, ActionError> {
    let rows = store::metrics::benefit_rows_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| crate::metrics::metrics_error(error, ctx.action))?;
    let benefits: Vec<BenefitReportRowOut> = rows
        .into_iter()
        .map(|row| {
            let (_, evaluation) = crate::metrics::benefit_evaluation(&row);
            let is_realized = evaluation == "realised";
            BenefitReportRowOut {
                benefit_id: row.id.to_string(),
                reference: row.reference,
                status: row.status,
                planned: row.measurement_target,
                // A realized value is a measurement's actual value and nothing else; an
                // unmeasured benefit is never reported as realized (conveyor#2276 BEN.3).
                realized: if is_realized {
                    row.measurement_actual
                } else {
                    None
                },
                is_realized,
                evaluation,
            }
        })
        .collect();
    // The totals count MEASURED rows only: a profile with no reading neither planned nor
    // realized a value, whatever its prose target says.
    let realized = benefits.iter().filter(|row| row.is_realized).count() as i64;
    let planned = benefits.iter().filter(|row| row.planned.is_some()).count() as i64;
    Ok(BenefitReportOut {
        programme_id: input.programme_id.to_string(),
        realized,
        planned,
        benefits,
    })
}

// ── cadence and stakeholder views ───────────────────────────────────────────────────────

/// A cadence row as `cadences.*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceOut {
    /// The row id.
    pub id: String,
    /// The programme.
    pub programme_id: String,
    /// `pi | sprint | demo | retro | refinement | release`.
    pub kind: String,
    /// The period label.
    pub period: String,
    /// The ART (programme tranche) the cadence belongs to, when named.
    pub tranche_id: Option<String>,
    /// The timebox start.
    pub starts_on: Option<NaiveDate>,
    /// The timebox end.
    pub ends_on: Option<NaiveDate>,
    /// The state.
    pub state: String,
    /// Free-form metadata.
    pub meta: Value,
    /// The forum type this cadence instance materialises; `null` until bound.
    pub meeting_type_key: Option<String>,
    /// The If-Match version.
    pub version: i64,
}

fn cadence_out(record: &CadenceRecord) -> CadenceOut {
    CadenceOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        kind: record.kind.clone(),
        period: record.period.clone(),
        tranche_id: record.tranche_id.map(|id| id.to_string()),
        starts_on: record.starts_on,
        ends_on: record.ends_on,
        state: record.state.clone(),
        meta: record.meta.clone(),
        meeting_type_key: record.meeting_type_key.clone(),
        version: record.version,
    }
}

/// `cadences.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceCreateIn {
    /// The programme.
    pub programme_id: Uuid,
    /// `pi | sprint | demo | retro | refinement | release`.
    pub kind: String,
    /// The period label (e.g. `PI-2027.1`).
    pub period: String,
    /// The ART (programme tranche) the cadence belongs to; required for `pi`.
    #[serde(default)]
    pub tranche_id: Option<Uuid>,
    /// The timebox start; required for `pi`.
    #[serde(default)]
    pub starts_on: Option<NaiveDate>,
    /// The timebox end; required for `pi`.
    #[serde(default)]
    pub ends_on: Option<NaiveDate>,
    /// Free-form metadata.
    pub meta: Option<Value>,
    /// The forum type the cadence instance materialises.
    #[serde(default)]
    pub meeting_type_key: Option<String>,
}

/// `cadences.update`; `If-Match` is required.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceUpdateIn {
    /// The cadence row.
    pub id: Uuid,
    /// The period label.
    pub period: Option<String>,
    /// The state.
    pub state: Option<String>,
    /// The ART (programme tranche) the cadence belongs to.
    #[serde(default)]
    pub tranche_id: Option<Uuid>,
    /// The timebox start.
    #[serde(default)]
    pub starts_on: Option<NaiveDate>,
    /// The timebox end.
    #[serde(default)]
    pub ends_on: Option<NaiveDate>,
    /// Free-form metadata.
    pub meta: Option<Value>,
    /// The forum type the cadence instance materialises.
    #[serde(default)]
    pub meeting_type_key: Option<String>,
}

/// `cadences.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceListIn {
    /// The programme whose cadence rows are read.
    pub programme_id: Uuid,
}

/// A stakeholder profile as `stakeholders.*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StakeholderOut {
    /// The row id.
    pub id: String,
    /// The programme.
    pub programme_id: String,
    /// The project, if project-scoped.
    pub project_id: Option<String>,
    /// The name.
    pub name: String,
    /// Concerns.
    pub concerns: String,
    /// Sensitivities.
    pub sensitivities: String,
    /// Importance.
    pub importance: String,
    /// Influence.
    pub influence: String,
    /// Interest.
    pub interest: String,
    /// Exposure.
    pub exposure: String,
    /// Support level.
    pub support_level: String,
    /// Support trend.
    pub support_trend: String,
    /// Engagement target.
    pub engagement_target: String,
    /// Benefits distributed to the group.
    pub benefits: Value,
    /// Disbenefits distributed to the group.
    pub disbenefits: Value,
    /// The If-Match version.
    pub version: i64,
}

fn stakeholder_out(record: &StakeholderRecord) -> StakeholderOut {
    StakeholderOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        project_id: record.project_id.map(|id| id.to_string()),
        name: record.name.clone(),
        concerns: record.concerns.clone(),
        sensitivities: record.sensitivities.clone(),
        importance: record.importance.clone(),
        influence: record.influence.clone(),
        interest: record.interest.clone(),
        exposure: record.exposure.clone(),
        support_level: record.support_level.clone(),
        support_trend: record.support_trend.clone(),
        engagement_target: record.engagement_target.clone(),
        benefits: record.benefits.clone(),
        disbenefits: record.disbenefits.clone(),
        version: record.version,
    }
}

/// `stakeholders.profile_create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StakeholderCreateIn {
    /// The programme.
    pub programme_id: Uuid,
    /// The project, if project-scoped.
    pub project_id: Option<Uuid>,
    /// The name.
    pub name: String,
    /// Concerns.
    pub concerns: Option<String>,
    /// Sensitivities.
    pub sensitivities: Option<String>,
    /// Importance.
    pub importance: Option<String>,
    /// Influence.
    pub influence: Option<String>,
    /// Interest.
    pub interest: Option<String>,
    /// Exposure.
    pub exposure: Option<String>,
    /// Support level.
    pub support_level: Option<String>,
    /// Support trend.
    pub support_trend: Option<String>,
    /// Engagement target.
    pub engagement_target: Option<String>,
    /// Benefits distributed to the group.
    pub benefits: Option<Value>,
    /// Disbenefits distributed to the group.
    pub disbenefits: Option<Value>,
}

/// `stakeholders.profile_update`; `If-Match` is required.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StakeholderUpdateIn {
    /// The profile to edit.
    pub id: Uuid,
    /// The name.
    pub name: Option<String>,
    /// The new concerns.
    pub concerns: Option<String>,
    /// The new sensitivities.
    pub sensitivities: Option<String>,
    /// The new importance.
    pub importance: Option<String>,
    /// The new influence.
    pub influence: Option<String>,
    /// The new interest.
    pub interest: Option<String>,
    /// The new exposure.
    pub exposure: Option<String>,
    /// The new support level.
    pub support_level: Option<String>,
    /// The new support trend.
    pub support_trend: Option<String>,
    /// The new engagement target.
    pub engagement_target: Option<String>,
    /// The benefits distributed to the group.
    pub benefits: Option<Value>,
    /// The disbenefits distributed to the group.
    pub disbenefits: Option<Value>,
}

/// `stakeholders.profile_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StakeholderListIn {
    /// The programme whose profiles are read.
    pub programme_id: Uuid,
}

/// Validate an optional forum binding: blank is none, an unknown key is a 422.
async fn require_meeting_type_key(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    key: Option<String>,
) -> Result<Option<String>, ActionError> {
    let Some(key) = key
        .map(|key| key.trim().to_owned())
        .filter(|key| !key.is_empty())
    else {
        return Ok(None);
    };
    let exists = store::meetings::latest_meeting_type_tx(conn, tenant, &key)
        .await
        .map_err(|_| ActionError::internal())?
        .is_some();
    if !exists {
        return Err(invalid(
            "meeting_type_key",
            "unknown_meeting_type",
            format!("no active meeting type {key:?}"),
        ));
    }
    Ok(Some(key))
}

/// Create a cadence row.
#[crate::action(
    name = "cadences.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadenceCreateIn,
) -> Result<HandlerOutput<CadenceOut>, ActionError> {
    let kind = input.kind.trim().to_owned();
    if !matches!(
        kind.as_str(),
        "pi" | "sprint" | "demo" | "retro" | "refinement" | "release"
    ) {
        return Err(invalid(
            "kind",
            "unknown_kind",
            "kind must be pi, sprint, demo, retro, refinement or release",
        ));
    }
    let period = input.period.trim().to_owned();
    if period.is_empty() {
        return Err(invalid("period", "required", "a period label is required"));
    }
    // A PI is a timeboxed commitment inside an ART; the other kinds may carry neither.
    if kind == "pi" {
        if input.tranche_id.is_none() {
            return Err(invalid(
                "tranche_id",
                "required",
                "a PI belongs to a tranche (the ART)",
            ));
        }
        if input.starts_on.is_none() {
            return Err(invalid("starts_on", "required", "a PI carries a timebox"));
        }
        if input.ends_on.is_none() {
            return Err(invalid("ends_on", "required", "a PI carries a timebox"));
        }
    }
    if let Some(tranche_id) = input.tranche_id {
        store::safe_cadence::ensure_tranche_in_programme_tx(
            &mut *tx,
            ctx.tenant,
            input.programme_id,
            tranche_id,
        )
        .await
        .map_err(|error| crate::portfolio::safe_cadence_error(error, ctx.action))?;
    }
    if !store::safe_cadence::window_is_ordered(input.starts_on, input.ends_on) {
        return Err(invalid(
            "ends_on",
            "invalid_value",
            "ends_on is before starts_on",
        ));
    }
    let meeting_type_key =
        require_meeting_type_key(&mut *tx, ctx.tenant, input.meeting_type_key).await?;
    let meta = input.meta.unwrap_or_else(|| serde_json::json!({}));
    let record = store::spine::insert_cadence_tx(
        &mut *tx,
        ctx.tenant,
        &store::spine::NewCadenceRow {
            programme_id: input.programme_id,
            kind: &kind,
            period: &period,
            tranche_id: input.tranche_id,
            starts_on: input.starts_on,
            ends_on: input.ends_on,
            meta: &meta,
            meeting_type_key: meeting_type_key.as_deref(),
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_cadence", record.id, "created").await?;
    Ok(HandlerOutput::created(cadence_out(&record)).with_etag(etag_of(record.version)))
}

/// List a programme's cadence rows.
#[crate::action(
    name = "cadences.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadenceListIn,
) -> Result<Page<CadenceOut>, ActionError> {
    let records = store::spine::list_cadences_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    let mut items: Vec<CadenceOut> = records.iter().map(cadence_out).collect();
    // SPEC_V2 §5.1: the cadence read path resolves the project's effective configuration from
    // its programme's `shared_config` and the project overrides; a non-empty resolved document
    // is returned on the cadence row rather than either raw document.
    if let Some(project_id) =
        store::portfolio::first_project_of_programme_tx(&mut *tx, ctx.tenant, input.programme_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "cadences.list: resolve the programme's project");
                ActionError::internal()
            })?
        && let Some(effective) =
            store::portfolio::cadence_effective_config_tx(&mut *tx, ctx.tenant, project_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "cadences.list: resolve the effective cadence config");
                    ActionError::internal()
                })?
    {
        let non_empty = effective
            .get("values")
            .and_then(Value::as_object)
            .is_some_and(|values| !values.is_empty())
            || effective
                .get("locked")
                .and_then(Value::as_array)
                .is_some_and(|locked| !locked.is_empty());
        if non_empty {
            for item in &mut items {
                if let Value::Object(map) = &mut item.meta {
                    map.insert("effective_config".to_owned(), effective.clone());
                }
            }
        }
    }
    Ok(Page {
        items,
        next_cursor: None,
    })
}

/// Edit a cadence row.
#[crate::action(
    name = "cadences.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadenceUpdateIn,
) -> Result<HandlerOutput<CadenceOut>, ActionError> {
    let current = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    // A retro closes through `retros.close`, which writes each finding's lesson and refuses a
    // finding with no lesson content. An edit that sets `closed` directly would bypass that gate.
    if current.kind == "retro" && input.state.as_deref() == Some("closed") {
        return Err(invalid(
            "state",
            "retro_close_required",
            "a retro closes through retros.close, which writes every finding's lesson",
        ));
    }
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    let period = match input.period {
        Some(period) => {
            let trimmed = period.trim().to_owned();
            if trimmed.is_empty() {
                return Err(invalid("period", "required", "a period label is required"));
            }
            Some(trimmed)
        }
        None => None,
    };
    if let Some(tranche_id) = input.tranche_id {
        store::safe_cadence::ensure_tranche_in_programme_tx(
            &mut *tx,
            ctx.tenant,
            current.programme_id,
            tranche_id,
        )
        .await
        .map_err(|error| crate::portfolio::safe_cadence_error(error, ctx.action))?;
    }
    let effective_start = input.starts_on.or(current.starts_on);
    let effective_end = input.ends_on.or(current.ends_on);
    if !store::safe_cadence::window_is_ordered(effective_start, effective_end) {
        return Err(invalid(
            "ends_on",
            "invalid_value",
            "ends_on is before starts_on",
        ));
    }
    let meeting_type_key =
        require_meeting_type_key(&mut *tx, ctx.tenant, input.meeting_type_key).await?;
    let record = store::spine::update_cadence_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &CadencePatch {
            period,
            state: input.state,
            tranche_id: input.tranche_id,
            starts_on: input.starts_on,
            ends_on: input.ends_on,
            meta: input.meta,
            meeting_type_key,
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_cadence", record.id, "updated").await?;
    Ok(HandlerOutput::ok(cadence_out(&record)).with_etag(etag_of(record.version)))
}

/// `cadences.approve_plan` — the gate that stands between a PI plan and its cards.
///
/// `decision` absent opens (or returns) the plan's pending `approval`; `approve`/`reject`
/// records a person's decision, or a `rule` acting under the owner's published delegation
/// (`delegation_ref`). Nothing materialises until the gate carries such an approve, so the
/// unattended cadence tick cannot commit an unapproved plan.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceApprovePlanIn {
    /// The PI cadence whose materialisation is gated.
    pub cadence_id: Uuid,
    /// `approve` or `reject`. Absent opens the gate and leaves it pending.
    pub decision: Option<String>,
    /// The note the deciding person records on the gate.
    pub note: Option<String>,
    /// The published decision document that delegates this act. When present the decision is
    /// recorded as a `rule` under the owner's delegation (R1), not as a human's.
    pub delegation_ref: Option<Uuid>,
}

/// A PI plan's gate as `cadences.approve_plan` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadencePlanApprovalOut {
    /// The cadence the gate belongs to.
    pub cadence_id: String,
    /// The approval row.
    pub approval_id: String,
    /// `pending | approved | rejected`.
    pub status: String,
    /// The decision this call recorded; absent when the call only opened the gate.
    pub decision: Option<String>,
    /// The cadence state after the call (`awaiting_approval` or `rejected`).
    pub state: String,
    /// The approval's If-Match version.
    pub version: i64,
}

fn plan_approval_out(
    cadence_id: Uuid,
    approval: &conveyor_domain::Approval,
    decision: Option<&str>,
    state: &str,
) -> CadencePlanApprovalOut {
    CadencePlanApprovalOut {
        cadence_id: cadence_id.to_string(),
        approval_id: approval.id.to_string(),
        status: approval.status.as_str().to_owned(),
        decision: decision.map(str::to_owned),
        state: state.to_owned(),
        version: i64::try_from(approval.version.get()).unwrap_or(i64::MAX),
    }
}

/// Open, approve or reject a PI plan's gate.
#[crate::action(
    name = "cadences.approve_plan",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_approve_plan(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadenceApprovePlanIn,
) -> Result<HandlerOutput<CadencePlanApprovalOut>, ActionError> {
    let current = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    if current.kind != "pi" {
        return Err(invalid(
            "cadence_id",
            "cadence_wrong_kind",
            format!(
                "the cadence is {}; a plan approval needs a pi cadence",
                current.kind
            ),
        ));
    }
    if current.state == "materialised" {
        return Err(ActionError::new(
            409,
            "plan_already_materialised",
            "the plan's cards are already drafted; approval is closed",
        ));
    }
    let requested = match input.decision.as_deref().map(str::trim) {
        None | Some("") => None,
        Some("approve") => Some(DecisionKind::Approve),
        Some("reject") => Some(DecisionKind::Reject),
        Some(other) => {
            return Err(invalid(
                "decision",
                "invalid_value",
                format!("{other:?} is not approve or reject"),
            ));
        }
    };
    let Some(kind) = requested else {
        // Opening the gate is a request, never an approval. The cadence is marked waiting so
        // the console and the worker read one state; an existing pending gate is reused, so a
        // retry stacks no second gate.
        if store::spine::pi_plan_human_approval_tx(&mut *tx, ctx.tenant, input.cadence_id)
            .await
            .map_err(|error| spine_error(error, ctx.action))?
            .is_some()
        {
            return Err(ActionError::new(
                409,
                "plan_already_approved",
                "a person already approved this plan; there is nothing left to request",
            ));
        }
        let approval = store::spine::open_pi_plan_approval_tx(
            &mut *tx,
            ctx.tenant,
            input.cadence_id,
            Some(ctx.actor_id),
        )
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
        store::spine::set_pi_cadence_approval_state_tx(
            &mut *tx,
            ctx.tenant,
            input.cadence_id,
            store::spine::CADENCE_AWAITING_APPROVAL,
        )
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
        emit_spine_event(
            &mut *tx,
            &ctx,
            "programme_cadence",
            input.cadence_id,
            "updated",
        )
        .await?;
        return Ok(HandlerOutput::ok(plan_approval_out(
            input.cadence_id,
            &approval,
            None,
            store::spine::CADENCE_AWAITING_APPROVAL,
        )));
    };
    // A decision is a person's act, or a rule acting under the owner's published delegation
    // (R1). A machine identity with no delegation is refused; a delegated rule is validated
    // against an active, published `category='decision'` output owned by P0.
    let delegation_ref = input.delegation_ref;
    if delegation_ref.is_none() && (ctx.actor_kind != "user" || ctx.channel.is_some()) {
        return Err(ActionError::new(
            403,
            "human_only",
            "a PI plan is approved by a person or a rule under a published delegation; a machine identity cannot decide it",
        ));
    }
    if let Some(reference) = delegation_ref {
        crate::programme::assert_delegation_ref(&mut *tx, ctx.tenant, reference).await?;
    }
    let existing = match kind {
        // Unreachable for rework/delegate: this action's parser constructs only approve and
        // reject. The arms keep the vocabulary exhaustive; a delegation counts as an approval.
        DecisionKind::Approve | DecisionKind::Delegate => {
            store::spine::pi_plan_human_approval_tx(&mut *tx, ctx.tenant, input.cadence_id)
                .await
                .map_err(|error| spine_error(error, ctx.action))?
        }
        DecisionKind::Reject | DecisionKind::Rework => None,
    };
    if let Some(existing) = existing {
        let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, existing)
            .await
            .map_err(|error| plan_approval_error(error, ctx.action))?
            .ok_or_else(ActionError::internal)?;
        return Ok(HandlerOutput::ok(plan_approval_out(
            input.cadence_id,
            &record.approval,
            Some("approve"),
            &current.state,
        )));
    }
    let approval =
        store::spine::open_pi_plan_approval_tx(&mut *tx, ctx.tenant, input.cadence_id, None)
            .await
            .map_err(|error| spine_error(error, ctx.action))?;
    let (decided_by_kind, via) = match delegation_ref {
        Some(reference) => (
            DeciderKind::Rule,
            serde_json::json!({
                "channel": "internal",
                "delegation_ref": reference.to_string()
            }),
        ),
        None => {
            let mut via = serde_json::json!({
                "channel": ctx.surface.as_ref().map(|c| c.kind()).unwrap_or("web")
            });
            if let Some(sender) = ctx.surface.as_ref().and_then(|c| c.sender_ref()) {
                via["sender_ref"] = serde_json::Value::String(sender.to_owned());
            }
            (DeciderKind::Human, via)
        }
    };
    let decision = Decision {
        approver_id: ctx.actor_id,
        kind,
        note: input.note.unwrap_or_default(),
        decided_by_kind,
        via: Some(via),
        item_decisions: None,
    };
    let decided =
        store::approval::record_decision_tx(&mut *tx, ctx.tenant, approval.id, &decision, false)
            .await
            .map_err(|error| plan_approval_error(error, ctx.action))?;
    let state = match kind {
        DecisionKind::Approve | DecisionKind::Delegate => store::spine::CADENCE_AWAITING_APPROVAL,
        DecisionKind::Reject | DecisionKind::Rework => store::spine::CADENCE_REJECTED,
    };
    store::spine::set_pi_cadence_approval_state_tx(&mut *tx, ctx.tenant, input.cadence_id, state)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(
        &mut *tx,
        &ctx,
        "programme_cadence",
        input.cadence_id,
        "updated",
    )
    .await?;
    let recorded = match kind {
        DecisionKind::Approve | DecisionKind::Delegate => "approve",
        DecisionKind::Reject | DecisionKind::Rework => "reject",
    };
    Ok(HandlerOutput::ok(plan_approval_out(
        input.cadence_id,
        &decided,
        Some(recorded),
        state,
    )))
}

/// `cadences.materialise` — schedule the meeting the cadence row names, once.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceMaterialiseIn {
    /// The cadence row.
    pub id: Uuid,
    /// The lane the meeting card is placed in.
    pub list_id: Uuid,
    /// The board; derived from the list when omitted.
    #[serde(default)]
    pub board_id: Option<Uuid>,
}

#[crate::action(
    name = "cadences.materialise",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_materialise(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadenceMaterialiseIn,
) -> Result<HandlerOutput<crate::meetings::MeetingOut>, ActionError> {
    let cadence = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    let meeting = store::meetings::materialise_cadence_tx(
        &mut *tx,
        ctx.tenant,
        store::meetings::MeetingActor {
            id: ctx.actor_id,
            role: ctx.role.as_str(),
        },
        &cadence,
        input.list_id,
        input.board_id,
    )
    .await
    .map_err(|error| crate::meetings::meeting_error(error, ctx.action))?;
    Ok(HandlerOutput::created(meeting.into()))
}

// ── the cadence cycle: plan, demo, retro, refine (conveyor#2276, ADR 0030 §3) ─────────────

/// `cadences.plan` — run the PI plan a person approved.
///
/// The plan itself is a person's decision: `cadences.approve_plan` opens and decides the gate,
/// and `materialise_pi_tx` refuses to draft anything without that human approve. This verb is
/// the API the unattended tick lacked: it selects the programme's standing backlog by WSJF,
/// drafts the cards and records `wbs_node.planned_cadence_id` on each selected item, so a later
/// PI never re-selects it (SPEC_V2 §8.3; conveyor#2090 LIFE.12). A second call on a materialised
/// cadence drafts nothing and returns an empty plan.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadencePlanIn {
    /// The PI cadence whose plan is executed.
    pub cadence_id: Uuid,
}

/// What a PI plan did.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadencePlanOut {
    /// The cadence.
    pub cadence_id: String,
    /// The cards the plan drafted, in WSJF order.
    pub card_ids: Vec<String>,
    /// The backlog rows the WIP bound left untouched.
    pub backlog_left: i64,
    /// The cadence state after the call.
    pub state: String,
}

#[crate::action(
    name = "cadences.plan",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_plan(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadencePlanIn,
) -> Result<HandlerOutput<CadencePlanOut>, ActionError> {
    let cadence = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    if cadence.kind != "pi" {
        return Err(invalid(
            "cadence_id",
            "cadence_wrong_kind",
            format!(
                "the cadence is {}; a PI plan needs a pi cadence",
                cadence.kind
            ),
        ));
    }
    let drafted = store::spine::materialise_pi_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    // #2609: each project whose backlog card was drafted is a handoff point for the one
    // project-start seam — a pending start begins once when its content is ready, or records the
    // named pending prerequisite on the project. UF8.1: a drafted project's handoff refused by a
    // start gate (4xx, e.g. `409 blocked_by`) does not roll the plan back; record the refusal as
    // that project's pending start and continue over the remaining projects. A 5xx fault still
    // surfaces and rolls the plan back.
    for project_id in &drafted.projects {
        match crate::board::projects::start_project_for_handoff_tx(
            &mut *tx,
            ctx.clone(),
            *project_id,
        )
        .await
        {
            Ok(_) => {}
            Err(error) if (400..500).contains(&error.status) => {
                let reason = error.code;
                let detail = error.detail;
                store::project::set_project_start_meta_tx(
                    &mut *tx,
                    ctx.tenant,
                    *project_id,
                    serde_json::json!({
                        "start_state": "pending",
                        "start_reason": reason,
                        "start_detail": detail,
                    }),
                    false,
                )
                .await
                .map_err(|error| store_error(error, "cadences.plan"))?;
                tracing::info!(
                    project_id = %project_id,
                    reason = %reason,
                    "cadences.plan: the project's start handoff was refused; recorded a pending \
                     start"
                );
            }
            Err(error) => return Err(error),
        }
    }
    let record = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(ActionError::internal)?;
    if !drafted.cards.is_empty() {
        emit_spine_event(
            &mut *tx,
            &ctx,
            "programme_cadence",
            input.cadence_id,
            "planned",
        )
        .await?;
    }
    Ok(HandlerOutput::ok(CadencePlanOut {
        cadence_id: record.id.to_string(),
        card_ids: drafted.cards.iter().map(Uuid::to_string).collect(),
        backlog_left: drafted.backlog_left,
        state: record.state.clone(),
    }))
}

/// `cadences.demo` — exhibit a deliverable's evidence at a demo.
///
/// ADR 0030 §4 makes the designed approval row the demo record: exactly one `cadences.demo`
/// approval names the cadence and the deliverable, carrying the evidence copied from the
/// accepted item. A repeat returns the row already recorded instead of raising a second one,
/// and a deliverable that is not accepted or carries no typed evidence is refused
/// (conveyor#2276 CAD.2).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceDemoIn {
    /// The demo cadence.
    pub cadence_id: Uuid,
    /// The accepted deliverable exhibited.
    pub deliverable_id: Uuid,
}

/// The one demo record for a (cadence, deliverable) pair.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceDemoOut {
    /// The approval row that is the record.
    pub approval_id: String,
    /// The deliverable credited.
    pub deliverable_id: String,
    /// The demo cadence.
    pub cadence_id: String,
    /// The deliverable's evidence, copied onto the record.
    pub evidence: Value,
    /// `pending | approved | rejected`.
    pub status: String,
    /// When the record was raised.
    pub recorded_at: DateTime<Utc>,
    /// The If-Match version.
    pub version: i64,
}

fn demo_record_out(record: &store::approval::ApprovalRecord) -> CadenceDemoOut {
    CadenceDemoOut {
        approval_id: record.approval.id.to_string(),
        deliverable_id: record
            .meta
            .get("deliverable_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        cadence_id: record
            .meta
            .get("cadence_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        evidence: record.meta.get("evidence").cloned().unwrap_or(Value::Null),
        status: record.approval.status.as_str().to_owned(),
        recorded_at: record.created_at,
        version: i64::try_from(record.approval.version.get()).unwrap_or(i64::MAX),
    }
}

#[crate::action(
    name = "cadences.demo",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_demo(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadenceDemoIn,
) -> Result<HandlerOutput<CadenceDemoOut>, ActionError> {
    let (out, created) =
        demo_record_tx(&mut *tx, &ctx, input.cadence_id, input.deliverable_id).await?;
    Ok(if created {
        HandlerOutput::created(out.clone()).with_etag(etag_of(out.version))
    } else {
        HandlerOutput::ok(out.clone()).with_etag(etag_of(out.version))
    })
}

/// Record the demo record for one (cadence, deliverable) pair, or return the one already
/// recorded. Both `cadences.demo` (the cycle verb) and `cadences.credit_demo` (the superseded
/// credit name, kept as a projection of the same record) traverse this one writer
/// (ADR 0030 §4; conveyor#2276 CAD.2/CAD.5).
async fn demo_record_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    cadence_id: Uuid,
    deliverable_id: Uuid,
) -> Result<(CadenceDemoOut, bool), ActionError> {
    let (record, created) = store::spine::credit_demo_record_tx(
        &mut *tx,
        ctx.tenant,
        cadence_id,
        deliverable_id,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    if created {
        emit_spine_event(&mut *tx, ctx, "approval", record.approval.id, "created").await?;
    }
    Ok((demo_record_out(&record), created))
}

/// `cadences.retro` — turn a retro's findings into their evidenced lessons.
///
/// The findings and their lessons are one record: each finding carries its key, its statement
/// and the evidence refs behind it, and the retro closes only when every finding has its lesson
/// (`close_retro_tx` is the one writer). A finding with no key, no statement or no evidence is
/// refused before anything is written, so a retro cannot close over an empty lesson set
/// (conveyor#2276 CAD.3).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceRetroIn {
    /// The retro cadence.
    pub cadence_id: Uuid,
    /// The findings: one object per finding, each carrying `key`, `statement` and `evidence`,
    /// and optionally the systemic `kata` block the close turns into a candidate.
    pub findings: Value,
}

/// What a retro recorded.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceRetroOut {
    /// The cadence.
    pub cadence_id: String,
    /// The cadence state after the call.
    pub state: String,
    /// One lesson per finding, as the programme memory holds it.
    pub lessons: Vec<LessonOut>,
}

#[crate::action(
    name = "cadences.retro",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_retro(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadenceRetroIn,
) -> Result<HandlerOutput<CadenceRetroOut>, ActionError> {
    let cadence = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    if cadence.kind != "retro" {
        return Err(invalid(
            "cadence_id",
            "cadence_wrong_kind",
            format!(
                "the cadence is {}; a retro needs a retro cadence",
                cadence.kind
            ),
        ));
    }
    let findings = input.findings.as_array().ok_or_else(|| {
        invalid(
            "findings",
            "array_required",
            "findings must be an array of finding objects",
        )
    })?;
    if findings.is_empty() {
        return Err(invalid(
            "findings",
            "required",
            "a retro needs at least one finding",
        ));
    }
    for finding in findings {
        let key = finding
            .get("key")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        let statement = finding
            .get("statement")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        let evidenced = finding
            .get("evidence")
            .and_then(Value::as_array)
            .is_some_and(|refs| !refs.is_empty());
        if key.is_empty() || statement.is_empty() || !evidenced {
            return Err(invalid(
                "findings",
                "finding_incomplete",
                format!(
                    "the retro finding {key:?} needs a key, a statement and at least one evidence ref"
                ),
            ));
        }
    }
    // The store's one path: the findings land on the retro card, and the close writes each
    // finding's lesson (skipping one already recorded) in the same transaction.
    store::spine::open_retro_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    store::spine::record_retro_findings_tx(&mut *tx, ctx.tenant, input.cadence_id, &input.findings)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    store::spine::close_retro_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    let record = if cadence.state == "closed" {
        cadence
    } else {
        let patch = store::spine::CadencePatch {
            period: None,
            state: Some("closed".to_owned()),
            tranche_id: None,
            starts_on: None,
            ends_on: None,
            meta: None,
            meeting_type_key: None,
        };
        store::spine::update_cadence_tx(
            &mut *tx,
            ctx.tenant,
            input.cadence_id,
            cadence.version,
            &patch,
        )
        .await
        .map_err(|error| spine_error(error, ctx.action))?
    };
    let lessons: Vec<LessonOut> =
        store::spine::list_lessons_tx(&mut *tx, ctx.tenant, record.programme_id)
            .await
            .map_err(|error| spine_error(error, ctx.action))?
            .iter()
            .filter(|lesson| lesson.cadence_id == Some(input.cadence_id))
            .map(lesson_out)
            .collect();
    emit_spine_event(
        &mut *tx,
        &ctx,
        "programme_cadence",
        input.cadence_id,
        "retro_recorded",
    )
    .await?;
    Ok(HandlerOutput::ok(CadenceRetroOut {
        cadence_id: record.id.to_string(),
        state: record.state.clone(),
        lessons,
    }))
}

/// `cadences.refine` — re-score backlog items at refinement.
///
/// The score is never stored as the item's score: `WbsOut::wsjf` is recomputed from the four
/// inputs on every read (D-T1-4). What a refinement records is the audit — each recomputation
/// appends to the item's `meta.wsjf_history`, so the prior score remains recorded rather than
/// being overwritten in place (conveyor#2276 CAD.4). An item outside the cadence's programme is
/// refused instead of silently re-scored.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceRefineIn {
    /// The refinement cadence.
    pub cadence_id: Uuid,
    /// The backlog items to re-score.
    pub item_ids: Vec<Uuid>,
}

/// One re-scored item.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RefinedItemOut {
    /// The WBS node.
    pub wbs_node_id: String,
    /// The score recomputed from the item's stored inputs.
    pub score: f64,
    /// The score the previous refinement recorded, when there was one.
    pub prior_score: Option<f64>,
}

/// What a refinement re-scored.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CadenceRefineOut {
    /// The cadence.
    pub cadence_id: String,
    /// The re-scored items.
    pub items: Vec<RefinedItemOut>,
}

#[crate::action(
    name = "cadences.refine",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_refine(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CadenceRefineIn,
) -> Result<HandlerOutput<CadenceRefineOut>, ActionError> {
    let cadence = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    if cadence.kind != "refinement" {
        return Err(invalid(
            "cadence_id",
            "cadence_wrong_kind",
            format!(
                "the cadence is {}; a refinement needs a refinement cadence",
                cadence.kind
            ),
        ));
    }
    if input.item_ids.is_empty() {
        return Err(invalid(
            "item_ids",
            "required",
            "a refinement names at least one backlog item",
        ));
    }
    // The action and the worker tick share ONE implementation (`refine_cadence_tx`): it
    // re-scores the programme backlog with WSJF history, flags stale/unscorable rows and
    // materialises the refinement cadence.
    let outcome =
        store::spine::refine_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id, &input.item_ids)
            .await
            .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(
        &mut *tx,
        &ctx,
        "programme_cadence",
        input.cadence_id,
        "refined",
    )
    .await?;
    Ok(HandlerOutput::ok(CadenceRefineOut {
        cadence_id: cadence.id.to_string(),
        items: outcome
            .items
            .into_iter()
            .map(|item| RefinedItemOut {
                wbs_node_id: item.wbs_node_id.to_string(),
                score: item.score,
                prior_score: item.prior_score,
            })
            .collect(),
    }))
}

/// `cadences.delete`'s approval target: what the gate authorises, computed from the input alone.
fn target_cadences_delete(input: &IdIn) -> Result<String, String> {
    Ok(format!("cadence/{}", input.id))
}

/// Remove a cadence row.
#[crate::action(
    name = "cadences.delete",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_cadences_delete",
)]
async fn cadences_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let current = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    store::spine::delete_cadence_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "programme_cadence", input.id, "deleted").await?;
    Ok(HandlerOutput::no_content(()))
}

// ── demo credits and lessons ────────────────────────────────────────────────────────────

/// A demo credit as `cadences.credit_*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DemoCreditOut {
    /// The credit id.
    pub id: String,
    /// The demo cadence the credit was recorded at.
    pub cadence_id: String,
    /// The accepted deliverable the credit names.
    pub deliverable_id: String,
    /// The deliverable's evidence, copied when the credit was recorded.
    pub evidence: Value,
    /// When the credit was recorded.
    pub credited_at: DateTime<Utc>,
    /// The If-Match version.
    pub version: i64,
}

fn demo_credit_out(record: &CadenceDemoOut) -> DemoCreditOut {
    DemoCreditOut {
        id: record.approval_id.clone(),
        cadence_id: record.cadence_id.clone(),
        deliverable_id: record.deliverable_id.clone(),
        evidence: record.evidence.clone(),
        credited_at: record.recorded_at,
        version: record.version,
    }
}

/// `cadences.credit_demo`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CreditDemoIn {
    /// The demo cadence.
    pub cadence_id: Uuid,
    /// The completed deliverable.
    pub deliverable_id: Uuid,
}

/// `cadences.credit_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CreditListIn {
    /// The demo cadence whose credits are read.
    pub cadence_id: Uuid,
}

/// Record a demo credit; a repeat returns the credit already recorded.
///
/// The credit IS the demo record: the designed approval row at gate `cadences.demo`
/// (ADR 0030 §4). The superseded `programme_demo_credit` writer is no longer the path, so the
/// verb is kept as a projection of the row rather than a second record (conveyor#2276 CAD.5).
#[crate::action(
    name = "cadences.credit_demo",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_credit_demo(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CreditDemoIn,
) -> Result<HandlerOutput<DemoCreditOut>, ActionError> {
    let (record, created) =
        demo_record_tx(&mut *tx, &ctx, input.cadence_id, input.deliverable_id).await?;
    let out = demo_credit_out(&record);
    Ok(if created {
        HandlerOutput::created(out.clone()).with_etag(etag_of(out.version))
    } else {
        HandlerOutput::ok(out.clone()).with_etag(etag_of(out.version))
    })
}

/// List a demo cadence's credits.
#[crate::action(
    name = "cadences.credit_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cadences_credit_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CreditListIn,
) -> Result<Page<DemoCreditOut>, ActionError> {
    let records = store::approval::list_demo_approvals_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| plan_approval_error(error, ctx.action))?;
    Ok(Page {
        items: records
            .iter()
            .map(demo_record_out)
            .map(|record| demo_credit_out(&record))
            .collect(),
        next_cursor: None,
    })
}

/// The findings the coach gathered on a retro.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RetroFindingsIn {
    /// The retro cadence.
    pub cadence_id: Uuid,
    /// The findings: one object per finding, each carrying its `key`.
    pub findings: Value,
}

/// Close a retro.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RetroCloseIn {
    /// The retro cadence.
    pub cadence_id: Uuid,
}

/// Record a retro's findings on its coach card.
///
/// The retro was openable only by the worker's tick and closeable only by a store call: the
/// inspect-and-adapt step had no API. The findings live on the retro card, and closing checks
/// one lesson per finding key, so a retro cannot be closed over an empty lesson set.
#[crate::action(
    name = "retros.record_findings",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn retros_record_findings(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RetroFindingsIn,
) -> Result<HandlerOutput<CadenceOut>, ActionError> {
    let cadence = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    if cadence.kind != "retro" {
        return Err(invalid(
            "cadence_id",
            "cadence_wrong_kind",
            "the findings need a retro cadence",
        ));
    }
    // Recording findings opens the retro's one coach card first: the row is the retro's own
    // record, and a caller with a cadence but no tick yet should not have to know about the card.
    store::spine::open_retro_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    store::spine::record_retro_findings_tx(&mut *tx, ctx.tenant, input.cadence_id, &input.findings)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(
        &mut *tx,
        &ctx,
        "programme_cadence",
        input.cadence_id,
        "findings_recorded",
    )
    .await?;
    let record = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(ActionError::internal)?;
    Ok(HandlerOutput::ok(cadence_out(&record)).with_etag(etag_of(record.version)))
}

/// Close a retro once every recorded finding has its lesson.
#[crate::action(
    name = "retros.close",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn retros_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RetroCloseIn,
) -> Result<HandlerOutput<CadenceOut>, ActionError> {
    let cadence = store::spine::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    if cadence.kind != "retro" {
        return Err(invalid(
            "cadence_id",
            "cadence_wrong_kind",
            "a retro close needs a retro cadence",
        ));
    }
    store::spine::close_retro_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    let patch = store::spine::CadencePatch {
        period: None,
        state: Some("closed".to_owned()),
        tranche_id: None,
        starts_on: None,
        ends_on: None,
        meta: None,
        meeting_type_key: None,
    };
    let record = store::spine::update_cadence_tx(
        &mut *tx,
        ctx.tenant,
        input.cadence_id,
        cadence.version,
        &patch,
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(
        &mut *tx,
        &ctx,
        "programme_cadence",
        input.cadence_id,
        "closed",
    )
    .await?;
    Ok(HandlerOutput::ok(cadence_out(&record)).with_etag(etag_of(record.version)))
}

/// A lesson as `lessons.*` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LessonOut {
    /// The row id.
    pub id: String,
    /// The programme whose memory holds the lesson.
    pub programme_id: String,
    /// The retro cadence the finding came from, when known.
    pub cadence_id: Option<String>,
    /// The finding's key within the retro.
    pub finding_key: String,
    /// The lesson itself.
    pub statement: String,
    /// The evidence refs behind the lesson.
    pub evidence: Value,
    /// How many of the refs are independent.
    pub independent_count: i32,
    /// `proposed | reviewed | promoted | rejected`.
    pub state: String,
    /// Where the lesson came from.
    pub source: String,
    /// Free-form metadata.
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last write.
    pub updated_at: DateTime<Utc>,
}

fn lesson_out(record: &LessonRecord) -> LessonOut {
    LessonOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        cadence_id: record.cadence_id.map(|id| id.to_string()),
        finding_key: record.finding_key.clone(),
        statement: record.statement.clone(),
        evidence: record.evidence.clone(),
        independent_count: record.independent_count,
        state: record.state.clone(),
        source: record.source.clone(),
        meta: record.meta.clone(),
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// `programme_lessons.propose` — the programme's lessons-learned register.
///
/// SPEC_V2 §D36's organisational memory keeps the `lessons.*` names (T8): a lesson there must
/// cite resolvable, independent evidence and pass a person's review. This family is the MSP
/// register a retro closes over — the same `lesson` table, scoped to a programme and a finding,
/// with the evidence refs stored as the caller gives them.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LessonProposeIn {
    /// The programme whose memory receives the lesson.
    pub programme_id: Uuid,
    /// The retro cadence the finding came from, when known.
    pub cadence_id: Option<Uuid>,
    /// The finding's key within the retro.
    pub finding_key: String,
    /// The lesson itself.
    pub statement: String,
    /// The evidence refs behind the lesson.
    pub evidence: Value,
    /// Free-form metadata (the kata marker a retro lesson carries, §9.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `programme_lessons.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LessonListIn {
    /// The programme whose lessons are read.
    pub programme_id: Uuid,
}

/// Propose a lesson for a retro finding.
#[crate::action(
    name = "programme_lessons.propose",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lessons_propose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LessonProposeIn,
) -> Result<HandlerOutput<LessonOut>, ActionError> {
    let statement = input.statement.trim().to_owned();
    if statement.is_empty() {
        return Err(invalid(
            "statement",
            "required",
            "a lesson needs a statement",
        ));
    }
    if !input.evidence.is_array() {
        return Err(invalid(
            "evidence",
            "array_required",
            "evidence must be an array of refs",
        ));
    }
    if let Some(cadence_id) = input.cadence_id {
        store::spine::get_cadence_tx(&mut *tx, ctx.tenant, cadence_id)
            .await
            .map_err(|error| spine_error(error, ctx.action))?
            .ok_or_else(|| ActionError::resource_not_found("such cadence row"))?;
    }
    let id = store::spine::propose_lesson_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.cadence_id,
        input.finding_key.trim(),
        &statement,
        &input.evidence,
        &input.meta.unwrap_or_else(|| serde_json::json!({})),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    let record = store::spine::get_lesson_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(ActionError::internal)?;
    emit_spine_event(&mut *tx, &ctx, "lesson", record.id, "created").await?;
    Ok(HandlerOutput::created(lesson_out(&record)).with_etag(etag_of(record.version)))
}

/// List a programme's lessons.
#[crate::action(
    name = "programme_lessons.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lessons_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LessonListIn,
) -> Result<Page<LessonOut>, ActionError> {
    let records = store::spine::list_lessons_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(lesson_out).collect(),
        next_cursor: None,
    })
}

/// Create a stakeholder profile.
#[crate::action(
    name = "stakeholders.profile_create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn stakeholders_profile_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StakeholderCreateIn,
) -> Result<HandlerOutput<StakeholderOut>, ActionError> {
    let name = input.name.trim().to_owned();
    if name.is_empty() {
        return Err(invalid(
            "name",
            "required",
            "a stakeholder name is required",
        ));
    }
    let record = store::spine::insert_stakeholder_tx(
        &mut *tx,
        ctx.tenant,
        &NewStakeholderProfile {
            programme_id: input.programme_id,
            project_id: input.project_id,
            name,
            concerns: input.concerns.unwrap_or_default(),
            sensitivities: input.sensitivities.unwrap_or_default(),
            importance: input.importance.unwrap_or_default(),
            influence: input.influence.unwrap_or_default(),
            interest: input.interest.unwrap_or_default(),
            exposure: input.exposure.unwrap_or_default(),
            support_level: input.support_level.unwrap_or_default(),
            support_trend: input.support_trend.unwrap_or_default(),
            engagement_target: input.engagement_target.unwrap_or_default(),
            benefits: input.benefits.unwrap_or_else(|| serde_json::json!([])),
            disbenefits: input.disbenefits.unwrap_or_else(|| serde_json::json!([])),
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "stakeholder_profile", record.id, "created").await?;
    Ok(HandlerOutput::created(stakeholder_out(&record)).with_etag(etag_of(record.version)))
}

/// Edit a stakeholder profile; `If-Match` is required.
#[crate::action(
    name = "stakeholders.profile_update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn stakeholders_profile_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StakeholderUpdateIn,
) -> Result<HandlerOutput<StakeholderOut>, ActionError> {
    let current = store::spine::get_stakeholder_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such stakeholder profile"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    let record = store::spine::update_stakeholder_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
        &StakeholderPatch {
            name: input.name,
            concerns: input.concerns,
            sensitivities: input.sensitivities,
            importance: input.importance,
            influence: input.influence,
            interest: input.interest,
            exposure: input.exposure,
            support_level: input.support_level,
            support_trend: input.support_trend,
            engagement_target: input.engagement_target,
            benefits: input.benefits,
            disbenefits: input.disbenefits,
        },
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "stakeholder_profile", record.id, "updated").await?;
    Ok(HandlerOutput::ok(stakeholder_out(&record)).with_etag(etag_of(record.version)))
}

/// List a programme's stakeholder profiles.
#[crate::action(
    name = "stakeholders.profile_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn stakeholders_profile_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StakeholderListIn,
) -> Result<Page<StakeholderOut>, ActionError> {
    let records = store::spine::list_stakeholders_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(stakeholder_out).collect(),
        next_cursor: None,
    })
}

/// `stakeholders.profile_delete`'s approval target: what the gate authorises, computed from the input alone.
fn target_stakeholders_profile_delete(input: &IdIn) -> Result<String, String> {
    Ok(format!("stakeholder/{}/profile", input.id))
}

/// Whether a WBS patch (or the stored row) carries evidence a person can read.
fn carries_evidence(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Array(items) => !items.is_empty(),
        serde_json::Value::Object(map) => !map.is_empty(),
        serde_json::Value::String(text) => !text.trim().is_empty(),
        serde_json::Value::Null => false,
        _ => true,
    }
}

/// Remove a stakeholder profile.
#[crate::action(
    name = "stakeholders.profile_delete",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_stakeholders_profile_delete",
)]
async fn stakeholders_profile_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let current = store::spine::get_stakeholder_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| spine_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such stakeholder profile"))?;
    let expected = require_precondition_with(
        &ctx,
        ctx.action,
        serde_json::json!({ "version": current.version }),
    )?;
    store::spine::delete_stakeholder_profile_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        i64::try_from(expected.get()).unwrap_or(i64::MAX),
    )
    .await
    .map_err(|error| spine_error(error, ctx.action))?;
    emit_spine_event(&mut *tx, &ctx, "stakeholder_profile", input.id, "deleted").await?;
    Ok(HandlerOutput::no_content(()))
}
